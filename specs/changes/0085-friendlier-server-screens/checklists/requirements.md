# Requirements checklist: 0085

Checked on 2026-12-20 against `SPEC.md` (status: draft, shape: small).

## Content quality

- [x] No implementation detail: no language, framework, or API names; icons and places are what the person sees.
- [x] Focused on what the person sees: the place, icon, focus, and next step of each server screen.
- [x] Only the sections of a small spec are present.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to the Intent.
- [x] Every `SC-###` is measurable and verifiable without the code.
- [x] Changes to existing behavior include `PRESERVED` statements (PB-1 to PB-3).
- [x] Edge cases cover a custom data folder, a short window, and reduced motion.
- [x] Assumptions are listed; no silent guess remains in the requirement text.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker.
- [x] Terminology is consistent: "office server screen", "card", "default place".
- [x] Size: one capability (`server-and-terminal`), 5 added `FR-###`, within the small-spec limit.
