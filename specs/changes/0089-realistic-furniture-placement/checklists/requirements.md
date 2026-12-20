# Requirements checklist: 0089

Checked on 2026-12-20 against `SPEC.md` (status: draft, shape: small).

## Content quality

- [x] No implementation detail: the rules name walls, walkways, and what faces where, not code.
- [x] Focused on what the person sees: where each piece of furniture stands in the Office view, and how the desk laptop looks.
- [x] Only the sections of a small spec are present.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to the Intent.
- [x] Every `SC-###` is measurable and verifiable without the code.
- [x] Changes to existing behavior name the entries of 0064 that they modify, each with its note.
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-6).
- [x] Edge cases cover a shallow floor, a narrow floor, and a lead room on the left wall.
- [x] Assumptions are listed; no silent guess remains in the requirement text.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] Terminology is consistent: "side wall", "open floor", "walkway".
- [x] Size: one capability (`office-furniture`), 8 added `FR-###` in two short sections, within the small-spec limit.
