// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_three_trigger_texts() {
    let level = ShareLevel::new(60).expect("level");
    let time = DailyTime::parse("07:05").expect("time");
    assert_eq!(
        TriggerText::ShareLevel(level).to_string(),
        "share level 60%"
    );
    assert_eq!(TriggerText::DailyTime(time).to_string(), "daily time 07:05");
    assert_eq!(TriggerText::CompactNow.to_string(), "compact now");
}

#[test]
fn a_stored_trigger_reads_back() {
    for trigger in [Trigger::ShareLevel, Trigger::DailyTime, Trigger::CompactNow] {
        assert_eq!(Trigger::from_stored(trigger.as_stored()), Some(trigger));
    }
    assert_eq!(Trigger::from_stored("other"), None);
}
