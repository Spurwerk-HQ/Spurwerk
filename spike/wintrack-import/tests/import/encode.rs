// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes plans, the reverse of the parser, so that tests need no foreign files.

use spwk_spike_wintrack_import::{Definition, ObjectNumber, PlacedObject, Plan};

/// Encodes a plan byte for byte as the original program stores it.
pub(crate) fn encode(plan: &Plan) -> Vec<u8> {
    let mut bytes = vec![200, plan.preview.width, plan.preview.height];
    bytes.extend(&plan.preview.bits);
    bytes.push(3);
    bytes.extend(u16::try_from(plan.objects.len()).unwrap().to_le_bytes());
    bytes.extend(b"\xff\xff\x05\x00\x06\x00CGleis");
    for (index, object) in plan.objects.iter().enumerate() {
        if index > 0 {
            bytes.extend([0x01, 0x80]);
        }
        encode_object(&mut bytes, object);
    }
    bytes.extend([0xa0, 99]);
    bytes.extend(plan.view_state);
    for layer in &plan.layers {
        let name = encode_text(&layer.name);
        bytes.extend([
            u8::from(layer.visible),
            u8::try_from(name.len() + 4).unwrap(),
        ]);
        bytes.extend(layer.undecoded);
        bytes.extend(name);
    }
    bytes.extend(&plan.settings);
    let definitions_offset = u32::try_from(bytes.len()).unwrap();
    for definition in &plan.definitions {
        encode_definition(&mut bytes, definition);
    }
    bytes.extend([0, 0]);
    bytes.extend(12_349_876_u32.to_le_bytes());
    bytes.extend(definitions_offset.to_le_bytes());
    bytes
}

fn encode_object(bytes: &mut Vec<u8>, object: &PlacedObject) {
    bytes.extend(object.article.0.to_le_bytes());
    for number in [object.x, object.y, object.heading] {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend([
        object.anchor,
        object.layer,
        object.flags,
        object.undecoded.0,
    ]);
    for height in [object.height, object.far_height_or_grade] {
        bytes.extend(height.to_le_bytes());
    }
    bytes.extend(object.undecoded.1);
    for connection in &object.connections {
        bytes.extend(connection.map_or(0, ObjectNumber::get).to_le_bytes());
    }
}

fn encode_definition(bytes: &mut Vec<u8>, definition: &Definition) {
    bytes.extend(definition.article.0.to_le_bytes());
    push_text(bytes, &definition.name);
    push_text(bytes, &definition.article_number);
    push_text(bytes, &definition.undecoded_name);
    bytes.extend(definition.undecoded_kind);
    for number in [
        definition.undecoded_before_length,
        definition.track_length,
        definition.undecoded_after_length,
    ] {
        bytes.extend(number.to_le_bytes());
    }
    push_text(bytes, &definition.description);
    push_text(bytes, &definition.drawing);
    bytes.push(definition.endpoint_count);
}

fn push_text(bytes: &mut Vec<u8>, text: &str) {
    let text = encode_text(text);
    match u8::try_from(text.len()) {
        Ok(length) if length < 0xff => bytes.push(length),
        _ => {
            bytes.push(0xff);
            bytes.extend(u16::try_from(text.len()).unwrap().to_le_bytes());
        }
    }
    bytes.extend(text);
}

/// Encodes the part of Windows-1252 that is the same as Latin-1.
fn encode_text(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| u8::try_from(c).expect("a Latin-1 character"))
        .collect()
}
