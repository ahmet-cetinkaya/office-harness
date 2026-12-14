// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The office export and import requests as the desktop core sends them: the
//! chunked upload, the paged preview and result, and the export download.
//! Every answer must stay under the frame limit of the desktop socket.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use wire::{CHUNK_BYTES, MAX_FRAME_BYTES, PAGE_BYTES};

use super::office_client::Client;

/// Sends a request that must succeed and returns its result. Every answer
/// stays under the frame limit of the desktop socket.
pub async fn ok(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert!(
        answer.to_string().len() < MAX_FRAME_BYTES,
        "{kind}: an answer passed the frame limit"
    );
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

/// The reason name of a refused request.
pub fn reason_of(answer: &Value) -> &str {
    assert_eq!(answer["ok"], false, "{answer}");
    answer["error"]["fields"]["reason"]
        .as_str()
        .expect("reason")
}

/// Exports the office the way the desktop core does, and returns the text and
/// what `prepare` answered.
pub async fn export_text(client: &mut Client) -> (String, Value) {
    let prepared = ok(client, "office.export.prepare", json!({})).await;
    let export_id = prepared["export_id"]
        .as_str()
        .expect("export id")
        .to_owned();
    let mut bytes = Vec::new();
    for index in 0.. {
        let chunk = ok(
            client,
            "office.export.chunk",
            json!({"export_id": export_id, "index": index}),
        )
        .await;
        bytes.extend(
            STANDARD
                .decode(chunk["data"].as_str().expect("data"))
                .expect("base64"),
        );
        if chunk["last"] == true {
            break;
        }
    }
    assert_eq!(prepared["size_bytes"], bytes.len());
    ok(
        client,
        "office.export.done",
        json!({"export_id": export_id}),
    )
    .await;
    (String::from_utf8(bytes).expect("text"), prepared)
}

/// Uploads a file the way the desktop core does, and returns the upload id.
pub async fn upload(client: &mut Client, bytes: &[u8]) -> String {
    let chunks: Vec<&[u8]> = bytes.chunks(CHUNK_BYTES).collect();
    let mut upload_id = Value::Null;
    for (index, chunk) in chunks.iter().enumerate() {
        let result = ok(
            client,
            "office.import.chunk",
            json!({
                "upload_id": upload_id,
                "index": index,
                "data": STANDARD.encode(chunk),
                "last": index + 1 == chunks.len(),
            }),
        )
        .await;
        upload_id = result["upload_id"].clone();
    }
    upload_id.as_str().expect("upload id").to_owned()
}

/// Pulls every page of a preview or result and joins the slices. Every page
/// but the last is a whole `PAGE_BYTES`.
pub async fn joined_pages(client: &mut Client, kind: &str, import_id: &str, count: u64) -> String {
    let mut joined = Vec::new();
    for index in 0..count {
        let page = ok(
            client,
            kind,
            json!({"import_id": import_id, "index": index}),
        )
        .await;
        let slice = STANDARD
            .decode(page["page"].as_str().expect("page"))
            .expect("base64");
        let is_last = index + 1 == count;
        assert_eq!(page["last"], is_last);
        assert!(slice.len() <= PAGE_BYTES);
        assert!(
            is_last || slice.len() == PAGE_BYTES,
            "a short page before the last"
        );
        joined.extend(slice);
    }
    String::from_utf8(joined).expect("text")
}

/// Uploads a file and previews it; returns the `import_id` and the whole
/// preview, read from its pages. Nothing is written until `confirm`.
pub async fn preview(client: &mut Client, bytes: &[u8]) -> (String, Value) {
    let upload_id = upload(client, bytes).await;
    let previewed = ok(
        client,
        "office.import.preview",
        json!({"upload_id": upload_id}),
    )
    .await;
    let import_id = previewed["import_id"]
        .as_str()
        .expect("import id")
        .to_owned();
    let preview_text = joined_pages(
        client,
        "office.import.preview_page",
        &import_id,
        previewed["preview_pages"].as_u64().expect("pages"),
    )
    .await;
    let preview: Value = serde_json::from_str(&preview_text).expect("the preview parses");
    (import_id, preview)
}

/// Confirms a preview and returns the result, read from its first page.
pub async fn confirm(client: &mut Client, import_id: &str) -> Value {
    let confirmed = ok(
        client,
        "office.import.confirm",
        json!({"import_id": import_id}),
    )
    .await;
    let result_pages = confirmed["result_pages"].as_u64().expect("result pages");
    assert_eq!(result_pages, 1, "a small result is one page");
    let first = STANDARD
        .decode(confirmed["page"].as_str().expect("page"))
        .expect("base64");
    serde_json::from_slice(&first).expect("the result parses")
}

/// The whole import of a file into an empty office; returns the preview and
/// the result.
pub async fn import_text(client: &mut Client, bytes: &[u8]) -> (Value, Value) {
    let (import_id, previewed) = preview(client, bytes).await;
    (previewed, confirm(client, &import_id).await)
}

pub async fn actions(client: &mut Client, kind: &str) -> Vec<Value> {
    let listed = ok(client, "office.actions", json!({})).await;
    listed
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == kind)
        .cloned()
        .collect()
}

pub fn not_holding(text: &str, markers: &[&str]) {
    for marker in markers {
        assert_eq!(text.matches(marker).count(), 0, "{marker} is in {text}");
    }
}

/// Uploads a file and asks for its preview; returns the raw answer, so a
/// refused file can be read.
pub async fn preview_answer(client: &mut Client, bytes: &[u8]) -> Value {
    let upload_id = upload(client, bytes).await;
    client
        .ask("office.import.preview", json!({"upload_id": upload_id}))
        .await
}
