// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the answers of the model programs. Every rule of 0120/FR-007 about
//! them is here.

use memory_domain::{MeaningVector, OfferedModel, VECTOR_MAX_VALUES};
use serde_json::Value;

use super::connection::ProgramFault;

const MODEL_CAP: usize = 200;
const MODEL_NAME_MAX_CHARS: usize = 200;
const CAN_EMBED: &str = "embedding";

/// A model of Ollama. An older version does not say what a model can do.
pub(super) struct OllamaModel {
    pub model: OfferedModel,
    pub can_embed: Option<bool>,
}

/// `None` when this is no answer of Ollama. A model that runs on another host
/// is left out.
pub(super) fn ollama_models(body: &Value) -> Option<Vec<OllamaModel>> {
    let models = body.get("models")?.as_array()?;
    // LM Studio has this field too, for models with a key and without a name.
    // A program with the common interface can answer here with both lists, and
    // then says of no model that it can embed.
    let is_other = body.get("data").is_some();
    if is_other || models.iter().any(|model| model.get("name").is_none()) {
        return None;
    }
    let local = models.iter().filter(|model| !runs_elsewhere(model));
    Some(
        local
            .filter_map(|model| {
                Some(OllamaModel {
                    model: OfferedModel {
                        name: usable_name(model.get("name")?)?,
                        size_bytes: model.get("size").and_then(Value::as_u64),
                        digest: model
                            .get("digest")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                    },
                    can_embed: can_embed(model),
                })
            })
            .take(MODEL_CAP)
            .collect(),
    )
}

pub(super) fn runs_elsewhere(model: &Value) -> bool {
    ["remote_host", "remote_model"].iter().any(|field| {
        model
            .get(field)
            .and_then(Value::as_str)
            .is_some_and(|host| !host.is_empty())
    })
}

/// `None` when the answer does not tell.
pub(super) fn can_embed(model: &Value) -> Option<bool> {
    let capabilities = model.get("capabilities")?.as_array()?;
    Some(
        capabilities
            .iter()
            .any(|capability| capability.as_str() == Some(CAN_EMBED)),
    )
}

/// `None` when this is no answer of LM Studio.
pub(super) fn lm_studio_models(body: &Value) -> Option<Vec<OfferedModel>> {
    let models = body.get("models")?.as_array()?;
    Some(
        models
            .iter()
            .filter(|model| model.get("type").and_then(Value::as_str) == Some(CAN_EMBED))
            .filter_map(|model| {
                Some(OfferedModel {
                    name: usable_name(model.get("key")?)?,
                    size_bytes: model.get("size_bytes").and_then(Value::as_u64),
                    digest: None,
                })
            })
            .take(MODEL_CAP)
            .collect(),
    )
}

/// `None` when this is no answer of a program with the common interface.
pub(super) fn other_models(body: &Value) -> Option<Vec<OfferedModel>> {
    let models = body.get("data")?.as_array()?;
    Some(
        models
            .iter()
            .filter_map(|model| {
                Some(OfferedModel {
                    name: usable_name(model.get("id")?)?,
                    size_bytes: None,
                    digest: None,
                })
            })
            .take(MODEL_CAP)
            .collect(),
    )
}

fn usable_name(name: &Value) -> Option<String> {
    let name = name.as_str()?;
    let is_usable = !name.is_empty() && name.chars().count() <= MODEL_NAME_MAX_CHARS;
    is_usable.then(|| name.to_owned())
}

/// One vector for each text, in the order of the texts; none for a text whose
/// numbers place nothing. An answer that places no text at all, or that breaks
/// another rule, is not used.
pub(super) fn vectors(
    body: &Value,
    texts: usize,
    kept_length: Option<usize>,
) -> Result<Vec<Option<MeaningVector>>, ProgramFault> {
    let rows = body
        .get("data")
        .and_then(Value::as_array)
        .filter(|rows| rows.len() == texts)
        .ok_or(ProgramFault::Unusable)?;
    let mut length = kept_length;
    let mut by_text: Vec<Option<Option<MeaningVector>>> = vec![None; texts];
    for row in rows {
        let place = row
            .get("index")
            .and_then(Value::as_u64)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| by_text.get_mut(index))
            .filter(|place| place.is_none())
            .ok_or(ProgramFault::Unusable)?;
        let numbers = row
            .get("embedding")
            .and_then(Value::as_array)
            .ok_or(ProgramFault::Unusable)?;
        if numbers.len() > VECTOR_MAX_VALUES
            || *length.get_or_insert(numbers.len()) != numbers.len()
        {
            return Err(ProgramFault::Unusable);
        }
        *place = Some(vector_of(numbers));
    }
    let vectors: Vec<Option<MeaningVector>> = by_text.into_iter().flatten().collect();
    if vectors.iter().all(Option::is_none) {
        return Err(ProgramFault::Unusable);
    }
    Ok(vectors)
}

/// A number that is too great for the kept form becomes infinite, which no
/// vector holds.
fn vector_of(numbers: &[Value]) -> Option<MeaningVector> {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the kept form has 32 bits, as the models have"
    )]
    let numbers: Option<Vec<f32>> = numbers
        .iter()
        .map(|number| number.as_f64().map(|number| number as f32))
        .collect();
    MeaningVector::from_numbers(numbers?)
}

#[cfg(test)]
#[path = "answers.tests.rs"]
mod tests;
