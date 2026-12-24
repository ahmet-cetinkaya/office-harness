// SPDX-License-Identifier: AGPL-3.0-or-later

//! The window of the app moves only inside the app (0090/FR-005). A link that
//! a renderer or the editor misses still cannot make the web view load another
//! page, and a refused address is opened nowhere: only `open_body_link`
//! opens an address.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, Url};

/// Scheme and host of the app origin of each platform: Linux and macOS serve
/// the app from `tauri://localhost`, Windows from `http://tauri.localhost`, or
/// `https://tauri.localhost` when the window asks for the secure scheme.
const APP_ORIGINS: [(&str, &str); 3] = [
    ("tauri", "localhost"),
    ("http", "tauri.localhost"),
    ("https", "tauri.localhost"),
];

/// The address of a frame whose document the app wrote into its `srcdoc`, as
/// the preview of a file does. A web view asks about it as about any other
/// load, and a refusal leaves the frame blank.
const WRITTEN_FRAME: &str = "about:srcdoc";

/// True when the address is on an app origin or on the dev server origin.
/// The origin is compared by scheme, host, and port, so a user name, a
/// look-alike host, or another port does not pass.
pub fn is_app_address(address: &Url, dev_origin: Option<&Url>) -> bool {
    let is_plain = address.username().is_empty() && address.password().is_none();
    let is_app_origin = address.port().is_none()
        && APP_ORIGINS.contains(&(address.scheme(), address.host_str().unwrap_or_default()));
    is_plain && (is_app_origin || dev_origin.is_some_and(|dev| has_same_origin(address, dev)))
}

/// True for the app itself and for a frame that the app wrote.
fn may_load(address: &Url, dev_origin: Option<&Url>) -> bool {
    address.as_str() == WRITTEN_FRAME || is_app_address(address, dev_origin)
}

fn has_same_origin(address: &Url, other: &Url) -> bool {
    address.scheme() == other.scheme()
        && address.host_str() == other.host_str()
        && address.port_or_known_default() == other.port_or_known_default()
}

/// The plugin that refuses every navigation away from the app. The dev server
/// origin counts only when Tauri loads it (a dev build); a release build never does.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation-guard")
        .on_navigation(|webview, address| {
            let dev_origin = cfg!(dev)
                .then(|| webview.config().build.dev_url.as_ref())
                .flatten();
            may_load(address, dev_origin)
        })
        .build()
}

#[cfg(test)]
#[path = "navigation_guard.tests.rs"]
mod tests;
