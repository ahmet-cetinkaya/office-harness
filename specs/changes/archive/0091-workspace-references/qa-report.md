# QA report: 0091 workspace references

## Hands-on run with the real server (2026-12-22)

What ran: the real `office-harnessd` binary of this branch (debug build), started as its own process with a scratch data folder, and a stub `claude` CLI that prints `ready`, sets its terminal to raw with echo, and writes every typed byte to a file. A short script connected over the WebSocket wire as the person, created and started one agent in a scratch git repository with one commit, and sent `agent.references.send` twice. The script was not committed.

What did not run: the desktop interface. The desktop shell cannot be built on this machine (the `gdk-3.0` system package is missing), so the interface ran only on the mock core in the Playwright tests. The signed-in `claude` check of the `@path#L` form is an open owner step (see `research.md`).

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
