// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_application::common::briefing_text_gate::BriefingTextGate;
use kernel::{AgentId, TextRedactor};

use crate::bootstrap::ServerLog;

const FILE_EXTENSION: &str = "md";

/// The instructions files of the running sessions, one for each session whose
/// CLI takes its start instructions from a file (0106/FR-002). A file holds
/// the briefing of its agent, so only its own session may read it: the shim
/// hides the folder and shows the session its own file. Clones share one
/// record.
#[derive(Clone)]
pub struct InstructionsFiles {
    inner: Arc<Inner>,
}

struct Inner {
    folder: PathBuf,
    gate: BriefingTextGate,
    log: ServerLog,
    /// The file of each running agent. The lock is held for every change of a
    /// file, so none is written again after its session ended. The gate of the
    /// texts comes before it.
    running: Mutex<HashMap<AgentId, RunningFile>>,
}

struct RunningFile {
    session_id: String,
    path: PathBuf,
    text: String,
}

/// The texts that `replace_values` changed, as they were before.
#[must_use]
pub struct EarlierInstructions(Vec<(AgentId, String)>);

impl InstructionsFiles {
    #[must_use]
    pub fn new(folder: PathBuf, gate: BriefingTextGate, log: ServerLog) -> Self {
        Self {
            inner: Arc::new(Inner {
                folder,
                gate,
                log,
                running: Mutex::default(),
            }),
        }
    }

    #[must_use]
    pub fn path_of(&self, session_id: &str) -> PathBuf {
        self.inner
            .folder
            .join(format!("{session_id}.{FILE_EXTENSION}"))
    }

    /// Writes the file of a session that is about to start, with each stored
    /// secret value replaced. It holds the gate of the texts from the read of
    /// the values to the end of the write, so a secret that is saved in
    /// between never stays in the file (0096 D1). The file of an earlier
    /// session of the agent goes.
    ///
    /// # Errors
    /// The file cannot be written; none is left behind.
    pub fn write(&self, agent_id: AgentId, session_id: &str, text: &str) -> io::Result<()> {
        let held = self.inner.gate.hold();
        let text = held.replaced(text);
        let path = self.path_of(session_id);
        let mut running = self.running();
        self.remove(running.remove(&agent_id));
        let written = private_fs::create_private_dir_all(&self.inner.folder)
            .and_then(|()| private_fs::replace_private_file(&path, text.as_bytes()));
        if let Err(error) = written {
            self.inner.log.error(&format!(
                "the instructions file of a session cannot be written: {error}"
            ));
            self.clear_folder_except(&running);
            return Err(error);
        }
        running.insert(
            agent_id,
            RunningFile {
                session_id: session_id.to_owned(),
                path,
                text,
            },
        );
        Ok(())
    }

    /// The file of the session that starts now. A file of an earlier session
    /// of the agent goes, because its exit is dropped when a start replaced
    /// it.
    #[must_use]
    pub fn file_of_start(&self, agent_id: AgentId, session_id: &str) -> Option<PathBuf> {
        let mut running = self.running();
        let file = running.get(&agent_id)?;
        if file.session_id == session_id {
            return Some(file.path.clone());
        }
        self.remove(running.remove(&agent_id));
        None
    }

    /// The agent's session ended, or never started: its file goes.
    pub fn end(&self, agent_id: AgentId) {
        let mut running = self.running();
        self.remove(running.remove(&agent_id));
    }

    /// The server stops: every session ended, so every file goes.
    pub fn end_all(&self) {
        let mut running = self.running();
        running.clear();
        self.clear_folder_except(&running);
    }

    /// Deletes the files that a server left which could not end its sessions.
    /// At the server's start no session runs, so none belongs to one.
    pub fn sweep_stale(&self) {
        self.clear_folder_except(&self.running());
    }

    /// Replaces each value that `redactor` knows in the files of the running
    /// sessions, all or none. Each file keeps its place on the disk, because a
    /// hidden session sees that very file. The caller holds the gate of the
    /// texts.
    ///
    /// # Errors
    /// The reason, which holds no text; every file is as it was, as far as it
    /// could be written back.
    pub fn replace_values(
        &self,
        redactor: &dyn TextRedactor,
    ) -> Result<EarlierInstructions, String> {
        let mut earlier = EarlierInstructions(Vec::new());
        let failure = {
            let mut running = self.running();
            running.iter_mut().find_map(|(agent_id, file)| {
                let replaced = redactor.redact_text(&file.text);
                if replaced == file.text {
                    return None;
                }
                let before = std::mem::replace(&mut file.text, replaced);
                earlier.0.push((*agent_id, before));
                overwrite(&file.path, &file.text).err()
            })
        };
        let Some(error) = failure else {
            return Ok(earlier);
        };
        self.restore(earlier);
        Err(format!(
            "the instructions file of a running session cannot be written: {error}"
        ))
    }

    /// Puts the texts back that `replace_values` changed, because the change
    /// of the secret did not go on.
    pub fn restore(&self, earlier: EarlierInstructions) {
        let mut running = self.running();
        for (agent_id, before) in earlier.0 {
            let Some(file) = running.get_mut(&agent_id) else {
                continue;
            };
            file.text = before;
            if let Err(error) = overwrite(&file.path, &file.text) {
                self.inner.log.error(&format!(
                    "the instructions file of a session cannot be put back: {error}"
                ));
            }
        }
    }

    fn remove(&self, file: Option<RunningFile>) {
        if let Some(file) = file {
            self.remove_path(&file.path);
        }
    }

    fn remove_path(&self, path: &Path) {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => self.inner.log.error(&format!(
                "the instructions file {} cannot be deleted: {error}",
                path.display()
            )),
        }
    }

    /// The folder holds nothing but these files, so all others are left over.
    fn clear_folder_except(&self, running: &HashMap<AgentId, RunningFile>) {
        let Ok(entries) = fs::read_dir(&self.inner.folder) else {
            return;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            if running.values().all(|file| file.path != path) {
                self.remove_path(&path);
            }
        }
    }

    fn running(&self) -> MutexGuard<'_, HashMap<AgentId, RunningFile>> {
        self.inner
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Writes `text` over the file in place. A file that is gone holds no value,
/// so there is nothing to replace.
fn overwrite(path: &Path, text: &str) -> io::Result<()> {
    let mut file = match open_in_place(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("no regular file is in its place"));
    }
    file.write_all(text.as_bytes())?;
    file.set_len(u64::try_from(text.len()).map_err(io::Error::other)?)?;
    file.sync_all()
}

/// A link in place of the file is refused, so no write leaves the folder. A
/// named pipe does not wait for its reader: the caller holds the gate of the
/// texts, and every start waits for that.
#[cfg(unix)]
fn open_in_place(path: &Path) -> io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;

    fs::OpenOptions::new()
        .write(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
}

#[cfg(not(unix))]
fn open_in_place(path: &Path) -> io::Result<fs::File> {
    fs::OpenOptions::new().write(true).open(path)
}

#[cfg(test)]
#[path = "instructions_files.tests.rs"]
mod tests;
