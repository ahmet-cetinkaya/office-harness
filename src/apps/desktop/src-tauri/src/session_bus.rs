// SPDX-License-Identifier: AGPL-3.0-or-later

//! The connection to the session bus on Linux. The bus can announce several
//! addresses, separated by `;`, for a program to try in order. `zbus` reads
//! such a list as one address, whose parts then do not fit together.

use std::env;
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;

const ADDRESS_VARIABLE: &str = "DBUS_SESSION_BUS_ADDRESS";
const ADDRESS_SEPARATOR: char = ';';

/// Connects to the session bus. A call over the connection fails when its
/// answer takes longer than `answer_limit`.
pub fn connect(answer_limit: Duration) -> zbus::Result<Connection> {
    match env::var(ADDRESS_VARIABLE) {
        Ok(addresses) => connect_to_first(&addresses, answer_limit),
        Err(_) => Builder::session()?.method_timeout(answer_limit).build(),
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
        let connected = Builder::address(address)
            .and_then(|builder| builder.method_timeout(answer_limit).build());
        match connected {
            Ok(connection) => return Ok(connection),
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

#[cfg(test)]
#[path = "session_bus.tests.rs"]
mod tests;
