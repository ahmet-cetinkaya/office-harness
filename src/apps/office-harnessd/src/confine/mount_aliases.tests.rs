// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const MOUNTINFO: &str = "\
22 1 0:21 / / rw,relatime shared:1 - ext4 /dev/root rw
36 22 0:32 / /run/media/ac/ssd rw,relatime shared:2 - btrfs /dev/sda rw
40 22 0:32 /Code /home/ac/Code rw,relatime shared:3 - btrfs /dev/sda rw
41 22 0:33 / /home/ac/Code/other rw,relatime - btrfs /dev/sdb rw
";

fn paths(texts: &[&str]) -> Vec<PathBuf> {
    texts.iter().map(PathBuf::from).collect()
}

#[test]
fn a_line_gives_the_device_the_root_and_the_mount_point() {
    let entries = parse_mountinfo(MOUNTINFO);

    assert_eq!(entries.len(), 4);
    assert_eq!(
        entries[2],
        MountEntry {
            device: "0:32".to_owned(),
            root: PathBuf::from("/Code"),
            mount_point: PathBuf::from("/home/ac/Code"),
        }
    );
}

#[test]
fn an_escaped_space_in_a_path_is_read_back() {
    let entries = parse_mountinfo("50 22 0:40 /a\\040b /mnt/my\\040disk rw - ext4 x rw\n");

    assert_eq!(entries[0].root, PathBuf::from("/a b"));
    assert_eq!(entries[0].mount_point, PathBuf::from("/mnt/my disk"));
}

#[test]
fn a_folder_under_a_bind_mount_has_both_paths() {
    let entries = parse_mountinfo(MOUNTINFO);

    let found = aliases(&entries, Path::new("/run/media/ac/ssd/Code/office"));

    assert_eq!(
        found,
        paths(&["/run/media/ac/ssd/Code/office", "/home/ac/Code/office"])
    );
}

#[test]
fn the_folder_named_through_the_bind_mount_finds_the_first_path_too() {
    let entries = parse_mountinfo(MOUNTINFO);

    let found = aliases(&entries, Path::new("/home/ac/Code/office"));

    assert_eq!(
        found,
        paths(&["/home/ac/Code/office", "/run/media/ac/ssd/Code/office"])
    );
}

#[test]
fn a_mount_whose_root_is_outside_the_folder_is_no_alias() {
    let entries = parse_mountinfo(MOUNTINFO);

    let found = aliases(&entries, Path::new("/run/media/ac/ssd/Data/office"));

    assert_eq!(found, paths(&["/run/media/ac/ssd/Data/office"]));
}

#[test]
fn another_file_system_gives_no_alias() {
    let entries = parse_mountinfo(MOUNTINFO);

    let found = aliases(&entries, Path::new("/home/ac/Code/other/office"));

    assert_eq!(found, paths(&["/home/ac/Code/other/office"]));
}

#[test]
fn a_folder_inside_bound_elsewhere_is_a_mount_inside() {
    let mut entries = parse_mountinfo(MOUNTINFO);
    entries.extend(parse_mountinfo(
        "60 22 0:32 /Code/office/private/output /srv/out rw - btrfs /dev/sda rw\n",
    ));

    let inside = mounts_inside(&entries, Path::new("/run/media/ac/ssd/Code/office/private"));

    assert_eq!(inside, paths(&["/srv/out"]));
}

#[test]
fn a_folder_with_nothing_bound_from_inside_has_no_mount_inside() {
    let entries = parse_mountinfo(MOUNTINFO);

    assert_eq!(
        mounts_inside(&entries, Path::new("/home/ac/Code/office/private")),
        Vec::<PathBuf>::new()
    );
}
