---
status: draft
spec: specs/changes/0080-agent-private-files/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: The office's private files stay out of the agents' reach (0080)

## Summary

The private files (token, database, store key file and name file, server log and lock, stored output) move into one private folder, `private/`, inside the data folder. On Linux and macOS every agent session then starts through a hidden subcommand of the server program, `office-harnessd confine`, which hides that folder from the session and from everything the session starts, and then runs the agent's CLI unchanged. Where the OS refuses (or on Windows) the session starts as today, one action record entry says why, and the Office token card says so. The card never claims more than the mechanism closes ("hidden from agent file reads"), and the documentation names the 7 reaches that stay open.

**Shape of the work:** 9 tasks (T0 to T8), one pull request together with the spec, one signed commit per task. Heavy runs go through the shared heavy-run lock, one at a time. Nothing is pushed before the person who merges asks for it.

## Goal

FR-001 to FR-009, the MODIFIED entry `0001/FR-009`, PB-1 to PB-5, and SC-001 to SC-010 of the spec hold on the delivered state, with the evidence gaps of "Evidence limits" named.

## Start gate

The plan is `approved` (an independent plan gate). The spec is on the same local branch as the code and goes out with it; its status stays `draft` until the person who merges approves it.

## Context (paths found)

- **Layout and paths:** `src/apps/office-harnessd/src/config/server_config.rs` holds every file name and `Config::*_path`. `bootstrap/` builds the stores from those paths: `access_services.rs:35` (token, `FileTokenStore::open`), `services.rs:160` (database), `secret_services.rs:50,68` (key file, office id), `server_log.rs:66` (log), `instance_lock.rs` (lock: `try_lock` on `server.lock`, `AlreadyRunning` when held), `terminal_services.rs:119` (output folder). `src/shared/private-fs` opens and replaces files with owner-only rights (and a Windows access list).
- **The app reads the token:** `src/apps/desktop/src-tauri/src/connection/data_folder.rs` (`read_token`, `read_server_file`); the token view is `src/apps/desktop/src/modules/token/` and `modules/access/views/not-authorized-view.svelte`.
- **Backup coverage:** `bridges/backup_rules/coverage.rs` lists every entry of the data folder and fails a test when one is in neither list (0061).
- **How a session starts:** `bridges/terminal_launcher.rs` (`prepare` builds the complete environment, `spawn_prepared` calls the runtime) then `src/modules/terminal/infrastructure/src/services/pty_host.rs::spawn_in_pty` (`portable_pty`, `CommandBuilder`, `env_clear` then the request's environment). `portable-pty` 0.9.0 closes every fd above 2 in the child and calls `setsid`, so the shim can report only through its exit code and files.
- **Process view:** `process_tree.rs` (`ps`, `killpg`), `process_inspection/`, `bridges/process_probe_bridge.rs`, `agent/application/.../session_process_recorder.rs` (what the office records as the CLI process).
- **The server already refuses memory reads of itself:** `bootstrap/process_hardening.rs` (`PR_SET_DUMPABLE=0`, Linux). It stays.
- **Subcommands of the program:** `cli/command.rs` (`register`, `unregister`, `status`), `cli/agent_call.rs` (the call helper), `cli/hook_report.rs`.
- **Action record:** `src/modules/audit/domain/src/action_kind.rs`, `action_record.rs`; entries go to every user client as `action.recorded` (0001 client protocol contract) and show in the agent's details.
- **Packaging:** `src/apps/desktop/src-tauri/tauri.conf.json` (`deb`, `appimage`, `dmg`, `nsis`); CI runs on ubuntu, macos, and windows (`.github/workflows/ci.yml`).
- **Advisor read (Linux and macOS mechanism):** adopted as decisions D1 to D4 below. It could verify nothing on a running system; the unverified points are named in "Evidence limits".

## Decisions

- **D1 (the private folder):** `<data folder>/private/`, mode 0700 (Windows: the existing owner-only access list). It holds `token`, `office.db` with `office.db-wal` and `office.db-shm`, `secrets.key`, `secret-office-id`, `server.log`, `server.lock`, `output/`. Outside stay `server.json`, `hooks/`, `worktrees/`, `bin/`. Every `Config::*_path` of those files points into it; `Config::private_folder_path()` is new. The app reads the token at `private/token`. At every start the server checks with `lstat` that `private` is a real folder owned by the OS user (not a link); otherwise the start fails with a clear message and moves nothing.
- **D2 (the move, FR-004):** a pure planner lists the names above that exist in the old place. Rules: (1) no move unless no other server runs, judged by `try_lock` on `server.lock` in the old place and in `private/` (an older server holds the old one); (2) each file moves by `rename` (same filesystem; `EXDEV` counts as "could not finish"), the database triple in one group; (3) on any error the moves already done are undone in reverse order, the old layout is served, and the reason is `the move did not finish`; with another server running the reason is `another server runs` and nothing moves; (4) a crash in the middle leaves a mixed layout, and the next start finishes it forward (the planner is idempotent: a name found in the old place and not in the new one moves; a name found in both places stops the move as `could not finish`); (5) after the move one note file `MOVED-private-files.txt` stays in the old place, holding the name of the new place and no value; (6) a moved file with a link count above 1 (`token`, `secrets.key`) is rewritten into a new inode so that an earlier hard link no longer reaches it. The documentation advises regenerating the token after the first hidden start.
- **D3 (Linux mechanism, FR-002, FR-003, FR-009):** the program has a hidden subcommand `confine [--probe] --data-folder <d> -- <program> <args>` (not in `--help`, not in the agent API). Sequence: `unshare(USER|NS|PID)`, write a 1:1 `uid_map`, `setgroups deny`, `gid_map`; make `/` `rslave`; fork. The child is PID 1 of the new PID namespace: it mounts a fresh `/proc`, mounts a `ro,nosuid,nodev,noexec` empty tmpfs over `<d>/private`, remounts `<d>/bin` and `<d>/hooks` read-only (bind, `ro`), verifies itself (a `stat` of `private/token` fails, `/proc` shows no outside pid), closes fds from 3, forks the CLI as PID 2 and then only reaps children and forwards `SIGTERM`, `SIGHUP`, `SIGINT`, and `SIGQUIT` to PID 2; it exits with PID 2's status. The outer process forwards the same signals to PID 1, waits, and exits with the same status (re-raising the signal). Environment, working folder, and the controlling terminal are the ones the shim got, unchanged (FR-003). Landlock and an outside `bwrap` are rejected: Landlock is an allow-list over folder trees and cannot leave out one folder without breaking new entries in `$HOME`; `bwrap` is an extra program that is not installed everywhere.
- **D4 (macOS mechanism):** the same subcommand builds a Seatbelt profile (pure function, unit-tested on every OS): `(allow default)`, `(deny file-read* file-write* (subpath <realpath private>))`, `(deny file-write* (subpath <realpath bin>) (subpath <realpath hooks>))` (a hook file stays readable), and `(deny file-write* (literal <each parent of private>))` so that a rename of a parent cannot move the folder out of the rule. It calls `sandbox_init` and then `exec`s the CLI (pid unchanged). Other processes have no readable entries on macOS (only path strings), so that reach is closed by construction.
- **D5 (the probe and the per-session state, FR-005, FR-009):** before each session the server runs `confine --probe` (the same sequence against the real folder; exit code = the reason). Probe passed: the session starts through `confine` with `--require`, which never falls back (a failure after the probe fails closed and the start reports it). Probe failed, or Windows: the session starts as before and is "not hidden" with the reason (`this system does not allow it`, `Windows does not offer this yet.`). One entry in that agent's action record with the office as actor, once per start (new kind `PrivateFilesNotHidden`, detail = the reason). The state is kept per session in memory (session id to state) and removed when the session ends. Cause strings come from the probe's exit codes: userns off, namespace limit, mount refused, proc refused, folder not found.
- **D6 (the card, SC-010):** a pure function `protectionLine(state)` builds the only strings: `Private files: agents on this machine can read them` + reason (any running session is not hidden, or the move did not finish, or another server runs), `Private files: no agent session is running` (+ `Windows does not offer this yet.` on a system that cannot hide), `Private files: hidden from agent file reads`. A test lists every state and checks that no line contains `hidden from agents` or a bare `hidden`. The server answers one new request `office.protection` (`{state, reason}`) and pushes `protection.changed` to every user client when it changes; the contract is `contracts/protection.md`.
- **D7 (process identity):** the office records the CLI process, not the shim: the session process recorder and `process_probe_bridge` skip a process whose program is the program's own `confine` subcommand and use its descendant that is not the shim. `process_tree` keeps `killpg(root)` plus a `SIGTERM` to PID 1 of the shim, which forwards it. `force_end` sends `SIGKILL` to the shim PID 1 (it ends every process of the namespace, detached ones included).
- **D8 (packaging):** on Ubuntu 23.10 and later `unshare` succeeds and `mount` fails with `EPERM` when `kernel.apparmor_restrict_unprivileged_userns` is 1. The `.deb` installs an AppArmor profile with the `userns,` permission for the installed path of the program, and the session shim runs the installed program when it exists (`current_exe` when it is in the installed place). If Tauri's `deb` settings cannot install the profile, T7 records it as a gap and the card says not hidden with the cause; no hand-installed file is asked of the person.
- **D9 (residual reaches):** closed on Linux as a side effect: cron and at (setuid is not honored in the namespace) and rootless containers (they fail). Not closed and named in the documentation: ssh to localhost, scheduled jobs, user-level services and the desktop message bus, terminal multiplexer and editor sockets, container engines, the person's desktop, any program of the person (A7, 7 reaches). Side effects of the namespace that the documentation names: no `sudo`, `su`, `pkexec`, `crontab`, `at`, `fusermount` from a session; files owned by root show as `nobody`; a session cannot see or signal processes outside it (`ps`, `lsof -ti | xargs kill`, `strace -p`); lockfiles that test a pid across the boundary can misjudge; detached processes end when the session ends.

## Scope

In: FR-001 to FR-009, the MODIFIED entry, PB-1 to PB-5, SC-001 to SC-010; the Linux and macOS mechanism; the move; the card line; the action record kind; the documentation; the AppArmor profile for the `.deb`. Out: Windows hiding (A3), the keyring (A5), hook file contents (A6), attaching to a running program (A7), a separate OS user, a check of the process behind a connection, a setting that refuses to start unhidden agents, and a network namespace.

## Spec amendments

Made in T0 with the plan: A7 now lists 7 residual reaches (was 4); the container row of the edge cases says that a container engine resolves the path outside the session (residual); FR-002 gains the clause that the login copies of the program and the hook settings files are readable but unchangeable by the session (D3, D4), and SC-001 gains 2 attempts (28 of 28) and the session's own hook read (14 of 14); SC-008 counts the 7 reaches. The reason: a session that can change the login copy of the program plants code that the login start runs later, outside every namespace.

## Tasks

### T0 Align the branch and the spec

Merge `origin/main` into the branch with a merge commit. Commit the spec amendments (the text is already in the working tree) with the plan and `contracts/protection.md`. Acceptance: `git merge-base --is-ancestor origin/main HEAD`; prettier clean; the scan for dashes, arrows, zero-width characters, and office names is clean.

### T1 Paths, the private folder, and the app's token path (FR-001, D1)

Add `PRIVATE_FOLDER` and `Config::private_folder_path()`; point `token_path`, `database_path`, `secret_key_path`, `secret_office_id_path`, `lock_path`, `log_path`, `output_folder_path` into it. Create the folder (0700) with the `lstat` and owner check at the start of `bootstrap`. Move the token read of `data_folder.rs` and every test helper that builds these paths (`tests/support/server_process.rs`, `server_config.tests.rs`, `data_folder.tests.rs`, `file_token_store.tests.rs` as needed). Update `coverage.rs` for the new entry names. Acceptance: SC-009 on the new layout (4 groups inside `private/`, owner-only), SC-007 (token regeneration, export and import, other data folder) pass; app reads the token from `private/token`.

### T2 The move with undo and the single-server check (FR-004, D2)

`layout_migration` module: planner (pure), executor (rename, undo), crash resume, note file, link-count rewrite, lock judgment. Runs before the log opens, so its outcome is held in a value (`MoveOutcome`) that the card state and the first log lines read. Acceptance: SC-003 (old layout with 5 agents, 3 projects, 2 secrets; same token; counts equal; 0 files left; note file holds no value; second start moves 0), SC-004 (read-only folder, error after the first file, older server running, stop in the middle), run on Linux here; Windows and macOS in CI.

### T3 The Linux shim (FR-002, FR-003, D3)

`confine` subcommand: `--probe` and `--require`, namespace setup, PID 1 and PID 2, mounts, signal forwarding, exit status, read-only `bin/` and `hooks/`, self-check. Reason codes for the probe. Tests: pure argument and reason-code tests everywhere; real-namespace tests that skip with a printed reason when the probe fails on the machine. Acceptance (where the probe passes): the 4 attempts and the entry attempts (open file, root and working-folder link, environment of the server, another process, a detached process of the session) read 0 bytes; writes to `bin/` and `hooks/` fail while the session's own hook file reads; exit status and `SIGTERM` pass through; no zombie; a stat of an outside pid fails.

### T4 The macOS shim (FR-002, D4)

Profile builder (pure, unit-tested on every OS with `realpath` injected) and the `sandbox_init` call under `cfg(target_os = "macos")`, then `exec`. Acceptance: profile unit tests pass here; the macOS CI job compiles and runs the profile tests; the behavior on a Mac is in "Evidence limits".

### T5 Start sessions hidden, the per-session state, and the record (FR-002, FR-009, D5, D7)

`terminal_launcher`/`spawn_in_pty` start the program through `confine` when the probe passes; per-session state registry; new action kind `PrivateFilesNotHidden` (domain, SQLite mapping, wire, details label in the app); process identity fix (D7). Acceptance: SC-001 and SC-002 on the 7 kinds (fake CLIs for the CLIs, a real shell for the general command, a temp), where the probe passes; SC-005 mixed case with a forced probe failure for one session; the call helper, git in the worktree, and the environment compare equal with and without the shim (FR-003, PB-2); SC-006 scan of environment, command line, briefing, and replay.

### T6 The protection request and the card line (FR-005, D6)

Contract `contracts/protection.md`; handler and event; `protectionLine`; the line in the Office token card with its loading and error states and Retry; the app test of SC-010; accessibility check of the line (read with the card). Acceptance: SC-005 and SC-010; `bun test src`, `bun run check`, `bun run lint`, `bun run format:check`; the e2e spec that names the token card, if any (grep first), passes through the heavy-run lock.

### T7 Documentation and packaging (FR-008, D8, D9)

`docs/operations.md`, the pages about the data folder, the token, and agents (`docs/agent-api.md`, `docs/using-the-app.md`): what the private folder holds, what a session can and cannot read, Windows and refusing systems, the 7 residual reaches by name, the side effects of D9, the advice to regenerate the token after the first hidden start, the files to move by hand when going back to an older version, and the new place of the token for the regeneration steps; the not-authorized text of the app (0001/FR-027). The AppArmor profile in the `.deb` settings (or the recorded gap). Acceptance: SC-008 (3 statements, 2 places, 7 reaches).

### T8 Ship and final verification

Ship step of the spec contract: the new living spec `specs/agent-confinement/SPEC.md`, the MODIFIED `0001/FR-009` replaced in `specs/server-and-terminal/SPEC.md`, the stale statements of 0026 (threat table T3, A2) and 0024/A3 updated, the change moved under `specs/changes/archive/`. Final verification: the Rust tests of the touched crates and the office-harnessd integration suite through the heavy-run lock, clippy `-D warnings`, the frontend gates, the real-surface QA of "QA and evidence". Acceptance: every row of Traceability has evidence; gaps are named.

## Commit strategy

`per-task`: T0 `docs(spec)`, T1 `refactor(office-harnessd)`, T2 `feat(office-harnessd)` (the move), T3 `feat(office-harnessd)` (Linux shim), T4 `feat(office-harnessd)` (macOS shim), T5 `feat(terminal)`, T6 `feat(desktop)`, T7 `docs`, T8 `docs(spec)` (ship). Signed, Conventional Commits, no office or agent names, no card keys. Approval of the plan authorizes these local commits only; no push.

## QA and evidence

- **Heavy runs:** one at a time through the shared heavy-run lock, in the background with polling, one log per run, `CARGO_TARGET_DIR` of the build cache; exclude `office-harness-desktop` from workspace runs of office-harnessd. Crates: `office-harnessd`, `terminal-*`, `audit-*`, `access-*`, `private-fs`, `wire`.
- **Real surface (this machine, Linux):** a scratch data folder and a scratch HOME; start the server, 14 sessions through the shim with fake CLIs and a real shell; run SC-001 attempts from inside the shell; read the card line through the app test double; force a probe failure with a probe override variable of the test build only. A real `claude` agent is not run.
- **Second Linux condition:** user namespaces blocked (sysctl set to 0 in a throwaway namespace-less container or by a probe override) to see the reason, the not-hidden line, and the one record entry.
- **Evidence kept** under `.agents/work/0080-agent-private-files/evidence/`; secrets never written to a log, screenshot, or report; token values are never printed (counts and byte numbers only).

## Evidence limits (named, not hidden)

1. **macOS** is compiled and its profile tests run in CI; this machine has no Mac, so SC-001 and SC-002 on macOS, and especially whether `sandbox_init` inside a CLI's own sandbox (nested sandboxes of Codex, Claude, and Gemini) works, are unverified until a Mac or the CI macOS job runs them. If a nested sandbox fails with `EPERM`, the session on macOS must start not hidden with the reason; T4 builds that fallback and tests it with a forced error.
2. **Windows** gets the move and the card line only (A3); its CI job runs them.
3. **The AppArmor profile** of D8 is checked only as a packaging file here; the behavior on Ubuntu 24.04 needs that system.
4. **OpenSSH owner checks** (git push over ssh from a session, where files owned by root show as `nobody`) are not tested here.

## Rollback

All work is on the local branch. Each task is one commit; reverting T5 to T3 returns sessions to the old start path, and reverting T2 and T1 returns the layout (a data folder already moved by a run of T2 moves back by hand: the note file names the files). The move never deletes a private file.

## Traceability

| Entry                                         | Tasks      | Evidence                                               |
| --------------------------------------------- | ---------- | ------------------------------------------------------ |
| FR-001 layout                                 | T1, T2     | SC-009, SC-003, layout test of the paths               |
| FR-002 hidden start, entries, bin and hooks   | T3, T4, T5 | SC-001 (112, 168, 28), shim tests                      |
| FR-003 unchanged environment and helpers      | T3, T5     | SC-002, environment comparison test                    |
| FR-004 move                                   | T2         | SC-003, SC-004                                         |
| FR-005 card line                              | T6         | SC-005, SC-010                                         |
| FR-006 same results                           | T1, T2     | SC-007                                                 |
| FR-007 no path or value in the session        | T5         | SC-006                                                 |
| FR-008 documentation                          | T7         | SC-008                                                 |
| FR-009 not hidden start and record            | T5         | SC-005                                                 |
| MODIFIED 0001/FR-009                          | T1, T8     | SC-009, ship step                                      |
| PB-1 token proof and agent connection         | T5         | `agent_call` and handshake tests unchanged and green   |
| PB-2 CLI environment                          | T3, T5     | environment comparison test                            |
| PB-3 token regeneration, key custody, backup  | T1, T2     | SC-007, backup coverage test                           |
| PB-4 status hooks                             | T3, T5     | hook tests green; session reads its hook file (SC-001) |
| PB-5 local-only connections, own terminal tab | T5         | terminal protocol tests green                          |

## Risks

- **Mount and PID namespace on a system with a locked-down kernel:** handled by the probe and the not-hidden fallback (D5); never a failed start.
- **A session that cannot see outside processes** may break a CLI that relies on one (IDE lockfiles, port-killing helpers): listed in the documentation; CLIs are exercised in T5 with fake CLIs only, and real CLIs are an evidence limit.
- **The server's own files outside `private/`** (`bin/`, `hooks/`, `worktrees/`) stay writable to the person; only `bin/` and `hooks/` are made unchangeable to a session (D3, D4).
- **A renamed or replaced data folder:** a session can rename a folder that the person owns; the `lstat` and owner check at start (D1) and the document list limit the harm; it is not closed.
- **Rewriting a hard-linked token** changes its inode: the app reads the token at each attempt, so it follows.
- **Probe and start race:** `--require` fails closed after a passed probe; the start then reports the reason and is recorded.
