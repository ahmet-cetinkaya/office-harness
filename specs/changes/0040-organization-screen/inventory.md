# 0040 capability inventory

Every capability of the Agents view and the Team view on `main` at the time of writing, where it is now, and where it goes in the Organization view of [SPEC.md](SPEC.md). Nothing in the left column is dropped. "Agent region" is the right column of 0031; this change calls it the detail region when it shows a project or a team.

## Agents view

| Capability | Where it is now | Where it goes |
|---|---|---|
| Navigation row "Agents" with the number of agents of the project choice | Navigation region, second row | Navigation row "Organization", same count (MODIFIED 0031/FR-001) |
| View tab with a close control | Above the middle region | View tab "Organization", same rules (0031/FR-003 by Terms) |
| Kept as the last browse view for the next start | Last view (0003/FR-008) | Last view keeps Office or Organization; a stored Agents value opens Organization |
| Project switcher, All projects | Above the list (0003/FR-005) | Above the tree, same shared choice (0031/FR-003 by Terms) |
| Search by name, shared with the Office view | Above the list (0031/A5) | Above the tree, same shared text (FR-002) |
| One row per agent: name, status as text with a glyph, `asks permission` and `compacting` notes, On hold | Agent row | Agent row in the tree (FR-001) |
| Role and team columns | Agent row (0003/FR-003) | Role mark on the row; team by place in the tree (FR-001) |
| Project column | Agent row | Place in the tree; shown on the row only when the agent's project differs from its team's project (FR-001) |
| Last output line and task line with its age | Agent row (0003/FR-002, 0011/FR-001) | Second line of the agent row (FR-001) |
| Click or Enter opens the agent; Space selects it | Agent row (0031/FR-004) | Agent row, same keys (0031/FR-004 by Terms, FR-008) |
| Selected row shows as selected and scrolls into view | Agent row (0031/FR-004) | Agent row; collapsed ancestors expand (FR-003) |
| Daily view of who is running and who needs the person | Read from status column and the Needs you view | Status filter All, Running, Needs you with counts; counts on project and team rows (FR-001, FR-002) |
| Empty office: "Create the first agent" | Agents view | Organization view empty state with the same action (FR-004) |
| Empty project: "Create an agent in this project" | Agents view | Project row with no children and its detail region (FR-003, FR-004) |
| No agent matches the search | Agents view | Same text for search and filter (FR-002) |
| Loading, failed with Try again, office notice, sweep status | Agents view | Organization view, same states |
| "New project" button and form | Agents view header | Organization view header (FR-004) |
| "New agent" button and form, temp choice included | Agents view header | Organization view header and the row action menu, place filled from the row (FR-004) |
| "Resume interrupted (N)" and its dialog | Agents view header (0013/FR-001) | Organization view header, same dialog |
| Project list with folder and Delete (refused while agents use it, naming them) | Below the list | Project detail region and project row menu; the refusal names the agents and the teams that use it (FR-003, FR-007) |
| Agent shortcuts 1 to 9 | App shortcuts (0036) | Removed: no shortcut opens an agent by its position (MODIFIED 0036/FR-001, A-4) |
| Switcher, jump, hold, focus shortcut | App shortcuts (0036) | Keys unchanged |
| Opening from a desk, Needs you item, notification, Schedules view, switcher | Other views | Unchanged; the tree marks the agent when the Organization view shows |
| Agent region header: name, status, Stop, Hold or Release | Agent region (0031/FR-005) | Unchanged |
| "Stopping" status text while a stop runs | Agent region header | Unchanged (PB-6) |
| Needs you banner with Dismiss | Agent region | Unchanged |
| Agent tabs Terminal, Details, Settings, Files, with their keys | Agent region | Unchanged; open work on Settings (0037), Files preview, and terminal settings lands here as planned |
| Details: Start agent, Wake, Start new task, task editor, Save as template, Delete, sessions with Continue, action record | Details tab | Unchanged, except that Delete becomes Archive of 0044; Start, Wake, Stop, and Archive also in the row action menu (FR-007) |
| Unsaved Settings question when leaving | Agent region | Also asked before a project or team replaces the agent in the detail region (Edge cases) |
| One-region layout: Back button, drawer | Window (0033) | Same; the tree is the middle region, the detail region is the agent region (Edge cases) |
| Live announcements of status changes | Window | Unchanged, one announcement per change (FR-008) |

## Team view

| Capability | Where it is now | Where it goes |
|---|---|---|
| Navigation row "Team" and view tab | Navigation region | Removed; the Organization row replaces it (MODIFIED 0031/FR-001) |
| Tree CEO, team, lead, members; "Outside the hierarchy" group | Team view (0002/FR-004) | CEO row at the top; teams under their project; lead first, then members; agents without a team in the "No team" group of their project (MODIFIED 0002/FR-004, FR-001) |
| Team row meta: project, member count | Team row | Team row: counts of agents, running, needs you; project by place (FR-001) |
| Agent row meta: role, status | Agent row | Agent row (FR-001) |
| Character drawing of the agent's CLI on agent rows, drawn only | Tree row | Agent row, drawn only and hidden from assistive technology, as today |
| Click or Enter on an agent row selects the agent | Team tree | Behavior change: click or Enter opens the agent, and Space selects it (0031/FR-004, FR-003) |
| Status as glyph and text, never color alone | Tree row | Unchanged (0001/FR-014) |
| Create CEO | Team view, when no CEO exists | Organization header and the empty state (FR-004) |
| Create team (name, project, lead name and command) | "New team" dialog | Organization header and project row menu, project filled (FR-004) |
| Create member under the selected lead | Team view | Team row menu and team detail region (FR-004) |
| Create buttons that follow the selected place (the roles that the place allows) | Team view header | Behavior change: the add actions of each row menu and detail region fill in the place from that row (FR-004, FR-007); the header actions do not follow the selection |
| Create from template (team or agent) | Team view | Organization header and row menus (FR-004) |
| Only roles that the place allows; server reason on refusal | Create dialogs (0002/FR-003) | Unchanged |
| Stop with "only X" or "X and N below" | Team view action group (0002/FR-007) | Row action menu and agent header (FR-007) |
| Delete with descendant count, worktree question | Team view action group (0002/FR-006, 0010/FR-005) | Archive with the question of 0044/FR-001 in the row action menu and the Details tab (FR-007); the permanent delete of 0044 keeps these questions |
| Text of what a delete left in the repositories | Team view, after a delete | Organization view, the same text after a delete from a row action menu (FR-007) |
| Refusal shown with "The hierarchy did not change." | Team view | Organization view, the same lead text with the office's reason for a refused create, move, or delete (FR-004, FR-006, FR-007) |
| Temp stop wording "End temp" | Confirm dialog | Unchanged; the row menu also says End temp |
| Keys: arrows, Home, End, Enter, Escape collapses | Team tree | Same, plus typeahead, F2, Delete, and the menu key (FR-008) |
| Tree roles, levels, expanded state, one tab stop | Team tree | Unchanged pattern for the Organization tree (FR-008) |
| Focus kept when a row goes away | Team tree | Also after rename, move, delete, a filter, and a change in another window, with an announcement (FR-008) |
| Loading, failed with Try again, empty office | Team view | Organization view states |
| Re-read on every hierarchy change | Team view | Unchanged; every window shows a change within 2 seconds (FR-006) |

## Gaps that this change closes

| Gap on `main` | Requirement |
|---|---|
| No rename of a project, a team, or an agent from either view | FR-005 |
| No move of an agent between teams, or of a team between projects | FR-006 |
| Team delete exists on the server, no screen offers it | FR-007 |
| Start and Wake only in the Details tab | FR-007 |
| No filter for running agents or agents that need the person | FR-002 |
