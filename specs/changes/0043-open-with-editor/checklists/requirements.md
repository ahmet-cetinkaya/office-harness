# Requirements checklist: 0043

Checked on 2026-12-11 against `SPEC.md` (status: draft, shape: full).

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A", except User experience.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` is measurable, technology-agnostic, user-focused, and verifiable without the code.
- [x] User experience lists the flow, every state, accessibility, and the absence of a design file, with every state covered by a scenario or an `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed (the code editor setting).
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-4).
- [x] Assumptions are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent: "file view", "editor folder", "code editor setting", "preset", "Another program".
- [x] Size: one capability (`file-browser`) and 10 `FR-###` entries, within the limit.

## Passes run

- Defaults before questions: every decision came with the request; the remaining facts were read from the existing implementation and recorded as Assumptions.
- Hostile-reader pass, round 1: found the loading and load-failed states of the section and the loading state of the button without an `FR-###`; FR-002 and FR-005 now cover them. Found that a stale enabled state could mislead; FR-006 reads the program at each press and the Assumptions record the stale display.
- Hostile-reader pass, round 2: no new gap.

## Notes

- The setting key `code_editor` and the word "shell" appear on purpose: the key is the office setting contract that other clients see, as 0036 names `app_shortcuts`, and "no shell" is the security behavior under test.
- FR-006 and FR-009 each group the outcomes of one press under one trigger; each outcome has its own observable and its own success criterion (SC-004, SC-007, SC-008).
- "works as before" in PB-2 and PB-4 is bounded by the cited 0016 requirements, and "works with the keyboard alone" is the observable of the accessibility line.
- The presets are counted, not named, so the spec names no other product; the plan keeps the list the implementation has.
- SC-010 (no log line holds the program or its arguments) has no existing test; the plan must give it evidence.
