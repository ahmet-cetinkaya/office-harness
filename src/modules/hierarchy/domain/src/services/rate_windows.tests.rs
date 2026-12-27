// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const SENDER: u128 = 1;
const TARGET: u128 = 2;
const OTHER_TARGET: u128 = 3;

fn id(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn at_seconds(seconds: i64) -> Timestamp {
    Timestamp::from_unix_millis(seconds * MILLIS_PER_SECOND)
}

fn directive_to(target: u128) -> AgentAction {
    AgentAction::Directive { target: id(target) }
}

/// Limits wide enough that only the kind under test can refuse.
fn wide_limits() -> RateLimits {
    RateLimits {
        directive: 100,
        directive_target: 100,
        create: 100,
        lifecycle: 100,
        report: 100,
        secret_read: 100,
        board_change: 100,
        schedule_change: 100,
        structure_change: 100,
        memory_write: 100,
    }
}

fn assert_passes_limit_then_refuses(
    action: AgentAction,
    limits: &RateLimits,
    kind: LimitKind,
    allowed: u32,
) {
    let mut windows = RateWindows::default();
    for _ in 0..allowed {
        assert_eq!(
            windows.try_take(id(SENDER), action, limits, at_seconds(0)),
            Ok(())
        );
    }
    assert_eq!(
        windows.try_take(id(SENDER), action, limits, at_seconds(0)),
        Err(LimitRefusal { kind, allowed })
    );
}

#[test]
fn exactly_the_directive_limit_passes_and_the_next_is_refused() {
    let limits = RateLimits {
        directive: 4,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(directive_to(TARGET), &limits, LimitKind::Directive, 4);
}

#[test]
fn exactly_the_target_limit_passes_and_the_next_is_refused() {
    let limits = RateLimits {
        directive_target: 2,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(directive_to(TARGET), &limits, LimitKind::DirectiveTarget, 2);
}

#[test]
fn exactly_the_create_limit_passes_and_the_next_is_refused() {
    let limits = RateLimits {
        create: 5,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(AgentAction::Create, &limits, LimitKind::Create, 5);
}

#[test]
fn exactly_the_lifecycle_limit_passes_and_the_next_is_refused() {
    let limits = RateLimits {
        lifecycle: 3,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(AgentAction::Lifecycle, &limits, LimitKind::Lifecycle, 3);
}

#[test]
fn exactly_the_report_limit_passes_and_the_next_is_refused() {
    let limits = RateLimits {
        report: 5,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(AgentAction::Report, &limits, LimitKind::Report, 5);
}

#[test]
fn exactly_the_secret_read_limit_passes_and_the_next_is_refused() {
    let limits = RateLimits {
        secret_read: 4,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(AgentAction::SecretRead, &limits, LimitKind::SecretRead, 4);
}

#[test]
fn a_secret_read_takes_no_report_slot() {
    let limits = RateLimits {
        report: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    for _ in 0..5 {
        assert_eq!(
            windows.try_take(id(SENDER), AgentAction::SecretRead, &limits, at_seconds(0)),
            Ok(())
        );
    }
}

#[test]
fn reports_take_no_directive_slot() {
    let limits = RateLimits {
        directive: 1,
        directive_target: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    for _ in 0..5 {
        assert_eq!(
            windows.try_take(id(SENDER), AgentAction::Report, &limits, at_seconds(0)),
            Ok(())
        );
    }
    assert_eq!(
        windows.try_take(id(SENDER), directive_to(TARGET), &limits, at_seconds(0)),
        Ok(())
    );
}

#[test]
fn a_slot_frees_after_sixty_seconds() {
    let limits = RateLimits {
        create: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    windows
        .try_take(id(SENDER), AgentAction::Create, &limits, at_seconds(0))
        .unwrap();
    assert!(
        windows
            .try_take(id(SENDER), AgentAction::Create, &limits, at_seconds(59))
            .is_err()
    );
    assert_eq!(
        windows.try_take(id(SENDER), AgentAction::Create, &limits, at_seconds(60)),
        Ok(())
    );
}

#[test]
fn a_refused_action_takes_no_slot() {
    let limits = RateLimits {
        create: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    windows
        .try_take(id(SENDER), AgentAction::Create, &limits, at_seconds(0))
        .unwrap();
    // The refusal at 30 s must not push the free slot past 60 s.
    assert!(
        windows
            .try_take(id(SENDER), AgentAction::Create, &limits, at_seconds(30))
            .is_err()
    );
    assert_eq!(
        windows.try_take(id(SENDER), AgentAction::Create, &limits, at_seconds(60)),
        Ok(())
    );
}

#[test]
fn a_target_refusal_leaves_the_sender_window_untouched() {
    let limits = RateLimits {
        directive: 2,
        directive_target: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    let now = at_seconds(0);
    windows
        .try_take(id(SENDER), directive_to(TARGET), &limits, now)
        .unwrap();
    assert!(
        windows
            .try_take(id(SENDER), directive_to(TARGET), &limits, now)
            .is_err()
    );
    assert_eq!(
        windows.try_take(id(SENDER), directive_to(OTHER_TARGET), &limits, now),
        Ok(())
    );
}

#[test]
fn a_directive_counts_in_both_windows_and_the_target_limit_is_per_target() {
    let limits = RateLimits {
        directive: 3,
        directive_target: 2,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    let now = at_seconds(0);
    for target in [TARGET, TARGET, OTHER_TARGET] {
        assert_eq!(
            windows.try_take(id(SENDER), directive_to(target), &limits, now),
            Ok(())
        );
    }
    // The sender window is full (3 of 3), checked before the target window.
    assert_eq!(
        windows
            .try_take(id(SENDER), directive_to(OTHER_TARGET), &limits, now)
            .unwrap_err()
            .kind,
        LimitKind::Directive
    );
}

#[test]
fn the_target_window_refuses_one_target_while_another_passes() {
    let limits = RateLimits {
        directive_target: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    let now = at_seconds(0);
    windows
        .try_take(id(SENDER), directive_to(TARGET), &limits, now)
        .unwrap();
    assert_eq!(
        windows
            .try_take(id(SENDER), directive_to(TARGET), &limits, now)
            .unwrap_err()
            .kind,
        LimitKind::DirectiveTarget
    );
    assert_eq!(
        windows.try_take(id(SENDER), directive_to(OTHER_TARGET), &limits, now),
        Ok(())
    );
}

#[test]
fn defaults_and_refusal_text_follow_the_table() {
    let limits = RateLimits::default();
    assert_eq!(
        (
            limits.directive,
            limits.directive_target,
            limits.create,
            limits.lifecycle,
            limits.report
        ),
        (10, 3, 5, 10, 5)
    );
    let refusal = LimitRefusal {
        kind: LimitKind::DirectiveTarget,
        allowed: 3,
    };
    assert_eq!(
        refusal.to_string(),
        "the limit \"directives sent to one target agent\" allows 3 per 60 seconds"
    );
}

#[test]
fn a_limit_of_zero_refuses_even_the_first_action() {
    let limits = RateLimits {
        lifecycle: 0,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    assert_eq!(
        windows.try_take(id(SENDER), AgentAction::Lifecycle, &limits, at_seconds(0)),
        Err(LimitRefusal {
            kind: LimitKind::Lifecycle,
            allowed: 0
        })
    );
}

#[test]
fn the_schedule_window_refuses_past_the_per_target_limit_naming_it() {
    let limits = RateLimits {
        directive_target: 3,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    for _ in 0..3 {
        assert_eq!(
            windows.try_take_scheduled(id(TARGET), &limits, at_seconds(0)),
            Ok(())
        );
    }
    let refusal = windows
        .try_take_scheduled(id(TARGET), &limits, at_seconds(0))
        .expect_err("the fourth is refused");
    assert_eq!(refusal.kind, LimitKind::DirectiveTarget);
    assert_eq!(refusal.allowed, 3);
}

#[test]
fn the_schedule_window_is_per_target_and_rolls_after_sixty_seconds() {
    let limits = RateLimits {
        directive_target: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    assert_eq!(
        windows.try_take_scheduled(id(TARGET), &limits, at_seconds(0)),
        Ok(())
    );
    assert_eq!(
        windows.try_take_scheduled(id(OTHER_TARGET), &limits, at_seconds(0)),
        Ok(())
    );
    assert!(
        windows
            .try_take_scheduled(id(TARGET), &limits, at_seconds(59))
            .is_err()
    );
    assert_eq!(
        windows.try_take_scheduled(id(TARGET), &limits, at_seconds(60)),
        Ok(())
    );
}

#[test]
fn a_full_schedule_window_never_refuses_an_agent_and_agents_never_fill_it() {
    let limits = RateLimits {
        directive_target: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    assert_eq!(
        windows.try_take_scheduled(id(TARGET), &limits, at_seconds(0)),
        Ok(())
    );
    assert_eq!(
        windows.try_take(id(SENDER), directive_to(TARGET), &limits, at_seconds(0)),
        Ok(())
    );
    let mut other = RateWindows::default();
    assert_eq!(
        other.try_take(id(SENDER), directive_to(TARGET), &limits, at_seconds(0)),
        Ok(())
    );
    assert_eq!(
        other.try_take_scheduled(id(TARGET), &limits, at_seconds(0)),
        Ok(())
    );
}

fn board_limits(board_change: u32) -> RateLimits {
    RateLimits {
        board_change,
        ..wide_limits()
    }
}

#[test]
fn board_changes_pass_up_to_the_limit_and_the_next_is_refused_with_its_value() {
    assert_passes_limit_then_refuses(
        AgentAction::BoardChange,
        &board_limits(20),
        LimitKind::BoardChange,
        20,
    );
}

#[test]
fn the_board_window_is_the_callers_own_and_slides_after_sixty_seconds() {
    let limits = board_limits(1);
    let mut windows = RateWindows::default();
    assert_eq!(
        windows.try_take(id(SENDER), AgentAction::BoardChange, &limits, at_seconds(0)),
        Ok(())
    );
    assert_eq!(
        windows.try_take(
            id(OTHER_TARGET),
            AgentAction::BoardChange,
            &limits,
            at_seconds(1)
        ),
        Ok(())
    );
    assert!(
        windows
            .try_take(
                id(SENDER),
                AgentAction::BoardChange,
                &limits,
                at_seconds(59)
            )
            .is_err()
    );
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::BoardChange,
            &limits,
            at_seconds(60)
        ),
        Ok(())
    );
}

#[test]
fn a_released_slot_leaves_the_window_as_before_and_frees_only_its_own_entry() {
    let limits = board_limits(2);
    let mut windows = RateWindows::default();
    for seconds in [0, 1] {
        assert_eq!(
            windows.try_take(
                id(SENDER),
                AgentAction::BoardChange,
                &limits,
                at_seconds(seconds)
            ),
            Ok(())
        );
    }
    // Two reservations are in flight; the first one keeps nothing.
    windows.release_board_change(id(SENDER), at_seconds(0));
    assert_eq!(
        windows.try_take(id(SENDER), AgentAction::BoardChange, &limits, at_seconds(2)),
        Ok(())
    );
    // The entry of the second reservation (at 1 s) is still there: the window
    // holds 2 entries again, so the next take is refused.
    assert!(
        windows
            .try_take(id(SENDER), AgentAction::BoardChange, &limits, at_seconds(3))
            .is_err()
    );
}

#[test]
fn releasing_a_slot_that_is_not_there_changes_nothing() {
    let mut windows = RateWindows::default();
    windows.release_board_change(id(SENDER), at_seconds(5));
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::BoardChange,
            &board_limits(1),
            at_seconds(5)
        ),
        Ok(())
    );
}

fn schedule_limits(schedule_change: u32) -> RateLimits {
    RateLimits {
        schedule_change,
        ..wide_limits()
    }
}

#[test]
fn schedule_changes_pass_up_to_the_limit_and_the_next_is_refused_with_its_value() {
    assert_passes_limit_then_refuses(
        AgentAction::ScheduleChange,
        &schedule_limits(10),
        LimitKind::ScheduleChange,
        10,
    );
}

#[test]
fn the_schedule_window_is_apart_from_the_board_window_and_slides_after_sixty_seconds() {
    let limits = RateLimits {
        board_change: 1,
        schedule_change: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    assert_eq!(
        windows.try_take(id(SENDER), AgentAction::BoardChange, &limits, at_seconds(0)),
        Ok(())
    );
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::ScheduleChange,
            &limits,
            at_seconds(1)
        ),
        Ok(())
    );
    assert!(
        windows
            .try_take(
                id(SENDER),
                AgentAction::ScheduleChange,
                &limits,
                at_seconds(60)
            )
            .is_err()
    );
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::ScheduleChange,
            &limits,
            at_seconds(61)
        ),
        Ok(())
    );
}

#[test]
fn a_released_schedule_slot_is_free_again() {
    let limits = schedule_limits(1);
    let mut windows = RateWindows::default();
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::ScheduleChange,
            &limits,
            at_seconds(0)
        ),
        Ok(())
    );
    windows.release_schedule_change(id(SENDER), at_seconds(0));
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::ScheduleChange,
            &limits,
            at_seconds(1)
        ),
        Ok(())
    );
}

#[test]
fn structure_changes_pass_up_to_the_limit_and_the_next_is_refused_with_its_value() {
    let limits = RateLimits {
        structure_change: 20,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(
        AgentAction::StructureChange,
        &limits,
        LimitKind::StructureChange,
        20,
    );
}

#[test]
fn a_released_structure_slot_is_free_again_in_the_window() {
    let limits = RateLimits {
        structure_change: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    windows
        .try_take(
            id(SENDER),
            AgentAction::StructureChange,
            &limits,
            at_seconds(0),
        )
        .expect("first");
    windows.release_structure_change(id(SENDER), at_seconds(0));
    assert_eq!(
        windows.try_take(
            id(SENDER),
            AgentAction::StructureChange,
            &limits,
            at_seconds(1)
        ),
        Ok(())
    );
}

#[test]
fn a_memory_write_over_the_limit_passes_once_a_slot_is_given_back() {
    let limits = RateLimits {
        memory_write: 20,
        ..wide_limits()
    };
    assert_passes_limit_then_refuses(
        AgentAction::MemoryWrite,
        &limits,
        LimitKind::MemoryWrite,
        20,
    );

    let one = RateLimits {
        memory_write: 1,
        ..wide_limits()
    };
    let mut windows = RateWindows::default();
    for second in 0..2 {
        windows
            .try_take(
                id(SENDER),
                AgentAction::MemoryWrite,
                &one,
                at_seconds(second),
            )
            .expect("free slot");
        windows.release_memory_write(id(SENDER), at_seconds(second));
    }
}
