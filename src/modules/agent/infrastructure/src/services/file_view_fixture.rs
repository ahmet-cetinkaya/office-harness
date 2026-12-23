// SPDX-License-Identifier: AGPL-3.0-or-later

//! A real git repository in a temporary folder, for the tests of the git
//! reader and of the local file view.

use crate::services::helper_launch::HelperLaunch;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use agent_domain::value_objects::AgentWorktree;
use tempfile::TempDir;

use crate::services::git_runner::{GitRunner, LazyGitRunner};
use crate::services::login_environment::Environment;
use crate::services::program_lookup::find_program;

/// How a worktree's `.git` file and its git folder name each other.
#[derive(Debug, Clone, Copy)]
pub enum WorktreeLink {
    Absolute,
    /// `worktree add --relative-paths`, git 2.48 and later.
    Relative,
}

/// A repository `work` on branch `main` with no commit, and a home folder
/// that holds no git configuration.
pub struct Repo {
    _temp: TempDir,
    pub temp_path: PathBuf,
    pub home: PathBuf,
    pub work: PathBuf,
}

impl Repo {
    pub fn new() -> Self {
        let temp = TempDir::new().expect("temp folder");
        let temp_path =
            without_verbatim_prefix(temp.path().canonicalize().expect("canonical temp folder"));
        let home = temp_path.join("home");
        let work = temp_path.join("work");
        fs::create_dir_all(&home).expect("home");
        fs::create_dir_all(&work).expect("work");
        let repo = Self {
            _temp: temp,
            temp_path,
            home,
            work,
        };
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        repo
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.work.join(relative)
    }

    pub fn write(&self, relative: &str, content: impl AsRef<[u8]>) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("folders");
        fs::write(path, content).expect("file");
    }

    pub fn git(&self, arguments: &[&str]) -> String {
        self.git_input(arguments, b"")
    }

    /// Runs the real git in `work`, with `input` on its standard input.
    pub fn git_input(&self, arguments: &[&str], input: &[u8]) -> String {
        self.git_in(&self.work, arguments, input)
    }

    /// Runs the real git in `folder`.
    pub fn git_at(&self, folder: &Path, arguments: &[&str]) -> String {
        self.git_in(folder, arguments, b"")
    }

    /// A worktree of `work` in the temporary folder `name`, on a new branch
    /// from `base`, as the office makes one for an agent.
    pub fn linked_worktree(
        &self,
        branch: &str,
        base: &str,
        name: &str,
        link: WorktreeLink,
    ) -> AgentWorktree {
        let folder = self.temp_path.join(name);
        let folder_text = folder.display().to_string();
        let mut arguments = vec!["worktree", "add", "--quiet"];
        if matches!(link, WorktreeLink::Relative) {
            arguments.push("--relative-paths");
        }
        arguments.extend(["-b", branch, &folder_text, base]);
        self.git(&arguments);
        AgentWorktree {
            repository: self.work.clone(),
            base: base.to_owned(),
            branch: branch.to_owned(),
            folder,
        }
    }

    fn git_in(&self, folder: &Path, arguments: &[&str], input: &[u8]) -> String {
        let mut child = Command::new("git")
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.com",
                "-C",
            ])
            .arg(folder)
            .args(arguments)
            .env_clear()
            .envs(test_environment(&self.home))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("git starts");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(input)
            .expect("input");
        let output = child.wait_with_output().expect("git runs");
        assert!(
            output.status.success(),
            "git {arguments:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    pub fn commit_all(&self, message: &str) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
    }

    pub fn lazy_runner(&self) -> Arc<LazyGitRunner> {
        Arc::new(LazyGitRunner::fixed(Some(runner(&self.home))))
    }
}

const WINDOWS_VERBATIM_PREFIX: &str = r"\\?\";

/// `canonicalize` gives a Windows path as `\\?\C:\...`, which git cannot
/// create folders under; the plain drive path names the same folder.
fn without_verbatim_prefix(path: PathBuf) -> PathBuf {
    match path
        .to_str()
        .and_then(|text| text.strip_prefix(WINDOWS_VERBATIM_PREFIX))
    {
        Some(plain) if plain.as_bytes().get(1) == Some(&b':') => PathBuf::from(plain),
        _ => path,
    }
}

/// The test's environment with its home in `home` and none of the caller's
/// `GIT_*` variables, which could point git elsewhere or refuse a local
/// transport.
pub fn test_environment(home: &Path) -> Environment {
    let mut environment: Environment = std::env::vars()
        .filter(|(name, _)| !name.starts_with("GIT_"))
        .collect();
    for name in ["HOME", "XDG_CONFIG_HOME", "USERPROFILE"] {
        environment.insert(name.to_owned(), home.to_string_lossy().into_owned());
    }
    environment
}

pub fn runner(home: &Path) -> GitRunner {
    let environment = test_environment(home);
    let program = find_program("git", &environment, home).expect("git is installed");
    GitRunner::new(program, &environment, HelperLaunch::unhidden_for_tests())
}
