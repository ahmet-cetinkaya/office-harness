// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

/// Changes only on a breaking change; clients refuse another number.
pub const PROTOCOL_VERSION: u16 = 1;

/// The WebSocket close code for every authentication failure and for a
/// replaced token.
pub const CLOSE_UNAUTHORIZED: u16 = 4401;

/// The WebSocket close code (Try Again Later) when every handshake slot is
/// busy. It is not an authentication failure, so the client retries.
pub const CLOSE_TRY_AGAIN_LATER: u16 = 1013;

/// The largest frame the server accepts before `auth.ok`.
pub const PRE_AUTH_FRAME_LIMIT: usize = 1024;

/// The largest frame after authentication.
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

/// The largest office export file, 32 MiB. A frame is far smaller, so the file
/// moves in chunks; the desktop core may not depend on a module crate, so this
/// is its copy of the `backup-domain` value.
pub const MAX_FILE_BYTES: usize = 32 * 1024 * 1024;

/// The raw bytes of one file chunk (342 KiB as base64), well under one frame.
pub const CHUNK_BYTES: usize = 256 * 1024;

/// The raw bytes of one page of a preview or a result text (about 683 KiB as
/// base64), so one record of any size spans pages and no answer passes
/// `MAX_FRAME_BYTES`.
pub const PAGE_BYTES: usize = 512 * 1024;

/// How long the server waits for the client proof.
pub const AUTH_TIMEOUT: Duration = Duration::from_secs(5);

pub const WS_PATH: &str = "/v1/ws";
pub const HEALTH_PATH: &str = "/v1/health";

/// Where the status hooks of a CLI session post their reports (0024). The
/// session id follows the prefix.
pub const HOOK_PATH_PREFIX: &str = "/v1/hook/";

/// The largest status-hook report the server reads (0024/FR-009).
pub const MAX_HOOK_REPORT_BYTES: usize = 64 * 1024;

/// The file in the data folder that tells clients where the server listens.
pub const SERVER_FILE_NAME: &str = "server.json";

/// The exit code of `office-harnessd status` when no login item is
/// registered, so that the desktop core can tell "no" from a failure.
pub const LOGIN_START_NOT_REGISTERED_EXIT_CODE: u8 = 3;

/// The exit code of a server that could not make a checked copy of the office
/// before an upgrade, and so changed nothing (0122/FR-002).
pub const OFFICE_NOT_COPIED_EXIT_CODE: u8 = 76;

/// The exit code of a server whose upgrade of the office failed and was taken
/// back (0122/FR-002).
pub const OFFICE_NOT_UPGRADED_EXIT_CODE: u8 = 77;

/// A challenge nonce is exactly this many lowercase hex characters (32 bytes).
/// The proof joins the nonce, the port, and the role without separators, so a
/// nonce of any other length would let a port be shifted into it.
pub const NONCE_TEXT_LENGTH: usize = 64;
