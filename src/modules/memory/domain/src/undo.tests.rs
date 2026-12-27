// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{AuthorKind, Content, EntryKind, Scope};

use super::*;

const SINCE: i64 = 100;
/// The agent whose writes are taken back.
const ADA: &str = "ada";
const BEN: &str = "ben";

fn at(time: i64) -> Timestamp {
    Timestamp::from_unix_millis(time)
}

fn agent(id: &str) -> Author {
    Author {
        kind: AuthorKind::Agent,
        agent_id: Some(id.to_owned()),
        name: id.to_owned(),
    }
}

fn content(title: &str, text: &str) -> Content {
    Content {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: EntryKind::Fact,
        source: None,
    }
}

/// A version with the time as its text.
fn version(number: u32, title: &str, author: Author, time: i64) -> EntryVersion {
    EntryVersion {
        number,
        content: content(title, &time.to_string()),
        has_person_word: author.is_person(),
        author,
        written_at: at(time),
        is_undo: false,
    }
}

/// The version that an undo makes of an earlier one.
fn brought_back(earlier: &EntryVersion, number: u32, time: i64) -> EntryVersion {
    EntryVersion {
        number,
        written_at: at(time),
        is_undo: true,
        ..earlier.clone()
    }
}

#[derive(Default)]
struct Memory {
    entries: Vec<MemoryEntry>,
    versions: HashMap<MemoryId, Vec<EntryVersion>>,
    proposals: Vec<Proposal>,
}

impl Memory {
    /// An entry with these versions, the last one current.
    fn entry(&mut self, id: u128, versions: Vec<EntryVersion>) -> &mut MemoryEntry {
        let id = MemoryId::from_u128(id);
        let current = versions.last().expect("a version").clone();
        self.versions.insert(id, versions);
        self.entries.push(MemoryEntry {
            id,
            scope: Scope::team("web"),
            state: EntryState::Active,
            version: current.number,
            content: current.content,
            author: current.author,
            has_person_word: current.has_person_word,
            changed_at: current.written_at,
            last_read_at: None,
            pinned_at: None,
        });
        self.entries.last_mut().expect("the entry")
    }

    fn change(&mut self, id: u128, entry: u128, author: &str, time: i64) {
        self.proposals.push(Proposal {
            id: MemoryId::from_u128(id),
            entry_id: MemoryId::from_u128(entry),
            base_version: 1,
            content: content(&format!("change {id}"), "x"),
            removal_reason: None,
            author: agent(author),
            made_at: at(time),
            is_rejected: false,
        });
    }

    fn plan(&self) -> UndoPlan {
        let source = UndoSource {
            entries: self.entries.clone(),
            versions: self.versions.clone(),
            proposals: self.proposals.clone(),
        };
        UndoPlan::of(source, ADA, at(SINCE))
    }
}

fn ids<'plan>(entries: impl IntoIterator<Item = &'plan MemoryEntry>) -> Vec<MemoryId> {
    entries.into_iter().map(|entry| entry.id).collect()
}

fn id(value: u128) -> MemoryId {
    MemoryId::from_u128(value)
}

/// SC-005: added, changed, changed again by another one, and changed by
/// another one between two changes of the agent.
#[test]
fn each_entry_of_the_agent_is_archived_reverted_or_named() {
    let mut memory = Memory::default();
    memory.entry(1, vec![version(1, "a", agent(ADA), 100)]);
    memory.entry(2, vec![version(1, "b", agent(ADA), 120)]);
    memory.entry(
        3,
        vec![
            version(1, "c", Author::person(), 10),
            version(2, "c", agent(ADA), 110),
            version(3, "c", agent(ADA), 130),
        ],
    );
    memory.entry(
        4,
        vec![
            version(1, "d", agent(BEN), 10),
            version(2, "d", agent(ADA), 110),
            version(3, "d", agent(BEN), 120),
        ],
    );
    memory.entry(
        5,
        vec![
            version(1, "e", agent(ADA), 110),
            version(2, "e", Author::person(), 120),
            version(3, "e", agent(ADA), 130),
        ],
    );
    memory.entry(6, vec![version(1, "f", agent(ADA), 99)]);

    let plan = memory.plan();

    assert_eq!(ids(&plan.archived), [id(1), id(2)]);
    let reverted: Vec<_> = plan
        .reverted
        .iter()
        .map(|revert| (revert.entry.id, revert.earlier.number))
        .collect();
    assert_eq!(reverted, [(id(3), 1)]);
    assert!(plan.reverted[0].earlier.has_person_word);
    let kept: Vec<_> = plan
        .kept
        .iter()
        .map(|kept| (kept.entry.id, kept.reason.clone()))
        .collect();
    assert_eq!(
        kept,
        [
            (id(4), KeptReason::ChangedLater(agent(BEN))),
            (id(5), KeptReason::ChangedLater(Author::person())),
        ]
    );
}

#[test]
fn an_earlier_title_that_is_in_use_and_a_version_that_is_gone_keep_the_entry() {
    let mut memory = Memory::default();
    let renamed = |now: &str| {
        vec![
            version(1, "Port", agent(BEN), 10),
            version(2, now, agent(ADA), 110),
        ]
    };
    memory.entry(1, renamed("one"));
    memory.entry(2, renamed("two"));
    memory.entry(3, vec![version(8, "gone", agent(ADA), 110)]);

    let plan = memory.plan();
    assert_eq!(plan.reverted.len(), 1, "only one entry gets the title");
    let kept: Vec<_> = plan.kept.iter().map(|kept| kept.reason.clone()).collect();
    assert_eq!(kept, [KeptReason::TitleInUse, KeptReason::VersionGone]);

    memory.entry(4, vec![version(1, "PORT", agent(BEN), 10)]);
    assert_eq!(memory.plan().reverted, Vec::new());
}

#[test]
fn the_waiting_proposals_of_the_agent_go_and_those_of_an_archived_entry_too() {
    let mut memory = Memory::default();
    memory.entry(1, vec![version(1, "a", agent(ADA), 110)]);
    memory.entry(2, vec![version(1, "b", agent(BEN), 10)]);
    memory
        .entry(3, vec![version(1, "c", agent(ADA), 110)])
        .state = EntryState::Proposed;
    memory.entry(4, vec![version(1, "d", agent(ADA), 90)]).state = EntryState::Proposed;
    memory.change(11, 1, BEN, 120);
    memory.change(12, 2, ADA, 120);
    memory.change(13, 2, ADA, 90);
    memory.change(14, 2, BEN, 120);

    let rejected: Vec<_> = memory
        .plan()
        .rejected
        .iter()
        .map(|item| (item.id, item.changed_entry))
        .collect();

    assert_eq!(
        rejected,
        [(id(3), None), (id(11), Some(id(1))), (id(12), Some(id(2)))]
    );
}

#[test]
fn an_undo_that_ran_leaves_nothing_to_undo() {
    let mut memory = Memory::default();
    let right = version(1, "a", agent(BEN), 10);
    let undone = brought_back(&right, 3, 200);
    memory.entry(1, vec![right, version(2, "a", agent(ADA), 110), undone]);
    memory
        .entry(2, vec![version(1, "b", agent(ADA), 110)])
        .state = EntryState::Archived;

    let plan = memory.plan();

    assert!(plan.is_empty());
    assert_eq!(plan.kept, Vec::new());
}

/// The words that the first undo took away stay away, whoever wrote the ones
/// that it brought back.
#[test]
fn a_later_undo_does_not_undo_an_earlier_one() {
    for author in [ADA, BEN] {
        let mut memory = Memory::default();
        let right = version(1, "a", agent(author), 10);
        let undone = brought_back(&right, 3, 200);
        memory.entry(1, vec![right, version(2, "a", agent(ADA), 110), undone]);

        let source = UndoSource {
            entries: memory.entries,
            versions: memory.versions,
            proposals: Vec::new(),
        };
        let plan = UndoPlan::of(source, author, at(150));

        assert_eq!(plan, UndoPlan::default(), "{author}");
    }
}

#[test]
fn a_version_of_an_undo_is_no_later_change_of_its_author() {
    let mut memory = Memory::default();
    let right = version(1, "a", agent(BEN), 10);
    let undone = brought_back(&right, 3, 200);
    let again = version(4, "a", agent(ADA), 210);
    memory.entry(
        1,
        vec![right, version(2, "a", agent(ADA), 110), undone, again],
    );

    let plan = memory.plan();

    assert_eq!(plan.kept, Vec::new());
    assert_eq!(plan.reverted[0].earlier.number, 1);
}

#[test]
fn the_id_moves_with_every_line_of_the_plan() {
    let mut memory = Memory::default();
    memory.entry(1, vec![version(1, "a", agent(ADA), 110)]);
    memory.entry(
        2,
        vec![
            version(1, "Port", agent(BEN), 10),
            version(2, "Branch", agent(ADA), 110),
        ],
    );
    memory.entry(3, vec![version(1, "port", agent(BEN), 10)]);
    let first = memory.plan().id();
    assert_eq!(memory.plan().id(), first);

    let mut seen = HashSet::from([first]);
    memory.entries[0].pinned_at = Some(at(120));
    assert!(seen.insert(memory.plan().id()), "a pin");
    memory.entries[2].state = EntryState::Archived;
    assert!(seen.insert(memory.plan().id()), "a title that got free");
    memory.change(11, 1, BEN, 120);
    assert!(seen.insert(memory.plan().id()), "a proposal");
    memory.entries[0].state = EntryState::Archived;
    assert!(seen.insert(memory.plan().id()), "an archive");
}
