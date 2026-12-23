// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use agent_domain::entities::Project;

use super::*;
use crate::test_support::{Office, project_named};

/// A machine without a folder, which no test may ask about a share.
struct NoFolders;

impl FolderCheck for NoFolders {
    fn is_folder(&self, folder: &Path) -> bool {
        assert!(!is_network_path(folder), "a share was looked at");
        false
    }
}

#[test]
fn a_missing_folder_is_told_and_a_network_path_is_not_looked_at() {
    let office = Office::new();
    let missing = project_named("Site");
    let shared = Project {
        folder: PathBuf::from(r"\\host\share"),
        ..project_named("Shared")
    };
    office.projects.insert(&missing).expect("project");
    office.projects.insert(&shared).expect("project");
    let handler = ProjectFolderStateHandler::new(office.projects.clone(), Arc::new(NoFolders));

    assert_eq!(handler.handle(missing.id), Ok(Some(false)));
    assert_eq!(handler.handle(shared.id), Ok(None));
}
