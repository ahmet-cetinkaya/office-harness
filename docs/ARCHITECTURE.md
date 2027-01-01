# Architecture Specification

Status: current with `main` · Date: 2026-12-06. Product scope is in [PRD.md](PRD.md). The behavior contracts are the living specs, one file for each capability under [`specs/`](../specs/), and the change specs under [`specs/changes/`](../specs/changes/). The first design of the server and the terminal is beside change 0001: [research.md](../specs/changes/archive/0001-office-server-and-terminal/research.md), [data-model.md](../specs/changes/archive/0001-office-server-and-terminal/data-model.md), and [contracts/client-protocol.md](../specs/changes/archive/0001-office-server-and-terminal/contracts/client-protocol.md). Each later change keeps its own design files beside its spec.

This file describes the code as it is on `main`. When the code and this file differ, the code is right: fix this file.

Mark:

- **Decided** means that the owner made the decision.

## System Overview

office-harness has two programs that run on the user's machine:

- `office-harnessd` is the background server. It runs every agent CLI in its own pseudo-terminal (PTY), keeps the office state in one SQLite database, and serves clients over a loopback WebSocket. It also takes the status reports of the CLI hooks on one loopback HTTP route. It runs while the user is logged in, whether or not a window is open.
- `office-harness` is the desktop app, built with Tauri v2. Its Rust core is the only process that talks to the server. Its webview (Svelte 5) shows the office and the live terminals.

Each program is a **modular monolith**: one Cargo workspace of small Rust crates, split by business module first and by Clean Architecture layer inside each module. The pattern follows one rule: modules never depend on one another, and the host app is the only place that wires them together.

```mermaid
flowchart LR
    subgraph desktop["office-harness (desktop app)"]
        ui["webview<br/>Svelte 5 + xterm.js"]
        core["Tauri Rust core<br/>holds the token, owns the socket"]
        ui <-->|"Tauri commands and channels<br/>(no token)"| core
    end
    subgraph server["office-harnessd (background server)"]
        host["host app<br/>auth gate, request gateways, bridges"]
        mods["modules<br/>access · agent · terminal · audit · hierarchy<br/>notification · schedule · secret · template · board · memory"]
        host --> mods
    end
    core <-->|"WebSocket on 127.0.0.1<br/>HMAC challenge-response"| host
    mods --> db[("SQLite<br/>office.db")]
    mods --> pty["PTY per agent"]
    pty --> cli["agent CLIs<br/>claude · codex · gemini · opencode · pi"]
    cli -.->|"status hook report<br/>POST 127.0.0.1, per-session secret<br/>(claude and codex)"| host
    login["OS login item<br/>systemd user / LaunchAgent / HKCU Run"] -->|starts| server
```

**Decided** (2026-11-15):

- the stack: a Rust server, Tauri v2, xterm.js, SQLite, and a loopback WebSocket with a token;
- Svelte with TypeScript for the webview;
- the license, AGPL-3.0-or-later.

Every other decision in this document was made while the product was built, and the code holds it.

## Architectural Style

**Modular monolith with Clean Architecture in each module.**

| Property        | Decision                                                                                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Deployment      | Two binaries: `office-harnessd` and the Tauri app. The installer bundles the server as a Tauri sidecar. The server registers itself as a per-user login item. |
| Process model   | The server is one process with one Tokio runtime. It runs each agent CLI as a child process in its own PTY.                                                   |
| Database        | One SQLite file. Each module owns the tables that carry its prefix, and each module runs its own migrations.                                                  |
| Composition     | Constructor injection at one composition root per program.                                                                                                    |
| Module boundary | The Cargo dependency graph enforces it, not a runtime registry.                                                                                               |
| Clients         | The only client is the desktop app. A later client (R5 remote machines, parked as change 0006) would use the same protocol and the same token proof.          |

## Module Pattern

Each business module is a set of separate Cargo crates, one for each Clean Architecture layer. All eleven modules have all four layers.

| Layer            | Crate name                | Contents                                                                                                                                                                                                                                              |
| ---------------- | ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `domain`         | `<module>-domain`         | `entities/`, `value_objects/`, `enums/`, `events/`, `services/`, `errors/`, and invariants. No I/O. A module has the folders that it needs.                                                                                                           |
| `application`    | `<module>-application`    | `common/` (ports in `interfaces/`, `models/`, `errors/`), `commands/<use_case>/`, and `queries/<use_case>/`. A module with no commands or no queries has no such folder, and `schedule`, `template`, and `board` keep their use cases in `services/`. |
| `infrastructure` | `<module>-infrastructure` | `persistence/` (`repositories/`, `migrations/`) and outbound adapters (PTY host, CLI adapters, git, file stores, the secret vault).                                                                                                                   |
| `presentation`   | `<module>-presentation`   | `handlers/` (the protocol messages that the module answers), `contracts/` (request, response, and event bodies), `mappings/`, and the request prefixes that the module owns.                                                                          |

Package names use the form `<module>-<layer>`. The Rust import path is `<module>_<layer>`. For example, the package `agent-domain` is imported as `agent_domain`.

Presentation here means the protocol surface, not a screen. A module's `presentation` crate declares which protocol messages it answers. The host app owns the socket and sends each message to the module that owns its prefix.

### Modules

Boundaries follow the spec entities. A new module is added when a change needs a new boundary.

| Module                   | Owns                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Request prefixes                                                                                                     | Change                                                     |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `access`                 | The office token, the challenge and proofs, token regeneration, and the owner-only file rules                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `token.`                                                                                                             | 0001                                                       |
| `agent`                  | Agents, projects, office additions, sessions, the status state machine, settings, the CLI adapters (`claude`, `codex`, `gemini`, `opencode`, `pi`, generic), own git worktrees and their dependency links, the read-only file view, and finished temps; a temp mark and a finished temp also keep the creator label (the name that a schedule had when its run made the temp; migration 0011), and `TempNamer` makes the name of a scheduled temp; an archived agent keeps its row with an archive mark (`archived_at`, `archived_by`, `archive_set_id`; migration 0015), and `agent.list` answers the active agents only while `agent.list_archived` answers the archived ones (0044)                                                                                                                                                                                                                                                                                                     | `agent.`, `project.`, `session.`, `settings.`, `temp.`, `resume.`, `sweep.`                                          | 0001, 0010, 0011, 0016, 0018, 0019, 0020, 0021, 0024, 0044 |
| `terminal`               | PTY processes, the server-side screen emulator, the capped output store, terminal-query answers, attach, input, resize, and the process inspection that the sweep reads                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `terminal.`                                                                                                          | 0001, 0017                                                 |
| `audit`                  | Action record entries: actor, target, action, time, and result; the delete of a board card by an agent is one kind of entry (`board_card_delete`, the card's title in the detail), and so is each schedule change by an agent (`schedule_change`, the schedule, the kind, and the fields in the detail, 0035), and so are the archive and the restore of an agent (`archive` and `restore`, one entry for each agent of the set, 0044)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `agent.actions` (one request)                                                                                        | 0001, 0007, 0030, 0044                                     |
| `hierarchy`              | Roles, teams, the parent tree, directives, upward reports, subtree reads, the hold switch, and the rate limits (the limit of board changes by one agent, `limit_board_changes_per_agent`, counts each change that the office keeps and gives its slot back when a request keeps nothing), and the archive and the restore of an agent with its team (0044)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | `team.`, `hierarchy.`, `hold.`, `directive.`, `report.` (and the agent-side `lead` and `subtree` calls)              | 0002, 0007, 0012, 0014, 0015, 0030, 0044                   |
| `notification`           | Notifications, their read state, and the Needs-you queue                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `notification.`, `needs_you.`                                                                                        | 0003, 0008                                                 |
| `schedule`               | The person's schedules, and the schedules of CEO and team lead agents (0035): repeat and due-time rules, next due times, run history, and the schedule cap. A schedule has a target kind: an existing agent, or a new temp (0034) with a template (the parent team lead, the CLI command, the working folder, and the own worktree choice) and the last temp that a run made. A run keeps the temp it made in its history row. Its migration 0003 rebuilds the schedule table for the kind, and the off reason `parent_removed` is new. Each schedule also has a maker, a last changer, and a version (0035): the person, an agent by its id with the name it had, or the office; the version rises with each kept change and never with a run. Migration 0004 adds these fields and a list of changes (old rows read as made by the person, version 1), and migration 0005 adds the off reason of the person's own switch-off; migration 0008 adds the off reason `agent_archived` (0044) | `schedule.`                                                                                                          | 0025, 0044                                                 |
| `secret`                 | Sealed secret values and their grants to agents; the store key lives in the OS keyring, with a key file as the fallback                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `secret.`                                                                                                            | 0026                                                       |
| `template`               | Saved agent and team definitions                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `template.`                                                                                                          | 0009                                                       |
| `board`                  | The office's task board: cards with a title, a note, one of four statuses, a project and an assignee (ids that the host checks), who changed the card last, their order, version, and revision, the card cap, and the one lock that makes each change run alone. It never names the agent or project module: the host tells it which agents and projects exist, and clears the links to one that is gone. A CEO or team lead agent reaches it through the agent connection; the host checks the role, the hold, and the limit of board changes first.                                                                                                                                                                                                                                                                                                                                                                                                                                      | `board.` (`list`, `get`, `create`, `update`, `move`, `delete`; events `board.card_changed` and `board.card_deleted`) | 0027, 0028, 0029, 0030                                     |
| `memory`                 | The notes of a project or a team (0100): their rules, versions, and proposals, which scopes an agent may read and write, the match rule of a search, the links between entries (0119), the search by meaning (0120), the caps, and the one lock that makes each change run alone. It knows a project, a team, and an agent only by their ids; the host reads the place of an agent from the tree and tells it.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `memory.`                                                                                                            | 0100                                                       |
| `backup`                 | The office export and import (0061): the file format and its codec, the placeholder and structural checks, the export and import services, and the short-lived slots that hold a prepared export, an upload, and a preview                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| (host) `office-harnessd` | The server process itself: the restart request that lets a new server take the place of the running one                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `server.`                                                                                                            | 0001                                                       |
| (later) `machine`        | Machines that join the office from another computer                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |                                                                                                                      | parked, 0006                                               |
| (later) `meeting`        | Meetings with chosen agents and presets                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |                                                                                                                      | parked, 0004                                               |

The office building (0005, redrawn by 0032) is part of the webview shell (`shell/building/`) and reads the same entities. It needs no server module of its own.

**Cross-module needs, resolved without a module dependency:**

- **`agent` needs a running terminal.** `agent-application` declares a `TerminalHost` port (spawn, stop, and subscribe to exit and output activity). The host app implements it in `bridges/terminal_host.rs` by calling `terminal-application`. `agent` never names a `terminal` type.
- **`agent` drives its status from terminal activity.** `terminal-application` emits plain events (first output, quiet period, exit code). The bridge turns them into `agent` status commands. For `claude` and `codex` agents, the status hook reports drive the status instead (see Status Hook Route).
- **Every module writes the action record.** Each writing module declares an `ActionRecorder` port in its own `application` crate. The host app implements it with `audit-application` (`bridges/action_recorder.rs`).
- **Notifications and the Needs-you queue.** Modules that raise events declare their own ports. The bridges `notification_bridge.rs` and `needs_you_bridge.rs` turn the events into `notification` commands.
- **Directives, holds, schedules, secrets, and temps cross modules the same way.** Each has bridges in the host app (`directive_bridges.rs`, `hold_bridges.rs`, `schedule_bridge.rs`, `secret_bridges.rs`, `temp_ender.rs`, `temp_run_job.rs`), and no module names another module's type.
- **A schedule can make a temp (0034).** For a new-temp schedule, `bridges/temp_run_job.rs` (the new-temp run of `ScheduleBridge`, `run_new_temp`) runs each due run. It skips the run when the last temp has not ended, refuses it under a hold (checked at the start and again right before the create), fails it for a missing parent or folder, and then sends `agent.create` as a member temp under the parent's team through the same gateway code as the person's create (worktree, temp cap, placement, start). The create enters the actor scope as the schedule with its name as the label, so the temp mark and the finished temp keep the creator label. The objective goes through the schedule's directive queue, so the run settles `waiting`, then `submitted`, `unsubmitted`, or `withdrawn`. The run's temp is written to the run and to the schedule (`record_run_temp`, then the last temp). A CLI that fails to start fails the run with the reason, and the temp watcher ends the temp. The end of such a temp changes nothing in the schedule; only a parent that is gone switches it off, in `forget_removed_targets` with the off reason `parent_removed`.
- **An agent can use the memory (0100).** `server/agent_call.rs` sends each `memory.` request to `server/agent_memory.rs`. `bridges/memory_reach.rs` reads one snapshot of the tree and tells the module the place of the caller; the module turns it into the scopes that the caller reads and the rule for each write, so no field of a request takes part. The route asks the hold and, for a write, takes a slot of `limit_memory_writes_per_agent`, which it gives back when nothing was kept. A write runs under the gate of the secrets (`BriefingTextGate`), which comes before the lock of the memory (`MemoryLock`); under that lock runs only the store. `bridges/memory_refusals.rs` caps the recorded refusals of one agent at 20 in 60 seconds. A search that no entry matches with every word answers with the nearest entries and says so (0119). `bridges/memory_reminder.rs` reads the action record, not a counter in memory, to tell an agent in the answer to its `done` report that it kept nothing since the last one; a failure of that read costs only the line.
- **The person reads the memory (0101).** `server/memory_requests.rs` answers `memory.scopes`, `memory.list`, `memory.entry`, and `memory.seen`; an agent connection never comes there. A list and an entry come in pages of at most 512 KiB, each with the `revision` of the scope, so that a window starts again when the memory changed between two pages. Each write of an agent takes a number that only grows, and `memory_scopes` keeps the newest one that the person has seen; the difference is what the tree shows as new or changed. After a change, `bridges/memory_news.rs` reads the numbers and sends `memory.changed` to every window, when the lock of the memory is free. The changes and decisions of the person (`memory.save`, `memory.pin`, `memory.decide`, and the others of the contract) each name the version that the window shows; the check and every step run under `MemoryLock` in one transaction, under no hold and no rate limit, and the action record names the person as actor. An undo of one agent lists first what it does (`UndoPlan` in the domain); the confirm names that list by its digest, and another list by then changes nothing. An export gives the files as text without any secret, and the desktop core writes them.
- **The window reads the memory of the whole office (0119).** `memory.graph` gives every active and every proposed entry of each project and each team that is not archived, without its text, and `memory.graph.search` the ids of those that match. No link is stored: `OfficeView` reads the rows of one moment under `MemoryLock`, replaces the secret values, and finds the `[[title]]` links and their targets with `counted_links` and `LinkTargets` of the domain. The host tells it which team belongs to which project (`MemoryReach::office`). The revision of the answer covers the revision and the seen mark of each scope and its place in the tree. `memory.entry` gives the links of one entry and what links to it by the same rules.
- **The office looks after the memory (0101).** `server/memory_check_run.rs` checks each memory once a day and keeps what it finds in `memory_flags`; it asks the file system only whether a source inside the project folder exists. A review (`bridges/memory_reviews.rs`) is open in memory only, behind `MemoryLock`, so each write of the reviewer sees it. Its request is an entry of the queue of the agent, or the directive of a schedule run. A weekly review is a schedule with `reviewed_scope`; the module `schedule` knows the memory only through the port `ReviewedMemories`.
- **A search can go by meaning (0120).** It is off until the person switches it on. `ReadEntries` searches by words first and then asks the port `MeaningSearch` how near the entries are, so a second way to rank changes no request. `model_program` in the infrastructure of `memory` is the one HTTP client of the server: each request looks the host up, checks every address (this computer or a private network, else nothing is sent), and connects only to an address that it checked, without a proxy, TLS, or a redirect. `server/meaning_run.rs` prepares the entries in the background and keeps no list of what waits: each round compares the hash of each text with the kept one. `memory_vectors` holds one row for an entry, and a trigger removes it in the step that changes the words or the state of the entry. Each change of the setting moves a generation, which ends running requests and makes late answers useless. A query that needs longer than 0.7 seconds goes on without its search, because a dropped request would stop the program from loading its model.
- **An agent can use schedules (0035).** `server/agent_call.rs` sends `schedule.list`, `schedule.save`, `schedule.switch`, and `schedule.delete` to `server/agent_schedules.rs`, written like the board route (`agent_board.rs`); `schedule.run_now` and any other `schedule.` type stay refused and recorded. The route reads the agent's role from a fresh tree snapshot (a member or an agent with no role is refused), then the setting `agents_manage_schedules` (read on each request, so a switch-off takes effect at once), then the hold and the rate limit. A change takes a slot of the window `limit_schedule_changes_per_agent`, and the slot is given back when nothing was kept; a read takes none. The office refuses an `actor` field in the request. The change goes to the same `ScheduleGateway` code as the person's, with a `Requester` (the person, or the agent by id and name) and a check of the reach.
- **Reach rule (0035).** `server/schedule_reach.rs` is a pure function over the tree snapshot, because the schedule module cannot see the tree. A subtree schedule has a target that is a descendant of the agent (or a new-temp parent that is the agent or a descendant), and a maker that is the person, the agent, or a descendant. The checks use agent ids; a name never decides ownership. The schedule module takes the verdict through a port (`ScheduleReach`) and the cap per agent through `AgentCapSource` (`limit_schedules_per_agent`, counted under the same write lock as the schedule cap).
- **Switch rules and versions (0035).** The schedule service refuses an agent change that names an older version than the stored one, or a deleted schedule, with a conflict. An agent switches on only an agent-made subtree schedule that is not office-off, never a schedule of the person, and it does not delete an office-off schedule. An agent edit of the target, the text, or the new-temp template of a schedule of the person that is on switches it off with the off reason `changed_by_agent`. The person's window sends the version it showed; an absent version from the person is accepted.
- **Maker recheck at each run (0035).** `bridges/schedule_maker.rs` judges an agent-made schedule before each run in `schedule_run_job.rs` and `temp_run_job.rs`: the maker exists and is a CEO or team lead, the agent switch is on, and the target or the new-temp parent is still in the maker's subtree. A hold on the maker gives a `refused` run with the hold as reason; any other failure makes no run, switches the schedule off with the off reason `maker_gone`, `maker_role`, `out_of_subtree`, or `agent_switch_off`, and notifies once. A directive of such a schedule that still waits in a queue is withdrawn and never typed. A schedule of the person is never judged by a maker.
- **The folder of a project (0097).** `commands/set_project_folder` of the `agent` module changes the folder in one transaction that first writes the old folder into the sessions of the affected agents that stored none, so no old session looks like one of the new folder. A running agent keeps the folder of its session for the file view and the editor. `is_moved_session` in `continuation.rs` tells a wake that the last session belongs to another folder, and that wake starts a new session.
- **A change of place (0040).** The move and lead change requests (`agent.move`, `team.move`, `team.change_lead`) and `team.delete` go through `handlers/place_change_requests.rs` of `hierarchy-presentation`. The renames stay with their owners: `team.rename` in `hierarchy_handlers.rs`, and `project.rename` and the agent name in the `agent` module. The domain service `services/place_change.rs` checks the new place and computes the holds that each moved agent keeps, so no agent loses a hold. `bridges/place_change_bridges.rs` answers its ports from the `agent` and `audit` modules: which agents are temps, whether a project exists, and the `place_change` entries of the action record. A change of place writes rows only; it never starts, stops, or types into an agent.
- **An archive and a restore (0044).** The `agent.archive` and `agent.restore` requests go through `handlers/archive_requests.rs` of `hierarchy-presentation`, and `agent.delete` stays in the agent module with a stricter rule. The domain service `services/archive.rs` computes the archive set (the agent and its active descendants that are not temps, the temps below them, and the teams of the leads in it) and the holds that each archived agent keeps, so no archive drops a hold. `services/restore.rs` computes each restored agent's place: its last place where that is still valid, else an agent without a role. `ArchiveService` in `hierarchy-application` compares the set with the one that the window named and answers `conflict` with the current set when they differ. It stops every running agent of the set and every temp below it through the stop of the `agent` module (the ports in `archive_ports.rs`, answered by `bridges/archive_bridges.rs`), and writes nothing when a stop fails. Then it writes the archive marks and the kept holds in one transaction, and one `archive` entry per agent. A team has no mark of its own: it is archived while its lead is archived, so the tree read leaves it out and a separate read returns it. `RestoreService` clears the marks and writes the places in one transaction and one `restore` entry per agent. It starts, stops, and wakes no agent. Both services share the `ArchivingList`: from the confirm to the write, the agents of the set count as archived, so the agent connection refuses every request by or on them (`server/archive_guard.rs`). The last place is the place columns of the row, which the archive leaves as they were; the hierarchy tree read leaves out archived rows, and a separate read (`read_archived`) returns them with their last place. The agent module's `agent.list` filters archived agents out, and `agent.list_archived` lists them with `archive: { at, by, set_id, last_place }`. The events `agent.archived` and `agent.restored` move agents between the two lists in every window, and `hierarchy.changed` carries the causes `agent.archived` and `agent.restored`. A permanent delete takes an archived agent with its archived team; an active agent that is not a temp gets `not_archived`.
- **Archived agents on the agent connection (0044).** `server/archive_guard.rs` answers whether an agent is archived or in an archive that runs. `agent_call.rs` refuses a request in the name of such an agent, and a secret read included, and refuses an action on one with the reason `archived` where 0002/FR-008 would allow it on an active agent and the subtree reason otherwise, and records each refusal. The lists, the state answers, and the tree answers that an agent gets leave archived agents and teams out. `agent.archive`, `agent.restore`, and `agent.delete` are not in `ALLOWED_REQUESTS`. The start, wake, continue, new task, task directive, resume, and terminal input paths refuse an archived agent in their own handlers, and a bulk resume skips it.
- **What an archive switches off (0044).** `bridges/schedule_bridge.rs` switches off, with the off reason `agent_archived`, each schedule that targets an archived agent, each new-temp schedule whose parent it is, and each schedule that it made; the schedule service refuses a save or a switch-on that names an archived target or parent. A restore does not switch them on. `bridges/needs_you_bridge.rs` removes the Needs you items of the set, and the directive queue withdraws and records what waits for it.
- **Kill switch sweep (0035).** When the setting goes off, `bridges/schedule_agent_changes.rs` switches off every agent-made schedule that is on with `agent_switch_off`, one notification each, and leaves the schedules of the person as they are. When it goes on again nothing is switched on. The scan for a lost maker (`forget_removed_targets`) also runs after a role change, a tree move, and a delete in `hierarchy_requests.rs`, and the run recheck is the backstop.
- **Record and notice for agent changes (0035).** Each kept change by an agent adds one action record entry with `ActionKind::ScheduleChange` (the agent as actor, the schedule, the kind, and the field names) and one notification that names the agent, the schedule, and the change, with no Needs you item (`bridges/schedule_agent_changes.rs`). A refusal is recorded through `journal_refusal` and adds no notification.
- **Wire fields and settings (0035).** A schedule on the wire has `maker`, `last_changer`, and `version`; its history lists the changes (who, kind, fields, time). A save by an existing schedule sends `expected_version`. The settings are `agents_manage_schedules` (`on` or `off`, default on), `limit_schedule_changes_per_agent` (default 10 per rolling 60 seconds), and `limit_schedules_per_agent` (default 10, range 1 to 50); the rate window is `LimitKind::ScheduleChange` in `hierarchy_domain`.
- **An agent can edit definitions (0037).** `server/agent_call.rs` sends `agent.update` to `server/agent_definitions.rs`; the type is not in `ALLOWED_REQUESTS`. The route checks, in order, the setting `agents_edit_definitions` (`on` or `off`, default on, read on each request), an `actor` field, the role from a fresh tree snapshot (CEO or team lead only), the subtree (an agent never edits itself), the secret-holder rule (a request that names `command`, `working_folder`, or `project_id` of an agent with a secret grant or an additions environment variable is refused as `invalid` with the rule `secret_holder`; a rename passes), then the holds and a slot of the window of creates (`HoldService::reserve_definition_change`, given back when nothing was kept). A passing request runs through `AgentGateway::handle_as`, the same path as the person's, so the record entry names the agent and every window gets `agent.definition.changed`. Each kept change adds one notification, `definition_changed`, that names the agent, the target, and the fields, never a command, and no Needs you item. A refusal is recorded through `journal_refusal`.
- **An office export and import (0061, ADR 0001).** Each of `agent`, `hierarchy`, `template`, `schedule`, `board`, and `memory` has a `backup_store.rs` in its infrastructure crate with `read(&Connection)`, `write(&Transaction, ...)`, and (`memory` excepted, whose entries exist only with a project or a team) `kinds_present(&Connection)` over row structs that the module owns, so no store names a `backup` type. The host maps those rows to the `backup-domain` records in `bridges/backup_mapping/` (one file per module) and runs the office rules in `bridges/backup_rules/`. `bridges/office_backup_bridge.rs` takes the connection lock once: an export reads every store at one moment, and an import checks that the office is empty and writes every store, the action record entries, and the imported holds in one transaction, so a failure or a crash leaves the office as it was. After the commit, outside the lock, it reloads the holds, applies the idle-sleep setting, and publishes the change events and one `office.replaced`.
- **The CLI adapters are `agent` infrastructure.** They build command lines and read a CLI's session list without writing anything (0001/FR-021). They know CLIs, not terminals.

## Directory and Crate Structure

```text
office-harness/
├── Cargo.toml                                  # workspace root
├── package.json, bun.lock                      # JavaScript workspace (desktop webview)
├── docs/                                       # PRD.md, ARCHITECTURE.md, mvp-readiness.md, design/
├── justfile                                    # one entry point for the project commands
├── scripts/                                    # check-boundaries.sh, lint-rust.sh
├── specs/                                      # living specs, one folder for each capability
│   └── changes/                                # change specs: draft and approved, archive/, parked/
└── src/
    ├── kernel/                                 # shared kernel (see Kernel)
    ├── modules/
    │   ├── agent/                              # largest module, shown as the example
    │   │   ├── domain/src/
    │   │   │   ├── entities/                   # agent.rs, project.rs, session.rs, machine.rs, finished_temp.rs
    │   │   │   ├── value_objects/
    │   │   │   ├── enums/                      # agent_status.rs
    │   │   │   ├── services/                   # status_machine.rs
    │   │   │   └── errors/
    │   │   ├── application/src/
    │   │   │   ├── common/interfaces/          # ports: repositories, terminal_host.rs, cli_adapter.rs, action_recorder.rs, clock.rs
    │   │   │   ├── commands/                   # create_agent/, start_agent/, stop_agent/, sleep_agent/, resume_agent/, ...
    │   │   │   └── queries/
    │   │   ├── infrastructure/src/
    │   │   │   ├── persistence/                # repositories/, migrations/
    │   │   │   └── services/                   # cli_adapters/, login_environment.rs, git_worktrees.rs, local_file_view.rs, status_command.rs, ...
    │   │   └── presentation/src/
    │   │       ├── handlers/
    │   │       ├── contracts/                  # requests/, responses/, events/
    │   │       └── mappings/
    │   ├── terminal/                           # same shape; infrastructure/services/pty_host.rs, screen_emulator.rs, output_store.rs
    │   ├── access/  audit/  hierarchy/  notification/  schedule/  secret/  template/  board/  memory/  backup/
    │   └── ...                                 # each has domain, application, infrastructure, presentation
    │
    ├── shared/                                 # technical crates only (see Shared Technical Crates)
    │   ├── wire/                               # envelope, frame codec, HMAC proof, protocol constants
    │   ├── private-fs/                         # owner-only files and folders on Unix and Windows
    │   ├── console-control/                    # Windows console control for stopping a child
    │   └── app-image/                          # the environment without the variables of an AppImage
    │
    └── apps/
        ├── office-harnessd/                    # the background server
        │   └── src/
        │       ├── main.rs                     # composition root, thin
        │       ├── config/                     # data folder and flags
        │       ├── bootstrap/                  # single-instance lock, migrations, interrupted marking, services, log
        │       ├── server/                     # axum router, upgrade checks, auth gate, request gateways, event hub, hook route
        │       ├── bridges/                    # cross-module port adapters
        │       ├── sweep/                      # the leftover-process sweep after an unclean stop (0017)
        │       └── cli/                        # register, unregister, status, agent calls
        └── desktop/                            # the Tauri app
            ├── src-tauri/src/                  # Rust core: connection.rs, connection/, server_process.rs, commands.rs, channels.rs
            └── src/                            # Svelte 5 webview (see Frontend Folder Structure)
```

**Rust to Clean Architecture mapping.**

| Clean Architecture                                                | This project                                                                                                                      |
| ----------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Solution                                                          | Cargo workspace (`Cargo.toml` at the root)                                                                                        |
| Projects `X.Domain`, `X.Application`, `X.Infrastructure`, `X.Api` | Crates `<module>-domain`, `-application`, `-infrastructure`, `-presentation`, and the host `office-harnessd`                      |
| `Common/Interfaces` (ports)                                       | `common/interfaces/` in the application crate                                                                                     |
| `Commands/<UseCase>` with command, handler, and validator         | `commands/<use_case>/` with a handler and its tests. A use case with input rules may add a validator (`spawn_terminal/` has one). |
| Controllers                                                       | `handlers/` in the presentation crate, plus the request gateways in `office-harnessd/src/server/`                                 |
| `Program.cs`                                                      | `main.rs`, `config/`, `bootstrap/`                                                                                                |

## File Organization Inside a Crate

- **Group by kind inside a layer crate, with one folder per use case in `application`.** There is no `features/` level, because the module is already the feature boundary.
- **A file is named after its main type** in snake_case: `create_agent_handler.rs` holds `CreateAgentHandler` and the request and result types of that use case.
- **Input rules** live in a validator where a use case has one, and otherwise in the handler or in the value objects. A validation error names the field (the spec's edge cases).
- **Each folder's `mod.rs` is its public face.** It re-exports the folder's types, so consumers import from the folder.
- **Tests:**
  - Unit tests sit beside the code in `<name>.tests.rs`, attached with `#[cfg(test)] #[path = "..."] mod tests;`.
  - Integration tests go in each crate's `tests/` folder.

## Workspace Configuration

The root `Cargo.toml` picks up module crates by pattern, so adding a module needs no workspace edit:

```toml
[workspace]
resolver = "3"
members = [
    "src/kernel",
    "src/shared/*",
    "src/modules/*/domain",
    "src/modules/*/application",
    "src/modules/*/infrastructure",
    "src/modules/*/presentation",
    "src/apps/office-harnessd",
    "src/apps/desktop/src-tauri",
]
default-members = ["src/apps/office-harnessd"]

[workspace.package]
edition = "2024"
license = "AGPL-3.0-or-later"
publish = false
```

- **Glob members:** Cargo rejects a glob that matches no folder. A glob stays out of the file until its first crate exists.
- **Tests:** CI and every local check use `cargo test --workspace`. A plain `cargo test` only covers the default member.
- **Versions:** third-party versions are fixed in `[workspace.dependencies]`, most of them with an exact `=` pin. A comment names the change that needed each one.
- **Third-party licenses:** `THIRD_PARTY_LICENSES` lists the license of every crate and JavaScript package that the installers ship, with their license texts, and every installer includes it. After a dependency change, run `bun scripts/third-party-licenses.ts` from the repository root to write it again.
- **Workspace lints:** `unsafe_code = "forbid"`. Three crates lower it to `deny` and allow `unsafe` in marked blocks, because they call Windows or system APIs: `private-fs`, `console-control`, and `terminal-infrastructure`. On top of that, clippy pedantic, plus deny for `unwrap_used`, `expect_used`, and `todo`. `scripts/lint-rust.sh` runs the format check and clippy with the pinned toolchain.

## Dependency Rules

**Cardinal rule: business modules never depend on one another.** No crate of one module appears in another module's manifest.

Within a module the order is strict:

```mermaid
flowchart LR
    presentation --> application
    infrastructure --> application
    application --> domain
    domain --> kernel
```

| Crate                     | May depend on                                                                                                                                        | Must never depend on                                                                                                |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `kernel`                  | `serde`, `uuid`, `thiserror`                                                                                                                         | Any module, any app, `tokio`, `axum`, `rusqlite`                                                                    |
| `<module>-domain`         | `kernel`, `serde`, `serde_json`, `thiserror`, `uuid`, `jiff`, `hex`, `zeroize`, `icu_normalizer` (pure value helpers)                                | Its own outer layers, I/O crates, any other module                                                                  |
| `<module>-application`    | Its own `domain`, `kernel`, `thiserror`, `jiff`, `sha2`, `zeroize`                                                                                   | Its own `infrastructure` and `presentation`, `axum`, `rusqlite`, `portable-pty`, `vt100`, `tokio`, any other module |
| `<module>-infrastructure` | Its own `application` and `domain`, `kernel`, `rusqlite`, `portable-pty`, `vt100`, `tokio`, `sysinfo`, `keyring-core` and its stores, `chacha20poly1305`, and `shared/*` | Its own `presentation`, `axum`, any other module                                                                    |
| `<module>-presentation`   | Its own `application` and `domain`, `kernel`, `serde`, `serde_json`, `uuid`, `jiff`, `base64`, `shared/wire`                                         | Its own `infrastructure`, `rusqlite`, `portable-pty`, any other module                                              |
| `shared/*`                | Third-party technical crates                                                                                                                         | `kernel`, any module, any app                                                                                       |
| `office-harnessd`         | Every module's `presentation`, `infrastructure`, and `application` (for port types while wiring), `kernel`, `shared/*`, `axum`, and `tokio`          | Nothing; it is the outermost crate                                                                                  |
| `desktop` (`src-tauri`)   | `shared/wire`, `tauri` and its plugins, `tokio`                                                                                                      | Every module crate, `rusqlite`, `portable-pty`                                                                      |

The desktop app knows only the wire protocol. It never links server code, so a later remote client (R5) has the same view of the server.

## Kernel

`src/kernel` follows the Shared Kernel pattern: a small subset of the model that several modules agree to share. It holds `AgentId`, `ProjectId`, `ScheduleId`, `Actor` (the user, or an agent), `Timestamp`, `VisibleText`, and `TextRedactor`. A type moves in only when a second module needs it.

**Admission rule.** A type enters only when all three hold:

1. At least two modules need it.
2. It is a domain concept, not a helper.
3. It changes rarely.

**Excluded outright:** helper modules (`utils`, `common`, `helpers`), ports, business rules, framework types, and catch-all error enums.

## Shared Technical Crates

`src/shared/` holds technical capabilities. It is not a layer and not a module. A crate enters only when all of these hold:

1. At least two crates need it.
2. It holds no business vocabulary.
3. It depends on no module and no app.

| Crate             | Why it is shared                                                                                                                                                                                                                                  | Users                                                                           |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `wire`            | The request, response, and event envelope, the binary terminal frame codec, the HMAC challenge-response proof, the protocol version, and the paths and limits of the socket and the hook route. Both ends of the socket must agree byte for byte. | `office-harnessd`, module `presentation` crates, `desktop`                      |
| `private-fs`      | Creates files and folders that only the owner can read: mode `0600`/`0700` on Unix, and a protected access list on Windows (0001/FR-009)                                                                                                          | `access-infrastructure`, `terminal-infrastructure`, `office-harnessd` bootstrap |
| `console-control` | The Windows console calls: turns Ctrl+C back on for the server so that a stop can reach its children, and the raw input mode of the terminal test fixture. Both are no-ops on other systems.                                                      | `office-harnessd`, `terminal-infrastructure`                                    |
| `app-image`       | Tells which variables, and which paths in a list, an AppImage set for its own libraries, so that a program of the system starts without them.                                                                                                     | `agent-infrastructure`, `desktop`                                               |

Message bodies (`contracts/`) stay in each module's `presentation` crate. For the webview, the desktop core generates the TypeScript types of its own error and connection-state types with `ts-rs` into `src/apps/desktop/src/core/api/generated/`. The request and response bodies of the modules reach the webview as typed wrappers in each webview module's `services/`, not as generated types.

## Composition Root and Request Flow

`src/apps/office-harnessd/src/main.rs` is the only place that selects concrete implementations. It stays thin. It first checks for the two small command paths (the agent call used by the CLI helper, and `register`, `unregister`, and `status`), then loads the configuration, opens the log, builds the services, and serves. In outline:

```rust
async fn run() -> Result<(), StartupError> {
    bootstrap::enable_os_keyring();
    let config = Config::load(env::args_os().skip(1))?;
    let log = bootstrap::open_log(&config)?;
    start_and_wait(&config, &log).await
}
```

**Startup order:**

1. Load the configuration and the data folder.
2. Take the single-instance lock. A second server exits with a clear message.
3. Upgrade the database (`upgrade_office`, 0122): compare every ledger with the scripts of this version, and refuse a newer one before any write. When an existing office is behind, save a copy in `private/upgrade-copies` and check it. Then run the missing scripts of all modules in one transaction. A failed copy ends the server with the exit code 76 and a failed change with 77, and both leave the database as it was. The systemd rule does not start the server again after these codes.
4. Mark the agents of an unclean stop as `interrupted` (0001/FR-004).
5. Build the infrastructure adapters, the office token, and the terminal runtime.
6. Build the use-case services with the ports injected (the bridges included).
7. Write `server.json`.
8. Bind `127.0.0.1` on a free port and serve.

The leftover-process sweep (0017) runs after the services exist. Requests that start a session wait on its gate until the sweep ends.

### Authentication context

The full rules are in [the client protocol](../specs/changes/archive/0001-office-server-and-terminal/contracts/client-protocol.md#authentication-fr-007-fr-010).

- **Before any module code runs,** the server's `server/` layer:
  - refuses non-loopback peers;
  - refuses an upgrade with a wrong `Host` or with any `Origin`;
  - runs the mutual HMAC challenge-response through `access-application`.
- **On success,** it attaches an `Actor::User` to the connection. Module handlers read the `Actor`; they never see the token.
- **The token never crosses the socket and never enters the webview.** The desktop app's Rust core reads it from the owner-only data folder and proves knowledge of it.
- **What the token protects against:** other OS users, and programs that do not run as the owner. It is not a sandbox against an agent CLI that runs as the same user (spec 0001 A7).

### Request routing

A connection reads each request and sends it by the prefix of its type. `terminal.` goes to the terminal gateway of the connection. Every other prefix goes to the gateway of the module that owns it (`AgentGateway`, `BoardGateway` (the agent connection reaches it only through `agent_board.rs`, after the role, hold, and limit checks), `HierarchyGateway`, `HoldGateway`, `NotificationGateway`, `ResumeGateway`, `ScheduleGateway` (the agent connection reaches it only through `agent_schedules.rs`, after the role, switch, hold, and limit checks), `SecretGateway`, `TempGateway`, `TemplateGateway`), and `token.` goes to `access`. The office export and import (0061) go to `OfficeBackupGateway` in `server/office_backup_requests.rs`, which takes only the prefixes `office.export.` and `office.import.`, so `office.actions` keeps its route to the hold gateway. The file moves in chunks of at most 256 KiB, because a frame is at most 1 MiB: the desktop core pulls the export chunks and writes the file, sends an import file as chunks, and pulls the preview and the result as pages that it joins before it parses them. The webview never holds a path or the file text, and it may not send the chunk and page requests itself. A prepared export, an upload, a preview, and a result each wait in a slot of `backup-application` for at most 10 minutes; a second prepare replaces the first, and a server stop drops them all. The agent connection offers none of these requests. The gateways live in `office-harnessd/src/server/*_requests.rs` and call the use cases of the module. An event reaches every connected client through the event hub (`server/event_hub.rs`).

### Request flow: start an agent

```mermaid
sequenceDiagram
    participant W as webview
    participant C as desktop core
    participant S as office-harnessd server/
    participant H as agent gateway and handler
    participant A as agent-application start_agent
    participant B as bridges::TerminalHost
    participant T as terminal-application
    participant P as PTY + CLI
    W->>C: invoke("agent_start", id)
    C->>S: {"type":"agent.start"} (authenticated socket)
    S->>H: route by prefix, with Actor
    H->>A: StartAgentCommand
    A->>A: resolve adapter, additions snapshot, new session
    A->>B: spawn(command line, env, folder)
    B->>T: SpawnTerminalCommand
    T->>P: spawn in PTY (login environment)
    P-->>T: output
    T-->>B: first-output event
    B-->>A: mark working
    A-->>S: agent.status event
    S-->>C: event
    C-->>W: channel message
```

### Terminal attach flow

1. The webview asks the core to attach, with its size.
2. The server sends one snapshot frame, built by `terminal-infrastructure` from the server-side emulator. The frame has the scrollback rows, then the screen, then the input modes.
3. Live output frames follow.
4. Keys go back as `terminal.input`.
5. The server answers the terminal's cursor-position and device-attribute queries itself, and the webview drops xterm.js's own automatic answers, so a CLI never gets two answers.

### Status Hook Route

For an agent whose CLI is `claude`, the status comes exactly from the hooks of the CLI, not from a guess on its output (0024).

1. When the server starts a `claude` session, `bridges/status_hook_files.rs` writes an office settings file for the session in the `hooks/` folder of the data folder, and the CLI starts with it. The file holds report-only hooks and the session secret. It never touches the CLI's own configuration (0001/FR-021).
2. A hook posts its event to `POST /v1/hook/{session}` on the loopback address (`server/router.rs`, `server/hook_requests.rs`). The route accepts a report only from the same machine, only with the secret of that session, at most 64 KB, and at most a fixed number of reports for each session in each second.
3. `bridges/hook_status_bridge.rs` and `bridges/hook_sessions.rs` turn a report into a status change, an open permission ask, or a compaction. A session without a report falls back to the estimate from terminal output.
4. When the session ends for any reason, the server revokes its secret and deletes its settings file. A stop revokes the secret, and the call credential of the agent, before it ends the CLI.

The route is the only HTTP route besides the health check and the WebSocket upgrade.

**`codex` (0057).** A `codex` session reaches the same route without a file. The rest of this section holds what differs.

1. **Per-run option.** `bridges/status_hook_options.rs` builds one `-c` value for the system (POSIX or Windows hook text). It holds seven status hooks and the trust hashes of exactly those hooks, computed with `sha2` and `serde_json`. The value holds no session data. `bridges/status_hook_launch.rs` (`StatusHookLaunch`) owns the lifecycle: the listener port, the secret store, and the setting. For a `codex` start it issues the secret, returns `OFFICE_HARNESS_HOOK_SECRET` and `OFFICE_HARNESS_HOOK_URL`, and writes nothing. The adapter (`cli_adapters/codex.rs`) scans the command first and refuses the option for own hook options, a start without an interactive screen, and `--`. The host adds the option last. If the secret cannot be made, it drops exactly the arguments that it added.
2. **Sender.** The hook runs `office-harnessd hook-report <Event>` through `OFFICE_HARNESS_CLI` (`cli/hook_report.rs`, dispatched in `main.rs` before any server start). It reads the secret and the address from the environment and sends one report to the route above. It reads no file, starts no process, and writes no file. It ends within 2 seconds, always with exit code 0 and no output, and it sends only to an address of the exact form `http://127.0.0.1:<port>/v1/hook/<session id>`. It reads one field of the payload, whether `agent_id` is set, so that a permission ask of a helper counts as the main conversation's ask.
3. **Gate.** `HookOptionsGate` (`agent/application`, `common/hook_options_gate.rs`) decides after the argument scan, in this order: the setting, the system rule (Windows while `WINDOWS_HOOKS_CHECKED` is false; a PowerShell login shell on Linux or macOS), the one-time mark of an agent, then one check within 5 seconds: the version must be from `0.166.0` to `CHECKED_UP_TO`, and `codex features list -c <value>` must end with exit code 0. The check runs before the start takes its turn in the status order, as a thread scope next to the sign-in and version checks of `SessionLauncher::check_starts_ahead`, so no start work runs under that order. The verdict is cached for the life of the server, per program as written and version. A refusal gives the reason that the details show, and the session runs estimated as before.
4. **Early-exit retry.** A run with the option that ends with a non-zero exit code within `RETRY_WINDOW` (5 seconds after its spawn, measured at the time the exit was sent) and with no report, no person input, and no stop is a retry candidate (`bridges/options_retry.rs`). The status bridge ends its session row, keeps the agent's status with no frame, and writes one `PendingRetry` for the agent into `bridges/pending_retries.rs`. A task (`server/options_retry_run.rs`) waits for the sweep and runs the office-only request `agent.retry_start`, which starts the session once more, as a new task or a continue of the same session, without the option. Exactly one of these takes the entry under the status order: that request, a person's start of the agent, a stop (`TerminalHost::take_pending_retry`), a server stop, or a delete. A task run is never a candidate: its directive goes back with the reason. The details show the reason that `codex` did not accept the options, and the verdict of the cache changes only when the run without options lives past `RETRY_WINDOW`. The same retry covers the briefing of every program that takes it as a setting: when the last screen of such a `codex` run names `developer_instructions`, the second start leaves out that key only, keeps the status option, and types the briefing (see [Briefing flow](#briefing-flow-0068-0106)).
5. **Work without a report.** A submit in an exact session with no open turn starts a one-second wait. When no report of that run arrives in that time, the session becomes estimated with the reason "work without a report" until the next report.

**Raising `CHECKED_UP_TO`.** The constant is in `hook_options_gate.rs` and is the highest release on which the check below passed. A release inside `0.166.0..CHECKED_UP_TO` that nobody checked is trusted; a release above it runs estimated until the constant moves. To move it:

1. Install the new release into a scratch npm prefix, not into the system.
2. Run `src/apps/office-harnessd/tests/hands_on_codex.rs` with `HANDS_ON_CODEX_PROGRAM` set to the program in that prefix. The test covers loading the options without a hook notice, the trust, the event timing, and the acceptance check. Run it in a `podman run --rm --network none --read-only` box, with a scratch `CODEX_HOME` and a stub model.
3. Read `codex --help`, `codex resume --help`, and `codex fork --help` of the new release. The argument scan of `cli_adapters/codex.rs` must know every option that takes a value, or it can read a value as a command word. A new release can add them: the releases up to 0.177.4 added `--env <ENV_ID>` and `--cloud`, which the scan had to learn before the constant moved.
4. On a pass, raise `CHECKED_UP_TO` in one commit and name the release and the evidence in the commit text.

**At each new `codex` release, check `-c`.** Since 0.175 the option is deprecated and takes only a fixed list of old keys. The office passes two of them: `hooks` (the status) and `developer_instructions` (the briefing). The briefing has no version limit, so this check is due even when `CHECKED_UP_TO` does not move. In the box of step 2, start the new release once with each key. A start that ends with `unknown configuration field` means that the key is gone: the office then runs without exact status, or types the briefing after one failed start. Look in the release notes for a replacement, and check that the error still names the key, because the briefing retry reads it from the screen. Read the text of the deprecation warning too: when a release prints a warning that names `developer_instructions`, every early error of that release is blamed on the briefing first, also one that the status options caused, so the retry must then look for the error text and not only for the key.

**Lifting the Windows rule.** `WINDOWS_HOOKS_CHECKED` in `status_hook_options.rs` is `false`, so every Windows `codex` session runs estimated with the reason that Windows is not checked. Set it to `true` only in an amendment after a check on a real Windows machine with the real `codex` and the built program: PowerShell runs the hook in every start kind (new, continue, fork, wake), the hook waits for the office program (the Windows form pipes it through `Out-Null`), the payload reaches its standard input, and no review notice shows. If the check finds `cmd.exe` as the hook shell in any start kind, the constant stays `false` and a `cmd.exe` hook form is a new change. A `codex.cmd` npm shim gets the unsafe batch reason as long as the batch rule reads the value, although the terminal starts `node` directly for a shim that it can resolve; applying the rule to the resolved launch is a follow-up.

### Briefing flow (0068, 0106)

The office tells each agent of a known kind who it is. How the text reaches the program is its briefing way. `choose_way` (`agent/domain`, `services/briefing/kind.rs`) picks the first way that the kind takes and that nothing refuses: start instructions, the first prompt, or typed text through the queue.

| Program | Setting for start instructions | Lowest version | Continued session |
|---|---|---|---|
| `claude` | `--append-system-prompt` | none | takes the new text with `--system-prompt-snapshot off`, from 2.1.257 on; an older one keeps the text of its first start |
| `codex` | `-c developer_instructions=...` | none | keeps the text of its first start |
| `opencode` | an entry of `instructions` in `OPENCODE_CONFIG_CONTENT` | 2.5.1 | takes the new text |
| `pi` | `--append-system-prompt` | 1.10.0 | takes the new text |

`gemini` and `agy` have no such setting and get the first prompt. A program that is not a known kind gets nothing.

1. **Plan.** `plan_briefing` (`agent/application`, `common/briefing_start.rs`) decides before the spawn: the way, its reason, and what a continued session already holds (`SessionHolds`). The adapter of the program says why it cannot take the setting this time (`start_instructions_refusal`), for example because of an option in the command. A program with a lowest version is asked for its version first; no answer counts as an older version.
2. **What the session is told.** `telling` (`services/briefing/note.rs`) compares the current briefing with the given one, part by part. A session that holds the given briefing gets a change note with the new text of each changed part, a session that may hold a text the office does not know gets the whole briefing with the sentence that it replaces the earlier one, and a session that holds the current one gets nothing. The note is used only when it is shorter than the briefing.
3. **Record.** The given briefing, its parts, its way, and the last note are stored (`given_briefing_repository.rs`) when the text reached the program: at the spawn for a first prompt, when the queue writer confirms it for typed text, and for a setting once the program can no longer refuse it, one second after `RETRY_WINDOW`, or when the run ends for another reason (`common/briefing_gifts.rs`). The Details tab reads this record with `agent.briefing.get`.
4. **While it runs.** `bridges/briefing_watch.rs` puts at most one briefing update into the queue of a running agent after a change. It compares the two briefings without the pinned titles of the memory (`compared_text`), so a pin alone queues nothing. Its text is made when the typing begins.
5. **A setting that the program refuses.** When a run ends with an error within `RETRY_WINDOW` and its last screen names the setting, `bridges/options_retry.rs` starts it once more without it, and the briefing is typed. `BriefingOption` (`common/briefing_option.rs`) remembers the agent until the server restarts, so its later starts type the briefing at once.

**The file of an `opencode` session.** `bridges/instructions_files.rs` writes the briefing to `instructions/<session id>.md` in the data folder before the spawn, and removes it when the session ends, when a start fails, and at the start and the stop of the server. A saved, replaced, or deleted secret is replaced in these files first, then in the stored texts, and only then does the secret change; when a step fails, the files go back. The write is in place and never makes a new file, because a hidden session has that very file mounted. On Linux, the shim covers every path to the folder and shows the session its own file, read-only (`confine/linux/mounts.rs`). A folder that cannot be covered makes the start not hidden, with its cause in the action record.

**At each new release of `claude`, `codex`, `opencode`, or `pi`, check its setting.** The office cannot see a setting that a program ignores without an error. In a box without a network, with an empty home folder and a stub model, start the new release with a marker word in the briefing and look for the word in the first request: once in a new session, and once in a continued session with a changed text for `claude`, `opencode`, and `pi`. For `opencode`, run two agents in one folder at the same time and check that no request of one holds the word of the other. When a release fails, the office must not use the setting for it. For `codex`, the check of `-c` above belongs to the same run.

### Waiting list flow (0058)

The person sees the entries that wait in an agent's queue, withdraws any of them, and edits the text of most kinds. The queue lives in memory in the `hierarchy` module, and each change to it is also written to the kept store (see the next section). Apart from the action record, two actions store something: an edit of a temp objective stores the new objective on the temp (`TempObjectiveBridge`), and a withdrawn scheduled directive settles its schedule run result (step 5).

1. **Entry identity.** Each waiting entry has an `EntryId` (a UUID v4 value object in `hierarchy-domain`) that the office gives at accept time and never reuses, and a `version` that starts at 1 and goes up by 1 with each edit. An edit keeps the id, the place, and the accept time. A request names an entry by its id and the version that the person's list showed, so two entries with the same text never mix up.
2. **The entry that is typed.** `take_head` moves the head entry into a `typing` slot of its queue and sets `typing_begun`. `finish` ends only the claim. `typed_settled` clears the slot, after the outcome is recorded, so the list shows the entry at place 1 as "being typed" until then. A task directive keeps `typing_begun` between its steps, with one exception: a normal stop of the server clears it for a task directive that has an opened or retried step (see "Kept entry flow", step 6), so that the entry stays kept with its text untyped. This entry counts as place 1, and the cap of 20 still counts only the waiting entries.
3. **Wait causes.** `DirectiveTarget::wait_cause` returns the first delivery condition that does not hold. `directive_bridges.rs` derives the readiness for delivery from the same call, so the list and the delivery never disagree. The wire sends a reason code; the desktop owns the texts.
4. **Person actions.** `directive.waiting.withdraw` and `directive.waiting.edit` run under one lock for all person changes, and then under the queue lock. The first refusal that applies wins, in this order: the typing has begun, the entry has left the queue, the entry changed after the list showed it, then for an edit the kind cannot be edited, and last the new text breaks a text rule. A refusal changes nothing. No hold and no rate limit applies to a person action.
5. **Action records.** A withdraw writes `ActionKind::EntryWithdrawn` and an edit writes `ActionKind::EntryEdited`, each with the person as actor and with the text (both texts for an edit). One host function, `entry_record_targets` in `directive_bridges.rs`, names the agents whose records get the entry for each entry kind. A scheduled directive, or the objective of a run of a new-temp schedule, that the person withdraws settles the run result `withdrawn` in `ScheduleBridge::settled`, which writes the one record entry and sends no schedule notification.
6. **Requests and the event.** `server/waiting_requests.rs` answers `directive.waiting.list`, `directive.waiting.withdraw`, and `directive.waiting.edit`. None of the three is in `ALLOWED_REQUESTS` of `server/agent_call.rs`, so an agent that asks gets the usual refusal and a refusal record. `bridges/waiting_list_watch.rs` runs a pass every 500 ms, compares a digest of each agent's list with the last one sent, and sends `directive.waiting.changed` with the agent id to every window when the digest differs. A window that shows that agent's Details tab then reads the list again. The digest covers reasons as well as entries, because a reason changes with time and status and not only with the queue.
7. **The desktop.** `src/modules/waiting/` of the desktop app owns the service, the model, and the Details tab section. The list answers carry the raw text; the desktop makes the visible form and the line texts.

### Keys that wait for an office text (0110)

The office pastes a text at the input line of a CLI and presses Enter 100 ms after the text shows, when it still stands there. Without this pause `gemini` takes the Enter for a line break. What a person types in that time waits, and each text goes to the CLI on its own.

1. **Hold of the line.** The queue asks `DirectiveWriter::hold_line` right before it takes an entry for typing. `PersonInput::hold_line` (`bridges/person_input/sending.rs`) looks whether the line is free and marks the terminal as `Sending`, both under the lock that each input of a person takes. So a key is either seen by the look or waits. Without a free line the entry stays in the queue.
2. **Input of a person.** `TerminalGateway` (`server/terminal_requests.rs`) gives each input to `PersonInput::receive`, which returns what goes to the CLI now. While the office sends, it keeps the input and answers the window at once. Only the answers of the terminal to a question of the CLI pass.
3. **Ctrl+C.** Before the Enter of the office and with no kept key or paste before it, Ctrl+C ends the sending: the office types nothing, or presses no Enter, and the outcome is `Delivery::Interrupted`.
4. **Release.** The end of the sending, or the drop of the hold on any other way out, gives the kept input to the same run on a thread of its own, one input at a time with a short pause. An Enter waits until the text of these keys shows at the input line, at most 1 second, and then 150 ms more (`person_input/pace.rs`), because `codex` reads fast keys as a paste and an Enter close behind them as a line break. Input that comes meanwhile joins its end. The outcome of the office text is noted before the first kept input goes out. When the run has ended, its kept input is dropped.

The name command keeps its own check and holds no line. A `Sending` lives in memory only.

### Kept entry flow (0063)

A waiting entry survives a stop, a crash, or a restart of the machine. The queue in memory stays the source for delivery, and the table `hierarchy_kept_entries` in `office.db` always equals it. Nothing starts or types because of a kept entry: the agents show `interrupted` until the person starts them (0001/FR-004).

1. **Store.** `KeptEntryStore` is a port of `hierarchy-application`; `kept_entry_repository.rs` in `hierarchy-infrastructure` implements it on the shared connection. One row holds one entry: the common fields are columns (`entry_id`, `target_id`, `seq`, `run_id`, `delivery_id`, `typing_begun`, `counted_ms`, `kept_since`), and the data of the entry kind is a versioned JSON `body`, so a later kind needs no migration. The file is owner-only (0001/FR-009), and the text in a row is the text after the secret replacement. Migration `0004_kept_entries.sql` on the hierarchy ledger creates the table; its number is provisional, and the change that merges last renumbers it.
2. **Write points, store first.** Every queue method that changes an entry (`push`, `push_report`, `take_head`, `begin_steps`, the withdraw and edit of the person, the removal of an expired, refused, or deleted-target entry, `typed_settled`, `runs_again`) calls the store inside the queue lock, before it changes memory and before it answers. A write that fails leaves memory unchanged: a push is refused with the fixed words "the office could not keep the entry" and gives its rate slot back, a take types nothing, a person's withdraw or edit is refused `not_kept`, and an office removal leaves the entry and is tried again in the next round. Only the removal of a typed entry, whose outcome is already recorded, goes to a retry list, tried again at each pass and at the stop. A storage alert names each failure once.
3. **Lock order.** The status order lock comes first, then the queue lock, then the connection lock. The wake-book mutex of "Wake on directive flow (0059)" is the innermost lock of all: the queue lock may be held when it is taken, and no lock is taken while it is held. The store never calls the queue, and no caller holds the connection while it calls the queue. `recheck`, `keeps_entries`, `TaskSessionOpener::abandoned`, and every record run outside the queue lock.
4. **Kept targets in delivery.** `deliver_next` asks `keeps_entries` before it claims the head. A target keeps its entries while it shows `interrupted`, or while `ResumeGuard` (`server/resume_guard.rs`) holds a token for it. A bulk resume takes the token before it calls the first start, and gives it back when the start fails, answers a new session, or the watch of its check period ends, so the guard covers the continue, the fallback start of 0013/FR-004, and the check period of that start. For a target that keeps its entries, delivery types nothing, rechecks the entries (tree and hold rules) at most once a second, and withdraws each refused one; the 10-minute count of each entry is paused (`count_from` is `None`). When the target runs again, `runs_again` goes on with the count from the time already counted. An entry whose `kept_since` is older than 24 hours is withdrawn with its own reason.
5. **Counts.** The delivery thread writes the counted time of every running count every 30 seconds in one transaction, so a crash loses at most 30 seconds. In the same tick, after a kept row was deleted, a write-log checkpoint with truncate runs, so that a deleted text leaves the write log; between the delete and that tick the old text can stay in the log (0063 SC-009).
6. **Normal stop.** `stop_delivery` in `bootstrap/directive_delivery.rs` runs `stop_for_server_end` on a blocking thread, before the agents are interrupted. It closes the queue (no new claim, so no new typing and no new task step), waits at most 30 seconds (`STOP_DELIVERY_WAIT`) until no delivery runs and no taken entry is unsettled, so a typing round ends within 2 seconds of its last character and a task step ends with its session wait, clears `typing_begun` for each task directive that has an opened or retried step (forgets the step and abandons its session), tries the retry list once more, and saves the exact counts. The entries stay in the table. This is the one place where `typing_begun` goes back to false.
7. **Start step.** `restore_kept_entries` (`bootstrap/kept_entries.rs`) runs from `server/running_server.rs`, after the schedule bridge is connected and before the schedule runner starts, so no window is served yet. It runs inside `recorded_and_published`, so its records reach the event hub. The order is: load the table (a table that cannot be read gives one office-level lost record with an unknown count, and is cleared); adopt the schedule runs of the rows so that they stay `waiting`; fail every other open or `waiting` run as before; settle the lost rows (unreadable rows, and rows whose run or task delivery an earlier start ended), each lost run as `withdrawn`; cut off each row with `typing_begun` (record, settle the run `unsubmitted`, remove); withdraw each row that the tree or a hold now refuses; cut off the open task deliveries that no kept row names (0052); stamp `kept_since`; write one "kept" record per target and one "lost" record per target (in the office record when the target is unknown); send at most one `waiting_entries_lost` notification; last, `DirectiveQueue::restore` puts the rows back in `(target, seq)` order with their counts paused. The delivery thread sees no kept entry before the records are written.
8. **Records.** `ActionKind::EntriesKept` and `EntriesLost` carry a count. Cut off and every withdrawal of this change go through `withdrawn_kept` and `DirectiveJournal::record_kept`, which write the failure text at the agents that `entry_record_targets` names, and once, with the schedule as actor, for a scheduled entry. `KeptEntryJournal` writes the lost record that has no target. `ScheduleBridge::settled` maps the lost result to `withdrawn` and sends no schedule notification; the start step sends the one notification through `NotificationBridge::entries_lost`.

**Rollback.** Revert the change. Entries kept at that moment are lost, as before this change; tell the owner first. An older binary refuses to start on a database that this change used (`DatabaseTooNew`: the hierarchy ledger is at version 4), so stop the server first, back up `office.db` and, when it is there, `office.db-wal`, then, on the live file of the stopped office, in this order:

1. Revert 0055 first when it is on `main`: its answer rows live in the kept table, and its rollback runs before this one.
2. `DROP TABLE hierarchy_kept_entries;`
3. Delete the ledger row of `0004_kept_entries.sql` in `hierarchy_schema_version` (version 4 unless renumbered). This works only while that script is the newest hierarchy script; otherwise revert the later change first, or restore the backup.
4. `UPDATE audit_actions SET action = 'directive' WHERE action IN ('entries_kept', 'entries_lost');` An older `ActionKind::from_str` fails on those words, and the record list then fails as a whole. When 0058 is reverted too, the same pass changes `entry_withdrawn` and `entry_edited`.
5. `DELETE FROM notification_notifications WHERE event = 'waiting_entries_lost';` An older `NotificationEvent` cannot read it.

The run results `unsubmitted` and `withdrawn` with the new reasons are existing result words, so the schedule history reads as is. Each of these writes on the owner's real office database changes shared state: it needs the owner's explicit go-ahead each time, and an agent never runs it alone. A scratch office needs no go-ahead.

### Answer flow (0055)

The person answers an agent from its Needs you item. The answer is one more entry kind in the queue of the target agent, so delivery, the waiting list, and the kept entries serve it without a new path.

1. **Session key.** `CurrentSessions` (`bridges/current_sessions.rs`) maps each agent to the root of its `continued_from` chain, so a continue, a bulk resume, and a wake keep the key and a new task session or a fallback new session gives a new one. The item records the key with its report and with its latest event. An item can be answered only while the key of the agent equals the key that the item recorded. A change of the key sends `SessionChanged`, which withdraws the waiting answer of the agent.
2. **Item.** The `notification` module gives each item an id for its report and for its latest event, an `answerable` rule on the latest event, and the answer state (`waits`, `typed_not_sent`, `not_delivered`) with the reason and the undelivered text. Migration `0007_needs_you_answer.sql` adds the columns. `bridges/needs_you_answers.rs` builds the `answer` object of `needs_you.list` and `needs_you.changed`, with the place, the wait reason, and the wake result, because those live outside the module.
3. **Accept.** `server/answer_requests.rs` runs `needs_you.answer` on a blocking thread and calls `AnswerBridge` (`bridges/answer_bridge.rs`). Under `StatusOrder`, and then the turn lock of the item, it checks the text, the item, the shown item state, the status, the session, and the one waiting answer, and refuses with a fixed reason in that order. An accepted answer is pushed to the queue with `Origin::Answer` and `Sender::Person`, the item turns to `waits`, and one action record entry (`ActionKind::Answer`) is written. An answer counts toward neither the cap of 20 entries nor the report places, and no hold or rate limit applies to it. `needs_you.answer` is not in `ALLOWED_REQUESTS` of `server/agent_call.rs`.
4. **Heading and typing.** `answer_heading.rs` in `hierarchy-domain` builds the heading line: the kind, the time, and the first 200 characters of the quoted report, with `\`, `"`, and `]` shown as `\uXXXX`, so the heading ends only at its own closing text. `answer_line` types the heading and the text as one line. `deliver_next` types an answer only when the session guard holds, and a session that differs withdraws it.
5. **Wake.** For an asleep agent, `bridges/answer_wake.rs` claims the agent's wake in the wake book ("Wake on directive flow (0059)") as the person, after the answer is in the queue and after the locks of the accept are released. A claim that starts a wake wakes the agent as the person, as the wake of a schedule run does. A claim that finds a wake of any other cause joins it, and an answer that finds a wake on directive makes it the person's wake, with its fallback. The entry carries no wake flag: delivery skips it because the wake book has a wake of the agent, or the agent is going to sleep, or it is asleep with no wake (`WaitCause::BeingWoken`). `wake_result` of the item is the stage of the wake, from the wake book: `waking`, `checking`, and at its end `continued`, `new_session`, `held`, `no_longer_asleep`, or, only for a joined wake on directive whose first start failed, `not_continued`. The final result of the wake alone settles the answer, and the broadcast of wake events only shows the stage on the item, so a lagging subscriber cannot type the answer too soon. A wake that continues the session leaves the answer to the delivery conditions. A wake that ends `new session` withdraws it through `SessionChanged` (step 1); a wake that ends `on hold`, or whose session does not start, withdraws it in the settle step ("Wake on directive flow (0059)", step 5), with "the wake ended on hold: <reason>" or "the wake did not start: <message>". A new session starts before every hold, so in production the session change withdraws the answer first, and the hold reason shows only for a person's wake whose session did not change. A waiting answer keeps the agent awake in `idle_sleep_gate.rs`.
6. **Outcomes.** `bridges/answer_outcomes.rs` is the one writer of what became of an answer: submitted, unsubmitted, withdrawn, cut off, or lost. It writes the one action record entry and updates the item. A submit removes the item and marks read the notifications that came before the accept, unless the item holds a report that came after it. The person's withdrawal and edit in the waiting list go through the same port, so the directive records never get an answer row.
7. **Restart.** The answer rows are in the kept table of 0063. `bootstrap/kept_answers.rs` runs inside `restore_kept_entries`: the item is the witness of what became of each answer before the stop. A kept answer is typed once after the agent continues the same session. A row with typing begun is cut off. A row whose agent is asleep is withdrawn with "the background server ended before the wake". A row that cannot be read is lost. Each case is recorded once and shown on the item.

**Rollback.** See the Rollback section of the plan of 0055: an older binary reads an answer row as unreadable and counts it lost, and cannot list the audit word `answer` until it is changed back to `directive`.

### References flow (0091)

The person sends the tray of an agent as one more entry kind in the queue of that agent, so delivery, the waiting list, and the kept entries serve it without a new path, as for an answer.

1. **Tray.** `modules/references/` of the desktop app owns the trays of the window (`state/trays.svelte.ts`), the send and the stale check (`models/send.ts`, `models/stale.ts`), and the tray bar and list. A tray is not stored.
2. **Accept.** `server/references_requests.rs` runs `agent.references.send` on the connection of the person only and calls `ReferencesBridge` (`bridges/references_bridge.rs`). It checks every path again, builds the one line with `services/references/` in `agent-domain` (the form of each reference follows the CLI of the agent), and puts the entry of kind `references` at the end of the queue.
3. **Outcomes.** `bridges/reference_outcomes.rs` is the one writer of what became of the entry: submitted, unsubmitted, withdrawn, or cut off. It writes the one action record entry and publishes `agent.references.settled`. The desktop removes or unlocks the locked references from it.
4. **Restart.** The entry is in the kept table of 0063 and keeps its entry id.

The request and the event are in [the references contract](../specs/changes/archive/0091-workspace-references/contracts/references-request.md).

### Wake on directive flow (0059)

A directive or a report to an asleep agent, or to one that is going to sleep, is accepted instead of refused. The office wakes the receiver in its last session and then delivers the entry through the queue. One in-memory wake book makes sure that an agent has at most one wake, whatever caused it.

1. **Wake book.** `bridges/wake_book.rs` holds one entry per agent while a wake of that agent runs or waits: its cause (a directive, a report, the person, an answer, or a schedule), its stage (`going_to_sleep`, `waking`, `checking`), whether the person joined it, and a generation. `claim` answers `Started` (the caller runs the wake and holds a `WakeTicket`) or `Joined` in one step under the book's mutex, so two senders, a schedule run, an answer, and the person's Wake never start two wakes. Every path pushes its entry first and claims after the push. A wake in its settle step is not joinable: a claim waits for its `finish` and decides again. `claim_for_person` (the person's Wake and an answer) makes a wake on directive the person's wake in the same step. The book is memory only, so a server end loses it, and the receiver then shows `interrupted` or stays `asleep` at the next start. A ticket that is dropped without `finish` removes its entry and logs an error, so a panic never leaves an agent with a wake that never ends.
2. **Accept.** `DirectiveTarget::receiving` tells the hierarchy handlers whether the receiver runs, can be woken (asleep or going to sleep, with a CLI that can continue its last session), cannot continue (the directive or report is refused at sending with "the agent is asleep and its session cannot be continued"), or does not run. A woken receiver gets the entry in its queue at once, nothing is typed, and the sender's answer is `waiting` with its place and `"wake": "asleep_being_woken"`. After the queue lock is released, `ReceiverWakes::wake_for` starts the runner; a schedule run claims for itself and never calls it.
3. **Runner.** `bridges/directive_wake.rs` claims the wake, waits for a receiver that is going to sleep (a poll of 250 ms, up to the limit of the schedule run, both from `idle_sleep_gate.rs`), reads the status, sweeps the entries (step 4), and starts the CLI through `agent.wake` with `continue_only`. The agent module (`wake_continue_only`, `can_continue_last`) continues the last session or refuses; it never starts a new session, so a wake on directive has no fallback and sets no hold. The sign-in check of 0019 runs as for any start.
4. **Sweep.** Right before the start, the runner removes the entries of each sender that a hold now covers, with the reason of the hold. When no entry of the wake remains, or a hold covers the receiver, nothing starts: the entries are withdrawn, the wake ends `not_continued`, the receiver stays `asleep`, and no notification is added. A waiting entry of the person (an answer) makes the wake the person's wake instead.
5. **Settle.** `SendDirectiveHandler::settle_wake` is the one step that withdraws the entries of a wake that did not deliver them: under the queue lock it marks the wake as settling, snapshots its entries, and removes exactly those; outside the lock each is recorded once, where the rules of its kind record a withdrawal, with the reason of the wake. A wake on directive that the person did not join settles when its continued session ends within the check period or does not start (the sign-in refusal included): the result is `not_continued`, the receiver keeps the status that its ended CLI set, the entries are withdrawn untyped, and the one notification is the exit or failure notification of the receiver. The person's, an answer's, and a schedule's wake, and a wake on directive that the person joined, settle for `held` and for a session that did not start; a scheduled entry then ends its run `failed` with the reason of the wake. A person's entry is never settled by a wake on directive: it gets the person's wake with its fallback.
6. **Wait cause and drain.** While the book has a wake of the receiver, or the receiver is going to sleep, the head entry's wait cause is `being_woken` with the stage, first in the order of the waiting list. It maps to `Busy`, so nothing is typed or drained. An asleep receiver with no wake is `Busy` too, not `Gone`: its entries no longer drain, and they leave only by the settle step, by the 10 minutes of 0012/FR-005 (counted from the accept), or by another condition of 0012/FR-005. After a restart, a kept entry of an asleep target goes on counting from the time already counted.
7. **Lock order.** The wake-book mutex is the innermost lock: callers may hold the queue lock (and, above it, the status order lock) when they read or mark the book, and no code takes another lock while it holds the mutex. The waiting list reads the stage after it released the queue lock, so it needs no claim of its own.
8. **Records.** Each wake writes one wake entry in the receiver's action record, with the actor of the earliest remaining directive or report (its sender, with "a directive from <name>" or "a report from <name>"), else the schedule, else the person; a cancel with no entry left names the office. A person who joins a wake adds one wake entry that names the person. `wake.result` gains `waking`, `not_continued`, and `no_longer_asleep`; the desktop shows them from the sleep module, and the waiting list shows the `being_woken` reason.

**Rollback.** No migration: the book and the stage are memory only, and a kept entry needs no extra column. Revert the change. An asleep agent then refuses directives and reports again, and the entries that wait for a wake of the reverted build are withdrawn by the 10-minute limit.

### Status from terminal output

For an agent whose CLI is `pi`, the status comes exactly from the status reports that Pi writes into its own terminal output (0053). No settings file, hook route, or secret is involved, and no Pi file is read.

1. `bridges/program_status_plan.rs` decides for each Pi start whether the run gets the channel. With the hook status on, it adds the one environment value `PI_PROGRAM_STATUS=1` and asks the terminal to scan the run. It keeps a value of the person's own environment and gives a status reason, not a channel, when that value is not `1`, when the hook status is off, or when Pi runs without its terminal interface.
2. `ProgramStatusScanner` in the terminal module (`terminal-domain`) reads the raw output bytes before the screen emulator and changes none of them. It finds OSC 7501 reports (`ESC ] 7501 ; ... ST`) across chunk borders, reads only the `state` pair, and drops the rest of the report unread. A body above 64 KiB is no event.
3. `program_status_gate.rs` in `terminal-infrastructure` lets at most 50 reports per second of one run into the shared event broadcast, so a flood of reports cannot push the events of other agents out of it. It emits `TerminalEvent::ProgramStatus { state, at }` with the instant at which the bytes were read. A blocked report that the limit drops is not lost: the gate emits one `TerminalEvent::ProgramStatusDropped { at }` for that window, and the host opens the question hold on it (see below).
4. The host passes the events of an agent's current run to `bridges/hook_status_bridge.rs` as reports of that session: working as turn started, done and idle as turn stopped, error as turn failed, blocked as permission asked. `bridges/hook_sessions.rs` keeps a status channel for each run, `None`, `Hooks`, or `ProgramStatus`, and drops an event for a run whose channel is not `ProgramStatus`. So a status sequence that a tool of a `claude` or general session prints changes nothing. A Pi session becomes exact at its first report and then follows the same machine as an exact `claude` session.
5. A run that has the channel and stays silent for one quiet period before its first report gives it up when the platform asks for it (the default on Windows, because the terminal layer of a Windows build may not pass the reports). The run then stays estimated with its reason until the next start.

**Question hold.** Pi asks its own questions (project trust, first-time setup, sign-in, dialogs of extensions) and a person answers them in the terminal. For a `ProgramStatus` run, `hook_sessions.rs` keeps a hold that a blocked report opens. A report that is not blocked closes it only when a person input came after the blocked report and the report came after that input; the instants decide the order, not the order in which the host applies events. Terminal replies are not person input. While the hold is open, `blocks_typing` is true and the wait cause of the agent is `question_on_screen` (0058/FR-002), so the startup prompt and directives wait. A lagging event receiver and a dropped blocked report open the hold too, because a lost blocked report must never let office text through. The screen check stays on in every Pi session, with markers for Pi's dialogs (`open_question.rs`), because a custom dialog of an extension can wait for the person and send no blocked report. The startup prompt of `typed_input.rs` waits for no open hold, a clean screen check, and, for Pi, bracketed paste. It never submits.

**Presence check ahead of the status order.** The checks that can take seconds run before a start takes its turn in the status order (`server/agent_requests.rs`), so that a slow check never holds the status of other agents. For a Pi start, that is the version check (`pi --version`, 5 seconds) and, for a continue, the presence check of the stored session (10 seconds). The answers wait in a thread scope for that start (`cli_version_gate.rs`, `start_checks_scope.rs`). A start with no scope, such as a task run, checks in place. The presence check (`cli_adapters/pi_sessions.rs`) lists the session folder, reads the `sessionDir` setting, and reads the first line of stored sessions, all read-only (0001/FR-021).

### Cross-cutting rules

- **No CLI configuration is written (0001/FR-021).** No crate writes into a CLI's configuration folders. Only `agent-infrastructure` reads them, and only for a session list. A test fixture checks that the folders do not change.
- **Login environment (0001/FR-020).** An agent starts with the user's resolved login environment, plus its office additions, minus the server's own variables. The variables that an AppImage sets for its own libraries are taken out by `shared/app-image`.
- **No outside connections (0001/FR-005).** No crate depends on an HTTP client. Only `desktop` opens a socket, and only to loopback.
- **Secrets stay out of every store (0026).** A secret value is sealed with a store key from the OS keyring (or a key file), is cleared from memory when dropped, and is replaced by `[secret NAME]` in stored output and command lines.
- **Logs** hold ids, status, and error kinds. They never hold the token, terminal output, prompts, secrets, or environment values.
- **Error contract.** Every failed request returns `{"ok":false,"error":{"code","message"}}` with one of the codes `invalid`, `conflict`, `not_found`, `refused`, `stopping`, or `internal`. The message names the field or entry at fault. `stopping` answers a request that would start an agent CLI while the server is stopping; the caller must not read it as a result of the agent.

## CQRS Organization

Commands (`commands/`) change state. Queries (`queries/`) only read, and they may return shapes made for display. Handlers call the use-case function directly. There is no mediator and no runtime dispatch by message type inside a module. The only dispatch is the host's routing by message prefix.

## Data Folder and Database

There is one data folder per OS user, chosen by the `directories` crate (or by `--data-folder`), with owner-only access:

```text
<data folder>/
├── server.json              # port, pid, protocol, version, start nonce
├── server.lock              # held while the server runs
├── hooks/                   # office settings files of claude sessions, one for each session
├── instructions/            # briefing of each running opencode session; a hidden session sees its own only
├── attachments/             # files attached to cards, each under its own id (board)
├── bin/                     # copies of the server for the start at login
├── call/                    # one name that leads to the running program, first on the PATH of claude sessions
├── worktrees/               # own git worktrees of agents (agent)
└── private/                 # hidden from agent sessions where the system allows it (0080)
    ├── office.db            # SQLite, WAL mode
    ├── upgrade-copies/      # checked copies of office.db from before an upgrade: the last two, and one of a failed try
    ├── token                # office token (access)
    ├── server.log           # the server log
    ├── secrets.key          # store key file, only where the OS keyring is not used (secret)
    ├── secret-office-id     # names this office in the keyring (secret)
    ├── output/<session>.log # capped recent output (terminal)
    └── documents/<id>       # kept documents of Needs you items (notification)
```

- **One database file, one owner per table.** Each module's tables carry its prefix: `agent_`, `audit_`, `hierarchy_`, `notification_`, `schedule_`, `secret_`, `template_`, `board_`, `memory_`. Each module has its own migration ledger table (`<module>_schema_version`; the board's is `board_schema_version`, and its one table is `board_cards`; script 0002 adds the project, the assignee, the changer, and the revision) and its own forward-only migrations, so modules stay independent. SQLite has no schemas, so this replaces the per-module schema that a server database would use. A bridge never joins tables of two modules.
- **Writes run in one transaction per command.** A full disk produces a `storage.error` event, and the agents keep running.
- **An upgrade is one transaction (0122).** All scripts of a server start, of every module, are made together or not at all. So a script must not hold a transaction of its own or a statement that SQLite refuses inside one.
- **An office import is one transaction (ADR 0001).** The backup bridge holds the one connection lock and writes the tables of every module in one transaction, through the `backup_store.rs` of each module, so the import completes or leaves the office as it was.
- **Backup and removal:**
  - Use "Export office" in Settings to back up the office to one file while it runs, and "Import office" to bring that file into an empty office (0061). The file holds no secret, no store key, no token, and no environment value.
  - The server copies the database before an upgrade (0122), for the way back to the previous version. The steps are in [Copy the office before an update](operations.md#copy-the-office-before-an-update).
  - Or stop the server, then copy the data folder to back it up.
  - `office-harnessd unregister` removes the login item.
  - Deleting the data folder removes all office state.

## Frontend Stack

- **Shell:** the webview is a Svelte 5 single-page app, built by Vite inside Tauri v2 (**Decided:** Svelte + TypeScript).
- **Terminal:** `@xterm/xterm` with `addon-fit` and `addon-webgl`.
- **Styling:** Tailwind CSS 4 and shadcn-svelte components copied into the repository.
- **Talking to the server:** the webview calls Tauri commands for requests and listens on Tauri channels for events and terminal frames. It holds no token and opens no socket.
- **OS notifications:** the notification plugin of Tauri shows them (0003). The dialog plugin is used from Rust only, for the template files (0009).
- **Accessibility:**
  - Every action works from the keyboard.
  - Focus is visible.
  - Status is text, never color alone.
  - Text contrast meets WCAG 2.2 AA (spec 0001 user experience).

## Frontend Folder Structure

The webview is modular in the same way as the server. Its feature folders sit in `src/apps/desktop/src/modules/`. They follow the server modules and the screens of the capabilities:

```text
src/apps/desktop/src/
├── boundaries.spec.ts          # import rules
├── app.svelte                  # connection state, then the window
├── shell/                      # the window: regions, navigation, view tabs, status bar,
│   │                           # window state, layout modes, separator
│   ├── agent-region/           # header, tray bar, line, banner, and the three agent tabs
│   ├── building/               # the office building: floors, desks, motion, floors list
│   ├── focus/                  # region order, F6 and focus shortcut keys, focus return
│   └── theme/                  # system theme follower, contrast pairs, raw colour check
├── main.ts
├── modules/
│   ├── access/  audit/  agent/  terminal/  hierarchy/  notification/  board/
│   ├── organization/           # the Organization view: the tree of projects, teams, and agents,
│   │                           # its search and filter, row menus, and the place dialogs
│   ├── panel/                  # the Needs you and Settings views, which were panel dialogs
│   ├── needs-you/  hold/  template/  schedule/  secrets/
│   ├── files/  references/  worktree-dependencies/  temps/  sleep/  sweep/  resume/  waiting/
│   ├── ceo-guide/              # the CEO guide card of the Settings view
│   ├── agent-language/         # the Agent language card, and the report of the system language
│   ├── setup-wizard/           # the first-run welcome and setup of the office
│   ├── office-light/           # the Office light choice of the Settings view
│   └── hook-status/            # each has index.ts and, as needed, views/, components/, services/, state/, models/
├── core/
│   ├── api/                    # invoke() and channel wrappers, error mapping
│   │   └── generated/          # TypeScript types generated by ts-rs from the desktop core
│   ├── connection/             # loading, not reachable, not authorized, version mismatch
│   └── shortcuts/              # focus-leave shortcut and its setting
├── shared/
│   ├── ui/                     # shadcn-svelte components
│   └── utils.ts
└── styles/                     # app.css and tokens.css (the one source of colours)
```

**Rules:**

1. **Dependency direction:** `shell/`, like `app.svelte`, may import the `index.ts` of every module and `core/` and `shared/`; no module, `core/`, or `shared/` imports `shell/`. A module imports `core/`, `shared/`, its own files, and other modules' `index.ts`. `core/` may import `shared/`. `shared/` imports neither `core/` nor `modules/`.
2. **No cycles:** imports between modules go in one direction only.
3. **Types:** the types of the desktop core's own errors and connection state are generated into `core/api/generated`. Nobody copies those by hand.
4. **Enforcement:** `boundaries.spec.ts` fails on a deep import into another module, a cycle, or `shared/` importing `core/` or `modules/`.
5. **Colours:** components use the token classes of `styles/tokens.css` (`bg-card`, `text-fg`, `border-line`). A bun spec fails on a raw palette class or a hex colour outside the tokens.
6. **File names** are kebab-case with a type suffix: `agent-service.ts`, `office-controller.ts`. The two Svelte rune stores are `office.store.svelte.ts` and `connection.store.svelte.ts`.

### The window

The window has four regions: the navigation, the middle region, the agent region, and the status bar. `shell/window.svelte` lays them out. The middle region shows one of 11 views (Office, Agents, Needs you, Tasks, Team, Templates, Temps, Schedules, Notifications, Settings, About; Settings holds the Safety group); view tabs show the opened ones, and Office stays open.

- **Window state:** `shell/window-state.ts` is a pure model of the shown view, the open tabs, the selected agent, the agent tab, the project choice, the search, and the origin of an opened agent. `window-store.svelte.ts` wraps it in runes. `shell/agent-actions.ts` holds the two actions: open an agent (shows its Terminal tab and removes its Needs you item) and select an agent (changes only the selection).
- **Schedules view (0034):** the form has a target kind (Existing agent or New temp). For New temp it shows the parent (team leads with their team), the CLI command, the working folder, and the own worktree choice, and says that a team lead is needed when none exists. The row shows "New temp under" the parent, and a control that opens the last temp, or its finished temp entry after it ended; a row whose parent is gone shows the off reason. The temps view, the details, and the finished entry show the creator label.
- **Schedules view, agent access (0035):** a row names its maker and its last changer as text, also in its accessible description, and shows an office off reason as text with the note that only the person switches it on. The history lists each agent change with who, what, the fields, and when. A save or switch sends the version that the form or row showed, and a refusal for an old version says that the schedule changed or was deleted and reads the list again. The Safety group of the Settings view has a section for "Agents may manage schedules" (`modules/hold/components/agent-schedules-section.svelte`) and two limit rows.
- **Middle views:** each view reuses the controller and service of its module. The two former dialogs, status from CLI hooks and worktree dependencies, are sections of the Settings view.
- **Agent region:** `shell/agent-region/` shows the selected agent in three tabs (Terminal, Details, Settings). The "Files" action of its header opens the file view as a workspace tab of the middle region (0091). Above the tabs sit only the one-row header (name, status, Stop, Hold, Files), when the agent has references, a one-row tray bar, and, when the agent needs the user, a one-row Needs you banner; the agent summary line is in the Details tab. So the terminal fills most of the height of the region and refits by `ResizeObserver`.
- **Card page (0104):** while the Tasks view shows an open card, `shell/window.svelte` draws the card page in its own region in the place of the agent region, or over the middle region below 900 px. `modules/board/state/card-page-state.ts` owns the open card and all unsaved text, so they outlive the components, and `shell/file-drop-guard.ts` keeps a file dropped elsewhere from opening in the window.
- **Last view:** the `last_view` setting stores `view` (`office` or `agents`), `agent`, `agent_tab`, and `terminal_open`. An older value `scene` reads as `office` and `panel` as `agents`. It also stores `scene_check` (the speed check result of the Isometric scene with the app version that ran it; another version checks again). An `office_style` that a version before 0070 stored is ignored and dropped at the next store. The server checks only the documented keys and ignores the rest.
- **Layout modes:** `shell/layout-mode.ts` picks three regions at 1300 px and wider, icon navigation from 960 to 1299 px, and one region below 960 px. `shell/separator.svelte` sets the width of the agent region (0031).
- **Office building:** `shell/building/` draws floors and desks from the agents, teams, and projects. Each desk has an accessible name with status, role, team, and project. Motion follows the reduce motion setting (0032).
- **Isometric scene (0051, 0070):** `shell/building/isometric/` draws the Office view with three.js; there is no style choice. One WebGL canvas sits behind the real HTML desks, plates, and signs, which keep the keyboard use, the accessible names, and the pointer of the Flat building, and the canvas takes no pointer events. The objects are lit solid shapes built in code, with no model or image file: one `InstancedMesh` for each shape kind, so the draw calls do not grow with the number of desks. One directional light and one ambient light give each face its shade, and no shadow is cast. Each floor is drawn in perspective from its own eye, with the lead office as a room in its back left corner, and each desk shows the mascot of its kind, built in code from simple solids. The scene draws a frame only when something changes and not while the window is hidden. A speed check runs the first time on a computer and after an update of the app. It needs at least 30 frames with a median of 50 ms or less within 2 seconds. `officeShowOf` in `scene-state.ts` is the one rule for what the view shows: `preparing` (only the text "Preparing the 3D office." while the last view, the app version, or the check is not ready, with the check canvas kept at the size of the visible view), `scene`, or `fallback`: the Flat building, only with a notice that names the reason (`cannot_start`, `too_slow`, or `lost`) and a "Try again" button. The Preparing state may show for 10 s while the window is visible and the office is loaded; then the scene counts as not able to start, that is stored, and a `console.warn` names the step that was still waiting (`preparingCauseOf`). The Preparing text and each notice are announced once per show through the window's live region. Tests hold the check with the window global `__OFFICE_SCENE_CHECK__` (`{ holdMs, report }`), which nothing in the app writes. The module of the scene loads only when the scene is to show or be checked. **Office menus (0075):** a secondary click, the Menu key, or Shift+F10 on a desk opens the agent menu and on a floor the floor menu, both through the one `RowActionHost` of `modules/organization/`, which the Organization view also mounts, so an action runs the same code in both views. `desk-actions.ts` and `floor-actions.ts` build the subjects, and the view shows no menu of the page except for a text field or a selection (`menu-guard.ts`).
- **Small mascots (0076):** every small icon of an agent (Organization rows, agent and archived headers, both Needs you lists) is `shell/assets/characters/character.svelte`. It shows a still SVG picture of the agent's mascot from `shell/assets/characters/mascots/`, with the status eyes and the sleep sign drawn on top. `bun run art:mascots` makes the pictures from the solid figures of `isometric/mascots.ts` (projected at the scene's angle, sorted with a BSP tree, shaded with `isometric/light.ts`), and a unit test fails while a file differs from that output. The app loads only the files, so the icons need no WebGL and work while the scene is Unavailable. When no picture loads, the icon falls back to the 0032 art of the kind, then to the placeholder.
- **Agent signals (0081):** `isometric/signal-layer.svelte` is an SVG layer placed as the scene canvas is, over it and under the desks, plates, and cards; it is `aria-hidden`, takes no pointer events, and holds no element while no signal runs. It takes the live `action.recorded` entries through `watchActions` of the office controller, never the stored ones. `signal-events.ts` keeps the entries of an agent toward another agent, `signal-schedule.ts` is a pure schedule with the time passed in (a 2 s join window per directed pair, 6 at once, starts 350 ms apart, a 1 s wait at most, a smooth rise and fall, a 160 ms fade for an early end), `signal-geometry.ts` places the line between the two desks in view coordinates and cuts it below the pinned CEO floor, and `signal-color.ts` takes the theme accent and lightens or darkens it until it reaches 3:1 on the floor. The layer draws at most 30 times a second, only while a signal runs or waits, and never asks the WebGL scene to draw.
- **Room props (0064):** the Isometric scene furnishes each room with solid props (cabinet, seating, water point, floor lamp, wall board) in four layers, and no value is stored. `prop-identity.ts` holds a fixed hash (32-bit FNV-1a over the text, then a mulberry32 generator), seeded by the floor id (the team id on a team floor), so a restart, a second window, and a rename keep the look. `arrangement.ts` turns the seed, the desk columns, and the desk count into a list of kinds in named slots tied to the desk grid, so a resize that keeps the columns moves nothing. `prop-placement.ts` places each slot in the world and leaves out a prop that would cross or cover an obstacle; `prop-obstacles.ts` holds that one check, in world boxes and in screen rectangles, against the walls, desks, mascots, plates, signs, and every place the HTML overlay can use (`reservedPlaces` of the layout), and the visible flag of a placed prop. The wall board stands in place of the second window strip of the back wall, only where it is clear and visible. `furnishing-cache.ts` keeps the placed props of each floor from the last build, keyed by what decides them (floor id and kind, plan, left edge, and the laptop of each desk slot), so a rebuild that changes nothing a floor shows, such as a wait-time tick of Needs you, places nothing again. `room-props.ts` builds each placed prop from lit boxes and round instanced parts. Each floor element carries the placed props as `kind@slot` text in `data-furniture` for tests, and a window switch for tests draws the scene without props.
- **Cork boards (0115):** `team-tasks.ts` sorts the cards of the window by team and column, so the building asks the server for nothing. `cork-boards.ts` gives each note its place: the first ones in the grid of their column, the others at places that come from the card id, so every window shows the same board. `board-picture.ts` paints all boards of one kind (cork boards, or name boards) into one texture, and paints a face again only when its key changes, so a scroll paints nothing. The press is taken by an element over the board, outside the accessibility tree; the numbers are text in the caption of the floor.
- **Desk props (0064):** each desk shows one or two small solid props beside its laptop, and no value is stored. `desk-props.ts` holds the kinds and the sides: `deskPropSetOf` turns the agent id into the props of the left and right side of the laptop, so a rename, a move, and a change of command keep them, and `deskPropPartsOf` turns that set into lit boxes and round parts on the top of a desk. They need no placement. `furnishing-cache.ts` also keeps, from the last two builds, the props of each agent id and the parts of each desk, keyed by every input of the desk (its place, its laptop, and its props), so a rebuild that changes no desk, such as a wait-time tick of Needs you, builds none again (OD-17). The room props use the fit table, `fit-table.ts`, which `src/apps/desktop/scripts/generate-fit-table.ts` makes from the real placement; it lists for each floor type, desk columns, rows, and slot the kinds that placement keeps, so the draw picks only a kind that fits. `placement-measure.ts` holds the measure that both the script and the sweep test read, so the table and the check judge the same placement.
- **Memory view (0119):** `modules/memory/state/memory-view-controller.ts` reads `memory.graph`, reads it again after `memory.changed`, `memory.scope_removed`, and a new connection, and gives the graph and the list the same entries and the same matches. `models/graph-scene.ts` turns them into hubs, dots, and lines. The places come from `d3-force` in a web worker (`workers/graph-forces.worker.ts`), so a large memory does not hold up the window: `graph/graph-stage.ts` asks it for one picture for each frame, draws it with `graph-painter.ts` on a 2D canvas, and stops when the forces rest or the window is hidden. The first places follow from the ids alone, and a later plan starts from the places that the points have, so nothing jumps. The canvas is one stop for the keyboard; the list holds the same entries for a screen reader and shows alone when the graph cannot be drawn. The values of Push, Pull, and Distance stay in the storage of the window, and the office knows nothing of them.
- **Focus model:** `shell/focus/` holds the region order, F6 and the focus shortcut, and returns focus to the opener on close (0033).
- **Themes:** dark is the default. The light tokens sit under `:root[data-theme="light"]` in `styles/tokens.css`. `shell/theme/system-theme.ts` reads the window theme at launch, then follows the media query and the window theme event. The capability grants `core:event:allow-listen`, `core:event:allow-unlisten`, and `core:window:allow-theme`; Tauri 2 has no per-event scope (0033/A7).
- **Attention rule:** an event for the agent whose Terminal tab shows in the focused window adds no Needs you item and sends no OS notification. The rule reads the window state.

## Desktop Core

`src/apps/desktop/src-tauri` is the only bridge between the webview and the server.

- **`connection.rs` and `connection/`:**
  - read `server.json` and the token (`server_file.rs`, `data_folder.rs`);
  - open the socket and run the proof (`socket.rs`, `session.rs`);
  - check that the server proves itself;
  - check the protocol number and the version;
  - reconnect with backoff (`backoff.rs`);
  - track the connection state and forward requests and events.
- **`server_process.rs`:**
  - starts the server through its login item, or as a detached process, so that the server outlives the app (0001/FR-001, 0001/FR-026);
  - runs `register` on first start.
- **`commands.rs` and `channels.rs`:** the Tauri commands that the webview calls, and the channels for events and terminal frames.
- **`template_files.rs`:** saves and opens template files through the dialog plugin.
- **`office_files.rs` and `office_transfer.rs` (0061):** the save and open dialogs of the office file, the chunked transfer, and the joined preview and result pages. The export file is created owner-only before its first byte (`private-fs::create_new_private_file`), written beside the target, and renamed over it; a target inside the data folder is refused.
- **`system_programs.rs`:** starts the default browser, mail, and PDF program and the code editor. From an AppImage they, and the sidecar that changes the login item with `systemctl`, start without the variables of the AppImage (`shared/app-image`).
- **`window_close.rs` (0104):** holds a close of the app window while the page reports unsaved text, and lets the next close through when the page shows no question within 3 seconds. The page owns the question (`modules/board/services/app-window-close.ts`).
- **Capabilities** grant the webview only the commands and channels that it uses. A strict content security policy applies, and the webview renders no raw HTML.

## Incremental Build Isolation

Changing a crate rebuilds that crate and the crates that depend on it. Modules never depend on one another, so a change stays inside one module plus the host app:

| Change                    | Rebuilt                                                             | Fresh                                          |
| ------------------------- | ------------------------------------------------------------------- | ---------------------------------------------- |
| `agent-domain`            | the `agent` crates and `office-harnessd`                            | `kernel`, the other modules, `desktop`         |
| `terminal-infrastructure` | `terminal-infrastructure` and `office-harnessd`                     | everything else                                |
| `shared/wire`             | `wire`, all `presentation` crates, `office-harnessd`, and `desktop` | domain, application, and infrastructure crates |
| `kernel`                  | every crate that depends on it                                      | third-party crates                             |

## Testing Strategy and Boundary Enforcement

| Level                      | Location                                                                                                             | What it covers                                                                                                                                                                                      |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Unit                       | `<name>.tests.rs` beside the code, in every layer                                                                    | Domain rules and the status machine with no I/O; handlers with in-memory port fakes; message decoding, error codes, and mappings of the presentation crates; bridges and gateways of the host       |
| Infrastructure integration | `<module>-infrastructure/tests/` (seven of the eleven modules)                                                       | Migrations, repositories on a temporary SQLite file, the PTY host with a test CLI, screen snapshots, the CLI adapters with fake CLIs on `PATH`, and the CLI configuration folders staying unchanged |
| Server end to end          | `office-harnessd/tests/`                                                                                             | The real binary, a temporary data folder, and a `wire` test client: auth, routing, events, terminal frames, and the hook route                                                                      |
| Webview                    | `bun test` beside `.ts` files, plus Playwright with `@axe-core/playwright` against the Vite build with a mocked core | Logic, import boundaries, views, and accessibility                                                                                                                                                  |
| Real surface               | By hand, per change, in its QA report                                                                                | The real CLIs, login start, and the success criteria of each spec                                                                                                                                   |

`cargo test --workspace` runs every Rust level. CI runs the Rust tests on Linux, macOS, and Windows. The Rust format and lint check, the boundary check, the webview lint and tests, Playwright, and the Tauri build run on Linux only. Playwright runs in its own job, in two halves side by side. A change that touches only `specs/`, `docs/`, or Markdown files starts no CI run. A pull request runs only the steps that its changed files can affect. The Rust format, lint, tests, and boundary check run when a file under `src/` outside `src/apps/desktop` changes (this includes the SQL migrations), when a Tauri crate or sidecar script changes, or when `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `.cargo/`, or `scripts/` changes. The webview lint, tests, and Playwright run when a file under `src/apps/desktop`, `package.json`, or `bun.lock` changes. The sidecar, the JavaScript install, and the Tauri build run when either group changes. A change to the workflow file counts for both. When the list of changed files cannot be read or is empty, every step runs. A push to main runs every step.

**Boundary enforcement:**

- The Cargo graph is the primary check: a forbidden dependency is a manifest error.
- `scripts/check-boundaries.sh` (with `--self-test`) runs `cargo metadata` in CI and reports a violation of any of these rules:
  1. No `*-domain` or `*-application` crate depends on `axum`, `rusqlite`, `portable-pty`, `vt100`, or `tokio`.
  2. No `*-presentation` crate depends on `rusqlite` or `portable-pty`.
  3. No module crate depends on another module's crate.
  4. `kernel` and `shared/*` depend on no module crate and no app crate, and `shared/*` does not depend on `kernel`.
  5. `desktop` depends on no module crate, `rusqlite`, or `portable-pty`.
  6. A module crate does not depend on its own outer layer.
  7. `kernel` depends on no `tokio`, `axum`, or `rusqlite`.
  8. No `*-infrastructure` crate depends on `axum`.
  9. No module crate depends on an app crate.

**Coverage gate of the office file (0061).** `office-harnessd/tests/office_backup_coverage.rs` migrates a new database through the real startup path and compares every table, every column, and every setting key with the manifest in `bridges/backup_rules/coverage.rs`, where each one is `Carried`, `CarriedSince` a format version, or `NotCarried` with a reason; a table, column, or key in neither list fails it, and so does a manifest line with no table. The same test compares every entry of a scratch server's data folder with a data-folder manifest. A change that adds a table, a column, a setting, or a data-folder entry must classify it, so nothing new is left out of the file, or written into it, by accident. Every test that makes an office folder runs the scratch guard first (`tests/support/guard.rs`), which refuses the default data folder, a folder around or inside it, and a folder that already holds a file; a hands-on run of the desktop app goes through `scripts/scratch-desktop.sh`, which runs the same guard.

## Extension Points for Later Releases

Two changes are parked, so these stay unbuilt. The structure leaves room for them:

- **R5 distributed machines (0006, parked):** a `machine` module, and a TLS listener in the host app next to the loopback one. Remote clients use the same `wire` protocol and the same token proof. The `agent` module already holds a `machine` entity.
- **R8 meeting room (0004, parked):** a `meeting` module that sends each brief to a participant's terminal through the terminal port and reads terminal output through ports. It does not send directives of the `hierarchy` module.
- **Docker Compose:** the container runs `office-harnessd` and the agent CLIs. It needs the R5 listener first, because the server accepts loopback only.
- **CLIs other than `claude` and `codex` for the status hooks:** the hook route and the session secret are not specific to one CLI. Another CLI needs its own settings file writer or per-run option in the host app, and the spec of 0024 names `claude` first.

## Open Items

1. **Module split:** `agent` owns sessions, the CLI adapters, own git worktrees, the file view, and finished temps. If it grows further, a `session` module can split out behind the same ports.
2. **Unsafe code:** it is limited to `private-fs`, `console-control`, and `terminal-infrastructure`. Each block carries a safety comment and a test.
3. **Request and response types for the webview:** the webview wraps each request by hand in its `services/` folder. A generator for the module contracts is not built.
