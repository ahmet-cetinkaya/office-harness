// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::cell::RefCell;
use std::collections::HashMap;

use super::*;

/// A made disk: links by path; every other path that starts with `C:` or
/// with the share of the root is plain, unless it holds `missing`.
struct Disk {
    links: HashMap<String, String>,
    looked_at: RefCell<Vec<String>>,
}

impl Disk {
    fn with(links: &[(&str, &str)]) -> Self {
        Self {
            links: links
                .iter()
                .map(|(path, target)| (path_of(path).to_text(), (*target).to_owned()))
                .collect(),
            looked_at: RefCell::default(),
        }
    }

    fn look(&self, text: &str) -> Look {
        self.looked_at.borrow_mut().push(text.to_owned());
        if text.contains("missing") {
            return Look::Missing;
        }
        if text.contains("strange") {
            return Look::Unknown;
        }
        self.links
            .get(text)
            .map_or(Look::Plain, |target| Look::Link(target.clone()))
    }

    fn inside(&self, path: &str) -> Option<String> {
        let root = path_of(r"C:\work");
        let names = [path_of(r"C:\WORK~1"), path_of(r"Z:\")];
        let path = root.join(path)?;
        follow_inside(&root, &names, path, &|text| self.look(text)).map(|path| path.to_text())
    }

    fn is_local(&self, path: &str) -> bool {
        AbsolutePath::parse(path)
            .is_some_and(|path| stays_on_local_disks(path, &made_device, &|text| self.look(text)))
    }

    /// No look may leave the folder, as a look opens the path.
    fn assert_no_look_outside(&self, folder: &str) {
        for path in self.looked_at.borrow().iter() {
            assert!(path.starts_with(folder), "{path}");
        }
    }
}

fn path_of(text: &str) -> AbsolutePath {
    AbsolutePath::parse(text).expect("an absolute path")
}

fn made_device(drive: &str) -> Option<String> {
    let device = match drive {
        "C:" => r"\Device\HarddiskVolume3",
        "D:" => r"\Device\CdRom0",
        "S:" => r"\??\C:\folder",
        "T:" => r"\??\S:\deep",
        "R:" => r"\??\C:\",
        "U:" => r"\??\UNC\host\share",
        "L:" => r"\??\L:\loop",
        "Z:" => r"\Device\LanmanRedirector\;Z:0000000000012345\host\share",
        "Y:" => r"\Device\Mup\;WebDavRedirector\;Y:01\host\share",
        "Volume{1-2}" => r"\Device\HarddiskVolume7",
        "Volume{made-up}" => r"\Device\Mup\host\share",
        "V:" => r"\Device\HarddiskVolume3\folder",
        _ => return None,
    };
    Some(device.to_owned())
}

#[test]
fn an_absolute_path_is_read_in_each_form_and_other_devices_are_not() {
    for (text, expected) in [
        (r"C:\a\b", r"\\?\C:\a\b"),
        ("c:/a/./x/../b/", r"\\?\C:\a\b"),
        (r"\\?\C:\a", r"\\?\C:\a"),
        (r"\??\C:\a", r"\\?\C:\a"),
        (r"C:\..\..\a", r"\\?\C:\a"),
        (r"\\host\share\a", r"\\?\UNC\host\share\a"),
        (r"\\?\unc\host\share\a", r"\\?\UNC\host\share\a"),
        (r"\\?\Volume{1-2}\a", r"\\?\Volume{1-2}\a"),
    ] {
        assert_eq!(path_of(text).to_text(), expected, "{text}");
    }
    for text in [
        "a",
        r"\a",
        "C:",
        "C:a",
        r"\\.\pipe\name",
        r"\\.\C:\a",
        r"\\?\pipe\name",
        r"\\?\GLOBALROOT\Device\Mup\host\share",
        r"\\host",
        r"C:\a\D:\b",
        r"C:\a.txt:stream",
        "",
    ] {
        assert_eq!(AbsolutePath::parse(text), None, "{text}");
    }
}

#[test]
fn a_link_that_stays_inside_the_root_is_replaced() {
    let disk = Disk::with(&[
        (r"C:\work\relative", r"real\deep"),
        (r"C:\work\absolute", r"\\?\C:\work\real"),
        (r"C:\work\short", r"c:\work~1\real"),
        (r"C:\work\mapped", r"Z:\real"),
        (r"C:\work\out-and-in", r"..\WORK\real"),
        (r"C:\work\chain", "relative"),
    ]);

    for (path, expected) in [
        (r"plain\f.txt", r"\\?\C:\work\plain\f.txt"),
        ("relative/f.txt", r"\\?\C:\work\real\deep\f.txt"),
        (r"absolute\f.txt", r"\\?\C:\work\real\f.txt"),
        (r"short\f.txt", r"\\?\C:\work\real\f.txt"),
        (r"mapped\f.txt", r"\\?\C:\work\real\f.txt"),
        (r"out-and-in\f.txt", r"\\?\C:\work\real\f.txt"),
        (r"chain\f.txt", r"\\?\C:\work\real\deep\f.txt"),
        (r"C:\work\f.txt", r"\\?\C:\work\f.txt"),
        (
            r"missing\relative\f.txt",
            r"\\?\C:\work\missing\relative\f.txt",
        ),
        ("", r"\\?\C:\work"),
    ] {
        assert_eq!(disk.inside(path).as_deref(), Some(expected), "{path}");
    }
    disk.assert_no_look_outside(r"\\?\C:\work\");
}

#[test]
fn a_path_or_link_out_of_the_root_is_refused_and_never_looked_at() {
    let disk = Disk::with(&[
        (r"C:\work\share", r"\\host\share\f.txt"),
        (r"C:\work\long-share", r"\??\UNC\host\share"),
        (r"C:\work\pipe", r"\\.\pipe\name"),
        (r"C:\work\device", r"\\?\GLOBALROOT\Device\Mup\host\share"),
        (r"C:\work\system-name", r"\Device\Mup\host\share"),
        (r"C:\work\rooted", r"\work\real"),
        (r"C:\work\drive", r"Q:\f.txt"),
        (r"C:\work\outside", r"C:\other"),
        (r"C:\work\near", r"C:\workshop"),
        (r"C:\work\up", r"..\other"),
        (r"C:\work\chain", "share"),
        (r"C:\work\stream", "f.txt:hidden"),
        (r"C:\work\loop-a", "loop-b"),
        (r"C:\work\loop-b", "loop-a"),
    ]);

    for path in [
        "share",
        "share/x",
        "long-share",
        "pipe",
        "device",
        "system-name",
        "rooted",
        "drive",
        "outside",
        "near",
        "up",
        "chain",
        "stream",
        "loop-a",
        "strange",
        "../other",
        r"\\host\share",
        r"C:\other",
        "Q:f",
        r"\\.\pipe\name",
        "//?/pipe/name",
    ] {
        assert_eq!(disk.inside(path), None, "{path}");
    }
    disk.assert_no_look_outside(r"\\?\C:\work\");
}

#[test]
fn a_root_on_a_share_that_the_person_chose_keeps_working() {
    let root = path_of(r"\\?\UNC\host\share\work");
    let named = [path_of(r"Z:\work")];
    let disk = Disk::with(&[
        (r"\\host\share\work\in", r"Z:\work\real"),
        (r"\\host\share\work\up", r"..\other"),
        (r"\\host\share\work\else", r"\\other\share"),
    ]);
    let inside = |path: &str| {
        follow_inside(&root, &named, root.join(path)?, &|text| disk.look(text))
            .map(|path| path.to_text())
    };

    assert_eq!(
        inside(r"in\f.txt").as_deref(),
        Some(r"\\?\UNC\host\share\work\real\f.txt")
    );
    assert_eq!(inside(r"up\f.txt"), None);
    assert_eq!(inside("else"), None);
    disk.assert_no_look_outside(r"\\?\UNC\host\share\work\");
}

#[test]
fn a_folder_on_a_local_disk_passes_also_through_links_and_substituted_letters() {
    let disk = Disk::with(&[
        (r"C:\link", r"D:\real"),
        (r"C:\mounted", r"\\?\Volume{1-2}\"),
        (r"C:\folder\deep\in", r"C:\real"),
    ]);

    for path in [
        r"C:\",
        r"C:\work\missing",
        r"C:\link\x",
        r"C:\mounted\x",
        r"S:\x",
        r"T:\in\x",
        r"R:\link",
    ] {
        assert!(disk.is_local(path), "{path}");
    }
}

#[test]
fn a_folder_that_leads_to_a_share_or_an_unknown_drive_is_refused_with_no_look_there() {
    let disk = Disk::with(&[
        (r"C:\share", r"\\host\share"),
        (r"C:\mapped", r"Z:\x"),
        (r"C:\substituted", r"U:\x"),
        (r"C:\pipe", r"\\.\pipe\name"),
        (r"C:\folder\out", r"\\host\share"),
        (r"C:\system-name", r"\Device\Mup\host\share"),
        (r"C:\volume", r"\\?\Volume{made-up}\"),
    ]);

    for path in [
        r"C:\share",
        r"C:\mapped",
        r"C:\substituted",
        r"C:\pipe\x",
        r"S:\out",
        r"Z:\",
        r"Y:\x",
        r"U:\x",
        r"L:\x",
        r"V:\x",
        r"Q:\x",
        r"C:\strange",
        r"C:\system-name",
        r"C:\system-name\x",
        r"C:\volume\x",
        r"\\?\Volume{made-up}\x",
        r"\\?\Volume{unknown}\x",
        r"\\host\share",
    ] {
        assert!(!disk.is_local(path), "{path}");
    }
    disk.assert_no_look_outside(r"\\?\C:\");
}
