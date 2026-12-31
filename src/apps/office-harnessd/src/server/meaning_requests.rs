// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::time::Duration;

use kernel::visible_text;
use memory_application::common::interfaces::ModelChoice;
use memory_application::common::models::MeaningFault;
use memory_application::services::MeaningEntries;
use memory_domain::{ModelAddress, Offer, Reach};
use memory_presentation::{
    MeaningRequest, WantedModel, meaning_cancelled, meaning_json, meaning_refusal, offers_json,
};
use serde_json::Value;
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use wire::{ErrorCode, Request, Response};

use super::meaning_run::TEST_TEXT;
use crate::bridges::{BoardJournal, MeaningChange, MeaningHost, MeaningStop};

const TEST_LIMIT: Duration = Duration::from_secs(30);
const UNREADABLE: &str = "the setting of the search by meaning cannot be read or written now";

/// The person's requests about the search by meaning (0120 contract). An
/// agent never comes here.
pub struct MeaningGateway {
    host: Arc<MeaningHost>,
}

/// Why a request was not done.
enum Refusal {
    Fault(MeaningFault, Option<Reach>),
    Cancelled,
    Unreadable,
}

impl From<MeaningFault> for Refusal {
    fn from(fault: MeaningFault) -> Self {
        Self::Fault(fault, None)
    }
}

impl From<MeaningStop> for Refusal {
    fn from(stop: MeaningStop) -> Self {
        match stop {
            MeaningStop::Fault(fault) => fault.into(),
            MeaningStop::Restarted | MeaningStop::Storage => Self::Unreadable,
        }
    }
}

impl MeaningGateway {
    #[must_use]
    pub fn new(host: Arc<MeaningHost>) -> Self {
        Self { host }
    }

    pub async fn handle(&self, request: &Request, journal: &BoardJournal) -> Response {
        let answered = match MeaningRequest::read(&request.kind, &request.fields) {
            None => {
                let message = "unknown memory request";
                return Response::failure(request.id, ErrorCode::NotFound, message);
            }
            Some(Err(message)) => {
                return Response::failure(request.id, ErrorCode::Invalid, message);
            }
            Some(Ok(MeaningRequest::Models { address })) => self.models(address).await,
            Some(Ok(MeaningRequest::Get)) => self.overview().await,
            Some(Ok(MeaningRequest::SwitchOff)) => self.switch_off(journal).await,
            Some(Ok(MeaningRequest::SwitchOn(wanted))) => self.switch_on(&wanted, journal).await,
            Some(Ok(MeaningRequest::Cancel)) => self.cancel().await,
        };
        match answered {
            Ok(answer) => Response::success(request.id, answer),
            Err(Refusal::Fault(fault, reach)) => meaning_refusal(request.id, fault, reach),
            Err(Refusal::Cancelled) => meaning_cancelled(request.id),
            Err(Refusal::Unreadable) => {
                Response::failure(request.id, ErrorCode::Internal, UNREADABLE)
            }
        }
    }

    async fn overview(&self) -> Result<Value, Refusal> {
        let host = Arc::clone(&self.host);
        let overview = spawn_blocking(move || host.overview()).await;
        match overview {
            Ok(Ok(overview)) => Ok(meaning_json(&overview)),
            _ => Err(Refusal::Unreadable),
        }
    }

    async fn models(&self, address: Option<String>) -> Result<Value, Refusal> {
        if let Some(address) = address {
            let address = ModelAddress::parse(&address).map_err(MeaningFault::from)?;
            let offer = self.host.offer(&address, None).await?;
            return Ok(offers_json(&[(address, offer)]));
        }
        let [first, second] = self.host.options().usual_addresses;
        let (first, second) = tokio::join!(self.offer_at(first), self.offer_at(second));
        let found: Vec<_> = [first, second].into_iter().flatten().collect();
        Ok(offers_json(&found))
    }

    /// A program that is not there is no failure.
    async fn offer_at(&self, address: &str) -> Option<(ModelAddress, Offer)> {
        let address = ModelAddress::parse(address).ok()?;
        let offer = self.host.offer(&address, None).await.ok()?;
        Some((address, offer))
    }

    async fn switch_off(&self, journal: &BoardJournal) -> Result<Value, Refusal> {
        let _turn = self.host.turn.lock().await;
        let setting = self.host.stored(MeaningEntries::setting).await?;
        if setting.is_enabled {
            self.host.stored(MeaningEntries::switch_off).await?;
            if let Some(choice) = &setting.choice {
                record(journal, MeaningChange::SwitchedOff, choice);
            }
            self.host.restart(false).await?;
        }
        self.overview().await
    }

    async fn switch_on(
        &self,
        wanted: &WantedModel,
        journal: &BoardJournal,
    ) -> Result<Value, Refusal> {
        let mut cancels = self.host.cancels();
        let check = async {
            let turn = self.host.turn.lock().await;
            (turn, self.checked_choice(wanted).await)
        };
        // A dropped check ends its request to the model program.
        let (_turn, checked) = tokio::select! {
            biased;
            _ = cancels.changed() => return Err(Refusal::Cancelled),
            checked = check => checked,
        };
        let (choice, length) = checked?;
        let setting = self.host.stored(MeaningEntries::setting).await?;
        let kept_length = self.host.stored(MeaningEntries::vector_length).await?;
        // A program that names no digest can have other content by now.
        let are_vectors_good =
            setting.is_enabled && kept_length.is_none_or(|kept_length| kept_length == length);
        if are_vectors_good && setting.choice.as_ref() == Some(&choice) {
            // The person tries again.
            self.host.restart(true).await?;
            return self.overview().await;
        }
        let change = if setting.is_enabled {
            MeaningChange::Changed
        } else {
            MeaningChange::SwitchedOn
        };
        let is_same_model = are_vectors_good
            && setting.choice.is_some_and(|before| {
                ModelChoice {
                    reach: choice.reach,
                    ..before
                } == choice
            });
        let kept = choice.clone();
        self.host
            .stored(move |entries| {
                if is_same_model {
                    entries.confirm_reach(kept.reach)
                } else {
                    entries.switch_on(&kept)
                }
            })
            .await?;
        record(journal, change, &choice);
        self.host.restart(true).await?;
        self.overview().await
    }

    /// Ends a switch on that still checks its model, and answers when it is
    /// over. One whose check is done keeps its setting.
    async fn cancel(&self) -> Result<Value, Refusal> {
        self.host.cancel();
        let _turn = self.host.turn.lock().await;
        self.overview().await
    }

    /// Asks the program about the model and for one vector, without a text of
    /// an entry. The length of that vector comes with the choice.
    async fn checked_choice(&self, wanted: &WantedModel) -> Result<(ModelChoice, usize), Refusal> {
        let address = ModelAddress::parse(&wanted.address).map_err(MeaningFault::from)?;
        let offer = self.host.offer(&address, None).await?;
        if offer.reach != wanted.confirmed_reach {
            return Err(Refusal::Fault(
                MeaningFault::ConfirmNeeded,
                Some(offer.reach),
            ));
        }
        let model = offer
            .models
            .into_iter()
            .find(|model| visible_text(&model.name) == wanted.model)
            .ok_or(MeaningFault::ModelUnknown)?;
        let choice = ModelChoice {
            address,
            program: offer.program,
            model: model.name,
            digest: model.digest,
            reach: offer.reach,
        };
        let test = [TEST_TEXT.to_owned()];
        let vectors = timeout(TEST_LIMIT, self.host.ask_model(&choice, &test, None))
            .await
            .map_err(|_| MeaningFault::ProgramUnreachable)??;
        let vector = vectors.into_iter().flatten().next();
        let length = vector
            .map(|vector| vector.numbers().len())
            .ok_or(MeaningFault::AnswerUnusable)?;
        Ok((choice, length))
    }
}

fn record(journal: &BoardJournal, change: MeaningChange, choice: &ModelChoice) {
    let detail = format!("{} at {}", visible_text(&choice.model), choice.address);
    journal.meaning_changed_by_person(change, &detail);
}
