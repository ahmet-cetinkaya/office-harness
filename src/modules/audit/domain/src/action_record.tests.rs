// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{ActionKind, ActionResult};

#[test]
fn every_action_name_parses_back_to_its_action() {
    for kind in ActionKind::ALL {
        assert_eq!(kind.as_str().parse::<ActionKind>(), Ok(kind));
    }
}

#[test]
fn an_unknown_action_name_is_named_in_the_error() {
    let error = "explode".parse::<ActionKind>().expect_err("unknown");

    assert_eq!(error.to_string(), "unknown action: explode");
}

#[test]
fn a_result_round_trips_through_its_text() {
    assert_eq!(
        ActionResult::from_text(ActionResult::Ok.as_text()),
        ActionResult::Ok
    );
    let failed = ActionResult::Failed("no such folder".to_owned());
    assert_eq!(ActionResult::from_text(failed.as_text()), failed);
}

#[test]
fn hold_and_release_have_their_wire_names() {
    assert_eq!(ActionKind::Hold.as_str(), "hold");
    assert_eq!(ActionKind::Release.as_str(), "release");
    assert_eq!("hold".parse::<ActionKind>(), Ok(ActionKind::Hold));
    assert_eq!("release".parse::<ActionKind>(), Ok(ActionKind::Release));
    assert_eq!(ActionKind::ALL.len(), 75);
}

#[test]
fn the_answer_kind_has_its_wire_name_and_one_more_kind_exists() {
    assert_eq!(ActionKind::Answer.as_str(), "answer");
    assert_eq!("answer".parse::<ActionKind>(), Ok(ActionKind::Answer));
    assert!(ActionKind::ALL.contains(&ActionKind::Answer));
    assert_eq!(ActionKind::ALL.len(), 75);
}

#[test]
fn the_references_kind_has_its_wire_name() {
    assert_eq!(ActionKind::References.as_str(), "references");
    assert_eq!(
        "references".parse::<ActionKind>(),
        Ok(ActionKind::References)
    );
}

#[test]
fn the_task_text_kind_has_its_wire_name() {
    assert_eq!(ActionKind::TaskText.as_str(), "task_text");
    assert_eq!("task_text".parse::<ActionKind>(), Ok(ActionKind::TaskText));
    assert_eq!(ActionKind::HelperLimit.as_str(), "helper_limit");
    assert_eq!(
        "helper_limit".parse::<ActionKind>(),
        Ok(ActionKind::HelperLimit)
    );
}

#[test]
fn the_end_leftover_kind_has_its_wire_name() {
    assert_eq!(ActionKind::EndLeftover.as_str(), "end_leftover");
    assert_eq!(
        "end_leftover".parse::<ActionKind>(),
        Ok(ActionKind::EndLeftover)
    );
}

#[test]
fn the_report_kind_has_its_wire_name() {
    assert_eq!(ActionKind::Report.as_str(), "report");
    assert_eq!("report".parse::<ActionKind>(), Ok(ActionKind::Report));
}

#[test]
fn the_sleep_and_wake_kinds_have_their_wire_names() {
    assert_eq!(ActionKind::Sleep.as_str(), "sleep");
    assert_eq!("sleep".parse::<ActionKind>(), Ok(ActionKind::Sleep));
    assert_eq!(ActionKind::Wake.as_str(), "wake");
    assert_eq!("wake".parse::<ActionKind>(), Ok(ActionKind::Wake));
}

#[test]
fn the_end_kind_has_its_wire_name() {
    assert_eq!(ActionKind::End.as_str(), "end");
    assert_eq!("end".parse::<ActionKind>(), Ok(ActionKind::End));
    assert_eq!(ActionKind::Dismiss.as_str(), "dismiss");
    assert_eq!("dismiss".parse::<ActionKind>(), Ok(ActionKind::Dismiss));
}

#[test]
fn the_board_card_delete_kind_has_its_wire_name() {
    assert_eq!(ActionKind::BoardCardDelete.as_str(), "board_card_delete");
    assert_eq!(
        "board_card_delete".parse::<ActionKind>(),
        Ok(ActionKind::BoardCardDelete)
    );
}

#[test]
fn the_definition_change_kind_has_its_wire_name() {
    assert_eq!(ActionKind::DefinitionChange.as_str(), "definition_change");
    assert_eq!(
        "definition_change".parse::<ActionKind>(),
        Ok(ActionKind::DefinitionChange)
    );
}

#[test]
fn the_place_change_kind_has_its_wire_name() {
    assert_eq!(ActionKind::PlaceChange.as_str(), "place_change");
    assert_eq!(
        "place_change".parse::<ActionKind>(),
        Ok(ActionKind::PlaceChange)
    );
}

#[test]
fn the_task_session_kinds_have_their_wire_names() {
    let kinds = [
        (ActionKind::TaskSessionOpened, "task_session_opened"),
        (ActionKind::TaskSessionNamed, "task_session_named"),
        (ActionKind::TaskNameInOffice, "task_name_in_office"),
        (ActionKind::TaskSessionReopened, "task_session_reopened"),
        (ActionKind::TaskCutOff, "task_cut_off"),
    ];
    for (kind, wire) in kinds {
        assert_eq!(kind.as_str(), wire);
        assert_eq!(wire.parse::<ActionKind>(), Ok(kind));
    }
}

#[test]
fn the_entry_withdrawn_kind_has_its_wire_name() {
    assert_eq!(ActionKind::EntryWithdrawn.as_str(), "entry_withdrawn");
    assert_eq!(
        "entry_withdrawn".parse::<ActionKind>(),
        Ok(ActionKind::EntryWithdrawn)
    );
}

#[test]
fn the_entry_edited_kind_has_its_wire_name() {
    assert_eq!(ActionKind::EntryEdited.as_str(), "entry_edited");
    assert_eq!(
        "entry_edited".parse::<ActionKind>(),
        Ok(ActionKind::EntryEdited)
    );
}

#[test]
fn the_backup_kinds_have_their_wire_names() {
    assert_eq!(ActionKind::Export.as_str(), "export");
    assert_eq!("export".parse::<ActionKind>(), Ok(ActionKind::Export));
    assert_eq!(ActionKind::Import.as_str(), "import");
    assert_eq!("import".parse::<ActionKind>(), Ok(ActionKind::Import));
}

#[test]
fn the_kept_and_lost_entry_kinds_have_their_wire_names() {
    for (kind, word) in [
        (ActionKind::EntriesKept, "entries_kept"),
        (ActionKind::EntriesLost, "entries_lost"),
    ] {
        assert_eq!(kind.as_str(), word);
        assert_eq!(word.parse::<ActionKind>(), Ok(kind));
    }
}

#[test]
fn the_archive_and_restore_kinds_have_their_wire_names() {
    assert_eq!(ActionKind::Archive.as_str(), "archive");
    assert_eq!(ActionKind::Restore.as_str(), "restore");
    assert_eq!("archive".parse::<ActionKind>(), Ok(ActionKind::Archive));
    assert_eq!("restore".parse::<ActionKind>(), Ok(ActionKind::Restore));
}

#[test]
fn the_structure_kinds_have_their_wire_names() {
    for (kind, name) in [
        (ActionKind::StructureChange, "structure_change"),
        (ActionKind::ConfirmationRequested, "confirmation_requested"),
        (ActionKind::ConfirmationDecided, "confirmation_decided"),
        (ActionKind::PendingChangeDropped, "pending_change_dropped"),
    ] {
        assert_eq!(kind.as_str(), name);
        assert_eq!(name.parse::<ActionKind>(), Ok(kind));
    }
}

#[test]
fn the_briefing_persona_and_system_prompt_kinds_have_their_wire_names() {
    for (kind, name) in [
        (ActionKind::BriefingGiven, "briefing_given"),
        (ActionKind::BriefingUpdateGiven, "briefing_update_given"),
        (ActionKind::PersonaChange, "persona_change"),
        (ActionKind::SystemPromptChange, "system_prompt_change"),
        (ActionKind::SystemPromptRestore, "system_prompt_restore"),
        (ActionKind::SessionRename, "session_rename"),
        (ActionKind::MemoryEntryAdd, "memory_entry_add"),
        (ActionKind::MemoryEntryReplace, "memory_entry_replace"),
        (ActionKind::MemoryEntryPropose, "memory_entry_propose"),
        (ActionKind::MemoryChangePropose, "memory_change_propose"),
        (ActionKind::MemoryEntryPin, "memory_entry_pin"),
        (ActionKind::MemoryEntryUnpin, "memory_entry_unpin"),
        (ActionKind::MemoryEntryConfirm, "memory_entry_confirm"),
        (ActionKind::MemoryEntryArchive, "memory_entry_archive"),
        (ActionKind::MemoryEntryRestore, "memory_entry_restore"),
        (ActionKind::MemoryEntryDelete, "memory_entry_delete"),
        (ActionKind::MemoryProposalApprove, "memory_proposal_approve"),
        (
            ActionKind::MemoryProposalApproveEdited,
            "memory_proposal_approve_edited",
        ),
        (ActionKind::MemoryProposalReject, "memory_proposal_reject"),
        (ActionKind::MemoryUndo, "memory_undo"),
        (ActionKind::MemoryRemovalPropose, "memory_removal_propose"),
        (ActionKind::MemoryMeaningOn, "memory_meaning_on"),
        (ActionKind::MemoryMeaningOff, "memory_meaning_off"),
        (ActionKind::MemoryMeaningChange, "memory_meaning_change"),
        (ActionKind::ExpertModeOn, "expert_mode_on"),
        (ActionKind::ExpertModeOff, "expert_mode_off"),
        (ActionKind::KeepAwakeChange, "keep_awake_change"),
    ] {
        assert_eq!(kind.as_str(), name);
        assert_eq!(name.parse::<ActionKind>(), Ok(kind));
    }
}
