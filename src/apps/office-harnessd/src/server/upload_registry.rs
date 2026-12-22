// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use board_application::common::interfaces::AttachmentFiles;
use board_domain::AttachmentId;
use board_presentation::{OpenUpload, OpenUploads, UploadsFull};
use tokio::runtime::Handle;
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::bootstrap::ServerLog;

/// A slot of the registry. `upload` is `None` while a request has the upload
/// in its hands. `generation` rises with each part, so a timer that was set
/// before the last part finds that it is stale.
struct Slot {
    upload: Option<OpenUpload>,
    generation: u64,
}

struct Shared {
    files: Arc<dyn AttachmentFiles>,
    log: ServerLog,
    open: Mutex<HashMap<AttachmentId, Slot>>,
    max_open: usize,
    idle_timeout: Duration,
    runtime: Handle,
}

impl Shared {
    fn slots(&self) -> MutexGuard<'_, HashMap<AttachmentId, Slot>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn discard_part(&self, id: AttachmentId, why: &str) {
        if let Err(error) = self.files.discard_part(id) {
            self.log.error(&format!(
                "the part file of the upload {id} was not removed after {why}: {error}"
            ));
        }
    }

    /// Drops the upload when no part came since the timer was set. An upload
    /// that a request holds is not dropped; the part that it adds sets a new
    /// timer.
    fn expire(&self, id: AttachmentId, generation: u64) {
        let is_stale = {
            let mut slots = self.slots();
            let is_stale = slots
                .get(&id)
                .is_some_and(|slot| slot.generation == generation && slot.upload.is_some());
            if is_stale {
                slots.remove(&id);
            }
            is_stale
        };
        if is_stale {
            self.discard_part(id, "the idle time ran out");
        }
    }
}

/// The uploads that one connection of the person has open. At most
/// `max_open` at a time; an upload that gets no part for `idle_timeout` is
/// dropped with its part file; `close` drops all of them. An upload id of
/// another connection is unknown here. Create it inside the runtime.
#[derive(Clone)]
pub struct ConnectionUploads {
    shared: Arc<Shared>,
}

impl ConnectionUploads {
    #[must_use]
    pub fn new(
        files: Arc<dyn AttachmentFiles>,
        log: ServerLog,
        max_open: usize,
        idle_timeout: Duration,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                files,
                log,
                open: Mutex::new(HashMap::new()),
                max_open,
                idle_timeout,
                runtime: Handle::current(),
            }),
        }
    }

    /// Drops every upload of the connection and removes its part files. A
    /// request that still holds an upload finds it gone when it gives it
    /// back, and removes the part file then.
    pub async fn close(&self) {
        let ids: Vec<AttachmentId> = self.shared.slots().drain().map(|(id, _)| id).collect();
        if ids.is_empty() {
            return;
        }
        let shared = Arc::clone(&self.shared);
        let removed = spawn_blocking(move || {
            for id in ids {
                shared.discard_part(id, "the connection closed");
            }
        })
        .await;
        if let Err(error) = removed {
            self.shared
                .log
                .error(&format!("the open uploads were not dropped: {error}"));
        }
    }

    fn arm_timer(&self, id: AttachmentId, generation: u64) {
        let shared = Arc::clone(&self.shared);
        self.shared.runtime.spawn(async move {
            sleep(shared.idle_timeout).await;
            // The removal is a file operation, so it runs off the async
            // threads.
            let expiry = spawn_blocking({
                let shared = Arc::clone(&shared);
                move || shared.expire(id, generation)
            })
            .await;
            if let Err(error) = expiry {
                shared
                    .log
                    .error(&format!("the upload {id} was not dropped: {error}"));
            }
        });
    }
}

impl OpenUploads for ConnectionUploads {
    fn register(&self, upload: OpenUpload) -> Result<(), UploadsFull> {
        let id = upload.pending.id;
        {
            let mut slots = self.shared.slots();
            if slots.len() >= self.shared.max_open {
                return Err(UploadsFull {
                    max: self.shared.max_open,
                });
            }
            slots.insert(
                id,
                Slot {
                    upload: Some(upload),
                    generation: 0,
                },
            );
        }
        self.arm_timer(id, 0);
        Ok(())
    }

    fn take(&self, id: AttachmentId) -> Option<OpenUpload> {
        self.shared.slots().get_mut(&id)?.upload.take()
    }

    fn put_back(&self, upload: OpenUpload) {
        let id = upload.pending.id;
        let generation = {
            let mut slots = self.shared.slots();
            let Some(slot) = slots.get_mut(&id) else {
                drop(slots);
                self.shared
                    .discard_part(id, "the upload ended during a part");
                return;
            };
            slot.generation += 1;
            slot.upload = Some(upload);
            slot.generation
        };
        self.arm_timer(id, generation);
    }

    fn forget(&self, id: AttachmentId) {
        self.shared.slots().remove(&id);
    }
}
