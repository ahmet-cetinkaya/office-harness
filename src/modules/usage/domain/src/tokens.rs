// SPDX-License-Identifier: AGPL-3.0-or-later

/// The kinds of tokens that one model call reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Input,
    Output,
    CacheWrite,
    CacheRead,
}

/// The kinds that make up the counted tokens. Cache reads are shown apart.
const COUNTED_KINDS: [TokenKind; 3] = [TokenKind::Input, TokenKind::Output, TokenKind::CacheWrite];

/// The tokens of one model call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TokenCounts {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl TokenCounts {
    #[must_use]
    pub const fn of(self, kind: TokenKind) -> u64 {
        match kind {
            TokenKind::Input => self.input,
            TokenKind::Output => self.output,
            TokenKind::CacheWrite => self.cache_write,
            TokenKind::CacheRead => self.cache_read,
        }
    }

    /// Input plus output plus cache write tokens.
    #[must_use]
    pub fn counted(self) -> u64 {
        COUNTED_KINDS
            .iter()
            .fold(0, |sum, kind| sum.saturating_add(self.of(*kind)))
    }
}

#[cfg(test)]
#[path = "tokens.tests.rs"]
mod tests;
