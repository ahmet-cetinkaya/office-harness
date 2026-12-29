# MVP readiness report

| Field | Value |
| --- | --- |
| Date | 2026-12-06 |
| Code state | `main` at `d57a6e1` |
| Checks | [PRD](PRD.md) section 4 (R1 to R4, R6, R7, R9) and section 9 (AC-01 to AC-07) |
| Specs | 0001, 0002, 0003, and 0005, all archived under [`specs/changes/archive/`](../specs/changes/archive/) |
| New evidence | Three PASS rows rest on tests added after the specs shipped: 0002 SC-002 and SC-003 (#201), and 0002 SC-004 |
| Windows update | 2026-12-16: one hands-on run on a Windows 10 virtual machine, `main` at `eb4c29a`. See the [Windows hands-on QA report](qa/windows-hands-on.md). It closes the Windows part of PRD D-12, 0001 SC-004, and AC-03, with one FAIL (the 60 second limit) |
| Four-CLI update | 2026-12-29: both product faults of the [four-CLI run](qa/four-cli-task.md) of 2026-12-15 are repaired (#296, #299), each with a test that uses a stand-in CLI. The full run with the real CLIs was not repeated, so 0001 SC-002 and AC-01 are NO-EVIDENCE now |

## 1. Verdict

**The MVP is shipped. The PRD section 9 acceptance is not met yet.** Section 9 asks for the success criteria of 0001, 0002, 0003, and 0005 to pass on Linux, macOS, and Windows. The evidence is:

- **Linux:** 25 of the 29 success criteria are PASS and 4 are NO-EVIDENCE. One of the 4 is 0001 SC-002, the four-CLI task: its run of 2026-12-15 found two product faults, both are repaired since, and the full run was not repeated.
- **Windows:** one hands-on run exists (2026-12-16, a virtual machine, a stub CLI): install, first start, agent, terminal, window close, login start, restart, and data all pass, but the server was ready 110 s and 171 s after the login, not within 60 s ([report](qa/windows-hands-on.md)). It covers 0001 SC-004 and AC-03 only.
- **macOS, and Windows (other rows):** no hands-on run exists. The owner waived those runs (0001 on 2026-11-16, 0003 and 0005 on 2026-11-20, 0031 to 0033 on 2026-11-28) and accepted CI instead. CI runs only the Rust tests on these two systems (section 4). So the webview criteria (0003, 0005, the hierarchy view) have no run on macOS or Windows, and 9 Rust-tested criteria have a run on macOS and 4 on Windows.

How to read the evidence:

- **PASS** means a citable artifact proves the criterion as it is written: an automated test that runs in CI, or a measured run that the QA report of the spec records.
- **NO-EVIDENCE** means no such artifact exists. This includes a criterion that is proven only in part, by a mock, or with a smaller count or a shorter time than the criterion names. The note says what is proven.
- **FAIL** means a run showed wrong behavior. One is open: 0001 SC-004 on Windows (the server was ready after 110 s and 171 s, the limit is 60 s). The earlier faults of 0001 SC-002 are fixed: the `opencode` session id (re-run), and the late first prompt of `codex` (#296) and the continue of `agy` (#299) (tested with stand-in CLIs, not re-run with the real ones; see the [four-CLI run](qa/four-cli-task.md)).
- "Real run" is a run of the built desktop app and server on Linux (KDE Wayland, or a private virtual display). "Agent-run" means an automated agent drove that run. Both used fake CLIs (shell scripts) unless the row says "real CLI". The raw files (logs, screenshots, timings) of these runs are kept outside the repository. The QA report row is the artifact that a reader can open.
- `D` is `src/apps/desktop`, `H` is `src/apps/office-harnessd`.

## 2. Requirements of the MVP

| Req | What | Linux | macOS and Windows | Evidence |
| --- | --- | --- | --- | --- |
| R1 | Single panel | PASS | NO-EVIDENCE | One list with status and last line of 30 agents, 360 of 360 lines in the list within 736 ms ([0003 qa-report](../specs/changes/archive/0003-panel-practicality/qa-report.md), Manual QA, SC-001 row). `D/e2e/panel.spec.ts:128`, `:273`, `:552`. `D/e2e/panel-scale.spec.ts`. |
| R2 | Deep hierarchy, 12 or more agents | PASS for 15 agents | NO-EVIDENCE | A 15-agent, 3-level company built by keyboard in the real app ([0002 qa-report](../specs/changes/archive/0002-agent-hierarchy/qa-report.md), SC-001 agent run). Placement rules without a cap: `src/modules/hierarchy/domain/src/services/tree_rules.tests.rs:282`. Over the wire: `H/tests/agent_call.rs:272`, `:558`, `H/tests/agent_subtree.rs:178`. 30 live agents over the wire: `H/tests/agent_subtree.rs:408` (0002 SC-002). |
| R3 | Always on | PASS, with fake CLIs | Windows: FAIL (60 s limit, VM run). macOS: NO-EVIDENCE | 5 of 5 agents ran with the app closed for 2 h 53 min ([0001 qa-report](../specs/changes/archive/0001-office-server-and-terminal/qa-report.md), SC-003). `src/modules/terminal/infrastructure/tests/terminal_runtime.rs:108`. The start after a machine restart and login is NO-EVIDENCE on Linux (0001 SC-004, AC-03). On a Windows virtual machine the server started by itself after two restarts and all data was present, but it was ready 110 s and 171 s after the login ([Windows report](qa/windows-hands-on.md)). |
| R4 | Self-host, no data out | PASS | PASS for the token and loopback tests, NO-EVIDENCE for the rest | 0 outside connections in 2 h 56 min, `strace` plus 363 `ss` samples (0001 SC-007). 0 files changed in CLI configuration: `H/tests/sessions_portable.rs:197`. Token and loopback refusals: `H/tests/access_gate.rs:61`, `:180`, `:190`. No test from a second machine ran. |
| R6 | Real terminal | PASS | NO-EVIDENCE | Typed characters p95 58 ms in the real app (0001 SC-001). A real `claude` ran start, prompt, keyboard approval, Ctrl+C, and continue; a real `opencode` ran 4 of 5 steps (0001 SC-002). `H/tests/terminal_protocol.rs:73`. `D/e2e/terminal.spec.ts:68`, `:92`. The four-CLI task (AC-01) is NO-EVIDENCE on Linux: both faults that its run found are repaired, and it was not repeated ([four-CLI run](qa/four-cli-task.md)). |
| R7 | Office scene | PASS | NO-EVIDENCE | The scene is now the office building of 0032, which modified the 0005 criteria. Real run of all seven 0005 criteria ([0031 to 0033 qa-report](../specs/changes/archive/0031-window-regions/qa-report.md), "0032 modified success criteria"). `D/e2e/office-building-timed.spec.ts:40`, `:55`, `:116`, `:160`, `:195`. Living spec: [`specs/living/office-scene/SPEC.md`](../specs/living/office-scene/SPEC.md). |
| R9.1 | Open a terminal with one click or key | PASS | NO-EVIDENCE | 30 agents, 20 of 20 opens, slowest 0.295 s (0031 qa-report, SC-002). `D/e2e/window-opening.spec.ts:80`. Shortcuts 1 to 9 and the switcher: `D/e2e/panel.spec.ts:367`, `:552`. |
| R9.2 | One list with status and last output | PASS | NO-EVIDENCE | 0003 SC-001 row above. `D/e2e/panel.spec.ts:273`. Server last line: `src/modules/terminal/infrastructure/tests/terminal_runtime.rs:393`. |
| R9.3 | Switch project in one step | PASS | NO-EVIDENCE | `D/e2e/panel.spec.ts:128` (one control, one action). 20 of 20 switches in the real app (0031 qa-report, SC-003). `D/e2e/agents-view.spec.ts:80`. |
| R9.4 | Notification when an agent finishes or needs the user | PASS on KDE Plasma | NO-EVIDENCE | Notify call within 0.093 s (exit), 0.088 s (fail), 0.026 s (bell), and 0.046 s after the quiet period (waiting), and a popup on screen within 3 s, read from the accessibility tree (0003 qa-report, SC-004 row). The row creation: `src/apps/office-harnessd/tests/notifications.rs:54`. The OS toast itself is a test double in every automated test. |

## 3. Success criteria of 0001, 0002, 0003, and 0005

The "macOS and Windows" column says what CI proves on those systems. "None" means no run of any kind. A criterion marked "Rust CI" is proven by a Rust test that runs on that system in the `check` job. `cfg(unix)` test files do not run on Windows.

### 3.1 Spec 0001, office server and terminal

| SC | Criterion (short) | Linux | macOS and Windows | Evidence and note |
| --- | --- | --- | --- | --- |
| SC-001 | 95% of typed characters shown within 100 ms | PASS | None | Real run, debug build, keys sent through WebDriver: p95 58 ms, 1000 of 1000 matched. OS input latency is not in the number. |
| SC-002 | A full task in each of the four CLIs | NO-EVIDENCE | None | Run 2026-12-15 with the real, signed-in `claude` 2.1.341, `codex` 0.166.0, `opencode` 2.2.5, and `agy` 1.4.8 (`agy` replaces `gemini`): [four-CLI run](qa/four-cli-task.md). `claude` 5 of 5. `codex` 5 of 5 with a first prompt within 15 s of the start; with a later first prompt the session id was lost. This is repaired (#296): `H/tests/sessions.rs:288` sends the first line after that time, shortened for the test, and continues the session, with a stand-in `codex`. `opencode` 4 of 5; no approval question shown. `agy`: start and Ctrl+C pass; prompt and approval blocked by an account quota; continue was refused, because the server had no `agy` adapter. This is repaired (#299): `H/tests/sessions.rs:391` continues a conversation with a stand-in `agy`. The full run was not repeated. |
| SC-003 | 100% of agents still run after 60 minutes with the app closed | PASS | None | 2 h 53 min, 5 of 5 agents, fake CLIs. Not run with real CLIs. |
| SC-004 | Server runs within 60 s after restart and login, with all data | NO-EVIDENCE | Windows: FAIL (VM run). macOS: None | The headless part passes: a server started on an existing data folder answers an authenticated request within 60 s of the process start, with the agent, a setting, and the saved output of its last session all present (`H/tests/startup.rs:192`, `a_server_started_on_an_office_folder_answers_an_authenticated_client_within_a_minute_with_all_data`). Not proven on Linux: the start at login and a real machine restart. Waived by the owner on 2026-11-22. On Windows (2026-12-16, virtual machine, stub CLI, two restarts): the login item registered itself at the first app start, the server started by itself, and the agent and its saved output were present. It was ready 110.0 s and 171.4 s after the login event (the server itself 20.5 s and 23.1 s; Windows started the Run-key program 89.6 s and 148.3 s after the login). The limit is missed ([Windows report](qa/windows-hands-on.md)). |
| SC-005 | 0 files changed in CLI configuration | PASS | Rust CI on both | `H/tests/sessions_portable.rs:197`, fake CLIs that write nothing. |
| SC-006 | 100% of connections without a valid token refused, 0 from another machine | PASS | Rust CI on both, except `access_gate.rs:260` (unix only) | `H/tests/access_gate.rs:61`, `:73`, `:81`, `:131`, `:180`, `:190`, `:280`. Loopback bind and peer check are proven. No connection from a second machine was tried. |
| SC-007 | 0 outside connections in 1 hour | PASS | None | `strace` of the app, the server, and fake CLIs for 2 h 56 min. Real CLIs are outside the criterion. |
| SC-008 | First agent and typing within 2 minutes | NO-EVIDENCE | None | Needs a person who never used the app. Waived by the owner on 2026-11-22. |
| SC-009 | Edits to additions apply to the next session only | PASS | Rust CI on both | `H/tests/sessions_portable.rs:72`. Screen half on a mock core: `D/e2e/office.spec.ts`. |

### 3.2 Spec 0002, agent hierarchy

| SC | Criterion (short) | Linux | macOS and Windows | Evidence and note |
| --- | --- | --- | --- | --- |
| SC-001 | 15-agent, 3-level hierarchy built from the app in under 10 minutes | PASS (agent-run) | None | Real app, keyboard events only, 15 agents in 6.19 s. A person did not time it (waived by the owner on 2026-11-22). Mock-core flow: `D/e2e/hierarchy.spec.ts:591`. |
| SC-002 | 30 running agents all under the correct parents | PASS (Linux) | Rust CI on macOS only (`cfg(unix)`) | `H/tests/agent_subtree.rs:408`, `thirty_live_agents_in_three_levels_all_show_under_their_correct_parents`: 1 CEO, 3 leads, 26 members with fake CLIs, all 30 `working` at once, every parent read from `hierarchy.tree` and the descendant counts. The view twin on a mock core is `D/e2e/hierarchy.spec.ts:93`. |
| SC-003 | 20 disallowed requests, all refused and recorded | PASS (Linux) | Rust CI on macOS only (`cfg(unix)`) | `H/tests/agent_call.rs:1252`, `twenty_disallowed_agent_requests_are_all_refused_recorded_and_change_nothing`: 20 requests from a live lead (outside its subtree, on itself, person-only types, an unknown type, extra fields, a named actor, a lead child role). All 20 answer refused or invalid, 20 `refused` entries name the lead as actor with the reason, and the agent list and tree are unchanged. |
| SC-004 | 100 directives while the user types, all unbroken | PASS (Linux) | Rust CI on macOS only (`cfg(unix)`) | Amended by 0012 (directives wait while the person types). `H/tests/agent_directive.rs:684`, `a_hundred_directives_sent_while_a_person_types_wait_and_arrive_whole_after_the_input`: 100 directives in 10 waves of 10 (a target queue holds 20, 0012 FR-004) all wait while a person types; the person's text stays intact past the typing pause; after Enter all 100 arrive exactly once, in order, each as one unbroken input followed by Enter. Fake CLI, typing pause shortened to 1 s through a server option (default 30 s). |
| SC-005 | Delete of a lead removes N + 1; a cancel removes 0 | PASS | Rust CI on macOS only (`cfg(unix)`) | `H/tests/agent_subtree.rs:178`, `:234`. Screen half: `D/e2e/hierarchy.spec.ts:731`, `:766`. |
| SC-006 | A lead creates a member and sends a directive with 0 user actions | PASS | Rust CI on macOS only (`cfg(unix)`) | `H/tests/agent_call.rs:272`, `H/tests/agent_directive.rs:180`. |

### 3.3 Spec 0003, panel practicality

| SC | Criterion (short) | Linux | macOS and Windows | Evidence and note |
| --- | --- | --- | --- | --- |
| SC-001 | 30 agents listed, each change shown within 2 s | PASS (agent-run) | None | 360 of 360 line changes seen, p95 452 ms, max 736 ms. 30 stand-in CLIs also held for 20 s (2026-11-28 row). The change to waiting for input was not timed. |
| SC-002 | Terminal opens with 1 click or 1 shortcut, live output within 1 s | PASS | None | `D/e2e/panel.spec.ts:552` (mock core). Real server, 30 agents: 20 of 20 opens, slowest 0.295 s (0031 qa-report, SC-002). |
| SC-003 | Switch project with 1 action | PASS | None | `D/e2e/panel.spec.ts:128`. |
| SC-004 | Notification within 10 s of exit, fail, bell, and waiting | PASS (agent-run, KDE Plasma) | None | See R9.4. Not tested: a toast on macOS or Windows. |
| SC-005 | 100% of notifications made while the app was closed show as unread on reopen | PASS | Rust CI on both | `H/tests/notifications.rs:54`. |
| SC-006 | Last view shown within 3 s of opening | PASS (agent-run) | None | 5 starts, 0.61 to 0.69 s, debug build. `D/e2e/panel.spec.ts:760` has no time limit. |
| SC-007 | With 30 agents, find the waiting agent and type within 10 s | NO-EVIDENCE | None | Needs a person with a stopwatch. A keyboard path on a mock core runs in `D/e2e/panel-scale.spec.ts:103`. Waived by the owner on 2026-11-22. |

### 3.4 Spec 0005, office scene (as modified by 0031 and 0032)

All seven rows ran in the real app on Linux at `2dbfabd`, `3e84626`, or `0171bf2` (0031 qa-report) and have an automated twin that runs on Ubuntu only.

| SC | Criterion (short) | Linux | macOS and Windows | Evidence and note |
| --- | --- | --- | --- | --- |
| SC-001 | 12 agents, find a desk and open its terminal in under 10 s | PASS (agent-run) | None | 1.49 s by key presses. `D/e2e/office-building-timed.spec.ts:40`. Not timed by a person. |
| SC-002 | Status and line shown within 2 s, 50 changes of each kind | PASS | None | 50 of 50 within 2 s. `D/e2e/office-building-timed.spec.ts:55`. |
| SC-003 | Both views show the same status and line in 50 samples | PASS | None | 50 of 50 with quiet CLIs (two reads of a CLI that prints every second cannot match). `D/e2e/office-building-timed.spec.ts:116`. |
| SC-004 | 100 agents, opens in under 2 s, find and open in under 15 s | PASS | None | 0.024 s and 2.76 s. `D/e2e/office-building-timed.spec.ts:160`. |
| SC-005 | Keyboard only, open the view, a desk, and return | PASS | None | `D/e2e/agents-view.spec.ts:103`. The desk got focus by a script call in the real run, because Tab to it takes many stops. |
| SC-006 | A round trip keeps the choice and the agent, 20 of 20 | PASS | None | `D/e2e/agents-view.spec.ts:149`. |
| SC-007 | Reduce motion on: 0 moving elements | PASS | None | `D/e2e/office-building-timed.spec.ts:195`. Live reduce motion turned off again is not followed on WebKitGTK in the real app (0031 qa-report, finding 4); the later fix is proven headless only. |

### 3.5 Counts

| Spec | SC | PASS (Linux) | NO-EVIDENCE (Linux) | FAIL (Linux) |
| --- | --- | --- | --- | --- |
| 0001 | 9 | 6 | 3 | 0 |
| 0002 | 6 | 6 | 0 | 0 |
| 0003 | 7 | 6 | 1 | 0 |
| 0005 | 7 | 7 | 0 | 0 |
| Total | 29 | 25 | 4 | 0 |

## 4. MVP acceptance rows (PRD section 9)

| ID | Linux | macOS and Windows | Reason |
| --- | --- | --- | --- |
| AC-01 | NO-EVIDENCE | NO-EVIDENCE | 2026-12-15 run of `claude`, `codex`, `opencode`, and `agy` ([four-CLI run](qa/four-cli-task.md)): `claude` passes 5 of 5; `codex` passes 5 of 5, in that run only when the first prompt came within 15 s of the start (repaired, #296); `opencode` passes 4 of 5 (no approval question shown); `agy` was blocked at the prompt by an account quota and could not continue (repaired, #299). The full run was not repeated. |
| AC-02 | PASS (fake CLIs) | NO-EVIDENCE | 2 h 53 min with the app closed (0001 SC-003). |
| AC-03 | NO-EVIDENCE | Windows: FAIL (VM run). macOS: NO-EVIDENCE | No restart and login run on Linux (0001 SC-004). On Windows the run was made and the 60 s limit was missed (110 s and 171 s after the login), with all data present ([report](qa/windows-hands-on.md)). The headless start in under 60 s with all data passes (`H/tests/startup.rs:192`). |
| AC-04 | PASS | PASS (Rust CI) | `H/tests/sessions_portable.rs:197`. |
| AC-05 | PASS | PASS (Rust CI, one unix-only test) | `H/tests/access_gate.rs`. |
| AC-06 | PASS (agent-run) | NO-EVIDENCE | 0002 SC-001. |
| AC-07 | PASS | NO-EVIDENCE | 0003 SC-001 and SC-002. |

## 5. CI evidence

### 5.1 Workflows

- Workflow `ci` ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml)), job `check`, matrix `os: [ubuntu-latest, macos-latest, windows-latest]`. The jobs are named `check (ubuntu-latest)`, `check (macos-latest)`, and `check (windows-latest)`. It runs on a pull request and on a push to `main`, and it skips changes that touch only `specs/`, `docs/`, or `*.md`.
- Per OS, the steps that run:

  | Step | Ubuntu | macOS | Windows |
  | --- | --- | --- | --- |
  | Prepare sidecar | yes | yes | yes |
  | `cargo test --workspace` (Rust tests, including the server integration tests) | yes | yes | yes |
  | Rust format, clippy, boundaries | yes | no | no |
  | Webview check, lint, format | yes | no | no |
  | Webview tests (`bun test src`) | yes | no | no |
  | Playwright e2e (Chromium, mock core) | yes | no | no |
  | `tauri build --no-bundle` | yes | no | no |

- Before 2026-11-18 (PR #57, an owner decision) every step ran on all three OSes. The runs on 2026-11-18, for example 44344488502 (PR #53, scene view), ran the webview tests and Playwright on macOS and Windows too.
- Workflow `release` ([`.github/workflows/release.yml`](../.github/workflows/release.yml)) builds unsigned installers on the same three OSes. It runs by hand and runs no tests.
- The 0005 QA report states that the unit and webview tests run on all three systems. That is no longer true (see the table above).

### 5.2 Runs

| Commit | Run | Conclusion | `check (ubuntu-latest)` | `check (macos-latest)` | `check (windows-latest)` | Note |
| --- | --- | --- | --- | --- | --- | --- |
| `d57a6e1` (current `main`) | [47526350082](https://github.com/ahmet-cetinkaya/office-harness/actions/runs/47526350082) | success | success (all steps) | success (Rust tests only) | success (Rust tests only) | Push, 2026-12-05. |
| `50e5805` (merge of #77, the last 0005 code PR; build under test of the 0005 QA report) | [44539857417](https://github.com/ahmet-cetinkaya/office-harness/actions/runs/44539857417) | success | success (all steps) | success (Rust tests only) | success (Rust tests only) | Push, 2026-11-19. |
| `aca312f` (0031 to 0033, the office building that replaced the 0005 scene) | [47106687907](https://github.com/ahmet-cetinkaya/office-harness/actions/runs/47106687907) | success | success | success | success | Push, 2026-12-03. |

Two limits on the 0005 run:

- `50e5805` is not in the history of `main` any more. The branch `backup/main-pre-rewrite-2026-11-26` keeps it. The same change on today's `main` is `871e042` (#77), which has no CI run under that hash. The run above is the run of the old hash.
- The 0005 PRs are #53, #55, #69, #70, #72, and #77. Their heads passed on three OSes (for example 44537846067 for #77, 44518211169 for #69, 44344488502 for #53). On macOS and Windows, only #53 ran the webview and Playwright steps; the later ones ran the Rust tests only.

Run 47141800555 on `4e1e659` failed on `check (macos-latest)` in the Rust tests step; the next push runs (47144209476, 47150167367, and 47526350082) passed. This report did not look at the cause.

### 5.3 What this gives for 0005 acceptance

- **Linux:** the Playwright suite and the real run pass (section 3.4).
- **macOS and Windows:** CI shows only that the Rust workspace builds and its tests pass. The scene is webview code with no Rust, so no CI job tests it on those systems. The 0005 criteria on macOS and Windows are NO-EVIDENCE. The waiver by the owner accepts this; it does not turn it into a PASS.

## 6. Closing the NO-EVIDENCE rows

A "small headless test" here means a test of at most one file that runs in the existing CI job without a display, a real CLI, or a person. The rows of 0002 SC-002 and SC-003 are closed by tests added with this report; the other rows are proposals, not written yet.

| Item | Can a headless test close it? | Where it would go |
| --- | --- | --- |
| 0001 SC-002 (AC-01), real CLIs | No. It needs real signed-in CLIs. Run by hand on 2026-12-15. Its two product faults are repaired (#296, #299) and tested with stand-in CLIs; a re-run of `codex` and `agy` is open. | [four-CLI run](qa/four-cli-task.md) |
| 0001 SC-004 (AC-03), restart and login in 60 s | Done in part. `a_server_started_on_an_office_folder_answers_an_authenticated_client_within_a_minute_with_all_data` starts `office-harnessd` on a filled data folder and asserts an answer within 60 s with every record present. The login-start registration and a machine restart stay owner-only on Linux and macOS. On Windows they were run by hand on 2026-12-16 ([report](qa/windows-hands-on.md)). | `H/tests/startup.rs:192` |
| 0001 SC-008, first use in 2 minutes | No. It needs a person. | None |
| 0002 SC-002, 30 live agents under correct parents | Done. `thirty_live_agents_in_three_levels_all_show_under_their_correct_parents` creates 1 CEO, 3 leads, and 26 members with fake CLIs, starts them, reads `hierarchy.tree`, and compares every parent. | `H/tests/agent_subtree.rs:408` (Linux and macOS only) |
| 0002 SC-003, 20 disallowed requests in one test | Done. `twenty_disallowed_agent_requests_are_all_refused_recorded_and_change_nothing` sends 20 requests of the known refusal classes and asserts 20 refusals and 20 records. | `H/tests/agent_call.rs:1252` (Linux and macOS only) |
| 0002 SC-004, 100 directives while the user types | Done. `a_hundred_directives_sent_while_a_person_types_wait_and_arrive_whole_after_the_input`, with the typing pause shortened through a server option in the test office. | `H/tests/agent_directive.rs:684` (Linux and macOS only) |
| 0003 SC-007, find the waiting agent and type in 10 s | No for the person. The keyboard path exists on a mock core. | `D/e2e/panel-scale.spec.ts:103` (already there) |
| macOS and Windows, all webview criteria | Yes, by CI configuration, not by a test: run `bun test src` and Playwright on the two systems. The owner chose Linux only in #57. | `.github/workflows/ci.yml` |
| Windows, the `cfg(unix)` flows (0002 SC-005, SC-006, directives) | Not small. The fake CLIs of those files are shell scripts. | `H/tests/agent_call.rs`, `agent_subtree.rs`, `agent_directive.rs` |
| macOS and Windows, a notification toast | No. The Tauri plugin call is a test double. A person must see the toast. | None |

## 7. Checks only the owner can do on a real desktop

None of these is a PASS today. Rows 1 to 7 follow the "Owner hands-on rows" of the [0031 to 0033 QA report](../specs/changes/archive/0031-window-regions/qa-report.md).

1. **Live theme switch.** Change the desktop color scheme dark to light and back. The window must follow within 2 seconds (0033 SC-006).
2. **200% zoom.** Use a 200% display scale, or the zoom key at 1440 by 900. Check each region, Back, and no sideways scroll (0033 SC-004). The earlier runs used a halved window and `GDK_SCALE=2`, not a person at a real display.
3. **OS notifications.** Open an agent on the Terminal tab, focus another window, ring the bell, and see one OS toast and one Needs you item (0031 SC-009). Repeat on macOS and Windows, where no run exists. Also check the muted and blocked-permission cases there.
4. **Screen reader.** Read the landmarks, the floors, the desks, and one status change with a real screen reader. On Linux, announcements stay silent: a known limit of WebKitGTK, not of the app (0003 and 0005 known gap, waived on 2026-11-22). Checked again on 2026-12-13 with Orca 50.2, WebKitGTK 2.54.1, and at-spi2-core 2.60.6 on a static page: 14 markups stayed silent, the app's own announcer included (polite and assertive live regions, the `status`, `alert`, and `log` roles, an `output` element, and a label, description, or text change of the focused button). WebKitGTK puts the new text in the accessibility tree but sends no text-change or announcement event to AT-SPI, so Orca has nothing to speak. Only a move of keyboard focus was spoken. The announcer markup stays as it is, because it is correct for other screen readers; a Linux fallback that moves focus would need its own spec.
5. **Reduce motion toggle.** Turn the system setting on and off while the office view shows (0031 finding 4).
6. **Light terminal and look.** Read a light-theme terminal with the 16 ANSI colors, judge the building against the design, and check the character art for any vendor likeness (0032 SC-007).
7. **A real `claude` permission prompt and `/compact`.** Check that the row and the desk show "asks permission" and "compacting" (0032 PB-2).
8. **Real key presses.** Press the default app shortcuts (Alt+0 to Alt+9, Ctrl+Shift+K, Ctrl+Shift+J, Ctrl+Shift+H; Cmd on macOS) on the physical keyboard on KDE, GNOME, Windows, and macOS, with a screen reader on. The runs sent keys through WebDriver, which skips the compositor.
9. **AC-01.** The Linux run of 2026-12-15 is in the [four-CLI run](qa/four-cli-task.md). Left: the `agy` prompt and approval steps after its quota resets, a re-run of `codex` with a late first prompt and of `agy` with a continue, now that both are repaired, and `claude` on macOS and Windows.
10. **AC-02 with real CLIs.** Keep the app closed for 60 minutes with real agents running, then reopen and compare the output. The 2 h 53 min run used fake CLIs.
11. **AC-03.** Restart the machine, log in without opening the app, and time the server start (limit 60 seconds). Then list the office and compare the data. Done on Windows on 2026-12-16 with a result of FAIL on the time ([report](qa/windows-hands-on.md)); still open on Linux and macOS.
12. **0001 SC-006, second machine.** Try to reach the server from another machine and see the attempt fail.
13. **Person-timed rows.** 0001 SC-008 (first use in 2 minutes), 0002 SC-001 (15 agents in 10 minutes), 0003 SC-007 (find and type in 10 seconds), and 0005 SC-001 and SC-004 (find a desk in 10 and 15 seconds).
14. **macOS and Windows hands-on rows.** Decide whether to run them, or to keep the waiver and change the wording of PRD section 9 to match. One Windows run exists (2026-12-16, 0001 SC-004 and AC-03 only, see the [report](qa/windows-hands-on.md)); the other Windows rows and all macOS rows are still open.
