// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Query, Reach};

/// The kind of a model program: it decides how the office asks for its models
/// (0120/FR-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelProgram {
    Ollama,
    LmStudio,
    /// Another one with the common embeddings interface.
    Other,
}

impl ModelProgram {
    pub const ALL: [Self; 3] = [Self::Ollama, Self::LmStudio, Self::Other];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ollama => "ollama",
            Self::LmStudio => "lm_studio",
            Self::Other => "other",
        }
    }

    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|program| program.as_str() == text)
    }
}

/// A model that a program offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedModel {
    pub name: String,
    pub size_bytes: Option<u64>,
    /// What the program calls the content of the model.
    pub digest: Option<String>,
}

/// The program at an address and its models that can embed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub program: ModelProgram,
    pub reach: Reach,
    pub models: Vec<OfferedModel>,
}

/// What a family of models wants to read before a text, from the maker's
/// description of the model (0120/FR-005).
struct ModelFamily {
    name_start: &'static str,
    before_query: &'static str,
    entry_form: EntryForm,
}

#[derive(Clone, Copy)]
enum EntryForm {
    /// The title, a line break, and the text, after these words.
    Plain(&'static str),
    /// `title: <title> | text: <text>`.
    Labelled,
}

const FAMILIES: [ModelFamily; 4] = [
    ModelFamily {
        name_start: "embeddinggemma",
        before_query: "task: search result | query: ",
        entry_form: EntryForm::Labelled,
    },
    ModelFamily {
        name_start: "nomic-embed-text",
        before_query: "search_query: ",
        entry_form: EntryForm::Plain("search_document: "),
    },
    ModelFamily {
        name_start: "qwen3-embedding",
        before_query: "Instruct: Given a search query, retrieve relevant notes\nQuery: ",
        entry_form: EntryForm::Plain(""),
    },
    ModelFamily {
        name_start: "mxbai-embed-large",
        before_query: "Represent this sentence for searching relevant passages: ",
        entry_form: EntryForm::Plain(""),
    },
];
/// What LM Studio puts before the name of a model.
const EMBEDDING_PREFIX: &str = "text-embedding-";

/// The text of an entry as this model wants it.
#[must_use]
pub fn entry_text(model: &str, title: &str, text: &str) -> String {
    match family_of(model).map_or(EntryForm::Plain(""), |family| family.entry_form) {
        EntryForm::Plain(before) => format!("{before}{title}\n{text}"),
        EntryForm::Labelled => format!("title: {title} | text: {text}"),
    }
}

/// The text of a search as this model wants it.
#[must_use]
pub fn query_text(model: &str, query: &Query) -> String {
    let before = family_of(model).map_or("", |family| family.before_query);
    format!("{before}{}", query.text())
}

/// The name counts without the publisher before it.
fn family_of(model: &str) -> Option<&'static ModelFamily> {
    let name = model.to_lowercase();
    let name = name.rsplit('/').next().unwrap_or_default();
    let name = name.strip_prefix(EMBEDDING_PREFIX).unwrap_or(name);
    FAMILIES
        .iter()
        .find(|family| name.starts_with(family.name_start))
}

#[cfg(test)]
#[path = "embedding_model.tests.rs"]
mod tests;
