// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::VecDeque;
use std::sync::Mutex;

use wire::PAGE_BYTES;

use super::*;

/// An office that answers from a script, in order, and keeps every request.
struct ScriptedOffice {
    answers: Mutex<VecDeque<Result<Value, ApiError>>>,
    sent: Mutex<Vec<(String, Value)>>,
}

impl ScriptedOffice {
    fn answering(answers: Vec<Result<Value, ApiError>>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            sent: Mutex::new(Vec::new()),
        }
    }

    fn sent(&self) -> Vec<(String, Value)> {
        self.sent.lock().expect("sent").clone()
    }
}

impl OfficeRequests for ScriptedOffice {
    fn send(
        &self,
        kind: &str,
        fields: Value,
    ) -> impl Future<Output = Result<Value, ApiError>> + Send {
        self.sent
            .lock()
            .expect("sent")
            .push((kind.to_owned(), fields));
        let answer = self
            .answers
            .lock()
            .expect("answers")
            .pop_front()
            .expect("the script has an answer for each request");
        std::future::ready(answer)
    }
}

fn refusal(reason: &str) -> ApiError {
    ApiError::new("invalid", "refused").with_fields(Some(json!({ "reason": reason })))
}

/// The page answers of `text` cut into slices of `PAGE_BYTES`, as the server
/// serves them.
fn pages_of(text: &[u8]) -> Vec<Value> {
    let slices: Vec<&[u8]> = text.chunks(PAGE_BYTES).collect();
    slices
        .iter()
        .enumerate()
        .map(|(index, slice)| json!({"page": STANDARD.encode(slice), "last": index + 1 == slices.len()}))
        .collect()
}

/// A text larger than one page: one record holds a 2 MiB startup prompt.
fn text_of_one_large_record() -> Vec<u8> {
    let prompt = "p".repeat(2 * 1024 * 1024);
    serde_json::to_vec(&json!({"agents": [{"name": "Ana", "startup_prompt": prompt}]}))
        .expect("text")
}

#[tokio::test]
async fn the_export_is_pulled_in_order_until_the_last_chunk() {
    let office = ScriptedOffice::answering(vec![
        Ok(json!({"data": STANDARD.encode(b"{\"a\":"), "last": false})),
        Ok(json!({"data": STANDARD.encode(b"1}"), "last": true})),
    ]);

    let bytes = download_export(&office, "export-1").await.expect("pulled");

    assert_eq!(bytes, b"{\"a\":1}");
    let sent = office.sent();
    assert_eq!(sent.len(), 2);
    for (index, (kind, fields)) in sent.iter().enumerate() {
        assert_eq!(kind, EXPORT_CHUNK);
        assert_eq!(fields, &json!({"export_id": "export-1", "index": index}));
    }
}

#[tokio::test]
async fn a_refused_export_chunk_ends_the_pull_with_the_refusal_unchanged() {
    let office = ScriptedOffice::answering(vec![
        Ok(json!({"data": STANDARD.encode(b"{"), "last": false})),
        Err(refusal("unknown_export")),
    ]);

    let refused = download_export(&office, "export-1").await;

    assert_eq!(refused, Err(refusal("unknown_export")));
    assert_eq!(office.sent().len(), 2);
}

#[tokio::test]
async fn an_export_chunk_without_its_last_flag_is_a_failure_not_the_end() {
    let office = ScriptedOffice::answering(vec![Ok(json!({"data": STANDARD.encode(b"{}")}))]);

    let failed = download_export(&office, "export-1")
        .await
        .expect_err("no last flag");

    assert_eq!(failed.code, OFFICE_FILE_FAILED);
}

#[tokio::test]
async fn the_import_goes_in_chunks_of_the_chunk_size_in_order() {
    let file: Vec<u8> = (0..(CHUNK_BYTES * 2 + 10))
        .map(|index| u8::try_from(index % 251).expect("byte"))
        .collect();
    let office = ScriptedOffice::answering(vec![
        Ok(json!({"upload_id": "upload-1"})),
        Ok(json!({"upload_id": "upload-1"})),
        Ok(json!({"upload_id": "upload-1"})),
    ]);

    let upload_id = upload_import(&office, &file).await.expect("uploaded");

    assert_eq!(upload_id, "upload-1");
    let sent = office.sent();
    assert_eq!(sent.len(), 3);
    let mut joined = Vec::new();
    for (index, (kind, fields)) in sent.iter().enumerate() {
        assert_eq!(kind, IMPORT_CHUNK);
        assert_eq!(fields["index"], index);
        assert_eq!(fields["last"], index == 2);
        let expected_id = if index == 0 {
            Value::Null
        } else {
            json!("upload-1")
        };
        assert_eq!(fields["upload_id"], expected_id);
        let chunk = STANDARD
            .decode(fields["data"].as_str().expect("data"))
            .expect("base64");
        assert!(chunk.len() <= CHUNK_BYTES);
        joined.extend(chunk);
    }
    assert_eq!(joined, file);
}

#[tokio::test]
async fn the_first_refused_import_chunk_stops_the_upload() {
    let file = vec![b'x'; CHUNK_BYTES * 3];
    let office = ScriptedOffice::answering(vec![
        Ok(json!({"upload_id": "upload-1"})),
        Err(refusal("file_too_large")),
    ]);

    let refused = upload_import(&office, &file).await;

    assert_eq!(refused, Err(refusal("file_too_large")));
    assert_eq!(office.sent().len(), 2);
}

#[tokio::test]
async fn an_empty_file_still_goes_as_one_last_chunk() {
    let office = ScriptedOffice::answering(vec![Ok(json!({"upload_id": "upload-1"}))]);

    upload_import(&office, b"").await.expect("uploaded");

    let sent = office.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1["last"], true);
    assert_eq!(sent[0].1["data"], "");
}

#[tokio::test]
async fn the_preview_joins_every_page_even_of_one_record_larger_than_a_page() {
    let text = text_of_one_large_record();
    let pages = pages_of(&text);
    assert!(pages.len() > 1, "the record spans pages");
    let mut answers = vec![Ok(
        json!({"import_id": "import-1", "counts": {}, "preview_pages": pages.len()}),
    )];
    answers.extend(pages.iter().cloned().map(Ok));
    let office = ScriptedOffice::answering(answers);

    let previewed = preview_import(&office, "upload-1").await.expect("preview");

    assert_eq!(previewed["import_id"], "import-1");
    assert_eq!(
        previewed["preview"],
        serde_json::from_slice::<Value>(&text).expect("text")
    );
    let sent = office.sent();
    assert_eq!(
        sent[0],
        (IMPORT_PREVIEW.to_owned(), json!({"upload_id": "upload-1"}))
    );
    for (index, (kind, fields)) in sent[1..].iter().enumerate() {
        assert_eq!(kind, IMPORT_PREVIEW_PAGE);
        assert_eq!(fields, &json!({"import_id": "import-1", "index": index}));
    }
}

#[tokio::test]
async fn a_preview_from_a_file_of_the_largest_size_joins_into_one_answer() {
    let prompt = "q".repeat(MAX_FILE_BYTES);
    let text = serde_json::to_vec(&json!({ "startup_prompt": prompt })).expect("text");
    let pages = pages_of(&text);
    let mut answers = vec![Ok(
        json!({"import_id": "import-1", "preview_pages": pages.len()}),
    )];
    answers.extend(pages.into_iter().map(Ok));
    let office = ScriptedOffice::answering(answers);

    let previewed = preview_import(&office, "upload-1").await.expect("preview");

    assert_eq!(
        previewed["preview"]["startup_prompt"]
            .as_str()
            .expect("prompt")
            .len(),
        MAX_FILE_BYTES
    );
}

#[tokio::test]
async fn a_refused_preview_comes_back_with_its_record_field_and_reason() {
    let reason = ApiError::new("invalid", "a schedule is not valid").with_fields(Some(
        json!({"record": "schedules[2]", "field": "text", "reason": "control_character"}),
    ));
    let office = ScriptedOffice::answering(vec![Err(reason.clone())]);

    let refused = preview_import(&office, "upload-1").await;

    assert_eq!(refused, Err(reason));
    assert_eq!(office.sent().len(), 1);
}

#[tokio::test]
async fn the_result_takes_its_first_page_from_the_confirm_and_pulls_the_rest() {
    let text = text_of_one_large_record();
    let pages = pages_of(&text);
    let mut answers = vec![Ok(
        json!({"result_pages": pages.len(), "page": pages[0]["page"]}),
    )];
    answers.extend(pages[1..].iter().cloned().map(Ok));
    let office = ScriptedOffice::answering(answers);

    let result = confirm_import(&office, "import-1").await.expect("result");

    assert_eq!(
        result,
        serde_json::from_slice::<Value>(&text).expect("text")
    );
    let sent = office.sent();
    assert_eq!(
        sent[0],
        (IMPORT_CONFIRM.to_owned(), json!({"import_id": "import-1"}))
    );
    for (offset, (kind, fields)) in sent[1..].iter().enumerate() {
        assert_eq!(kind, IMPORT_RESULT_PAGE);
        assert_eq!(
            fields,
            &json!({"import_id": "import-1", "index": offset + 1})
        );
    }
}

#[tokio::test]
async fn a_result_of_one_page_sends_no_page_request() {
    let office = ScriptedOffice::answering(vec![Ok(
        json!({"result_pages": 1, "page": STANDARD.encode(b"{\"counts\":{}}")}),
    )]);

    let result = confirm_import(&office, "import-1").await.expect("result");

    assert_eq!(result, json!({"counts": {}}));
    assert_eq!(office.sent().len(), 1);
}

#[tokio::test]
async fn a_refused_confirm_comes_back_unchanged() {
    let office = ScriptedOffice::answering(vec![Err(refusal("office_not_empty"))]);

    let refused = confirm_import(&office, "import-1").await;

    assert_eq!(refused, Err(refusal("office_not_empty")));
}
