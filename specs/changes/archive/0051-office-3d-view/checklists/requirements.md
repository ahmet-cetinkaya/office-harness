# Requirements checklist: 0051-office-3d-view

Spec: `specs/changes/archive/0051-office-3d-view/SPEC.md` · Status: shipped · Shape: full · Date: 2026-12-12 · Result: 16 of 16 items pass. No `[NEEDS CLARIFICATION]` marker is open: the owner answered A1, A3, and A8 on 2026-12-12.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names. The three.js wish of the owner is recorded as a constraint for the plan, with no version.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules: a number and a way to count it.
- [x] User experience lists the flow, states, the design status (none fixed), and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized (not applicable: no new data or permission), and failure inputs.
- [x] Key entities are listed: the style choice and the speed check result.
- [x] Changes to existing behavior include `PRESERVED` statements (five).
- [x] Assumptions and dependencies are listed; no silent guess remains in a requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] At most three `[NEEDS CLARIFICATION]` markers (none).
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria (style, scene, Next waiting, Unavailable).
- [x] The spec meets the spec contract's Size rule: 7 ADDED requirements in one capability.

## Notes

- **Living spec size:** `office-scene` has 235 lines and 14 requirements. The merge adds 7 requirements and about 80 lines, which stays under 400 lines and 30 requirements.
- **Revision to the owner's answers (2026-12-12):** the 3D style, the free camera, the camera controls, and every camera move are removed; Isometric, seen from the front, is the default; Next waiting is added (FR-003, US2); the fallback and keyboard stories stay. With no camera move, no requirement of 0005 or 0032 needs a change, so the first draft had no `MODIFIED` block and no `supersedes` entry: 0005/FR-008, 0032/FR-004, and 0032/FR-005 hold in both styles as written. Amendment 1 and the Deviations later changed three entries for the Isometric style only, and `supersedes` lists them: 0032/FR-001, 0032/SC-007, and 0005/FR-003. The amendment also modifies the 0051 FR-002 and the term Isometric in this file. FR-004 adds the bring-into-view rule for both styles, and FR-007 adds the no-idle-frame rule for the scene.
- **Depth:** no behavior needs a view that changes with depth. The fixed view can be drawn live or from pictures made once (A2); the plan compares the two.
- **Hostile-reader pass (revision):** found and fixed in place: a pointer press on the Next waiting button takes focus from the desk, so FR-003 counts from the desk that had focus last; the memory budget of SC-010 names which processes count; the speed check no longer delays every start, because its result is stored per computer and app version (FR-006, A9).
- **Review round 1 (first draft, 2026-12-12):** M1 motion limits, M2 the speed check, L1 supersedes, L2 the reference computer and a still camera, L3 the plate overlap order, L4 the two-sentence fallback, and NIT three.js as a plan constraint. M2, L2 (A8), L3, and the NIT carry over; M1, L1, and the still-camera part of L2 no longer apply, because the camera is gone.
- **Research basis (for the plan, not the spec):** a web view may report a working 3D context while it draws in software, so the speed check is part of FR-006.
- **Review round 2 (revision, 2026-12-12):** PASS with 2 LOW and 2 NIT. LOW-1: PB-1 now names Next waiting (FR-003) and bring into view (FR-004) as Flat additions. LOW-2: A9 accepts a later slowdown without a loss; the user can choose Flat, and the next update checks again. NIT-1: the empty `supersedes:` key is back. NIT-2 (bundle size) is a measured risk in the plan. Also fixed: A11 named the wrong app shortcuts (an app shortcut cannot be a letter alone, 0036), and the empty office shows no style control and no Next waiting, as it shows no header.
