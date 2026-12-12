# Requirements checklist: 0051-office-3d-view

Spec: `specs/changes/0051-office-3d-view/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-12 · Result: 16 of 16 items pass. Two `[NEEDS CLARIFICATION]` markers are open (A1 default style, A3 interactions beyond the list); the spec stays `draft` until the owner answers and approves.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names. The three.js wish of the owner is recorded as a constraint for the plan, with no version.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules: a number and a way to count it.
- [x] User experience lists the flow, states, the design status (none fixed), and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized (not applicable: no new data or permission), and failure inputs.
- [x] Key entities are listed: the style choice and the camera.
- [x] Changes to existing behavior include `PRESERVED` statements (five).
- [x] Assumptions and dependencies are listed; no silent guess remains in a requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] At most three `[NEEDS CLARIFICATION]` markers (two).
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria (style, scene, camera, Unavailable).
- [x] The spec meets the spec contract's Size rule: 8 ADDED and 2 MODIFIED requirements, 10 in all, in one capability.

## Notes

- **Living spec size:** `office-scene` has 235 lines and 14 requirements. The merge adds about 10 requirements and 100 lines, which stays under 400 lines and 30 requirements.
- **Hostile-reader pass (round 1):** found and fixed in place: plate text smaller than readable for far desks in a lens view (FR-002 now binds it to every distance); a speed value (12 frames per second) without an owner (named a design value in A6); a camera move that could hide a desk (FR-008 of 0005 now brings the desk into view with its plate unobstructed).
- **Review round 1 (2026-12-12):** M1 FR-007 now restates the calm-motion limits for the scene and replaces 0032/FR-005 there; M2 FR-008 gives the check a size, runs it before the first show and on Try again, and A12 lets tests set Available or Unavailable; L1 supersedes lists 0005/FR-008, 0032/FR-004, 0032/A1, 0032/A2; L2 SC-006 bound to A8 and SC-009 says while the camera is still; L3 FR-002 and A13 say which plate wins when plates overlap; L4 FR-008 is two sentences; NIT three.js is marked as a constraint for the plan.
- **Research basis (for the plan, not the spec):** a web view may report a working 3D context while it draws in software, so a speed check at first show is part of FR-008. Pre-rendered pictures give the guaranteed fallback only for the Flat style, which stays (A4).
- **Open for the owner:** A1 (default style) and A3 (interactions beyond look, open, select, jump to a floor, and reset).
