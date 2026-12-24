// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use agent_application::common::models::{SessionNameChange, SessionNameWrite, StoredSessionName};
use agent_domain::value_objects::SessionId;
use kernel::AgentId;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::persistence::{PersistenceError, SharedConnection};

/// A run with the name of the session that it holds: the one of its task
/// session when it has one, else its own.
const SELECT_NAME: &str = "SELECT run.id, \
     CASE WHEN task.id IS NULL THEN run.name ELSE task.session_name END, \
     CASE WHEN task.id IS NULL THEN run.name_in_cli ELSE task.name_in_cli END, \
     CASE WHEN task.id IS NULL THEN run.named_by_person ELSE task.named_by_person END, \
     task.id \
     FROM agent_sessions AS run \
     LEFT JOIN agent_task_sessions AS task ON task.id = run.task_session_id";

/// Every run of the continued session that `?1` belongs to: back to its first
/// stored run, then every run that continues one of them.
const WHERE_SAME_CHAIN: &str = "WHERE id IN ( \
     WITH RECURSIVE earlier(id, continued_from) AS ( \
         SELECT id, continued_from FROM agent_sessions WHERE id = ?1 \
         UNION \
         SELECT run.id, run.continued_from FROM agent_sessions AS run \
         JOIN earlier ON run.id = earlier.continued_from \
     ), chain(id) AS ( \
         SELECT id FROM earlier \
         UNION \
         SELECT run.id FROM agent_sessions AS run JOIN chain ON run.continued_from = chain.id \
     ) SELECT id FROM chain)";

/// The names of the sessions (0102 D1).
pub struct SessionNameRepository {
    connection: SharedConnection,
}

struct NamedRun {
    run_id: String,
    name: StoredSessionName,
    task_session_id: Option<String>,
}

impl NamedRun {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            run_id: row.get(0)?,
            name: StoredSessionName {
                name: row.get(1)?,
                is_in_cli: row.get(2)?,
                is_named_by_person: row.get(3)?,
            },
            task_session_id: row.get(4)?,
        })
    }
}

impl SessionNameRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// # Errors
    /// A storage failure.
    pub fn name_of(
        &self,
        run_id: SessionId,
    ) -> Result<Option<StoredSessionName>, PersistenceError> {
        self.connection
            .with(|connection| Ok(find_run(connection, run_id)?.map(|run| run.name)))
    }

    /// # Errors
    /// A storage failure or a stored id that the domain rejects.
    pub fn names_of_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<HashMap<SessionId, StoredSessionName>, PersistenceError> {
        self.connection.with(|connection| {
            let runs = connection
                .prepare(&format!("{SELECT_NAME} WHERE run.agent_id = ?1"))?
                .query_map([agent_id.to_string()], NamedRun::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            runs.into_iter()
                .map(|run| Ok((run.run_id.parse()?, run.name)))
                .collect()
        })
    }

    /// # Errors
    /// `NotFound` for an unknown run; a storage failure.
    pub fn rename(
        &self,
        run_id: SessionId,
        change: &SessionNameChange,
    ) -> Result<SessionNameWrite, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let run =
                find_run(&transaction, run_id)?.ok_or_else(|| PersistenceError::NotFound {
                    what: format!("session {run_id}"),
                })?;
            let Some(after) = run.name.changed(change) else {
                return Ok(SessionNameWrite::NamedByPerson);
            };
            write_name(&transaction, &run, &after)?;
            transaction.commit()?;
            Ok(SessionNameWrite::Written {
                before: run.name,
                after,
            })
        })
    }

    /// # Errors
    /// A storage failure.
    pub fn mark_in_cli(&self, run_id: SessionId, shown: &str) -> Result<bool, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let Some(run) = find_run(&transaction, run_id)? else {
                return Ok(false);
            };
            if run.name.name.as_deref() != Some(shown) {
                return Ok(false);
            }
            let marked = StoredSessionName {
                is_in_cli: true,
                ..run.name.clone()
            };
            write_name(&transaction, &run, &marked)?;
            transaction.commit()?;
            Ok(true)
        })
    }
}

fn find_run(connection: &Connection, run_id: SessionId) -> rusqlite::Result<Option<NamedRun>> {
    connection
        .query_row(
            &format!("{SELECT_NAME} WHERE run.id = ?1"),
            [run_id.to_string()],
            NamedRun::read,
        )
        .optional()
}

fn write_name(
    connection: &Connection,
    run: &NamedRun,
    name: &StoredSessionName,
) -> rusqlite::Result<()> {
    let (id, statement) = match &run.task_session_id {
        Some(task_session_id) => (
            task_session_id,
            "UPDATE agent_task_sessions SET session_name = ?2, name_in_cli = ?3, \
             named_by_person = ?4 WHERE id = ?1"
                .to_owned(),
        ),
        None => (
            &run.run_id,
            format!(
                "UPDATE agent_sessions SET name = ?2, name_in_cli = ?3, named_by_person = ?4 \
                 {WHERE_SAME_CHAIN}"
            ),
        ),
    };
    connection.execute(
        &statement,
        params![id, name.name, name.is_in_cli, name.is_named_by_person],
    )?;
    Ok(())
}
