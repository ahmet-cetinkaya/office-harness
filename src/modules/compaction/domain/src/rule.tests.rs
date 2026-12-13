// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn rule(level: Option<u8>, daily: Option<&str>) -> Rule {
    Rule {
        share_level: level.map(|percent| ShareLevel::new(percent).expect("level")),
        daily_time: daily.map(|text| DailyTime::parse(text).expect("time")),
    }
}

#[test]
fn a_rule_with_neither_value_reads_off() {
    assert!(rule(None, None).is_off());
    assert_eq!(RuleText(rule(None, None)).to_string(), "off");
}

#[test]
fn a_share_level_reads_as_a_context_percent() {
    assert_eq!(
        RuleText(rule(Some(60), None)).to_string(),
        "compact at 60% context"
    );
}

#[test]
fn a_daily_time_reads_as_a_time() {
    assert_eq!(
        RuleText(rule(None, Some("07:05"))).to_string(),
        "daily at 07:05"
    );
}

#[test]
fn both_values_read_joined() {
    assert_eq!(
        RuleText(rule(Some(60), Some("23:59"))).to_string(),
        "compact at 60% context, and daily at 23:59"
    );
}
