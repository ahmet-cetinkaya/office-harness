# 0079 QA report

PR A (server, #365) shipped the briefing order, the role texts, the requests, and the refusals. This report covers the desktop part (T10, T11), the hands-on run, and what is not run (T12).

## Checks run on Linux

| Check | Scope | Result |
|---|---|---|
| `bun test src scripts` | every webview unit test, with the new tests of the system prompt model, the controller, and the two dialog texts | 3149 pass, 0 fail |
| `bun run check`, `eslint .`, `prettier --check` | the webview | 0 errors, clean |
| `playwright test` (full suite) | every e2e spec | 1537 pass, 1 skipped, 43 fail; see below |
| `board-comments`, `board-markdown`, `agent-definition`, `agent-region`, `agent-briefing`, `ceo-guide`, `window-accessibility`, `window-regions`, after the fix | the failed specs and the specs near the change | 268 of 268 |
| `system-prompt.spec.ts --repeat-each=3` | US2, US3, SC-003, SC-004, SC-006, SC-009, the failures, another window, and the accessibility check | 42 of 42 (14 tests, 3 runs) |

The 43 failures had two causes. 41 were board tests that accept only `localhost:4173`, and the run served the app on another port; they pass on the normal port. 2 were a fault of this change: the text area took its name from the heading, and the rule "form elements should have a visible label" refuses that. The field now has its own label. The full suite was not run again after that one-line fix.

Two more faults were found and fixed while the tests were written:

- The switch showed "on" after Expert mode was turned off, because the browser puts the state from before a cancelled click back.
- The whole window moved up when the text scrolled into view, because hidden texts were placed outside the scroll area of the tab.

The review found two more faults and one wish. Each has a test that failed before the fix:

- Unsaved text was lost without a question after Expert mode went off. The tab now asks as long as the typed text differs from the text in use.
- The field group of an agent could stay on "Loading the system prompt" when the answer of a change to another agent came in between.
- "Save" is off until the text differs.

## Hands-on run

This run was made before the fixes of the review.

The built desktop app and the real server ran in a scratch office with a stand-in CLI that records its arguments and typed input. 21 of 21 checks pass:

- **US1:** a CEO, a team lead, and a member show three different default texts. The start of the member gives the custom text, then the facts, then the persona.
- **US2:** Escape keeps Expert mode off. A confirmation turns it on for that agent only. A save shows "Custom" and reaches the running agent as one typed briefing update. When another client turns Expert mode off, the field is read-only and the server refuses a save.
- **US3:** the question names the agent and its role, Cancel keeps the text, and a restore works with Expert mode off.
- **Keyboard only:** turn on, edit, save, and restore.
- **Restart of the app:** the text and Expert mode stay.
- **Record:** 5 changes gave 5 entries with the person as actor.

## Not run

- **Real agents (SC-010, last sentence, and the owner steps of T12).** They need the owner's signed-in CLI. Start a scratch office with `scripts/scratch-desktop.sh`, then:
  1. Create a CEO, a team lead under it, and a member under the lead, each with the command `claude`. Give the member the persona "Answer in one short paragraph." Start all three. In the Details tab of each, the briefing starts with the text of its role, and the three texts differ.
  2. In the Settings tab of the member, turn on Expert mode, add the line "Start each answer with OK.", and save. Ask the member a question. Then choose "Restore default" and ask again.
- **macOS and Windows.** Playwright ran on Linux only.
