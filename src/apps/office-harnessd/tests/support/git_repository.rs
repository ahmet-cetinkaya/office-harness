// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A real git repository and a fake CLI that runs the real git, for a test
//! of an agent with its own worktree.

use std::fs;
use std::path::{Path, PathBuf};

use agent_infrastructure::services::find_program;
use tempfile::TempDir;

use super::fake_cli::FakeClis;
use super::git_repo::git;

/// A `FakeClis` whose login `PATH` finds the real git.
pub fn clis_with_git() -> FakeClis {
    let clis = FakeClis::new();
    let environment = std::env::vars().collect();
    let git_program = find_program("git", &environment, Path::new("/")).expect("git is installed");
    clis.add("git", &format!("exec '{}' \"$@\"", git_program.display()));
    clis
}

/// A repository with `a.txt` on `main`, inside a folder that the test owns.
pub struct Repository {
    pub folder: TempDir,
}

impl Repository {
    pub fn create() -> Self {
        let repository = Self {
            folder: tempfile::tempdir().expect("repository folder"),
        };
        let path = repository.path();
        fs::create_dir_all(&path).expect("repository path");
        git(&path, &["init", "--quiet", "--initial-branch=main"]);
        fs::write(path.join("a.txt"), "a\n").expect("file");
        git(&path, &["add", "--all"]);
        git(&path, &["commit", "--quiet", "-m", "first"]);
        repository
    }

    pub fn path(&self) -> PathBuf {
        self.folder.path().join("repo")
    }
}
