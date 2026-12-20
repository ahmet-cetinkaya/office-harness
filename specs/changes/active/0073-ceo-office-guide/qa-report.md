# 0073 QA report

PR A (server, #363) shipped the briefing, the record, the requests, and the person-only refusal. This report covers the desktop part (T6 to T8), the hands-on run (T9), and what is not run.

## Checks run on Linux

| Check | Scope | Result |
|---|---|---|
| `bun test src scripts` | every webview unit test, with 22 new tests of the `ceo-guide` model and controller (5 refused drafts, the approval that ends with a save or a cancel, a refusal of the office, a failed save, a failed reset, a failed read) | 2692 pass, 0 fail |
| `bun run check`, `bun run lint`, `prettier --check .` | the webview | 0 errors, 0 warnings, clean |
| `playwright test e2e/ceo-guide.spec.ts --repeat-each=3` | SC-003, SC-004, SC-005 desktop side, FR-010 note, keyboard flow, count spoken above 3,800, axe check of the default, approval, editing, refused, custom, and reset states | 33 of 33 (11 tests, 3 runs) |
| `playwright test` (full suite) | every e2e spec | 1307 pass, 1 skipped, 4 fail on the first run. One was caused by this change (below); the other 3 passed on the rerun |
| the 4 specs of those failures, rerun | `palette-scheme`, `icon-color`, `office-isometric-only`, `window-accessibility` | 70 of 70 |
| `cargo test -p office-harnessd --test ceo_guide_requests --test ceo_guide_briefing --test agent_whoami --test briefing_update --test migrations` | the real server: the refusal of an agent, the guide in a CEO start, a running CEO update, the migration | 3, 8, 8, 4, and 18 pass |

The failure that this change caused: the card "App icon color" and the new card both have a button "Reset to default", so an unscoped `getByRole` in `palette-scheme.spec.ts` matched two buttons. The test now scopes the button to its card. The 3 other failures were timing failures under load (the scene check and a width walk) and passed when run again.

Two findings of the e2e run were fixed in the card: the text field is named by its own label (the rule "form elements should have a visible label" refused a name from the heading), and the close action of the dialog that shows the newer default guide is named "Done" so that its name differs from the "Close" of the dialog frame.

## Hands-on run (T9)

- **Not run: the real desktop app.** This machine has no GTK libraries, so the Tauri shell of the desktop app does not build here (the same limit as PR A). The card is proven in the browser build with the mock core (the e2e above) and the server is proven on the real server by the host tests above. A hands-on run of the built app needs a machine that builds the shell; `scripts/scratch-desktop.sh` runs it against a scratch office.
- **Not run: screenshots.** None are kept in the repository. The accessibility check of each card state is in `e2e/ceo-guide.spec.ts`.
- **Not run: the real CEO (owner only).** SC-002 and the real-program half of SC-001 and SC-004 need the owner's signed-in CLI. The exact steps are in the PR text. Until the owner has run them, those checks are not run, and the report never counts them as passed.

## Open

- **0068 has not shipped** (its folder is still in `specs/changes/active/`, status `in_progress`, and there is no `specs/living/agent-briefing.md`). The ship step of T10 waits for it by the plan (see Deviation 3 of the plan): the living specs are not changed, the spec stays `approved`, and its folder stays in `active/`.
- **The Details tab check** (T8, the guide inside the briefing text of a CEO) is not run: the Details section of the 0068 desktop part is not on `main`.
- **macOS and Windows.** Playwright runs on Linux only here; CI covers the Rust gates on all three systems.
