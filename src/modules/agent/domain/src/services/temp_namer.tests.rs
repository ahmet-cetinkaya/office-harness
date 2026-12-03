// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn name_of(base: &str, existing: &[&str]) -> String {
    temp_name(base, existing.iter().copied())
        .expect("a name")
        .to_string()
}

#[test]
fn the_first_name_ends_in_one() {
    assert_eq!(name_of("Nightly", &[]), "Nightly 1");
}

#[test]
fn the_lowest_free_number_fills_a_gap() {
    assert_eq!(name_of("Nightly", &["Nightly 1", "Nightly 3"]), "Nightly 2");
}

#[test]
fn a_number_that_a_temp_returned_is_taken_again() {
    assert_eq!(name_of("Nightly", &["Nightly 2", "Nightly 3"]), "Nightly 1");
}

#[test]
fn names_of_other_agents_do_not_count() {
    assert_eq!(name_of("Nightly", &["Ana", "Nightly 10"]), "Nightly 1");
}

#[test]
fn numbers_are_compared_without_regard_to_case() {
    assert_eq!(name_of("Nightly", &["NIGHTLY 1"]), "Nightly 2");
}

#[test]
fn a_long_base_is_cut_so_the_name_has_64_characters() {
    let base = "x".repeat(100);

    let name = name_of(&base, &[]);

    assert_eq!(name.chars().count(), 64);
    assert!(name.ends_with("x 1"));
}

#[test]
fn the_cut_leaves_room_for_a_longer_number() {
    let base = "y".repeat(70);
    let ninth = format!("{} 1", "y".repeat(62));

    let name = name_of(&base, &[&ninth]);

    assert_eq!(name, format!("{} 2", "y".repeat(62)));
}

#[test]
fn a_cut_that_ends_in_a_space_loses_it() {
    let base = format!("{} tail", "a".repeat(61));

    assert_eq!(name_of(&base, &[]), format!("{} 1", "a".repeat(61)));
}

#[test]
fn a_blank_base_is_refused() {
    assert!(temp_name("  ", std::iter::empty()).is_err());
}
