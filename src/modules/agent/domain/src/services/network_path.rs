// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

/// A `\\host\share` or `//host/share` path: even asking whether it is a
/// folder would make this computer contact that host.
#[must_use]
pub fn is_network_path(folder: &Path) -> bool {
    let text = folder.as_os_str().as_encoded_bytes();
    text.starts_with(br"\\") || text.starts_with(b"//")
}

#[cfg(test)]
#[path = "network_path.tests.rs"]
mod tests;
