// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compiles twice with a store of compiled functions; the second time every function is in it.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use wasmtime::component::Component;
use wasmtime::{CacheStore, Config, Engine};

use crate::{Result, component};

#[derive(Debug, Default)]
struct Store(Mutex<HashMap<Vec<u8>, Vec<u8>>>);

impl CacheStore for Store {
    fn get(&self, key: &[u8]) -> Option<Cow<'_, [u8]>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).get(key).cloned().map(Cow::Owned)
    }

    fn insert(&self, key: &[u8], value: Vec<u8>) -> bool {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).insert(key.to_vec(), value);
        true
    }
}

pub fn compare(name: &str) -> Result<()> {
    let code = component(name)?;
    let store = Arc::new(Store::default());
    for pass in ["empty store", "full store"] {
        let mut config = Config::new();
        config
            .target("pulley64")?
            .consume_fuel(true)
            .epoch_interruption(true)
            .cranelift_nan_canonicalization(true)
            .signals_based_traps(false)
            .enable_incremental_compilation(store.clone())?;
        let engine = Engine::new(&config)?;
        let start = Instant::now();
        Component::new(&engine, &code)?;
        println!("| {name} | {pass} | {:.1} |", start.elapsed().as_secs_f64() * 1e3);
    }
    let bytes: usize = store.0.lock().unwrap_or_else(PoisonError::into_inner).values().map(Vec::len).sum();
    println!("| {name} | bytes in the store | {bytes} |");
    Ok(())
}