// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn read(rows: &[&str]) -> OpencodeStartScreen {
    OpencodeStartScreen::read(&ScreenView {
        rows: rows.iter().map(|row| (*row).to_owned()).collect(),
        cursor_row: 0,
        cursor_column: 0,
    })
}

const PLACEHOLDER_ROW: &str = "  ┃  Ask anything… \"Fix a TODO in the codebase\"";
const FOOTER_ROW: &str = "  /work:main   shift+tab agents  ctrl+p commands";

#[test]
fn an_input_box_with_a_model_names_a_model() {
    let screen = read(&[
        "",
        PLACEHOLDER_ROW,
        "  ┃",
        "  ┃  Build · Some Model Some Provider",
        "  ╹▀▀▀▀",
        FOOTER_ROW,
    ]);
    assert_eq!(screen, OpencodeStartScreen::NamesAModel);
}

#[test]
fn an_input_box_without_a_model_still_loads() {
    let screen = read(&["", PLACEHOLDER_ROW, "  ┃", "  ┃", "  ╹▀▀▀▀", FOOTER_ROW]);
    assert_eq!(screen, OpencodeStartScreen::Loading);
}

#[test]
fn a_separator_below_the_input_box_names_no_model() {
    let screen = read(&[PLACEHOLDER_ROW, "  ┃", "  ┃", "  ╹▀▀▀▀", "  tip · more"]);
    assert_eq!(screen, OpencodeStartScreen::Loading);
}

#[test]
fn a_blank_screen_still_loads() {
    assert_eq!(read(&["", "   "]), OpencodeStartScreen::Loading);
    assert_eq!(read(&[]), OpencodeStartScreen::Loading);
}

#[test]
fn an_open_session_left_the_start_screen() {
    let screen = read(&["  Hello", "  ┃", "  ┃  Build · Some Model Some Provider"]);
    assert_eq!(screen, OpencodeStartScreen::Left);
}

#[test]
fn an_open_session_that_quotes_the_placeholder_left_the_start_screen() {
    let screen = read(&[
        "  The input box shows \"Ask anything\" first.",
        "  assert!(row.contains(\"Ask anything\"));",
        "",
        "  ┃",
    ]);
    assert_eq!(screen, OpencodeStartScreen::Left);
}
