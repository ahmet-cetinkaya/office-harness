// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use super::*;

pub struct FakeClock {
    now: Mutex<Duration>,
}

impl FakeClock {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            now: Mutex::new(Duration::ZERO),
        })
    }

    pub fn advance(&self, by: Duration) {
        *self.now.lock().unwrap() += by;
    }
}

impl SlotClock for FakeClock {
    fn elapsed(&self) -> Duration {
        *self.now.lock().unwrap()
    }
}

#[test]
fn a_slot_holds_its_value_until_the_lifetime_is_over() {
    let clock = FakeClock::new();
    let mut holder = SlotHolder::new(clock.clone(), "slot");
    let id = holder.put(7);
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_millis(1)));
    assert_eq!(holder.get(&id), Some(&7));
}

#[test]
fn a_value_is_changed_in_place_under_its_id_only() {
    let mut holder = SlotHolder::new(FakeClock::new(), "slot");
    let id = holder.put(7);
    *holder.get_mut(&id).unwrap() += 1;
    assert_eq!(holder.get(&id), Some(&8));
    assert!(holder.get_mut("other").is_none());
}

#[test]
fn a_slot_ends_after_the_lifetime() {
    let clock = FakeClock::new();
    let mut holder = SlotHolder::new(clock.clone(), "slot");
    let id = holder.put(7);
    clock.advance(SLOT_LIFETIME);
    assert_eq!(holder.get(&id), None);
}

#[test]
fn a_next_put_replaces_the_slot() {
    let mut holder = SlotHolder::new(FakeClock::new(), "slot");
    let first = holder.put(1);
    let second = holder.put(2);
    assert_ne!(first, second);
    assert_eq!(holder.get(&first), None);
    assert_eq!(holder.get(&second), Some(&2));
}

#[test]
fn remove_of_another_id_keeps_the_slot() {
    let mut holder = SlotHolder::new(FakeClock::new(), "slot");
    let id = holder.put(1);
    holder.remove("slot-99");
    assert_eq!(holder.get(&id), Some(&1));
    holder.remove(&id);
    assert_eq!(holder.get(&id), None);
}

#[test]
fn store_again_changes_the_value_and_starts_the_lifetime_again() {
    let clock = FakeClock::new();
    let mut holder = SlotHolder::new(clock.clone(), "slot");
    let id = holder.put(1);
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_millis(1)));

    holder.store_again(&id, 2);
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_millis(1)));
    assert_eq!(holder.get(&id), Some(&2));
    clock.advance(Duration::from_millis(1));
    assert_eq!(holder.get(&id), None);
}

#[test]
fn store_again_keeps_the_value_after_the_slot_ended() {
    let clock = FakeClock::new();
    let mut holder = SlotHolder::new(clock.clone(), "slot");
    let id = holder.put(1);
    clock.advance(SLOT_LIFETIME);

    holder.store_again(&id, 2);

    assert_eq!(holder.get(&id), Some(&2));
}

#[test]
fn restart_gives_the_slot_of_the_id_a_full_lifetime_and_no_other() {
    let clock = FakeClock::new();
    let mut holder = SlotHolder::new(clock.clone(), "slot");
    let id = holder.put(1);
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_millis(1)));

    holder.restart("slot-99");
    holder.restart(&id);
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_millis(1)));

    assert_eq!(holder.get(&id), Some(&1));
}

/// A counter started again at a server restart, so an id from before named
/// the new slot.
#[test]
fn a_new_holder_never_gives_an_id_of_an_earlier_one() {
    let clock = FakeClock::new();
    let first = SlotHolder::new(clock.clone(), "export").put(1);
    let second = SlotHolder::new(clock, "export").put(1);

    assert_ne!(first, second);
}
