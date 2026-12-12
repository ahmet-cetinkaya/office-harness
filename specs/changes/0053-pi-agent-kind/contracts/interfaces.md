# Interfaces: Pi as an agent CLI (0053)

## 1. Status report read from terminal output (FR-005)

The office reads this from the output of a Pi session's pseudo terminal. The output itself is not changed: the stored and shown terminal output keeps every byte.

**Accepted form:** `ESC ] 7501 ; <pairs> <end>`, where `<end>` is `ESC \` or `BEL` (0x07), and `<pairs>` is one or more `key=value` pairs joined by `:`.

| Rule | Result |
|---|---|
| The body from `7501;` to `<end>` is longer than 64 KiB | No event. The scanner drops the bytes up to the next `<end>` or the next `ESC ]`. |
| No `state` pair, a pair without `=`, a body that is not UTF-8, or `?` as the first pair (a query) | No event. |
| `state` is `working` | Turn started. |
| `state` is `done` or `idle` | Turn stopped. |
| `state` is `error` | Turn failed. |
| `state` is `blocked` | Permission asked (any `kind`). Opens the Pi question hold (D9). |
| `state` is any other value (`clear` included) | No event. |
| `app`, `kind`, `msg`, and every other pair | Read past and discarded; never stored, logged, decoded, or sent to a client. |
| More than 50 reports of one session in one second | Reports beyond 50 are dropped. |
| A report while the session's status channel is not `program status` (another kind, hook status off, reports turned off by the person, below the minimum version) | No event. |

A report that is cut (an `ESC` not followed by a backslash, or a `CAN` or `SUB` byte inside the body) ends with no event. The scanner keeps its state across reads, so a report split over two reads counts once. It runs only for a run whose start request asks for it (D7).

## 2. Agent session note on the hook wire (D12)

The `hook.changed` message and the agent's hook object gain one optional field:

```json
{ "source": "exact", "reason": null, "ask_open": false, "compacting": false, "note": "the command chooses its own pi session, so the office cannot continue it" }
```

- `note` is a string or `null`. It says why the office cannot continue the current session, or did not continue it as expected: the command chooses its own session, the command holds `--`, a continue that the office could not check, or a new session after an office continue found no stored session. The adapter returns it in `SessionCommand.note`, or the continue gate sets it.
- `reason` keeps its meaning: why the status is not exact. For Pi this also covers a version below the minimum, a mode without the terminal interface, status reports turned off by the person, and Windows when no report arrived within one quiet period after the first output. A Pi session can have both.
- A client that does not know `note` ignores it.

## 3. Office-chosen Pi start options (FR-002, FR-003, FR-004, FR-006)

The office adds to a Pi command line only these arguments, placed after the person's arguments and the additions' flags:

| Start | Arguments the office adds |
|---|---|
| New session | `--session-id <uuid>` |
| New task session (0052) | `--session-id <uuid> --name <session name>` |
| Continue | `--session-id <recorded id>` |
| Command that chooses its own session, holds `--`, or below the minimum version | none |

The office adds to the environment only `PI_PROGRAM_STATUS=1`, on top of the values that every office start already gets (`OFFICE_HARNESS_*`, `TERM`, `COLORTERM`), which a general agent has too; so a Pi start differs from a general agent started with the same inputs only by `PI_PROGRAM_STATUS=1`. It adds it only when the hook status is on and neither the login environment nor the additions set `PI_PROGRAM_STATUS`. It never adds `-a`, `--approve`, `-na`, `--no-approve`, any `--no-*` option, `--tools`, `-t`, `--offline`, `--session`, `--continue`, `--resume`, `--fork`, `--session-dir`, `--agent-dir`, or any message.
