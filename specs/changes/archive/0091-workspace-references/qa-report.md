# QA report: 0091 workspace references

## Hands-on run with the real server (2026-12-22)

What ran: the real `office-harnessd` binary of this branch (debug build), started as its own process with a scratch data folder, and a stub `claude` CLI that prints `ready`, sets its terminal to raw with echo, and writes every typed byte to a file. A short script connected over the WebSocket wire as the person, created and started one agent in a scratch git repository with one commit, and sent `agent.references.send` twice. The script was not committed.

What this run did not cover: the desktop interface. The next section covers it.

Transcript:

```text
scratch repository <scratch> at e31a69dfcc69f4f3f12aa7cc26d4dc35f4e9195d
real binary started: <scratch>-umut-0091/debug/office-harnessd
agent 613bdb05-2918-4bf3-8bff-6daf2afd5db9 waits for input
send with a mode switch: {"error":{"code":"invalid","message":"The message cannot start with !, / or #."},"id":186,"ok":false}
bytes typed after the refusal: 0
send of a tray of 2: {"id":187,"ok":true,"result":{"entry_id":"fea224bb-3224-4007-9646-d464db3fa0da","position":1,"reason":{"code":"ready"},"waits_for_wake":false}}
typed into the stub CLI: "please look References: @src/a.rs#L2-4 note: the loop; src/b.rs:1 (old side, last commit e31a69d)\r"
event: {"agent_id":"613bdb05-2918-4bf3-8bff-6daf2afd5db9","entry_id":"fea224bb-3224-4007-9646-d464db3fa0da","outcome":"submitted","reason":null,"type":"agent.references.settled"}
record: actor "user" detail "refused: The message cannot start with !, / or #."
record: actor "user" detail "accepted fea224bb-3224-4007-9646-d464db3fa0da"
record: actor "user" detail "submitted fea224bb-3224-4007-9646-d464db3fa0da"
test hands_on_references_send_on_the_real_binary ... ok
```

Observed:

- A message that starts with `!` is refused with its reason, the refusal is recorded with the person as actor, and 0 bytes reach the CLI (FR-007, the Deviation of 2026-12-21).
- A tray of 2 (one new side with a note, one old side of the last commit) is typed as exactly one line in the A5 form of `claude`, with the short commit id of the real last commit (SC-005).
- The outcome event `agent.references.settled` names the entry id of the send answer, with `submitted` and no reason (FR-008, SC-007).
- The action record holds the accept and the outcome for that entry id, with the person as actor (FR-008).

## Hands-on run of the interface in the real app (2026-12-22)

What ran: the real desktop app and its `office-harnessd` (debug build of commit `bc98178`), on a private display with a scratch home and data folder, driven by WebDriver with real pointer and key input. Three agents ran a stub `claude` that keeps every typed byte, each in a scratch git repository with one commit and one changed file. The script was not committed. Result: 21 of 21 checks pass.

| Part | Seen in the app |
|---|---|
| Select lines | A drag over the line numbers of a text file and of a markdown file in Source, one removed and one added line of a diff, and "Add hunk" gave the expected path, side and lines in the tray. "Reference added, 1 in the tray of Ada" was announced. |
| Tray | Move up, a note, and Remove work, and the order holds. |
| Waiting | While the agent worked: "Waiting, place 1, the agent works on a turn", the references locked, 0 bytes typed. While a question showed: "Waiting, place 1, a question shows on the screen", 0 bytes typed, then one line after the question went. |
| Submitted | Exactly one line: `please look References: @doc.md#L1-3; @notes.txt#L2-4 note: the loop; src/main.txt:2 (old side, last commit <id>); @src/main.txt#L3`. The tray emptied and "References sent to Ada" was announced. |
| Refused | A message that starts with `!`: the reason shows, the reference stays unlocked, 0 bytes typed. |
| Withdrawn | From the waiting list: "Not sent: withdrawn by the person", the reference is back, 0 bytes typed. |
| Not submitted | A CLI that does not echo: "The text is in the terminal input line and was not sent.", the reference is back, no Enter. |
| Server killed while it typed | After the server ran again: the reference is back, unlocked, with "The outcome is not known". |
| Stale | "changed since taken" within 3 seconds of a change on disk. Send asks; Cancel sends nothing; "Send anyway" sends. |
| Keyboard only | From the agent's row (picked by pointer): Files, open a file, two selections with Ctrl+Shift+R, F6 to the tray, a note, Alt+Down, and Enter in the message field sent one line. |

Faults that this run found, fixed in `bc98178`, each with a test:

- A lost connection dropped the tray of every agent (against FR-006), because the window component owned the trays and goes while the connection is lost.
- "Edit note" left the focus at the top of the window and not in the note field.
- Send from the message field, and the end of a sent tray, left the focus at the top of the window.

Not covered in the app: the text "cut off, it may have reached the agent" (its event comes before the app is connected again, so the app shows "The outcome is not known"; the host tests cover the event), Send to an asleep agent, and references against the base.

## Signed-in `claude` (2026-12-22)

A signed-in `claude` 2.1.354, in print mode with no tools, attached exactly the lines that `@path#L` names (`research.md`). Not covered: the same line typed into an interactive session.
