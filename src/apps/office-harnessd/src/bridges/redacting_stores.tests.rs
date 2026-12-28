// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use audit_domain::ActionKind;
use kernel::{Actor, ScheduleId, Timestamp};
use secret_application::SecretRedactor;
use secret_domain::{SecretName, SecretValue};

use super::*;

const VALUE: &str = "marker-value-1";

#[derive(Default)]
struct KeptRecords(Mutex<Vec<ActionRecord>>);

impl ActionLog for KeptRecords {
    fn append(&self, record: &ActionRecord) -> Result<ActionEntry, AuditError> {
        self.0.lock().expect("lock").push(record.clone());
        Ok(ActionEntry {
            id: 1,
            record: record.clone(),
        })
    }

    fn list_for_agent(&self, _agent_id: AgentId) -> Result<Vec<ActionEntry>, AuditError> {
        Ok(Vec::new())
    }

    fn list_office_level(&self) -> Result<Vec<ActionEntry>, AuditError> {
        Ok(Vec::new())
    }
}

#[test]
fn every_text_of_a_record_loses_the_value_also_the_name_of_a_schedule() {
    let redactor = SecretRedactor::new();
    redactor.replace_all(&[(
        SecretName::parse("API_KEY").expect("name"),
        SecretValue::parse(VALUE.to_owned()).expect("value"),
    )]);
    let kept = Arc::new(KeptRecords::default());
    let log = RedactingActionLog::new(kept.clone(), Arc::new(redactor));

    log.append(&ActionRecord {
        actor: Actor::Schedule(ScheduleId::generate()),
        target_agent_id: None,
        action: ActionKind::Directive,
        result: ActionResult::Failed(format!("no {VALUE}")),
        at: Timestamp::from_unix_millis(1),
        detail: Some(format!("use {VALUE}")),
        actor_label: Some(format!("nightly {VALUE}")),
    })
    .expect("append");

    let records = kept.0.lock().expect("lock");
    assert_eq!(
        records[0].result,
        ActionResult::Failed("no [secret API_KEY]".to_owned())
    );
    assert_eq!(records[0].detail.as_deref(), Some("use [secret API_KEY]"));
    assert_eq!(
        records[0].actor_label.as_deref(),
        Some("nightly [secret API_KEY]")
    );
}
