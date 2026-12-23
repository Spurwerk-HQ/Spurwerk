// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `componentise <module.wasm> <component.wasm> [preview1-adapter.wasm]`; `componentise --imports <file>`
//! lists the imports of a module or component.

use std::{env, error::Error, fs};

use wasmparser::{Parser, Payload};
use wit_component::ComponentEncoder;

fn list_imports(path: &str) -> Result<(), Box<dyn Error>> {
    let bytes = fs::read(path)?;
    let mut depth = 0_u32;
    for payload in Parser::new(0).parse_all(&bytes) {
        match payload? {
            Payload::ModuleSection { .. } | Payload::ComponentSection { .. } => depth += 1,
            Payload::End(_) => depth = depth.saturating_sub(1),
            Payload::ImportSection(section) if depth == 0 => {
                for import in section.into_imports() {
                    let import = import?;
                    println!("{} {}", import.module, import.name);
                }
            }
            Payload::ComponentImportSection(section) if depth == 0 => {
                for import in section {
                    println!("{:?}", import?.name);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["--imports", path] => list_imports(path),
        [module, component, adapter @ ..] => {
            let mut encoder = ComponentEncoder::default().validate(true).module(&fs::read(module)?)?;
            if let [adapter] = adapter {
                encoder = encoder.adapter("wasi_snapshot_preview1", &fs::read(adapter)?)?;
            }
            let bytes = encoder.encode()?;
            println!("{component}: {} bytes", bytes.len());
            fs::write(component, bytes)?;
            Ok(())
        }
        _ => Err("usage: componentise <module> <component> [adapter]".into()),
    }
}
