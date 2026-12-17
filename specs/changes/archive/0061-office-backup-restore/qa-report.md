# 0061 QA report

The server part shipped in #283 (`cb6ecf3`) with its host, crash, and coverage tests. This report covers the desktop part and the state of the whole change.

## Checks run on Linux

| Check | Scope | Result |
|---|---|---|
| `cargo fmt --all --check`, `cargo clippy -p office-harness-desktop -p private-fs --all-targets -- -D warnings` | desktop core and `private-fs` | pass |
| `cargo test -p office-harness-desktop -p private-fs` | 116 and 14 tests: the file writes, the data-folder refusal, the transfer, the owner-only create (SC-014 on Linux) | pass |
| `bun test src` | every webview unit test, with the models, service, and controller of the backup module | pass |
| `svelte-check`, eslint, prettier | the webview | 0 errors |
| `playwright test e2e/office-backup.spec.ts --repeat-each=3` | export and import with the keyboard alone, the order of the preview, the refusals, the cancels, focus, the reload after an import, 200% zoom (SC-010, SC-012, PB-5) | 21 of 21 |
| `playwright test` | the full suite | 1119 pass |
| `cargo run -p office-harnessd --example scratch_guard` | a new folder passes; the default data folder, the home folder, a folder with a file, and no argument are refused | pass |

## Open

- **Hands-on desktop run.** The run of the real app through `scripts/scratch-desktop.sh` (an export of an office of 12 agents, 5 schedules, and 30 cards, a search of the file for each marker, an import into a second scratch folder, a restart, and 10 cuts of the server during an import) has not been done for the desktop part. The server side of SC-002, SC-005, and SC-006 is covered by the host tests of #283. The script has been checked with shellcheck and its guard by the example above, not by a full run.
- **macOS and Windows.** The desktop core tests and the `private-fs` access-list path run there only in CI; Playwright runs on Linux only. The Windows `create_new_private_file` path is not compiled on Linux.
- **Keyring entry of the owner.** Not read, by design (OD-9).

## Known limits

- A text that holds a secret that the office never replaced (0026/FR-012) stays in the file; the notice says so.
- A file of a newer format version is refused by an older build.
- The connection lock is held for the export read and for the import write.
- The living specs `server-and-terminal` (34 requirements before, now 42 requirements and 480 lines) and `scheduled-directives` (now 468 lines) were past the size limit before this change. Proposed split: move Change 0061 into its own capability `office-backup`, and Changes 0034 and 0035 of `scheduled-directives` into `agent-schedules`. The split waits for the owner's decision.
