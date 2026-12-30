// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use thiserror::Error;

pub const ADDRESS_MAX_CHARS: usize = 200;
const HTTP: &str = "http://";
const HTTPS: &str = "https://";
const HTTP_PORT: u16 = 80;

/// Why a text is no address of a model program (0120/FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AddressFault {
    #[error(
        "an address is http://, a host, and at most a port and a path, in at most {ADDRESS_MAX_CHARS} characters"
    )]
    Invalid,
    #[error(
        "an https:// address is not supported; use an http:// address on this computer or in your private network"
    )]
    Https,
}

/// Where a model program answers: a host, a port, and a path without a closing
/// slash. What the host is, only its resolved addresses tell (`Reach`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelAddress {
    /// A name or an IPv4 address, or an IPv6 address in brackets.
    host: String,
    port: u16,
    path: String,
}

impl ModelAddress {
    /// # Errors
    /// `Https` for that scheme, else `Invalid`.
    pub fn parse(text: &str) -> Result<Self, AddressFault> {
        if text.chars().count() > ADDRESS_MAX_CHARS {
            return Err(AddressFault::Invalid);
        }
        if strip_scheme(text, HTTPS).is_some() {
            return Err(AddressFault::Https);
        }
        let rest = strip_scheme(text, HTTP).unwrap_or(text);
        let (authority, path) = rest
            .find('/')
            .map_or((rest, ""), |slash| rest.split_at(slash));
        let path = path.trim_end_matches('/');
        if !path.chars().all(is_path_character) {
            return Err(AddressFault::Invalid);
        }
        let (host, port) = split_port(authority)?;
        let address = Self {
            host: host_of(host)?,
            port,
            path: path.to_owned(),
        };
        // This form is kept and read again, and it can be the longer one.
        if address.to_string().chars().count() > ADDRESS_MAX_CHARS {
            return Err(AddressFault::Invalid);
        }
        Ok(address)
    }

    /// The host as a resolver takes it, without the brackets of IPv6.
    #[must_use]
    pub fn host(&self) -> &str {
        self.host.trim_start_matches('[').trim_end_matches(']')
    }

    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// The host and the port, as a request names them.
    #[must_use]
    pub fn authority(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    /// The path of a request under this address.
    #[must_use]
    pub fn path_of(&self, request: &str) -> String {
        format!("{}{request}", self.path)
    }
}

impl fmt::Display for ModelAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{HTTP}{}{}", self.authority(), self.path)
    }
}

fn strip_scheme<'text>(text: &'text str, scheme: &str) -> Option<&'text str> {
    let (start, rest) = text.split_at_checked(scheme.len())?;
    start.eq_ignore_ascii_case(scheme).then_some(rest)
}

fn is_path_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || "/-._~%".contains(character)
}

fn split_port(authority: &str) -> Result<(&str, u16), AddressFault> {
    let after_host = authority.find(']').map_or(0, |bracket| bracket + 1);
    let Some(colon) = authority[after_host..].find(':') else {
        return Ok((authority, HTTP_PORT));
    };
    let (host, port) = authority.split_at(after_host + colon);
    let digits = &port[1..];
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(AddressFault::Invalid);
    }
    match digits.parse() {
        Ok(port) if port > 0 => Ok((host, port)),
        _ => Err(AddressFault::Invalid),
    }
}

/// A name in small letters, or an IPv6 address in its short form. An IPv6
/// address that names a network card is none.
fn host_of(host: &str) -> Result<String, AddressFault> {
    if let Some(inner) = host.strip_prefix('[') {
        return inner
            .strip_suffix(']')
            .and_then(|address| address.parse::<Ipv6Addr>().ok())
            .map(|address| format!("[{address}]"))
            .ok_or(AddressFault::Invalid);
    }
    let is_name_character =
        |character: char| character.is_ascii_alphanumeric() || "-._".contains(character);
    if host.is_empty() || !host.chars().all(is_name_character) {
        return Err(AddressFault::Invalid);
    }
    Ok(host.to_ascii_lowercase())
}

/// How far a model program is away (0120/FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    ThisComputer,
    PrivateNetwork,
}

/// Why the office sends nothing to the addresses of a host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachFault {
    /// The host has no address.
    Unresolved,
    /// One of them is neither this computer nor private.
    Public,
}

impl Reach {
    pub const ALL: [Self; 2] = [Self::ThisComputer, Self::PrivateNetwork];

    /// The reach of a host with these addresses.
    ///
    /// # Errors
    /// One public address refuses the host.
    pub fn of(addresses: &[IpAddr]) -> Result<Self, ReachFault> {
        let mut widest = None;
        for address in addresses {
            let reach = Self::of_one(*address).ok_or(ReachFault::Public)?;
            if widest != Some(Self::PrivateNetwork) {
                widest = Some(reach);
            }
        }
        widest.ok_or(ReachFault::Unresolved)
    }

    /// `None` for an address that the office does not connect to. An IPv6 form
    /// of an IPv4 address counts as that one.
    fn of_one(address: IpAddr) -> Option<Self> {
        let address = address.to_canonical();
        if address.is_loopback() {
            return Some(Self::ThisComputer);
        }
        let is_private = match address {
            IpAddr::V4(address) => {
                address.is_private() || address.is_link_local() || is_shared(address)
            }
            IpAddr::V6(address) => address.is_unicast_link_local() || address.is_unique_local(),
        };
        is_private.then_some(Self::PrivateNetwork)
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ThisComputer => "this_computer",
            Self::PrivateNetwork => "private_network",
        }
    }

    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reach| reach.as_str() == text)
    }
}

/// 100.64.0.0/10, which private overlay networks use.
const fn is_shared(address: Ipv4Addr) -> bool {
    let [first, second, ..] = address.octets();
    first == 100 && second & 0xc0 == 64
}

#[cfg(test)]
#[path = "model_address.tests.rs"]
mod tests;
