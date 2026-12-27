// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;
use std::time::Duration;

use backup_application::{
    MemorySummary, OfficeRead, OfficeRules, OfficeSnapshot, OfficeWriter, WriteOutcome,
};
use backup_domain::{Counts, OfficeDocument, Refusal, Settings};
use serde_json::Map;
use wire::{CHUNK_BYTES, MAX_FILE_BYTES, MAX_FRAME_BYTES};

use super::*;
use crate::handles;

const FIXTURE: &str = include_str!("../../domain/tests/fixtures/office-v1.json");
const TWO_MIB: usize = 2 * 1024 * 1024;

fn valid_file() -> Value {
    serde_json::from_str(FIXTURE).unwrap()
}

struct FixedClock;

impl SlotClock for FixedClock {
    fn elapsed(&self) -> Duration {
        Duration::ZERO
    }
}

struct EmptyOffice;

impl OfficeSnapshot for EmptyOffice {
    fn read(&self) -> Result<OfficeRead, BackupError> {
        Ok(OfficeRead {
            document: OfficeDocument::empty(),
            environment_values_emptied: 0,
        })
    }
}

struct PassingRules;

impl OfficeRules for PassingRules {
    fn kinds_present(&self) -> Result<Vec<&'static str>, BackupError> {
        Ok(Vec::new())
    }

    fn check(&self, _document: &OfficeDocument, _now_ms: i64) -> Result<(), Refusal> {
        Ok(())
    }

    fn current_settings(&self) -> Result<Settings, BackupError> {
        Ok(Settings::default())
    }
}

struct CountingWriter;

impl OfficeWriter for CountingWriter {
    fn write(&self, document: &OfficeDocument, _now_ms: i64) -> Result<WriteOutcome, BackupError> {
        Ok(WriteOutcome {
            pinned_titles: Vec::new(),
            counts: Counts::of(document),
            schedule_off_reasons: vec!["imported".to_owned(); document.schedules.len()],
            holds_in_force: true,
        })
    }
}

#[derive(Default)]
struct NoteRecorder {
    exports: Mutex<Vec<Counts>>,
    refusals: Mutex<Vec<String>>,
}

impl BackupRecorder for NoteRecorder {
    fn record_export(&self, counts: &Counts, _memory: &MemorySummary) -> Result<(), BackupError> {
        self.exports.lock().unwrap().push(counts.clone());
        Ok(())
    }

    fn record_import_refused(&self, reason: &str) -> Result<(), BackupError> {
        self.refusals.lock().unwrap().push(reason.to_owned());
        Ok(())
    }
}

struct Fixture {
    handlers: OfficeBackupHandlers,
    recorder: Arc<NoteRecorder>,
    next_id: Mutex<u32>,
}

fn fixture() -> Fixture {
    let recorder = Arc::new(NoteRecorder::default());
    let clock: Arc<dyn SlotClock> = Arc::new(FixedClock);
    let handlers = OfficeBackupHandlers::new(
        ExportService::new(
            Arc::new(EmptyOffice),
            Arc::clone(&recorder) as Arc<dyn BackupRecorder>,
            Arc::clone(&clock),
        ),
        ImportService::new(
            Arc::new(PassingRules),
            Arc::new(CountingWriter),
            Arc::clone(&clock),
        ),
        Arc::clone(&recorder) as Arc<dyn BackupRecorder>,
        clock,
        Arc::new(|| 1_800_000_000_000),
    );
    Fixture {
        handlers,
        recorder,
        next_id: Mutex::new(1),
    }
}

impl Fixture {
    fn ask(&self, kind: &str, body: Value) -> Value {
        let id = {
            let mut next = self.next_id.lock().unwrap();
            *next += 1;
            *next
        };
        let mut fields = Map::new();
        if let Value::Object(given) = body {
            fields.extend(given);
        }
        let request = Request {
            id,
            kind: kind.to_owned(),
            fields,
        };
        let frame = self.handlers.handle(&request).response.encode();
        assert!(
            frame.len() < MAX_FRAME_BYTES,
            "an answer passed the frame limit"
        );
        serde_json::from_str(&frame).unwrap()
    }

    fn upload(&self, bytes: &[u8]) -> String {
        let chunks: Vec<&[u8]> = bytes.chunks(CHUNK_BYTES).collect();
        let mut upload_id = Value::Null;
        for (index, chunk) in chunks.iter().enumerate() {
            let answer = self.ask(
                "office.import.chunk",
                json!({
                    "upload_id": upload_id,
                    "index": index,
                    "data": STANDARD.encode(chunk),
                    "last": index + 1 == chunks.len(),
                }),
            );
            assert_eq!(answer["ok"], true, "{answer}");
            upload_id = answer["result"]["upload_id"].clone();
        }
        upload_id.as_str().unwrap().to_owned()
    }

    fn pages(&self, kind: &str, import_id: &str, count: usize) -> String {
        let mut joined = Vec::new();
        for index in 0..count {
            let answer = self.ask(kind, json!({"import_id": import_id, "index": index}));
            assert_eq!(answer["ok"], true, "{answer}");
            assert_eq!(answer["result"]["last"], index + 1 == count);
            joined.extend(
                STANDARD
                    .decode(answer["result"]["page"].as_str().unwrap())
                    .unwrap(),
            );
        }
        String::from_utf8(joined).unwrap()
    }
}

fn big_prompt_file() -> Vec<u8> {
    let mut file = valid_file();
    file["agents"][0]["startup_prompt"] = json!("p".repeat(TWO_MIB));
    file.to_string().into_bytes()
}

fn reason_of(answer: &Value) -> &str {
    answer["error"]["fields"]["reason"].as_str().unwrap()
}

#[test]
fn a_two_mebibyte_prompt_is_paged_and_the_pages_join_to_the_preview_text() {
    let office = fixture();
    let upload_id = office.upload(&big_prompt_file());

    let previewed = office.ask("office.import.preview", json!({"upload_id": upload_id}));

    assert_eq!(previewed["ok"], true, "{previewed}");
    let pages = usize::try_from(previewed["result"]["preview_pages"].as_u64().unwrap()).unwrap();
    assert!(pages >= 4, "{pages} pages for a 2 MiB prompt");
    let import_id = previewed["result"]["import_id"].as_str().unwrap();
    let joined = office.pages("office.import.preview_page", import_id, pages);
    let parsed: Value = serde_json::from_str(&joined).unwrap();
    assert_eq!(
        parsed["agents"][0]["startup_prompt"].as_str().map(str::len),
        Some(TWO_MIB)
    );
    let past_the_end = office.ask(
        "office.import.preview_page",
        json!({"import_id": import_id, "index": pages}),
    );
    assert_eq!(reason_of(&past_the_end), "chunk_out_of_range");
}

#[test]
fn confirm_answers_the_page_count_and_the_slot_ends_after_the_last_page() {
    let office = fixture();
    let previewed = office.ask(
        "office.import.preview",
        json!({"upload_id": office.upload(valid_file().to_string().as_bytes())}),
    );
    let import_id = previewed["result"]["import_id"].as_str().unwrap();

    let confirmed = office.ask("office.import.confirm", json!({"import_id": import_id}));

    assert_eq!(confirmed["ok"], true, "{confirmed}");
    assert_eq!(confirmed["result"]["result_pages"], 1);
    let first = STANDARD
        .decode(confirmed["result"]["page"].as_str().unwrap())
        .unwrap();
    assert!(serde_json::from_slice::<Value>(&first).is_ok());
    let again = office.ask(
        "office.import.result_page",
        json!({"import_id": import_id, "index": 0}),
    );
    assert_eq!(reason_of(&again), "unknown_import");
    let second = office.ask("office.import.confirm", json!({"import_id": import_id}));
    assert_eq!(reason_of(&second), "unknown_import");
}

#[test]
fn a_gap_a_repeat_and_a_first_chunk_with_an_index_refuse_the_upload() {
    let office = fixture();
    let chunk = |upload_id: Value, index: u32| json!({"upload_id": upload_id, "index": index, "data": STANDARD.encode(b"{}"), "last": false});
    let first = office.ask("office.import.chunk", chunk(Value::Null, 0));
    let upload_id = first["result"]["upload_id"].clone();

    let repeat = office.ask("office.import.chunk", chunk(upload_id.clone(), 0));
    let after_repeat = office.ask("office.import.chunk", chunk(upload_id, 1));
    let second = office.ask("office.import.chunk", chunk(Value::Null, 0));
    let gap = office.ask(
        "office.import.chunk",
        chunk(second["result"]["upload_id"].clone(), 2),
    );
    let not_first = office.ask("office.import.chunk", chunk(Value::Null, 3));

    assert_eq!(reason_of(&repeat), "chunk_out_of_order");
    assert_eq!(reason_of(&after_repeat), "unknown_upload");
    assert_eq!(reason_of(&gap), "chunk_out_of_order");
    assert_eq!(reason_of(&not_first), "chunk_out_of_order");
}

#[test]
fn the_first_byte_over_the_file_limit_refuses_the_upload() {
    let office = fixture();
    let full_chunk = STANDARD.encode(vec![b' '; CHUNK_BYTES]);
    let chunks_to_limit = MAX_FILE_BYTES / CHUNK_BYTES;
    let mut upload_id = Value::Null;
    for index in 0..chunks_to_limit {
        let answer = office.ask(
            "office.import.chunk",
            json!({"upload_id": upload_id, "index": index, "data": full_chunk, "last": false}),
        );
        assert_eq!(answer["ok"], true, "chunk {index}: {answer}");
        upload_id = answer["result"]["upload_id"].clone();
    }

    let over = office.ask(
        "office.import.chunk",
        json!({"upload_id": upload_id, "index": chunks_to_limit, "data": STANDARD.encode(b" "), "last": true}),
    );

    assert_eq!(reason_of(&over), "file_too_large");
    assert_eq!(over["error"]["code"], "refused");
}

#[test]
fn a_refused_file_answers_record_field_and_reason_and_records_one_import_entry() {
    let office = fixture();
    let mut file = valid_file();
    let hold = file["agents"][0]["holds"][0].clone();
    file["agents"][0]["holds"]
        .as_array_mut()
        .unwrap()
        .push(hold);
    let upload_id = office.upload(file.to_string().as_bytes());

    let refused = office.ask("office.import.preview", json!({"upload_id": upload_id}));

    assert_eq!(refused["error"]["code"], "refused");
    assert_eq!(refused["error"]["fields"]["record"], "agents[0]");
    assert_eq!(refused["error"]["fields"]["field"], "holds");
    assert_eq!(
        refused["error"]["fields"]["reason"],
        "an agent has at most one hold"
    );
    assert_eq!(
        *office.recorder.refusals.lock().unwrap(),
        ["agents[0], field holds: an agent has at most one hold"]
    );
}

#[test]
fn an_unknown_format_version_names_the_version_and_the_one_this_build_reads() {
    let office = fixture();
    let mut file = valid_file();
    file["version"] = json!(7);
    let upload_id = office.upload(file.to_string().as_bytes());

    let refused = office.ask("office.import.preview", json!({"upload_id": upload_id}));

    let reason = reason_of(&refused);
    assert!(
        reason.contains('7') && reason.contains("reads 1"),
        "{reason}"
    );
}

#[test]
fn a_preview_before_the_last_chunk_and_a_field_that_is_not_known_are_invalid() {
    let office = fixture();
    let first = office.ask(
        "office.import.chunk",
        json!({"index": 0, "data": STANDARD.encode(b"{}"), "last": false}),
    );
    let upload_id = first["result"]["upload_id"].clone();

    let early = office.ask("office.import.preview", json!({"upload_id": upload_id}));
    let stray = office.ask(
        "office.export.cancel",
        json!({"export_id": "x", "path": "/etc"}),
    );

    assert_eq!(reason_of(&early), "upload_incomplete");
    assert_eq!(stray["error"]["code"], "invalid");
}

#[test]
fn an_export_prepares_serves_chunks_and_records_only_at_done() {
    let office = fixture();

    let prepared = office.ask("office.export.prepare", json!({}));
    let export_id = prepared["result"]["export_id"].as_str().unwrap();
    let chunk = office.ask(
        "office.export.chunk",
        json!({"export_id": export_id, "index": 0}),
    );
    let before_done = office.recorder.exports.lock().unwrap().len();
    let done = office.ask("office.export.done", json!({"export_id": export_id}));

    assert_eq!(prepared["result"]["counts"]["agents"], 0);
    assert_eq!(chunk["result"]["last"], true);
    assert_eq!(before_done, 0);
    assert_eq!(done["result"]["counts"]["agents"], 0);
    let no_memory = json!({"pinned_titles": [], "left_out": null});
    assert_eq!(prepared["result"]["memory"], no_memory);
    assert_eq!(done["result"]["memory"], no_memory);
    assert_eq!(done["result"]["counts"]["memory_entries"], 0);
    assert_eq!(office.recorder.exports.lock().unwrap().len(), 1);
    let again = office.ask("office.export.done", json!({"export_id": export_id}));
    assert_eq!(reason_of(&again), "unknown_export");
}

#[test]
fn only_the_two_prefixes_are_handled() {
    assert!(handles("office.export.prepare"));
    assert!(handles("office.import.chunk"));
    assert!(!handles("office.actions"));
    assert!(!handles("template.list"));
}
