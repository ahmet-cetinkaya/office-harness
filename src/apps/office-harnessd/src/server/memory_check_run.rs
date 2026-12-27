// SPDX-License-Identifier: AGPL-3.0-or-later

//! The daily check of the memories (0101/FR-008): once a minute it looks which
//! ones are due and at the sources that were saved since.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use agent_domain::services::RelativePath;
use agent_infrastructure::services::{FilePresence, file_presence};
use kernel::Timestamp;
use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::{CheckScopes, SourceFolder, SourceLook};
use memory_domain::Scope;
use tokio::sync::watch;
use tokio::task::spawn_blocking;
use tokio::time::{MissedTickBehavior, interval};

use crate::bootstrap::{MemoryServices, ServerLog};
use crate::bridges::{MemoryNews, MemoryReach, ScheduleTime};

const SOURCE_FIELD: &str = "source";

/// The task of the daily check. Clones share its parts.
#[derive(Clone)]
pub struct MemoryChecker {
    checks: Arc<CheckScopes>,
    reach: Arc<MemoryReach>,
    news: MemoryNews,
    time: &'static dyn ScheduleTime,
    log: ServerLog,
}

impl MemoryChecker {
    #[must_use]
    pub fn new(memory: &MemoryServices, time: &'static dyn ScheduleTime, log: ServerLog) -> Self {
        Self {
            checks: Arc::clone(&memory.checks),
            reach: Arc::clone(&memory.reach),
            news: memory.news.clone(),
            time,
            log,
        }
    }

    /// Runs until the server stops, first at once: a check that was due while
    /// the server was off runs one time.
    pub fn spawn(self, tick: Duration, mut stopping: watch::Receiver<bool>) {
        tokio::spawn(async move {
            let mut ticks = interval(tick);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    _ = ticks.tick() => {}
                    _ = stopping.wait_for(|stopped| *stopped) => return,
                }
                let checker = self.clone();
                let stopped = stopping.clone();
                // The looks at the disk block, so a round leaves the async
                // threads.
                if let Err(error) = spawn_blocking(move || checker.round(&stopped)).await {
                    self.log
                        .error(&format!("a round of the memory check failed: {error}"));
                }
            }
        });
    }

    fn round(&self, stopping: &watch::Receiver<bool>) {
        let now = self.time.now();
        if let Err(error) = self.look_at_saved_sources() {
            self.report(&error);
        }
        let due = match self.checks.due(now) {
            Ok(due) => due,
            Err(error) => return self.report(&error),
        };
        for scope in due {
            if *stopping.borrow() {
                return;
            }
            match self.check(&scope, now) {
                Ok(true) => self.news.changed(&scope),
                Ok(false) => {}
                Err(error) => self.report(&error),
            }
        }
    }

    fn look_at_saved_sources(&self) -> Result<(), MemoryApplicationError> {
        for unseen in self.checks.unseen_sources()? {
            let look = match self.folder_of(&unseen.scope) {
                Folder::Present(folder) => look_at(&folder, &unseen.source),
                // The daily check looks again when the folder is back.
                Folder::None | Folder::Missing => SourceLook::NotLookedAt,
                Folder::Unknown => continue,
            };
            self.checks.keep_look(&unseen, look)?;
        }
        Ok(())
    }

    fn check(&self, scope: &Scope, now: Timestamp) -> Result<bool, MemoryApplicationError> {
        match self.folder_of(scope) {
            Folder::None => self.checks.check(scope, &SourceFolder::None, now),
            Folder::Missing => self.checks.check(scope, &SourceFolder::Missing, now),
            // The next round tries again.
            Folder::Unknown => Ok(false),
            Folder::Present(folder) => {
                let look = |source: &str| look_at(&folder, source);
                self.checks.check(scope, &SourceFolder::Present(&look), now)
            }
        }
    }

    fn folder_of(&self, scope: &Scope) -> Folder {
        match self.reach.project_folder(scope) {
            Ok(Some(folder)) if folder.is_dir() => Folder::Present(folder),
            Ok(Some(_)) => Folder::Missing,
            Ok(None) => Folder::None,
            Err(error) => {
                self.log
                    .error(&format!("the project of a memory cannot be read: {error}"));
                Folder::Unknown
            }
        }
    }

    fn report(&self, error: &MemoryApplicationError) {
        self.log
            .error(&format!("the memory cannot be checked: {error}"));
    }
}

/// The folder of the project that a scope belongs to.
enum Folder {
    None,
    Missing,
    Present(PathBuf),
    /// The office could not read it now.
    Unknown,
}

/// A source is a path only when it stays below the folder; a commit or a web
/// address names no file there.
fn look_at(folder: &Path, source: &str) -> SourceLook {
    let Some(path) = path_below(folder, source) else {
        return SourceLook::NotLookedAt;
    };
    match file_presence(folder, &path) {
        FilePresence::File => SourceLook::File,
        FilePresence::Missing => SourceLook::Missing,
        FilePresence::Unknown => SourceLook::NotLookedAt,
    }
}

fn path_below(folder: &Path, source: &str) -> Option<RelativePath> {
    let relative = Path::new(source)
        .strip_prefix(folder)
        .unwrap_or(Path::new(source));
    let text = relative.to_str()?;
    let text = if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.to_owned()
    };
    RelativePath::parse(SOURCE_FIELD, &text).ok()
}

#[cfg(test)]
#[path = "memory_check_run.tests.rs"]
mod tests;
