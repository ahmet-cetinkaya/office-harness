// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use agent_application::common::interfaces::FolderCheck;

/// Asks the file system of this machine.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalFolderCheck;

impl FolderCheck for LocalFolderCheck {
    fn is_folder(&self, folder: &Path) -> bool {
        folder.is_dir()
    }
}
