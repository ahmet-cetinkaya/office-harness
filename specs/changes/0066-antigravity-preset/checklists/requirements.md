# Requirements checklist: 0066

Checked on 2026-12-13 against `SPEC.md` (status: approved, shape: small).

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on what the person sees: the preset name, the program it starts, and the character of an agent.
- [x] Only the sections of a small spec are present.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to the Intent.
- [x] Every `SC-###` is measurable and verifiable without the code.
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-3) and the full text of the modified 0047/FR-001.
- [x] Edge cases cover a command with arguments, a folder named like the program, and an existing `gemini` agent.
- [x] Assumptions are listed; the missing server adapter for `agy` is stated (A1) and kept out of scope.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] Terminology is consistent: "preset", "program", "character kind".
- [x] Size: 1 modified and 1 added `FR-###`, within the small-spec limit. The preset belongs to `agent-panel`; FR-001 names the character kind of 0032/FR-001 in `office-scene` without changing that rule.

## Passes run

- Hostile-reader pass 1: "the same character" made exact as "the character kind of `gemini`"; an existing `gemini` agent shown under Custom is named as an edge case, so that PB-2 is not read as "the form shows Gemini CLI".
