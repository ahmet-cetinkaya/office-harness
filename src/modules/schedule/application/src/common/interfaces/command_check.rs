// SPDX-License-Identifier: AGPL-3.0-or-later

/// The rules that the person's create of an agent applies to a CLI command.
/// The host passes that validator, so this module copies no rule.
pub trait CommandCheck: Send + Sync {
    /// # Errors
    /// The rule that the command breaks, as the person reads it.
    fn check(&self, command: &str) -> Result<(), &'static str>;
}
