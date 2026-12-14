// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0044 PB-6 (and 0001 FR-005): an archive, a restore, and a permanent delete
//! send no office data off the machine. The requests are wire requests on the
//! loopback connection that exists already, so the guard is that the code
//! behind them holds no way to open another one: the hierarchy crates have no
//! dependency outside the list below, and neither they nor the host files of
//! the archive call a network or process API. `no_outbound_client.rs` adds
//! that the server links no HTTP client crate.

use std::fs;
use std::path::{Path, PathBuf};

const HIERARCHY_LAYERS: [&str; 4] = ["domain", "application", "infrastructure", "presentation"];
/// The dependencies the hierarchy crates may have: the office's own crates,
/// the wire format, SQLite, and plain value libraries. None opens a socket.
const ALLOWED_DEPENDENCIES: [&str; 9] = [
    "kernel",
    "wire",
    "serde",
    "serde_json",
    "thiserror",
    "uuid",
    "rusqlite",
    "hierarchy-domain",
    "hierarchy-application",
];
/// The host files of the archive, the restore, and the permanent delete.
const HOST_FILES: [&str; 5] = [
    "src/bridges/archive_bridges.rs",
    "src/bridges/subtree_requests.rs",
    "src/server/archive_guard.rs",
    "src/server/archived_agents.rs",
    "src/server/hierarchy_requests.rs",
];
/// What a source needs to reach outside its own process.
const OUTBOUND_CALLS: [&str; 8] = [
    "std::net",
    "tokio::net",
    "TcpStream",
    "UdpSocket",
    "std::process",
    "tokio::process",
    "reqwest",
    "hyper",
];

fn hierarchy_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../modules/hierarchy")
}

/// The dependency names under `[dependencies]` of a manifest.
fn dependencies_of(manifest: &Path) -> Vec<String> {
    let text = fs::read_to_string(manifest).expect("manifest");
    text.lines()
        .skip_while(|line| line.trim() != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .map(|(name, _)| name.trim().trim_end_matches(".workspace").to_owned())
        .collect()
}

fn rust_sources_under(folder: &Path) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    for entry in fs::read_dir(folder).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources.extend(rust_sources_under(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
    sources
}

#[test]
fn the_hierarchy_crates_depend_on_nothing_that_opens_a_connection() {
    for layer in HIERARCHY_LAYERS {
        let manifest = hierarchy_folder().join(layer).join("Cargo.toml");
        let dependencies = dependencies_of(&manifest);
        assert!(!dependencies.is_empty(), "{layer}: no dependency was read");
        for dependency in dependencies {
            assert!(
                ALLOWED_DEPENDENCIES.contains(&dependency.as_str()),
                "{layer} depends on {dependency}, which the office has not cleared as local"
            );
        }
    }
}

#[test]
fn the_sources_of_the_archive_call_no_network_or_process_api() {
    let mut sources: Vec<PathBuf> = HIERARCHY_LAYERS
        .iter()
        .flat_map(|layer| rust_sources_under(&hierarchy_folder().join(layer).join("src")))
        .collect();
    let hierarchy_sources = sources.len();
    let host = Path::new(env!("CARGO_MANIFEST_DIR"));
    sources.extend(HOST_FILES.iter().map(|file| host.join(file)));
    assert!(hierarchy_sources > HOST_FILES.len(), "no source found");

    for source in sources {
        let text = fs::read_to_string(&source).expect("source");
        for call in OUTBOUND_CALLS {
            assert!(!text.contains(call), "{} mentions {call}", source.display());
        }
    }
}
