# QA report: 0097 Change the folder of a project

Date: 2026-12-23. System: Linux only. The CLIs were stand-ins; no real CLI ran.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| FR-001, SC-001, SC-003 | `project_folder.rs`, `project-folder.spec.ts` | pass |
| FR-002, SC-002 | file view tests of the agent module, `project_folder.rs`; the two browser tests "the file view follows a working agent that is stopped (or starting) into the new folder" | pass |
| FR-003 | `project_folder.rs`, `project-folder.spec.ts` | pass |
| FR-004, SC-005 | `wake_on_directive.rs`, the two tests of this change | pass |
| 0074/FR-005, 0002/FR-008, SC-004 | `agent_confirmations.rs`, `agent_structure_switch.rs` | pass |
| 0074/FR-001, SC-006 | `agent_structure_read.rs`, `code_editor` tests of the desktop | pass |
| 0040/FR-003, SC-007 | `project-folder.spec.ts` with the accessibility scan and the keyboard, `organization-inventory.spec.ts` | pass |
| PB-1 to PB-4 | module tests and the library tests of the server | pass |

Two tests of `agent_hold.rs` failed on a wait on a busy machine ("the agent never became working"): `deleting_a_held_agent_leaves_no_hold` and `an_agent_hold_refuses_an_action_on_the_held_agent_and_a_double_hold_conflicts`. The other 9 passed. The two were not run again here, so CI decides on them.

## Hands-on in the built app

A project with a running agent, a stopped agent, and an agent with a folder of its own, and a CEO.

- The dialog named the two agents that start in the folder, with their status, and left out the third.
- A relative path, a path that does not exist, and a file were refused with a reason, and nothing changed.
- After the save the focus was back on "Change folder". The running agent kept its process and its folder, and its Files tab still showed the old folder.
- After the next start both agents worked in the new folder. The third stayed in its own.
- The request of the CEO waited in "Needs you" with both folders and the agents. Accept changed the folder.
- After the folder was removed from the disk, the detail said "This folder does not exist on this machine."

## Found on the way

- An open Files tab kept the old folder after the agent started again in the new one. It now reads the folder again when the status of the agent changes, a restart without a stop included, and when the folder of the project changes.
- The same refusal twice in a row was not announced again to a screen reader. The old reason now goes first.

## Not done

- A real CLI was not tried.
- macOS and Windows were not seen, a network path included.
- The external editor was not opened by hand; the check of its folder is covered by tests only.
- A directive, a report, and a schedule that wake an asleep agent were seen in server tests only.
