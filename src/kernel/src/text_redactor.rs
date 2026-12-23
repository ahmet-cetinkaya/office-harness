// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

/// Replaces what must not be stored or sent, in text and in a stream of
/// output bytes (0026/FR-012). A module takes the trait, so it never names the
/// module that knows what to replace.
pub trait TextRedactor: Send + Sync {
    /// The text with each occurrence replaced. Text with nothing to replace
    /// comes back unchanged.
    fn redact_text(&self, text: &str) -> String;

    /// For text that was cut from a longer one, as a command line is cut to
    /// a display length: a tail that begins an occurrence is dropped, because
    /// the cut may have taken the rest of it.
    fn redact_cut_text(&self, text: &str) -> String {
        self.redact_text(text)
    }

    /// A redactor that keeps replacing what this one replaces now, also after
    /// this one changes; `None` when it never changes. A text that is read
    /// first and replaced later takes it before the read, so a value that is
    /// forgotten in between is still replaced (0096 D10).
    fn snapshot(&self) -> Option<Box<dyn TextRedactor>> {
        None
    }

    /// A redactor for one stream of output, which keeps what it needs between
    /// chunks, so an occurrence split across two chunks is still replaced.
    fn stream(&self) -> Box<dyn StreamRedactor>;
}

/// `redactor` as it is now: what it replaces does not change any more.
#[must_use]
pub fn redactor_of_now(redactor: &Arc<dyn TextRedactor>) -> Arc<dyn TextRedactor> {
    redactor
        .snapshot()
        .map_or_else(|| Arc::clone(redactor), Arc::from)
}

/// One output stream. It may hold back the end of a chunk while that end could
/// be the start of an occurrence; `finish` gives it up, at the end of the
/// stream and when no more output comes for a short time.
pub trait StreamRedactor: Send {
    fn push(&mut self, bytes: &[u8]) -> Vec<u8>;

    /// What `push` still holds back.
    fn finish(&mut self) -> Vec<u8>;
}

/// Replaces nothing.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoRedaction;

impl TextRedactor for NoRedaction {
    fn redact_text(&self, text: &str) -> String {
        text.to_owned()
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        Box::new(PassThrough)
    }
}

struct PassThrough;

impl StreamRedactor for PassThrough {
    fn push(&mut self, bytes: &[u8]) -> Vec<u8> {
        bytes.to_vec()
    }

    fn finish(&mut self) -> Vec<u8> {
        Vec::new()
    }
}
