// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use kernel::Actor;

thread_local! {
    static CURRENT: Cell<Actor> = const { Cell::new(Actor::User) };
    static LABEL: RefCell<Option<Arc<str>>> = const { RefCell::new(None) };
    static MAKER: RefCell<Option<Arc<str>>> = const { RefCell::new(None) };
}

/// Restores the actor, the label and the maker that were current before
/// [`ActorScope::enter`] or [`ActorScope::enter_labeled`].
///
/// Every use case shares one journal and a request runs on one blocking
/// thread, so one scope guard replaces an actor parameter on every command.
/// The fields hold what was current before the scope.
#[must_use]
pub struct ActorScope {
    actor: Actor,
    label: Option<Arc<str>>,
    maker: Option<Arc<str>>,
}

impl ActorScope {
    /// Enters `actor` with no label.
    pub fn enter(actor: Actor) -> Self {
        Self::enter_with(actor, None, None)
    }

    /// Enters `actor` with a label that the journal writes beside it, such as
    /// the name a schedule has now (0025 D7).
    pub fn enter_labeled(actor: Actor, label: impl Into<Arc<str>>) -> Self {
        Self::enter_with(actor, Some(label.into()), None)
    }

    /// Enters a schedule run: `label` is the schedule's name now and `maker`
    /// the name of the agent that made the schedule, `None` for the person
    /// (0035).
    pub fn enter_schedule(actor: Actor, label: impl Into<Arc<str>>, maker: Option<&str>) -> Self {
        Self::enter_with(actor, Some(label.into()), maker.map(Arc::from))
    }

    fn enter_with(actor: Actor, label: Option<Arc<str>>, maker: Option<Arc<str>>) -> Self {
        let outer_actor = CURRENT.replace(actor);
        let outer_label = LABEL.replace(label);
        let outer_maker = MAKER.replace(maker);
        Self {
            actor: outer_actor,
            label: outer_label,
            maker: outer_maker,
        }
    }

    #[must_use]
    pub fn label() -> Option<Arc<str>> {
        LABEL.with_borrow(Clone::clone)
    }

    #[must_use]
    pub fn maker() -> Option<Arc<str>> {
        MAKER.with_borrow(Clone::clone)
    }

    #[must_use]
    pub fn current() -> Actor {
        CURRENT.get()
    }
}

impl Drop for ActorScope {
    fn drop(&mut self) {
        CURRENT.set(self.actor);
        LABEL.set(self.label.take());
        MAKER.set(self.maker.take());
    }
}

#[cfg(test)]
#[path = "actor_scope.tests.rs"]
mod tests;
