// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::{CliAdapter, CliAdapters};
use agent_domain::services::program_stem;

use super::agy::AgyAdapter;
use super::claude::ClaudeAdapter;
use super::codex::CodexAdapter;
use super::codex_sessions::AttributionTiming;
use super::gemini::GeminiAdapter;
use super::generic::GenericAdapter;
use super::opencode::OpencodeAdapter;
use super::pi::PiAdapter;

/// Chooses the adapter by the program's name: `agy`, `claude`, `codex`,
/// `gemini`, `opencode`, or `pi`, without folder, extension, or case. Any other program gets
/// the generic adapter.
pub struct CliAdapterRegistry {
    agy: Arc<dyn CliAdapter>,
    claude: Arc<dyn CliAdapter>,
    codex: Arc<dyn CliAdapter>,
    gemini: Arc<dyn CliAdapter>,
    opencode: Arc<dyn CliAdapter>,
    pi: Arc<dyn CliAdapter>,
    generic: Arc<dyn CliAdapter>,
}

impl CliAdapterRegistry {
    #[must_use]
    pub fn new(attribution_timing: AttributionTiming) -> Self {
        Self {
            agy: Arc::new(AgyAdapter::new(attribution_timing)),
            claude: Arc::new(ClaudeAdapter),
            codex: Arc::new(CodexAdapter::new(attribution_timing)),
            gemini: Arc::new(GeminiAdapter),
            opencode: Arc::new(OpencodeAdapter),
            pi: Arc::new(PiAdapter),
            generic: Arc::new(GenericAdapter),
        }
    }
}

impl CliAdapters for CliAdapterRegistry {
    fn for_program(&self, program: &str) -> Arc<dyn CliAdapter> {
        let name = program_stem(program);
        let adapter = match name.as_deref() {
            Some("agy") => &self.agy,
            Some("claude") => &self.claude,
            Some("codex") => &self.codex,
            Some("gemini") => &self.gemini,
            Some("opencode") => &self.opencode,
            Some("pi") => &self.pi,
            _ => &self.generic,
        };
        Arc::clone(adapter)
    }

    fn general(&self) -> Arc<dyn CliAdapter> {
        Arc::clone(&self.generic)
    }
}

#[cfg(test)]
#[path = "registry.tests.rs"]
mod tests;
