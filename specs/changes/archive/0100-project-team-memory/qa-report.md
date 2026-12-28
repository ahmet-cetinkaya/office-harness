# QA report: 0100 Memory of a project and a team

Date: 2026-12-27. System: Linux only. The change is merged in two parts: the memory for agents on the server (#488), and its parts of the window (#491).

## Verdict

The behavior is in the main branch and tested. Claude Code used the memory in the built app. The five known programs and an unknown script sent the same six requests and got the same answers (SC-011). It took two runs, each compared with the script of the same run: Codex, Gemini CLI, OpenCode, and Pi in the first, Claude Code in the second.

## In the built app

The packaged app ran against its own server in a closed box without a network. The agents were the real Claude Code with a stand-in for the model.

- **US1:** a member writes for its team, and the entry is active at once. The lead finds it by one word, with the sentence that entries are notes to check.
- **US1:** of two replaces of one version the second is refused, and an entry of another team answers as one that does not exist.
- **US2:** no search finds a proposal for the project before the person decides.
- **US3:** a pinned title is in the first text of the next start of an agent.
- **US4:** the delete questions of a team, a project, and an archived lead name the number of entries, and the entries are gone after the delete.
- After a restart of the server all entries are there.

## Automatic checks

| Criterion | Evidence | Note |
|---|---|---|
| SC-001 | `agent_memory.rs`, `access.tests.rs` | Each row of the table Access |
| SC-002 | `agent_memory.rs` | The answers are compared with those for an unknown id |
| SC-003 | `query.tests.rs` | Shared cases of the match rule, also for the search in the window |
| SC-004 | `agent_memory.rs` | 95 of 100 searches within 125 ms at a load of 15; the limit is 1 second |
| SC-005 | `agent_memory.rs`, `access.tests.rs` | |
| SC-006 | `agent_memory.rs` | Each refusal is named and recorded, and no entry changes |
| SC-007 | `memory_secrets.rs` | Also the earlier versions, the proposals, and the reason of a removal |
| SC-008 | `memory_scopes.rs`, `office_backup.rs`, `check.tests.rs`, `memory.tests.rs` | Also two titles that are equal after a secret lost its name |
| SC-009 | `agent_memory.rs` | 3 agents with 153 requests; the working folder of the agents is compared, not the configuration folders of the CLIs |
| SC-010 | `text.tests.rs`, `fit.tests.rs`, `briefing_facts.tests.rs` | |
| SC-011 | Run in a closed box without a network, with a stand-in model: Claude Code 2.1.354, Codex 0.177.4, Gemini CLI, OpenCode 2.5.1, Pi, and a script | 6 of 6 answers of each program equal those of the script, apart from ids, names, and times. Antigravity CLI was not run, because it needs an account |
| SC-012 | none of its own | Read in the contract and in `docs/agent-api.md` |

The changed 0068/SC-009 and 0099/SC-006 have their tests in `fit.tests.rs`.

## Known gaps

- The move of a team with entries to another project and the import of an exported office with a memory are shown by tests, not in the built app.
- A line of the action record that was written before a secret was saved keeps its title (0026/A13).
- The way through macOS and Windows is covered by the automatic server tests only.
