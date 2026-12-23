---
status: draft
spec: specs/changes/active/0096-secret-in-stored-text/SPEC.md
commits: per-task
---

# Plan 0096

## Summary

The replacement moves to the point where the three texts are stored, and one new step runs before each secret change. No migration, no new wire field, no new dependency. One PR.

## Decisions

- **D1 One gate.** The host builds one lock for the briefing texts. Each save of a text holds it from the replacement to the write. Each secret change holds it from the first step until the redactor has its new values. Without it, a save that replaced its text just before could store the new value just after.
- **D2 Save.** `CeoGuideService::save`, `SetSystemPromptHandler`, `SetPersonaHandler`, and `CreateAgentHandler` replace after `parse` and parse the result again, so the limits and their messages are the ones that exist. In a create only the insert is inside the gate, not the making of a worktree.
- **D3 Secret change.** `secret.set`, `secret.delete`, and `secret.reset` run in this order: gate; the request's own checks (name, count, locked store, no such secret); values (each one that opens, those that the redactor still holds, and the new one); step 1 on the texts; the change; the refresh of the redactor. A request that its own checks refuse changes no text. Step 1 is one transaction over `agent_ceo_guide.text`, `agent_agents.persona`, and `agent_agents.system_prompt`, behind a port, so the secret module does not know the tables.
- **D4 A text over its limit.** `AgentRepository` reads a persona or a system prompt that breaks a rule as none, so a text that grew past its limit would vanish. The read gets its own constructor that checks the characters and not the length.
- **D5 Locked delete.** `SecretService::delete` opens the store key first and returns `Locked`. The Delete button is off while the store is locked, as Replace value is.
- **D6 The line of FR-003** comes from the shown text alone (a match of `[secret NAME]`), so it also shows after a secret change and in another window. One component, used by the three fields.
- **D7 Refresh.** After step 1 the host sends `agent.definition.changed` and `agent.system_prompt.changed` for each changed agent. The guide has no event, so its card reads again on `secret.changed`, but not while the person edits.

## Tasks

| Task | Content | Depends on | Proof |
|---|---|---|---|
| T1 | Red tests on the running server: SC-001, SC-002, SC-003 | none | they fail on main for the named reason |
| T2 | D1, D2: the four save paths | T1 | SC-001, the save part of SC-002, limit and equal-text cases |
| T3 | D3, D4: the step before a secret change, the number in the record | T2 | SC-002, SC-003, SC-004, the long-text case, a save beside a secret change |
| T4 | D5: locked delete, reset with known and with no values | T3 | SC-005, PB-4 |
| T5 | D6, D7: the line, the persona field with the stored text, the hint, the reset text | T2, T3 | unit and Playwright tests |
| T6 | The column list of `agent_secrets_redaction.rs`, contracts, docs, changelog (Security), living specs, archive, hands-on run in the built app | T1 to T5 | SC-006, SC-007 |

## Traceability

| Entry | Task |
|---|---|
| FR-001, SC-001 | T1, T2 |
| FR-002, 0026/FR-012, SC-002, SC-003, SC-004 | T1, T3 |
| FR-003, SC-006 | T5, T6 |
| 0026/FR-009, 0026/FR-019, SC-005, PB-4 | T4 |
| 0068/A4, 0073/FR-010 | T2, T3 |
| PB-1, PB-2, PB-3 | T2: the existing tests `agent_briefing_secrets`, `agent_whoami`, `ceo_guide_requests`, `agent_secrets_redaction`, and one new row for the start settings |
| PB-5, SC-007 | T6 |

## Final verification

Format, clippy, the tests of the agent and secret modules, the server tests named above, the desktop unit tests, the Playwright files of the four screens, and the hands-on run. The full suite runs in CI.

Roll back: revert the commits. The placeholders in the texts stay, which is safe.
