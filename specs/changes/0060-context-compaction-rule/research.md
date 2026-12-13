# 0060 research

What the plan knows about the compaction command of each CLI and the meaning of the context share, and how T1 confirms it on the installed versions. The spec asks the plan to check each command on the installed version (Context) and to state the meaning of the context share (A1).

## 1. Installed versions (read on 2026-12-13)

| CLI | Version | Where the evidence comes from |
|---|---|---|
| `claude` | not read: the command on this machine is a shell wrapper | documentation |
| `codex` | 0.166.0 | earlier hands-on runs of 0057 |
| `gemini` | 0.70.0 | the installed bundle |
| `opencode` | 2.2.5 | none yet |
| `pi` | 1.9.1 (`@earendil-works/pi-coding-agent`) | none yet |

## 2. Static evidence

| CLI | Candidate command | Evidence | Compaction reports today |
|---|---|---|---|
| `claude` | `/compact` | Documented as `/compact [instructions]` ([commands](https://code.claude.com/docs/en/commands)). | Yes: an exact session sends compaction started and compaction ended (0024). |
| `codex` | `/compact` | 0057 saw `PreCompact` and `PostCompact` hooks fire on a typed `/compact` (trigger `manual`) on 0.166.0. | Only after 0057 ships its hooks; until then no. |
| `gemini` | `/compress` | The 0.70.0 bundle registers a slash command named `compress`; no `compact` command was found. | No. |
| `opencode` | not known | No evidence read. | No. |
| `pi` | not known | No evidence read; 0053 adds the CLI kind. | No (0053). |

Static evidence is not enough: the spec gives a CLI kind a rule only for a command that the office knows (FR-001), and the plan confirms it hands-on (T1).

## 3. Context share (A1)

0054 takes the context share from the data that `claude` gives its status line command ([status line](https://code.claude.com/docs/en/statusline)). Whether that share is of the full context window or of the amount at which the CLI compacts by itself is not checked. A share level is at most 95, so the office asks before the CLI compacts by itself in either case (A1). T1 records which one it is for the installed `claude`, and T8 writes it into the living spec.

## 4. T1 protocol (hands-on, no account of the person)

Each CLI runs in a scratch configuration folder and a scratch project, never the person's own configuration, and talks to a local stub model server on `127.0.0.1` where the CLI lets a base URL or provider be set (as the 0057 runs did for `codex`). No run uses the person's sign-in or account. Each check is driven through a pseudo terminal by a script kept under the run folder, not in the repository.

For each CLI kind:

1. Type the candidate command alone at an empty input line. Record what the input line shows at the moment the 0012/FR-003 submit check reads it (the end of the text, a completion menu, or a changed line), and whether Enter then runs the command (not a completion of another command).
2. Record whether the CLI calls the model to summarize, how its screen shows the run, and whether it waits for input again after it.
3. Record which reports the office gets (0024 events, and 0057 events for `codex` when its hooks are in place).
4. Type the command while a turn runs: record that the delivery conditions of 0012/FR-002 keep the office from typing then (a host test fake also proves it in T7).
5. For `claude`, read the context share before and after with the 0054 source, and compare it with the share that the CLI's own context view shows, to settle A1.

Decision rule: a CLI kind gets a compaction command in its adapter only when steps 1 and 2 show that the command alone, typed and submitted as the office types, compacts and waits for input again. A CLI kind that cannot be run offline, or whose run fails a step, gets no command (no rule and no Compact now, FR-001), and the result names the step. T1 writes the results into section 5 below and commits them in its own task commit; T5 sets the adapter values from them.

## 5. T1 results

Filled in by T1.
