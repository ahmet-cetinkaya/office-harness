// SPDX-License-Identifier: AGPL-3.0-or-later

//! Runs the scratch guard (0061 SC-008) on one folder before a hands-on run
//! of the desktop app: it exits with a non-zero code when the folder is the
//! owner's data folder, lies inside it, holds it, or already holds a file.
//! `scripts/scratch-desktop.sh` runs it first. An example is never shipped.

#[allow(
    dead_code,
    clippy::expect_used,
    reason = "the guard is test support: this example uses only its check"
)]
#[path = "../tests/support/guard.rs"]
mod guard;

use std::path::PathBuf;
use std::process::ExitCode;

use office_harnessd::config::default_data_folder;

const USAGE: &str = "usage: scratch_guard <scratch folder>";

fn main() -> ExitCode {
    let Some(folder) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let default_folder = match default_data_folder() {
        Ok(default_folder) => default_folder,
        Err(error) => {
            eprintln!("scratch guard: no default data folder to compare with: {error}");
            return ExitCode::FAILURE;
        }
    };
    match guard::check(&guard::RealFileSystem, &default_folder, &folder) {
        Ok(checked) => {
            println!("scratch guard: {} may be used", checked.display());
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprintln!("scratch guard: refused {}: {refusal:?}", folder.display());
            ExitCode::FAILURE
        }
    }
}
