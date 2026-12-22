// SPDX-License-Identifier: AGPL-3.0-or-later

//! Follows the links of a Windows path without opening what they lead to.
//! An open of a share or a pipe tells another host or program who the user
//! is, so every link is read as text, and the text decides before any open.
//! The rules are plain text rules; the caller hands in how to look at a path,
//! so they are tested on every system.

/// Windows itself follows at most 63 links in one path.
const MAX_LINKS: usize = 63;
/// One for each drive letter.
const MAX_SUBSTITUTED_DRIVES: usize = 26;
const SHARE_ANCHOR: &str = r"UNC\";
const VOLUME_ANCHOR: &str = "Volume{";

/// A path from its anchor: a drive (`C:`), a share (`UNC\host\share`), or a
/// volume (`Volume{id}`), then one text for each part, with no `.` or `..`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsolutePath {
    anchor: String,
    parts: Vec<String>,
}

/// What is at a path, seen without following it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Look {
    /// A file or folder that is no link.
    Plain,
    /// A link, with the text of its target.
    Link(String),
    Missing,
    /// Something that could not be looked at, or a link of an unknown kind.
    Unknown,
}

/// What the name table of the computer says about a drive or a volume.
#[derive(Debug, PartialEq, Eq)]
enum DriveKind {
    LocalDisk,
    /// A letter that stands for a folder (`subst`), with that folder.
    Substituted(String),
    Other,
}

/// A path with the start that needs no look, as the caller trusts it.
struct Entered {
    trusted: AbsolutePath,
    rest: Vec<String>,
}

enum Followed {
    End(AbsolutePath),
    Link(AbsolutePath),
}

impl AbsolutePath {
    /// Reads a drive, share, or volume path, also in its `\\?\` or `\??\`
    /// form. `None` for a relative path and for any other device.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.replace('/', r"\");
        let verbatim = text
            .strip_prefix(r"\\?\")
            .or_else(|| text.strip_prefix(r"\??\"));
        if let Some(rest) = verbatim {
            return match strip_prefix_ignoring_case(rest, SHARE_ANCHOR) {
                Some(share) => Self::parse_share(share),
                None if strip_prefix_ignoring_case(rest, VOLUME_ANCHOR).is_some() => {
                    let (volume, parts) = rest.split_once('\\').unwrap_or((rest, ""));
                    Self::from_parts(volume.to_owned(), parts)
                }
                None => Self::parse_drive(rest),
            };
        }
        match text.strip_prefix(r"\\") {
            Some(share) => Self::parse_share(share),
            None => Self::parse_drive(&text),
        }
    }

    fn parse_drive(text: &str) -> Option<Self> {
        let (drive, parts) = text.split_once('\\')?;
        let is_drive = matches!(drive.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic());
        if !is_drive {
            return None;
        }
        Self::from_parts(drive.to_ascii_uppercase(), parts)
    }

    fn parse_share(text: &str) -> Option<Self> {
        let mut names = text.splitn(3, '\\');
        let (host, share) = (names.next()?, names.next()?);
        if host.is_empty() || share.is_empty() || matches!(host, "." | "?") {
            return None;
        }
        Self::from_parts(
            format!("{SHARE_ANCHOR}{host}\\{share}"),
            names.next().unwrap_or(""),
        )
    }

    fn from_parts(anchor: String, parts: &str) -> Option<Self> {
        let mut path = Self {
            anchor,
            parts: Vec::new(),
        };
        path.append(parts)?;
        Some(path)
    }

    /// Adds the parts of a relative text; `..` takes the last part away and
    /// stops at the anchor, as Windows does. A colon in a part would name a
    /// stream or another drive.
    fn append(&mut self, text: &str) -> Option<()> {
        for part in text.split(['\\', '/']) {
            match part {
                "" | "." => {}
                ".." => {
                    self.parts.pop();
                }
                _ if part.contains(':') => return None,
                _ => self.parts.push(part.to_owned()),
            }
        }
        Some(())
    }

    /// The path that `text` names, seen from this folder. A text that starts
    /// with a separator and is no known form is refused: a link can hold a
    /// system name such as `\Device\Mup\host\share`, which looks the same as
    /// a path from the root of the drive.
    #[must_use]
    pub fn join(&self, text: &str) -> Option<Self> {
        if let Some(absolute) = Self::parse(text) {
            return Some(absolute);
        }
        if text.starts_with(['\\', '/']) {
            return None;
        }
        let mut joined = self.clone();
        joined.append(text)?;
        Some(joined)
    }

    /// The parts of this path below `folder`, when it is there.
    fn below(&self, folder: &Self) -> Option<Vec<String>> {
        let is_below = same_name(&self.anchor, &folder.anchor)
            && self.parts.len() >= folder.parts.len()
            && folder
                .parts
                .iter()
                .zip(&self.parts)
                .all(|(left, right)| same_name(left, right));
        is_below.then(|| self.parts[folder.parts.len()..].to_vec())
    }

    /// The text to open: Windows takes a `\\?\` path as it is, so no part
    /// of it can name a device.
    #[must_use]
    pub fn to_text(&self) -> String {
        format!(r"\\?\{}\{}", self.anchor, self.parts.join(r"\"))
    }
}

/// The path that `path` leads to inside `root`, with its links replaced. It
/// is looked at part by part, and nothing outside `root` is ever looked at.
/// `other_names` are further names of the root that a link may use. `None`
/// when the path leaves the root or cannot be followed.
pub fn follow_inside(
    root: &AbsolutePath,
    other_names: &[AbsolutePath],
    path: AbsolutePath,
    look: &dyn Fn(&str) -> Look,
) -> Option<AbsolutePath> {
    let enter = |target: AbsolutePath| {
        std::iter::once(root)
            .chain(other_names)
            .find_map(|name| target.below(name))
            .map(|rest| Entered {
                trusted: root.clone(),
                rest,
            })
    };
    follow(path, &enter, look)
}

/// Whether `path` and every link on it stay on the disks of this computer.
/// `device_of` answers what a drive letter or a volume name stands for; any
/// program of the user can define either, so both are asked.
pub fn stays_on_local_disks(
    path: AbsolutePath,
    device_of: &dyn Fn(&str) -> Option<String>,
    look: &dyn Fn(&str) -> Look,
) -> bool {
    follow(path, &|target| enter_local_disk(target, device_of), look).is_some()
}

fn enter_local_disk(
    mut target: AbsolutePath,
    device_of: &dyn Fn(&str) -> Option<String>,
) -> Option<Entered> {
    for _ in 0..MAX_SUBSTITUTED_DRIVES {
        if target.anchor.starts_with(SHARE_ANCHOR) {
            return None;
        }
        match drive_kind(&device_of(&target.anchor)?) {
            DriveKind::LocalDisk => return Some(from_anchor(target)),
            DriveKind::Substituted(folder) => {
                let mut replaced = AbsolutePath::parse(&folder)?;
                replaced.parts.extend(target.parts);
                target = replaced;
            }
            DriveKind::Other => return None,
        }
    }
    None
}

fn from_anchor(path: AbsolutePath) -> Entered {
    Entered {
        trusted: AbsolutePath {
            anchor: path.anchor,
            parts: Vec::new(),
        },
        rest: path.parts,
    }
}

fn follow(
    mut target: AbsolutePath,
    enter: &dyn Fn(AbsolutePath) -> Option<Entered>,
    look: &dyn Fn(&str) -> Look,
) -> Option<AbsolutePath> {
    for _ in 0..=MAX_LINKS {
        match follow_to_first_link(enter(target)?, look)? {
            Followed::End(path) => return Some(path),
            Followed::Link(next) => target = next,
        }
    }
    None
}

fn follow_to_first_link(entered: Entered, look: &dyn Fn(&str) -> Look) -> Option<Followed> {
    let mut path = entered.trusted;
    let mut rest = entered.rest.into_iter();
    while let Some(part) = rest.next() {
        let folder = path.clone();
        path.parts.push(part);
        match look(&path.to_text()) {
            Look::Plain => {}
            Look::Missing => {
                path.parts.extend(rest);
                return Some(Followed::End(path));
            }
            Look::Link(text) => {
                let mut next = folder.join(&text)?;
                next.parts.extend(rest);
                return Some(Followed::Link(next));
            }
            Look::Unknown => return None,
        }
    }
    Some(Followed::End(path))
}

/// Reads the device text of a drive letter or a volume name. Only the known
/// names of a disk of this computer pass, so an unknown kind is refused.
fn drive_kind(device: &str) -> DriveKind {
    const LOCAL_DEVICES: [&str; 3] = [
        r"\Device\HarddiskVolume",
        r"\Device\CdRom",
        r"\Device\Floppy",
    ];
    if device.starts_with(r"\??\") {
        // `subst X: C:\` gives a folder with no part, with or without its
        // last separator.
        return DriveKind::Substituted(format!("{device}\\"));
    }
    let is_local = LOCAL_DEVICES.iter().any(|name| {
        strip_prefix_ignoring_case(device, name).is_some_and(|number| {
            !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
        })
    });
    if is_local {
        DriveKind::LocalDisk
    } else {
        DriveKind::Other
    }
}

fn same_name(left: &str, right: &str) -> bool {
    left == right || left.to_lowercase() == right.to_lowercase()
}

fn strip_prefix_ignoring_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let start = text.get(..prefix.len())?;
    start
        .eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

#[cfg(test)]
#[path = "windows_path.tests.rs"]
mod tests;
