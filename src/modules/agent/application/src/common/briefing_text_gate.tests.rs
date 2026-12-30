// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use kernel::NoRedaction;

use super::*;

const LONG_ENOUGH_TO_PASS: Duration = Duration::from_millis(100);

#[derive(Default)]
struct CountingSource(AtomicUsize);

impl SecretValuesSource for CountingSource {
    fn learn_when_unknown(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn unknown_names(&self) -> Option<Vec<String>> {
        let is_asked = self.0.load(Ordering::SeqCst) > 0;
        Some(if is_asked {
            vec![]
        } else {
            vec!["KEY".to_owned()]
        })
    }
}

#[test]
fn a_writer_asks_for_the_values_and_a_change_of_the_values_does_not() {
    let gate = BriefingTextGate::new(Arc::new(NoRedaction));
    let source = Arc::new(CountingSource::default());
    assert!(!gate.knows_values(), "nobody can say it yet");
    gate.connect(source.clone());

    drop(gate.hold_for_values());
    assert_eq!(source.0.load(Ordering::SeqCst), 0);
    assert!(!gate.knows_values());
    drop(gate.hold());
    assert_eq!(source.0.load(Ordering::SeqCst), 1);
    assert!(gate.knows_values());
}

#[test]
fn a_clone_waits_until_the_gate_is_free() {
    let gate = BriefingTextGate::new(Arc::new(NoRedaction));
    let held = gate.hold();
    let (sender, passed) = mpsc::channel();
    let other = gate.clone();
    let waiting = thread::spawn(move || {
        let _held = other.hold_for_values();
        sender.send(()).expect("send");
    });

    assert!(passed.recv_timeout(LONG_ENOUGH_TO_PASS).is_err());
    drop(held);
    passed.recv().expect("the gate is free");
    waiting.join().expect("thread");
}
