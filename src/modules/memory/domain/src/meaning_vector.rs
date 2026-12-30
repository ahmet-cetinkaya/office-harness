// SPDX-License-Identifier: AGPL-3.0-or-later

pub const VECTOR_MAX_VALUES: usize = 4_096;

/// The numbers that a model gave for a text, at length one, so that a product
/// says how near two texts are (0120/FR-007).
#[derive(Debug, Clone, PartialEq)]
pub struct MeaningVector(Vec<f32>);

impl MeaningVector {
    /// `None` for numbers that place nothing: none or too many of them, one
    /// that is not finite, or zeros alone.
    #[must_use]
    pub fn from_numbers(mut numbers: Vec<f32>) -> Option<Self> {
        if numbers.is_empty() || numbers.len() > VECTOR_MAX_VALUES {
            return None;
        }
        let length = numbers
            .iter()
            .map(|number| f64::from(*number).powi(2))
            .sum::<f64>()
            .sqrt();
        if !length.is_finite() || length == 0.0 {
            return None;
        }
        for number in &mut numbers {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a part of a length is at most one"
            )]
            let part = (f64::from(*number) / length) as f32;
            *number = part;
        }
        Some(Self(numbers))
    }

    #[must_use]
    pub fn numbers(&self) -> &[f32] {
        &self.0
    }

    /// Greater is nearer.
    #[must_use]
    pub fn nearness_to(&self, other: &Self) -> f32 {
        self.0
            .iter()
            .zip(&other.0)
            .map(|(one, another)| one * another)
            .sum()
    }
}

#[cfg(test)]
#[path = "meaning_vector.tests.rs"]
mod tests;
