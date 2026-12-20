// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every path under which a folder can be reached through a mount: a bind
//! mount, a second mount of the same file system, or a subvolume (0080 D3).
//! A session must find the private folder hidden under each of them.

use std::path::{Path, PathBuf};

/// The fields of one line of `/proc/self/mountinfo` that the aliases need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    /// `major:minor` of the file system.
    pub device: String,
    /// The folder of the file system that the mount shows.
    pub root: PathBuf,
    pub mount_point: PathBuf,
}

/// The mounts of `/proc/self/mountinfo` in its order; a line that does not
/// have the fields is left out.
#[must_use]
pub fn parse_mountinfo(text: &str) -> Vec<MountEntry> {
    text.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<MountEntry> {
    let mut fields = line.split(' ');
    let device = fields.nth(2)?;
    let root = fields.next()?;
    let mount_point = fields.next()?;
    Some(MountEntry {
        device: device.to_owned(),
        root: PathBuf::from(unescape(root)),
        mount_point: PathBuf::from(unescape(mount_point)),
    })
}

/// The kernel writes a space, a tab, a line break, and a backslash in a path
/// as a backslash and three octal digits.
fn unescape(field: &str) -> String {
    const ESCAPED_LENGTH: usize = 4;
    let mut text = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(start) = rest.find('\\') {
        text.push_str(&rest[..start]);
        let escaped = rest.get(start + 1..start + ESCAPED_LENGTH);
        if let Some(byte) = escaped.and_then(|digits| u8::from_str_radix(digits, 8).ok()) {
            text.push(char::from(byte));
            rest = &rest[start + ESCAPED_LENGTH..];
        } else {
            text.push('\\');
            rest = &rest[start + 1..];
        }
    }
    text.push_str(rest);
    text
}

/// Every path that names `folder` (a resolved path) through a mount of the
/// file system that holds it, `folder` itself first. A path whose mount is
/// covered by a later one may name something else; the caller confirms each
/// path by its device and inode.
#[must_use]
pub fn aliases(entries: &[MountEntry], folder: &Path) -> Vec<PathBuf> {
    let Some((holder, in_file_system)) = place_in_file_system(entries, folder) else {
        return vec![folder.to_path_buf()];
    };
    let mut found = vec![folder.to_path_buf()];
    for entry in entries.iter().filter(|entry| entry.device == holder.device) {
        let Ok(below_root) = in_file_system.strip_prefix(&entry.root) else {
            continue;
        };
        let alias = entry.mount_point.join(below_root);
        if !found.contains(&alias) {
            found.push(alias);
        }
    }
    found
}

/// The mount points that show a part of `folder` (a resolved path) from
/// below it, such as a folder inside it bound somewhere else: they need a
/// cover of their own.
#[must_use]
pub fn mounts_inside(entries: &[MountEntry], folder: &Path) -> Vec<PathBuf> {
    let Some((holder, in_file_system)) = place_in_file_system(entries, folder) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|entry| entry.device == holder.device)
        .filter(|entry| entry.root != in_file_system && entry.root.starts_with(&in_file_system))
        .map(|entry| entry.mount_point.clone())
        .collect()
}

/// The mount that holds `folder` and the path of `folder` inside its file
/// system.
fn place_in_file_system<'a>(
    entries: &'a [MountEntry],
    folder: &Path,
) -> Option<(&'a MountEntry, PathBuf)> {
    let holder = holding_mount(entries, folder)?;
    let inside_mount = folder.strip_prefix(&holder.mount_point).ok()?;
    Some((holder, holder.root.join(inside_mount)))
}

/// The mount whose point is the longest prefix of `folder`; of two mounts on
/// one point, the later one is on top.
fn holding_mount<'a>(entries: &'a [MountEntry], folder: &Path) -> Option<&'a MountEntry> {
    entries
        .iter()
        .filter(|entry| folder.starts_with(&entry.mount_point))
        .max_by_key(|entry| entry.mount_point.components().count())
}

#[cfg(test)]
#[path = "mount_aliases.tests.rs"]
mod tests;
