// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one line that the office types for an answer from the person: a
//! heading that says what the answer replies to, one space, and the answer
//! text (0055/FR-004).

use std::fmt::Write as _;

use kernel::visible_text;

use crate::services::report_rules::ReportKind;

/// How many characters of the stored report text the heading quotes.
pub const QUOTE_MAX_CHARS: usize = 200;

const QUOTE_CUT_MARK: char = '\u{2026}';
const HEADING_WITHOUT_REPORT: &str = "[answer from the person]";

/// Characters that could end the heading early or imitate an escape, each
/// written as its `\uXXXX` code after the cut.
const ESCAPED_IN_QUOTE: [char; 3] = ['\\', '"', ']'];

/// A calendar day in the server's local time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// The moment, in the server's local time, at which the office accepted the
/// quoted report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMoment {
    pub date: LocalDate,
    pub hour: u8,
    pub minute: u8,
}

/// The report that the answer replies to, as the item stores it.
#[derive(Debug, Clone, Copy)]
pub struct QuotedReport<'a> {
    pub kind: ReportKind,
    pub text: &'a str,
    pub accepted_at: LocalMoment,
}

/// The line to type: the heading, one space, and the answer text with each
/// bidirectional format character in its visible form.
#[must_use]
pub fn answer_line(quoted: Option<QuotedReport<'_>>, text: &str, today: LocalDate) -> String {
    let heading = quoted.map_or_else(
        || HEADING_WITHOUT_REPORT.to_owned(),
        |report| heading_with_report(report, today),
    );
    format!("{heading} {}", visible_text(text))
}

fn heading_with_report(report: QuotedReport<'_>, today: LocalDate) -> String {
    format!(
        "[answer from the person to your {} report of {}: \"{}\"]",
        report.kind,
        time_of(report.accepted_at, today),
        quote_of(report.text),
    )
}

/// The clock time of the moment, with its date when that day is not `today`.
#[must_use]
pub fn time_of(moment: LocalMoment, today: LocalDate) -> String {
    let clock = format!("{:02}:{:02}", moment.hour, moment.minute);
    if moment.date == today {
        return clock;
    }
    let LocalDate { year, month, day } = moment.date;
    format!("{clock} on {year:04}-{month:02}-{day:02}")
}

/// Cuts first, then escapes, so a cut never splits an escape. The heading is
/// typed into a terminal, so a line break of the report becomes its sign.
fn quote_of(report_text: &str) -> String {
    let report_text = visible_text(report_text);
    let mut quote = String::new();
    for character in report_text.chars().take(QUOTE_MAX_CHARS) {
        if ESCAPED_IN_QUOTE.contains(&character) {
            // Writing into a String cannot fail.
            let _ = write!(quote, "\\u{:04X}", u32::from(character));
        } else {
            quote.push(character);
        }
    }
    if report_text.chars().nth(QUOTE_MAX_CHARS).is_some() {
        quote.push(QUOTE_CUT_MARK);
    }
    quote
}

#[cfg(test)]
#[path = "answer_heading.tests.rs"]
mod tests;
