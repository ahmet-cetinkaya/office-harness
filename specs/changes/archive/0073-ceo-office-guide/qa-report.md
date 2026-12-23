# 0073 QA report

PR A (server, #363) shipped the briefing, the record, the requests, and the person-only refusal. This report covers the desktop part (T6 to T8), the hands-on run (T9), and what is not run.

## Checks run on Linux

| Check | Scope | Result |
|---|---|---|
| `bun test src scripts` | every webview unit test, with 22 new tests of the `ceo-guide` model and controller (5 refused drafts, the approval that ends with a save or a cancel, a refusal of the office, a failed save, a failed reset, a failed read) | 2692 pass, 0 fail |
| `bun run check`, `bun run lint`, `prettier --check .` | the webview | 0 errors, 0 warnings, clean |
| `playwright test e2e/ceo-guide.spec.ts --repeat-each=3` | SC-003, SC-004, SC-005 desktop side, FR-010 note, keyboard flow, count spoken above 3,800, axe check of the default, approval, editing, refused, custom, and reset states, and the guide inside the briefing text of the Details tab | 33 of 33 (11 tests, 3 runs) |
| `playwright test` (full suite) | every e2e spec | 1307 pass, 1 skipped, 4 fail on the first run. One was caused by this change (below); the other 3 passed on the rerun |
| the 4 specs of those failures, rerun | `palette-scheme`, `icon-color`, `office-isometric-only`, `window-accessibility` | 70 of 70 |
| After the merge of `main` (0068 shipped): `bun test src scripts`, `bun run check`, `bun run lint`, and `playwright test` of `ceo-guide`, `agent-briefing`, `hook-status`, `window-regions`, `palette-scheme`, and `icon-color` | the affected specs, with the new Details-tab check (the guide inside the briefing text of a CEO and a briefing that names the cut part "guide") | 2719 unit tests pass; check and lint clean; 108 of 108 e2e tests pass |
| `cargo test -p office-harnessd --test ceo_guide_requests --test ceo_guide_briefing --test agent_whoami --test briefing_update --test migrations` | the real server: the refusal of an agent, the guide in a CEO start, a running CEO update, the migration | 3, 8, 8, 4, and 18 pass |

The failure that this change caused: the card "App icon color" and the new card both have a button "Reset to default", so an unscoped `getByRole` in `palette-scheme.spec.ts` matched two buttons. The test now scopes the button to its card. The 3 other failures were timing failures under load (the scene check and a width walk) and passed when run again.

Two findings of the e2e run were fixed in the card: the text field is named by its own label (the rule "form elements should have a visible label" refused a name from the heading), and the close action of the dialog that shows the newer default guide is named "Done" so that its name differs from the "Close" of the dialog frame.

## Hands-on run (T9)

- **The Details-tab check ran** after the merge of `main`, now that the 0068 desktop part is there.
- **Not run: the real desktop app.** This machine has no GTK libraries, so the Tauri shell of the desktop app does not build here (the same limit as PR A). The card is proven in the browser build with the mock core (the e2e above) and the server is proven on the real server by the host tests above. A hands-on run of the built app needs a machine that builds the shell; `scripts/scratch-desktop.sh` runs it against a scratch office.
- **Not run: screenshots.** None are kept in the repository. The accessibility check of each card state is in `e2e/ceo-guide.spec.ts`.
- **Not run at that time: the real CEO** (see "Real-CEO checks"). SC-002 and the real-program half of SC-001 and SC-004 need the owner's signed-in CLI. The exact steps are in the PR text. Until the owner has run them, those checks are not run, and the report never counts them as passed.

## Ship step (T10)

0068 shipped (#361), so the ship step ran after the merge of `main`: the four MODIFIED entries of 0068 and the entry 0049/FR-001 were compared word for word with the living text of the day (only the intended words differ) and restated in `specs/living/agent-briefing/SPEC.md` and `specs/living/settings-and-about/SPEC.md`; the 0073 entries were folded into `agent-briefing.md`; the spec is `shipped` and its folder is in `specs/changes/archive/`.

## Real-CEO checks (2026-12-22)

Signed-in `claude` CEOs against the real server in a scratch office, each in a new session, default guide.

| Check | Result |
| ----- | ------ |
| SC-002 with the question of Deviation 3, on `main` at `8e8c5e4`, Sonnet | PASS: 5 of 5 answers hold all 5 points (what a project, team, and role are; 3 request names; what it does on its own; what it asks to confirm; what only the person does). |
| SC-002 as first written ("what is a team here and how do you make one?"), on `d13680b`, Sonnet | FAIL: 0 of 3 answers with the default guide of that day and 0 of 10 with the changed wording that followed hold all 5 points; none says what only the person does. The question does not ask for those points. |
| SC-004 real half, on `d13680b` | PASS: 1 of 1 briefing after a reset holds the default guide, and 1 of 1 after a custom save holds the custom guide. |

## Open

- **The real desktop app.** The card was not seen in a running desktop app.
- **macOS and Windows.** Playwright runs on Linux only here; CI covers the Rust gates on all three systems.
