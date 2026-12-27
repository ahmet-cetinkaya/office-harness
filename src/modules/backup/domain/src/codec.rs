// SPDX-License-Identifier: AGPL-3.0-or-later

//! The text form of the export file: pretty JSON in fixed key order (so two
//! exports of one office are equal byte for byte) and a strict reader.

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

use serde::Deserializer;
use serde::de::{DeserializeOwned, DeserializeSeed, IgnoredAny, SeqAccess, Visitor};
use serde_json::error::Category;
use serde_json::value::RawValue;

use crate::format::{
    FORMAT_NAME, FORMAT_VERSION, MAX_FILE_BYTES, MEMORY_VERSION, TEAM_WITHOUT_LEAD_VERSION,
};
use crate::records::{Counts, OfficeDocument};
use crate::refusal::{Refusal, shown_name};

const KNOWN_SECTIONS: [&str; 12] = [
    "format",
    "version",
    "counts",
    "settings",
    "projects",
    "agents",
    "teams",
    "templates",
    "schedules",
    "cards",
    "tasks",
    "task_sessions",
];
/// The section and the count that only a file of `MEMORY_VERSION` has.
const MEMORY_SECTION: &str = "memory_entries";
const COUNTS: &str = "counts";
const DOCUMENT: &str = "document";

/// The top-level keys of the file, each with its value unread.
type Sections<'a> = BTreeMap<String, &'a RawValue>;
const UNLOCATED_FIELD: &str = "(a field of the record)";

/// The file text of a document.
///
/// # Errors
/// A `Refusal` when the document cannot be written as text.
pub fn write(document: &OfficeDocument) -> Result<String, Refusal> {
    let mut text = serde_json::to_string_pretty(document)
        .map_err(|_| Refusal::new(DOCUMENT, "-", "the document could not be written as text"))?;
    text.push('\n');
    Ok(text)
}

/// Refuses a size over `MAX_FILE_BYTES`. The size is a number, not a value of
/// the file.
///
/// # Errors
/// A `Refusal` naming the limit.
pub fn check_size(size_bytes: usize) -> Result<(), Refusal> {
    if size_bytes > MAX_FILE_BYTES {
        return Err(Refusal::new(
            "file",
            "size",
            format!("the file is larger than the limit of {MAX_FILE_BYTES} bytes"),
        ));
    }
    Ok(())
}

/// Reads a file: size, text, header alone, then the strict parse and the
/// count check. The other structural checks are `structural_checks::check`.
///
/// # Errors
/// A `Refusal` for the first thing that is wrong.
pub fn read(bytes: &[u8]) -> Result<OfficeDocument, Refusal> {
    check_size(bytes.len())?;
    let text = std::str::from_utf8(bytes)
        .map_err(|_| Refusal::new("file", "content", "the file is not text"))?;
    let mut sections = read_sections(text)?;
    let version = check_header(&sections)?;
    refuse_unknown_sections(&sections, version)?;
    let document = OfficeDocument {
        format: FORMAT_NAME.to_owned(),
        version,
        counts: read_record(take(&mut sections, COUNTS)?, || COUNTS.to_owned())?,
        settings: read_record(take(&mut sections, "settings")?, || "settings".to_owned())?,
        projects: read_list(&mut sections, "projects")?,
        agents: read_list(&mut sections, "agents")?,
        teams: read_list(&mut sections, "teams")?,
        templates: read_list(&mut sections, "templates")?,
        schedules: read_list(&mut sections, "schedules")?,
        cards: read_list(&mut sections, "cards")?,
        tasks: read_list(&mut sections, "tasks")?,
        task_sessions: read_list(&mut sections, "task_sessions")?,
        memory_entries: if sections.contains_key(MEMORY_SECTION) {
            read_list(&mut sections, MEMORY_SECTION)?
        } else {
            Vec::new()
        },
    };
    check_counts(&document)?;
    check_leads(&document)?;
    check_reviews(&document)?;
    Ok(document)
}

/// The sections of the file as slices of its text: nothing is copied until a
/// record is read into its type, so memory stays near the file size (OD-12).
fn read_sections(text: &str) -> Result<Sections<'_>, Refusal> {
    serde_json::from_str::<Sections<'_>>(text).map_err(|error| match error.classify() {
        Category::Data => Refusal::new(DOCUMENT, "-", "the file is not an office export file"),
        Category::Eof => Refusal::new(DOCUMENT, "-", "the file ends before the document does"),
        Category::Syntax | Category::Io => Refusal::new(
            DOCUMENT,
            "-",
            format!(
                "the file is not JSON (line {}, column {})",
                error.line(),
                error.column()
            ),
        ),
    })
}

/// The header is judged before any other key, so a newer version is refused as
/// a newer version and not as an unknown field.
fn check_header(sections: &Sections<'_>) -> Result<u32, Refusal> {
    let format = sections
        .get("format")
        .and_then(|raw| serde_json::from_str::<String>(raw.get()).ok());
    if format.as_deref() != Some(FORMAT_NAME) {
        return Err(Refusal::new(
            DOCUMENT,
            "format",
            "the file is not an office export file",
        ));
    }
    let Some(version) = sections
        .get("version")
        .and_then(|raw| serde_json::from_str::<u64>(raw.get()).ok())
    else {
        return Err(Refusal::new(
            DOCUMENT,
            "version",
            "the format version is not a whole number",
        ));
    };
    [FORMAT_VERSION, TEAM_WITHOUT_LEAD_VERSION, MEMORY_VERSION]
        .into_iter()
        .find(|known| u64::from(*known) == version)
        .ok_or_else(|| {
            Refusal::new(
                DOCUMENT,
                "version",
                format!(
                    "format version {version}; this build reads {FORMAT_VERSION}, \
                     {TEAM_WITHOUT_LEAD_VERSION}, and {MEMORY_VERSION}"
                ),
            )
        })
}

/// Only the newer versions may hold a team without a lead: in the old one a
/// lead that is not there is a damaged file.
fn check_leads(document: &OfficeDocument) -> Result<(), Refusal> {
    if document.version != FORMAT_VERSION {
        return Ok(());
    }
    match document.teams.iter().position(|team| team.lead.is_none()) {
        Some(index) => Err(Refusal::new(
            format!("teams[{index}]"),
            "lead",
            "missing field",
        )),
        None => Ok(()),
    }
}

/// Only a file of `MEMORY_VERSION` names the memory of a weekly review.
fn check_reviews(document: &OfficeDocument) -> Result<(), Refusal> {
    if document.version == MEMORY_VERSION {
        return Ok(());
    }
    let mut schedules = document.schedules.iter();
    match schedules.position(|schedule| schedule.reviewed_scope.is_some()) {
        Some(index) => Err(Refusal::new(
            format!("schedules[{index}]"),
            "reviewed_scope",
            "unknown field",
        )),
        None => Ok(()),
    }
}

fn refuse_unknown_sections(sections: &Sections<'_>, version: u32) -> Result<(), Refusal> {
    let is_known = |key: &str| {
        KNOWN_SECTIONS.contains(&key) || (key == MEMORY_SECTION && version == MEMORY_VERSION)
    };
    if let Some(key) = sections.keys().find(|key| !is_known(key)) {
        return Err(Refusal::new(DOCUMENT, shown_name(key), "unknown field"));
    }
    // A count is a name and a number, so the name can only be the field.
    let counts_memory = sections
        .get(COUNTS)
        .is_some_and(|counts| counts.get().contains(MEMORY_SECTION));
    if counts_memory && version != MEMORY_VERSION {
        return Err(Refusal::new(COUNTS, MEMORY_SECTION, "unknown field"));
    }
    Ok(())
}

fn take<'a>(sections: &mut Sections<'a>, name: &str) -> Result<&'a RawValue, Refusal> {
    sections
        .remove(name)
        .ok_or_else(|| Refusal::new(DOCUMENT, name, "missing field"))
}

fn read_list<T: DeserializeOwned>(
    sections: &mut Sections<'_>,
    name: &str,
) -> Result<Vec<T>, Refusal> {
    let raw = take(sections, name)?;
    let mut list = serde_json::Deserializer::from_str(raw.get());
    ListSeed {
        name,
        records: PhantomData,
    }
    .deserialize(&mut list)
    .map_err(|_| Refusal::new(DOCUMENT, name, "must be a list"))?
}

fn read_record<T: DeserializeOwned>(
    raw: &RawValue,
    record: impl FnOnce() -> String,
) -> Result<T, Refusal> {
    serde_json::from_str(raw.get()).map_err(|error| refusal_of(&record(), &error))
}

/// Reads a list one record at a time, each from its slice of the text, and
/// stops reading records at the first refusal (the rest is skipped unread).
struct ListSeed<'n, T> {
    name: &'n str,
    records: PhantomData<T>,
}

impl<'de, T: DeserializeOwned> DeserializeSeed<'de> for ListSeed<'_, T> {
    type Value = Result<Vec<T>, Refusal>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de, T: DeserializeOwned> Visitor<'de> for ListSeed<'_, T> {
    type Value = Result<Vec<T>, Refusal>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a list")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Self::Value, A::Error> {
        let mut records = Vec::new();
        while let Some(raw) = items.next_element::<&'de RawValue>()? {
            let index = records.len();
            match read_record(raw, || format!("{}[{index}]", self.name)) {
                Ok(record) => records.push(record),
                Err(refusal) => {
                    while items.next_element::<IgnoredAny>()?.is_some() {}
                    return Ok(Err(refusal));
                }
            }
        }
        Ok(Ok(records))
    }
}

/// A refusal from a parse error. The error text may quote a value of the
/// file, so only the name of an unknown or missing field is taken from it.
fn refusal_of(record: &str, error: &serde_json::Error) -> Refusal {
    let message = error.to_string();
    for (prefix, reason) in [
        ("unknown field `", "unknown field"),
        ("missing field `", "missing field"),
    ] {
        if let Some(rest) = message.strip_prefix(prefix) {
            let name = rest.split("`, ").next().unwrap_or_default();
            let name = name.split_once("` at line ").map_or(name, |(name, _)| name);
            let name = name.strip_suffix('`').unwrap_or(name);
            return Refusal::new(record, shown_name(name), reason);
        }
    }
    Refusal::new(record, UNLOCATED_FIELD, "wrong type or value")
}

fn check_counts(document: &OfficeDocument) -> Result<(), Refusal> {
    let stated = &document.counts;
    let actual = Counts::of(document);
    let pairs = [
        ("projects", stated.projects, actual.projects),
        ("agents", stated.agents, actual.agents),
        ("teams", stated.teams, actual.teams),
        ("templates", stated.templates, actual.templates),
        ("schedules", stated.schedules, actual.schedules),
        ("cards", stated.cards, actual.cards),
        ("tasks", stated.tasks, actual.tasks),
        ("task_sessions", stated.task_sessions, actual.task_sessions),
        (MEMORY_SECTION, stated.memory_entries, actual.memory_entries),
    ];
    match pairs.iter().find(|(_, stated, actual)| stated != actual) {
        Some((name, _, _)) => Err(Refusal::new(
            "counts",
            *name,
            "the count does not match the records of the file",
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
#[path = "codec.tests.rs"]
mod tests;
