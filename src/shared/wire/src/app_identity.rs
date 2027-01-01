// SPDX-License-Identifier: AGPL-3.0-or-later

//! The app's identity: every name under which a build keeps something outside
//! its own program files. The server and the desktop app read the same names,
//! so they find the same office. A development build has names of its own, so
//! it never reads, starts, stops, or registers over an installed office.

/// The reverse-domain top level of the owner's domain.
pub const APP_QUALIFIER: &str = "me";

pub const APP_ORGANIZATION: &str = "ahmetcetinkaya";

/// The names that two builds on one computer must not share. A new name of
/// this kind belongs here, and the test compares every field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppIdentity {
    /// Names the data folder, the title and the application id of the window,
    /// and the last part of the bundle identifier.
    pub application: &'static str,
    /// Names the folder of the webview, and the app to the notifications of
    /// Windows. It is the identifier of `tauri.conf.json` in a release build.
    pub bundle_identifier: &'static str,
    /// The entry that starts the server at login.
    pub login_item: &'static str,
    /// The service of the entries in the keyring of the operating system.
    pub keyring_service: &'static str,
    /// The folder below the temporary folder that a start of the app empties.
    pub attachment_copies_folder: &'static str,
}

pub const RELEASE_IDENTITY: AppIdentity = AppIdentity {
    application: "office-harness",
    bundle_identifier: "me.ahmetcetinkaya.office-harness",
    login_item: "office-harnessd",
    keyring_service: "office-harness",
    attachment_copies_folder: "office-harness-attachment-copies",
};

pub const DEVELOPMENT_IDENTITY: AppIdentity = AppIdentity {
    application: "office-harness-dev",
    bundle_identifier: "me.ahmetcetinkaya.office-harness-dev",
    login_item: "office-harnessd-dev",
    keyring_service: "office-harness-dev",
    attachment_copies_folder: "office-harness-dev-attachment-copies",
};

/// Whether this is a development build, which is every build without
/// `--release`.
pub const IS_DEVELOPMENT_BUILD: bool = cfg!(debug_assertions);

/// The identity of this build.
pub const APP_IDENTITY: AppIdentity = if IS_DEVELOPMENT_BUILD {
    DEVELOPMENT_IDENTITY
} else {
    RELEASE_IDENTITY
};

/// The first argument that the app of a development build gives to the server
/// program beside it. A release build of the server does not know it and ends
/// before it opens an office.
pub const DEVELOPMENT_BUILD_ARGUMENT: &str = "--development-build";

#[cfg(test)]
#[path = "app_identity.tests.rs"]
mod tests;
