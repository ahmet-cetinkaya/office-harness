# Interfaces: Exact status for Codex sessions (0057)

The interfaces that the office writes to `codex` and that the status hook sends to the office. Facts behind them: research.md.

## 1 Status options

The office adds exactly two arguments to the end of the command line of a `codex` session: `-c` and one value. The value is the same for every session on one system; nothing in it names a session, a port, a path, or a secret.

Shape of the value (one line, no spaces outside strings):

```
hooks={<Event>=[{hooks=[{type="command",command=<command of Event>,timeout=3}]}],...,state={"/<session-flags>/config.toml:<label>:0:0"={trusted_hash="<hash of Event>"},...}}
```

- One entry for each event of the table below, in that order, then `state` with one entry for each event in the same order.
- Each string is a TOML basic string written as a JSON string (double quotes; `"` and `\` escaped).
- `timeout` is 3 for every event: above the sender's own 2 seconds, and within the 3-second cap of `Interrupt`.
- No `matcher`, `async`, `statusMessage`, or `commandWindows`.

| Event | Label | Report kind | From a helper sub-agent |
|---|---|---|---|
| `UserPromptSubmit` | `user_prompt_submit` | turn started | ignored |
| `PermissionRequest` | `permission_request` | permission asked | permission asked |
| `PostToolUse` | `post_tool_use` | turn started | ignored |
| `PreCompact` | `pre_compact` | compaction started | ignored |
| `PostCompact` | `post_compact` | compaction ended | ignored |
| `Stop` | `stop` | turn stopped | ignored |
| `Interrupt` | `interrupt` | turn stopped | ignored |

Command of an event, by the system the office runs on:

| System | Command |
|---|---|
| Linux, macOS | `"$OFFICE_HARNESS_CLI" hook-report <Event> >/dev/null 2>&1 \|\| :` |
| Windows | `try { & $env:OFFICE_HARNESS_CLI hook-report <Event> \| Out-Null } catch { }; exit 0` |

In the table, `\|` stands for `|`; the hash is computed over the command with `|`.

Both forms end with exit code 0 and print nothing, also when `OFFICE_HARNESS_CLI` is empty or names no program (FR-006, "its sending program missing"). The Windows pipe to `Out-Null` makes PowerShell wait for the office program, which is built as a Windows-subsystem program. The Windows form is built and tested on every system, but the office adds no option on Windows until plan T1 (g) checks the shell, the wait, the standard input, and the vectors on a real Windows machine (plan D8, R16). The value always holds `"`, so a batch-script `codex` (an npm `codex.cmd`) gets no option (R9).

The hash of an event is `sha256:` and the lower-case hex SHA-256 of the UTF-8 bytes of the compact JSON text, keys sorted, of:

```json
{"event_name":"<label>","hooks":[{"async":false,"command":"<command>","timeout":3,"type":"command"}]}
```

Test vectors (the Linux and macOS rows were checked on 2026-12-13 with the real `codex` 0.166.0: no review notice, the hooks ran, and a turn with `OFFICE_HARNESS_CLI` unset ended normally with nothing shown; the Windows rows are computed only, and T1 (g) checks them before Windows sessions get the option):

| System | Event | Hash |
|---|---|---|
| Linux, macOS | `UserPromptSubmit` | `sha256:db160546e58f6cc80d690e4be18f896d2216cc4375f9f5d715fb0b0f68f2ddfd` |
| Linux, macOS | `PermissionRequest` | `sha256:f4977567ef49277935c18fdf32bd9214c230aaf7f3c8a1cc26765c56e59861b2` |
| Linux, macOS | `PostToolUse` | `sha256:7050e16f5465c0fbe443b9923073b6d14cf61c63d161c5e4497536383307edba` |
| Linux, macOS | `PreCompact` | `sha256:17dae1d27d97ea312cc2e91656a4ba788eaed488edc42094576792022420df35` |
| Linux, macOS | `PostCompact` | `sha256:8c2135188b0374afd69f411822347646bee755918c21f695240d03eb5fd232d3` |
| Linux, macOS | `Stop` | `sha256:e93e9675dd1793ba44382c3d543fa7f92f55813a08b14f27949938585ca15027` |
| Linux, macOS | `Interrupt` | `sha256:f3c305c678c2e8816004dca0ca33af83cbf914abbef2b60958fdc92b07341e39` |
| Windows | `UserPromptSubmit` | `sha256:6317f3578614bcc0a941fc17b586666f7dca193962444a5aa3d5ac8c195d8ac5` |
| Windows | `PermissionRequest` | `sha256:4a82021d12891243680ed27ca4f8f1e40ca1d55e19dadeb30b8e86a68d0d847f` |
| Windows | `PostToolUse` | `sha256:f188aa0dd4bbf01cfcb64a8f30450216d11dfdab356690dbdd5ab23690f1b06f` |
| Windows | `PreCompact` | `sha256:fd4157eea269387846642697a102696a95f6931f85ab5b6629475fc9a453fd27` |
| Windows | `PostCompact` | `sha256:f1706aa60d93eac9c2ac13b41b470a200ac6bb61fcc8aa6f4e41251ca08f17aa` |
| Windows | `Stop` | `sha256:8b63d597c532443b5636f1515d62a2f05f8b68fa93416a9cecea222b7bd56418` |
| Windows | `Interrupt` | `sha256:f425472c94c161e337d372342cae084bde396a5eb31cbaea10881325e0b5c01b` |

## 2 Environment of a session with the status options

The office adds these values to the child environment of that session only. Nothing else changes.

| Name | Value | New |
|---|---|---|
| `OFFICE_HARNESS_HOOK_SECRET` | The session secret of 0024 (issued at the spawn, revoked at the end). | no (0024) |
| `OFFICE_HARNESS_HOOK_URL` | `http://127.0.0.1:<port>/v1/hook/<session id>`, the office's own listener and the office session id. | yes |
| `OFFICE_HARNESS_CLI` | The path of the office's own program, already given to every session (0002). | no |

## 3 Sender: `office-harnessd hook-report <Event>`

Input: one argument, the event name of the table in section 1; the payload of `codex` on standard input; the environment of section 2.

Steps, all within 2 seconds of the start (at most 1 second for step 2, the rest for step 4):

1. If the argument is not one of the seven names, or `OFFICE_HARNESS_HOOK_SECRET` is missing or empty, or `OFFICE_HARNESS_HOOK_URL` does not match `http://127.0.0.1:<port 1 to 65535, no leading zero>/v1/hook/<canonical lower-case UUID>` exactly: go to 5.
2. On a reader thread, parse one JSON object from standard input with `HookPayload::deserialize(&mut serde_json::Deserializer::from_reader(io::stdin().lock()))`, where `HookPayload` has only `agent_id: Option<IgnoredAny>`; every other field is skipped while it streams, so nothing of the payload is kept, whatever its size (a `PostToolUse` payload holds tool output). The parse ends at the end of that object and does not call `end()`, so a `codex` that keeps the hook's standard input open does not delay the report (`serde_json::from_reader` would wait for the end of input). The main thread waits for the result at most 1 second. Helper: `agent_id` present and not null. On a parse failure (not JSON, not an object, truncated) or when the second runs out: for `PermissionRequest`, go on as the main conversation's report (no helper flag); for every other event, go to 5 and send nothing (plan OD-15).
3. Body: `{"hook_event_name":"<Event>"}`, or `{"hook_event_name":"<Event>","agent_id":"helper"}` for a helper.
4. One HTTP/1.1 request over a plain TCP connection to `127.0.0.1:<port>`: `POST /v1/hook/<session id>`, headers `Host: 127.0.0.1:<port>`, `Content-Type: application/json`, `Authorization: Bearer <secret>`, `Content-Length`, `Connection: close`, no `Origin`. Read the status line; its value changes nothing.
5. Exit with code 0, with nothing on standard output or standard error, in every case: accepted, refused, not delivered, timed out, or any error.

The secret travels only in the request header over the loopback connection; it is never an argument of any process. The sender starts no other process, writes no file, and opens no other connection.

## 4 Server

The hook route of 0024 (`POST /v1/hook/{session}`) is unchanged: the same checks, the same 64 KiB limit, the same 50 reports per second, the same answers. `HookEventKind::from_cli_event` gains `PostToolUse` (turn started) and `Interrupt` (turn stopped). The office's `claude` settings file does not name these two events, so `claude` sessions never send them.

## 5 Acceptance check

`<program> features list -c <the value of section 1>`, run through the host's status command runner (`StatusCommandBridge`) as a `StatusRun` with no key variables: the program and the login environment resolved as for the session, in the agent's working folder, without a terminal, with standard input empty, and ended with its whole process tree at the deadline. Passed when the exit code is 0. When the resolved program is a batch script and the batch rule refuses the program or an argument, nothing is spawned and the answer is `UnsafeBatch` (R9).
