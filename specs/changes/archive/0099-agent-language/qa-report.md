# QA report: 0099 The language that agents use with the person

Date: 2026-12-23. System: Linux only. The CLIs were stand-ins; no real CLI ran.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| SC-001 | `text.tests.rs`: a CEO, a team lead, a member, a temp, and an agent with its own system prompt | the line with "Turkish" once in 5 of 5 |
| SC-002 | `briefing_update.rs`: a save of German with one running and one stopped agent | one update within 2 seconds; the line at the next start |
| SC-003 | the same test: the same choice again, the same report again, and another system language under a choice | 0 updates |
| SC-004 | `text.tests.rs`, `settings.tests.rs`, and `agent-language.spec.ts` | no line, and the card says so |
| SC-005 | `settings.tests.rs`: 3 bad values for each of the two settings; `agent_call.rs`: a request of an agent for each | 6 of 6 refused, earlier values kept; the requests refused and recorded |
| SC-006 | `text.tests.rs`: a briefing cut at each stop | the whole line in 5 of 5 |
| SC-009 | `persistence.rs`: 100 pairs of saves at the same time | 100 of 100 keep both |
| Start before the first window | `briefing_update.rs` | no line, then one update when the window reports |
| Matching of system languages | unit tests of the desktop | each unclear tag of plan D2a, a region, an unlisted language, and no language |
| Same list on both sides | a test that reads both files | equal |

The test of SC-009 was written before the code, with two older settings, and failed on the old code: 6 of 200 saves were undone. The type check, the lint, the unit tests, and 233 Playwright tests (the 13 files of the changed and nearby screens) pass against a stand-in server.

## Hands-on in the built app (SC-007)

A real server and the real window, with a scratch home. 11 of 11 checks passed.

| `LANG` | The window reports | The card says |
|---|---|---|
| Turkish | `tr-TR` | Agents talk to you in Turkish. |
| German | `de-DE` | Agents talk to you in German. |
| Icelandic | `is-IS` | Your system language is not in the list, so agents get no language. Pick one. |
| C | `en-US` | Agents talk to you in English. |

In the Turkish run, a pick of French and a save changed the briefing in the Details tab of the running agent with no reload.

## Found on the way

- Each save of a setting read and wrote all settings, so two saves at the same time could undo each other. This was there before; a save now changes its one key in one transaction.
- The delivery sends Enter only when typing changed the input line, and it compares the last 24 characters. Two briefings in different languages have the same end. The stand-in of the older tests never clears its line, so a second update stayed unsent there. The new test uses a stand-in that clears its line at Enter. The delivery itself is unchanged.

## Not done

- SC-008, one real signed-in agent that answers in Turkish, is a check of the owner.
- macOS and Windows were not seen, so the report of the system language is not proven there.
- The full server suite and the full Playwright run were not run here; they run in CI.
