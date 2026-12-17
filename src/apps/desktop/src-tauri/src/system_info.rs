// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the Report window reads about the computer (0072/FR-005, D4). The
//! parsing is pure so that tests give it text and environment values.

// The os-release and display-server parsing is used on Linux only; the other
// systems ask sysinfo, and the tests still cover the parsing everywhere.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::env;
use std::path::Path;

use serde::Serialize;

/// The value of a system line that does not apply on this system.
#[cfg(not(target_os = "linux"))]
const NOT_AVAILABLE: &str = "not available";
#[cfg(target_os = "linux")]
const OS_RELEASE_FILE: &str = "/etc/os-release";

/// The system values and the values that the issue text must never hold. A
/// null value is a value that could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub operating_system: Option<String>,
    pub architecture: String,
    pub display_server: Option<String>,
    pub computer_name: String,
    pub account_name: Option<String>,
    pub home_folder: Option<String>,
}

/// The environment values that choose the display server.
#[derive(Debug, Default, Clone, Copy)]
pub struct DisplayEnvironment<'a> {
    pub session_type: Option<&'a str>,
    pub wayland_display: Option<&'a str>,
    pub display: Option<&'a str>,
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

/// "Wayland" or "X11", or None when the environment does not tell.
pub fn display_server(environment: DisplayEnvironment<'_>) -> Option<&'static str> {
    match non_empty(environment.session_type).map(str::to_ascii_lowercase) {
        Some(session) if session == "wayland" => return Some("Wayland"),
        Some(session) if session == "x11" => return Some("X11"),
        _ => {}
    }
    if non_empty(environment.wayland_display).is_some() {
        Some("Wayland")
    } else if non_empty(environment.display).is_some() {
        Some("X11")
    } else {
        None
    }
}

fn os_release_value(contents: &str, key: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        if name.trim() != key {
            return None;
        }
        let value = value.trim().trim_matches(|c| c == '"' || c == '\'').trim();
        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// The distribution name and version of an os-release file: `PRETTY_NAME`,
/// else `NAME` with `VERSION_ID`, else `NAME`. Never the kernel release.
pub fn os_release_name(contents: &str) -> Option<String> {
    if let Some(pretty) = os_release_value(contents, "PRETTY_NAME") {
        return Some(pretty);
    }
    let name = os_release_value(contents, "NAME")?;
    Some(match os_release_value(contents, "VERSION_ID") {
        Some(version) => format!("{name} {version}"),
        None => name,
    })
}

/// The last folder name of the home folder, for a system with no account variable.
fn account_from_home(home: &str) -> Option<String> {
    Path::new(home)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
}

fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

#[cfg(target_os = "linux")]
fn operating_system() -> Option<String> {
    std::fs::read_to_string(OS_RELEASE_FILE)
        .ok()
        .and_then(|contents| os_release_name(&contents))
}

#[cfg(not(target_os = "linux"))]
fn operating_system() -> Option<String> {
    // sysinfo names the kernel on Apple ("Darwin"); the person knows macOS.
    let name = if cfg!(target_os = "macos") {
        "macOS".to_owned()
    } else {
        sysinfo::System::name().ok()?
    };
    Some(match sysinfo::System::os_version() {
        Ok(version) => format!("{name} {version}"),
        Err(_) => name,
    })
}

#[cfg(target_os = "linux")]
fn display_server_of_system() -> Option<String> {
    let session_type = variable("XDG_SESSION_TYPE");
    let wayland_display = variable("WAYLAND_DISPLAY");
    let display = variable("DISPLAY");
    display_server(DisplayEnvironment {
        session_type: session_type.as_deref(),
        wayland_display: wayland_display.as_deref(),
        display: display.as_deref(),
    })
    .map(str::to_owned)
}

#[cfg(not(target_os = "linux"))]
fn display_server_of_system() -> Option<String> {
    Some(NOT_AVAILABLE.to_owned())
}

/// Reads the values from this computer.
pub fn read(computer_name: String) -> SystemInfo {
    let home_folder = variable("HOME").or_else(|| variable("USERPROFILE"));
    let account_name = variable("USER")
        .or_else(|| variable("USERNAME"))
        .or_else(|| home_folder.as_deref().and_then(account_from_home));
    SystemInfo {
        operating_system: operating_system(),
        architecture: env::consts::ARCH.to_owned(),
        display_server: display_server_of_system(),
        computer_name,
        account_name,
        home_folder,
    }
}

#[cfg(test)]
#[path = "system_info.tests.rs"]
mod tests;
