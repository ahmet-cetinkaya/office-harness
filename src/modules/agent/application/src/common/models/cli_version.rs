// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

/// A CLI's version as three numbers, ordered the way versions order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CliVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl CliVersion {
    #[must_use]
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// The first `N.N.N` in `output`, where `N` is a run of digits; text
    /// around it (a leading `v`, a suffix such as `-beta`) is ignored.
    #[must_use]
    pub fn first_in(output: &str) -> Option<Self> {
        output
            .split(|character: char| !character.is_ascii_digit() && character != '.')
            .find_map(Self::from_token)
    }

    /// The pre-release suffix, with its dash, that follows the first version
    /// in `output` as the CLI printed it, such as `-alpha.2` after
    /// `0.166.0`.
    #[must_use]
    pub fn pre_release_suffix_in(output: &str) -> Option<String> {
        let text = Self::first_in(output)?.to_string();
        let start = output.find(&text)? + text.len();
        let after = &output[start..];
        let is_suffix_character =
            |character: char| character.is_ascii_alphanumeric() || matches!(character, '.' | '-');
        let mut characters = after.chars();
        let begins_suffix = characters.next() == Some('-')
            && characters
                .next()
                .is_some_and(|character| character.is_ascii_alphanumeric());
        begins_suffix.then(|| {
            after
                .chars()
                .take_while(|&c| is_suffix_character(c))
                .collect()
        })
    }

    fn from_token(token: &str) -> Option<Self> {
        let mut numbers = token.trim_matches('.').split('.').map(str::parse::<u64>);
        let major = numbers.next()?.ok()?;
        let minor = numbers.next()?.ok()?;
        let patch = numbers.next()?.ok()?;
        Some(Self::new(major, minor, patch))
    }
}

impl fmt::Display for CliVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
#[path = "cli_version.tests.rs"]
mod tests;
