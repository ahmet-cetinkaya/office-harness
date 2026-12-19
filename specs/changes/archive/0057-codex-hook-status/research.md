# Research: Exact status for Codex sessions (0057)

State: `codex-cli 0.166.0` (the installed version), its source at the tag `rust-v0.166.0` of `github.com/openai/codex`, read on 2026-12-13. Every row marked **checked** ran on Linux with a scratch `CODEX_HOME`, a scratch project folder, and a local stub model server on `127.0.0.1` (Responses API, server-sent events, fixed answers). No real model was called, and no real `codex` configuration was read or changed. Rows marked **source** come from reading the code only; plan task T1 checks them.

## R1 Per-run hooks and their trust

| Fact | How known |
|---|---|
| A `-c key=value` option splits `key` on every `.` (`config/src/overrides.rs` `apply_toml_override`). A trust key holds dots (`config.toml`), so `-c 'hooks.state."<key>".trusted_hash=...'` does not reach the right key: the hook still shows the review notice. | checked |
| The whole hooks table as one inline-table value works: `-c hooks={<Event>=[{hooks=[{type="command",command="<text>",timeout=<n>}]}],state={"<key>"={trusted_hash="<hash>"}}}`. With it, `codex` shows no review notice and runs the hook. | checked |
| A value that is not valid TOML is taken as a raw string (`utils/cli/src/config_override.rs`). `hooks` as a string then fails the config load. | source; the failure checked with `hooks={Stop="x"}` |
| The key of a per-run hook is `/<session-flags>/config.toml:<event label>:<group>:<handler>`, with the labels `user_prompt_submit`, `stop`, `interrupt`, `permission_request`, `post_tool_use`, `pre_compact`, `post_compact` (`hooks/src/lib.rs` `hook_key`, `hook_event_key_label`). Positions count from 0 inside the per-run layer. | checked (key written by codex itself on "Trust all") |
| The trusted hash is `sha256:` and the lower-case hex SHA-256 of the compact JSON, keys sorted, of `{"event_name": <label>, "hooks": [<handler>]}` plus `"matcher"` when set. The handler is the normalized one: `type`, `command`, `async` (false), `timeout` (normalized), and `statusMessage` only when set (`hooks/src/engine/discovery.rs` `hook_hash`, `config/src/fingerprint.rs` `version_for_toml`). | checked: computed hash equals the one codex wrote |
| On Windows the handler's `commandWindows`, when set, replaces `command` before the hash, and is then dropped from the hash (`discovery.rs`, `cfg!(windows)`). On Linux a set `commandWindows` changed nothing but the hash still differed from one that names it, so the office passes one `command` per system and never `commandWindows`. | checked on Linux (mismatch shown as "Modified since last trusted"); Windows source |
| The `timeout` in the hash is the normalized one: `Interrupt` and `SessionEnd` default to 1 s and are clamped to at most 3 s (with a warning above 3); every other event defaults to 600 s. | checked (a 5 s `Interrupt` timeout made its trust fail) |
| Trust state is read only from the user layer and the per-run layer, field by field, the later layer winning (`hooks/src/config_rules.rs`). A per-run `trusted_hash` does not touch `enabled`: a person's stored `enabled = false` for the office's key keeps that hook off. | checked |
| A `-c hooks=...` option does not replace the person's `[hooks]` of `config.toml`: hooks are found layer by layer, and his trusted `config.toml` hook ran in the same turn as the office's hook. | checked |
| `codex resume <id> -c <value>` reads the trailing option: the office's hook ran in the resumed session. | checked |
| The person's untrusted hook in `$CODEX_HOME/hooks.json`, and his hook with `enabled = false`, do not run next to the office's hooks; his trusted hook does. His untrusted hook still makes codex show its own review notice, counting only his hook. | checked |
| `codex app-server` answers `hooks/list` with each hook's `key`, `source`, `enabled`, and `trustStatus` (office hooks: `sessionFlags`, `trusted`). It writes state files (`logs_2.sqlite`, `installation_id`, and more) in `CODEX_HOME`. | checked; used only in tests with a scratch `CODEX_HOME` |
| `codex features list -c <options>` loads the configuration with the options: exit 0 when they are valid, exit 1 with "failed to load bootstrap configuration" when not. It writes no configuration or state file in `CODEX_HOME`; like every start it tries to create the helper links of the next row. It takes about 0.01 s; `codex --version` takes about 0.01 s. | checked (no state file); the links, plan T1 (l) lists them |
| Every `codex` start, `--version` and `features list` included, tries to create helper links under `$CODEX_HOME/tmp` (a warning when it cannot). A session started without the office does the same, so these links are not a write of the office (FR-002). | checked |
| Any `-c` option other than `features.*` and two TUI flags makes the interactive screen skip the shared background server ("daemon") and run the session in its own process (`tui/src/daemon_startup.rs` `config_exclusion`). So the per-run options and the session's environment reach the hooks. | source; consistent with every checked run |

## R2 Events

| Event | Fact | How known |
|---|---|---|
| `UserPromptSubmit` | Fires when codex takes a prompt, before the model request. A shell command of the person (`!cmd`) fires no event. | checked |
| `Stop` | Fires when a turn ends with an answer. | checked |
| `Interrupt` | Fires on Escape and on Ctrl+C during a turn; not in a helper sub-agent's session (`core/src/hook_runtime.rs`). | checked (Escape, Ctrl+C) |
| `PermissionRequest` | Fires before an approval question of a command that asks for more rights; `tool_name` is `Bash`. A helper's request carries `agent_id` and `agent_type`. | checked (main); helper source |
| `PostToolUse` | Fires after the tool ran. | checked |
| `PreCompact`, `PostCompact` | Fire around `/compact` with `trigger` `manual`. No `UserPromptSubmit` or `Stop` for a manual compaction. | checked |
| `SessionStart` | Fires at the first prompt, not at start. Not used. | checked |

Payload: one JSON object on standard input with `session_id`, `turn_id`, `transcript_path`, `cwd`, `hook_event_name`, `model`, `permission_mode`, and event data (`prompt` for `UserPromptSubmit`). It can hold tool output for `PostToolUse`, so it can be large.

## R3 How a hook runs

| Fact | How known |
|---|---|
| The hook shell is the shell of the session's single local turn environment, run without login (`core/src/session/mod.rs:5713-5745` `build_hooks_config`: `derive_exec_args("", false)`, called from `refresh_hooks` at :2340-2349 with `single_local_environment()`). When there is no such environment or it has no shell, the program is empty and `hooks/src/engine/command_runner.rs:444-497` `build_command` falls back to `default_shell_program` (:499-520): `$SHELL -lc <command>` (a login shell) on Linux and macOS, `%COMSPEC%` (default `cmd.exe`) `/C` with the command as one raw quoted argument on Windows. All at `rust-v0.166.0`. | source |
| Linux and macOS, with a turn environment: `<shell> -c <command>`. The shell is the account's login shell from the password database when it is `zsh`, `bash`, `sh`, or PowerShell; another shell (for example `fish`) falls back to `bash` then `zsh` on Linux, `zsh` then `bash` on macOS (`shell-command/src/shell_detect.rs`). | source; zsh checked |
| Windows, with a turn environment: the detected shell, PowerShell (`pwsh`, then `powershell.exe`) with `-NoProfile -Command <command>` when one is found, else `cmd`; without one, `%COMSPEC%` as above. So PowerShell and `cmd.exe` are both possible, each in one case; which case a real session hits is open (plan T1 (g)), and until it is checked Windows sessions get no status option (plan D8, R16). | source |
| The hook gets the environment of the codex process, minus a fixed list of codex launch variables (`NON_INHERITABLE_ENV_VARS`: none of the office's names). | checked (a test variable reached the hook) |
| `"$NAME" word` in the hook command, with `NAME` naming a program in a folder whose name holds a space, `'`, `$`, `&`, and `%`, ran that program with the word as one argument. | checked |
| codex replaces `${NAME}` in a hook command with values of a plugin's own environment; the office uses `$NAME`, never `${NAME}`. | source |
| The person's shell commands (`!cmd`) see `OFFICE_HARNESS_HOOK_SECRET`: codex applies no default exclusion of secret-like names. The model's tools inherit the same environment. | checked (`!env`) |
| The command `"$OFFICE_HARNESS_CLI" hook-report <Event> >/dev/null 2>&1 \|\| :` runs the program with the payload on its standard input; with `OFFICE_HARNESS_CLI` unset, the turn ends normally and codex shows nothing. | checked |
| A hook that prints nothing and exits 0 changes nothing; hooks without `async` run one after another and codex waits for each. | source; no change seen in checked runs |

## R4 Paths not taken (unchanged from the spec)

`notify`, the TUI notifications, the session files, `--dangerously-bypass-hook-trust`, another `CODEX_HOME`, `codex app-server` and `codex exec --json` as the session (see the spec's Context table). `hooks/list` of the app server is used only by tests, because it writes state files.

## R5 Open, for T1

- `codex fork <id> -c`, `codex "<prompt>" -c`, and `codex -i <image> <prompt> -c`: all seven hooks load.
- With and without the option: the same set of changed files under `CODEX_HOME` (the option also skips the shared background server), and the office's session-id reader still finds the session.
- Windows: PowerShell waits for the office program (a Windows-subsystem program) through `| Out-Null`, and the program gets the payload on its standard input.
- macOS and Windows runs of R1 to R3; the Windows hook shell in practice for each start kind (PowerShell or `%COMSPEC%`, R3), the Windows trust vectors, and a `codex.cmd` npm shim start (which gets R9 by the batch rule, plan D8).
- The value-taking options of the plan's argument scan against `codex --help`, `codex resume --help`, and `codex fork --help`.
- Not checked: whether `codex` keeps secret-like names out of the model's tool environment beyond R3's `!env` row, and the `codex` release cadence (it decides how often `CHECKED_UP_TO` must move).
- A helper sub-agent's approval (`agent_id` present) through the stub's `multi_agent_v1` tool.
- A turn that ends with a model error: no `Stop` (spec A3).
- The hook activity line for a hook over 300 ms, and that a hook that ends within its limit leaves no hook line in the transcript.
- The lowest release that has every fact above; until then the minimum version is 0.166.0 (plan D5, OD-2).

## T1 result, 2026-12-16 (Linux, `codex` 0.166.0 and 0.178.0)

Run by hand with a scratch `CODEX_HOME` and a stub model; details in `.agents/work/0057-codex-hook-status/evidence/t1-codex-check.md`. Items (a), (b), (c), (d), (e), (f) without the managed file, (h), (i) changed paths, (l), and (m) hold on 0.166.0, and (a), (c), (e), (h) also on 0.178.0 (podman, no network), but 0.178.0 adds the value option `--env <ENV_ID>` and the flag `--cloud` (and drops the `cloud` subcommand), which the D3 scan does not know, so `CHECKED_UP_TO` stays 0.166.0 in this change; raising it means adding those options to D3 first, then the bump procedure of OD-13. A helper's `PermissionRequest` payload holds `agent_id` and `agent_type`. (n): `codex` closes the hook's standard input right after the payload (EOF 2 ms after the hook started), so the sender need not rely on it. Open: (g) Windows and macOS, the managed requirements file of (f), and the office reader of (i).
