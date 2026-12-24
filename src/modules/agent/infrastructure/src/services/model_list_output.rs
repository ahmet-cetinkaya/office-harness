// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the models out of what a list command printed (0103). Only names,
//! labels, and levels leave this file; no other text of the output does.

use agent_application::common::models::{ListedModel, ModelListFailure, ModelListProgram};
use agent_domain::services::is_plain_name;
use serde::Deserialize;
use serde_json::Value;

/// `codex` marks each model that its own picker shows with this word.
const CODEX_VISIBLE: &str = "list";
const PROVIDER_COLUMN: &str = "provider";
const MODEL_COLUMN: &str = "model";
/// Longer names and labels are no names.
const MAX_NAME_CHARS: usize = 200;

const NO_MODELS_WORDS: &[&str] = &["no models available", "no models found"];
const NO_CONNECTION_WORDS: &[&str] = &[
    "could not resolve",
    "connection refused",
    "connection error",
    "network error",
    "network is unreachable",
    "unable to connect",
    "failed to connect",
    "fetch failed",
    "dns error",
    "enotfound",
    "econnrefused",
    "eai_again",
    "etimedout",
];

/// What a list command that ended by itself left behind.
#[derive(Debug, Clone, Copy)]
pub struct ListOutput<'a> {
    pub is_success: bool,
    pub stdout: &'a str,
    pub stderr: &'a str,
}

#[derive(Deserialize)]
struct CodexCatalogue {
    models: Vec<Value>,
}

#[derive(Deserialize)]
struct CodexModel {
    slug: String,
    display_name: Option<String>,
    visibility: Option<String>,
    default_reasoning_level: Option<String>,
    #[serde(default)]
    supported_reasoning_levels: Vec<CodexLevel>,
}

#[derive(Deserialize)]
struct CodexLevel {
    effort: String,
}

/// The models of the output, each name once and in the order of the program.
///
/// # Errors
/// Why the output holds none.
pub fn read_models(
    program: ModelListProgram,
    output: &ListOutput<'_>,
) -> Result<Vec<ListedModel>, ModelListFailure> {
    let known = known_failure(program, output);
    if !output.is_success {
        return Err(known.unwrap_or(ModelListFailure::EndedWithError));
    }
    let listed = match program {
        ModelListProgram::Codex => codex_models(output.stdout),
        ModelListProgram::Antigravity => lines_of(output.stdout, agy_model),
        ModelListProgram::Opencode => lines_of(output.stdout, opencode_model),
        ModelListProgram::Pi => pi_models(output.stdout),
    };
    let models = usable(listed.unwrap_or_default());
    if !models.is_empty() {
        return Ok(models);
    }
    Err(known.unwrap_or(if says_no_models(program, output.stdout) {
        ModelListFailure::NoModels
    } else {
        ModelListFailure::Unreadable
    }))
}

/// The reason that the program gave in its own words.
fn known_failure(program: ModelListProgram, output: &ListOutput<'_>) -> Option<ModelListFailure> {
    let says = |words: &[&str]| {
        [output.stdout, output.stderr].iter().any(|text| {
            let text = text.to_lowercase();
            words.iter().any(|word| text.contains(word))
        })
    };
    if says(sign_in_words(program)) {
        return Some(ModelListFailure::NotSignedIn);
    }
    says(NO_CONNECTION_WORDS).then_some(ModelListFailure::NoConnection)
}

const fn sign_in_words(program: ModelListProgram) -> &'static [&'static str] {
    match program {
        ModelListProgram::Codex => &["not logged in"],
        ModelListProgram::Antigravity => &["please sign in", "not signed in"],
        // Both list models without a sign-in; `pi` says that it has none.
        ModelListProgram::Opencode | ModelListProgram::Pi => &[],
    }
}

fn says_no_models(program: ModelListProgram, stdout: &str) -> bool {
    let text = stdout.trim().to_lowercase();
    if program == ModelListProgram::Codex {
        return serde_json::from_str::<CodexCatalogue>(stdout).is_ok_and(|catalogue| {
            catalogue
                .models
                .iter()
                .all(|model| codex_model(model).is_some_and(|model| !is_visible(&model)))
        });
    }
    text.is_empty() || NO_MODELS_WORDS.iter().any(|words| text.contains(words))
}

fn codex_models(stdout: &str) -> Option<Vec<ListedModel>> {
    let catalogue: CodexCatalogue = serde_json::from_str(stdout).ok()?;
    let models = catalogue
        .models
        .iter()
        .filter_map(codex_model)
        .filter(is_visible)
        .map(|model| ListedModel {
            name: model.slug,
            label: model.display_name,
            levels: model
                .supported_reasoning_levels
                .into_iter()
                .map(|level| level.effort)
                .collect(),
            default_level: model.default_reasoning_level,
        });
    Some(models.collect())
}

/// One entry of the catalogue; one that cannot be read is left out.
fn codex_model(entry: &Value) -> Option<CodexModel> {
    CodexModel::deserialize(entry).ok()
}

/// An older catalogue without the mark hides nothing.
fn is_visible(model: &CodexModel) -> bool {
    model
        .visibility
        .as_deref()
        .is_none_or(|visibility| visibility == CODEX_VISIBLE)
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "the readers of one match give the same type"
)]
fn lines_of(stdout: &str, read: impl Fn(&str) -> Option<ListedModel>) -> Option<Vec<ListedModel>> {
    Some(
        stdout
            .lines()
            .filter_map(|line| read(line.trim()))
            .collect(),
    )
}

/// `name (label)`, or a name alone. A single plain word is a heading, such as
/// `Models:`: a model name has a version or a second part.
fn agy_model(line: &str) -> Option<ListedModel> {
    let Some((name, rest)) = line.split_once(char::is_whitespace) else {
        let is_name = line.contains(|character: char| character == '-' || character.is_numeric());
        return is_name.then(|| named(line));
    };
    let label = rest.trim().strip_prefix('(')?.strip_suffix(')')?;
    Some(ListedModel {
        label: Some(label.to_owned()),
        ..named(name)
    })
}

/// `provider/name`.
fn opencode_model(line: &str) -> Option<ListedModel> {
    line.contains('/').then(|| named(line))
}

/// A table whose header names the columns; a name is `provider/model`.
fn pi_models(stdout: &str) -> Option<Vec<ListedModel>> {
    let mut lines = stdout.lines().map(str::split_whitespace);
    let (provider_at, model_at) = lines.find_map(|header| {
        let columns: Vec<&str> = header.collect();
        let position = |name: &str| columns.iter().position(|column| *column == name);
        Some((position(PROVIDER_COLUMN)?, position(MODEL_COLUMN)?))
    })?;
    let models = lines.filter_map(|row| {
        let cells: Vec<&str> = row.collect();
        let (provider, model) = (cells.get(provider_at)?, cells.get(model_at)?);
        Some(named(&format!("{provider}/{model}")))
    });
    Some(models.collect())
}

fn named(name: &str) -> ListedModel {
    ListedModel {
        name: name.to_owned(),
        label: None,
        levels: Vec::new(),
        default_level: None,
    }
}

/// The models whose names a command can hold (FR-004), each name once.
fn usable(listed: Vec<ListedModel>) -> Vec<ListedModel> {
    let mut models: Vec<ListedModel> = Vec::new();
    for mut model in listed {
        if !is_usable(&model.name) || models.iter().any(|known| known.name == model.name) {
            continue;
        }
        model.levels.retain(|level| is_usable(level));
        model.default_level = model
            .default_level
            .filter(|level| model.levels.contains(level));
        model.label = model.label.filter(|label| is_label(label));
        models.push(model);
    }
    models
}

fn is_usable(name: &str) -> bool {
    is_plain_name(name, cfg!(windows)) && name.chars().count() <= MAX_NAME_CHARS
}

fn is_label(label: &str) -> bool {
    !label.trim().is_empty()
        && label.chars().count() <= MAX_NAME_CHARS
        && !label.contains(char::is_control)
}

#[cfg(test)]
#[path = "model_list_output.tests.rs"]
mod tests;
