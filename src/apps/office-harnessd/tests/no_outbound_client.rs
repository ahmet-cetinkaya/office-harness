// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0001 FR-005: the server sends no office data to another machine. Its one
//! listener is the loopback socket that `access_gate.rs` checks, so the guard
//! here is a tripwire for the other half: the server links none of the common
//! HTTP client crates. It is not a proof, since a plain TCP stream could still
//! connect out.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const SERVER_PACKAGE: &str = "office-harnessd";
const LOCK_FILE: &str = "../../../Cargo.lock";
/// The crates that connect a program to a remote host over HTTP or TLS.
const CLIENT_CRATES: [&str; 8] = [
    "reqwest",
    "ureq",
    "isahc",
    "surf",
    "attohttpc",
    "curl",
    "hyper-tls",
    "hyper-rustls",
];

/// Each package of the lock file with the names of its dependencies.
fn dependencies_by_package(lock: &str) -> BTreeMap<String, Vec<String>> {
    let mut packages = BTreeMap::new();
    for block in lock.split("[[package]]").skip(1) {
        let mut name = None;
        let mut dependencies = Vec::new();
        let mut in_dependencies = false;
        for line in block.lines().map(str::trim) {
            if let Some(value) = line.strip_prefix("name = ") {
                name = Some(value.trim_matches('"').to_owned());
            } else if line.starts_with("dependencies = [") {
                in_dependencies = true;
            } else if in_dependencies && line == "]" {
                in_dependencies = false;
            } else if in_dependencies {
                let entry = line.trim_matches(|c| c == '"' || c == ',');
                dependencies.push(entry.split(' ').next().unwrap_or_default().to_owned());
            }
        }
        packages.insert(name.expect("a package name"), dependencies);
    }
    packages
}

/// Every package that `root` links, itself included.
fn closure_of(root: &str, packages: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    let mut linked = BTreeSet::new();
    let mut pending = vec![root.to_owned()];
    while let Some(name) = pending.pop() {
        if linked.insert(name.clone()) {
            pending.extend(packages.get(&name).cloned().unwrap_or_default());
        }
    }
    linked
}

#[test]
fn the_server_links_no_http_client_crate() {
    let lock_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(LOCK_FILE);
    let lock = fs::read_to_string(lock_path).expect("the lock file");
    let packages = dependencies_by_package(&lock);
    assert!(
        packages.contains_key(SERVER_PACKAGE),
        "the lock file lists the server"
    );

    let linked = closure_of(SERVER_PACKAGE, &packages);

    let clients: Vec<_> = CLIENT_CRATES
        .iter()
        .filter(|client| linked.contains(**client))
        .collect();
    assert_eq!(clients, Vec::<&&str>::new());
}
