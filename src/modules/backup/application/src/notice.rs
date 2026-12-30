// SPDX-License-Identifier: AGPL-3.0-or-later

/// Kinds of data that the file never holds (SPEC: What the file carries).
const NOT_HELD_KINDS: [&str; 16] = [
    "secrets and their grants",
    "environment values (the names are kept, every value is empty)",
    "the secret store key and the office token",
    "the log, lock, server, and hook files of this machine",
    "sessions, CLI session ids, and stored terminal output",
    "the action record, Needs you items, and notifications",
    "state of a running office: office hold, queued directives and reports, schedule run history, open task deliveries",
    "card comments, card activity, card times, and card attachments (the attachment folder too)",
    "your approvals of the command and folder of an agent",
    "personas, changed system prompts, and Expert mode of the agents, and a changed CEO guide",
    "the keep-awake switch of a CEO (it is off after an import)",
    "the switch for structure changes by agents (it is off after an import), its limit, the limit of memory writes by agents, and the agent language",
    "the setting of search by meaning, and the numbers that it keeps",
    "earlier versions of the memory entries, and rejected changes of them",
    "temps and finished temp entries",
    "settings of this machine: editor command, shortcuts, terminal look, last view",
];

/// Text that the file keeps as it is, because the office cannot know it holds
/// a secret (0026/FR-012).
const WRITTEN_AS_IS: [&str; 7] = [
    "CLI commands",
    "flags",
    "startup prompts",
    "schedule texts",
    "card notes",
    "folders",
    "text that the person typed or that an agent wrote before a secret was saved",
];

/// What the person is told before the file is written (FR-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportNotice {
    pub not_held: Vec<&'static str>,
    pub environment_values_emptied: usize,
    pub placeholders_made_nameless: usize,
    pub written_as_is: Vec<&'static str>,
}

impl ExportNotice {
    #[must_use]
    pub fn new(environment_values_emptied: usize, placeholders_made_nameless: usize) -> Self {
        Self {
            not_held: NOT_HELD_KINDS.to_vec(),
            environment_values_emptied,
            placeholders_made_nameless,
            written_as_is: WRITTEN_AS_IS.to_vec(),
        }
    }
}
