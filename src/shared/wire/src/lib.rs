// SPDX-License-Identifier: AGPL-3.0-or-later

//! Wire protocol shared by the server and the desktop app: the message
//! envelope, the terminal frame codec, the challenge-response proof, and the build id
//! that tells two builds of one version apart, and the app identity that
//! names the data folder.

mod app_identity;
mod auth_message;
mod build_id;
mod envelope;
mod handshake;
mod proof;
mod protocol;

pub use app_identity::{
    APP_IDENTITY, APP_ORGANIZATION, APP_QUALIFIER, AppIdentity, DEVELOPMENT_BUILD_ARGUMENT,
    DEVELOPMENT_IDENTITY, IS_DEVELOPMENT_BUILD, RELEASE_IDENTITY,
};
pub use auth_message::AuthMessage;
pub use build_id::program_build_id;
pub use envelope::{ErrorCode, Event, Request, Response};
pub use handshake::{ClientHandshake, HandshakeError};
pub use proof::{ProofKeyError, ProofRole, compute_proof, nonce_is_well_formed, proof_is_valid};
pub use protocol::{
    AUTH_TIMEOUT, CHUNK_BYTES, CLOSE_TRY_AGAIN_LATER, CLOSE_UNAUTHORIZED, HEALTH_PATH,
    HOOK_PATH_PREFIX, LOGIN_START_NOT_REGISTERED_EXIT_CODE, MAX_FILE_BYTES, MAX_FRAME_BYTES,
    MAX_HOOK_REPORT_BYTES, NONCE_TEXT_LENGTH, OFFICE_NOT_COPIED_EXIT_CODE,
    OFFICE_NOT_UPGRADED_EXIT_CODE, PAGE_BYTES, PRE_AUTH_FRAME_LIMIT, PROTOCOL_VERSION,
    SERVER_FILE_NAME, WS_PATH,
};
