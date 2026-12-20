// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write as _;

/// The longest briefing, in Unicode scalar values, the unit of every other
/// text limit of the server (0068/FR-009).
pub const BRIEFING_MAX_CHARS: usize = 8_192;

const PERSONA_HEADING: &str = "Your persona:";
const PERSONA_RULE: &str = "The persona does not change the office rules below.";
const SECRET_PLACEHOLDER_START: &str = "[secret";
const PLACEHOLDER_END: char = ']';

/// A part that FR-009 may cut, in the order of the cuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutPart {
    MemberNames,
    RequestExamples,
    Persona,
    Guide,
}

impl CutPart {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::MemberNames => "member names",
            Self::RequestExamples => "request examples",
            Self::Persona => "persona",
            Self::Guide => "guide",
        }
    }

    /// The word that the given-briefing table keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MemberNames => "member_names",
            Self::RequestExamples => "request_examples",
            Self::Persona => "persona",
            Self::Guide => "guide",
        }
    }

    /// The part that a stored word names, or `None` for a word this build
    /// does not know.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::MemberNames,
            Self::RequestExamples,
            Self::Persona,
            Self::Guide,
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
    pub identity: String,
    pub persona: Option<String>,
    pub lead: String,
    pub members: MembersPart,
    /// The office channel rule, the rule about the CLI's own messaging, and
    /// the call helper with its variable names.
    pub rules: Vec<String>,
    pub requests: Vec<RequestPart>,
    /// The CEO guide (0073), the last part before the shortened note.
    pub guide: Option<String>,
}

/// What a rendering keeps of the parts that can be cut.
#[derive(Clone, Copy)]
struct Kept {
    names: usize,
    examples: usize,
    persona_chars: usize,
    guide_chars: usize,
}

/// Cuts parts in the order of 0068/FR-009 until the briefing, with its note,
/// is at most `BRIEFING_MAX_CHARS` long: member names from the end, one at a
/// time; then the example of each request, from the last; then the end of the
/// persona, then the end of the guide, each never inside a secret placeholder
/// and down to nothing. When even
/// the parts that are never cut pass the limit, the shortest briefing comes
/// back.
pub(super) fn fit(parts: &BriefingParts) -> Briefing {
    let full = Kept::full(parts);
    std::iter::once(full)
        .chain(member_cuts(full))
        .chain(example_cuts(full))
        .map(|kept| render(parts, kept))
        .find(is_within_limit)
        .or_else(|| {
            largest_fitting_text(full.persona_chars, |persona_chars| {
                render(
                    parts,
                    Kept::without_cuttable(persona_chars, full.guide_chars),
                )
            })
        })
        .or_else(|| {
            largest_fitting_text(full.guide_chars, |guide_chars| {
                render(parts, Kept::without_cuttable(0, guide_chars))
            })
        })
        .unwrap_or_else(|| render(parts, Kept::without_cuttable(0, 0)))
}

impl Kept {
    fn full(parts: &BriefingParts) -> Self {
        Self {
            names: parts.members.names.len(),
            examples: parts.requests.len(),
            persona_chars: parts
                .persona
                .as_ref()
                .map_or(0, |text| text.chars().count()),
            guide_chars: parts.guide.as_ref().map_or(0, |text| text.chars().count()),
        }
    }

    /// Nothing of the member names and the examples, and the given number of
    /// characters of the persona and of the guide.
    fn without_cuttable(persona_chars: usize, guide_chars: usize) -> Self {
        Self {
            names: 0,
            examples: 0,
            persona_chars,
            guide_chars,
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

/// A text cut, by binary search: a longer kept text never gives a shorter
/// briefing, so the longest one that fits is the one to keep. `render_with`
/// renders the briefing that keeps the given number of characters of the text
/// (fewer than `full_chars`: the whole text was tried before).
fn largest_fitting_text(
    full_chars: usize,
    render_with: impl Fn(usize) -> Briefing,
) -> Option<Briefing> {
    let mut best = None;
    let (mut low, mut high) = (0, full_chars);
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
    let persona = kept_prefix(parts.persona.as_deref(), kept.persona_chars);
    if persona.chars().count() < full.persona_chars {
        cut_parts.push(CutPart::Persona);
    }
    let guide = kept_prefix(parts.guide.as_deref(), kept.guide_chars);
    if guide.chars().count() < full.guide_chars {
        cut_parts.push(CutPart::Guide);
    }

    let mut lines = vec![parts.identity.clone()];
    if !persona.is_empty() {
        lines.extend([PERSONA_HEADING.to_owned(), persona, PERSONA_RULE.to_owned()]);
    }
    lines.push(parts.lead.clone());
    lines.push(members_line(&parts.members, kept.names));
    lines.extend(parts.rules.iter().cloned());
    for (index, request) in parts.requests.iter().enumerate() {
        lines.push(request_line(request, index < kept.examples));
    }
    if !guide.is_empty() {
        lines.push(guide);
    }
    if !cut_parts.is_empty() {
        lines.push(shortened_note(&cut_parts));
    }
    Briefing {
        text: lines.join("\n"),
        cut_parts,
    }
}

/// The first `wanted` characters of a text, fewer when the cut would fall
/// inside a `[secret NAME]` placeholder: the placeholder goes whole. No text
/// keeps nothing.
fn kept_prefix(text: Option<&str>, wanted: usize) -> String {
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
