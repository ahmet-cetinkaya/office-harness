// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn an_agent_gets_20_records_in_60_seconds_and_the_last_one_says_so() {
    let refusals = MemoryRefusals::default();
    let (one, other) = (AgentId::from_u128(1), AgentId::from_u128(2));
    let start = Instant::now();
    for _ in 1..RECORD_CAP {
        assert_eq!(refusals.count(one, start), RefusalRecord::Whole);
    }
    assert_eq!(refusals.count(one, start), RefusalRecord::Last);
    let just_before = start + PERIOD.checked_sub(Duration::from_millis(1)).expect("time");
    assert_eq!(refusals.count(one, just_before), RefusalRecord::Left);
    assert_eq!(refusals.count(other, just_before), RefusalRecord::Whole);
    assert_eq!(refusals.count(one, start + PERIOD), RefusalRecord::Whole);
}
