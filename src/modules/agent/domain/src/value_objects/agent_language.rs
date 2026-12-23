// SPDX-License-Identifier: AGPL-3.0-or-later

/// The languages that agents can be told to use with the person (0099), each
/// with its tag and the English name that a briefing shows. The desktop has
/// the same tags in `agent-languages.ts`.
const LANGUAGES: [AgentLanguage; 30] = [
    AgentLanguage::new("ar", "Arabic"),
    AgentLanguage::new("cs", "Czech"),
    AgentLanguage::new("da", "Danish"),
    AgentLanguage::new("de", "German"),
    AgentLanguage::new("el", "Greek"),
    AgentLanguage::new("en", "English"),
    AgentLanguage::new("es", "Spanish"),
    AgentLanguage::new("fa", "Persian"),
    AgentLanguage::new("fi", "Finnish"),
    AgentLanguage::new("fr", "French"),
    AgentLanguage::new("he", "Hebrew"),
    AgentLanguage::new("hi", "Hindi"),
    AgentLanguage::new("hu", "Hungarian"),
    AgentLanguage::new("id", "Indonesian"),
    AgentLanguage::new("it", "Italian"),
    AgentLanguage::new("ja", "Japanese"),
    AgentLanguage::new("ko", "Korean"),
    AgentLanguage::new("nb", "Norwegian"),
    AgentLanguage::new("nl", "Dutch"),
    AgentLanguage::new("pl", "Polish"),
    AgentLanguage::new("pt-BR", "Portuguese (Brazil)"),
    AgentLanguage::new("pt-PT", "Portuguese (Portugal)"),
    AgentLanguage::new("ro", "Romanian"),
    AgentLanguage::new("ru", "Russian"),
    AgentLanguage::new("sv", "Swedish"),
    AgentLanguage::new("tr", "Turkish"),
    AgentLanguage::new("uk", "Ukrainian"),
    AgentLanguage::new("vi", "Vietnamese"),
    AgentLanguage::new("zh-Hans", "Chinese (Simplified)"),
    AgentLanguage::new("zh-Hant", "Chinese (Traditional)"),
];

/// One language of the closed list. A briefing gets its English name and never
/// a text that somebody typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentLanguage {
    tag: &'static str,
    english_name: &'static str,
}

impl AgentLanguage {
    const fn new(tag: &'static str, english_name: &'static str) -> Self {
        Self { tag, english_name }
    }

    /// The language with exactly this tag; `None` for every other text.
    #[must_use]
    pub fn of_tag(tag: &str) -> Option<Self> {
        LANGUAGES.into_iter().find(|language| language.tag == tag)
    }

    #[must_use]
    pub const fn tag(self) -> &'static str {
        self.tag
    }

    #[must_use]
    pub const fn english_name(self) -> &'static str {
        self.english_name
    }
}
