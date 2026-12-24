// SPDX-License-Identifier: AGPL-3.0-or-later

use super::DocumentFormat;

#[test]
fn the_end_of_a_name_in_any_case_gives_the_format() {
    for (name, format) in [
        ("plan.md", Some(DocumentFormat::Markdown)),
        ("docs/Plan.MD", Some(DocumentFormat::Markdown)),
        ("a.b.html", Some(DocumentFormat::Html)),
        ("REPORT.Html", Some(DocumentFormat::Html)),
        ("plan.md.txt", None),
        ("plan.htm", None),
        ("planmd", None),
        ("", None),
    ] {
        assert_eq!(DocumentFormat::of_file_name(name), format, "{name}");
    }
}
