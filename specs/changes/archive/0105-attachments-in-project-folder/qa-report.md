# QA report: 0105 Attachments for an agent that works in its project folder

Date: 2026-12-23. System: Linux only. No real CLI ran; the tests make the requests of the agents over its agent interface.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| 0090/FR-012, SC-001 | `board_agent_attachments.rs` ("an agent in its project folder adds and copies there", "a project folder around the data folder opens nothing of it") and its earlier tests for an agent with a folder of its own | pass |
| SC-002 | `board_agent_attachments.rs` ("a running agent keeps the folder of its session until its next start") | pass |
| SC-003 | `git status` in the first of these tests; library tests of `agent_attachment_files` that stop after every step of making the copy folder, and that keep a folder that was there | pass |
| SC-004 | `board_agent_attachments.rs` ("an agent with no folder now is refused with the reason") | pass, see below |
| Edge cases | library tests: two first copies at the same time, a `.gitignore` that cannot be written, a link or an empty folder that appears while the copy folder is made, a working folder that is moved into the data folder | pass |
| PB-1 to PB-3 | the tests of 0090 for adds and copies | pass |

## Notes

- SC-004: no request can make an agent with neither a working folder nor a project, so the test writes the row by hand. The store refuses such a row when it reads it, so the agent gets the reason inside the error "stored data is invalid", with the code `internal` and not `refused`. The refusal is recorded.
- Some network file systems have no rename that refuses an existing name. There the office does not make the copy folder: it refuses the copy and asks the agent to make `.office-attachments` itself. A plain rename could replace an empty folder of the person. No such file system was tried.

## Not done

- A real CLI was not tried.
- macOS was not seen.
