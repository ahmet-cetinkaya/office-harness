// SPDX-License-Identifier: AGPL-3.0-or-later

//! The links of a card body and a comment (0090/FR-005). The core opens an
//! address in the system browser or mail program only when it is a web or
//! mail address, so a rendered text cannot make the system open a local file
//! or run a script address.

use tauri::Url;
use thiserror::Error;

use crate::system_programs::open_with_default_program;

const OPENABLE_SCHEMES: [&str; 3] = ["http", "https", "mailto"];
const MAIL_SCHEME: &str = "mailto";
/// The fields of a mail address that only fill in a new mail. Some mail
/// programs read other fields, such as `attach`, as a local file to attach,
/// so a mail address with any other field is refused.
const MAIL_FIELDS: [&str; 5] = ["to", "cc", "bcc", "subject", "body"];

#[derive(Debug, Error)]
pub enum BodyLinkError {
    #[error("the address was not opened: only web and mail addresses open")]
    NotOpenable,
    #[error("the address was not opened: {0}")]
    Open(#[source] std::io::Error),
}

/// The address as a parsed URL when its scheme is `http`, `https`, or
/// `mailto`. The parser drops leading and trailing spaces and removes tabs
/// and line breaks inside an address, so an address with a space or a control
/// character is refused before it is parsed: the address checked must be the
/// address the person saw.
pub fn body_link(address: &str) -> Option<Url> {
    if address.is_empty() || address.starts_with(' ') || address.ends_with(' ') {
        return None;
    }
    if address.chars().any(char::is_control) {
        return None;
    }
    let url = Url::parse(address).ok()?;
    // `Url` keeps the scheme in lower case, so `HTTPS:` compares equal.
    if !OPENABLE_SCHEMES.contains(&url.scheme()) {
        return None;
    }
    (url.scheme() != MAIL_SCHEME || has_only_mail_fields(&url)).then_some(url)
}

fn has_only_mail_fields(url: &Url) -> bool {
    url.query_pairs()
        .all(|(field, _)| MAIL_FIELDS.contains(&field.to_ascii_lowercase().as_str()))
}

/// Opens the checked address without waiting for the program to close. It
/// opens the parsed form, so the address checked is the one opened.
pub fn open_body_link(address: &str) -> Result<(), BodyLinkError> {
    let url = body_link(address).ok_or(BodyLinkError::NotOpenable)?;
    open_with_default_program(url.as_str()).map_err(BodyLinkError::Open)
}

#[cfg(test)]
#[path = "body_links.tests.rs"]
mod tests;
