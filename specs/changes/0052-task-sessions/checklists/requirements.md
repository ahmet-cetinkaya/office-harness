# Requirements checklist: 0052-task-sessions

Spec: `specs/changes/0052-task-sessions/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-12 · Result: 14 of 16 items pass (after one independent review round). 1 open `[NEEDS CLARIFICATION]` marker (A8); the Size item waits on the owner. A search checked every qualified id that SPEC.md cites against the living specs on this branch: 0 are missing.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, a fixed design link when a design exists, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed when the change involves data.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two).
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [ ] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [ ] The spec meets the spec contract's Size rule, or Out of scope records the declined split.

## Notes

- **Open marker:** A8, the source of the task name and id (sender, board card, or both) and the scope of a task id (office, project, or team). The item passes the count (1 of at most 3) but stays unchecked until the owner answers, because the spec stays `draft` with an open marker.
- **CLI commands in Context:** the CLI support table names the commands and options of each CLI with a source. It is external product fact that shapes FR-003 to FR-005, not a design choice; the requirements name no command. The plan decides, for each CLI, whether a new task session starts inside the running CLI or by the new task start (0001/FR-024).
- **Patterns, not placeholders:** `<project> <task name> <task id>` and `T-<number>` are formats that FR-001 and FR-003 define, each with an observable result in US1.
- **Size rule:** 10 ADDED and 1 MODIFIED (0012/FR-002) requirements, 11 in all, over the limit of 10; 0 REMOVED, 6 PRESERVED; one capability (`agent-hierarchy`). Out of scope proposes a split into task sessions and session names and keeps it as one until the owner decides, because the owner asked for both in one step. The item stays unchecked until the owner confirms or splits.
- **Terms of earlier changes:** "previous session" and "last session" in 0001/FR-025, 0013/FR-003, 0018/FR-003, and 0018/FR-007 now mean a task session when a run holds task sessions (Terms, FR-008). As 0040 did with its terms, these entries keep their text. 0011/PB-2 does not hold for a reopened task session (FR-009).
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters (checked by a character search).

## Hostile-reader pass

Round 1 (spec writer). Findings fixed in place:

- **A temp or a just-started agent would get two sessions** (one at start, one for the task). FR-002 now uses a session that has had no input but the startup prompt, and names it.
- **Reopen by the person had the lead as the actor.** FR-010 now records the person as the actor of a reopen that the person picks.
- **The lead's answer promised "withdrawn"**, which 0012/FR-004 never answers at once. The User experience now says a later withdrawal shows in the action records.
- **0013 and 0018 "continue the last session"** could reopen the conversation that the CLI started with, not the current task. Context and FR-008 now say that they reopen the current task session.
- **A7 claimed every CLI keeps the earlier session.** Only the `claude` and `opencode` documentation says so; A7 now says that the plan checks `codex` and `gemini`.
- **A task name that looks like a command** (starts with `/`). The edge case now says that the name is only an argument on one line, and the name rules forbid control characters.

Round 2 (independent advisor read). Findings fixed in place:

- **Blocking: the startup prompt is typed and never submitted at start (0019/PB-3)**, so 0012/FR-002 held every task until a person acted. FR-002 now submits the startup prompt with the task text; MODIFIED 0012/FR-002 excludes that prompt from pending office text; PB-6 keeps the old rule everywhere else.
- **"Session" meant both a run and a CLI conversation.** New terms "run" and "previous session, last session"; FR-008 reopens the current task session for 0013 and 0018; US2 scenario 6.
- **The fallback edge case seemed to fail for `gemini` and `opencode`.** Context now says that the office chooses or finds the id of every new run, so a new run is their main path.
- **"Shows a new session" had no observable.** New term "New session shown". FR-006 waits for the delivery conditions before the new run and records a command that reached the earlier session.
- **Name safety.** FR-001 forbids Unicode control and format characters and leading or trailing spaces, and limits the task id to ASCII. FR-003 cleans the project name and types a name command only to a CLI known to run it. SC-007 added.
- **Task id collisions across teams.** FR-001 now refuses an id that names another task, without naming it.
- **FR-005 broke "one task session per task".** The earlier session stays listed as "cannot be reopened"; Key entities updated.
- **Steps as one unit.** FR-002 blocks every office input between the steps, keeps the task session before the task, and counts the 10 minutes until the task is submitted; FR-010 and US4 scenario 7 record a task cut off by a crash.
- **Task text after a reopen.** FR-009 sets it to that task's last submitted text; a reopen that the person picks acts at once (FR-008).
- **SC-006 passed a system that withdraws every task.** It now counts arrivals by path. A6 now says that a measured change is a spec change.
