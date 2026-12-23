# 0068 QA report

## Summary

- **Date:** 2026-12-20.
- **Build under test:** branch `feat/0068-agent-briefing-desktop`, made from `main` at `7872a24`. The server part (T1 to T9) is on `main` since #333. This report covers the desktop part (T10 to T12) and the hands-on run of the desktop requests against the real server.
- **Overall status:** every row of the desktop part has automated evidence or a hands-on result below. The owner steps that need the signed-in programs were not run here (section "Owner steps"). They are BLOCKED, not passed, and the server part keeps its own evidence in the host tests that PR A names.

### Verdict words

| Verdict             | Meaning                                                                        |
| ------------------- | ------------------------------------------------------------------------------ |
| PASS (automated)    | An automated test proves the criterion. The evidence column names the test.    |
| PASS (hands-on)     | The check ran against the real server in a scratch office, and the output is kept below. |
| BLOCKED             | The check was not run. It is never counted as a pass.                          |

### Counts

| Group                                                     | Result                      |
| --------------------------------------------------------- | --------------------------- |
| Desktop unit tests (`bun test src scripts`)               | 2697 pass, 0 fail           |
| New unit tests (persona 7, briefing 10, controller 9, events 1) | 27 of the 2697        |
| Playwright, all specs (`bun run e2e`)                     | 1322 passed, 1 skipped      |
| Playwright, `e2e/agent-briefing.spec.ts` (part of the 1322) | 22 tests                  |
| `svelte-check` (errors, warnings)                         | 0, 0                        |
| `eslint`, `prettier --check`                              | clean                       |
| Rust                                                      | not run: no Rust file changed in this part |

### Final run

On the last code commit: `bun run e2e` 1322 passed, 0 failed, 1 skipped; `bun run build` ok. Two earlier full runs each had one failure that no longer applies: a keyboard create test that now tabs past the new field (fixed in its own commit), and a board announcement test that passes 5 of 5 alone and passed in the other runs (a timing flake under load, not related to this change).

## Traceability of the desktop part

| Item        | Evidence                                                                                                                                                      | Verdict          |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| FR-005      | `agent-briefing.spec.ts`: never briefed, briefed (way and time before the text), changed (both deliveries), no briefing, could not be given, shortened, failure with Retry; `briefing.spec.ts` (states to lines); hands-on run below | PASS (automated, hands-on) |
| FR-006      | `agent-briefing.spec.ts`: new agent form (typed, blank sends none, refused keeps the text), Settings block (2,000 kept and cleared, 2,001 and three control classes refused, old persona stays); `persona.spec.ts`; hands-on run below | PASS (automated, hands-on) |
| SC-004 (screen half) | The text in the section is the text of `agent.briefing.get`, shown without change except the visible form (`briefing.spec.ts`, e2e "the text as given"); the hands-on run compares the answer with the CLI arguments of a stub program: equal | PASS (automated, hands-on) |
| SC-005 (screen half) | e2e and hands-on: 2,000 characters kept; 2,001, a C0 character, DEL, a C1 character, and a lone CR refused with the rule named; the old persona stays | PASS (automated, hands-on) |
| SC-008      | e2e "reads and copies the briefing with the keyboard alone" (3 agents, no pointer action after the first focus); the way and the time sit before the text in the accessibility tree (`ariaSnapshot` order); the count is spoken above 1,900 and not below | PASS (automated) |
| 0031/FR-005 | e2e: the Details tab holds the Briefing section, the Settings tab the Persona block; `specs/living/agent-panel/SPEC.md` restates the requirement                    | PASS (automated) |
| PB-6        | The Persona block has its own Save and its own state: the definition form, its locks, and its tests are untouched (`agent-definition.spec.ts` passes unchanged) | PASS (automated) |
| Edge: bidi character | e2e: a bidirectional format character shows as `‮` in the field note and in the section                                                    | PASS (automated) |
| Edge: briefing cannot be read | e2e: failure text, then Retry shows the briefing                                                                                              | PASS (automated) |

## Hands-on

Setup: a scratch `HOME`, `XDG_*` folders, and data folder under the temporary folder of the run; the server `office-harnessd` built from this branch, started with `--data-folder`; a stub program named `claude` that writes its argument vector to a file and sleeps; a scratch client that speaks the handshake and the requests of the person connection. Nothing touched the real office, its database, or the keyring. The desktop window was not started in this run: the screens were checked in a browser against the mock core (screenshots were looked at and not kept, by the rule that the repository holds none).

Output of the run, lines shortened:

```
handshake: ok
create with persona: ok=true persona="Be brief.\nAsk before you delete."
never briefed: state=never_briefed way=null given_at=null persona_in_text=true
create without persona: persona=null
persona.set 2,000 characters: ok=true persona_len=2000
persona.set 2,001 characters: ok=false invalid: A persona has at most 2,000 characters
persona.set control character: ok=false invalid: A persona holds line breaks and no other control character
persona.set DEL / C1 / lone CR: ok=false invalid: (the same rule)
persona.set blank: ok=true persona_len=null
persona.set Kept.: ok=true persona="Kept."
refused save keeps the old persona: true
agent.definition.changed carries the persona: Kept.
briefing.get unknown agent: not_found
briefing.get missing agent_id: invalid
start with a stub program: ok=true
briefed: state=briefed way=start_instructions given_at set=true cut_parts=[]
the section text appears in the CLI arguments, character for character: true
after a persona change while it runs: state=changed delivery=next_update current_text_has_new_persona=true
```

Findings of the run:

- **The briefing event follows the given briefing only.** A persona change of an agent that was never briefed sends `agent.definition.changed` and no `agent.briefing.changed` (the watch of the server keeps a state only for an agent that was given a briefing). The section of such an agent would show the old "gets this briefing at its next start" text. The desktop therefore reads the briefing again on `agent.definition.changed` of the open agent (commit "read the briefing again when the definition of the open agent changes"), and a unit test and the e2e test of the persona in the text cover it. The mock core does not send the extra event.
- **An unknown program was `never_briefed` before its first start.** `agent.briefing.get` for a command `sh` answered the text that a known kind would get, with no way. The server part now answers `no_briefing` with the reason a start records for such a command, before its first start too (commit "say no briefing for a never-started agent of an unknown kind").

## Owner steps

| Step | Status | Why |
| ---- | ------ | --- |
| A1 rows that T2 left to the owner (the way of `codex`, `gemini`, `opencode`, `agy` with the signed-in programs) | BLOCKED | Needs the signed-in programs and the owner's accounts. Not run in this part. |
| SC-002: 10 runs of the owner test (10 of 10 hellos as directives, 0 through the CLI's messaging) | BLOCKED | Needs the signed-in `claude`. Deviation 3 says SC-002 depends on the model following the briefing. |
| SC-001 and SC-004 on the real programs | BLOCKED | The stub-program halves pass in the host tests of PR A and in the run above for one kind (`claude`). |

A failing owner step blocks the ship of the capability's claims; these steps are open and the owner must run them. The desktop part does not depend on their result.

## Real-program checks (2026-12-22)

These rows replace the BLOCKED rows of "Owner steps" where they say PASS or FAIL. All ran against the real server in a scratch office with signed-in programs: the last `claude` runs on `main` at `8e8c5e4` (claude 2.1.354, Sonnet), the other rows one run earlier on `main` at `d13680b`.

| Check | Result |
| ----- | ------ |
| SC-002: 10 hellos from a CEO to its team lead | PASS: 10 of 10 are directives of the CEO in the action record of the team lead, with 10 `directive.send` calls and 0 uses of the program's own messaging. Runs 1 to 9 each used a new session; run 10 used `/clear` in the session of run 9. |
| SC-001: a directive to a script agent (`bash`) | PASS 1 of 1: the text was typed into its terminal and ran. |
| SC-001: way per program, and no secret value | PASS: 10 of 10 starts of the 5 known kinds, 2 of 2 of `bash` with none and a reason; 0 hits of 3 invented secret values in start arguments and section texts. The other places that SC-001 names were not searched. |
| SC-004: section text equals the text the program got | PASS 10 of 10 on 5 agents started twice each, not on 10 agents. |
| A1 `codex`, `opencode` | PASS: the start option is accepted and the program waits for input. `opencode` also takes a briefing on a continued session. |
| A1 `codex`, continued session | FAIL on `d13680b`: the session kept its old instructions. A later change on `main` (#377) addresses this; it was not run again with the real program. |
| A1 `gemini`, `agy` | Not run: each asks to trust the folder or to sign in first. |
