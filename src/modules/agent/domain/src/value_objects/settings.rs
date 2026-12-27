// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::errors::AgentError;

use super::agent_language::AgentLanguage;
use super::setup_state::parse_setup_state;

const DEFAULT_QUIET_PERIOD_MS: u64 = 5_000;
const DEFAULT_OUTPUT_LINE_LIMIT: u64 = 10_000;
const DEFAULT_STOP_GRACE_MS: u64 = 10_000;
const DEFAULT_FOCUS_SHORTCUT: &str = "Ctrl+Shift+F12";
const DEFAULT_LIMIT_DIRECTIVES_PER_AGENT: u32 = 10;
const DEFAULT_LIMIT_DIRECTIVES_PER_TARGET: u32 = 3;
const DEFAULT_LIMIT_CREATES_PER_AGENT: u32 = 5;
const DEFAULT_LIMIT_LIFECYCLE_PER_AGENT: u32 = 10;
const DEFAULT_LIMIT_REPORTS_PER_AGENT: u32 = 5;
const DEFAULT_LIMIT_SECRET_READS_PER_AGENT: u32 = 20;
const DEFAULT_LIMIT_BOARD_CHANGES_PER_AGENT: u32 = 20;
const DEFAULT_LIMIT_SCHEDULE_CHANGES_PER_AGENT: u32 = 10;
/// Idle sleep is off until the person turns it on (0018 D1).
const DEFAULT_IDLE_SLEEP_MINUTES: u32 = 0;
/// A new own worktree shares the installed packages unless the person turns
/// it off (0021 D10).
const DEFAULT_WORKTREE_DEPENDENCY_LINKS: bool = true;
/// A `claude` session reports its status through hooks unless the person
/// turns it off (0024/FR-024).
const DEFAULT_HOOK_STATUS: bool = true;
/// An agent may read and change schedules unless the person turns it off
/// (0035 D5).
const DEFAULT_AGENTS_MANAGE_SCHEDULES: bool = true;
/// An agent may change the definition of an agent of its subtree unless the
/// person turns it off (0037 D15).
const DEFAULT_AGENTS_EDIT_DEFINITIONS: bool = true;
/// An agent may change the office structure unless the person turns it off
/// (0074 D2).
const DEFAULT_AGENTS_CHANGE_STRUCTURE: bool = true;
/// A CEO that sets up a few teams fits; a loop stops (0074 D3).
const DEFAULT_LIMIT_STRUCTURE_CHANGES_PER_AGENT: u32 = 20;
const DEFAULT_LIMIT_MEMORY_WRITES_PER_AGENT: u32 = 20;

/// The stored texts of an on or off setting (0021 D10).
const SWITCH_ON: &str = "on";
const SWITCH_OFF: &str = "off";

/// The most temp agents the office holds at once, and how long a temp may
/// stay quiet before the office ends it (0020 D2).
const DEFAULT_TEMP_CAP: u32 = 8;
const DEFAULT_TEMP_IDLE_MINUTES: u32 = 30;

/// The most schedules the office holds, on and off (0025 D8).
const DEFAULT_SCHEDULE_CAP: u32 = 50;

/// The most schedules one agent may hold at once (0035 D5).
const DEFAULT_LIMIT_SCHEDULES_PER_AGENT: u32 = 10;

/// The range of a rate limit (0007 D4). The upper bound keeps a typo from
/// turning the limit off.
const LIMIT_MIN: u32 = 1;
const LIMIT_MAX: u32 = 1_000;

/// The range of the limit of structure changes (0074 D3). It is lower than
/// the common range because one change can reach many agents.
const STRUCTURE_CHANGES_MIN: u32 = 1;
const STRUCTURE_CHANGES_MAX: u32 = 100;
const MEMORY_WRITES_MIN: u32 = 1;
const MEMORY_WRITES_MAX: u32 = 100;

/// The range of the idle time in minutes (0018 D1); 0 turns idle sleep off.
const IDLE_SLEEP_OFF: u32 = 0;
const IDLE_SLEEP_MIN: u32 = 5;
const IDLE_SLEEP_MAX: u32 = 1_440;

/// The ranges of the temp settings (0020 D2).
const TEMP_CAP_MIN: u32 = 1;
const TEMP_CAP_MAX: u32 = 100;
const TEMP_IDLE_MINUTES_MIN: u32 = 5;
const TEMP_IDLE_MINUTES_MAX: u32 = 1_440;

/// The range of the schedule cap (0025 D8).
const SCHEDULE_CAP_MIN: u32 = 1;
const SCHEDULE_CAP_MAX: u32 = 200;

/// The range of the schedules one agent may hold (0035 D5).
const SCHEDULES_PER_AGENT_MIN: u32 = 1;
const SCHEDULES_PER_AGENT_MAX: u32 = 50;

/// The longest stored text of one setting, in bytes (0003 data model).
const LAST_VIEW_MAX_BYTES: usize = 1_024;

/// The largest `app_shortcuts` text; every action with long keys fits.
const APP_SHORTCUTS_MAX_BYTES: usize = 4_096;
/// The longest `code_editor` text: a program name or a full path to one.
const CODE_EDITOR_MAX_BYTES: usize = 1_024;

/// The actions of the desktop's shortcut table that `app_shortcuts` may change.
const SHORTCUT_ACTION_IDS: [&str; 6] = [
    "focus",
    "region_next",
    "region_previous",
    "switcher",
    "jump",
    "office_hold",
];

/// The retired actions of earlier shortcut tables that may appear in stored settings.
const RETIRED_SHORTCUT_ACTION_IDS: [&str; 9] = [
    "agent_1", "agent_2", "agent_3", "agent_4", "agent_5", "agent_6", "agent_7", "agent_8",
    "agent_9",
];

/// The largest `terminal_appearance` text; every field at its longest fits.
const TERMINAL_APPEARANCE_MAX_BYTES: usize = 1_024;

/// The longest font family a terminal takes, in characters (0038/FR-002).
const TERMINAL_FONT_FAMILY_MAX_CHARS: usize = 200;

/// The ranges of the terminal text size in pixels and of its line height as a
/// multiple of the size (0038/FR-002).
const TERMINAL_FONT_SIZE_MIN: u64 = 8;
const TERMINAL_FONT_SIZE_MAX: u64 = 32;
const TERMINAL_LINE_HEIGHT_MIN: f64 = 1.0;
const TERMINAL_LINE_HEIGHT_MAX: f64 = 2.0;

/// The characters a font family may hold besides letters and digits. The
/// terminal writes the family into a style rule, so `;`, `{`, and `}` stay out.
const TERMINAL_FONT_FAMILY_PUNCTUATION: &str = " ,-_.'\"";

/// The cursor shapes a terminal draws (0038/FR-002).
const TERMINAL_CURSOR_STYLES: [&str; 3] = ["block", "underline", "bar"];

/// The action whose keys lead out of a terminal, which never goes without keys.
const FOCUS_ACTION_ID: &str = "focus";

/// The jump key of the Needs you queue (0008 D5), the one reserved key that a
/// focus shortcut stored before 0008 may still hold.
const JUMP_SHORTCUT: &str = "Ctrl+Shift+F11";

/// The shortcuts of 0003 A1 that the focus shortcut must not take (D8). The
/// desktop app shows the same table, so the two stay in step.
const RESERVED_SHORTCUTS: [(&str, &str); 12] = [
    ("Ctrl+Shift+F1", "agent 1"),
    ("Ctrl+Shift+F2", "agent 2"),
    ("Ctrl+Shift+F3", "agent 3"),
    ("Ctrl+Shift+F4", "agent 4"),
    ("Ctrl+Shift+F5", "agent 5"),
    ("Ctrl+Shift+F6", "agent 6"),
    ("Ctrl+Shift+F7", "agent 7"),
    ("Ctrl+Shift+F8", "agent 8"),
    ("Ctrl+Shift+F9", "agent 9"),
    ("Ctrl+Shift+F10", "the agent switcher"),
    ("Ctrl+Shift+F11", "the jump to the agent that needs you"),
    ("Ctrl+Shift+H", "the office hold"),
];

/// The reserved table in the form a value is compared in, built once.
static RESERVED_SHORTCUTS_PARSED: LazyLock<Vec<(&'static str, &'static str, String)>> =
    LazyLock::new(|| {
        RESERVED_SHORTCUTS
            .iter()
            .filter_map(|(text, reserved_for)| {
                Some((*text, *reserved_for, normalized_shortcut(text)?))
            })
            .collect()
    });

const KEY_SEPARATOR: char = '+';
const MODIFIER_NAMES: [&str; 6] = ["ctrl", "control", "alt", "shift", "meta", "cmd"];

/// One key combination in the canonical form `ctrl+shift+f1`, the form the
/// desktop's `parseShortcut` reads: modifiers first, lowercase, trimmed, with
/// `esc` and `space` under their `KeyboardEvent.key` names. Modifier order,
/// spaces around the parts, and case no longer matter. `None` when the text
/// names no key, or only a modifier, which the desktop matches to nothing.
fn normalized_shortcut(text: &str) -> Option<String> {
    let mut parts: Vec<String> = text
        .split(KEY_SEPARATOR)
        .map(|part| part.trim().to_lowercase())
        .collect();
    let key = parts.pop()?;
    if key.is_empty() || MODIFIER_NAMES.contains(&key.as_str()) {
        return None;
    }
    // The desktop reads only these exact tokens as flags; "control" is a
    // modifier name for key rejection, but it does not set the ctrl flag.
    // "cmd" is the desktop's other name for "meta".
    let has = |name: &str| {
        parts
            .iter()
            .any(|part| part == name || (name == "meta" && part == "cmd"))
    };
    let mut normalized: Vec<String> = ["ctrl", "alt", "shift", "meta"]
        .into_iter()
        .filter(|name| has(name))
        .map(str::to_owned)
        .collect();
    normalized.push(match key.as_str() {
        "esc" => "escape".to_owned(),
        "space" => " ".to_owned(),
        "up" | "down" | "left" | "right" => format!("arrow{key}"),
        _ => key,
    });
    Some(normalized.join(&KEY_SEPARATOR.to_string()))
}

/// The office settings, stored as key and value rows. A stored form without
/// the limit fields (written before 0007) reads their defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each switch is one stored setting row"
)]
pub struct Settings {
    pub quiet_period_ms: u64,
    pub output_line_limit: u64,
    pub focus_shortcut: String,
    pub stop_grace_ms: u64,
    pub last_view: Option<String>,
    pub limit_directives_per_agent: u32,
    pub limit_directives_per_target: u32,
    pub limit_creates_per_agent: u32,
    pub limit_lifecycle_per_agent: u32,
    pub limit_reports_per_agent: u32,
    pub limit_secret_reads_per_agent: u32,
    pub limit_board_changes_per_agent: u32,
    pub limit_schedule_changes_per_agent: u32,
    pub idle_sleep_minutes: u32,
    pub temp_cap: u32,
    pub temp_idle_minutes: u32,
    pub worktree_dependency_links: bool,
    pub hook_status: bool,
    pub schedule_cap: u32,
    pub agents_manage_schedules: bool,
    pub agents_edit_definitions: bool,
    pub limit_schedules_per_agent: u32,
    pub agents_change_structure: bool,
    pub limit_structure_changes_per_agent: u32,
    /// How often one agent may write into the memory in 60 seconds (0100).
    pub limit_memory_writes_per_agent: u32,
    /// The person's shortcut changes as JSON, action id to keys; "" holds none.
    pub app_shortcuts: String,
    /// The program that opens a project folder in the person's code editor;
    /// "" holds none (0043).
    pub code_editor: String,
    /// The person's terminal look as JSON (0038); "" keeps every default.
    pub terminal_appearance: String,
    /// The first-run setup wizard's record as JSON (0078); "" is not started.
    pub setup_state: String,
    /// The tag of the language that the person picked for the agents (0099);
    /// "" is the system language.
    pub agent_language: String,
    /// The tag of the system language that the last window reported (0099);
    /// "" when it is not known or not in the list.
    pub system_language: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKey {
    QuietPeriodMs,
    OutputLineLimit,
    FocusShortcut,
    StopGraceMs,
    LastView,
    LimitDirectivesPerAgent,
    LimitDirectivesPerTarget,
    LimitCreatesPerAgent,
    LimitLifecyclePerAgent,
    LimitReportsPerAgent,
    LimitSecretReadsPerAgent,
    LimitBoardChangesPerAgent,
    LimitScheduleChangesPerAgent,
    IdleSleepMinutes,
    TempCap,
    TempIdleMinutes,
    WorktreeDependencyLinks,
    HookStatus,
    ScheduleCap,
    AgentsManageSchedules,
    AgentsEditDefinitions,
    LimitSchedulesPerAgent,
    AppShortcuts,
    CodeEditor,
    TerminalAppearance,
    AgentsChangeStructure,
    LimitStructureChangesPerAgent,
    LimitMemoryWritesPerAgent,
    SetupState,
    AgentLanguage,
    SystemLanguage,
}

impl SettingKey {
    pub const ALL: [Self; 31] = [
        Self::QuietPeriodMs,
        Self::OutputLineLimit,
        Self::FocusShortcut,
        Self::StopGraceMs,
        Self::LastView,
        Self::LimitDirectivesPerAgent,
        Self::LimitDirectivesPerTarget,
        Self::LimitCreatesPerAgent,
        Self::LimitLifecyclePerAgent,
        Self::LimitReportsPerAgent,
        Self::LimitSecretReadsPerAgent,
        Self::LimitBoardChangesPerAgent,
        Self::LimitScheduleChangesPerAgent,
        Self::IdleSleepMinutes,
        Self::TempCap,
        Self::TempIdleMinutes,
        Self::WorktreeDependencyLinks,
        Self::HookStatus,
        Self::ScheduleCap,
        Self::AgentsManageSchedules,
        Self::AgentsEditDefinitions,
        Self::LimitSchedulesPerAgent,
        Self::AppShortcuts,
        Self::CodeEditor,
        Self::TerminalAppearance,
        Self::AgentsChangeStructure,
        Self::LimitStructureChangesPerAgent,
        Self::LimitMemoryWritesPerAgent,
        Self::SetupState,
        Self::AgentLanguage,
        Self::SystemLanguage,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::QuietPeriodMs => "quiet_period_ms",
            Self::OutputLineLimit => "output_line_limit",
            Self::FocusShortcut => "focus_shortcut",
            Self::StopGraceMs => "stop_grace_ms",
            Self::LastView => "last_view",
            Self::LimitDirectivesPerAgent => "limit_directives_per_agent",
            Self::LimitDirectivesPerTarget => "limit_directives_per_target",
            Self::LimitCreatesPerAgent => "limit_creates_per_agent",
            Self::LimitLifecyclePerAgent => "limit_lifecycle_per_agent",
            Self::LimitReportsPerAgent => "limit_reports_per_agent",
            Self::LimitSecretReadsPerAgent => "limit_secret_reads_per_agent",
            Self::LimitBoardChangesPerAgent => "limit_board_changes_per_agent",
            Self::LimitScheduleChangesPerAgent => "limit_schedule_changes_per_agent",
            Self::IdleSleepMinutes => "idle_sleep_minutes",
            Self::TempCap => "temp_cap",
            Self::TempIdleMinutes => "temp_idle_minutes",
            Self::WorktreeDependencyLinks => "worktree_dependency_links",
            Self::HookStatus => "hook_status",
            Self::ScheduleCap => "schedule_cap",
            Self::AgentsManageSchedules => "agents_manage_schedules",
            Self::AgentsEditDefinitions => "agents_edit_definitions",
            Self::LimitSchedulesPerAgent => "limit_schedules_per_agent",
            Self::AppShortcuts => "app_shortcuts",
            Self::CodeEditor => "code_editor",
            Self::TerminalAppearance => "terminal_appearance",
            Self::AgentsChangeStructure => "agents_change_structure",
            Self::LimitStructureChangesPerAgent => "limit_structure_changes_per_agent",
            Self::LimitMemoryWritesPerAgent => "limit_memory_writes_per_agent",
            Self::SetupState => "setup_state",
            Self::AgentLanguage => "agent_language",
            Self::SystemLanguage => "system_language",
        }
    }

    /// # Errors
    /// `UnknownSetting` when no setting has this name.
    pub fn parse(name: &str) -> Result<Self, AgentError> {
        Self::ALL
            .into_iter()
            .find(|key| key.as_str() == name)
            .ok_or_else(|| AgentError::UnknownSetting(name.to_owned()))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            quiet_period_ms: DEFAULT_QUIET_PERIOD_MS,
            output_line_limit: DEFAULT_OUTPUT_LINE_LIMIT,
            focus_shortcut: DEFAULT_FOCUS_SHORTCUT.to_owned(),
            stop_grace_ms: DEFAULT_STOP_GRACE_MS,
            last_view: None,
            limit_directives_per_agent: DEFAULT_LIMIT_DIRECTIVES_PER_AGENT,
            limit_directives_per_target: DEFAULT_LIMIT_DIRECTIVES_PER_TARGET,
            limit_creates_per_agent: DEFAULT_LIMIT_CREATES_PER_AGENT,
            limit_lifecycle_per_agent: DEFAULT_LIMIT_LIFECYCLE_PER_AGENT,
            limit_reports_per_agent: DEFAULT_LIMIT_REPORTS_PER_AGENT,
            limit_secret_reads_per_agent: DEFAULT_LIMIT_SECRET_READS_PER_AGENT,
            limit_board_changes_per_agent: DEFAULT_LIMIT_BOARD_CHANGES_PER_AGENT,
            limit_schedule_changes_per_agent: DEFAULT_LIMIT_SCHEDULE_CHANGES_PER_AGENT,
            idle_sleep_minutes: DEFAULT_IDLE_SLEEP_MINUTES,
            temp_cap: DEFAULT_TEMP_CAP,
            temp_idle_minutes: DEFAULT_TEMP_IDLE_MINUTES,
            worktree_dependency_links: DEFAULT_WORKTREE_DEPENDENCY_LINKS,
            hook_status: DEFAULT_HOOK_STATUS,
            schedule_cap: DEFAULT_SCHEDULE_CAP,
            agents_manage_schedules: DEFAULT_AGENTS_MANAGE_SCHEDULES,
            agents_edit_definitions: DEFAULT_AGENTS_EDIT_DEFINITIONS,
            limit_schedules_per_agent: DEFAULT_LIMIT_SCHEDULES_PER_AGENT,
            agents_change_structure: DEFAULT_AGENTS_CHANGE_STRUCTURE,
            limit_structure_changes_per_agent: DEFAULT_LIMIT_STRUCTURE_CHANGES_PER_AGENT,
            limit_memory_writes_per_agent: DEFAULT_LIMIT_MEMORY_WRITES_PER_AGENT,
            app_shortcuts: String::new(),
            code_editor: String::new(),
            terminal_appearance: String::new(),
            setup_state: String::new(),
            agent_language: String::new(),
            system_language: String::new(),
        }
    }
}

impl Settings {
    /// The language that agents use with the person (0099): the picked one, or
    /// the system language. `None` while neither is known.
    #[must_use]
    pub fn language_in_use(&self) -> Option<AgentLanguage> {
        AgentLanguage::of_tag(&self.agent_language)
            .or_else(|| AgentLanguage::of_tag(&self.system_language))
    }

    /// The stored text of one setting.
    #[must_use]
    pub fn value_of(&self, key: SettingKey) -> String {
        match key {
            SettingKey::QuietPeriodMs => self.quiet_period_ms.to_string(),
            SettingKey::OutputLineLimit => self.output_line_limit.to_string(),
            SettingKey::FocusShortcut => self.focus_shortcut.clone(),
            SettingKey::StopGraceMs => self.stop_grace_ms.to_string(),
            // No stored view is the empty text, which reads back as no view.
            SettingKey::LastView => self.last_view.clone().unwrap_or_default(),
            SettingKey::LimitDirectivesPerAgent => self.limit_directives_per_agent.to_string(),
            SettingKey::LimitDirectivesPerTarget => self.limit_directives_per_target.to_string(),
            SettingKey::LimitCreatesPerAgent => self.limit_creates_per_agent.to_string(),
            SettingKey::LimitLifecyclePerAgent => self.limit_lifecycle_per_agent.to_string(),
            SettingKey::LimitReportsPerAgent => self.limit_reports_per_agent.to_string(),
            SettingKey::LimitSecretReadsPerAgent => self.limit_secret_reads_per_agent.to_string(),
            SettingKey::LimitBoardChangesPerAgent => self.limit_board_changes_per_agent.to_string(),
            SettingKey::LimitScheduleChangesPerAgent => {
                self.limit_schedule_changes_per_agent.to_string()
            }
            SettingKey::IdleSleepMinutes => self.idle_sleep_minutes.to_string(),
            SettingKey::TempCap => self.temp_cap.to_string(),
            SettingKey::TempIdleMinutes => self.temp_idle_minutes.to_string(),
            SettingKey::WorktreeDependencyLinks => {
                switch_text(self.worktree_dependency_links).to_owned()
            }
            SettingKey::HookStatus => switch_text(self.hook_status).to_owned(),
            SettingKey::ScheduleCap => self.schedule_cap.to_string(),
            SettingKey::AgentsManageSchedules => {
                switch_text(self.agents_manage_schedules).to_owned()
            }
            SettingKey::AgentsEditDefinitions => {
                switch_text(self.agents_edit_definitions).to_owned()
            }
            SettingKey::LimitSchedulesPerAgent => self.limit_schedules_per_agent.to_string(),
            SettingKey::AgentsChangeStructure => {
                switch_text(self.agents_change_structure).to_owned()
            }
            SettingKey::LimitStructureChangesPerAgent => {
                self.limit_structure_changes_per_agent.to_string()
            }
            SettingKey::LimitMemoryWritesPerAgent => self.limit_memory_writes_per_agent.to_string(),
            SettingKey::AppShortcuts => self.app_shortcuts.clone(),
            SettingKey::CodeEditor => self.code_editor.clone(),
            SettingKey::TerminalAppearance => self.terminal_appearance.clone(),
            SettingKey::SetupState => self.setup_state.clone(),
            SettingKey::AgentLanguage => self.agent_language.clone(),
            SettingKey::SystemLanguage => self.system_language.clone(),
        }
    }

    /// Sets one setting from its stored text.
    ///
    /// # Errors
    /// `InvalidNumber`, `NotPositive`, `InvalidLimit`, `InvalidIdleSleep`, `InvalidWholeNumber`,
    /// `InvalidSwitch`, or `Empty`, naming the setting;
    /// `InvalidLastView`, `TooLarge`, or `ReservedShortcut` for the 0003 keys;
    /// `InvalidShortcuts` or `TooLarge` for `app_shortcuts`;
    /// `InvalidEditorCommand` or `TooLarge` for `code_editor`;
    /// `InvalidTerminalAppearance` or `TooLarge` for `terminal_appearance`;
    /// `InvalidSetupState` or `TooLarge` for `setup_state`;
    /// `UnknownLanguage` for `agent_language` and `system_language`.
    pub fn set_from_text(&mut self, key: SettingKey, text: &str) -> Result<(), AgentError> {
        match key {
            SettingKey::QuietPeriodMs => self.quiet_period_ms = parse_positive(key, text)?,
            SettingKey::OutputLineLimit => self.output_line_limit = parse_positive(key, text)?,
            SettingKey::StopGraceMs => self.stop_grace_ms = parse_positive(key, text)?,
            SettingKey::FocusShortcut => {
                self.focus_shortcut = parse_shortcut(key, text)?;
            }
            SettingKey::LastView => {
                self.last_view = parse_last_view(key, text)?;
            }
            SettingKey::AppShortcuts => {
                self.app_shortcuts = parse_app_shortcuts(key, text)?;
            }
            SettingKey::CodeEditor => {
                self.code_editor = parse_code_editor(key, text)?;
            }
            SettingKey::TerminalAppearance => {
                self.terminal_appearance = parse_terminal_appearance(key, text)?;
            }
            SettingKey::SetupState => {
                self.setup_state = parse_setup_state(key, text)?;
            }
            SettingKey::AgentLanguage => {
                self.agent_language = parse_language(key, text)?;
            }
            SettingKey::SystemLanguage => {
                self.system_language = parse_language(key, text)?;
            }
            SettingKey::LimitDirectivesPerAgent => {
                self.limit_directives_per_agent = parse_limit(key, text)?;
            }
            SettingKey::LimitDirectivesPerTarget => {
                self.limit_directives_per_target = parse_limit(key, text)?;
            }
            SettingKey::LimitCreatesPerAgent => {
                self.limit_creates_per_agent = parse_limit(key, text)?;
            }
            SettingKey::LimitLifecyclePerAgent => {
                self.limit_lifecycle_per_agent = parse_limit(key, text)?;
            }
            SettingKey::LimitSecretReadsPerAgent => {
                self.limit_secret_reads_per_agent = parse_limit(key, text)?;
            }
            SettingKey::LimitBoardChangesPerAgent => {
                self.limit_board_changes_per_agent = parse_limit(key, text)?;
            }
            SettingKey::LimitScheduleChangesPerAgent => {
                self.limit_schedule_changes_per_agent = parse_limit(key, text)?;
            }
            SettingKey::LimitReportsPerAgent => {
                self.limit_reports_per_agent = parse_limit(key, text)?;
            }
            SettingKey::IdleSleepMinutes => {
                self.idle_sleep_minutes = parse_idle_sleep_minutes(key, text)?;
            }
            SettingKey::TempCap => {
                self.temp_cap = parse_whole_number(key, text, TEMP_CAP_MIN, TEMP_CAP_MAX)?;
            }
            SettingKey::TempIdleMinutes => {
                self.temp_idle_minutes =
                    parse_whole_number(key, text, TEMP_IDLE_MINUTES_MIN, TEMP_IDLE_MINUTES_MAX)?;
            }
            SettingKey::HookStatus => self.hook_status = parse_switch(key, text)?,
            SettingKey::WorktreeDependencyLinks => {
                self.worktree_dependency_links = parse_switch(key, text)?;
            }
            SettingKey::ScheduleCap => {
                self.schedule_cap =
                    parse_whole_number(key, text, SCHEDULE_CAP_MIN, SCHEDULE_CAP_MAX)?;
            }
            SettingKey::AgentsManageSchedules => {
                self.agents_manage_schedules = parse_switch(key, text)?;
            }
            SettingKey::AgentsEditDefinitions => {
                self.agents_edit_definitions = parse_switch(key, text)?;
            }
            SettingKey::LimitSchedulesPerAgent => {
                self.limit_schedules_per_agent = parse_whole_number(
                    key,
                    text,
                    SCHEDULES_PER_AGENT_MIN,
                    SCHEDULES_PER_AGENT_MAX,
                )?;
            }
            SettingKey::AgentsChangeStructure => {
                self.agents_change_structure = parse_switch(key, text)?;
            }
            SettingKey::LimitStructureChangesPerAgent => {
                self.limit_structure_changes_per_agent =
                    parse_whole_number(key, text, STRUCTURE_CHANGES_MIN, STRUCTURE_CHANGES_MAX)?;
            }
            SettingKey::LimitMemoryWritesPerAgent => {
                self.limit_memory_writes_per_agent =
                    parse_whole_number(key, text, MEMORY_WRITES_MIN, MEMORY_WRITES_MAX)?;
            }
        }
        Ok(())
    }

    /// Sets one setting from a stored row. A focus shortcut stored before
    /// 0008 reserved the jump key keeps it, and the jump has no key then
    /// (0008 D6); every other stored value is read as `set_from_text` does.
    ///
    /// # Errors
    /// As `set_from_text`.
    pub fn set_from_stored_text(&mut self, key: SettingKey, text: &str) -> Result<(), AgentError> {
        if key == SettingKey::FocusShortcut && is_jump_shortcut(text) {
            text.clone_into(&mut self.focus_shortcut);
            return Ok(());
        }
        if key == SettingKey::AppShortcuts {
            self.app_shortcuts = parse_stored_app_shortcuts(key, text)?;
            return Ok(());
        }
        self.set_from_text(key, text)
    }
}

fn is_jump_shortcut(text: &str) -> bool {
    normalized_shortcut(text) == normalized_shortcut(JUMP_SHORTCUT)
}

fn parse_positive(key: SettingKey, text: &str) -> Result<u64, AgentError> {
    let field = key.as_str();
    let number: u64 = text.parse().map_err(|_| AgentError::InvalidNumber {
        field,
        text: text.to_owned(),
    })?;
    if number == 0 {
        return Err(AgentError::NotPositive { field });
    }
    Ok(number)
}

/// A whole number from `LIMIT_MIN` to `LIMIT_MAX`; a minus sign, a
/// fraction, or text is not one. A leading `+` is accepted, as Rust parses it.
fn parse_limit(key: SettingKey, text: &str) -> Result<u32, AgentError> {
    text.parse::<u32>()
        .ok()
        .filter(|number| (LIMIT_MIN..=LIMIT_MAX).contains(number))
        .ok_or(AgentError::InvalidLimit {
            field: key.as_str(),
        })
}

/// `0` (off) or a whole number from `IDLE_SLEEP_MIN` to `IDLE_SLEEP_MAX`.
fn parse_idle_sleep_minutes(key: SettingKey, text: &str) -> Result<u32, AgentError> {
    text.parse::<u32>()
        .ok()
        .filter(|minutes| {
            *minutes == IDLE_SLEEP_OFF || (IDLE_SLEEP_MIN..=IDLE_SLEEP_MAX).contains(minutes)
        })
        .ok_or(AgentError::InvalidIdleSleep {
            field: key.as_str(),
        })
}

/// A whole number from `min` to `max`; the refusal names the range.
fn parse_whole_number(key: SettingKey, text: &str, min: u32, max: u32) -> Result<u32, AgentError> {
    text.parse::<u32>()
        .ok()
        .filter(|number| (min..=max).contains(number))
        .ok_or(AgentError::InvalidWholeNumber {
            field: key.as_str(),
            min,
            max,
        })
}

const fn switch_text(is_on: bool) -> &'static str {
    if is_on { SWITCH_ON } else { SWITCH_OFF }
}

/// Exactly `on` or `off`.
fn parse_switch(key: SettingKey, text: &str) -> Result<bool, AgentError> {
    match text {
        SWITCH_ON => Ok(true),
        SWITCH_OFF => Ok(false),
        _ => Err(AgentError::InvalidSwitch {
            field: key.as_str(),
        }),
    }
}

/// "" for none, or the tag of a language of the closed list.
fn parse_language(key: SettingKey, text: &str) -> Result<String, AgentError> {
    if text.is_empty() {
        return Ok(String::new());
    }
    AgentLanguage::of_tag(text)
        .map(|language| language.tag().to_owned())
        .ok_or(AgentError::UnknownLanguage {
            field: key.as_str(),
        })
}

fn parse_shortcut(key: SettingKey, text: &str) -> Result<String, AgentError> {
    if text.trim().is_empty() {
        return Err(AgentError::Empty {
            field: key.as_str(),
        });
    }
    let conflict = normalized_shortcut(text).and_then(|combination| {
        RESERVED_SHORTCUTS_PARSED
            .iter()
            .find(|(_, _, normalized)| *normalized == combination)
            .map(|(reserved, reserved_for, _)| (*reserved, *reserved_for))
    });
    if let Some((reserved, reserved_for)) = conflict {
        return Err(AgentError::ReservedShortcut {
            field: key.as_str(),
            shortcut: reserved,
            reserved_for,
        });
    }
    Ok(text.to_owned())
}

/// The person's shortcut changes: a JSON object from action id to keys text.
/// An empty text turns the action off, except the focus action, and two
/// actions never share keys. The empty setting holds no changes.
/// One program name or path, run with the folder as its only argument, so
/// the text holds no shell syntax and no arguments of its own (0043).
fn parse_code_editor(key: SettingKey, text: &str) -> Result<String, AgentError> {
    let field = key.as_str();
    let refuse = |reason| Err(AgentError::InvalidEditorCommand { field, reason });
    if text.len() > CODE_EDITOR_MAX_BYTES {
        return Err(AgentError::TooLarge {
            field,
            max: CODE_EDITOR_MAX_BYTES,
        });
    }
    if text.trim() != text {
        return refuse("must not start or end with a space");
    }
    if text.chars().any(char::is_control) {
        return refuse("must not hold a control character");
    }
    Ok(text.to_owned())
}

fn parse_app_shortcuts(key: SettingKey, text: &str) -> Result<String, AgentError> {
    let Some(changes) = read_shortcut_changes(key, text)? else {
        return Ok(String::new());
    };
    validate_shortcuts(key.as_str(), &changes)?;
    Ok(text.to_owned())
}

/// A stored `app_shortcuts` text without the retired actions, whose changes
/// are dropped on load while the other changes stay (0040 modifies 0036/FR-001).
fn parse_stored_app_shortcuts(key: SettingKey, text: &str) -> Result<String, AgentError> {
    let Some(changes) = read_shortcut_changes(key, text)? else {
        return Ok(String::new());
    };
    let kept: serde_json::Map<String, serde_json::Value> = changes
        .into_iter()
        .filter(|(action, _)| !RETIRED_SHORTCUT_ACTION_IDS.contains(&action.as_str()))
        .collect();
    validate_shortcuts(key.as_str(), &kept)?;
    if kept.is_empty() {
        return Ok(String::new());
    }
    serde_json::to_string(&kept).map_err(|error| AgentError::InvalidShortcuts {
        field: key.as_str(),
        problem: error.to_string(),
    })
}

/// The changes of an `app_shortcuts` text, or `None` for an empty text.
fn read_shortcut_changes(
    key: SettingKey,
    text: &str,
) -> Result<Option<serde_json::Map<String, serde_json::Value>>, AgentError> {
    let field = key.as_str();
    if text.is_empty() {
        return Ok(None);
    }
    if text.len() > APP_SHORTCUTS_MAX_BYTES {
        return Err(AgentError::TooLarge {
            field,
            max: APP_SHORTCUTS_MAX_BYTES,
        });
    }
    serde_json::from_str(text)
        .map(Some)
        .map_err(|error| AgentError::InvalidShortcuts {
            field,
            problem: error.to_string(),
        })
}

fn validate_shortcuts(
    field: &'static str,
    changes: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), AgentError> {
    let invalid = |problem: String| AgentError::InvalidShortcuts { field, problem };
    let mut taken: Vec<(String, &str)> = Vec::new();
    for (action, value) in changes {
        if !SHORTCUT_ACTION_IDS.contains(&action.as_str()) {
            return Err(invalid(format!("{action:?} is not a shortcut action")));
        }
        let keys = value
            .as_str()
            .ok_or_else(|| invalid(format!("the keys of {action:?} must be text")))?;
        if keys.is_empty() {
            if action == FOCUS_ACTION_ID {
                return Err(invalid(format!("{action:?} must keep its keys")));
            }
            continue;
        }
        let combination = normalized_shortcut(keys)
            .ok_or_else(|| invalid(format!("{keys:?} of {action:?} names no key")))?;
        if let Some((_, holder)) = taken.iter().find(|(held, _)| *held == combination) {
            return Err(invalid(format!(
                "{action:?} and {holder:?} use the same keys {keys:?}"
            )));
        }
        taken.push((combination, action.as_str()));
    }
    Ok(())
}

/// The person's terminal look: a JSON object with any of `font_family`,
/// `font_size`, `line_height`, and `cursor_style`. A field that is not there
/// keeps its default, and the empty setting keeps every default.
fn parse_terminal_appearance(key: SettingKey, text: &str) -> Result<String, AgentError> {
    let field = key.as_str();
    if text.is_empty() {
        return Ok(String::new());
    }
    if text.len() > TERMINAL_APPEARANCE_MAX_BYTES {
        return Err(AgentError::TooLarge {
            field,
            max: TERMINAL_APPEARANCE_MAX_BYTES,
        });
    }
    let invalid = |problem: String| AgentError::InvalidTerminalAppearance { field, problem };
    let appearance: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(text).map_err(|error| invalid(error.to_string()))?;
    for (name, value) in &appearance {
        check_terminal_appearance_field(name, value).map_err(invalid)?;
    }
    Ok(text.to_owned())
}

/// The refusal text for one field of `terminal_appearance`, if it has one.
fn check_terminal_appearance_field(name: &str, value: &serde_json::Value) -> Result<(), String> {
    match name {
        "font_family" => {
            let family = value
                .as_str()
                .ok_or_else(|| "font_family must be text".to_owned())?;
            let is_font_list = family.chars().all(|character| {
                character.is_alphanumeric() || TERMINAL_FONT_FAMILY_PUNCTUATION.contains(character)
            });
            if family.chars().count() > TERMINAL_FONT_FAMILY_MAX_CHARS || !is_font_list {
                return Err(format!(
                    "font_family must be at most {TERMINAL_FONT_FAMILY_MAX_CHARS} characters \
                     of letters, digits, spaces, and {TERMINAL_FONT_FAMILY_PUNCTUATION:?}"
                ));
            }
        }
        "font_size" => {
            let is_in_range = value.as_u64().is_some_and(|size| {
                (TERMINAL_FONT_SIZE_MIN..=TERMINAL_FONT_SIZE_MAX).contains(&size)
            });
            if !is_in_range {
                return Err(format!(
                    "font_size must be a whole number from {TERMINAL_FONT_SIZE_MIN} to \
                     {TERMINAL_FONT_SIZE_MAX}"
                ));
            }
        }
        "line_height" => {
            let is_in_range = value.as_f64().is_some_and(|height| {
                (TERMINAL_LINE_HEIGHT_MIN..=TERMINAL_LINE_HEIGHT_MAX).contains(&height)
            });
            if !is_in_range {
                return Err(format!(
                    "line_height must be a number from {TERMINAL_LINE_HEIGHT_MIN:.1} to \
                     {TERMINAL_LINE_HEIGHT_MAX:.1}"
                ));
            }
        }
        "cursor_style" => {
            let is_known = value
                .as_str()
                .is_some_and(|style| TERMINAL_CURSOR_STYLES.contains(&style));
            if !is_known {
                return Err(format!(
                    "cursor_style must be one of {}",
                    TERMINAL_CURSOR_STYLES.join(", ")
                ));
            }
        }
        _ => return Err(format!("{name:?} is not a terminal appearance field")),
    }
    Ok(())
}

fn parse_last_view(key: SettingKey, text: &str) -> Result<Option<String>, AgentError> {
    if text.is_empty() {
        return Ok(None);
    }
    let field = key.as_str();
    if text.len() > LAST_VIEW_MAX_BYTES {
        return Err(AgentError::TooLarge {
            field,
            max: LAST_VIEW_MAX_BYTES,
        });
    }
    let view: serde_json::Value =
        serde_json::from_str(text).map_err(|error| AgentError::InvalidLastView {
            field,
            problem: error.to_string(),
        })?;
    if !holds_the_documented_shape(&view) {
        return Err(AgentError::InvalidLastView {
            field,
            problem: "the value must be an object whose project and agent are text or null and \
                      whose terminal_open is a boolean"
                .to_owned(),
        });
    }
    Ok(Some(text.to_owned()))
}

/// The `last_view` shape of the 0003 data model. Unknown keys are ignored, so
/// a client may store more and a later change may add keys.
fn holds_the_documented_shape(view: &serde_json::Value) -> bool {
    view.as_object().is_some_and(|view| {
        text_or_null(view.get("project"))
            && text_or_null(view.get("agent"))
            && view
                .get("terminal_open")
                .is_some_and(serde_json::Value::is_boolean)
    })
}

fn text_or_null(value: Option<&serde_json::Value>) -> bool {
    value.is_some_and(|value| value.is_null() || value.is_string())
}

#[cfg(test)]
#[path = "settings.tests.rs"]
mod tests;
