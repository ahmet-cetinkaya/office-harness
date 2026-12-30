// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, RwLock};

use kernel::{StreamRedactor, TextRedactor};
use secret_domain::{SecretName, SecretValue};
use zeroize::Zeroizing;

/// One value to replace and the placeholder that stands for it.
#[derive(Clone)]
struct Pattern {
    value: Zeroizing<Vec<u8>>,
    placeholder: Vec<u8>,
}

impl Pattern {
    fn of(name: &SecretName, value: &SecretValue) -> Self {
        Self {
            value: Zeroizing::new(value.reveal().as_bytes().to_vec()),
            placeholder: placeholder_of(name),
        }
    }

    fn can_start_with(&self, byte: u8) -> bool {
        self.value.first() == Some(&byte) || self.placeholder.first() == Some(&byte)
    }
}

fn placeholder_of(name: &SecretName) -> Vec<u8> {
    format!("[secret {name}]").into_bytes()
}

type Patterns = Arc<PatternSet>;

/// The patterns of one moment, the longest value first.
#[derive(Default)]
struct PatternSet {
    longest_first: Vec<Arc<Pattern>>,
    /// For each byte, the patterns whose value or placeholder starts with it,
    /// in the same order. Most bytes of a text start none, so a scan compares
    /// little; no byte has an entry while no value is known.
    starting_with: Vec<Vec<Arc<Pattern>>>,
}

impl PatternSet {
    fn new(mut patterns: Vec<Pattern>) -> Self {
        patterns.sort_by_key(|pattern| std::cmp::Reverse(pattern.value.len()));
        let longest_first: Vec<_> = patterns.into_iter().map(Arc::new).collect();
        let starting_with = (0..=u8::MAX)
            .map(|byte| {
                longest_first
                    .iter()
                    .filter(|pattern| pattern.can_start_with(byte))
                    .cloned()
                    .collect()
            })
            .collect();
        Self {
            longest_first,
            starting_with,
        }
    }

    fn is_empty(&self) -> bool {
        self.longest_first.is_empty()
    }

    fn iter(&self) -> impl Iterator<Item = &Pattern> {
        self.longest_first.iter().map(Arc::as_ref)
    }

    fn starting_with(&self, byte: u8) -> &[Arc<Pattern>] {
        self.starting_with
            .get(usize::from(byte))
            .map_or(&[], Vec::as_slice)
    }
}

/// What the redactor replaced before a change of a secret.
pub struct KnownBefore(Patterns);

/// Replaces the exact value of every secret by `[secret NAME]` in the text and
/// the output that the office stores or sends (0026/FR-012). It holds the
/// values open in memory, in buffers that clear when they drop; `replace_all`
/// swaps them at each change. The longest value is tried first, so a value
/// that holds another one is replaced whole. A value that is a part of the
/// placeholder of a known name stays, so a second replacement of a text
/// changes nothing (0096/FR-002).
#[derive(Default)]
pub struct SecretRedactor {
    patterns: Arc<RwLock<Patterns>>,
}

impl SecretRedactor {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the values the redactor knows.
    pub fn replace_all(&self, values: &[(SecretName, SecretValue)]) {
        self.know(values.iter().map(|(name, value)| (name, value)), &[]);
    }

    /// Replaces the values the redactor knows by `values`, and keeps what it
    /// knows of the `unreadable` secrets: they are still stored, so their
    /// values still count (0096 D8).
    pub(crate) fn know<'values>(
        &self,
        values: impl Iterator<Item = (&'values SecretName, &'values SecretValue)>,
        unreadable: &[SecretName],
    ) {
        let unreadable: Vec<_> = unreadable.iter().map(placeholder_of).collect();
        let known = current(&self.patterns);
        let still_stored = known
            .iter()
            .filter(|pattern| unreadable.contains(&pattern.placeholder))
            .cloned();
        self.keep(
            values
                .map(|(name, value)| Pattern::of(name, value))
                .chain(still_stored)
                .collect(),
        );
    }

    /// Replaces these values from now on besides the ones that it knows, and
    /// gives what it knew. A change of a secret takes this first, so a text
    /// that arrives while the stored texts change is replaced too (0096/FR-002).
    #[must_use]
    pub fn also_know<'values>(
        &self,
        values: impl Iterator<Item = (&'values SecretName, &'values SecretValue)>,
    ) -> KnownBefore {
        let known = current(&self.patterns);
        self.keep(
            known
                .iter()
                .cloned()
                .chain(values.map(|(name, value)| Pattern::of(name, value)))
                .collect(),
        );
        KnownBefore(known)
    }

    /// Takes back what `also_know` added, after a change that failed.
    pub fn go_back_to(&self, before: KnownBefore) {
        self.set(before.0);
    }

    fn keep(&self, patterns: Vec<Pattern>) {
        self.set(Arc::new(PatternSet::new(patterns)));
    }

    fn set(&self, patterns: Patterns) {
        *self
            .patterns
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = patterns;
    }

    /// Whether it can replace the value of this secret.
    #[must_use]
    pub fn knows(&self, name: &SecretName) -> bool {
        let placeholder = placeholder_of(name);
        current(&self.patterns)
            .iter()
            .any(|pattern| pattern.placeholder == placeholder)
    }

    #[must_use]
    pub fn knows_no_value(&self) -> bool {
        current(&self.patterns).is_empty()
    }
}

fn current(patterns: &RwLock<Patterns>) -> Patterns {
    Arc::clone(
        &patterns
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

impl TextRedactor for SecretRedactor {
    fn redact_text(&self, text: &str) -> String {
        let (replaced, _) = scan(&current(&self.patterns), text.as_bytes(), InputEnd::Whole);
        // A value and a placeholder are whole UTF-8 text, so a replacement
        // never cuts a character. Were it ever not so, the text still carries
        // no value: it is never the original.
        String::from_utf8_lossy(&replaced).into_owned()
    }

    fn redact_cut_text(&self, text: &str) -> String {
        let (replaced, begun) = scan(&current(&self.patterns), text.as_bytes(), InputEnd::Cut);
        // What "begun" holds is the start of a value that the cut may have
        // shortened: it is dropped, not kept.
        drop(begun);
        String::from_utf8(replaced).unwrap_or_default()
    }

    fn snapshot(&self) -> Option<Box<dyn TextRedactor>> {
        let fixed = Self {
            patterns: Arc::new(RwLock::new(current(&self.patterns))),
        };
        Some(Box::new(fixed))
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        Box::new(SecretStream {
            patterns: Arc::clone(&self.patterns),
            held: Vec::new(),
        })
    }
}

/// One output stream. The end of a chunk that could be the start of a value
/// waits for the next chunk.
struct SecretStream {
    patterns: Arc<RwLock<Patterns>>,
    held: Vec<u8>,
}

impl StreamRedactor for SecretStream {
    fn push(&mut self, bytes: &[u8]) -> Vec<u8> {
        let patterns = current(&self.patterns);
        if patterns.is_empty() && self.held.is_empty() {
            return bytes.to_vec();
        }
        let mut input = std::mem::take(&mut self.held);
        input.extend_from_slice(bytes);
        let (output, held) = scan(&patterns, &input, InputEnd::Continues);
        self.held = held;
        output
    }

    fn finish(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.held)
    }
}

/// What the end of the input means for a match that is not complete there.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InputEnd {
    /// The text is whole: an unfinished match is plain text.
    Whole,
    /// More input follows: an unfinished match is held for it.
    Continues,
    /// The text was cut: only the start of a value is held, because the rest
    /// of a value may be what the cut took.
    Cut,
}

/// A `[secret NAME]` of a known name that stands in the input. A value that
/// lies wholly inside it is a part of the name and stays (0096 D9). Only a
/// known name counts: the shape alone would let an agent hide a value in it.
struct Standing {
    input_start: usize,
    input_end: usize,
    output_start: usize,
}

/// Replaces each value in `input`. The rest of the input that `end` tells to
/// hold is not output but returned as held.
fn scan(known: &PatternSet, input: &[u8], end: InputEnd) -> (Vec<u8>, Vec<u8>) {
    let mut output = Vec::with_capacity(input.len());
    let mut standing: Option<Standing> = None;
    let mut at = 0;
    while at < input.len() {
        let patterns = known.starting_with(input[at]);
        if patterns.is_empty() {
            output.push(input[at]);
            at += 1;
            continue;
        }
        let rest = &input[at..];
        if standing.as_ref().is_some_and(|name| at >= name.input_end) {
            standing = None;
        }
        if standing.is_none() {
            standing = placeholder_at(patterns, rest).map(|length| Standing {
                input_start: at,
                input_end: at + length,
                output_start: output.len(),
            });
        }
        let protected_end = standing.as_ref().map_or(at, |name| name.input_end);
        if let Some(pattern) = patterns.iter().find(|pattern| {
            rest.starts_with(&pattern.value) && at + pattern.value.len() > protected_end
        }) {
            output.extend_from_slice(&pattern.placeholder);
            at += pattern.value.len();
            standing = None;
            continue;
        }
        if holds(patterns, rest, end) {
            // The next chunk is read from the start of the placeholder again,
            // so what stands inside it stays protected.
            let from = match standing {
                Some(name) if end == InputEnd::Continues => {
                    output.truncate(name.output_start);
                    name.input_start
                }
                _ => at,
            };
            return (output, input[from..].to_vec());
        }
        output.push(input[at]);
        at += 1;
    }
    (output, Vec::new())
}

/// The length of the placeholder of a known name that `rest` starts with.
fn placeholder_at(patterns: &[Arc<Pattern>], rest: &[u8]) -> Option<usize> {
    patterns
        .iter()
        .find(|pattern| rest.starts_with(&pattern.placeholder))
        .map(|pattern| pattern.placeholder.len())
}

fn holds(patterns: &[Arc<Pattern>], rest: &[u8], end: InputEnd) -> bool {
    let begins = |whole: &[u8]| rest.len() < whole.len() && whole.starts_with(rest);
    match end {
        InputEnd::Whole => false,
        InputEnd::Continues => patterns
            .iter()
            .any(|pattern| begins(&pattern.value) || begins(&pattern.placeholder)),
        InputEnd::Cut => patterns.iter().any(|pattern| begins(&pattern.value)),
    }
}

#[cfg(test)]
#[path = "redactor.tests.rs"]
mod tests;
