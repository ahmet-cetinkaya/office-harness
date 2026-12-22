// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::VecDeque;
use std::sync::Mutex;

use tempfile::TempDir;

use super::*;

const PDF_BYTES: &[u8] = b"%PDF-1.7 a small document";
const TWENTY_FIVE_HOURS: Duration = Duration::from_hours(25);

fn folder_in(parent: &TempDir) -> CopyFolder {
    CopyFolder::new(parent.path().join("copies"))
}

fn names_in(folder: &CopyFolder) -> Vec<String> {
    let Ok(entries) = fs::read_dir(&folder.root) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Opens a PDF and answers the path that was handed to the program.
fn open_and_get_path(folder: &CopyFolder, bytes: &[u8], now: SystemTime) -> PathBuf {
    let mut opened = None;
    folder
        .open_pdf(bytes, now, |path| {
            opened = Some(path.to_owned());
            Ok(())
        })
        .expect("the PDF opens");
    opened.expect("the program was called")
}

#[test]
fn a_content_that_is_not_a_pdf_is_refused_and_nothing_is_written_or_opened() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);
    for bytes in [
        &b""[..],
        b"plain text",
        b"%PD",
        b"PK\x03\x04 a zip",
        b" %PDF-1.7 starts late",
        b"\x89PNG\r\n\x1a\n",
    ] {
        let result = folder.open_pdf(bytes, SystemTime::now(), |_| {
            panic!("the program must not be called")
        });
        assert!(matches!(result, Err(CopyError::NotPdf)), "{bytes:?}");
    }
    assert!(!folder.root.exists(), "no folder is made for a refusal");
}

#[test]
fn a_pdf_over_10_mb_is_refused() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);
    let mut bytes = PDF_BYTES.to_vec();
    bytes.resize(MAX_COPY_BYTES + 1, 0);

    let result = folder.open_pdf(&bytes, SystemTime::now(), |_| Ok(()));

    assert!(matches!(result, Err(CopyError::TooLarge)));
    assert_eq!(names_in(&folder), Vec::<String>::new());
}

#[test]
fn a_pdf_of_exactly_10_mb_is_written_whole() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);
    let mut bytes = PDF_BYTES.to_vec();
    bytes.resize(MAX_COPY_BYTES, 7);

    let path = open_and_get_path(&folder, &bytes, SystemTime::now());

    assert_eq!(fs::read(path).expect("copy"), bytes);
}

#[test]
fn a_pdf_is_written_to_the_private_folder_and_the_program_gets_that_path() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);

    let path = open_and_get_path(&folder, PDF_BYTES, SystemTime::now());

    assert_eq!(path.parent(), Some(folder.root.as_path()));
    assert_eq!(path.extension().and_then(|e| e.to_str()), Some("pdf"));
    assert_eq!(fs::read(&path).expect("copy"), PDF_BYTES);
}

#[cfg(unix)]
#[test]
fn the_folder_and_the_copy_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);

    let path = open_and_get_path(&folder, PDF_BYTES, SystemTime::now());

    let mode_of =
        |target: &Path| fs::metadata(target).expect("metadata").permissions().mode() & 0o777;
    assert_eq!(mode_of(&folder.root), 0o700);
    assert_eq!(mode_of(&path), 0o600);
}

#[test]
fn each_open_makes_its_own_copy_with_a_name_that_the_page_cannot_choose() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);

    let first = open_and_get_path(&folder, PDF_BYTES, SystemTime::now());
    let second = open_and_get_path(&folder, PDF_BYTES, SystemTime::now());

    assert_ne!(first, second);
    assert_eq!(names_in(&folder).len(), 2);
}

#[test]
fn a_copy_that_the_program_could_not_open_is_removed_and_the_failure_is_told() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);

    let result = folder.open_pdf(PDF_BYTES, SystemTime::now(), |_| {
        Err(io::Error::other("no program"))
    });

    assert!(matches!(result, Err(CopyError::Open(_))));
    assert_eq!(names_in(&folder), Vec::<String>::new());
}

#[test]
fn a_new_open_removes_the_copies_older_than_24_hours_and_keeps_the_newer_ones() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);
    let old = open_and_get_path(&folder, PDF_BYTES, SystemTime::now());
    let later = SystemTime::now() + TWENTY_FIVE_HOURS;
    let fresh = open_and_get_path(&folder, PDF_BYTES, later);

    assert!(!old.exists(), "the old copy is gone");
    assert!(fresh.exists(), "the new copy stays");

    let within_a_day = SystemTime::now() + Duration::from_hours(1);
    let newest = open_and_get_path(&folder, PDF_BYTES, within_a_day);
    assert!(fresh.exists(), "a copy of an hour ago stays");
    assert!(newest.exists());
}

#[test]
fn a_refused_content_removes_no_copy() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);
    let old = open_and_get_path(&folder, PDF_BYTES, SystemTime::now());

    let result = folder.open_pdf(b"not a pdf", SystemTime::now() + TWENTY_FIVE_HOURS, |_| {
        Ok(())
    });

    assert!(result.is_err());
    assert!(old.exists());
}

#[test]
fn remove_all_removes_every_copy_whatever_its_age() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);
    open_and_get_path(&folder, PDF_BYTES, SystemTime::now());
    open_and_get_path(&folder, PDF_BYTES, SystemTime::now());

    folder.remove_all().expect("removed");

    assert_eq!(names_in(&folder), Vec::<String>::new());
}

#[test]
fn remove_all_of_a_folder_that_is_not_there_is_not_an_error() {
    let parent = TempDir::new().expect("temp dir");
    let folder = folder_in(&parent);

    assert!(folder.remove_all().is_ok());
}

#[cfg(unix)]
#[test]
fn a_link_in_the_place_of_the_folder_is_refused() {
    let parent = TempDir::new().expect("temp dir");
    let target = parent.path().join("elsewhere");
    fs::create_dir(&target).expect("target");
    let folder = folder_in(&parent);
    std::os::unix::fs::symlink(&target, &folder.root).expect("link");

    let result = folder.open_pdf(PDF_BYTES, SystemTime::now(), |_| Ok(()));

    assert!(matches!(result, Err(CopyError::Folder(_))));
    assert_eq!(fs::read_dir(&target).expect("target").count(), 0);
}

#[cfg(unix)]
#[test]
fn a_cleanup_never_follows_a_link_in_the_place_of_the_folder() {
    let parent = TempDir::new().expect("temp dir");
    let target = parent.path().join("elsewhere");
    fs::create_dir(&target).expect("target");
    let kept = target.join("of-the-person.txt");
    fs::write(&kept, b"keep me").expect("file");
    let folder = folder_in(&parent);
    std::os::unix::fs::symlink(&target, &folder.root).expect("link");

    let result = folder.remove_all();

    assert!(result.is_err());
    assert_eq!(fs::read(&kept).expect("the file stays"), b"keep me");
}

/// The device folder of the system stands for a folder of another user.
#[cfg(unix)]
#[test]
fn a_folder_of_another_user_is_refused() {
    if nix::unistd::geteuid().is_root() {
        return;
    }

    let refusal = CopyFolder::new(PathBuf::from("/dev")).is_there();

    assert_eq!(
        refusal.expect_err("another user").kind(),
        ErrorKind::PermissionDenied
    );
}

#[test]
fn the_save_dialog_offers_the_last_part_of_the_name_and_never_a_folder() {
    for (page_name, offered) in [
        ("plan.pdf", "plan.pdf"),
        ("../../etc/passwd", "passwd"),
        ("C:\\Users\\a\\plan.zip", "plan.zip"),
        ("a\nb.txt", "ab.txt"),
        ("", "attachment"),
        ("..", "attachment"),
        ("dir/", "attachment"),
    ] {
        assert_eq!(suggested_file_name(page_name), offered, "{page_name:?}");
    }
}

/// An office that answers from a script, in order, and keeps every request.
struct ScriptedOffice {
    answers: Mutex<VecDeque<Result<Value, ApiError>>>,
    sent: Mutex<Vec<(String, Value)>>,
}

impl ScriptedOffice {
    fn answering(answers: Vec<Result<Value, ApiError>>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            sent: Mutex::new(Vec::new()),
        }
    }
}

impl OfficeRequests for ScriptedOffice {
    fn send(
        &self,
        kind: &str,
        fields: Value,
    ) -> impl std::future::Future<Output = Result<Value, ApiError>> + Send {
        self.sent
            .lock()
            .expect("sent")
            .push((kind.to_owned(), fields));
        let answer = self
            .answers
            .lock()
            .expect("answers")
            .pop_front()
            .expect("the script has an answer for each request");
        std::future::ready(answer)
    }
}

fn part(bytes: &[u8], end: bool) -> Value {
    json!({
        "data": STANDARD.encode(bytes),
        "size": 3,
        "end": end,
        "missing": false,
    })
}

#[tokio::test]
async fn a_download_joins_the_parts_from_offset_0_until_the_part_that_ends_it() {
    let office = ScriptedOffice::answering(vec![Ok(part(&[1, 2], false)), Ok(part(&[3], true))]);

    let bytes = download_attachment(&office, "a1").await.expect("bytes");

    assert_eq!(bytes, vec![1, 2, 3]);
    let sent = office.sent.lock().expect("sent").clone();
    assert_eq!(
        sent,
        vec![
            (
                READ_KIND.to_owned(),
                json!({"attachment_id": "a1", "offset": 0})
            ),
            (
                READ_KIND.to_owned(),
                json!({"attachment_id": "a1", "offset": 2})
            ),
        ]
    );
}

#[tokio::test]
async fn a_download_of_a_missing_file_is_a_failure() {
    let office = ScriptedOffice::answering(vec![Ok(
        json!({"data": "", "size": 3, "end": true, "missing": true}),
    )]);

    let error = download_attachment(&office, "a1")
        .await
        .expect_err("missing");

    assert_eq!(error.code, ATTACHMENT_COPY_FAILED);
    assert!(error.message.contains("missing"));
}

#[tokio::test]
async fn a_download_stops_at_a_refusal_of_the_office_a_stalled_part_and_an_unreadable_part() {
    let refused = ScriptedOffice::answering(vec![Err(ApiError::new("not_found", "gone"))]);
    assert_eq!(
        download_attachment(&refused, "a1")
            .await
            .expect_err("refused")
            .code,
        "not_found"
    );
    let stalled = ScriptedOffice::answering(vec![Ok(part(&[], false))]);
    assert!(download_attachment(&stalled, "a1").await.is_err());
    let unreadable = ScriptedOffice::answering(vec![Ok(json!({"data": "!!", "end": true}))]);
    assert!(download_attachment(&unreadable, "a1").await.is_err());
}

#[tokio::test]
async fn a_download_over_10_mb_is_a_failure() {
    let part_bytes = vec![0_u8; 524_288];
    let mut script: Vec<Result<Value, ApiError>> =
        (0..21).map(|_| Ok(part(&part_bytes, false))).collect();
    script.push(Ok(part(&[], true)));
    let office = ScriptedOffice::answering(script);

    let error = download_attachment(&office, "a1")
        .await
        .expect_err("too large");

    assert!(error.message.contains("10 MB"));
}
