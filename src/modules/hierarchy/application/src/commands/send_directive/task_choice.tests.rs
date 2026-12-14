// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use kernel::AgentId;

use super::*;

/// Tasks in memory; `register` keeps the first name of an id as the store
/// does, ignoring case.
#[derive(Default)]
struct MemoryRegistry {
    tasks: Mutex<Vec<RegisteredTask>>,
}

impl MemoryRegistry {
    fn with(tasks: &[(&str, &str)]) -> Self {
        let tasks = tasks
            .iter()
            .map(|(task_id, name)| RegisteredTask {
                task_id: (*task_id).to_owned(),
                name: (*name).to_owned(),
            })
            .collect();
        Self {
            tasks: Mutex::new(tasks),
        }
    }
}

impl TaskRegistry for MemoryRegistry {
    fn find(&self, task_id: &str) -> Result<Option<RegisteredTask>, String> {
        let tasks = self.tasks.lock().map_err(|error| error.to_string())?;
        Ok(tasks
            .iter()
            .find(|task| task.task_id.eq_ignore_ascii_case(task_id))
            .cloned())
    }

    fn register(&self, task_id: &str, name: &str) -> Result<RegisteredTask, String> {
        if let Some(task) = self.find(task_id)? {
            return Ok(task);
        }
        let task = RegisteredTask {
            task_id: task_id.to_owned(),
            name: name.to_owned(),
        };
        self.tasks
            .lock()
            .map_err(|error| error.to_string())?
            .push(task.clone());
        Ok(task)
    }

    fn register_numbered(&self, name: &str) -> Result<RegisteredTask, String> {
        let count = self.tasks.lock().map_err(|error| error.to_string())?.len();
        self.register(&format!("T-{}", count + 1), name)
    }

    fn accepted(
        &self,
        _task_id: &str,
        _sender: AgentId,
        _target: AgentId,
    ) -> Result<String, String> {
        Ok("delivery".to_owned())
    }

    fn submitted(&self, _delivery_id: &str) {}

    fn withdrawn(&self, _delivery_id: &str) {}

    fn cut_off(&self, _delivery_id: &str) {}

    fn is_open(&self, _delivery_id: &str) -> Result<bool, String> {
        Ok(true)
    }
}

fn request(name: Option<&str>, task_id: Option<&str>) -> TaskRequest {
    TaskRequest {
        name: name.map(str::to_owned),
        task_id: task_id.map(str::to_owned),
    }
}

fn stored(task_id: &str, name: &str) -> RegisteredTask {
    RegisteredTask {
        task_id: task_id.to_owned(),
        name: name.to_owned(),
    }
}

fn invalid(error: HierarchyError) -> HierarchyApplicationError {
    HierarchyApplicationError::Invalid(error)
}

#[test]
fn a_name_without_an_id_gets_the_next_office_id() {
    let registry = MemoryRegistry::default();

    let choice = choose_task(&request(Some("fix login"), None), &registry).expect("choice");

    assert_eq!(
        register(choice, &registry).expect("stored"),
        stored("T-1", "fix login")
    );
}

#[test]
fn a_new_id_with_a_name_is_stored_under_that_id() {
    let registry = MemoryRegistry::default();

    let choice =
        choose_task(&request(Some("fix login"), Some("issue-318")), &registry).expect("choice");

    assert_eq!(
        register(choice, &registry).expect("stored"),
        stored("issue-318", "fix login")
    );
}

#[test]
fn an_id_alone_uses_the_stored_name_in_the_stored_case() {
    let registry = MemoryRegistry::with(&[("T-1", "fix login")]);

    let choice = choose_task(&request(None, Some("t-1")), &registry).expect("choice");

    assert_eq!(choice, TaskChoice::Stored(stored("T-1", "fix login")));
}

#[test]
fn an_id_with_its_own_name_is_the_stored_task() {
    let registry = MemoryRegistry::with(&[("T-1", "fix login")]);

    let choice = choose_task(&request(Some("fix login"), Some("T-1")), &registry).expect("choice");

    assert_eq!(choice, TaskChoice::Stored(stored("T-1", "fix login")));
}

#[test]
fn an_unknown_id_without_a_name_is_refused() {
    let registry = MemoryRegistry::default();

    assert_eq!(
        choose_task(&request(None, Some("T-7")), &registry),
        Err(invalid(HierarchyError::NewTaskNeedsName {
            task_id: "T-7".to_owned()
        }))
    );
}

#[test]
fn an_id_with_another_name_is_refused_without_naming_that_task() {
    let registry = MemoryRegistry::with(&[("T-1", "secret plan")]);

    let refusal =
        choose_task(&request(Some("fix login"), Some("T-1")), &registry).expect_err("another name");

    assert_eq!(
        refusal,
        invalid(HierarchyError::TaskIdNamesAnotherTask {
            task_id: "T-1".to_owned()
        })
    );
    assert!(!refusal.to_string().contains("secret plan"));
}

#[test]
fn an_id_another_sender_stored_meanwhile_with_another_name_is_refused() {
    let registry = MemoryRegistry::default();
    let choice =
        choose_task(&request(Some("fix login"), Some("issue-318")), &registry).expect("choice");
    registry.register("ISSUE-318", "other work").expect("race");

    assert_eq!(
        register(choice, &registry),
        Err(invalid(HierarchyError::TaskIdNamesAnotherTask {
            task_id: "issue-318".to_owned()
        }))
    );
}

#[test]
fn an_invalid_name_or_id_is_refused_before_any_lookup() {
    let registry = MemoryRegistry::default();

    assert_eq!(
        choose_task(&request(Some(" fix"), None), &registry),
        Err(invalid(HierarchyError::EdgeSpace { field: "task name" }))
    );
    assert_eq!(
        choose_task(&request(Some("fix"), Some("T 1")), &registry),
        Err(invalid(HierarchyError::TaskIdRule { max: 32 }))
    );
    assert_eq!(
        choose_task(&request(Some(""), None), &registry),
        Err(invalid(HierarchyError::Empty { field: "task name" }))
    );
}

#[test]
fn a_new_task_under_an_id_of_the_office_form_is_refused_and_numbering_stays_next_free() {
    let registry = MemoryRegistry::default();
    let thirty_nines = format!("T-{}", "9".repeat(30));

    for task_id in [thirty_nines.as_str(), "T-5000", "t-2"] {
        assert_eq!(
            choose_task(&request(Some("fix login"), Some(task_id)), &registry),
            Err(invalid(HierarchyError::OfficeTaskIdForm {
                task_id: task_id.to_owned()
            }))
        );
    }

    let choice = choose_task(&request(Some("fix login"), None), &registry).expect("choice");
    assert_eq!(
        register(choice, &registry).expect("stored"),
        stored("T-1", "fix login")
    );
}

#[test]
fn an_existing_task_under_an_id_of_the_office_form_can_be_continued() {
    let registry = MemoryRegistry::with(&[("T-5000", "fix login")]);

    let choice =
        choose_task(&request(Some("fix login"), Some("T-5000")), &registry).expect("choice");

    assert_eq!(choice, TaskChoice::Stored(stored("T-5000", "fix login")));
}
