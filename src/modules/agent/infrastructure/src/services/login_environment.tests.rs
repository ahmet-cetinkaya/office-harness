// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn environment(entries: &[(&str, &str)]) -> Environment {
    entries
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[cfg(target_os = "linux")]
#[test]
fn removes_the_server_own_variables() {
    let server = environment(&[
        ("APPDIR", "/appimage/mount"),
        ("APPIMAGE", "/x/office.AppImage"),
        ("APPIMAGE_SIGNATURE", "x"),
        ("LD_LIBRARY_PATH", "/appimage/mount/usr/lib"),
        ("PWD", "/somewhere"),
        ("OLDPWD", "/before"),
        ("SHLVL", "2"),
        ("_", "/usr/bin/env"),
        ("HOME", "/user/home"),
    ]);
    assert_eq!(
        without_server_variables(&server),
        environment(&[("HOME", "/user/home")])
    );
}

#[cfg(target_os = "linux")]
#[test]
fn removes_the_path_entries_inside_the_app_image() {
    let server = environment(&[
        ("APPDIR", "/appimage/mount"),
        ("PATH", "/appimage/mount/usr/bin:/usr/bin:/bin"),
    ]);
    assert_eq!(
        without_server_variables(&server)
            .get("PATH")
            .map(String::as_str),
        Some("/usr/bin:/bin")
    );
}

#[cfg(unix)]
mod unix_shell {
    use std::time::Instant;

    use tempfile::TempDir;

    use super::*;
    use crate::services::executable_fixture::write_executable;

    const GENEROUS_TIMEOUT: Duration = Duration::from_secs(5);
    const SHORT_TIMEOUT: Duration = Duration::from_millis(400);

    /// A stand-in login shell. It ends the way a real one does: with the
    /// markers around the NUL-separated variables. When it is asked to be
    /// interactive (`-i`) and `hang_when_interactive` is set, it never answers.
    fn stand_in_shell(folder: &TempDir, variables: &str, hang_when_interactive: bool) -> PathBuf {
        let hang = if hang_when_interactive {
            "for argument in \"$@\"; do\n  if [ \"$argument\" = \"-i\" ]; then while :; do :; done; fi\ndone\n"
        } else {
            ""
        };
        let script = format!(
            "#!/bin/sh\n{hang}echo 'noise from a start file'\nprintf '%s' '{MARKER}'\nprintf '{variables}'\nprintf '%s' '{MARKER}'\n",
            MARKER = login_shell::MARKER_FOR_TESTS,
        );
        let path = folder.path().join("stand-in-shell");
        write_executable(&path, &script);
        path
    }

    #[test]
    fn returns_the_login_shell_path_from_an_empty_environment() {
        let folder = TempDir::new().expect("temp folder");
        let shell = stand_in_shell(&folder, "PATH=/login/bin\\0HOME=/user/home\\0", false);
        let service = LoginEnvironment::with_shells(Some(shell), None, GENEROUS_TIMEOUT);

        let resolved = service.resolve(&Environment::new());

        assert_eq!(
            resolved.variables.get("PATH").map(String::as_str),
            Some("/login/bin")
        );
        assert_eq!(resolved.warning, None);
    }

    #[test]
    fn falls_back_with_a_warning_when_the_shell_start_files_hang() {
        let folder = TempDir::new().expect("temp folder");
        let shell = stand_in_shell(&folder, "PATH=/fallback/bin\\0", true);
        let service =
            LoginEnvironment::with_shells(Some(shell.clone()), Some(shell), SHORT_TIMEOUT);

        let started = Instant::now();
        let resolved = service.resolve(&Environment::new());

        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(
            resolved.variables.get("PATH").map(String::as_str),
            Some("/fallback/bin")
        );
        assert!(resolved.warning.is_some());
    }

    #[test]
    fn uses_the_server_environment_with_a_warning_when_no_shell_answers() {
        let service = LoginEnvironment::with_shells(None, None, SHORT_TIMEOUT);
        let server = environment(&[("PATH", "/server/bin"), ("PWD", "/somewhere")]);

        let resolved = service.resolve(&server);

        assert_eq!(resolved.variables, environment(&[("PATH", "/server/bin")]));
        assert!(resolved.warning.is_some());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_shell_starts_without_the_app_image_variables_of_the_server() {
        let folder = TempDir::new().expect("temp folder");
        let shell = stand_in_shell(&folder, "SEEN='\"[$APPDIR][$LD_LIBRARY_PATH]\"'\\0", false);
        let service = LoginEnvironment::with_shells(Some(shell), None, GENEROUS_TIMEOUT);
        let server = environment(&[
            ("APPDIR", "/appimage/mount"),
            ("LD_LIBRARY_PATH", "/appimage/mount/lib:/opt/ana/lib"),
        ]);

        let resolved = service.resolve(&server);

        assert_eq!(
            resolved.variables,
            environment(&[("SEEN", "[][/opt/ana/lib]")])
        );
    }

    /// The names mean nothing in the answer: the person's start files set them.
    #[test]
    fn the_shell_answer_keeps_variables_of_the_person_with_the_names_of_an_app_image() {
        let folder = TempDir::new().expect("temp folder");
        let shell = stand_in_shell(
            &folder,
            "APPDIR=/home/ana/apps\\0GTK_THEME=Nordic\\0JAVA_HOME=/home/ana/apps/jdk\\0",
            false,
        );
        let service = LoginEnvironment::with_shells(Some(shell), None, GENEROUS_TIMEOUT);

        let resolved = service.resolve(&environment(&[("APPDIR", "/appimage/mount")]));

        assert_eq!(
            resolved.variables,
            environment(&[
                ("APPDIR", "/home/ana/apps"),
                ("GTK_THEME", "Nordic"),
                ("JAVA_HOME", "/home/ana/apps/jdk"),
            ])
        );
    }
}
