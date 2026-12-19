// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app's identity, shared so that the server and the desktop app resolve
//! the same default data folder. The desktop bundle identifier in
//! `tauri.conf.json` is these three names joined with dots.

/// The reverse-domain top level of the owner's domain.
pub const APP_QUALIFIER: &str = "me";

pub const APP_ORGANIZATION: &str = "ahmetcetinkaya";

pub const APP_APPLICATION: &str = "office-harness";
