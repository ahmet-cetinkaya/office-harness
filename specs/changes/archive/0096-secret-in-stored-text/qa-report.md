# QA report: 0096 A stored secret value does not stay in a briefing text

Date: 2026-12-23. System: Linux only. The CLIs were stand-ins; no real CLI ran. Every value was a test value.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| SC-001 | `briefing_text_secrets.rs`: the 4 ways to save, answers and stored texts | the placeholder in 4 of 4 |
| SC-002 | the same test, once with a replace and once with a delete, and a search in every file of the data folder | the old value 0 times in both |
| SC-003 | `briefing_text_secrets.rs`: save, replace, delete, and reset over texts with the value, in the guide and in a stopped, an archived, and a running agent | 7 of 7 texts replaced in each of the 4 |
| SC-004, texts fail | `secret_service.rs`: replace and delete | refused, secret unchanged, 2 of 2 |
| SC-004, secret fails | `briefing_text_secrets.rs`: save and delete with a write that fails, a running agent | the texts hold the placeholder, the answer and the event tell it, and the record shows a failed change with the secret's name, 2 of 2 |
| No wait under the lock (plan D1) | `briefing_text_secrets.rs`: a named pipe in place of the key file, so that a save, a delete, and a reset wait for the key | the 4 ways to save a text and a new agent end meanwhile, and the key is asked for once, 3 of 3 |
| SC-004, stop in between | the same test: the state after the failure is the state after a stop, and the repeated request succeeds | 2 of 2; the process itself was not killed |
| SC-005 | `briefing_text_secrets.rs`: delete with the key file away, then back | refused, then deleted with no restart |
| SC-008 | unit tests of the persona save and the system prompt restore, with a secret that changes during the write | the value 0 times in the record, 2 of 2 |
| SC-009 | `briefing_text_secrets.rs`: a locked start, then a save; `secret_service.rs`: a store that locks during a save | 1 of 1 and 1 of 1 |
| SC-010 | unit tests of the replacement | a second run changes nothing |
| PB-1, PB-3 | `agent_briefing_secrets`, `agent_whoami`, `ceo_guide_requests`, `agent_system_prompt_requests`, `agent_secrets_redaction` | pass |
| PB-2 | `briefing_text_secrets.rs`: the command, a flag, a variable, and the startup prompt after a replace | as typed |
| PB-4 | `agent_secrets.rs`, `secret_service.rs`: a reset with a locked store, and with a key file that cannot be read | pass |

The first four server tests were written before the code and failed on it for the named reason. The desktop: type check, lint, unit tests, and 109 Playwright tests of the changed screens pass, against a stand-in server.

## Hands-on in the built app (SC-006, SC-007)

A real server and the real window, with a scratch home. 11 of 11 checks passed.

- The persona, the system prompt, and the guide each show the placeholder and the line right after the save, with no reload.
- A value typed into the guide and saved as a secret afterwards turned into its placeholder in the open guide.
- After a replace and a delete, the two values of the secret were 0 times in 14 answers, 22 events, the open page, and every file of the data folder, while the server ran and after it stopped.

## Found on the way

- The review found that a change of a secret held the texts while an OS keyring can wait for the person, and that a failed change was recorded as a success. Both are fixed and tested.
- The first version refused a reset when the key file could not be read. An older test found it. A reset is the only way out of such a store, so it now goes on with the values that the office still knows.
- A value that the person types into a text **before** it is saved as a secret stays in the action record entry of that save, and in the event that carried the entry. The texts themselves are replaced. This is the rule of 0026/A13: the office does not rewrite its record.

## Not done

- macOS and Windows were not seen. The server tests of this change run on Unix only.
- No real CLI and no OS keyring were tried; the store used the key file. The wait of a keyring was tried with a named pipe in its place.
- The full suite was not run here; it runs in CI.
