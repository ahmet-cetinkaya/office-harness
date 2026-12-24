// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_first_version_in_a_text_is_read() {
    assert_eq!(
        parse_version("2.1.322 (Claude Code)"),
        Some(CliVersion::new(2, 1, 322))
    );
    assert_eq!(
        parse_version("claude version v10.20.30-beta"),
        Some(CliVersion::new(10, 20, 30))
    );
    assert_eq!(parse_version("no version here"), None);
    assert_eq!(parse_version("1.2"), None);
    assert_eq!(parse_version("1.2.3.4"), None);
    assert_eq!(parse_version(""), None);
}

#[test]
fn a_version_below_the_minimum_does_not_support_hooks() {
    assert!(CliVersion::new(2, 1, 294) < MIN_HOOK_VERSION);
    assert!(CliVersion::new(2, 1, 295) >= MIN_HOOK_VERSION);
    assert!(CliVersion::new(3, 0, 0) >= MIN_HOOK_VERSION);
    assert!(MIN_NAME_VERSION <= MIN_HOOK_VERSION);
}

#[test]
fn the_settings_file_holds_only_hooks_and_no_secret() {
    let text = settings_file_text(4321, "session-1");
    let file: Value = serde_json::from_str(&text).expect("json");
    let top: Vec<_> = file.as_object().expect("object").keys().collect();
    assert_eq!(top, vec!["hooks"]);
    let hooks = file["hooks"].as_object().expect("hooks");
    let mut events: Vec<_> = hooks.keys().map(String::as_str).collect();
    events.sort_unstable();
    let mut wanted = HOOK_EVENTS.to_vec();
    wanted.sort_unstable();
    assert_eq!(events, wanted);
    let hook = &hooks["Stop"][0]["hooks"][0];
    assert_eq!(hook["type"], "http");
    assert_eq!(hook["url"], "http://127.0.0.1:4321/v1/hook/session-1");
    assert_eq!(hook["timeout"], HOOK_TIMEOUT_SECONDS);
    assert_eq!(hook["allowedEnvVars"], json!([HOOK_SECRET_VARIABLE]));
    assert_eq!(
        hook["headers"]["Authorization"],
        format!("Bearer ${HOOK_SECRET_VARIABLE}")
    );
}
