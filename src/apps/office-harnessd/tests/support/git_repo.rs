// SPDX-License-Identifier: AGPL-3.0-or-later

//! The real git in a test's own repositories, and the base64 of the file
//! view answers.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

const BASE64_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const GIT_VARIABLE_PREFIX: &str = "GIT_";

/// Runs the real git in `folder`, with a home of its own beside the folder
/// and none of the caller's `GIT_*` variables.
pub fn git(folder: &Path, arguments: &[&str]) -> String {
    let home = folder.parent().expect("parent").join("home");
    fs::create_dir_all(&home).expect("home");
    let output = Command::new("git")
        .env_clear()
        .envs(std::env::vars().filter(|(name, _)| !name.starts_with(GIT_VARIABLE_PREFIX)))
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-C",
        ])
        .arg(folder)
        .args(arguments)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn commit_all(folder: &Path, message: &str) {
    git(folder, &["add", "--all"]);
    git(folder, &["commit", "--quiet", "-m", message]);
}

/// The bytes of a `content_base64` field.
pub fn decoded(content_base64: &Value) -> Vec<u8> {
    let text = content_base64.as_str().expect("base64 text");
    let mut bytes = Vec::new();
    let mut packed = 0_u32;
    let mut bits = 0;
    for character in text.bytes().take_while(|character| *character != b'=') {
        let value = BASE64_ALPHABET
            .iter()
            .position(|candidate| *candidate == character)
            .expect("a base64 character");
        packed = (packed << 6) | u32::try_from(value).expect("small");
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from((packed >> bits) & 0xff).expect("a byte"));
        }
    }
    bytes
}
