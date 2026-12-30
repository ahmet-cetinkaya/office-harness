// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::visible_text;
use memory_application::common::models::{MeaningFault, MeaningOverview, MeaningState};
use memory_domain::{ModelAddress, Offer, Reach};
use serde_json::{Value, json};
use wire::{ErrorCode, Event, Response};

use super::person_json::event;

const MEANING_EVENT: &str = "memory.meaning.changed";
const CANCELLED: &str = "the change was cancelled";

#[must_use]
pub fn meaning_json(overview: &MeaningOverview) -> Value {
    let choice = overview.setting.choice.as_ref();
    let (state, reason) = match overview.state() {
        MeaningState::Off => ("off", None),
        MeaningState::Preparing => ("preparing", None),
        MeaningState::Ready => ("ready", None),
        MeaningState::Unavailable(fault) => ("unavailable", Some(fault.as_str())),
    };
    json!({
        "enabled": overview.setting.is_enabled,
        "address": choice.map(|choice| choice.address.to_string()),
        "program": choice.map(|choice| choice.program.as_str()),
        "model": choice.map(|choice| visible_text(&choice.model)),
        "reach": choice.map(|choice| choice.reach.as_str()),
        "state": state,
        "reason": reason,
        "prepared": overview.progress.count.prepared,
        "total": overview.progress.total,
        "failed": overview.progress.count.failed,
        "unknown_secrets": overview.unknown_secrets,
    })
}

#[must_use]
pub fn meaning_changed_event(overview: &Value) -> Event {
    event(MEANING_EVENT, overview.clone())
}

#[must_use]
pub fn offers_json(offers: &[(ModelAddress, Offer)]) -> Value {
    let programs: Vec<Value> = offers
        .iter()
        .map(|(address, offer)| {
            let models: Vec<Value> = offer
                .models
                .iter()
                .map(|model| {
                    json!({"name": visible_text(&model.name), "size_bytes": model.size_bytes})
                })
                .collect();
            json!({
                "address": address.to_string(),
                "program": offer.program.as_str(),
                "reach": offer.reach.as_str(),
                "models": models,
            })
        })
        .collect();
    json!({"programs": programs})
}

/// `reach` is what the address reaches now, when that was not confirmed.
#[must_use]
pub fn meaning_refusal(request_id: u32, fault: MeaningFault, reach: Option<Reach>) -> Response {
    let message = fault.to_string();
    let mut broken = json!({"field": fault.field(), "rule": fault.as_str(), "message": message});
    if let Some(reach) = reach {
        broken["reach"] = json!(reach.as_str());
    }
    refusal_of(request_id, message, &broken)
}

/// The answer to a switch on that the person cancelled.
#[must_use]
pub fn meaning_cancelled(request_id: u32) -> Response {
    let broken = json!({"field": "enabled", "rule": "cancelled", "message": CANCELLED});
    refusal_of(request_id, CANCELLED.to_owned(), &broken)
}

fn refusal_of(request_id: u32, message: String, broken: &Value) -> Response {
    let fields = Some(json!([broken]));
    Response::failure_with_fields(request_id, ErrorCode::Invalid, message, fields)
}
