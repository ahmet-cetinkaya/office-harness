---
status: completed
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-23
spec: specs/changes/archive/0099-agent-language/SPEC.md
commits: per-task
---

# Plan 0099

## Summary

Two new office settings, one new line in the office facts of a briefing, and one card in Settings. The watch that sends briefing updates needs no change, because it compares texts. No new request, no migration, no new dependency. One PR.

## Decisions

- **D1 Settings.** Two keys in the existing store: `agent_language` ("" is "System language", else a tag of the list) and `system_language` ("" is not known). Two keys and not one, so the report of the window and the pick of the person never share a value. An agent cannot reach `settings.*` today; a test pins it for both keys. The closed list and its refusal hold for both keys.
- **D2 List.** `AgentLanguage` in the agent domain holds the 30 tags with their English names and is the only place that turns a tag into the text of a briefing. So no typed text reaches a briefing through this setting. The desktop has the same tags for its list; a test reads both files and fails when they differ.
- **D2a The 30 tags.** ar, cs, da, de, el, en, es, fa, fi, fr, he, hi, hu, id, it, ja, ko, nb, nl, pl, pt-BR, pt-PT, ro, ru, sv, tr, uk, vi, zh-Hans, zh-Hant. Unclear ones: `pt` alone is pt-BR; `pt-AO` and other regions are pt-PT; `zh`, `zh-CN`, and `zh-SG` are zh-Hans; `zh-TW`, `zh-HK`, and `zh-MO` are zh-Hant; `no` and `nn` are nb; `iw` is he; `in` is id.
- **D3 Matching** of "tr-TR" to `tr` is in the desktop: the exact tag, then the script or region rule of Chinese and Portuguese, then the language alone. The window sends the tag of the list, or "" when the language is known and not in the list, or no request when it cannot read a language.
- **D4 Briefing.** `BriefingFacts` gets `language: Option<AgentLanguage>`; `rule_lines` adds the line. The facts bridge reads the settings once in a pass, not once for each agent. A failed read of the settings fails the build as a failed read of the tree does, so no agent gets a briefing without its line by accident.
- **D5 Report.** The desktop writes `system_language` once after it connects, and only when it differs from the stored value.
- **D6 Backup.** `agent_language` is listed as not yet carried, as the switch of 0074 is, because the file format has no line for it. `system_language` belongs to the machine.
- **D7 The lost save.** `SetSettingHandler` loads all settings, changes one, and writes all of them back with no lock, so on main today two saves at the same time can undo one of them without a word. The store changes one setting in one transaction with the read of the others, which fixes it for every setting and for an office import that writes settings at the same time. A write of the changed key alone would not do, because some keys are checked against others (shortcuts).

## Tasks

| Task | Content | Depends on | Proof |
|---|---|---|---|
| T0 | D7: red test with two writers that save at the same time, then the one transaction | none | SC-009; the test fails on main |
| T1 | D1, D2: the keys, the list, the refusals, the backup rows | T0 | unit tests, SC-005 |
| T2 | D4: the line in the briefing, whoami, the cut stops | T1 | SC-001, SC-003, SC-004, SC-006 |
| T3 | Server tests with a running and a stopped agent | T2 | SC-002, the edge case of a start before the first window |
| T4 | D3, D5: the matching and the report of the window | T1 | unit tests for each unclear tag of D2a, for a listed one with a region, for an unlisted one (""), and for no language (no request) |
| T5 | The card with its states | T4 | unit and Playwright tests at normal and 360 px width |
| T6 | Docs, changelog (Added), living specs, archive, hands-on run in the built app | T1 to T5 | SC-007; SC-008 is an owner check |

## Traceability

| Entry | Task |
|---|---|
| FR-001 | T0, T1, T2, T4 |
| FR-002, 0068/FR-001, 0068/FR-009, 0079/FR-002 | T2 |
| 0068/FR-004 | T3 |
| FR-003, 0049/FR-001 | T5 |
| FR-004 | T1 |
| US1/S1, US1/S2 | T2 |
| US2/S1, US2/S2, US2/S3 | T3 |
| PB-1, PB-2, PB-4, PB-5 | T2, T3, with the existing briefing tests; their expected texts change only by the one line, and stay equal without a language |
| PB-3 | review of the diff in T6 |

## Risks

- The first start after the update takes one turn from each continued agent with a typed briefing, and sometimes two (A1). It goes into the changelog.
- Every running agent takes one turn after a change of the language. The card says so.
- WebKitGTK may report another language than the desktop session. T6 checks it in the built app with `LANG` set to Turkish, to German, to Icelandic, and to C.

## Final verification

Format, clippy, the tests of the agent module, the briefing and settings tests of the server, the desktop unit tests, the new Playwright file, and the hands-on run. The full suite runs in CI.

Roll back: revert the commits before a release. After that, an older version does not start on a database that holds the two new keys (`settings_repository.rs` refuses an unknown key), as with each setting that was added before. A stored tag that a later list no longer has reads as "System language" and never stops a start; T1 tests it.
