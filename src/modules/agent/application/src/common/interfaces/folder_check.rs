// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

/// Asks this machine about a folder.
pub trait FolderCheck: Send + Sync {
    /// True when `folder` names a folder that exists here.
    fn is_folder(&self, folder: &Path) -> bool;
}
