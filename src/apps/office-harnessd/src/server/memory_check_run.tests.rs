// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/// The sources that are never a file that is gone (0101/SC-007).
#[test]
fn a_source_is_looked_at_only_below_the_folder() {
    let root = tempfile::tempdir().expect("folder");
    let folder = root.path().join("project");
    std::fs::create_dir_all(folder.join("docs")).expect("docs");
    std::fs::write(folder.join("docs/testing.md"), "x").expect("file");
    std::fs::write(root.path().join("outside.md"), "x").expect("file");
    let absolute = folder.join("docs/testing.md");

    for there in ["docs/testing.md", absolute.to_str().expect("utf-8")] {
        assert_eq!(look_at(&folder, there), SourceLook::File, "{there}");
    }
    assert_eq!(look_at(&folder, "docs/gone.md"), SourceLook::Missing);
    // They can be no file that was seen, so no check ever flags them.
    for not_a_file in ["945cbbd", "docs/testing.md:12"] {
        assert_ne!(look_at(&folder, not_a_file), SourceLook::File);
    }
    let outside = root.path().join("outside.md");
    for not_looked_at in [
        "../outside.md",
        outside.to_str().expect("utf-8"),
        "//server/share/a.md",
        "https://example.com/a.md",
        "docs",
        "",
    ] {
        assert_eq!(
            look_at(&folder, not_looked_at),
            SourceLook::NotLookedAt,
            "{not_looked_at}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_link_that_leads_out_of_the_folder_is_not_followed() {
    let root = tempfile::tempdir().expect("folder");
    let folder = root.path().join("project");
    std::fs::create_dir(&folder).expect("project");
    std::fs::write(folder.join("real.md"), "x").expect("file");
    std::fs::create_dir(root.path().join("elsewhere")).expect("elsewhere");
    std::fs::write(root.path().join("elsewhere/a.md"), "x").expect("file");
    for (name, target) in [
        ("out", root.path().join("elsewhere")),
        ("broken", root.path().join("nowhere")),
        ("in", folder.join("real.md")),
    ] {
        std::os::unix::fs::symlink(target, folder.join(name)).expect("link");
    }

    assert_eq!(look_at(&folder, "in"), SourceLook::File);
    for outside in ["out", "out/a.md", "out/gone.md", "broken", "broken/a.md"] {
        assert_eq!(
            look_at(&folder, outside),
            SourceLook::NotLookedAt,
            "{outside}"
        );
    }
}
