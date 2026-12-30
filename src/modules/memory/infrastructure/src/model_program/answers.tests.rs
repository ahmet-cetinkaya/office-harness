// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use serde_json::json;

use super::*;

fn names(models: &[OfferedModel]) -> Vec<&str> {
    models.iter().map(|model| model.name.as_str()).collect()
}

#[test]
fn a_remote_model_and_a_name_that_is_too_long_are_left_out() {
    let body = json!({"models": [
        {"name": "near", "size": 7, "digest": "d", "capabilities": ["embedding"]},
        {"name": "chat", "capabilities": ["completion"]},
        {"name": "old"},
        {"name": "cloud", "remote_host": "https://example.com", "capabilities": ["embedding"]},
        {"name": "n".repeat(201), "capabilities": ["embedding"]},
        {"name": "", "capabilities": ["embedding"]},
    ]});
    let found = ollama_models(&body).expect("models");
    let found: Vec<_> = found
        .iter()
        .map(|listed| (listed.model.name.as_str(), listed.can_embed))
        .collect();
    assert_eq!(
        found,
        [("near", Some(true)), ("chat", Some(false)), ("old", None)]
    );
    assert!(ollama_models(&json!({"error": "no such path"})).is_none());
    assert!(ollama_models(&json!({"models": [{"key": "a", "type": "embedding"}]})).is_none());
    let both = json!({"models": [{"name": "bge", "capabilities": ["completion"]}],
                      "data": [{"id": "bge"}]});
    assert!(ollama_models(&both).is_none());
}

#[test]
fn the_other_programs_name_their_models_in_their_own_way() {
    let body = json!({"models": [
        {"type": "llm", "key": "chat"},
        {"type": "embedding", "key": "near", "size_bytes": 7},
    ]});
    let models = lm_studio_models(&body).expect("models");
    assert_eq!(names(&models), ["near"]);
    assert_eq!(models[0].size_bytes, Some(7));

    let many: Vec<Value> = (0..201)
        .map(|number| json!({"id": format!("m{number}")}))
        .collect();
    let models = other_models(&json!({"data": many})).expect("models");
    assert_eq!(models.len(), MODEL_CAP);
    assert!(other_models(&json!({"models": []})).is_none());
}

fn answer_of(rows: &[(u64, Value)]) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|(index, numbers)| json!({"index": index, "embedding": numbers}))
        .collect();
    json!({"data": rows})
}

#[test]
fn the_vectors_stand_in_the_order_of_the_texts() {
    let body = answer_of(&[(1, json!([0.0, 2.0])), (0, json!([3.0, 0.0]))]);
    let found = vectors(&body, 2, Some(2)).expect("vectors");
    let numbers: Vec<&[f32]> = found
        .iter()
        .map(|vector| vector.as_ref().expect("vector").numbers())
        .collect();
    assert_eq!(numbers, [[1.0, 0.0], [0.0, 1.0]]);
}

#[test]
fn one_text_without_a_vector_leaves_the_others() {
    for nothing in [json!([0, 0]), json!([null, 1]), json!([1e300, 1])] {
        let body = answer_of(&[(0, nothing.clone()), (1, json!([1, 0]))]);
        let found = vectors(&body, 2, None).expect("vectors");
        assert!(found[0].is_none() && found[1].is_some(), "{nothing}");
        assert!(vectors(&answer_of(&[(0, nothing)]), 1, None).is_err());
    }
}

#[test]
fn an_answer_that_breaks_a_rule_is_not_used() {
    let long = json!(vec![1; VECTOR_MAX_VALUES + 1]);
    for (body, texts) in [
        (json!({}), 1),
        (answer_of(&[]), 1),
        (answer_of(&[(0, json!([1])), (1, json!([1]))]), 1),
        (answer_of(&[(0, json!([1])), (0, json!([1]))]), 2),
        (answer_of(&[(1, json!([1]))]), 1),
        (answer_of(&[(0, json!([1])), (1, json!([1, 2]))]), 2),
        (answer_of(&[(0, json!("AAAA"))]), 1),
        (answer_of(&[(0, long)]), 1),
    ] {
        assert_eq!(vectors(&body, texts, None), Err(ProgramFault::Unusable));
    }
    let body = answer_of(&[(0, json!([1, 2]))]);
    assert_eq!(vectors(&body, 1, Some(3)), Err(ProgramFault::Unusable));
}
