// SPDX-License-Identifier: AGPL-3.0-or-later

//! The links of the About view (0042). The core opens an address in the
//! system browser only when it points into the repository on GitHub, or is
//! the one support page of the project, so the webview cannot make the system
//! open any other address or a local file.

use tauri::Url;
use thiserror::Error;

use crate::system_programs::open_with_default_program;

const REPOSITORY_HOST: &str = "github.com";
const REPOSITORY_OWNER: &str = "ahmet-cetinkaya";
const REPOSITORY_NAME: &str = "office-harness";
// Encoded `/` and `\` stay inside one segment here, but a server may decode
// them into separators, so the check does not depend on how GitHub routes them.
const ENCODED_SEPARATORS: [&str; 2] = ["%2f", "%5c"];
/// The one page outside the repository that the core opens. It is compared
/// whole, so no other path or query on that host opens.
const SUPPORT_URL: &str = "https://ahmetcetinkaya.me/donate/";

#[derive(Debug, Error)]
pub enum RepositoryLinkError {
    #[error("the address was not opened: it is not a page of the project")]
    OutsideRepository,
    #[error("the address was not opened: {0}")]
    Open(#[source] std::io::Error),
}

/// The address as a parsed URL when it is an `https` page of the repository.
/// Parsing resolves `..` and `%2e%2e` segments before the path is checked,
/// so a path cannot climb out of the repository. A path with an encoded
/// separator is refused.
pub fn repository_link(address: &str) -> Option<Url> {
    let url = Url::parse(address).ok()?;
    let is_plain_github = url.scheme() == "https"
        && url.host_str() == Some(REPOSITORY_HOST)
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    if !is_plain_github || has_encoded_separator(url.path()) {
        return None;
    }
    let mut segments = url.path_segments()?;
    let is_in_repository =
        segments.next() == Some(REPOSITORY_OWNER) && segments.next() == Some(REPOSITORY_NAME);
    is_in_repository.then_some(url)
}

/// The address as a parsed URL when it is the support page of the project.
pub fn support_link(address: &str) -> Option<Url> {
    let url = Url::parse(address).ok()?;
    (url.as_str() == SUPPORT_URL).then_some(url)
}

fn has_encoded_separator(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    ENCODED_SEPARATORS
        .iter()
        .any(|separator| path.contains(separator))
}

/// Opens the checked address in the system browser without waiting for it to
/// close. It opens the parsed form, so the address checked is the one opened.
pub fn open_repository_link(address: &str) -> Result<(), RepositoryLinkError> {
    let url = repository_link(address)
        .or_else(|| support_link(address))
        .ok_or(RepositoryLinkError::OutsideRepository)?;
    open_with_default_program(url.as_str()).map_err(RepositoryLinkError::Open)
}

#[cfg(test)]
#[path = "repository_links.tests.rs"]
mod tests;
