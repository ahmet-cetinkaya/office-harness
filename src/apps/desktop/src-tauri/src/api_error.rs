// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const NOT_CONNECTED: &str = "not_connected";
pub const START_FAILED: &str = "start_failed";
pub const START_TIMEOUT: &str = "start_timeout";
pub const LOGIN_START_FAILED: &str = "login_start_failed";
pub const WINDOW_TITLE_FAILED: &str = "window_title_failed";
pub const WINDOW_CLOSE_FAILED: &str = "window_close_failed";
pub const TEMPLATE_FILE_FAILED: &str = "template_file_failed";
pub const LINK_OPEN_FAILED: &str = "link_open_failed";
pub const EDITOR_NOT_SET: &str = "editor_not_set";
pub const EDITOR_NOT_FOUND: &str = "editor_not_found";
pub const EDITOR_FAILED: &str = "editor_failed";
pub const FOLDER_PICK_FAILED: &str = "folder_pick_failed";
pub const APP_ICON_FAILED: &str = "app_icon_failed";
pub const OFFICE_FILE_FAILED: &str = "office_file_failed";
pub const MEMORY_EXPORT_FAILED: &str = "memory_export_failed";
pub const ATTACHMENT_COPY_FAILED: &str = "attachment_copy_failed";
#[cfg(target_os = "linux")]
pub const DROPPED_FILE_FAILED: &str = "dropped_file_failed";
pub const CORE_ONLY_REQUEST: &str = "core_only_request";

/// One failing field of an `invalid` answer and the rule it broke.
/// The core passes `error.fields` on unchanged, so only the TypeScript type
/// of this shape is used, by the webview reader of the failing fields.
#[allow(
    dead_code,
    reason = "it only gives the webview its type; the core never builds one"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/core/api/generated/")]
pub struct FieldFailure {
    pub field: String,
    pub rule: String,
    pub message: String,
}

/// The failure of a command, as the webview receives it. The code is one of
/// the server's error codes or one of the codes above, which the core raises
/// itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/core/api/generated/")]
pub struct ApiError {
    pub code: String,
    pub message: String,
    /// What the server sent under `error.fields`, unchanged: the failing
    /// fields of an `invalid` answer (a list of `FieldFailure`), the card cap
    /// (a list with a `cap` entry), or the current card of a `conflict` (an
    /// object with `current`). The webview checks the shape it needs. Left out
    /// when the server sends none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "unknown")]
    pub fields: Option<serde_json::Value>,
}

impl ApiError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
            fields: None,
        }
    }

    #[must_use]
    pub fn with_fields(mut self, fields: Option<serde_json::Value>) -> Self {
        self.fields = fields;
        self
    }

    pub fn not_connected() -> Self {
        Self::new(NOT_CONNECTED, "The office server is not connected.")
    }
}
