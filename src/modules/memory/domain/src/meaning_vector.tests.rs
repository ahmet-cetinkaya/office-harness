// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

#[test]
fn numbers_that_place_nothing_are_no_vector() {
    for refused in [
        vec![],
        vec![0.0, 0.0],
        vec![1.0, f32::NAN],
        vec![f32::INFINITY],
        vec![1.0; VECTOR_MAX_VALUES + 1],
    ] {
        assert_eq!(MeaningVector::from_numbers(refused), None);
    }
    assert!(MeaningVector::from_numbers(vec![1.0; VECTOR_MAX_VALUES]).is_some());
}

#[test]
fn the_direction_counts_and_not_the_length() {
    let vector = |numbers: &[f32]| MeaningVector::from_numbers(numbers.to_vec()).expect("vector");
    let query = vector(&[3.0, 4.0]);
    assert!((query.nearness_to(&vector(&[30.0, 40.0])) - 1.0).abs() < 1e-6);
    assert!(query.nearness_to(&vector(&[4.0, 3.0])) > query.nearness_to(&vector(&[900.0, 1.0])));
    assert!(vector(&[f32::MAX, f32::MAX]).nearness_to(&query) > 0.9);
}
