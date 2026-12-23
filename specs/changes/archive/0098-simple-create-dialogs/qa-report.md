# QA report: 0098 Create a project, a team, and an agent one at a time

Date: 2026-12-23. System: Linux only. The agents were stand-ins; no session of a real CLI ran.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| FR-001, FR-002, SC-001, SC-002 | `team-without-lead.spec.ts`, `organization.spec.ts` | pass |
| FR-003, 0005/FR-003, 0040/FR-001, 0040/FR-003, 0040/FR-007 | unit tests of the tree and of the building, `team-without-lead.spec.ts`, `organization.spec.ts` | pass |
| FR-004, SC-003, SC-005 | `team_without_lead.rs`, `agent_call.rs`, `agent_structure_changes.rs` | pass |
| 0015/FR-005, 0063/FR-002, SC-004 | `team_without_lead.rs`, `agent_report.rs`, `kept_entries.rs`, `kept_entries_start.rs`, `waiting_list.rs` | pass |
| 0002/FR-001, 0002/FR-002, 0040/FR-006, 0040/PB-2 | module tests of the hierarchy, `place_change_running.rs` | pass |
| 0002/FR-008, 0074/FR-002 | `agent_structure_switch.rs`, `agent_structure_read.rs`, `agent_confirmations.rs`, `ceo_guide_briefing.rs` | pass |
| 0044/FR-006, SC-008 | `agent_archive.rs`, `agent_archive_places.rs` | pass |
| SC-006 | `team_without_lead.rs` (restart), the `office_backup` test files (export and import) | pass |
| SC-007 | `team-without-lead.spec.ts` with the accessibility scan and the keyboard | pass |
| 0075/FR-003, 0075/SC-008 | `office-menus.spec.ts` | pass |
| 0078/FR-005, 0078/FR-007, 0078/SC-009 | `setup-wizard.spec.ts` | pass |
| PB-1 to PB-5 | `agent_structure_changes.rs`, `templates.rs`, `hierarchy.spec.ts`, `organization.spec.ts` | pass |

## Hands-on in the built app

An office that a build without this change had made, with a CEO, a project, and a team with a lead and a member:

- It opened with its team, lead, and member at their places.
- New project asked for the name and the folder. New team asked for the name and the project, and the new row said "no lead, 0 agents".
- Add member opened the New agent dialog with "Member of team Web". The member had the CEO as its parent.
- The Office view showed the team with an empty lead office and the text "no lead".
- Add lead gave the team its lead. The running member kept its process and had the new lead as its parent.
- The menu of the team then offered Change lead and no Add lead.

An empty office with the setup guide:

- The step asked for a project and a team only. The last step said where to add a lead and members.
- Both views showed the team with "no lead", and it was the same after a restart of the server.

The row menus and the forms of the team, the member, and the lead were used with the keyboard. The other buttons, those of the setup guide included, were pressed by a script.

## Going back to an older build

The database change cannot run backwards. An older build cannot read an office that has a team without a lead. After a release, going back needs a new migration that gives each such team a lead or deletes it.

## Not done

- A real CLI session was not tried. In a first try the sign-in check of an installed CLI ran in an empty home folder and said "not signed in"; the runs above had only stand-ins on the path.
- macOS and Windows were not seen.
- An export file of a team without a lead was not opened in an older build by hand.
- The whole test suite of the server was not run on this machine. The CI runs it on three systems.
