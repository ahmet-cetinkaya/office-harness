// SPDX-License-Identifier: AGPL-3.0-or-later

//! The connection to the session bus on Linux. The bus can announce several
//! addresses, separated by `;`, for a program to try in order. `zbus` reads
//! such a list as one address, whose parts then do not fit together.

use std::env;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::connection::Builder;

const ADDRESS_VARIABLE: &str = "DBUS_SESSION_BUS_ADDRESS";
const ADDRESS_SEPARATOR: char = ';';

/// Connects to the session bus. An address that takes longer than
/// `answer_limit` to connect and to answer the greeting counts as dead, and
/// a call over the connection fails when its answer takes longer.
pub fn connect(answer_limit: Duration) -> zbus::Result<Connection> {
    match env::var(ADDRESS_VARIABLE) {
        Ok(addresses) => connect_to_first(&addresses, answer_limit),
        Err(_) => connected_within(answer_limit, Builder::session()?),
    }
}

/// Connects to the first of `addresses` that answers, and gives the error of
/// the last one when none does.
fn connect_to_first(addresses: &str, answer_limit: Duration) -> zbus::Result<Connection> {
    let mut last_error = zbus::Error::Address("the session bus has no address".to_owned());
    for address in addresses
        .split(ADDRESS_SEPARATOR)
        .filter(|address| !address.is_empty())
    {
        let connected =
            Builder::address(address).and_then(|builder| connected_within(answer_limit, builder));
        match connected {
            Ok(connection) => return Ok(connection),
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

/// `zbus` limits the calls over a connection, but not the greeting before the
/// first one.
fn connected_within(limit: Duration, builder: Builder<'_>) -> zbus::Result<Connection> {
    let clock = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map_err(|error| zbus::Error::InputOutput(Arc::new(error)))?;
    let greeting = builder.method_timeout(limit).build();
    clock
        .block_on(async { tokio::time::timeout(limit, greeting).await })
        .unwrap_or_else(|_| Err(no_answer(limit)))
        .map(Connection::from)
}

fn no_answer(limit: Duration) -> zbus::Error {
    let text = format!("the session bus did not answer in {limit:?}");
    zbus::Error::InputOutput(Arc::new(io::Error::new(io::ErrorKind::TimedOut, text)))
}

#[cfg(test)]
#[path = "session_bus.tests.rs"]
mod tests;
