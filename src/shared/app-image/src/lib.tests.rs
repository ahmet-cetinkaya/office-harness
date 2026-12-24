// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const FOLDER: &str = "/tmp/.mount_office";

fn app_image() -> AppImage {
    AppImage::at(FOLDER).expect("an absolute folder")
}

fn outside(name: &str, value: &str) -> Option<String> {
    app_image()
        .outside_value(OsStr::new(name), OsStr::new(value))
        .map(|value| value.into_string().expect("UTF-8"))
}

#[test]
fn a_value_that_points_only_into_the_folder_goes() {
    for (name, value) in [
        ("APPDIR", FOLDER.to_owned()),
        ("GIO_MODULE_DIR", format!("{FOLDER}//usr/lib/gio/modules")),
        ("PYTHONHOME", format!("{FOLDER}/usr/")),
        ("A_NAME_OF_LATER", format!("{FOLDER}/usr/lib")),
    ] {
        assert_eq!(outside(name, &value), None, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn a_list_keeps_the_paths_of_the_person() {
    let path = format!("{FOLDER}/usr/bin/:{FOLDER}/bin/:/home/ana/bin:/usr/bin");
    assert_eq!(
        outside("PATH", &path).as_deref(),
        Some("/home/ana/bin:/usr/bin")
    );
    let libraries = format!("{FOLDER}/usr/lib/:/opt/ana/lib");
    assert_eq!(
        outside("LD_LIBRARY_PATH", &libraries).as_deref(),
        Some("/opt/ana/lib")
    );
}

/// The start scripts join their folders to an empty value too. An empty entry
/// means the current folder, which nobody asked for.
#[cfg(unix)]
#[test]
fn a_list_that_was_empty_before_goes() {
    let libraries = format!("{FOLDER}/usr/lib/:{FOLDER}/lib/:");
    assert_eq!(outside("LD_LIBRARY_PATH", &libraries), None);
}

#[cfg(unix)]
#[test]
fn the_data_folders_are_those_of_the_person_again() {
    let added = format!("{FOLDER}/usr/share/:{FOLDER}/usr/share:/usr/share:");
    assert_eq!(outside("XDG_DATA_DIRS", &added), None);
    let of_the_person = "/home/ana/.local/share/flatpak/exports/share:/usr/local/share:/usr/share";
    assert_eq!(
        outside("XDG_DATA_DIRS", &format!("{added}{of_the_person}")).as_deref(),
        Some(of_the_person)
    );
}

#[test]
fn a_value_of_the_person_stays_as_it_is() {
    for (name, value) in [
        ("LD_LIBRARY_PATH", "/opt/ana/lib"),
        ("PYTHONPATH", ":/home/ana/python"),
        ("XDG_DATA_DIRS", "/usr/share:/usr/local/share"),
        ("BROWSER", "zen"),
        ("GTK_USE_PORTAL", "1"),
        ("PATH", "/tmp/.mount_office_of_another/bin"),
    ] {
        assert_eq!(outside(name, value).as_deref(), Some(value), "{name}");
    }
}

#[test]
fn a_variable_without_a_path_goes_by_its_name() {
    for (name, value) in [
        ("APPIMAGE", "/home/ana/office-harness.AppImage"),
        ("APPIMAGE_GTK_THEME", "Adwaita:dark"),
        ("ARGV0", "./office-harness.AppImage"),
        ("OWD", "/home/ana"),
        ("GTK_THEME", "Adwaita:light"),
        ("PYTHONDONTWRITEBYTECODE", "1"),
    ] {
        assert_eq!(outside(name, value), None, "{name}");
    }
}

#[test]
fn only_what_differs_is_a_change() {
    let environment = [
        ("HOME", "/home/ana".to_owned()),
        ("PYTHONHOME", format!("{FOLDER}/usr/")),
    ]
    .map(|(name, value)| (OsString::from(name), OsString::from(value)));
    assert_eq!(
        app_image().changes_for_outside(environment),
        [(OsString::from("PYTHONHOME"), None)]
    );
}

/// The start program finds its folder by its real path, and the start scripts
/// use the path that they were given.
#[cfg(unix)]
#[test]
fn a_folder_behind_a_symlink_goes_by_both_of_its_paths() {
    let temporary = tempfile::tempdir().expect("folder");
    let real = temporary.path().canonicalize().expect("path").join("real");
    std::fs::create_dir(&real).expect("real folder");
    let link = temporary.path().join("link");
    std::os::unix::fs::symlink(&real, &link).expect("symlink");
    let app_image = AppImage::at(&link).expect("an absolute folder");

    for folder in [&link, &real] {
        let value = format!("{}/usr/lib:/opt/ana/lib", folder.display());
        assert_eq!(
            app_image.outside_value(OsStr::new("LD_LIBRARY_PATH"), OsStr::new(&value)),
            Some(OsString::from("/opt/ana/lib")),
            "{value}"
        );
    }
}

#[test]
fn only_linux_runs_an_app_image() {
    let app_image = AppImage::named_by(Some(FOLDER));
    assert_eq!(app_image.is_some(), cfg!(target_os = "linux"));
    assert_eq!(AppImage::named_by(None::<PathBuf>), None);
}

#[test]
fn an_empty_or_relative_path_and_the_root_folder_name_no_app_image() {
    for folder in ["", "office", "/"] {
        assert_eq!(AppImage::at(folder), None, "{folder:?}");
    }
}
