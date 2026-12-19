// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whether the accessibility bus (AT-SPI) is reachable from the sandbox along both routes that
//! AccessKit's Unix adapter uses: `org.a11y.Status.IsEnabled` and `org.a11y.Bus.GetAddress` on
//! the session bus, and the address in `AT_SPI_BUS_ADDRESS`, which it prefers.

use ashpd::zbus::{self, Connection, block_on};

use crate::failure::Failure;
use crate::log::Log;

/// Logs each route to the accessibility bus and a call on the bus it reaches.
///
/// # Errors
///
/// [`Failure::Bus`] if the session bus cannot be reached.
pub fn report(log: &Log) -> Result<(), Failure> {
    block_on(async {
        let env_address = std::env::var("AT_SPI_BUS_ADDRESS").ok().filter(|a| !a.is_empty());
        log.line(format!("AT_SPI_BUS_ADDRESS: {env_address:?}"));
        let session = Connection::session()
            .await
            .map_err(|e| Failure::Bus("connect to the session bus", e))?;
        for property in ["IsEnabled", "ScreenReaderEnabled"] {
            let value = session
                .call_method(
                    Some("org.a11y.Bus"),
                    "/org/a11y/bus",
                    Some("org.freedesktop.DBus.Properties"),
                    "Get",
                    &("org.a11y.Status", property),
                )
                .await
                .and_then(|r| r.body().deserialize::<zbus::wire::OwnedVariant>());
            log.line(format!("session bus: org.a11y.Status {property}: {value:?}"));
        }
        let bus_address = session
            .call_method(
                Some("org.a11y.Bus"),
                "/org/a11y/bus",
                Some("org.a11y.Bus"),
                "GetAddress",
                &(),
            )
            .await
            .and_then(|r| r.body().deserialize::<String>());
        log.line(format!("session bus: org.a11y.Bus.GetAddress: {bus_address:?}"));
        let Some(address) = env_address.or(bus_address.ok()) else {
            log.line("no address for the accessibility bus");
            return Ok(());
        };
        list_names(log, &address).await;
        Ok(())
    })
}

async fn list_names(log: &Log, address: &str) {
    let connected = zbus::connection::Builder::address(address).build().await;
    let a11y = match connected {
        Ok(a11y) => a11y,
        Err(e) => {
            log.line(format!("connect to the accessibility bus at {address}: {e}"));
            return;
        }
    };
    log.line(format!(
        "connected to the accessibility bus at {address} as {:?}",
        a11y.unique_name()
    ));
    let names = a11y
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "ListNames",
            &(),
        )
        .await
        .and_then(|r| r.body().deserialize::<Vec<String>>());
    match names {
        Ok(names) => log.line(format!(
            "accessibility bus names: {} ({} well-known)",
            names.len(),
            names.iter().filter(|n| !n.starts_with(':')).count()
        )),
        Err(e) => log.line(format!("ListNames on the accessibility bus: {e}")),
    }
}
