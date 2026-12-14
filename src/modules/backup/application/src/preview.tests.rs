// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::{
    Agent, AgentRole, Archive, Hold, HoldSetter, Link, Maker, NewTemp, OfficeDocument, Project,
    Repeat, RepeatKind, Schedule, Settings, Target, Task, Team, Template, TemplateKind,
};
use serde_json::json;

use super::*;

pub(crate) fn agent(reference: &str, name: &str) -> Agent {
    Agent {
        reference: reference.to_owned(),
        name: name.to_owned(),
        command: "claude".to_owned(),
        working_folder: Some("/work/site".to_owned()),
        project: None,
        role: Some(AgentRole::Member),
        parent: Link::None,
        team: None,
        created_at: 1_700_000_000_000,
        flags: Vec::new(),
        startup_prompt: None,
        env_names: Vec::new(),
        holds: Vec::new(),
        archive: None,
        worktree_branch: None,
    }
}

pub(crate) fn schedule(name: &str, text: &str, target: Target) -> Schedule {
    Schedule {
        name: name.to_owned(),
        text: text.to_owned(),
        target,
        repeat: Repeat {
            kind: RepeatKind::Daily,
            date: None,
            time: Some("09:00".to_owned()),
            days: None,
            hours: None,
        },
        maker: Maker::Person(true),
    }
}

fn rich_document() -> OfficeDocument {
    let mut document = OfficeDocument::empty();
    document.projects.push(Project {
        reference: "p1".to_owned(),
        name: "Site".to_owned(),
        folder: "/work/site".to_owned(),
    });
    let mut full = agent("a1", "Ada");
    full.command = "claude --verbose".to_owned();
    full.flags = vec!["--model".to_owned(), "opus".to_owned()];
    full.env_names = vec!["API_KEY".to_owned()];
    full.startup_prompt = Some("Start with the tests.".to_owned());
    full.worktree_branch = Some("agent/ada".to_owned());
    full.holds = vec![Hold {
        set_by: HoldSetter::Office,
        reason: Some("loop".to_owned()),
        since: 1_700_000_100_000,
    }];
    document.agents.push(full);
    document.agents.push(agent("a2", "Bob"));
    document.schedules.push(schedule(
        "Morning",
        "Report the build.",
        Target::Agent(Link::Ref("a2".to_owned())),
    ));
    document.schedules.push(schedule(
        "Sweep",
        "Sweep the board.",
        Target::NewTemp(NewTemp {
            parent: Link::NotCarried("Gone lead".to_owned()),
            command: "claude --temp".to_owned(),
            working_folder: Some("/work/temp".to_owned()),
            own_worktree: true,
        }),
    ));
    document.templates.push(Template {
        kind: TemplateKind::Agent,
        name: "Reviewer".to_owned(),
        body: json!({"command": "claude"}),
    });
    document
}

#[test]
fn lists_every_agent_field_the_person_must_judge() {
    let preview = Preview::of(&rich_document(), &Settings::default());

    let ada = &preview.agents[0];
    assert_eq!(ada.name, "Ada");
    assert_eq!(ada.command, "claude --verbose");
    assert_eq!(ada.working_folder.as_deref(), Some("/work/site"));
    assert_eq!(ada.flags, ["--model", "opus"]);
    assert_eq!(ada.env_names, ["API_KEY"]);
    assert_eq!(ada.startup_prompt.as_deref(), Some("Start with the tests."));
    assert_eq!(ada.worktree_branch.as_deref(), Some("agent/ada"));
    assert_eq!(ada.holds.len(), 1);
    assert_eq!(ada.holds[0].set_by, "office");
    assert_eq!(ada.holds[0].reason.as_deref(), Some("loop"));
    assert_eq!(preview.projects[0].folder, "/work/site");
    assert_eq!(preview.templates[0].name, "Reviewer");
}

#[test]
fn lists_the_target_and_text_of_every_schedule_with_the_new_temp_choices() {
    let preview = Preview::of(&rich_document(), &Settings::default());

    assert_eq!(preview.schedules[0].text, "Report the build.");
    assert_eq!(
        preview.schedules[0].target,
        PreviewTarget::Agent("Bob".to_owned())
    );
    assert_eq!(
        preview.schedules[1].target,
        PreviewTarget::NewTemp {
            parent: "Gone lead (not in the file)".to_owned(),
            command: "claude --temp".to_owned(),
            working_folder: Some("/work/temp".to_owned()),
            own_worktree: true,
        }
    );
}

#[test]
fn counts_teams_cards_tasks_and_task_sessions() {
    let mut document = rich_document();
    document.teams.push(Team {
        reference: "t1".to_owned(),
        name: "Core".to_owned(),
        project: None,
        lead: "a1".to_owned(),
        members: Vec::new(),
        created_at: 1,
    });
    document.tasks.push(Task {
        task_id: "T-1".to_owned(),
        name: "Release".to_owned(),
        first_sent_at: 1,
    });

    let preview = Preview::of(&document, &Settings::default());

    assert_eq!(
        preview.counts,
        PreviewCounts {
            teams: 1,
            cards: 0,
            tasks: 1,
            task_sessions: 0
        }
    );
}

#[test]
fn shows_only_settings_that_differ_with_the_permission_switches_first() {
    let mut document = OfficeDocument::empty();
    document.settings.quiet_period_ms = Some("1500".to_owned());
    document.settings.temp_cap = Some("8".to_owned());
    document.settings.agents_edit_definitions = Some("off".to_owned());
    document.settings.agents_manage_schedules = Some("off".to_owned());
    let current = Settings {
        quiet_period_ms: Some("5000".to_owned()),
        temp_cap: Some("8".to_owned()),
        agents_edit_definitions: Some("on".to_owned()),
        agents_manage_schedules: Some("on".to_owned()),
        ..Settings::default()
    };

    let preview = Preview::of(&document, &current);

    let keys: Vec<&str> = preview
        .settings
        .iter()
        .map(|setting| setting.key.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "agents_manage_schedules",
            "agents_edit_definitions",
            "quiet_period_ms"
        ]
    );
}

#[test]
fn shows_control_and_bidirectional_characters_as_visible_symbols() {
    let mut document = OfficeDocument::empty();
    let mut odd = agent("a1", "Ada\u{202e}");
    odd.command = "claude\u{1b}[31m".to_owned();
    odd.flags = vec!["--x\u{85}".to_owned()];
    odd.startup_prompt = Some("one\ntwo\tthree".to_owned());
    document.agents.push(odd);
    document.schedules.push(schedule(
        "Nightly",
        "a\u{2066}b\u{7f}",
        Target::Agent(Link::Ref("a1".to_owned())),
    ));

    let preview = Preview::of(&document, &Settings::default());

    let shown = &preview.agents[0];
    assert_eq!(shown.name, "Ada\\u202E");
    assert_eq!(shown.command, "claude\u{241b}[31m");
    assert_eq!(shown.flags, ["--x\\u0085"]);
    assert_eq!(
        shown.startup_prompt.as_deref(),
        Some("one\u{240a}two\u{2409}three")
    );
    assert_eq!(preview.schedules[0].text, "a\\u2066b\u{2421}");
    let text = preview.to_text().expect("text");
    assert!(
        !text
            .chars()
            .any(|character| character.is_control() || character == '\u{202e}'),
        "the text holds a raw control or bidirectional character"
    );
}

/// A folder that is absolute on this system, and one that is absolute only on
/// the other.
fn folders_here_and_elsewhere() -> (&'static str, &'static str) {
    if cfg!(windows) {
        ("C:\\work", "/work")
    } else {
        ("/work", "C:\\work")
    }
}

fn with_folders(folder: &str) -> OfficeDocument {
    let mut document = rich_document();
    document.projects[0].folder = folder.to_owned();
    for agent in &mut document.agents {
        agent.working_folder = Some(folder.to_owned());
    }
    if let Target::NewTemp(temp) = &mut document.schedules[1].target {
        temp.working_folder = Some(folder.to_owned());
    }
    document
}

#[test]
fn folders_of_this_system_give_no_warning() {
    let (here, _) = folders_here_and_elsewhere();

    let preview = Preview::of(&with_folders(here), &Settings::default());

    assert_eq!(preview.warnings, Vec::<String>::new());
}

#[test]
fn every_folder_of_another_system_is_named_in_a_warning() {
    let (_, elsewhere) = folders_here_and_elsewhere();

    let preview = Preview::of(&with_folders(elsewhere), &Settings::default());

    let records: Vec<&str> = preview
        .warnings
        .iter()
        .map(|warning| warning.split(':').next().unwrap_or_default())
        .collect();
    assert_eq!(
        records,
        [
            "Project \"Site\"",
            "Agent \"Ada\"",
            "Agent \"Bob\"",
            "Schedule \"Sweep\""
        ]
    );
    assert!(
        preview
            .warnings
            .iter()
            .all(|warning| warning.contains(elsewhere) && warning.contains("edit it")),
        "{:?}",
        preview.warnings
    );
}

#[test]
fn an_archived_agent_is_named_as_coming_in_active() {
    let mut document = rich_document();
    document.agents[1].archive = Some(Archive {
        archived_at: 1_700_000_200_000,
        archived_by: "person".to_owned(),
        archive_set: "s1".to_owned(),
    });

    let preview = Preview::of(&document, &Settings::default());

    let archived: Vec<&String> = preview
        .warnings
        .iter()
        .filter(|warning| warning.contains("comes in active"))
        .collect();
    assert_eq!(archived.len(), 1, "{:?}", preview.warnings);
    assert!(archived[0].starts_with("Agent \"Bob\""), "{archived:?}");
}
