# QA report: App icon color preference (0071)

## Delivered state

- **System:** Linux only, headless. No macOS or Windows machine was used; CI builds and tests the core on Linux, macOS, and Windows.
- **Hands-on rows:** waived by the owner, who uses the app daily (spec Deviations, DV-2). No check by hand in the running app, no screen reader.
- **Automation:** core unit tests (`app_icon`), desktop unit tests (`modules/icon-color`, `shell/theme`), and the e2e spec `e2e/icon-color.spec.ts` against the built webview with the mock core. The mock core records each `set_app_icon` call; the e2e spec decodes the PNG and reads the colors of the tile and the front wall.

## Results

| Criterion | Status | Evidence |
| --- | --- | --- |
| SC-001 | PARTIAL | e2e US1/S2 and US1/S4: a click and the arrow keys pick a palette; the accent changes at once and a drawn icon reaches the core within 1 s of the click. The 30 s keyboard path, the 14 palettes on Windows, macOS, and a Linux desktop by hand are waived. |
| SC-002 | PARTIAL | e2e US2/S2: with Tokyo Night saved and the server not reachable, the accent of the first content in the window is the Tokyo Night accent, and the icon reaches the core within 2 s. 10 launches of the real app are waived. |
| SC-003 | MET | e2e US2/S1 and unit tests: no saved value gives Teal and navy selected, its accent, and its icon. |
| SC-004 | MET | Unit test `shell/theme/icon-accent-contrast.spec.ts`: 28 of 28 combinations reach 4.5:1 on every accent surface and for the ink on the fill, with the hue within 10 degrees. e2e US3/S3 and a unit test: the attention amber is unchanged. |
| SC-005 | PARTIAL | e2e: the accessibility tree has the group "App icon color" and 14 radios with name, checked state, and `aria-posinset`/`aria-setsize`; the reset text goes to the live region. The screen reader check is a residual, as for 0033/SC-008. |
| SC-006 | MET | Unit tests and e2e for missing, empty, unreadable (bad JSON and a storage that throws), wrong kind, and unknown id. |
| SC-007 | MET | e2e US1/S3: with the core refusing the icon, the pick is saved, the accent changes, and no error shows. |

## Open checks

- The Dock icon on macOS and the window icon on Windows were not seen. The macOS code follows Tauri's own development-build call and compiles in CI only.
- On many Wayland desktops the window shows the installed teal icon; this is expected (FR-009) and was not checked by hand.
