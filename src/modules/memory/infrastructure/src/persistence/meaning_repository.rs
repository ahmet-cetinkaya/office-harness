// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{MutexGuard, PoisonError};

use memory_application::common::errors::MemoryApplicationError;
use memory_application::common::interfaces::{
    MeaningSetting, MeaningStore, ModelChoice, PreparedCount, PreparedEntry, TextMark,
};
use memory_domain::{MeaningVector, MemoryId, ModelAddress, ModelProgram, Reach, Scope};
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

use super::SharedHandle;
use super::entry_rows::{read_scope, word};
use super::memory_repository::storage_failure;

const NUMBER_BYTES: usize = size_of::<f32>();

/// The setting of the search by meaning and the vectors.
#[derive(Clone)]
pub struct MeaningRepository {
    connection: SharedHandle,
}

impl MeaningRepository {
    #[must_use]
    pub fn new(connection: SharedHandle) -> Self {
        Self { connection }
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // A panic in another call leaves SQLite consistent, so a poisoned
        // lock is safe to reuse.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn read<T>(
        &self,
        read: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, MemoryApplicationError> {
        read(&self.connection()).map_err(|error| storage_failure(&error))
    }

    /// Runs `write` as one step.
    fn write<T>(
        &self,
        write: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> Result<T, MemoryApplicationError> {
        let mut connection = self.connection();
        let run = || {
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let written = write(&transaction)?;
            transaction.commit()?;
            Ok(written)
        };
        run().map_err(|error: rusqlite::Error| storage_failure(&error))
    }
}

impl MeaningStore for MeaningRepository {
    fn setting(&self) -> Result<MeaningSetting, MemoryApplicationError> {
        self.read(|connection| {
            connection.query_row(
                "SELECT is_enabled, generation, is_prepared, address, program, model, digest, \
                 reach FROM memory_meaning",
                [],
                read_setting,
            )
        })
    }

    fn replace_setting(
        &self,
        is_enabled: bool,
        choice: Option<&ModelChoice>,
    ) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            transaction.execute(
                "UPDATE memory_meaning SET is_enabled = ?1, generation = generation + 1, \
                 is_prepared = 0, address = ?2, program = ?3, model = ?4, digest = ?5, \
                 reach = ?6",
                params![
                    is_enabled,
                    choice.map(|choice| choice.address.to_string()),
                    choice.map(|choice| choice.program.as_str()),
                    choice.map(|choice| &choice.model),
                    choice.and_then(|choice| choice.digest.as_ref()),
                    choice.map(|choice| choice.reach.as_str()),
                ],
            )?;
            transaction.execute("DELETE FROM memory_vectors", [])?;
            Ok(())
        })
    }

    fn replace_digest(
        &self,
        generation: i64,
        digest: Option<&str>,
    ) -> Result<bool, MemoryApplicationError> {
        self.write(|transaction| {
            let changed = transaction.execute(
                "UPDATE memory_meaning SET digest = ?2, generation = generation + 1, \
                 is_prepared = 0 WHERE generation = ?1 AND is_enabled = 1",
                params![generation, digest],
            )?;
            if changed > 0 {
                transaction.execute("DELETE FROM memory_vectors", [])?;
            }
            Ok(changed > 0)
        })
    }

    fn confirm_reach(&self, reach: Reach) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            transaction.execute(
                "UPDATE memory_meaning SET reach = ?1 WHERE address IS NOT NULL",
                [reach.as_str()],
            )?;
            Ok(())
        })
    }

    fn mark_prepared(&self, generation: i64) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            transaction.execute(
                "UPDATE memory_meaning SET is_prepared = 1 WHERE generation = ?1",
                [generation],
            )?;
            Ok(())
        })
    }

    fn prepared_count(&self) -> Result<PreparedCount, MemoryApplicationError> {
        self.read(|connection| {
            connection.query_row(
                "SELECT COUNT(vector), COUNT(*) FROM memory_vectors",
                [],
                |row| {
                    let (prepared, asked) = (count(row, 0)?, count(row, 1)?);
                    Ok(PreparedCount {
                        prepared,
                        failed: asked - prepared,
                    })
                },
            )
        })
    }

    fn marks(&self) -> Result<HashMap<MemoryId, TextMark>, MemoryApplicationError> {
        self.read(|connection| {
            connection
                .prepare("SELECT entry_id, mark FROM memory_vectors")?
                .query_map([], |row| Ok((word(row, 0)?, row.get(1)?)))?
                .collect()
        })
    }

    fn keep_prepared(
        &self,
        generation: i64,
        entries: &[PreparedEntry],
    ) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            let mut keep = transaction.prepare(
                "INSERT INTO memory_vectors (entry_id, mark, vector) \
                 SELECT ?2, ?3, ?4 FROM memory_meaning WHERE generation = ?1 AND is_enabled = 1 \
                 ON CONFLICT (entry_id) DO UPDATE SET mark = excluded.mark, \
                 vector = excluded.vector",
            )?;
            for entry in entries {
                keep.execute(params![
                    generation,
                    entry.entry_id.to_string(),
                    entry.mark,
                    entry.vector.as_ref().map(bytes_of),
                ])?;
            }
            Ok(())
        })
    }

    fn vector_length(&self) -> Result<Option<usize>, MemoryApplicationError> {
        self.read(|connection| {
            connection
                .query_row(
                    "SELECT LENGTH(vector) FROM memory_vectors WHERE vector IS NOT NULL LIMIT 1",
                    [],
                    |row| count(row, 0),
                )
                .optional()
                .map(|bytes| bytes.map(|bytes| bytes / NUMBER_BYTES))
        })
    }

    fn vectors_in(
        &self,
        scope: &Scope,
    ) -> Result<Vec<(MemoryId, MeaningVector)>, MemoryApplicationError> {
        self.read(|connection| {
            connection
                .prepare(
                    "SELECT prepared.entry_id, prepared.vector FROM memory_entries AS entry \
                     JOIN memory_vectors AS prepared ON prepared.entry_id = entry.id \
                     WHERE entry.scope_kind = ?1 AND entry.scope_id = ?2 \
                     AND entry.state = 'active' AND prepared.vector IS NOT NULL",
                )?
                .query_map(params![scope.kind.as_str(), scope.id], |row| {
                    Ok((word(row, 0)?, read_vector(row, 1)?))
                })?
                .collect()
        })
    }

    fn forget_outside(&self, scopes: &[Scope]) -> Result<(), MemoryApplicationError> {
        let kept: HashSet<&Scope> = scopes.iter().collect();
        self.write(|transaction| {
            let held: Vec<Scope> = transaction
                .prepare(
                    "SELECT DISTINCT entry.scope_kind, entry.scope_id \
                     FROM memory_vectors AS prepared \
                     JOIN memory_entries AS entry ON entry.id = prepared.entry_id",
                )?
                .query_map([], read_scope)?
                .collect::<rusqlite::Result<_>>()?;
            for scope in held.iter().filter(|scope| !kept.contains(scope)) {
                transaction.execute(
                    "DELETE FROM memory_vectors WHERE entry_id IN \
                     (SELECT id FROM memory_entries WHERE scope_kind = ?1 AND scope_id = ?2)",
                    params![scope.kind.as_str(), scope.id],
                )?;
            }
            Ok(())
        })
    }
}

fn read_setting(row: &Row<'_>) -> rusqlite::Result<MeaningSetting> {
    let address: Option<String> = row.get(3)?;
    let choice = address
        .map(|address| {
            Ok::<_, rusqlite::Error>(ModelChoice {
                address: ModelAddress::parse(&address)
                    .map_err(|fault| unreadable(3, Type::Text, fault.to_string()))?,
                program: named(row, 4, ModelProgram::from_text)?,
                model: row.get(5)?,
                digest: row.get(6)?,
                reach: named(row, 7, Reach::from_text)?,
            })
        })
        .transpose()?;
    Ok(MeaningSetting {
        is_enabled: row.get(0)?,
        generation: row.get(1)?,
        is_prepared: row.get(2)?,
        choice,
    })
}

fn named<T>(row: &Row<'_>, column: usize, find: fn(&str) -> Option<T>) -> rusqlite::Result<T> {
    let text: String = row.get(column)?;
    find(&text).ok_or_else(|| unreadable(column, Type::Text, format!("unknown word {text:?}")))
}

fn read_vector(row: &Row<'_>, column: usize) -> rusqlite::Result<MeaningVector> {
    let bytes: Vec<u8> = row.get(column)?;
    let (numbers, _) = bytes.as_chunks::<NUMBER_BYTES>();
    let numbers = numbers.iter().copied().map(f32::from_le_bytes).collect();
    MeaningVector::from_numbers(numbers)
        .ok_or_else(|| unreadable(column, Type::Blob, "no vector".to_owned()))
}

fn bytes_of(vector: &MeaningVector) -> Vec<u8> {
    vector
        .numbers()
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

/// A COUNT and a LENGTH are never negative.
fn count(row: &Row<'_>, column: usize) -> rusqlite::Result<usize> {
    row.get::<_, i64>(column)
        .map(|count| usize::try_from(count).unwrap_or_default())
}

fn unreadable(column: usize, kind: Type, reason: String) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, kind, reason.into())
}
