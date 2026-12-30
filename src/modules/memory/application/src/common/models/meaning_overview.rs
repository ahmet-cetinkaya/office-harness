// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::AddressFault;
use thiserror::Error;

use crate::common::interfaces::MeaningSetting;
use crate::services::MeaningProgress;

/// Why a search by meaning cannot be switched on, or does not work now
/// (0120 contract).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MeaningFault {
    #[error(transparent)]
    Address(#[from] AddressFault),
    #[error(
        "a public address is not supported; use one on this computer or in your private network"
    )]
    AddressPublic,
    #[error("no computer has this address")]
    AddressUnresolved,
    #[error("no model program answers at this address")]
    ProgramUnreachable,
    #[error("the model program does not offer this model for a search by meaning")]
    ModelUnknown,
    #[error("the model gives no numbers that the office can use")]
    AnswerUnusable,
    #[error("the address reaches another place than the one that you confirmed")]
    ConfirmNeeded,
    /// The office does not know the value of every stored secret, so it could
    /// send one.
    #[error("a stored secret cannot be opened, so no text is sent")]
    SecretsLocked,
}

impl MeaningFault {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Address(AddressFault::Invalid) => "address_invalid",
            Self::Address(AddressFault::Https) => "https_not_supported",
            Self::AddressPublic => "address_public",
            Self::AddressUnresolved => "address_unresolved",
            Self::ProgramUnreachable => "program_unreachable",
            Self::ModelUnknown => "model_unknown",
            Self::AnswerUnusable => "answer_unusable",
            Self::ConfirmNeeded => "confirm_needed",
            Self::SecretsLocked => "secrets_locked",
        }
    }

    /// The field of the request that the person changes to get rid of it.
    #[must_use]
    pub const fn field(self) -> &'static str {
        match self {
            Self::ModelUnknown | Self::AnswerUnusable => "model",
            _ => "address",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeaningState {
    Off,
    /// The first preparing under this choice runs.
    Preparing,
    Ready,
    /// On, but the agents search by words.
    Unavailable(MeaningFault),
}

/// What the person sees of the search by meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeaningOverview {
    pub setting: MeaningSetting,
    pub fault: Option<MeaningFault>,
    pub progress: MeaningProgress,
    /// The names of the secrets that `SecretsLocked` is about.
    pub unknown_secrets: Vec<String>,
}

impl MeaningOverview {
    #[must_use]
    pub const fn state(&self) -> MeaningState {
        match (self.setting.is_enabled, self.fault) {
            (false, _) => MeaningState::Off,
            (true, Some(fault)) => MeaningState::Unavailable(fault),
            (true, None) if self.setting.is_prepared => MeaningState::Ready,
            (true, None) => MeaningState::Preparing,
        }
    }
}
