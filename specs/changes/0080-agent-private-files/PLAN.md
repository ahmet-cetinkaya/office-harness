---
status: draft
spec: specs/changes/0080-agent-private-files/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: The office's private files stay out of the agents' reach (0080)

## Summary

The private files (token, database, store key file and name file, server log and lock, stored output) move into one private folder, `private/`, inside the data folder. On Linux and macOS every agent session then starts through a hidden subcommand of the server program, `office-harnessd confine`, which hides that folder from the session and from everything the session starts, and then runs the agent's CLI unchanged. Where the OS refuses (or on Windows) the session starts as today, one action record entry says why, and the Office token card says so. The card never claims more than the mechanism closes ("hidden from agent file reads"), and the documentation names the 10 reaches that stay open.

**Shape of the work:** 9 tasks (T0 to T8), one pull request together with the spec, one signed commit per task (T0 is a check and has none). Heavy runs go through the shared heavy-run lock, one at a time. Nothing is pushed before the person who merges asks for it.

## Goal

FR-001 to FR-009, the MODIFIED entry `0001/FR-009`, PB-1 to PB-5, and SC-001 to SC-010 of the spec hold on the delivered state, with the evidence gaps of "Evidence limits" named.

## Start gate

The plan is `approved` (an independent plan gate). The spec is on the same local branch as the code and goes out with it; its status stays `draft` until the person who merges approves it.

## Context (paths found)

- **Layout and paths:** `src/apps/office-harnessd/src/config/server_config.rs` holds every file name and `Config::*_path`. `bootstrap/` builds the stores from those paths: `access_services.rs:35` (token), `services.rs:160` (database), `secret_services.rs:50,68` (key file, office id), `server_log.rs:66` (log), `instance_lock.rs` (`try_lock` on `server.lock`, `AlreadyRunning` when held), `terminal_services.rs:119` (output folder). `src/shared/private-fs` opens and replaces files with owner-only rights (and a Windows access list).
- **Entry points:** `src/apps/office-harnessd/src/main.rs`: `main()` dispatches `hook_report` before any runtime; `run_with_runtime` is `#[tokio::main]` and holds the other subcommands (`cli::split_command`, the call helper) and the server. A multi-thread runtime has started worker threads there.
- **The app reads the token:** `src/apps/desktop/src-tauri/src/connection/data_folder.rs` (`read_token`, `read_server_file`); the token view `src/apps/desktop/src/modules/token/`; `modules/access/views/not-authorized-view.svelte`.
- **Backup coverage:** `bridges/backup_rules/coverage.rs` lists every entry of the data folder and fails a test when one is in neither list (0061).
- **How a session starts:** `bridges/terminal_launcher.rs` (`prepare` builds the complete environment, `spawn_prepared` calls the runtime), then `src/modules/terminal/infrastructure/src/services/pty_host.rs::spawn_in_pty` (`portable_pty`, `env_clear`, then the request's environment). `portable-pty` 0.9.0 closes every fd above 2 in the child and calls `setsid`, so the shim can report only through its exit code and files.
- **Process view:** `process_tree.rs` (`ps`, `killpg`), `process_inspection/`, `bridges/process_probe_bridge.rs`, `agent/application/.../session_process_recorder.rs`.
- **The server already refuses memory reads of itself:** `bootstrap/process_hardening.rs` (`PR_SET_DUMPABLE=0`, Linux), called from `bootstrap::start`. The `confine` path never runs through it.
- **Action record:** `src/modules/audit/domain/src/action_kind.rs`; entries go to every user client as `action.recorded` and show in the agent's details.
- **Packaging and CI:** `src/apps/desktop/src-tauri/tauri.conf.json` (`deb`, `appimage`, `dmg`, `nsis`); CI runs on ubuntu, macos, and windows.
- **Machine facts that shape the tests:** this machine has `kernel.yama.ptrace_scope=1`, and its folders are reachable by two paths with one device and inode (an alias), which is the shape that D3 must handle.
- **Advisor read (Linux and macOS mechanism) and the plan gate:** adopted as D1 to D10. Nothing was run on a Mac.

## Decisions

- **D1 (the private folder and the layout value):** `<data folder>/private/`, mode 0700 (Windows: the existing owner-only access list). It holds `token`, `office.db`, `secrets.key`, `secret-office-id`, `server.log`, `server.lock`, `output/`. Outside stay `server.json`, `hooks/`, `worktrees/`, `bin/`; the server creates `hooks/` and `bin/` at bootstrap when missing. `Config` carries a `Layout` value, `Private` or `Legacy`, and every `*_path` of a private file reads it, so the server can serve either place. The layout is decided once at start (D2) and written into `server.json` as a `layout` field (`private` or `legacy`), so the app and the call helper find the token without guessing. The app reads `server.json` first and falls back to trying `private/token`, then `<data folder>/token`. The start refuses (no move, clear message) when `private` exists and is a link, is not owned by the OS user, or has a mode other than 0700.
- **D2 (the move, FR-004):** it runs at the start of `bootstrap`, before the log opens, and holds the single-server locks for its whole length.
  1. Open `<data folder>` and `private/` as directory handles (`O_DIRECTORY|O_NOFOLLOW`), check owner and exact mode `0700` on the handle, and refuse a pre-existing `private/` that is not empty or ours. Every source must be a regular file or, for `output/`, a real folder; a link or another type stops the move as "could not finish".
  2. Try-lock the old `server.lock` and `private/server.lock`. If another server holds either, the start is refused with a message that names it (the same refusal as a second server today, spec US2 scenario 5); nothing moves. The held locks are handed on to the instance lock of the start, so no older server can start between the check and the move.
  3. Open the database, run `PRAGMA wal_checkpoint(TRUNCATE)`, close it, and expect no `-wal` or `-shm` file; if either remains with content, the move stops as "could not finish". Then `office.db` moves alone.
  4. Move each file with `renameat2(RENAME_NOREPLACE)` between the two handles (same filesystem; `EXDEV` counts as "could not finish"; on macOS and Windows the nearest atomic rename that does not replace), and `fsync` both folders after each. `server.lock` moves last.
  5. On any error undo the moves already done in reverse order, serve the `Legacy` layout (D1), show the not-hidden line with the reason `the move did not finish`, and try again at the next start. If the undo itself fails, refuse the start with a message that names the files; serve nothing over a split layout.
  6. A crash in the middle leaves a mixed layout; the next start finishes it forward (a name found in the old place and not in the new one moves); a name found in both places stops the move as "could not finish".
  7. After the move one note file `MOVED-private-files.txt` stays in the old place, holding the name of the new place and no value; `private/` and the note file are entries of the backup coverage list (`coverage.rs`).
  8. There is no rewriting of hard-linked files (a rewrite protects nothing). The documentation says that any copy or link made before the first hidden start still holds the old token and key, and advises regenerating the token after the first hidden start; the app shows that advice once after the first hidden start.
- **D3 (Linux mechanism, FR-002, FR-003, FR-009):** the program has a hidden subcommand `confine [--probe] --data-folder <d> --pid-file <f> -- <program> <args>` (not in `--help`, not in the agent API).
  - **Where it runs:** `main()` dispatches `confine` before the async runtime and before `process_hardening`, like `hook_report`, and the whole path stays single-threaded up to and including the `fork`, because `unshare(CLONE_NEWUSER)` fails with `EINVAL` in a multi-threaded process. The binary test of T3 runs the real program and asserts that `unshare` succeeded.
  - **Setup:** `unshare(USER|NS)`, write a 1:1 `uid_map`, `setgroups deny`, `gid_map`; make `/` `rslave`; fork the child with `CLONE_NEWPID`. The child is PID 1 of the new PID namespace. The outer process writes the host pid of PID 1 to the pid file in the session's folder under `hooks/` and then writes one byte to a pipe; PID 1 waits for that byte before it mounts anything, so the file is written while `hooks/` is still writable.
  - **Mounts:** PID 1 mounts a fresh `/proc`. It resolves `<d>` with `realpath`, reads `/proc/self/mountinfo` before the mounts, and for every mount whose device holds the private directory (a bind alias, a subvolume, a second path to the same folder) overmounts the private folder under that mount point with an empty `ro,nosuid,nodev,noexec` tmpfs, and remounts `bin/` and `hooks/` read-only the same way. A remount reads the current flags (`statvfs`) and passes them with `MS_RDONLY`, so a `nosuid,nodev` mount does not fail with `EPERM`. `server.json` is made unchangeable by remounting the data folder read-only and rebinding `worktrees/` writable; if that fails, the probe fails. An alias that cannot be covered is a probe failure, never a pass.
  - **Self-check:** it does not rest on a file that may be missing. PID 1 checks that `statfs` of each overmounted private path is tmpfs and empty, that a canary file the server created in `private/` before the probe is absent through every alias path, and that `/proc` lists no outside pid.
  - **Hardening after the last mount:** `PR_SET_DUMPABLE=0`, drop the permitted, effective, inheritable, and ambient sets, drop every capability of the bounding set, `PR_SET_NO_NEW_PRIVS`. PID 2 clears bounding and ambient sets before `exec`. After this a session process cannot trace PID 1, write `/proc/1/mem`, or unmount.
  - **Signals and job control:** PID 1 forwards to PID 2 only signals with `si_code == SI_USER` (sent by a process) and only `SIGTERM` and `SIGHUP`; terminal-generated `SIGINT`, `SIGQUIT`, and `SIGTSTP` are not forwarded, because the terminal already delivers them to the whole process group. PID 1 reaps every child and exits with PID 2's status; the outer process waits and exits with the same status (re-raising a signal).
  - **Death and the kill path:** PID 1 sets `PR_SET_PDEATHSIG(SIGKILL)` on the outer process, so the namespace ends when the outer ends. The server reads the pid file; `force_end` sends `SIGKILL` to that pid and to the outer.
  - **Why not Landlock or `bwrap`:** Landlock is an allow-list over folder trees and cannot leave out one folder without breaking new entries in the person's home; `bwrap` is an extra program that is not installed everywhere.
- **D4 (macOS mechanism):** the same subcommand builds a Seatbelt profile (pure function, unit-tested on every OS): `(allow default)`, `(deny file-read* file-write* (subpath <realpath private>))`, `(deny file-write* (subpath <realpath bin>) (subpath <realpath hooks>) (literal <realpath server.json>))`, `(deny file-write* (literal <each parent of private>))`, `(deny mach-priv-task-port)`, `(deny process-info* (target others))`. It calls `sandbox_init` and then `exec`s the CLI. The real risk runs the other way from "our call fails": the office sandboxes first, so a CLI that applies its own Seatbelt profile to its tools (Codex and Claude Code do) may find that it cannot, and then run its tools broken or unsandboxed. Decision gate before T5: T4 runs, on the macOS CI job, `sandbox-exec -p '(version 1)(allow default)' true` inside the shim and records the result. If nesting fails, macOS sessions start not hidden with the reason `this system does not allow it` (A1), the profile code stays for a later change, and SC-001 and SC-002 on macOS are marked "not applicable by decision" in the evidence. The decision is written into T4's commit message and the plan's evidence, not made on hope. Profile tests cover path forms (the `/System/Volumes/Data` firmlink path, a hard link made earlier, case variants).
- **D5 (the probe and the per-session state, FR-005, FR-009):** before each session the server runs `confine --probe` (the same sequence against the real folder, with a timeout of a few seconds; a timeout is the reason `the check timed out`). The exit code names the cause (userns off, namespace limit, mount refused, proc refused, alias not coverable, folder not found, timed out). The exact cause goes in the record `detail` and in `server.log`; an unknown code or a signal is an error line in the log as well as a not-hidden start, so a bug is not read as a system limit. Probe passed: start through `confine --require`; if `--require` fails after a passed probe, retry once, then start not hidden with a record entry (A2 holds: the agent still starts). Probe failed, or Windows: start as before, not hidden. One action record entry per start, the office as actor (new kind `PrivateFilesNotHidden`, detail = the reason). The state is kept per session in memory and removed when the session ends. A probe override for tests is a cargo feature of test builds, never an environment variable read by a release build.
- **D6 (the card, SC-010):** a pure function `protectionLine(state)` builds the only strings: `Private files: agents on this machine can read them` + reason (any running session is not hidden, or the move did not finish), `Private files: no agent session is running` (+ `Windows does not offer this yet.` on a system that cannot hide), `Private files: hidden from agent file reads`. A test lists every state and checks that no line contains `hidden from agents` or a bare `hidden`. The server answers `office.protection` (`{state, reason}`) and pushes `protection.changed`; the contract is `contracts/protection.md`.
- **D7 (process identity):** the office records the CLI process, not the shim: the session process recorder and `process_probe_bridge` skip the program's own `confine` shim and use its descendant that is not the shim. `process_tree` keeps `killpg(root)`; the stop path sends `SIGTERM` to the outer, which forwards it through PID 1.
- **D8 (packaging):** on Ubuntu 23.10 and later `unshare` succeeds and `mount` fails with `EPERM` when `kernel.apparmor_restrict_unprivileged_userns` is 1. The `.deb` installs an AppArmor profile with the `userns,` permission for the installed path of the program, and the session shim runs the installed program when it exists. If Tauri's `deb` settings cannot install the profile, T7 records it as a gap and the card says not hidden with the cause; no hand-installed file is asked of the person.
- **D9 (residual reaches):** named in the documentation, 10 reaches (A7): a login with the person's own keys, scheduled jobs, user-level services and the desktop message bus, multiplexer and editor sockets, container engines, the person's desktop, shell startup files and autostart entries and later-run programs, the renaming or replacing of the data folder or a folder above it, old copies of the private files and processes of an old session, and any program the person runs. The first line of that page says that on a systemd system `systemd-run --user` through the user bus runs a program outside the session. Each reach has a negative-control check in T7: a script that shows the reach still open, or closed (cron and at, whose setuid helpers do not work in the namespace), so that the documentation states only what is true. Side effects named: no `sudo`, `su`, `pkexec`, `crontab`, `at`, `fusermount`; files owned by root show as `nobody`; no view of or signal to processes outside the session; pid lockfiles can misjudge; detached processes end with the session.
- **D10 (tests that cannot silently skip):** real-namespace tests skip with a printed reason when the machine cannot run them, unless `OFFICE_REQUIRE_CONFINE_TESTS=1`, which turns every skip into a failure. T3, T5, and T8 run with it set on this machine; where this machine cannot run them, that is a blocker that is reported, not a pass. The report states the probe result of the machine, and a skipped test is never counted as passed. The CI job sets the variable only on a runner that can run the tests.

## Scope

In: FR-001 to FR-009, the MODIFIED entry, PB-1 to PB-5, SC-001 to SC-010; the Linux and macOS mechanism; the move; the card line; the action record kind; the documentation; the AppArmor profile for the `.deb`. Out: Windows hiding (A3), the keyring (A5), hook file contents (A6), attaching to a running program (A7), a separate OS user, a check of the process behind a connection, a setting that refuses to start unhidden agents, and a network namespace.

## Spec amendments

All made on the same branch before approval, each answering a review:

- **Delta review of the spec:** SC-009 counts the key file only where it exists; the no-session line carries the Windows reason; the lock wording of FR-004; scenario 5 of US2 is numbered.
- **Narrowed claim (decision recorded in the spec):** the card says "hidden from agent file reads"; A7 names the reaches that stay open (4 at that point); a scope note in Clarifications; SC-010 (wording test); FR-002 and SC-001 no longer test the user-service reach.
- **Mechanism review:** a container engine resolves paths outside the session (edge case row, A7, now 7 reaches); FR-002 makes `bin/`, `hooks/`, and `server.json` unchangeable by a session as a further barrier; SC-001 counts 3 attempts (42 of 42).
- **Plan gate:** an older server running refuses the start (US2 scenario 5, FR-004, SC-004); the app finds the token in the old place while the old layout is served (FR-004, SC-004); an undo that cannot finish refuses the start; FR-002 no longer claims that the read-only mounts stop the login start from running planted code; A7 names 10 reaches; SC-008 counts 10 and requires the user-bus line and the regeneration advice; FR-008 carries the regeneration advice; the reason "another server runs" is gone from FR-005, the contract, and the card states.

## Tasks

### T0 Check the branch and the spec

No commit. Check that the branch holds `origin/main`, that the spec, plan, and contract agree (counts, strings, reasons), and that prettier and the scan for dashes, arrows, zero-width characters, and office names are clean. Acceptance: those checks pass and are logged.

### T1 Paths, the layout value, the private folder, and the app's token lookup (FR-001, D1)

Add `PRIVATE_FOLDER`, `Layout`, and `Config::private_folder_path()`; point `token_path`, `database_path`, `secret_key_path`, `secret_office_id_path`, `lock_path`, `log_path`, `output_folder_path` through the layout. Create `private/` (0700, checked on the handle), `hooks/`, and `bin/` at bootstrap. Write `layout` into `server.json`. The app reads `server.json` and falls back to `private/token`, then the old place (`data_folder.rs`); the not-authorized text names both places. Update every test helper that builds these paths, and `coverage.rs` for `private/`. Confirm that the `start_nonce` of `server.json` is not a proof secret (A4). Acceptance: SC-009 on the new layout; SC-007 (token regeneration, export and import, another data folder); an app test connects with the token in the old place; the start refuses a `private` that is a link or has loose modes; `hooks/` and `bin/` exist after a start on an empty folder.

### T2 The move (FR-004, D2)

`layout_migration` module with the eight steps of D2 and the unit tests of its planner. Acceptance on this machine (Linux): SC-003 (old layout with 5 agents, 3 projects, 2 secrets; same token; counts equal; 0 files left; note file holds no value; second start moves 0); SC-004 (read-only folder; error after the first file; undo failure refuses and names the files; a server holding the old lock refuses the start and nothing moves; a stop in the middle finishes at the next start; no loss, no double); a pre-planted `private/` link, and a source that is a link, stop the move; an older program's list of entries ignores the note file (checked with the previous release's reader if one is at hand, else recorded as unverified in "Evidence limits"). Windows and macOS: CI.

### T3 The Linux shim (FR-002, FR-003, D3, D10)

`confine` dispatched in `main()` before the runtime; `--probe` and `--require`; namespaces, mounts under every alias, read-only flags kept, self-check, hardening, signals, exit status, kill path, parent-death signal. Acceptance with `OFFICE_REQUIRE_CONFINE_TESTS=1` on this machine (unconditional; if this machine cannot run them, report the blocker): the real binary (not a unit) runs `confine` and `unshare` succeeds; the 4 attempts and the entry attempts (open file, root and working-folder link, environment, of the server, another process, a detached process of the session) read 0 bytes; a bind-mounted alias of the data folder reads 0 bytes; writes to `bin/`, `hooks/`, and `server.json` fail while the session's own hook file reads; `Cap*` sets in the session are empty, a `ptrace` of PID 1 and a write to `/proc/1/mem` fail with `ptrace_scope` 0 (set in a throwaway namespace) and with 1, and `umount <data folder>/private` fails; the same on a `nosuid,nodev` tmpfs fixture; one Ctrl-C delivers exactly one `SIGINT` to the CLI and an interactive shell keeps job control (`sleep 100 &; fg; ^Z; bg; kill %1`); a killed outer and `force_end` leave no process of the session; smoke commands in the session: `unshare -Urm true`, `bwrap --unshare-all --dev-bind / / true` when installed, `git` in a worktree, `ssh -V`.

### T4 The macOS shim (FR-002, D4)

Profile builder (pure, unit-tested on every OS with `realpath` injected, including the path forms of D4) and the `sandbox_init` call under `cfg(target_os = "macos")`, then `exec`; the nesting probe of D4 on the macOS CI job; the decision gate and its record. Acceptance: profile tests pass here and on the macOS CI job; the nesting result is recorded and the gate decision is written (hidden on macOS, or not hidden with the reason) before T5 starts.

### T5 Start sessions hidden, the per-session registry, and the record (FR-002, FR-009, D5, D7)

`terminal_launcher`/`spawn_in_pty` start the program through `confine` when the probe passes; the per-session registry; the action kind `PrivateFilesNotHidden` (domain, SQLite mapping, wire, details label in the app); the process identity fix; the probe timeout, causes, and log line; the retry of `--require`. Acceptance with `OFFICE_REQUIRE_CONFINE_TESTS=1`: SC-001 and SC-002 on the 7 kinds (fake CLIs for the CLIs, a real shell for the general command, a temp); the registry and the record for a forced probe failure (cargo test feature), one entry per start, with the cause in `detail`; the call helper, git in the worktree, and the environment compare equal with and without the shim (FR-003, PB-2); SC-006 scan of environment, command line, briefing, and replay.

### T6 The protection request and the card line (FR-005, D6)

Contract `contracts/protection.md`; handler and event; `protectionLine`; the line in the Office token card with its loading and error states and Retry; the one-time regeneration advice after the first hidden start; the app test of SC-010; accessibility check of the line. Acceptance: SC-005 (mixed case, no session, Windows reason, the not-hidden lines) and SC-010; `bun test src`, `bun run check`, `bun run lint`, `bun run format:check`; the e2e spec that names the token card, if any (grep first), through the heavy-run lock.

### T7 Documentation, negative controls, and packaging (FR-008, D8, D9)

`docs/operations.md`, the pages about the data folder, the token, and agents (`docs/agent-api.md`, `docs/using-the-app.md`): what the private folder holds, what a session can and cannot read, Windows and refusing systems, the 10 residual reaches by name with the user-bus line first, the side effects of D9, the regeneration advice, the files to move by hand when going back to an older version, and the new place of the token for the regeneration steps; the not-authorized text of the app (0001/FR-027). The negative-control scripts of D9, run on this machine, with their results recorded (each reach open or closed as the page says). The AppArmor profile in the `.deb` settings (or the recorded gap). Acceptance: SC-008 (3 statements, 2 places, 10 reaches, the user-bus line, the advice).

### T8 Ship and final verification

Ship step of the spec contract: the new living spec `specs/agent-confinement/SPEC.md`, the MODIFIED `0001/FR-009` replaced in `specs/server-and-terminal/SPEC.md`, the stale statements of 0026 (threat table, A2) and 0024/A3 updated, the change moved under `specs/changes/archive/`. Final verification: the Rust tests of the touched crates and the server integration suite through the heavy-run lock with `OFFICE_REQUIRE_CONFINE_TESTS=1`, clippy `-D warnings`, the frontend gates, the real-surface QA below. Acceptance: every row of Traceability has evidence; a skipped test is a blocker, not a pass; gaps are named.

## Commit strategy

`per-task`: T1 `refactor(office-harnessd)`, T2 `feat(office-harnessd)` (the move), T3 `feat(office-harnessd)` (Linux shim), T4 `feat(office-harnessd)` (macOS shim and the gate decision), T5 `feat(terminal)`, T6 `feat(desktop)`, T7 `docs`, T8 `docs(spec)` (ship). Signed, Conventional Commits, no office or agent names, no card keys. Approval of the plan authorizes these local commits only; no push.

## QA and evidence

- **Heavy runs:** one at a time through the shared heavy-run lock, in the background with polling, one log per run, the build-cache target folder; exclude `office-harness-desktop` from workspace runs of the server. Crates: `office-harnessd`, `terminal-*`, `audit-*`, `access-*`, `private-fs`, `wire`.
- **Real surface (this machine, Linux):** a scratch data folder and a scratch HOME; start the server, 14 sessions through the shim with fake CLIs and a real shell; run the SC-001 attempts from inside the shell; read the card line through the app test double; force a probe failure with the cargo test feature. A real `claude` agent is not run.
- **Second Linux condition:** namespaces blocked (a throwaway setting or the test feature) to see the cause, the not-hidden line, and the one record entry.
- **Evidence kept** under the run's evidence folder; secrets never written to a log, screenshot, or report; token values are never printed (counts and byte numbers only).

## Evidence limits (named, not hidden)

1. **macOS** is compiled and profile-tested in CI; this machine has no Mac, so the behavior of SC-001 and SC-002 on macOS and the nesting result depend on the CI job. If CI cannot run a CLI inside the shim, SC-001 and SC-002 on macOS are marked unverified in the T8 evidence.
2. **Windows** gets the move and the card line only (A3); its CI job runs them.
3. **The AppArmor profile** of D8 is checked only as a packaging file here; the behavior on Ubuntu 24.04 needs that system.
4. **OpenSSH owner checks** (git push over ssh from a session, where files owned by root show as `nobody`) are not tested here.
5. **Older release reader** for the note file (T2) is unverified when no previous release is at hand.

## Rollback

All work is on the local branch. Each task is one commit; reverting T5 to T3 returns sessions to the old start path, and reverting T2 and T1 returns the layout (a data folder already moved by a run of T2 moves back by hand: the note file names the place). The move never deletes a private file.

## Traceability

| Entry                                                 | Tasks      | Evidence                                               |
| ----------------------------------------------------- | ---------- | ------------------------------------------------------ |
| FR-001 layout                                         | T1, T2     | SC-009, SC-003, layout test of the paths               |
| FR-002 hidden start, entries, bin, hooks, server.json | T3, T4, T5 | SC-001 (112, 168, 42), shim tests                      |
| FR-003 unchanged environment and helpers              | T3, T5     | SC-002, environment comparison test                    |
| FR-004 move, refusals, app token lookup               | T1, T2     | SC-003, SC-004                                         |
| FR-005 card line                                      | T6         | SC-005, SC-010                                         |
| FR-006 same results                                   | T1, T2     | SC-007                                                 |
| FR-007 no path or value in the session                | T5         | SC-006                                                 |
| FR-008 documentation                                  | T7         | SC-008                                                 |
| FR-009 not hidden start and record                    | T5, T6     | SC-005 (registry and record in T5, card in T6)         |
| MODIFIED 0001/FR-009                                  | T1, T8     | SC-009, ship step                                      |
| PB-1 token proof and agent connection                 | T5         | `agent_call` and handshake tests unchanged and green   |
| PB-2 CLI environment                                  | T3, T5     | environment comparison test                            |
| PB-3 token regeneration, key custody, backup          | T1, T2     | SC-007, backup coverage test                           |
| PB-4 status hooks                                     | T3, T5     | hook tests green; session reads its hook file (SC-001) |
| PB-5 local-only connections, own terminal tab         | T5         | terminal protocol tests green                          |

## Risks

- **A namespace shim on a locked-down kernel:** handled by the probe and the not-hidden fallback (D5); never a failed start; the log and record carry the true cause so a bug is not read as a system limit.
- **A session that cannot see outside processes** may break a CLI that relies on one (IDE lockfiles, port-killing helpers): listed in the documentation; real CLIs are an evidence limit.
- **Folders outside `private/`** (`worktrees/`, the data folder itself) stay writable to a session; `bin/`, `hooks/`, and `server.json` are unchangeable as a further barrier only (D3, D4, A7).
- **A renamed or replaced data folder:** a residual reach (A7); the handle-based move and the start checks of D1 limit the harm.
- **Probe and start race:** `--require` retries once, then starts not hidden with a record entry (D5).
