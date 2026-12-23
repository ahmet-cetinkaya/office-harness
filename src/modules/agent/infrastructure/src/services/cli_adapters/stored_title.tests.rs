// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use tempfile::TempDir;

use super::*;

const ID: &str = "11111111-1111-4111-8111-111111111111";
const OTHER_ID: &str = "22222222-2222-4222-8222-222222222222";

struct Home {
    folder: TempDir,
    environment: Vec<(String, String)>,
}

impl Home {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("home");
        let home = folder.path().to_string_lossy().into_owned();
        Self {
            folder,
            environment: vec![("HOME".to_owned(), home)],
        }
    }

    fn write(&self, path: &str, lines: &[String]) -> PathBuf {
        let file = self.folder.path().join(path);
        fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        fs::write(&file, lines.join("\n") + "\n").expect("file");
        file
    }

    fn read(&self, program: &str) -> Result<Option<String>, String> {
        read(
            &PresenceQuery {
                program,
                fixed_arguments: &[],
                flags: &[],
                cli_session_id: ID,
                working_folder: self.folder.path(),
                environment: &self.environment,
            },
            Instant::now() + Duration::from_secs(10),
        )
    }
}

fn claude_title(name: &str) -> String {
    format!(r#"{{"type":"custom-title","customTitle":"{name}","sessionId":"{ID}"}}"#)
}

#[test]
fn claude_gives_the_last_title_of_the_transcript_and_the_file_stays_as_it_was() {
    let home = Home::new();
    let file = home.write(
        &format!(".claude/projects/-work/{ID}.jsonl"),
        &[
            claude_title("old name"),
            r#"{"type":"user","message":"custom-title"}"#.to_owned(),
            claude_title("new @name /x"),
            r#"{"type":"assistant"}"#.to_owned(),
            "not json".to_owned(),
        ],
    );
    let before = fs::read(&file).expect("file");

    assert_eq!(home.read("claude"), Ok(Some("new @name /x".to_owned())));
    assert_eq!(fs::read(&file).expect("file"), before);
}

#[test]
fn claude_with_no_title_or_no_transcript_gives_none_or_a_reason() {
    let home = Home::new();
    home.write(".claude/projects/-work/other.jsonl", &[]);
    assert_eq!(home.read("claude"), Err(REASON_NO_SESSION_FILE.to_owned()));
    home.write(
        &format!(".claude/projects/-work/{ID}.jsonl"),
        &[r#"{"type":"user"}"#.to_owned()],
    );
    assert_eq!(home.read("claude"), Ok(None));
}

#[test]
fn codex_gives_the_last_name_of_its_own_session() {
    let home = Home::new();
    let line = |id: &str, name: &str| {
        format!(r#"{{"id":"{id}","thread_name":"{name}","updated_at":"2026-12-23T13:54:18Z"}}"#)
    };
    home.write(
        ".codex/session_index.jsonl",
        &[
            line(ID, "first prompt"),
            line(ID, "Fix login"),
            line(OTHER_ID, "Another"),
        ],
    );

    assert_eq!(home.read("codex"), Ok(Some("Fix login".to_owned())));
}

#[test]
fn pi_gives_the_last_name_of_the_session_file() {
    let home = Home::new();
    let physical = pi_sessions::physical_folder(home.folder.path()).expect("folder");
    let folder = pi_sessions::default_folder_name(&physical);
    home.write(
        &format!(".pi/agent/sessions/{folder}/2026_{ID}.jsonl"),
        &[
            format!(r#"{{"type":"session","id":"{ID}"}}"#),
            r#"{"type":"session_info","id":"a","name":"old name"}"#.to_owned(),
            r#"{"type":"session_info","id":"b","name":"new name"}"#.to_owned(),
        ],
    );

    assert_eq!(home.read("pi"), Ok(Some("new name".to_owned())));
}

#[test]
fn another_cli_and_a_file_that_is_a_link_are_not_read() {
    let home = Home::new();
    assert_eq!(home.read("gemini"), Err(REASON_NOT_READ.to_owned()));

    #[cfg(unix)]
    {
        let target = home.write("elsewhere.jsonl", &[]);
        fs::create_dir_all(home.folder.path().join(".codex")).expect("folder");
        std::os::unix::fs::symlink(
            target,
            home.folder.path().join(".codex/session_index.jsonl"),
        )
        .expect("link");
        assert_eq!(home.read("codex"), Err(REASON_UNREADABLE.to_owned()));
    }
}

#[test]
fn only_the_end_of_a_long_file_is_read() {
    let home = Home::new();
    let filler = "x".repeat(usize::try_from(MAX_TAIL_BYTES).expect("size"));
    home.write(
        &format!(".claude/projects/-work/{ID}.jsonl"),
        &[claude_title("too far back"), filler],
    );

    assert_eq!(home.read("claude"), Ok(None));
}
