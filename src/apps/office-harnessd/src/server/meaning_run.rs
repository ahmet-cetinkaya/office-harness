// SPDX-License-Identifier: AGPL-3.0-or-later

//! Prepares the entries for the search by meaning in the background
//! (0120/FR-005). It keeps no list of what waits: each round compares the
//! texts of now with what the model was asked about.

use std::sync::Arc;
use std::time::Duration;

use memory_application::common::interfaces::PreparedEntry;
use memory_application::common::models::MeaningFault;
use memory_application::services::EntryToPrepare;
use memory_domain::{MeaningVector, MemoryId};
use tokio::sync::{broadcast, watch};
use tokio::task::spawn_blocking;
use tokio::time::{sleep, timeout};

use crate::bridges::{MeaningHost, MeaningStop, ModelInUse};

const BATCH_TEXTS: usize = 16;
const BATCH_LIMIT: Duration = Duration::from_mins(5);
/// A round without an event finds what no event tells of.
const ROUND_EVERY: Duration = Duration::from_mins(1);
/// Events after which another entry, or another scope, can count.
const EVENTS: [&str; 4] = [
    "\"secret.changed\"",
    "\"memory.changed\"",
    "\"agent.archived\"",
    "\"agent.restored\"",
];
/// The text that a model shows its form with. It is never one of an entry.
pub(super) const TEST_TEXT: &str = "A short text that tests the model.";

pub fn spawn_meaning_run(
    host: Arc<MeaningHost>,
    mut events: broadcast::Receiver<Arc<str>>,
    mut stopping: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        let first_retry = host.options().first_retry;
        let mut retry = first_retry;
        loop {
            let mut generations = host.generations();
            let done = tokio::select! {
                done = round(&host) => done,
                // The next round starts under the new setting.
                _ = generations.changed() => continue,
                _ = stopping.wait_for(|stopped| *stopped) => return,
            };
            let pause = if done {
                retry = first_retry;
                ROUND_EVERY
            } else {
                let pause = retry;
                retry = (retry * 2).min(ROUND_EVERY);
                pause
            };
            tokio::select! {
                () = sleep(pause) => {}
                () = host.work_asked() => {}
                is_open = memory_changed(&mut events) => if !is_open { return },
                _ = stopping.wait_for(|stopped| *stopped) => return,
            }
        }
    });
}

/// Waits for an event that can matter, and takes the ones after it with it.
/// `false` when the server ends.
async fn memory_changed(events: &mut broadcast::Receiver<Arc<str>>) -> bool {
    use broadcast::error::RecvError;
    loop {
        match events.recv().await {
            Ok(event) if !EVENTS.iter().any(|kind| event.contains(kind)) => {}
            // A lost event can have been one of them.
            Ok(_) | Err(RecvError::Lagged(_)) => {
                *events = events.resubscribe();
                return true;
            }
            Err(RecvError::Closed) => return false,
        }
    }
}

/// Prepares every entry that needs it; `false` when it must be tried again
/// soon.
async fn round(host: &Arc<MeaningHost>) -> bool {
    let fault = match prepare_all(host).await {
        Ok(false) => return true,
        Ok(true) => None,
        Err(MeaningStop::Fault(fault)) => Some(fault),
        Err(MeaningStop::Restarted | MeaningStop::Storage) => return false,
    };
    host.note(fault);
    tell(host, false).await;
    fault.is_none()
}

/// `false` while the search by meaning is off.
async fn prepare_all(host: &Arc<MeaningHost>) -> Result<bool, MeaningStop> {
    let reader = Arc::clone(host);
    let Some(in_use) = host.stored(move |_| reader.in_use()).await? else {
        return Ok(false);
    };
    // The texts are read only after the office can replace the values in them.
    host.check_secrets().await?;
    let (reader, model) = (Arc::clone(host), in_use.choice.model.clone());
    let unprepared = host
        .stored(move |entries| entries.unprepared(&reader.open_scopes()?, &model))
        .await?;
    if unprepared.is_empty() && host.has_fault() {
        // Only the program can say that it is back.
        host.vectors(&in_use, &[TEST_TEXT.to_owned()]).await?;
    }
    for ids in unprepared.chunks(BATCH_TEXTS) {
        prepare(host, &in_use, ids.to_vec()).await?;
        tell(host, true).await;
    }
    if !in_use.is_prepared {
        let generation = in_use.generation;
        host.stored(move |entries| entries.mark_prepared(generation))
            .await?;
    }
    Ok(true)
}

async fn prepare(
    host: &Arc<MeaningHost>,
    in_use: &ModelInUse,
    ids: Vec<MemoryId>,
) -> Result<(), MeaningStop> {
    let model = in_use.choice.model.clone();
    let texts = host
        .stored(move |entries| entries.texts_of(&ids, &model))
        .await?;
    if texts.is_empty() {
        return Ok(());
    }
    let sent: Vec<String> = texts.iter().map(|entry| entry.text.clone()).collect();
    let vectors = match asked(host, in_use, &sent).await {
        Err(MeaningStop::Fault(MeaningFault::AnswerUnusable)) => {
            // A text that the model cannot read must not stop the others.
            asked(host, in_use, &[TEST_TEXT.to_owned()]).await?;
            one_by_one(host, in_use, &sent).await?
        }
        asked => asked?,
    };
    let (generation, model) = (in_use.generation, in_use.choice.model.clone());
    let prepared = prepared_entries(&texts, vectors);
    host.stored(move |entries| entries.keep(generation, &model, prepared))
        .await
}

async fn one_by_one(
    host: &Arc<MeaningHost>,
    in_use: &ModelInUse,
    texts: &[String],
) -> Result<Vec<Option<MeaningVector>>, MeaningStop> {
    let mut vectors = Vec::with_capacity(texts.len());
    for text in texts {
        match asked(host, in_use, std::slice::from_ref(text)).await {
            Ok(found) => vectors.extend(found),
            Err(MeaningStop::Fault(MeaningFault::AnswerUnusable)) => vectors.push(None),
            Err(stop) => return Err(stop),
        }
    }
    Ok(vectors)
}

async fn asked(
    host: &Arc<MeaningHost>,
    in_use: &ModelInUse,
    texts: &[String],
) -> Result<Vec<Option<MeaningVector>>, MeaningStop> {
    timeout(BATCH_LIMIT, host.vectors(in_use, texts))
        .await
        .unwrap_or(Err(MeaningStop::Fault(MeaningFault::ProgramUnreachable)))
}

fn prepared_entries(
    texts: &[EntryToPrepare],
    vectors: Vec<Option<MeaningVector>>,
) -> Vec<PreparedEntry> {
    texts
        .iter()
        .zip(vectors)
        .map(|(entry, vector)| PreparedEntry {
            entry_id: entry.entry_id,
            mark: entry.mark,
            vector,
        })
        .collect()
}

async fn tell(host: &Arc<MeaningHost>, is_progress: bool) {
    let host = Arc::clone(host);
    // It reads the database; a failure is in the log.
    let _ = spawn_blocking(move || host.tell(is_progress)).await;
}
