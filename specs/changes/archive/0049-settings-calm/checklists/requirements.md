# Requirements checklist: 0049-settings-calm

Spec: `specs/changes/0049-settings-calm/SPEC.md` · Status: draft · Shape: lean · Date: 2026-12-12 · Result: 10 of 10 items pass. No `[NEEDS CLARIFICATION]` marker. No person was available to answer questions, so the open points are recorded as Assumptions A1 to A10. Revised the same day for two owner scope adds: the Safety view moves into Settings as its first group, and the Settings icon becomes a gear.

## Checklist

- [x] Every `FR-###` states one observable behavior that a test can check (12 added requirements, 9 modified entries: 6 requirements and 3 success criteria of other changes).
- [x] Every `SC-###` names its test and its expected result (12 criteria: 2 unit, 9 e2e or automated accessibility checks, 1 unit or e2e icon check).
- [x] No vague words: dialog titles, button names, the appearance line, the shortcuts summary, and the focus targets are exact.
- [x] No implementation leakage: the spec names no file, component, framework, or helper function.
- [x] Edge cases cover an office on hold while Settings is closed, the order of 0040 and this change, a locked store, a load failure, a lost opener, a change from another window, the 100-secret limit, a double press, a long name, and a close during key recording.
- [x] Privacy is bounded: a secret value field shows only in a dialog, is masked, and is emptied on save, cancel, close, Escape, and refusal (0026/FR-018 as modified).
- [x] Changes to existing behavior are written as MODIFIED blocks with qualified IDs: 0031/FR-001, 0031/SC-001, 0031/SC-005, 0033/SC-004, 0042/FR-001, 0026/FR-017, 0026/FR-018, 0036/FR-002, 0038/FR-001.
- [x] At least two PRESERVED statements name behavior that must keep working (PB-1 to PB-7).
- [x] Scope is bounded by explicit out-of-scope entries, and the declined split is recorded; the change adds no setting, check, limit, or server request (FR-010).
- [x] Terminology is consistent: "Settings view", "card", "group", "dialog", "disclosure", and "Close button" mean one thing each.

## Notes

- **Size:** 12 added requirements, over the limit of 10. Out of scope records the split that was proposed and declined: "Split: proposed 0049 settings calm (groups and dialogs) and a separate Safety merge with the gear icon; kept as one, because the owner added the Safety merge and the icon to this change and all of it is one screen."
- **Not found:** 0007 and 0035 have no requirement that places the hold, the office record, the limits, or the schedule switch in a Safety view (A9); the Safety view comes only from 0031/FR-001, the 0031 Terms table, and 0031/A6. No spec states the "On hold" mark on a navigation row; MODIFIED 0031/FR-001 now states it for the Settings row.
- **Count of middle views:** 11 after this change on the shipped baseline (Office, Agents, Needs you, Tasks, Team, Templates, Temps, Schedules, Notifications, Settings, About). 0040 counts 11 with Safety; with this change and 0040 both shipped, the count is 10 (Edge cases). The 0040 text of 0031/SC-001 says "11 middle views" but "10 of 10 times", which does not agree with itself; this change does not edit 0040.
- **Ship dependency:** 0036 and 0038 are not in the archive yet. The ship step of this change waits until they ship (A8).
- **Hostile-reader pass:** done once. Fixed in place: a delete now has a success observable (FR-006); Cancel in the appearance dialog stores nothing and the next opening shows the stored look (0038/FR-001 as modified); the focus target when the opener is gone is named (Edge cases); the state of "Add secret…" after a load failure is named (Edge cases); a long dialog title cites 0033/FR-005. Second pass after the scope adds: the hold state on the Settings row while the view is closed, and the order of 0040, are now edge cases; the gear icon has a test with counts (SC-012).
- **Text rules:** no em dash, no outside product or ticket name, no file path.
