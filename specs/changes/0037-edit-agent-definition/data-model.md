# Data model (0037)

One migration in the agent store: `0013_agent_definition_edit.sql`.

| Table      | Change                                              | Why                                                                                                                                                                                     |
| ---------- | --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `agents`   | add `definition_version INTEGER NOT NULL DEFAULT 1` | Rises by one with each kept definition change. A start writes its `starting` status only when the version it read is still current, so a start uses all old or all new values (FR-005). |
| `sessions` | add `program TEXT` and `folder TEXT`, both nullable | The program (the lower-cased file stem of the command's first word, as the CLI adapter registry reads it) and the effective folder that the session started under (FR-007).             |

Rules:

- A new session stores both values at its start.
- A row from before this change has both `NULL`. The first definition change of an agent first fills the `NULL` rows of that agent with the definition it had before the change, in the same transaction (A8). A `NULL` row of an agent that never changed counts as a match.
- The name keeps its two unique keys (`name_key` and the `NOCASE` index of `0004`); an update that hits them is a `taken` field failure, as an insert is a `conflict` today.
- No column is removed, so an older server reads the new database.
