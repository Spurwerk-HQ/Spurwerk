// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The decoder candidates behind one interface: each takes one Annex B access unit or JPEG
//! picture and returns the picture it completes, if any.

use crate::frame::{Planes, narrow_crop};

/// Which decoder a camera uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    RustH264,
    RustyH264,
    RustH265,
    RustyH265,
    ZuneJpeg,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "rust_h264" => Self::RustH264,
            "rusty_h264" => Self::RustyH264,
            "rust_h265" => Self::RustH265,
            "rusty_h265" => Self::RustyH265,
            "zune-jpeg" => Self::ZuneJpeg,
            _ => return None,
        })
    }

    pub fn create(self) -> Box<dyn VideoDecoder> {
        match self {
            Self::RustH264 => Box::new(RustH264(rust_h264::decoder::Decoder::new())),
            Self::RustyH264 => Box::new(RustyH264(rusty_h264_decoder::Decoder::new())),
            Self::RustH265 => Box::new(RustH265(rust_h265::Decoder::new())),
            Self::RustyH265 => {
                let mut d = rusty_h265::Decoder::new();
                d.max_luma_samples = crate::limits::H265_MAX_LUMA_SAMPLES;
                Box::new(RustyH265(d))
            }
            Self::ZuneJpeg => Box::new(ZuneJpeg),
        }
    }
}

/// Turns a decoder's output into 8-bit planes; called apart from the decoder to time both.
pub type Convert = Box<dyn FnOnce() -> Planes + Send>;

/// A completed picture: the tag of the access unit it came from, and its conversion.
pub type Output = (u64, Convert);

/// A decoder of one camera.
pub trait VideoDecoder: Send {
    /// Decodes one access unit, tagged by the caller, and returns the picture it completes.
    ///
    /// # Errors
    ///
    /// The decoder's message when the access unit cannot be decoded.
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String>;
}

fn yuv420(width: u32, height: u32, y: Vec<u8>, u: Vec<u8>, v: Vec<u8>) -> Planes {
    let chroma_width = width.div_ceil(2);
    Planes {
        width,
        height,
        y_stride: width,
        chroma_width,
        chroma_height: height.div_ceil(2),
        chroma_stride: chroma_width,
        y,
        u,
        v,
        full_range: false,
    }
}

struct RustH264(rust_h264::decoder::Decoder);

impl VideoDecoder for RustH264 {
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String> {
        let mut out = None;
        for nal in rust_h264::nal::parse_annex_b(unit) {
            if let Some(f) = self.0.decode_nal(&nal).map_err(|e| format!("{e:?}"))? {
                out = Some(f);
            }
        }
        // The decoder holds a picture until the next one starts; one access unit is one picture.
        if let Some(f) = self.0.flush() {
            out = Some(f);
        }
        Ok(out.map(|f| -> Output {
            (
                tag,
                Box::new(move || {
                    if f.bit_depth > 8 {
                        let wide = |p: &[u8]| -> Vec<u16> {
                            p.chunks_exact(2)
                                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                                .collect()
                        };
                        let (w, h) = (f.width as usize, f.height as usize);
                        let (cw, ch) = (f.chroma_width() as usize, f.chroma_height() as usize);
                        yuv420(
                            f.width,
                            f.height,
                            narrow_crop(&wide(&f.y), w, (0, 0, w, h), f.bit_depth),
                            narrow_crop(&wide(&f.u), cw, (0, 0, cw, ch), f.bit_depth),
                            narrow_crop(&wide(&f.v), cw, (0, 0, cw, ch), f.bit_depth),
                        )
                    } else {
                        yuv420(f.width, f.height, f.y, f.u, f.v)
                    }
                }),
            )
        }))
    }
}

struct RustyH264(rusty_h264_decoder::Decoder);

impl VideoDecoder for RustyH264 {
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String> {
        let frame = self.0.decode(unit).map_err(|e| format!("{e:?}"))?;
        Ok(frame.map(|f| -> Output {
            (
                tag,
                Box::new(move || {
                    let (w, h) = (to_u32(f.width), to_u32(f.height));
                    yuv420(w, h, f.y, f.u, f.v)
                }),
            )
        }))
    }
}

struct RustH265(rust_h265::Decoder);

/// An access unit delimiter (NAL type 35, `pic_type` 2): ends the picture in progress.
const HEVC_AUD: [u8; 3] = [0x46, 0x01, 0x50];

fn pixel_plane(p: &rust_h265::PixelData, width: usize, height: usize, depth: u8) -> Vec<u8> {
    match p {
        rust_h265::PixelData::U8(v) => v.clone(),
        rust_h265::PixelData::U16(v) => narrow_crop(v, width, (0, 0, width, height), depth),
    }
}

impl VideoDecoder for RustH265 {
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String> {
        let mut out = None;
        let aud = rust_h265::parse_nal(&HEVC_AUD);
        for nal in rust_h265::parse_annex_b(unit).iter().chain(aud.as_ref()) {
            if let Some(f) = self.0.decode_nal(nal).map_err(|e| format!("{e:?}"))? {
                out = Some(f);
            }
        }
        Ok(out.map(|f| -> Output {
            (
                tag,
                Box::new(move || {
                    let (w, h) = (f.width as usize, f.height as usize);
                    let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
                    yuv420(
                        f.width,
                        f.height,
                        pixel_plane(&f.y, w, h, f.bit_depth),
                        pixel_plane(&f.u, cw, ch, f.bit_depth),
                        pixel_plane(&f.v, cw, ch, f.bit_depth),
                    )
                }),
            )
        }))
    }
}

/// A slice NAL unit cut off after `first_slice_segment_in_pic_flag`: `rusty_h265` 1.0.0 finishes the
/// picture in progress on it and then rejects it. Its interface has no other way to end an access
/// unit without dropping the reference pictures.
const CUT_SLICE: [u8; 3] = [0x02, 0x01, 0x80];

struct RustyH265(rusty_h265::Decoder);

impl VideoDecoder for RustyH265 {
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String> {
        let pts = i64::try_from(tag).map_err(|e| e.to_string())?;
        self.0
            .push_annexb(unit, Some(pts))
            .map_err(|e| format!("{e:?}"))?;
        if self.0.push_nal(&CUT_SLICE, None).is_ok() {
            return Err(String::from("the cut slice was accepted"));
        }
        let mut last = None;
        while let Ok(f) = self.0.next_frame() {
            last = Some(f);
        }
        Ok(last.map(|f| -> Output {
            (
                f.pts.and_then(|p| u64::try_from(p).ok()).unwrap_or(tag),
                Box::new(move || {
                    let p = &f.picture;
                    let (cx, cy, cw, ch) = p.crop;
                    let [py, pu, pv] = &p.planes;
                    yuv420(
                        to_u32(cw),
                        to_u32(ch),
                        narrow_crop(&py.data, py.stride, (cx, cy, cw, ch), p.bit_depth_luma),
                        narrow_crop(
                            &pu.data,
                            pu.stride,
                            (cx / 2, cy / 2, cw.div_ceil(2), ch.div_ceil(2)),
                            p.bit_depth_chroma,
                        ),
                        narrow_crop(
                            &pv.data,
                            pv.stride,
                            (cx / 2, cy / 2, cw.div_ceil(2), ch.div_ceil(2)),
                            p.bit_depth_chroma,
                        ),
                    )
                }),
            )
        }))
    }
}

struct ZuneJpeg;

impl VideoDecoder for ZuneJpeg {
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String> {
        use zune_jpeg::zune_core::bytestream::ZCursor;
        let mut d = zune_jpeg::JpegDecoder::new(ZCursor::new(unit));
        d.decode_headers().map_err(|e| format!("{e:?}"))?;
        let info = d.info().ok_or("no header")?;
        let mut raw = d.raw_output();
        let layout = raw.layout().ok_or("no layout")?;
        if raw.num_components() != Some(3) {
            return Err(String::from("not a three-component JPEG"));
        }
        let mut bufs: Vec<Vec<u8>> = layout[..3]
            .iter()
            .map(|l| vec![0; l.stride * l.allocated_height])
            .collect();
        let mut planes: Vec<&mut [u8]> = bufs.iter_mut().map(Vec::as_mut_slice).collect();
        raw.decode_into_planes(&mut planes)
            .map_err(|e| format!("{e:?}"))?;
        let v = bufs.pop().unwrap_or_default();
        let u = bufs.pop().unwrap_or_default();
        let y = bufs.pop().unwrap_or_default();
        let planes = Planes {
            width: u32::from(info.width),
            height: u32::from(info.height),
            y_stride: to_u32(layout[0].stride),
            chroma_width: to_u32(layout[1].width),
            chroma_height: to_u32(layout[1].height),
            chroma_stride: to_u32(layout[1].stride),
            y,
            u,
            v,
            full_range: true,
        };
        Ok(Some((tag, Box::new(move || planes))))
    }
}

fn to_u32(v: usize) -> u32 {
    u32::try_from(v).unwrap_or(u32::MAX)
}
