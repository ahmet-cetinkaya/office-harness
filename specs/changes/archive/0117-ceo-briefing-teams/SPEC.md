---
status: shipped
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-29
shape: small
capability: agent-briefing
---

# 0117: The briefing of a CEO names its teams

## Intent

A person who has just set up an office asks the CEO "who is in your team?". The briefing of the CEO names its direct members, but no team, and says "Team: no team", so the CEO answers "Teams: None". It should know its teams from the start, also after a team changes. A team lead has no such gap: its briefing names its team, its project, and its members.

## User story

**US1 (P1).** As the person, I want the CEO to know its teams, their projects, and their leads, so that it answers a question about them without a search.
Why this priority: it is one of the first questions of a new user, and the answer of today is wrong.
Independent test: make a team, read the briefing of the CEO; rename the team while the CEO runs, read what the CEO gets.

- **S1:** Given two teams, one with a project and a lead, When the CEO starts, Then its briefing names both, the project, and the lead.
- **S2:** Given a running CEO in an office with a project, When the person makes, renames, moves, or deletes a team, Then the CEO gets a note about its teams alone.
- **S3:** Given 32 teams, When the CEO starts, Then its briefing names 20, says how many more there are, and says where all of them are.

## Requirements

### MODIFIED

- **0068/FR-001** (US1): all of today, and between the lead and the direct members: for a CEO, WHILE the office has a team that is not archived, the teams of the office as FR-001 below writes them. (modified by this change)
- **0068/FR-004** (US1): all of today, and one more change that gives a briefing update: for a CEO, a team made, renamed, moved to another project, deleted, archived, or restored, another lead of a team, and a new name of the project or the lead of a team. (modified by this change)
- **0068/FR-008** (US1): all of today, and in the answer to a CEO: all teams of the office that are not archived, each with its name, its project, and its lead (id and name). (modified by this change)
- **0068/FR-009** (US1): the listed team names are cut after the pinned titles and before the names of direct members, one at a time from the end of the list, each counted in "and <k> more". The number of the teams is never cut. The note names this part "team names". (modified by this change)
- **0068/SC-009** (US1): one more stop, after team names. (modified by this change)
- **0079/FR-002** (US1): the teams of a CEO are office facts too. (modified by this change)

The term Part of 0106 gets the teams of a CEO as one part of its own, with the name "teams" in a change note.

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL write the teams of a CEO in one line, the oldest team first: "Your teams (<n>): <team> (project <project>, lead <lead>); …", with "no project" and "no lead" where a team has none, and at most 20 teams. WHERE it names fewer teams than there are, THE SYSTEM SHALL add "and <k> more. Ask the office who you are for the rest." after them. THE SYSTEM SHALL show each name in visible form with each stored secret value replaced, as every name of the briefing.

### PRESERVED

- **PB-1:** The briefing of a team lead, a member, a temp, and an agent without a role has no changed character, and neither has the briefing of a CEO in an office without a team.
- **PB-2:** A briefing stays at most 8,192 characters long (0068/FR-009), and no part of today is cut before the team names except the pinned titles.
- **PB-3:** Every update takes the way of today: at most one waits for each agent, and it types only what changed (0068/FR-004, 0106/FR-001).

## User experience

No new view and no new state. The Briefing section of the Details tab shows the new line in the text of the CEO, and "team names" among the cut parts when it applies.

## Success criteria

- **SC-001:** The briefing of a CEO with 2 teams names 2 of 2 teams, 1 of 1 project, and 1 of 1 lead in the exact line of FR-001.
- **SC-002:** With 32 teams it names 20, says "and 12 more", and the answer to "who am I" holds 32 of 32.
- **SC-003:** With the default CEO guide, 5 teams, and their 5 leads, 0 parts are cut.
- **SC-004:** For a running CEO in an office with a project, each of 5 changes (a team made, renamed, moved, its project renamed, deleted) gives 1 note that holds the line of the teams and no other part.

## Edge cases

- The last team is deleted or archived: the note says "teams: none any more.".
- A project without a team is not named. The CEO reads all projects with the request that reads the structure.
- In an office without a project, the first team brings the memory part too (0100), and deleting the last one takes it away: the note then holds both parts.
- A team gets a lead: the teams and the direct members change together, in one note.
- A team whose lead is archived is archived itself (0044) and is not named.
- An update of the app: a CEO whose session is continued gets the line at its next start, as any change of its briefing.

## Assumptions

- **A1:** An office has one CEO, so all teams of the office are its teams (0040/PB-2).
- **A2:** Each change of the line costs a running CEO one turn, as a change of its direct members does today. A new project without a team would cost one too and tells the CEO nothing about its teams, so it is left out.
- **A3:** A cut list points to "who you are" and not to the structure, because the office refuses to read the structure while "Agents may change the office structure" is off (0074/FR-006), and "who am I" always answers.

## Out of scope

- The words "Team: no team" in the briefing of a CEO.
- The text of the CEO guide.
- The ids of the teams. A request that needs one reads the structure first, as today.
