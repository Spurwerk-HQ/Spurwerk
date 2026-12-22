// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fragmented MP4 writer candidates behind one interface: `muxide`'s `FragmentedMuxer`, and
//! a writer of our own that builds the boxes with `mp4-atom`.

use mp4_atom::{
    Any, Codec, Decode as _, Dinf, Dref, DrefEntry, Encode as _, Ftyp, Hdlr, Jpeg, Mdat, Mdhd,
    Mdia, Mfhd, Minf, Moof, Moov, Mvex, Mvhd, Stbl, Stco, Stsd, Tfdt, Tfhd, Tkhd, Traf, Trak, Trex,
    Trun, TrunEntry, TrunSamples, Url, Visual, Vmhd,
};

/// Media timescale of RTP video and of the recordings: 90 kHz.
pub const TIMESCALE: u32 = 90_000;

/// One sample in MP4 framing: length-prefixed NAL units, or one JPEG picture.
pub struct Sample {
    pub dts: u64,
    pub data: Vec<u8>,
    pub key: bool,
}

/// What a writer needs to know about the track.
pub enum Track {
    /// A `VisualSampleEntry` box as `retina` builds it (`avc1` or `hvc1`), with the raw parameter
    /// sets for writers that build their own.
    H26x {
        entry: Vec<u8>,
        width: u32,
        height: u32,
        vps: Option<Vec<u8>>,
        sps: Vec<u8>,
        pps: Vec<u8>,
    },
    Jpeg {
        width: u32,
        height: u32,
    },
}

/// A fragmented MP4 writer.
pub trait FragmentWriter {
    /// The `ftyp` and `moov` boxes.
    fn init(&mut self) -> Result<Vec<u8>, String>;
    /// Queues a sample for the next fragment.
    fn push(&mut self, s: Sample) -> Result<(), String>;
    /// The queued samples as `moof` and `mdat`; `next_dts` ends the last sample.
    fn fragment(&mut self, next_dts: u64) -> Result<Option<Vec<u8>>, String>;
}

/// Creates the writer named `name` for `track`.
pub fn create(name: &str, track: Track) -> Result<Box<dyn FragmentWriter>, String> {
    match name {
        "muxide" => Muxide::new(track).map(|w| Box::new(w) as Box<dyn FragmentWriter>),
        "mp4-atom" => Ok(Box::new(Own::new(track)?)),
        other => Err(format!("unknown writer {other}")),
    }
}

struct Muxide(muxide::fragmented::FragmentedMuxer);

impl Muxide {
    fn new(track: Track) -> Result<Self, String> {
        let Track::H26x {
            width,
            height,
            vps,
            sps,
            pps,
            ..
        } = track
        else {
            return Err(String::from("muxide writes no MJPEG"));
        };
        let mut config = muxide::fragmented::FragmentConfig::new(width, height, TIMESCALE);
        config.sps = sps;
        config.pps = pps;
        config.vps = vps;
        muxide::fragmented::FragmentedMuxer::new(config)
            .map(Self)
            .map_err(|e| e.to_string())
    }
}

impl FragmentWriter for Muxide {
    fn init(&mut self) -> Result<Vec<u8>, String> {
        Ok(self.0.init_segment())
    }

    fn push(&mut self, s: Sample) -> Result<(), String> {
        self.0
            .write_video(s.dts, s.dts, &s.data, s.key)
            .map_err(|e| e.to_string())
    }

    fn fragment(&mut self, _next_dts: u64) -> Result<Option<Vec<u8>>, String> {
        Ok(self.0.flush_segment())
    }
}

/// `sample_depends_on` = 2 (does not depend on others), for sync samples (14496-12 8.8.3.1).
const FLAGS_SYNC: u32 = 0x0200_0000;
/// `sample_depends_on` = 1 and `sample_is_non_sync_sample`, for the other samples.
const FLAGS_NON_SYNC: u32 = 0x0101_0000;

struct Own {
    codec: Codec,
    width: u32,
    height: u32,
    samples: Vec<Sample>,
    sequence: u32,
    /// Decode time of the first recorded sample; the track's decode time starts there.
    origin: Option<u64>,
}

impl Own {
    fn new(track: Track) -> Result<Self, String> {
        let (codec, width, height) = match track {
            Track::H26x {
                entry,
                width,
                height,
                ..
            } => {
                let codec = match Any::decode(&mut entry.as_slice()).map_err(|e| e.to_string())? {
                    Any::Avc1(a) => Codec::Avc1(a),
                    Any::Hvc1(h) => Codec::Hvc1(h),
                    other => return Err(format!("unexpected sample entry {other:?}")),
                };
                (codec, width, height)
            }
            Track::Jpeg { width, height } => {
                let visual = Visual {
                    data_reference_index: 1,
                    width: u16::try_from(width).map_err(|e| e.to_string())?,
                    height: u16::try_from(height).map_err(|e| e.to_string())?,
                    compressor: "Photo - JPEG".into(),
                    ..Default::default()
                };
                let jpeg = Jpeg {
                    visual,
                    ..Default::default()
                };
                (Codec::Jpeg(jpeg), width, height)
            }
        };
        Ok(Self {
            codec,
            width,
            height,
            samples: Vec::new(),
            sequence: 1,
            origin: None,
        })
    }
}

fn encode(atoms: &[&dyn Fn(&mut Vec<u8>) -> mp4_atom::Result<()>]) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    for a in atoms {
        a(&mut buf).map_err(|e| e.to_string())?;
    }
    Ok(buf)
}

impl FragmentWriter for Own {
    fn init(&mut self) -> Result<Vec<u8>, String> {
        let ftyp = Ftyp {
            major_brand: b"isom".into(),
            minor_version: 0x200,
            compatible_brands: vec![b"isom".into(), b"iso6".into(), b"mp41".into()],
        };
        let trak = Trak {
            tkhd: Tkhd {
                track_id: 1,
                enabled: true,
                in_movie: true,
                width: u16::try_from(self.width).unwrap_or(u16::MAX).into(),
                height: u16::try_from(self.height).unwrap_or(u16::MAX).into(),
                ..Default::default()
            },
            mdia: Mdia {
                mdhd: Mdhd {
                    timescale: TIMESCALE,
                    language: String::from("und"),
                    ..Default::default()
                },
                hdlr: Hdlr {
                    handler: b"vide".into(),
                    name: String::from("Spurwerk camera"),
                },
                minf: Minf {
                    vmhd: Some(Vmhd::default()),
                    dinf: Dinf {
                        dref: Dref {
                            entries: vec![DrefEntry::Url(Url::default())],
                        },
                    },
                    stbl: Stbl {
                        stsd: Stsd {
                            codecs: vec![self.codec.clone()],
                        },
                        stco: Some(Stco::default()),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                elng: None,
            },
            ..Default::default()
        };
        let moov = Moov {
            mvhd: Mvhd {
                timescale: 1000,
                next_track_id: 2,
                ..Default::default()
            },
            mvex: Some(Mvex {
                mehd: None,
                trex: vec![Trex {
                    track_id: 1,
                    default_sample_description_index: 1,
                    ..Default::default()
                }],
            }),
            trak: vec![trak],
            ..Default::default()
        };
        encode(&[&|b| ftyp.encode(b), &|b| moov.encode(b)])
    }

    fn push(&mut self, s: Sample) -> Result<(), String> {
        self.origin.get_or_insert(s.dts);
        self.samples.push(s);
        Ok(())
    }

    fn fragment(&mut self, next_dts: u64) -> Result<Option<Vec<u8>>, String> {
        let Some(first) = self.samples.first() else {
            return Ok(None);
        };
        let base = first.dts;
        let ends = self.samples.iter().skip(1).map(|s| s.dts).chain([next_dts]);
        let entries: Vec<TrunEntry> = self
            .samples
            .iter()
            .zip(ends)
            .map(|(s, end)| TrunEntry {
                duration: Some(u32::try_from(end.saturating_sub(s.dts)).unwrap_or(u32::MAX)),
                size: Some(u32::try_from(s.data.len()).unwrap_or(u32::MAX)),
                flags: Some(if s.key { FLAGS_SYNC } else { FLAGS_NON_SYNC }),
                cts: None,
            })
            .collect();
        let mut moof = Moof {
            mfhd: Mfhd {
                sequence_number: self.sequence,
            },
            traf: vec![Traf {
                tfhd: Tfhd {
                    track_id: 1,
                    default_base_is_moof: true,
                    ..Default::default()
                },
                tfdt: Some(Tfdt {
                    base_media_decode_time: base - self.origin.unwrap_or(base),
                }),
                trun: vec![Trun {
                    data_offset: Some(0),
                    samples: TrunSamples::Explicit(entries),
                }],
                ..Default::default()
            }],
        };
        // The data offset counts from the start of `moof` to the first byte of `mdat`'s payload.
        let moof_len = encode(&[&|b| moof.encode(b)])?.len();
        let offset = i32::try_from(moof_len + 8).map_err(|e| e.to_string())?;
        if let Some(t) = moof.traf.first_mut().and_then(|t| t.trun.first_mut()) {
            t.data_offset = Some(offset);
        }
        let mdat = Mdat {
            data: self.samples.drain(..).flat_map(|s| s.data).collect(),
        };
        self.sequence += 1;
        encode(&[&|b| moof.encode(b), &|b| mdat.encode(b)]).map(Some)
    }
}
