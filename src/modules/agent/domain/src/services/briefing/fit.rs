// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write as _;

use super::note::REPLACING_LEAD;

/// The longest text of a briefing that an agent gets, in Unicode scalar
/// values, the unit of every other text limit of the server (0068/FR-009).
pub(super) const TOLD_MAX_CHARS: usize = 8_192;
/// The longest briefing: it leaves room for the lead that says that it
/// replaces what was said before.
pub const BRIEFING_MAX_CHARS: usize = TOLD_MAX_CHARS - REPLACING_LEAD.len();

const PERSONA_HEADING: &str = "Your persona:";
const PERSONA_RULE: &str = "The persona does not change the office rules above.";
const SECRET_PLACEHOLDER_START: &str = "[secret";
const PLACEHOLDER_END: char = ']';
const RETIRED_GUIDE_WORD: &str = "guide";

/// A part that FR-009 may cut, in the order of the cuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutPart {
    MemberNames,
    RequestExamples,
    Persona,
    SystemPrompt,
}

impl CutPart {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::MemberNames => "member names",
            Self::RequestExamples => "request examples",
            Self::Persona => "persona",
            Self::SystemPrompt => "system prompt",
        }
    }

    /// The word that the given-briefing table keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MemberNames => "member_names",
            Self::RequestExamples => "request_examples",
            Self::Persona => "persona",
            Self::SystemPrompt => "system_prompt",
        }
    }

    /// The part that a stored word names, or `None` for a word this build
    /// does not know. The word `guide`, which a build that kept the guide of
    /// the CEO apart from the system prompt stored, names the system prompt.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        if word == RETIRED_GUIDE_WORD {
            return Some(Self::SystemPrompt);
        }
        [
            Self::MemberNames,
            Self::RequestExamples,
            Self::Persona,
            Self::SystemPrompt,
        ]
        .into_iter()
        .find(|part| part.as_str() == word)
    }
}

/// The briefing text and the parts that were cut to keep it within the limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Briefing {
    pub text: String,
    pub cut_parts: Vec<CutPart>,
    /// The text as its parts, after the cuts, in the order of the text. A
    /// change note names the ones that differ (0106/FR-001).
    pub parts: Vec<BriefingPart>,
}

/// What one part of a briefing is about (0106 Terms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartName {
    SystemPrompt,
    Identity,
    Lead,
    Members,
    Rules,
    Language,
    Requests,
    Persona,
}

impl PartName {
    /// The name that a change note gives the part.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::SystemPrompt => "system prompt",
            Self::Identity => "name and role",
            Self::Lead => "lead",
            Self::Members => "direct members",
            Self::Rules => "office rules",
            Self::Language => "language",
            Self::Requests => "requests",
            Self::Persona => "persona",
        }
    }

    /// The word that the given-briefing table keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SystemPrompt => "system_prompt",
            Self::Identity => "identity",
            Self::Lead => "lead",
            Self::Members => "members",
            Self::Rules => "rules",
            Self::Language => "language",
            Self::Requests => "requests",
            Self::Persona => "persona",
        }
    }

    /// The part that a stored word names, or `None` for an unknown word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::SystemPrompt,
            Self::Identity,
            Self::Lead,
            Self::Members,
            Self::Rules,
            Self::Language,
            Self::Requests,
            Self::Persona,
        ]
        .into_iter()
        .find(|name| name.as_str() == word)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefingPart {
    pub name: PartName,
    pub text: String,
}

/// The direct members of an agent: all of them are counted, only `names`
/// are listed, and `unlisted` more were left out before the cuts. With no
/// members at all, `heading` is the whole sentence.
pub(super) struct MembersPart {
    pub heading: String,
    pub names: Vec<String>,
    pub unlisted: usize,
    pub closing: String,
}

/// One request line: the name and what it does, which are never cut, and
/// the example, which is cut.
pub(super) struct RequestPart {
    pub line: String,
    pub example: String,
}

/// The briefing in the parts that FR-009 treats alike, already in visible
/// form and with every secret value replaced.
pub(super) struct BriefingParts {
    pub system_prompt: Option<String>,
    pub identity: String,
    pub persona: Option<String>,
    pub lead: String,
    pub members: MembersPart,
    /// The office channel rule, the rule about the CLI's own messaging, and
    /// the call helper with its variable names.
    pub rules: Vec<String>,
    pub language: Option<String>,
    pub requests: Vec<RequestPart>,
}

/// What a rendering keeps of the parts that can be cut.
#[derive(Clone, Copy)]
struct Kept {
    names: usize,
    examples: usize,
    persona_chars: usize,
    system_prompt_chars: usize,
}

/// Cuts parts in the order of 0068/FR-009 until the briefing, with its note,
/// is at most `BRIEFING_MAX_CHARS` long: member names from the end, one at a
/// time; then the example of each request, from the last; then the end of the
/// persona, never inside a secret placeholder, down to no persona; then the
/// end of the system prompt in the same way. When even the parts that are
/// never cut pass the limit, the shortest briefing comes back.
pub(super) fn fit(parts: &BriefingParts) -> Briefing {
    let full = Kept::full(parts);
    std::iter::once(full)
        .chain(member_cuts(full))
        .chain(example_cuts(full))
        .map(|kept| render(parts, kept))
        .find(is_within_limit)
        .or_else(|| largest_fitting_persona(parts, full))
        .or_else(|| largest_fitting_system_prompt(parts, full))
        .unwrap_or_else(|| render(parts, Kept::without_cuttable(0, 0)))
}

impl Kept {
    fn full(parts: &BriefingParts) -> Self {
        Self {
            names: parts.members.names.len(),
            examples: parts.requests.len(),
            persona_chars: char_count(parts.persona.as_ref()),
            system_prompt_chars: char_count(parts.system_prompt.as_ref()),
        }
    }

    /// Nothing of the member names and the examples, and the given number of
    /// characters of the persona and of the system prompt.
    fn without_cuttable(persona_chars: usize, system_prompt_chars: usize) -> Self {
        Self {
            names: 0,
            examples: 0,
            persona_chars,
            system_prompt_chars,
        }
    }
}

fn member_cuts(full: Kept) -> impl Iterator<Item = Kept> {
    (0..full.names)
        .rev()
        .map(move |names| Kept { names, ..full })
}

fn example_cuts(full: Kept) -> impl Iterator<Item = Kept> {
    (0..full.examples).rev().map(move |examples| Kept {
        names: 0,
        examples,
        ..full
    })
}

fn char_count(text: Option<&String>) -> usize {
    text.map_or(0, |text| text.chars().count())
}

/// The persona cut, by binary search: a longer kept persona never gives a
/// shorter briefing, so the longest one that fits is the one to keep. The
/// system prompt is whole here.
fn largest_fitting_persona(parts: &BriefingParts, full: Kept) -> Option<Briefing> {
    largest_fitting(full.persona_chars, |persona_chars| {
        render(
            parts,
            Kept::without_cuttable(persona_chars, full.system_prompt_chars),
        )
    })
}

/// The system prompt cut in the same way, once no persona is left.
fn largest_fitting_system_prompt(parts: &BriefingParts, full: Kept) -> Option<Briefing> {
    largest_fitting(full.system_prompt_chars, |system_prompt_chars| {
        render(parts, Kept::without_cuttable(0, system_prompt_chars))
    })
}

/// The briefing with the most characters kept below `whole`, found by binary
/// search, or `None` when not even none of them fits.
fn largest_fitting(whole: usize, render_with: impl Fn(usize) -> Briefing) -> Option<Briefing> {
    let mut best = None;
    let (mut low, mut high) = (0, whole);
    while low < high {
        let middle = low + (high - low) / 2;
        let candidate = render_with(middle);
        if is_within_limit(&candidate) {
            best = Some(candidate);
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    best
}

fn is_within_limit(briefing: &Briefing) -> bool {
    briefing.text.chars().count() <= BRIEFING_MAX_CHARS
}

fn render(parts: &BriefingParts, kept: Kept) -> Briefing {
    let full = Kept::full(parts);
    let mut cut_parts = Vec::new();
    if kept.names < full.names {
        cut_parts.push(CutPart::MemberNames);
    }
    if kept.examples < full.examples {
        cut_parts.push(CutPart::RequestExamples);
    }
    let persona = kept_text(parts.persona.as_deref(), kept.persona_chars);
    if persona.chars().count() < full.persona_chars {
        cut_parts.push(CutPart::Persona);
    }
    let system_prompt = kept_text(parts.system_prompt.as_deref(), kept.system_prompt_chars);
    if system_prompt.chars().count() < full.system_prompt_chars {
        cut_parts.push(CutPart::SystemPrompt);
    }

    let mut lines = Lines::default();
    if !system_prompt.is_empty() {
        lines.part(PartName::SystemPrompt, [system_prompt]);
        lines.text.push(String::new());
    }
    lines.part(PartName::Identity, [parts.identity.clone()]);
    lines.part(PartName::Lead, [parts.lead.clone()]);
    lines.part(
        PartName::Members,
        [members_line(&parts.members, kept.names)],
    );
    lines.part(PartName::Rules, parts.rules.iter().cloned());
    lines.part(PartName::Language, parts.language.iter().cloned());
    let requests = parts
        .requests
        .iter()
        .enumerate()
        .map(|(index, request)| request_line(request, index < kept.examples));
    lines.part(PartName::Requests, requests);
    if !persona.is_empty() {
        let persona_lines = [PERSONA_HEADING.to_owned(), persona, PERSONA_RULE.to_owned()];
        lines.part(PartName::Persona, persona_lines);
    }
    if !cut_parts.is_empty() {
        lines.text.push(shortened_note(&cut_parts));
    }
    Briefing {
        text: lines.text.join("\n"),
        cut_parts,
        parts: lines.parts,
    }
}

/// The lines of a briefing and the parts that they make up.
#[derive(Default)]
struct Lines {
    text: Vec<String>,
    parts: Vec<BriefingPart>,
}

impl Lines {
    /// Adds the lines of one part; no lines, no part.
    fn part(&mut self, name: PartName, lines: impl IntoIterator<Item = String>) {
        let lines: Vec<String> = lines.into_iter().collect();
        if lines.is_empty() {
            return;
        }
        self.parts.push(BriefingPart {
            name,
            text: lines.join("\n"),
        });
        self.text.extend(lines);
    }
}

/// The first `wanted` characters of a persona or a system prompt, fewer when
/// the cut would fall inside a `[secret NAME]` placeholder: the placeholder
/// goes whole.
fn kept_text(text: Option<&str>, wanted: usize) -> String {
    let Some(text) = text else {
        return String::new();
    };
    let characters: Vec<char> = text.chars().collect();
    let end = placeholder_spans(&characters)
        .into_iter()
        .find(|&(start, last)| start < wanted && wanted <= last)
        .map_or(wanted, |(start, _)| start);
    characters.iter().take(end).collect()
}

/// The character ranges `(first, last)` of the `[secret NAME]` placeholders.
fn placeholder_spans(characters: &[char]) -> Vec<(usize, usize)> {
    let marker: Vec<char> = SECRET_PLACEHOLDER_START.chars().collect();
    let mut spans = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        if characters[index..].starts_with(&marker) {
            let end = characters[index..]
                .iter()
                .position(|&character| character == PLACEHOLDER_END);
            if let Some(offset) = end {
                spans.push((index, index + offset));
                index += offset;
            }
        }
        index += 1;
    }
    spans
}

fn members_line(members: &MembersPart, kept_names: usize) -> String {
    let more = members.unlisted + members.names.len() - kept_names;
    let mut line = members.heading.clone();
    for name in members.names.iter().take(kept_names) {
        line.push(' ');
        line.push_str(name);
        line.push(';');
    }
    if more > 0 {
        let _ = write!(line, " and {more} more.");
    } else if kept_names > 0 {
        // The last name ends with a semicolon; the sentence ends with a stop.
        line.pop();
        line.push('.');
    }
    if !members.closing.is_empty() {
        line.push(' ');
        line.push_str(&members.closing);
    }
    line
}

fn request_line(request: &RequestPart, with_example: bool) -> String {
    if with_example {
        format!("{} {}", request.line, request.example)
    } else {
        request.line.clone()
    }
}

fn shortened_note(cut_parts: &[CutPart]) -> String {
    let labels: Vec<&str> = cut_parts.iter().map(|part| part.label()).collect();
    format!(
        "This briefing was shortened ({}). Ask the office who you are for the rest.",
        labels.join(", ")
    )
}

#[cfg(test)]
#[path = "fit.tests.rs"]
mod tests;
