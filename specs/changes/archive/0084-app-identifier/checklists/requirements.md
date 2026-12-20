# Requirements checklist: 0084

Checked on 2026-12-19 against `SPEC.md` (status: approved, shape: small).

## Content quality

- [x] No implementation detail: no language, framework, or API names; the folder names are what the person sees.
- [x] Focused on what the person sees: the data folder and the app identifier.
- [x] Only the sections of a small spec are present.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to the Intent.
- [x] Every `SC-###` is measurable and verifiable without the code.
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-4).
- [x] Edge cases cover an office left in an old folder.
- [x] Assumptions are listed; no silent guess remains in the requirement text.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] Terminology is consistent: "data folder", "app identifier".
- [x] Size: one capability (`server-and-terminal`), 2 added `FR-###`, within the small-spec limit.
