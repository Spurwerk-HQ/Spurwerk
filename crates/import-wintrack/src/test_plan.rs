// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes plan files, so that the tests need none of the program.

use std::f32::consts::PI;

/// The article of a straight piece of 228 mm.
pub(crate) const STRAIGHT: u16 = 5118;
/// The article of a turnout.
pub(crate) const TURNOUT: u16 = 5322;
/// A thing beside the track.
pub(crate) const TREE: u16 = 943;
/// The first number of the own articles.
pub(crate) const OWN: u16 = 55_001;

/// An object as the file holds it.
#[derive(Clone, Debug)]
pub(crate) struct TestObject {
    pub(crate) article: u16,
    /// Millimetres and radians.
    pub(crate) place: [f32; 3],
    pub(crate) anchor_end: u8,
    pub(crate) layer: u8,
    pub(crate) flags: u8,
    pub(crate) heights: [i16; 2],
    /// The numbers of the neighbours from 1, or 0 for an open end.
    pub(crate) neighbours: Vec<u16>,
}

/// A plan as the file holds it.
#[derive(Clone, Debug)]
pub(crate) struct TestPlan {
    pub(crate) version: &'static str,
    pub(crate) objects: Vec<TestObject>,
    /// The names of the first layers and whether they are shown.
    pub(crate) layers: Vec<(&'static str, bool)>,
    /// The article number and the drawing of each own article.
    pub(crate) own_articles: Vec<(&'static str, String)>,
}

pub(crate) fn object(article: u16, place: [f32; 3], neighbours: &[u16]) -> TestObject {
    TestObject {
        article,
        place,
        anchor_end: 0,
        layer: 0,
        flags: 2,
        heights: [0, 0],
        neighbours: neighbours.to_vec(),
    }
}

/// Three straight pieces and a turnout behind the second, with flex track at its diverging end;
/// lines, texts and a tree beside them.
pub(crate) fn station() -> TestPlan {
    let mut slope = object(STRAIGHT, [228.0, 0.0, 0.0], &[1, 3]);
    slope.heights = [0, 6];
    let mut hidden = object(STRAIGHT, [634.0, 0.0, 0.0], &[3, 0]);
    hidden.flags = 3;
    hidden.layer = 1;
    let mut objects = vec![
        object(STRAIGHT, [0.0, 0.0, 0.0], &[0, 2]),
        slope,
        object(TURNOUT, [456.0, 0.0, 0.0], &[2, 4, 5]),
        hidden,
        object(OWN, [630.0, 30.0, 0.25], &[3, 0]),
        object(OWN + 1, [10.0, 50.0, PI / 2.0], &[]),
        object(OWN + 2, [400.0, -100.0, 0.0], &[]),
        object(OWN + 3, [0.0, -200.0, 0.0], &[]),
        object(TREE, [90.0, 90.0, PI], &[]),
    ];
    for drawing in &mut objects[5..] {
        drawing.layer = 6;
    }
    let mut layers = vec![("Track", true), ("Tunnel", false)];
    layers.extend([("Unused", true); 4]);
    layers.push(("Geb\u{e4}ude", true));
    TestPlan {
        version: "7.1",
        objects,
        layers,
        own_articles: vec![
            (
                "85125",
                "B30,Dp+,b,F2,0.5,0.25,100,3.00,3.00,AZDp-,b,E#\n".to_owned(),
            ),
            ("", "ASDepot,-13 400 0 #0Arial,#\n".to_owned()),
            (
                "",
                "T0.0000,0,Dp,600.00,APNTp+,9,Tp-,0,NS1,2 m,ZL600.00,#\n".to_owned(),
            ),
            ("", "IT0,0,PL10,AIT90,20.5,IT-90,5,I-7,#\n".to_owned()),
        ],
    }
}

impl TestPlan {
    /// The bytes of the file.
    pub(crate) fn file(&self) -> Vec<u8> {
        let mut file = vec![200, 200, 100];
        file.extend([0; 5000]);
        file.push(3);
        file.extend(u16::try_from(self.objects.len()).unwrap().to_le_bytes());
        file.extend(b"\xff\xff\x05\x00\x06\x00CGleis");
        for (index, object) in self.objects.iter().enumerate() {
            if index > 0 {
                file.extend([0x01, 0x80]);
            }
            object.write(&mut file);
        }
        file.extend([0xa0, 99, 1, 0, 0, 0, 1]);
        for layer in 0..99 {
            let (name, is_visible) = self.layers.get(layer).copied().unwrap_or(("", true));
            let name = latin(name);
            let length = u8::try_from(name.len() + 4).unwrap();
            file.extend([u8::from(is_visible), length, 0, 0, 0, 0]);
            file.extend(name);
        }
        let mut settings = vec![0; 10];
        settings.push(u8::try_from(self.version.len()).unwrap());
        settings.extend(self.version.bytes());
        settings.resize(2320, 0);
        file.extend(settings);
        let own_articles = u32::try_from(file.len()).unwrap();
        for (number, (article, drawing)) in (OWN..).zip(&self.own_articles) {
            file.extend(number.to_le_bytes());
            for text in ["Gr\u{f6}\u{df}e", article, ""] {
                write_text(&mut file, text);
            }
            file.extend([0; 14]);
            write_text(&mut file, "\n");
            write_text(&mut file, drawing);
            file.push(2);
        }
        file.extend([0, 0]);
        file.extend(12_349_876_u32.to_le_bytes());
        file.extend(own_articles.to_le_bytes());
        file
    }
}

impl TestObject {
    fn write(&self, file: &mut Vec<u8>) {
        file.extend(self.article.to_le_bytes());
        for number in self.place {
            file.extend(number.to_le_bytes());
        }
        file.extend([self.anchor_end, self.layer, self.flags, 0x50]);
        for height in self.heights {
            file.extend(height.to_le_bytes());
        }
        file.extend([0; 14]);
        for neighbour in &self.neighbours {
            file.extend(neighbour.to_le_bytes());
        }
    }
}

fn write_text(file: &mut Vec<u8>, text: &str) {
    let text = latin(text);
    match u8::try_from(text.len()) {
        Ok(length) if length < 0xff => file.push(length),
        _ => {
            file.push(0xff);
            file.extend(u16::try_from(text.len()).unwrap().to_le_bytes());
        }
    }
    file.extend(text);
}

/// The letters that Windows-1252 and Latin-1 have in common.
fn latin(text: &str) -> Vec<u8> {
    text.chars()
        .map(|letter| u8::try_from(letter).unwrap())
        .collect()
}
