// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};

use super::*;

fn item(asker: u128, action: ConfirmationAction, target: &str) -> ConfirmationItem {
    ConfirmationItem::request(
        AgentId::from_u128(asker),
        "Ana".to_owned(),
        action,
        ConfirmationTargetKind::Agent,
        target.to_owned(),
        "Bo".to_owned(),
        Timestamp::from_unix_millis(5),
    )
}

#[test]
fn every_word_reads_back_to_its_variant() {
    for action in ConfirmationAction::ALL {
        assert_eq!(action.as_str().parse::<ConfirmationAction>(), Ok(*action));
    }
    for state in ConfirmationState::ALL {
        assert_eq!(state.as_str().parse::<ConfirmationState>(), Ok(*state));
    }
    for kind in ConfirmationTargetKind::ALL {
        assert_eq!(kind.as_str().parse::<ConfirmationTargetKind>(), Ok(*kind));
    }
}

#[test]
fn an_unknown_word_names_the_valid_ones() {
    let error = "burn".parse::<ConfirmationAction>().expect_err("unknown");

    assert!(error.0.contains("archive_agent, restore_agent"));
    assert!(error.0.ends_with(": burn"));
}

#[test]
fn a_new_request_is_open_with_its_own_id() {
    let first = item(1, ConfirmationAction::ArchiveAgent, "t");
    let second = item(1, ConfirmationAction::ArchiveAgent, "t");

    assert_eq!(first.state, ConfirmationState::Open);
    assert_ne!(first.id, second.id);
}

#[test]
fn the_key_includes_asker_action_target_and_secret_name() {
    let base = item(1, ConfirmationAction::GrantSecret, "t");
    let mut other_secret = base.clone();
    other_secret.secret_name = Some("TOKEN".to_owned());

    assert!(base.has_key_of(&item(1, ConfirmationAction::GrantSecret, "t")));
    assert!(!base.has_key_of(&item(2, ConfirmationAction::GrantSecret, "t")));
    assert!(!base.has_key_of(&item(1, ConfirmationAction::ArchiveAgent, "t")));
    assert!(!base.has_key_of(&item(1, ConfirmationAction::GrantSecret, "u")));
    assert!(!base.has_key_of(&other_secret));
}

#[test]
fn an_own_change_has_the_key_of_an_own_change_of_the_same_field_only() {
    let mut command = item(1, ConfirmationAction::OwnChange, "t");
    command.raw_new_command = Some("one".to_owned());
    let mut folder = item(1, ConfirmationAction::OwnChange, "t");
    folder.raw_new_folder = Some("/one".to_owned());
    let mut both = command.clone();
    both.raw_new_folder = Some("/two".to_owned());

    assert!(command.has_key_of(&command.clone()));
    assert!(!command.has_key_of(&folder));
    assert!(both.has_key_of(&command));
    assert!(both.has_key_of(&folder));
}

#[test]
fn an_item_involves_its_asker_and_its_agent_target_only() {
    let target = AgentId::from_u128(9);
    let agent_item = item(1, ConfirmationAction::ArchiveAgent, &target.to_string());
    let mut team_item = agent_item.clone();
    team_item.target_kind = ConfirmationTargetKind::Team;

    assert!(agent_item.involves_agent(AgentId::from_u128(1)));
    assert!(agent_item.involves_agent(target));
    assert!(!agent_item.involves_agent(AgentId::from_u128(3)));
    assert!(!team_item.involves_agent(target));
}

#[test]
fn only_three_states_end_deciding() {
    let ending: Vec<_> = ConfirmationState::ALL
        .iter()
        .filter(|state| state.ends_deciding())
        .collect();

    assert_eq!(ending.len(), 3);
}
