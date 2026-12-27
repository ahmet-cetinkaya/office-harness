// SPDX-License-Identifier: AGPL-3.0-or-later

//! The structural layer of the import checks (layer 1): what the file itself
//! decides, before any office rule. Control characters are not judged here:
//! each field that refuses them is checked by its own office rule, and the
//! others may hold them, as the office lets a name or a flag hold them. Every
//! refusal names the record, the field, and the reason, and never a value.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::links::Link;
use crate::placeholders::is_named_placeholder;
use crate::records::{
    Agent, Hold, Maker, MemoryEntry, MemoryScope, OfficeDocument, Schedule, Target, TemplateKind,
};
use crate::refusal::Refusal;
use crate::string_walk::first_string_where;

pub const MAX_SCHEDULES: usize = 200;
pub const MAX_SCHEDULES_PER_MAKER: usize = 50;
pub const MAX_CARDS: usize = 200;
pub const MAX_TEAM_TEMPLATE_AGENTS: u64 = 50;
pub const MAX_HOLDS_PER_AGENT: usize = 1;
/// A hold reason is a text of the office (a limit, a failed resume, a hold
/// kept on a change of place), never one that a person types, so a longer
/// one did not come from an office.
pub const MAX_HOLD_REASON_CHARS: usize = 1_000;

/// 2000-01-01T00:00:00Z in Unix milliseconds: no stored time is older.
pub const EARLIEST_TIME_MS: i64 = 946_684_800_000;
/// How far past the check time a stored time may lie.
pub const LATEST_AHEAD_MS: i64 = 24 * 60 * 60 * 1000;

const DOCUMENT: &str = "document";

/// Every structural check, in the order of the plan, stopping at the first
/// refusal. `now_ms` is the time of the check in Unix milliseconds.
///
/// # Errors
/// The `Refusal` of the first check that fails.
pub fn check(document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal> {
    check_strings(document)?;
    check_template_env_values(document)?;
    let refs = Refs::of(document)?;
    check_links(document, &refs)?;
    check_team_members(document)?;
    check_names(document)?;
    check_caps(document)?;
    check_holds(document)?;
    check_times(document, now_ms)
}

fn check_strings(document: &OfficeDocument) -> Result<(), Refusal> {
    match first_string_where(document, &mut |text| is_named_placeholder(text))? {
        Some(found) => Err(Refusal::new(
            found.record,
            found.field,
            "names a secret in a placeholder",
        )),
        None => Ok(()),
    }
}

fn check_template_env_values(document: &OfficeDocument) -> Result<(), Refusal> {
    for (index, template) in document.templates.iter().enumerate() {
        if has_env_value(&template.body) {
            return Err(Refusal::new(
                format!("templates[{index}]"),
                "body.env",
                "an environment variable has a value",
            ));
        }
    }
    Ok(())
}

/// Whether any `env` list inside the body has an entry with a value that is
/// not `null`.
fn has_env_value(value: &Value) -> bool {
    match value {
        Value::Object(entries) => entries
            .iter()
            .any(|(key, item)| (key == "env" && env_list_has_value(item)) || has_env_value(item)),
        Value::Array(items) => items.iter().any(has_env_value),
        _ => false,
    }
}

fn env_list_has_value(list: &Value) -> bool {
    list.as_array().is_some_and(|entries| {
        entries
            .iter()
            .any(|entry| entry.get("value").is_some_and(|value| !value.is_null()))
    })
}

/// The refs of the file by kind.
struct Refs<'a> {
    projects: HashSet<&'a str>,
    agents: HashSet<&'a str>,
    teams: HashSet<&'a str>,
}

impl<'a> Refs<'a> {
    fn of(document: &'a OfficeDocument) -> Result<Self, Refusal> {
        let mut seen: HashSet<&str> = HashSet::new();
        Ok(Self {
            projects: unique_refs(
                "projects",
                document
                    .projects
                    .iter()
                    .map(|project| project.reference.as_str()),
                &mut seen,
            )?,
            agents: unique_refs(
                "agents",
                document.agents.iter().map(|agent| agent.reference.as_str()),
                &mut seen,
            )?,
            teams: unique_refs(
                "teams",
                document.teams.iter().map(|team| team.reference.as_str()),
                &mut seen,
            )?,
        })
    }
}

/// The refs of one section, refusing a ref that any section already holds.
fn unique_refs<'a>(
    section: &str,
    references: impl Iterator<Item = &'a str>,
    seen: &mut HashSet<&'a str>,
) -> Result<HashSet<&'a str>, Refusal> {
    let mut own = HashSet::new();
    for (index, reference) in references.enumerate() {
        if !seen.insert(reference) {
            return Err(Refusal::new(
                format!("{section}[{index}]"),
                "ref",
                "the ref is used by another record",
            ));
        }
        own.insert(reference);
    }
    Ok(own)
}

fn check_links(document: &OfficeDocument, refs: &Refs<'_>) -> Result<(), Refusal> {
    for (index, agent) in document.agents.iter().enumerate() {
        let record = format!("agents[{index}]");
        resolve_optional(&record, "project", agent.project.as_deref(), &refs.projects)?;
        resolve_optional(&record, "team", agent.team.as_deref(), &refs.teams)?;
        resolve_link(&record, "parent", &agent.parent, &refs.agents)?;
    }
    for (index, team) in document.teams.iter().enumerate() {
        let record = format!("teams[{index}]");
        resolve_optional(&record, "project", team.project.as_deref(), &refs.projects)?;
        resolve_optional(&record, "lead", team.lead.as_deref(), &refs.agents)?;
        for member in &team.members {
            resolve_optional(&record, "members", Some(member), &refs.agents)?;
        }
    }
    for (index, schedule) in document.schedules.iter().enumerate() {
        let record = format!("schedules[{index}]");
        match &schedule.target {
            Target::Agent(link) => resolve_present_link(&record, "target", link, &refs.agents)?,
            Target::NewTemp(temp) => {
                resolve_present_link(&record, "target", &temp.parent, &refs.agents)?;
            }
        }
        if let Some(scope) = &schedule.reviewed_scope {
            resolve_scope(&record, "reviewed_scope", scope, refs)?;
        }
        match &schedule.maker {
            Maker::Agent(link) => resolve_present_link(&record, "maker", link, &refs.agents)?,
            Maker::Person(true) => {}
            Maker::Person(false) => {
                return Err(Refusal::new(
                    record,
                    "maker",
                    "the person maker must be true",
                ));
            }
        }
    }
    for (index, card) in document.cards.iter().enumerate() {
        let record = format!("cards[{index}]");
        resolve_optional(&record, "project", card.project.as_deref(), &refs.projects)?;
        resolve_link(&record, "assignee", &card.assignee, &refs.agents)?;
    }
    for (index, session) in document.task_sessions.iter().enumerate() {
        resolve_present_link(
            &format!("task_sessions[{index}]"),
            "agent",
            &session.agent,
            &refs.agents,
        )?;
    }
    for (index, entry) in document.memory_entries.iter().enumerate() {
        resolve_scope(
            &format!("memory_entries[{index}]"),
            "scope",
            &entry.scope,
            refs,
        )?;
    }
    Ok(())
}

fn resolve_scope(
    record: &str,
    field: &str,
    scope: &MemoryScope,
    refs: &Refs<'_>,
) -> Result<(), Refusal> {
    let (reference, known) = match scope {
        MemoryScope::Project(reference) => (reference, &refs.projects),
        MemoryScope::Team(reference) => (reference, &refs.teams),
    };
    resolve_optional(record, field, Some(reference), known)
}

fn resolve_optional(
    record: &str,
    field: &str,
    reference: Option<&str>,
    known: &HashSet<&str>,
) -> Result<(), Refusal> {
    match reference {
        Some(reference) if !known.contains(reference) => Err(unresolved(record, field)),
        _ => Ok(()),
    }
}

fn resolve_link(
    record: &str,
    field: &str,
    link: &Link,
    known: &HashSet<&str>,
) -> Result<(), Refusal> {
    resolve_optional(record, field, link.reference(), known)
}

/// A link that must name an agent: `null` is refused where the office has no
/// row without one.
fn resolve_present_link(
    record: &str,
    field: &str,
    link: &Link,
    known: &HashSet<&str>,
) -> Result<(), Refusal> {
    if matches!(link, Link::None) {
        return Err(Refusal::new(record, field, "the link must name an agent"));
    }
    resolve_link(record, field, link, known)
}

fn unresolved(record: &str, field: &str) -> Refusal {
    Refusal::new(record, field, "the ref names no record of the file")
}

/// `teams[].members` is derived from `agents[].team`; the two must agree.
fn check_team_members(document: &OfficeDocument) -> Result<(), Refusal> {
    for (index, team) in document.teams.iter().enumerate() {
        let expected: HashSet<&str> = document
            .agents
            .iter()
            .filter(|agent| agent.team.as_deref() == Some(team.reference.as_str()))
            .map(|agent| agent.reference.as_str())
            .collect();
        let listed: HashSet<&str> = team.members.iter().map(String::as_str).collect();
        if listed != expected || listed.len() != team.members.len() {
            return Err(Refusal::new(
                format!("teams[{index}]"),
                "members",
                "the members do not agree with the team of each agent",
            ));
        }
    }
    Ok(())
}

fn check_names(document: &OfficeDocument) -> Result<(), Refusal> {
    check_unique(
        "projects",
        document.projects.iter().map(|p| p.name.as_str()),
    )?;
    check_unique("agents", document.agents.iter().map(|a| a.name.as_str()))?;
    check_unique("teams", document.teams.iter().map(|t| t.name.as_str()))?;
    check_unique(
        "templates",
        document.templates.iter().map(|t| t.name.as_str()),
    )?;
    check_unique(
        "schedules",
        document.schedules.iter().map(|s| s.name.as_str()),
    )
}

fn check_unique<'a>(section: &str, names: impl Iterator<Item = &'a str>) -> Result<(), Refusal> {
    let mut first_index: HashMap<String, usize> = HashMap::new();
    for (index, name) in names.enumerate() {
        if let Some(first) = first_index.insert(name.to_lowercase(), index) {
            return Err(Refusal::new(
                format!("{section}[{index}]"),
                "name",
                format!("same name as {section}[{first}] when case is ignored"),
            ));
        }
    }
    Ok(())
}

fn check_caps(document: &OfficeDocument) -> Result<(), Refusal> {
    if document.schedules.len() > MAX_SCHEDULES {
        return Err(over_cap("schedules", MAX_SCHEDULES));
    }
    if document.cards.len() > MAX_CARDS {
        return Err(over_cap("cards", MAX_CARDS));
    }
    check_schedules_per_maker(&document.schedules)?;
    for (index, template) in document.templates.iter().enumerate() {
        if template.kind == TemplateKind::Team
            && team_agent_count(&template.body) > MAX_TEAM_TEMPLATE_AGENTS
        {
            return Err(Refusal::new(
                format!("templates[{index}]"),
                "body.members",
                format!("a team template makes more than {MAX_TEAM_TEMPLATE_AGENTS} agents"),
            ));
        }
    }
    Ok(())
}

/// The hold store keeps one hold per agent and replaces on a second write, so
/// a second hold of one agent would silently drop the first.
fn check_holds(document: &OfficeDocument) -> Result<(), Refusal> {
    for (index, agent) in document.agents.iter().enumerate() {
        if agent.holds.len() > MAX_HOLDS_PER_AGENT {
            return Err(Refusal::new(
                format!("agents[{index}]"),
                "holds",
                "an agent has at most one hold",
            ));
        }
        let reason_chars = |hold: &Hold| {
            hold.reason
                .as_deref()
                .map_or(0, |text| text.chars().count())
        };
        if agent
            .holds
            .iter()
            .any(|hold| reason_chars(hold) > MAX_HOLD_REASON_CHARS)
        {
            return Err(Refusal::new(
                format!("agents[{index}]"),
                "holds.reason",
                format!("must have at most {MAX_HOLD_REASON_CHARS} characters"),
            ));
        }
    }
    Ok(())
}

fn over_cap(section: &str, cap: usize) -> Refusal {
    Refusal::new(DOCUMENT, section, format!("more than {cap} records"))
}

/// A maker that is `not_carried` counts toward no maker.
fn check_schedules_per_maker(schedules: &[Schedule]) -> Result<(), Refusal> {
    let mut made: HashMap<&str, usize> = HashMap::new();
    for (index, schedule) in schedules.iter().enumerate() {
        let Maker::Agent(link) = &schedule.maker else {
            continue;
        };
        let Some(maker) = link.reference() else {
            continue;
        };
        let count = made.entry(maker).or_default();
        *count += 1;
        if *count > MAX_SCHEDULES_PER_MAKER {
            return Err(Refusal::new(
                format!("schedules[{index}]"),
                "maker",
                format!("more than {MAX_SCHEDULES_PER_MAKER} schedules made by one agent"),
            ));
        }
    }
    Ok(())
}

/// The lead plus every member the counts make; a count that is not a whole
/// number is left to the template rules of the office.
fn team_agent_count(body: &Value) -> u64 {
    let members = body.get("members").and_then(Value::as_array);
    let counted: u64 = members.map_or(0, |entries| {
        entries
            .iter()
            .filter_map(|entry| entry.get("count").and_then(Value::as_u64))
            .fold(0, u64::saturating_add)
    });
    counted.saturating_add(1)
}

fn check_times(document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal> {
    let latest = now_ms.saturating_add(LATEST_AHEAD_MS);
    let check = |record: String, field: &str, time: i64| {
        if time < EARLIEST_TIME_MS {
            Err(Refusal::new(record, field, "the time is before 2000-01-01"))
        } else if time > latest {
            Err(Refusal::new(
                record,
                field,
                "the time is more than 24 hours ahead",
            ))
        } else {
            Ok(())
        }
    };
    for (index, agent) in document.agents.iter().enumerate() {
        check_agent_times(index, agent, &check)?;
    }
    for (index, task) in document.tasks.iter().enumerate() {
        check(
            format!("tasks[{index}]"),
            "first_sent_at",
            task.first_sent_at,
        )?;
    }
    for (index, session) in document.task_sessions.iter().enumerate() {
        let record = format!("task_sessions[{index}]");
        check(record.clone(), "started_at", session.started_at)?;
        check(record, "last_used_at", session.last_used_at)?;
    }
    for (index, entry) in document.memory_entries.iter().enumerate() {
        check_memory_times(index, entry, &check)?;
    }
    Ok(())
}

fn check_memory_times(
    index: usize,
    entry: &MemoryEntry,
    check: &impl Fn(String, &str, i64) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let record = format!("memory_entries[{index}]");
    check(record.clone(), "changed_at", entry.changed_at)?;
    if let Some(pinned_at) = entry.pinned_at {
        check(record.clone(), "pinned_at", pinned_at)?;
    }
    for change in &entry.changes {
        check(record.clone(), "changes.made_at", change.made_at)?;
    }
    Ok(())
}

fn check_agent_times(
    index: usize,
    agent: &Agent,
    check: &impl Fn(String, &str, i64) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let record = format!("agents[{index}]");
    check(record.clone(), "created_at", agent.created_at)?;
    for hold in &agent.holds {
        check(record.clone(), "holds.since", hold.since)?;
    }
    if let Some(archive) = &agent.archive {
        check(record, "archive.archived_at", archive.archived_at)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "structural_checks.tests.rs"]
mod tests;
