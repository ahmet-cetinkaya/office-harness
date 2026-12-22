// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{TextRedactor, visible_text};

const NO_TEXT: &str = "none";

/// The detail of a system prompt record entry: the text in use before and
/// after, each with stored secret values replaced (0026/FR-012) and then in
/// visible form (0015/FR-003), so neither a value nor a control character
/// reaches a reader of the action record (0079 D8).
pub(crate) fn change_detail(
    before: Option<&str>,
    after: Option<&str>,
    redactor: &dyn TextRedactor,
) -> String {
    format!(
        "from {} to {}",
        shown(before, redactor),
        shown(after, redactor)
    )
}

fn shown(text: Option<&str>, redactor: &dyn TextRedactor) -> String {
    text.map_or_else(
        || NO_TEXT.to_owned(),
        |text| format!("\"{}\"", visible_text(&redactor.redact_text(text))),
    )
}
