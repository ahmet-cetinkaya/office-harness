---
status: completed
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-23
spec: specs/changes/archive/0096-secret-in-stored-text/SPEC.md
commits: per-task
---

# Plan 0096

## Summary

The replacement moves to the point where the three texts are stored, and one new step runs before each secret change. No migration, no new wire field, no new dependency. One PR.

## Decisions

- **D1 One gate.** The host builds one lock for the briefing texts. Each writer of a text holds it from the first read of the stored text to the end of its record entry: the save of the guide, of a system prompt, and of a persona (a clear too), the reset of the guide, and the restore of a system prompt. So the old text that goes into the record is replaced with the values of the same moment. Each secret change holds it from the first step until the redactor has its new values. No code waits for a program or a person under it: a secret change takes the write lock of the secret service first, opens or makes the store key, and takes the gate only then, because an OS keyring can wait for the person. So the lock order is write lock, then gate, and no holder of the gate takes the write lock. Under the gate, a writer whose redactor knows no value first asks the secret service for the values (a store with no secret answers at once).
- **D2 Save.** `CeoGuideService::save`, `SetSystemPromptHandler`, `SetPersonaHandler`, and `CreateAgentHandler` replace after `parse` and parse the result again, so the limits and their messages are the ones that exist. A create checks the replaced text once before it makes a worktree, so a refusal is cheap, and replaces and checks again inside the gate at the insert. `RestoreSystemPromptHandler` and `CeoGuideService::reset` take the gate and write no typed text.
- **D3 Secret change.** `secret.set`, `secret.delete`, and `secret.reset` run in this order: prepare (the request's own checks for name, count, locked store, and no such secret; the store key opened or made; the new value sealed); gate; values (each one that opens, those that the redactor still holds, and the new one); step 1 on the texts; the change, which is now one write of a prepared record; the new set for the redactor. `SecretService` splits `set` into prepare and commit for this. When the commit fails after step 1, the host still sends the events of D7, writes a failed entry with the request, the name of the secret, and the number of texts, and answers that the texts were changed and the secret was not. A request that its own checks refuse changes no text. Step 1 is one transaction over `agent_ceo_guide.text`, `agent_agents.persona`, and `agent_agents.system_prompt`, behind a port, so the secret module does not know the tables. After it the port empties the write log of the database (a truncating checkpoint, as the kept entries have); a failed checkpoint is reported and does not fail the request, and the next start empties the log as today.
- **D4 A text over its limit.** `AgentRepository` reads a persona or a system prompt that breaks a rule as none, so a text that grew past its limit would vanish. The read gets its own constructor that checks the characters and not the length.
- **D5 Locked delete.** `SecretService::delete` opens the store key first and returns `Locked`. The Delete button is off while the store is locked, as Replace value is.
- **D6 The line of FR-003** comes from the shown text alone (a match of `[secret NAME]`), so it also shows after a secret change and in another window. One component, used by the three fields.
- **D7 Refresh.** After step 1 the host sends `agent.definition.changed` and `agent.system_prompt.changed` for each changed agent. The guide has no event, so its card reads again on `secret.changed`, but not while the person edits.

- **D8 The set of values.** After a change the redactor gets the values of D3 with the change applied, not a second read of the store. A secret that is stored and does not open keeps the value that the redactor knows of it. A refresh after an agent's read takes the gate, and `open_all` tells "locked" apart from "no secret", so a locked store never empties the redactor.
- **D9 Stable replacement.** `scan` leaves a match alone when it lies wholly inside a `[secret NAME]` of a known name. This holds for every text of the office, so a value in clear outside a placeholder is still replaced. A stream follows the same rule: it holds back the start of a known placeholder as it holds back the start of a value.
- **D10 A briefing in flight.** `BriefingService` takes a snapshot of the redactor before it reads the facts and builds with it. So a secret change between the two cannot show the old value.

## Tasks

| Task | Content | Depends on | Proof |
|---|---|---|---|
| T1 | Red tests on the running server: SC-001, SC-002, SC-003, SC-008, SC-009, and SC-010 as a unit test | none | they fail on main for the named reason |
| T2 | D1, D2, D9, D10: the four save paths, restore, reset, clear | T1 | SC-001, the save part of SC-002, SC-008, the first half of SC-009, SC-010, limit and equal-text cases, a briefing with a pause between read and build |
| T3 | D3, D4, D8: prepare and commit, the step before a secret change, the number in the record, the write log | T2 | SC-002, SC-003, SC-004, the second half of SC-009, the old value 0 times in the database files, the long-text case, a save beside a secret change |
| T4 | D5: locked delete, reset with known and with no values | T3 | SC-005, PB-4 |
| T5 | D6, D7: the line, the persona field with the stored text, the hint, the reset text | T2, T3 | unit and Playwright tests |
| T6 | The column list of `agent_secrets_redaction.rs`, contracts, docs, changelog (Security), living specs, archive, hands-on run in the built app | T1 to T5 | SC-006, SC-007 |

## Traceability

| Entry | Task |
|---|---|
| FR-001, SC-001, SC-008, SC-009, SC-010 | T1, T2, T3 |
| FR-002, 0026/FR-012, 0026/A13, SC-002, SC-003, SC-004 | T1, T3 |
| FR-003, SC-006 | T5, T6 |
| 0026/FR-009, 0026/FR-019, SC-005, PB-4 | T4 |
| 0068/A4, 0073/FR-010 | T2, T3 |
| PB-1, PB-2, PB-3 | T2: the existing tests `agent_briefing_secrets`, `agent_whoami`, `ceo_guide_requests`, `agent_secrets_redaction`, and one new row for the start settings |
| PB-5, SC-007 | T6 |

## Final verification

Format, clippy, the tests of the agent and secret modules, the server tests named above, the desktop unit tests, the Playwright files of the four screens, and the hands-on run. The full suite runs in CI.

Roll back: revert the commits. The placeholders in the texts stay, which is safe for the values. An older version reads a persona or a system prompt over its limit as none, so a text that grew past the limit is missing from the briefing there until the person shortens it.
