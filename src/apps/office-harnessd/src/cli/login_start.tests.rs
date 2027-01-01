// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cell::{Cell, RefCell};

use tempfile::TempDir;

use super::super::LoginItemError;
use super::*;

const VERSION: &str = "1.2.3";

/// Records what the real login item would have been asked to do.
#[derive(Default)]
struct FakeLoginItem {
    enabled_program: RefCell<Option<PathBuf>>,
    enable_calls: Cell<u32>,
    refresh_calls: Cell<u32>,
    refuses: Cell<bool>,
}

impl LoginItem for FakeLoginItem {
    fn enable(&self, program: &Path) -> Result<(), LoginItemError> {
        if self.refuses.get() {
            return Err(LoginItemError("refused".to_owned()));
        }
        self.enable_calls.set(self.enable_calls.get() + 1);
        *self.enabled_program.borrow_mut() = Some(program.to_path_buf());
        Ok(())
    }

    fn refresh(&self) -> Result<(), LoginItemError> {
        self.refresh_calls.set(self.refresh_calls.get() + 1);
        Ok(())
    }

    fn disable(&self) -> Result<(), LoginItemError> {
        *self.enabled_program.borrow_mut() = None;
        Ok(())
    }

    fn is_enabled(&self) -> Result<bool, LoginItemError> {
        Ok(self.enabled_program.borrow().is_some())
    }
}

fn running_program(folder: &TempDir, content: &[u8]) -> PathBuf {
    let path = folder.path().join("running-office-harnessd");
    fs::write(&path, content).expect("write the running program");
    path
}

#[test]
fn register_copies_the_program_and_enables_the_copy() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);

    let installed = login_start
        .register(&running_program(&source, b"server"))
        .expect("register");

    assert_eq!(installed, login_start.installed_program());
    assert!(installed.starts_with(data.path().join("bin").join(VERSION)));
    assert_eq!(fs::read(&installed).expect("copy"), b"server");
    assert_eq!(*login_item.enabled_program.borrow(), Some(installed));
}

#[test]
fn register_twice_leaves_one_copy_and_one_entry() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    let program = running_program(&source, b"server");

    let first = login_start.register(&program).expect("first");
    let second = login_start.register(&program).expect("second");

    assert_eq!(first, second);
    let version_folder = first.parent().expect("version folder");
    assert_eq!(fs::read_dir(version_folder).expect("list").count(), 1);
    assert!(login_start.is_registered().expect("status"));
}

#[test]
fn register_replaces_a_copy_with_other_bytes() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    login_start
        .register(&running_program(&source, b"old build"))
        .expect("first");

    let installed = login_start
        .register(&running_program(&source, b"new build!"))
        .expect("second");

    assert_eq!(fs::read(installed).expect("copy"), b"new build!");
}

#[test]
fn a_new_version_gets_its_own_copy_and_keeps_the_old_one() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let program = running_program(&source, b"server");
    let old = LoginStart::new(data.path(), "1.0.0", &login_item)
        .register(&program)
        .expect("old");

    let new = LoginStart::new(data.path(), "2.0.0", &login_item)
        .register(&program)
        .expect("new");

    assert_ne!(old, new);
    assert!(old.exists());
    assert_eq!(*login_item.enabled_program.borrow(), Some(new));
}

#[test]
fn registering_from_the_installed_copy_keeps_it_whole() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    let installed = login_start
        .register(&running_program(&source, b"server"))
        .expect("first");

    login_start.register(&installed).expect("from the copy");

    assert_eq!(fs::read(installed).expect("copy"), b"server");
}

#[test]
fn a_refused_entry_is_an_error() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    login_item.refuses.set(true);
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);

    let outcome = login_start.register(&running_program(&source, b"server"));

    assert!(matches!(outcome, Err(CliError::LoginItem(_))));
    assert!(!login_start.is_registered().expect("status"));
}

#[test]
fn a_missing_program_is_an_error_that_names_the_copy() {
    let data = TempDir::new().expect("data folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);

    let outcome = login_start.register(&data.path().join("missing"));

    assert!(matches!(outcome, Err(CliError::Files { .. })));
    assert!(!login_start.is_registered().expect("status"));
}

#[test]
fn unregister_removes_the_entry_and_the_copies_but_not_other_files() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    login_start
        .register(&running_program(&source, b"server"))
        .expect("register");
    fs::write(data.path().join("office.db"), b"data").expect("database");

    login_start.unregister().expect("unregister");

    assert!(!login_start.is_registered().expect("status"));
    assert!(!data.path().join("bin").exists());
    assert!(data.path().join("office.db").exists());
}

#[test]
fn unregister_with_nothing_registered_succeeds() {
    let data = TempDir::new().expect("data folder");
    let login_item = FakeLoginItem::default();

    LoginStart::new(data.path(), VERSION, &login_item)
        .unregister()
        .expect("nothing to remove");
}

#[test]
fn the_first_app_start_registers() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);

    let installed = login_start
        .register_at_app_start(&running_program(&source, b"server"))
        .expect("register at the app start");

    assert_eq!(
        installed,
        AppStartOutcome::Registered(login_start.installed_program())
    );
    assert!(login_start.is_registered().expect("status"));
}

#[test]
fn the_app_start_does_not_undo_an_unregister() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    let program = running_program(&source, b"server");
    login_start.register(&program).expect("register");
    login_start.unregister().expect("unregister");

    let installed = login_start
        .register_at_app_start(&program)
        .expect("app start");

    assert_eq!(installed, AppStartOutcome::Unchanged);
    assert!(!login_start.is_registered().expect("status"));
    assert!(!data.path().join("bin").exists());
}

#[test]
fn an_explicit_register_turns_login_start_on_again() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    let program = running_program(&source, b"server");
    login_start.unregister().expect("unregister");

    login_start.register(&program).expect("register");
    let other_version = LoginStart::new(data.path(), "9.9.9", &login_item);
    let installed = other_version
        .register_at_app_start(&program)
        .expect("app start of a new version");

    assert!(!data.path().join("login-start-off").exists());
    assert_eq!(
        installed,
        AppStartOutcome::Registered(other_version.installed_program())
    );
}

#[test]
fn a_leftover_partial_copy_does_not_block_the_next_register() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    let partial = login_start
        .installed_program()
        .with_extension(format!("{}.partial", std::process::id()));
    fs::create_dir_all(partial.parent().expect("version folder")).expect("folder");
    fs::write(&partial, b"half").expect("leftover");

    let installed = login_start
        .register(&running_program(&source, b"server"))
        .expect("register");

    assert_eq!(fs::read(installed).expect("copy"), b"server");
    assert!(!partial.exists());
}

#[test]
fn a_later_app_start_of_the_same_version_changes_nothing() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    let program = running_program(&source, b"server");
    login_start
        .register_at_app_start(&program)
        .expect("first app start");
    login_item
        .disable()
        .expect("the user removes the entry by hand");

    let installed = login_start
        .register_at_app_start(&program)
        .expect("second app start");

    assert_eq!(installed, AppStartOutcome::Unchanged);
    assert_eq!(login_item.enable_calls.get(), 1);
    assert!(!login_start.is_registered().expect("status"));
}

#[test]
fn a_newer_build_of_the_same_version_replaces_the_copy() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    login_start
        .register_at_app_start(&running_program(&source, b"older build"))
        .expect("first app start");
    let installed = login_start.installed_program();
    // Windows refuses to replace the file of a running program (spec edge case).
    #[cfg(unix)]
    let older_copy = fs::File::open(&installed).expect("a server runs from the copy");

    let outcome = login_start
        .register_at_app_start(&running_program(&source, b"newer build"))
        .expect("app start of a newer build");

    assert_eq!(outcome, AppStartOutcome::Replaced(installed.clone()));
    assert_eq!(fs::read(&installed).expect("copy"), b"newer build");
    assert_eq!(login_item.enable_calls.get(), 1);
    assert_eq!(login_item.refresh_calls.get(), 1, "the rule beside it");
    #[cfg(unix)]
    assert_eq!(
        io::read_to_string(older_copy).expect("the open old copy"),
        "older build"
    );
}

#[test]
fn the_app_start_replaces_no_copy_while_login_start_is_off() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    login_start
        .register(&running_program(&source, b"older build"))
        .expect("register");
    let marker = data.path().join("login-start-off");
    fs::write(&marker, b"").expect("turned off without removing the copy");

    let outcome = login_start
        .register_at_app_start(&running_program(&source, b"newer build"))
        .expect("app start");

    assert_eq!(outcome, AppStartOutcome::Unchanged);
    assert_eq!(
        fs::read(login_start.installed_program()).expect("copy"),
        b"older build"
    );
}

fn program_of(folder: &TempDir, name: &str, content: &[u8]) -> PathBuf {
    let path = folder.path().join(name);
    fs::write(&path, content).expect("write a program");
    path
}

/// Longer than one compare chunk, so a compare must read past the first one.
fn program_bytes() -> Vec<u8> {
    (0..COMPARE_CHUNK_BYTES * 3 + 7)
        .map(|index| u8::try_from(index % 251).expect("below 251"))
        .collect()
}

#[test]
fn programs_with_the_same_bytes_over_many_chunks_are_the_same() {
    let folder = TempDir::new().expect("folder");
    let bytes = program_bytes();

    let same = same_bytes(
        &program_of(&folder, "first", &bytes),
        &program_of(&folder, "second", &bytes),
    )
    .expect("compare");

    assert!(same);
}

#[test]
fn a_difference_after_the_first_chunk_is_found() {
    let folder = TempDir::new().expect("folder");
    let bytes = program_bytes();
    let mut changed = bytes.clone();
    let last = changed.len() - 1;
    changed[last] ^= 1;

    let same = same_bytes(
        &program_of(&folder, "first", &bytes),
        &program_of(&folder, "second", &changed),
    )
    .expect("compare");

    assert!(!same);
}

#[test]
fn a_program_that_is_the_start_of_another_is_not_the_same() {
    let folder = TempDir::new().expect("folder");
    let bytes = program_bytes();

    let same = same_bytes(
        &program_of(&folder, "first", &bytes[..=COMPARE_CHUNK_BYTES]),
        &program_of(&folder, "second", &bytes),
    )
    .expect("compare");

    assert!(!same);
}

/// 0122: after a failed upgrade the person goes back to the version before,
/// and the login item must still start that one.
#[test]
fn nothing_is_registered_while_the_office_waits_for_its_upgrade() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let older = LoginStart::new(data.path(), "1.2.2", &login_item);
    older
        .register_at_app_start(&running_program(&source, b"older version"))
        .expect("the version before");
    let newer = LoginStart::new(data.path(), VERSION, &login_item).with_upgrade_waiting(true);
    let program = running_program(&source, b"newer version");

    let at_app_start = newer.register_at_app_start(&program).expect("app start");
    let by_the_person = newer.register(&program);

    assert_eq!(at_app_start, AppStartOutcome::UpgradeWaits);
    assert!(matches!(by_the_person, Err(CliError::UpgradeWaits)));
    assert!(!newer.installed_program().exists());
    assert_eq!(
        *login_item.enabled_program.borrow(),
        Some(older.installed_program())
    );
    assert_eq!(login_item.refresh_calls.get(), 0);

    let after = newer
        .with_upgrade_waiting(false)
        .register_at_app_start(&program)
        .expect("after the upgrade");
    assert!(matches!(after, AppStartOutcome::Registered(_)));
}

#[test]
fn a_waiting_upgrade_also_keeps_the_copy_of_the_same_version() {
    let data = TempDir::new().expect("data folder");
    let source = TempDir::new().expect("source folder");
    let login_item = FakeLoginItem::default();
    let login_start = LoginStart::new(data.path(), VERSION, &login_item);
    login_start
        .register_at_app_start(&running_program(&source, b"older build"))
        .expect("first app start");

    let waiting = login_start.with_upgrade_waiting(true);
    waiting
        .register_at_app_start(&running_program(&source, b"newer build"))
        .expect("app start of a newer build");

    let copy = fs::read(waiting.installed_program()).expect("copy");
    assert_eq!(copy, b"older build");
}
