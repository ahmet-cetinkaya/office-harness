// SPDX-License-Identifier: AGPL-3.0-or-later

use super::ApprovalScope;

#[test]
fn a_thread_starts_without_the_approval() {
    assert!(!ApprovalScope::is_entered());
}

#[test]
fn the_approval_ends_when_its_scope_drops() {
    {
        let _approval = ApprovalScope::enter();
        assert!(ApprovalScope::is_entered());
    }
    assert!(!ApprovalScope::is_entered());
}

#[test]
fn a_nested_scope_restores_the_outer_approval() {
    let _outer = ApprovalScope::enter();
    {
        let _inner = ApprovalScope::enter();
    }
    assert!(ApprovalScope::is_entered());
}
