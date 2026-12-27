// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{TextRedactor, visible_text};
use memory_domain::{Author, KeptEntry, KeptReason, MemoryId, UndoPlan};
use serde_json::{Value, json};

use super::person_json::author_json;

/// The answer of a preview. A plan that changes nothing has no id.
pub(crate) fn preview_json(
    writers: &[Author],
    plan: &UndoPlan,
    redactor: &dyn TextRedactor,
) -> Value {
    let without_secrets = |author: &Author| Author {
        name: redactor.redact_text(&author.name),
        ..author.clone()
    };
    let line = |id: MemoryId, title: &str| {
        json!({
            "entry_id": id.to_string(),
            "title": visible_text(&redactor.redact_text(title)),
        })
    };
    let archived: Vec<Value> = plan
        .archived
        .iter()
        .map(|entry| line(entry.id, &entry.content.title))
        .collect();
    let reverted: Vec<Value> = plan
        .reverted
        .iter()
        .map(|revert| line(revert.entry.id, &revert.entry.content.title))
        .collect();
    let rejected: Vec<Value> = plan
        .rejected
        .iter()
        .map(|item| {
            json!({
                "item_id": item.id.to_string(),
                "title": visible_text(&redactor.redact_text(&item.title)),
            })
        })
        .collect();
    let kept: Vec<Value> = plan
        .kept
        .iter()
        .map(|kept| {
            let mut shown = line(kept.entry.id, &kept.entry.content.title);
            shown["reason"] = json!(reason_word(kept));
            shown["changed_by"] = match &kept.reason {
                KeptReason::ChangedLater(author) => author_json(&without_secrets(author)),
                KeptReason::TitleInUse | KeptReason::VersionGone => Value::Null,
            };
            shown
        })
        .collect();
    let shown_writers: Vec<Value> = writers
        .iter()
        .map(|writer| writer_json(&without_secrets(writer)))
        .collect();
    json!({
        "writers": shown_writers,
        "plan_id": (!plan.is_empty()).then(|| plan.id()),
        "archived": archived,
        "reverted": reverted,
        "rejected": rejected,
        "kept": kept,
    })
}

fn reason_word(kept: &KeptEntry) -> &'static str {
    match kept.reason {
        KeptReason::ChangedLater(_) => "changed_later",
        KeptReason::TitleInUse => "title_in_use",
        KeptReason::VersionGone => "version_gone",
    }
}

fn writer_json(writer: &Author) -> Value {
    json!({
        "agent_id": writer.agent_id,
        "name": visible_text(&writer.name),
        "kind": writer.kind.as_str(),
    })
}
