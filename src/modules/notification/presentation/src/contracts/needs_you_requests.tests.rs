// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Value, json};

use super::ReadDocumentRequest;

fn read(body: &Value) -> Result<ReadDocumentRequest, String> {
    ReadDocumentRequest::read(body.as_object().expect("an object"))
}

#[test]
fn a_document_part_is_named_by_the_document_and_an_offset() {
    let request = read(&json!({"document_id": "d1", "offset": 524_288})).expect("read");

    assert_eq!(
        (request.document_id.as_str(), request.offset),
        ("d1", 524_288)
    );
}

#[test]
fn a_missing_or_wrong_field_is_refused() {
    for body in [
        json!({"offset": 0}),
        json!({"document_id": "d1"}),
        json!({"document_id": "d1", "offset": -1}),
        json!({"document_id": "d1", "offset": 0, "path": "x"}),
    ] {
        assert!(read(&body).is_err(), "{body}");
    }
}
