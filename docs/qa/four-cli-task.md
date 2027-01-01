# Four-CLI task run (AC-01, 0001 SC-002)

**2026-12-29:** findings 1 and 2 are repaired since this run (#296, #299). The run was not repeated. The report below is unchanged.

| Field | Value |
| --- | --- |
| Date | 2026-12-15 |
| Code state | `main` at `eb4c29a` |
| Checks | PRD AC-01 and 0001 SC-002: start, prompt, keyboard approval, Ctrl+C, and continue, in each real CLI |
| OS | Linux, headless (no display), the owner's own sign-in of each CLI |
| Verdict | **FAIL (open).** 2 product findings, 1 account block. See section 4. |

## 1. Method

- The server code is `office-harnessd` of `main` at `eb4c29a`. It ran inside a test process (`serve_office_with` of `H/tests/support`), not as the `office-harnessd` binary, with the real login environment (`LoginSetup::detect()`), a scratch office data folder (a temporary folder), and a scratch working folder of the agent under `/tmp`. The owner's office database was not used.
- A small console on top of that server read one command line at a time from a file. It sent keys through `terminal.input` (the path of the app's terminal), `agent.start`, `session.list`, and `session.continue`, and wrote the terminal output without escape sequences to a file. The console was a scratch test and is not committed.
- Each CLI used its existing sign-in. No configuration or credential file was read, edited, or copied. The CLIs write their own session files (`~/.claude`, `~/.codex`, `~/.local/share/opencode`) as they always do.
- The task was one tiny file write: "Create a file named qa-`<cli>`.txt containing the word hi". The continue step asked the continued session "What file did you create earlier?".
- Ctrl+C is the byte `0x03` sent twice a moment apart.
- The fourth CLI is `agy` (Antigravity CLI), which replaces `gemini` for this run (spec 0066).

## 2. Result for each CLI and step

| CLI (version) | 1 Start | 2 Prompt | 3 Keyboard approval | 4 Ctrl+C | 5 Continue |
| --- | --- | --- | --- | --- | --- |
| `claude` 2.1.341 (`--model haiku --permission-mode default`) | PASS | PASS | PASS | PASS | PASS |
| `codex` 0.166.0 (`--ask-for-approval on-request --sandbox read-only`) | PASS | PASS | PASS | PASS | PASS if the first prompt is sent within 15 s of the start, FAIL if later (finding 1) |
| `opencode` 2.2.5 | PASS | PASS | NOT SHOWN | PASS | PASS |
| `agy` 1.4.8 | PASS | BLOCKED (quota) | BLOCKED (quota) | PASS | FAIL (finding 2) |

## 3. Evidence

- **`claude`.** The agent started in a folder that the CLI did not know, and the trust dialog showed ("No, exit" is selected first, so Down then Enter chose "Yes, I trust this folder"). The prompt made `qa-claude.txt` after the question "Do you want to proceed? 1. Yes" was answered with Enter. Two presses of Ctrl+C with no turn running ended the CLI ("Resume this session with: claude --resume ..."); the agent became `exited`, exit result 0, and the session showed `can_continue: true`. `session.continue` started a new session with `continued_from` set; asked for the file, it answered `qa-claude.txt`. The first Ctrl+C presses came while the stop hooks of a turn still ran; only the later quick pair ended the CLI.
- **`codex`.** No trust dialog. The sandbox was read-only so that a write needs a question: "Would you like to run the following command? ... `printf 'hi' > qa-codex.txt` 1. Yes, proceed (y)". Enter approved it and the file holds `hi`. Two Ctrl+C presses ended the CLI, exit result 0. Continue (run 2, first prompt sent 6 s after the start): the server had the id `01a27b65-...`, `can_continue: true`, and the continued session answered `qa-codex.txt`.
- **`opencode`.** The prompt made `qa-opencode.txt` with `hi` and no question was shown. The run set `OPENCODE_PERMISSION` to `{"edit":"ask","bash":"ask"}` through the agent environment, and a second prompt wrote `/tmp/.../outside-qa.txt`, a file outside the working folder; both were written with no question. So the keyboard approval is NOT SHOWN for `opencode`, as in the 2026-11-27 run. Two Ctrl+C presses ended it (`exit_result` 0), the id was `ses_...`, and the continued session answered `qa-opencode.txt`.
- **`agy`.** Start: the trust dialog showed, Enter on "Yes, I trust this folder" opened the prompt (signed in as the owner's account, "Antigravity Starter Quota"). Prompt: every try answered "Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 142h32m36s." with `gemini-4-hydrogen-medium` and with `gemini-4-hydrogen-low`. No answer, so no file and no approval question. Ctrl+C: two presses ended the CLI, exit result 0. Continue: refused with "the agent's command does not support continuing a session".

## 4. Findings

1. **`codex` session id is lost when the first prompt comes late (product bug).** `codex` 0.166.0 writes its session file (`rollout-*.jsonl`) only when the first prompt is submitted: a run with the first prompt at 43 s showed 0 new session files before the prompt and 1 after it. The server looks for that file only for 15 s after the start (`DEFAULT_TIMEOUT`, `src/modules/agent/infrastructure/src/services/cli_adapters/codex_sessions.rs:29`; the loop returns `REASON_NONE` at `:185`). A person who opens a `codex` agent and types the first prompt after more than 15 s gets `cli_session_id: null`; the session ends with `can_continue: false` and `session.continue` is refused with "office-harness could not tell which of the CLI's sessions belongs to this one, so it does not guess" (`src/modules/agent/application/src/common/continuation.rs:98`). Two runs showed it (first prompt after about 60 s and after 43 s); one run with the prompt after 6 s did not. The task path already starts the look at the submit (`hold_until_submit`, `src/modules/agent/application/src/common/session_launcher.rs:582`), so only a terminal start that waits for a person has the problem. Not fixed here.
2. **`agy` cannot continue a session (known gap).** The server has no adapter for `agy`, so it runs as a generic command (`generic.rs`, `supports_continue` is false). This is assumption A1 of spec 0066, which says that an adapter needs a run with the real program signed in. `agy --help` lists `--continue` and `--conversation`, so an adapter looks possible. Not fixed here.
3. **`agy` prompt and approval were not run (account block, not a product bug).** The owner's account has no quota left for about 142 hours, with both models tried. Steps 2 and 3 need a re-run after the quota resets.
4. **`opencode` keyboard approval is not shown.** Not a product bug: `opencode` 2.2.5 wrote with no question, also with `OPENCODE_PERMISSION` set to `ask` and a write outside the working folder. A way to make it ask (a project `opencode.json`, or another agent mode) was not tried, because the run did not change CLI configuration.

## 5. Deviations from the task text

- The server ran in a test process, not as the `office-harnessd` binary. The wire requests and the session code are the same.
- The run used the real home folder, because a scratch home has no sign-in. This is the only way to use the existing sign-in. The runs were outside the shell sandbox for this reason.
- `gemini` was replaced by `agy`, as the task says.
