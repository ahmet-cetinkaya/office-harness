# Requirements checklist: 0087

Checked on 2026-12-20 against `SPEC.md` (status: approved, shape: small).

## Content quality

- [x] No implementation detail: no language, framework, or API names; the spec names what the person sees.
- [x] Focused on what the person sees: the header, the cards, and the link buttons.
- [x] Only the sections of a small spec are present.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to the Intent.
- [x] Every `SC-###` is measurable and verifiable without the code.
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-3).
- [x] Edge cases cover a narrow window and a long version text.
- [x] Assumptions are listed; no silent guess remains in the requirement text.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] Terminology is consistent: "header", "card", "link button".
- [x] Size: one capability (`settings-and-about`), 3 added `FR-###`, within the small-spec limit.
