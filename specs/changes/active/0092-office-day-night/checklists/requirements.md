# Requirements checklist: 0092

Checked on 2026-12-20 against `SPEC.md` (status: draft, shape: full).

## Content quality

- [x] No implementation detail: the rules name looks, phases, times, contrast, and frames, not code, libraries, or file layout.
- [x] Focused on what the person sees: the light of the Office view at each local time, and one Settings card.
- [x] All sections of a full spec are present; Clarifications record the owner decisions of 2026-12-20.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior.
- [x] Every `FR-###` traces to a user story (US1 to US3).
- [x] Every `SC-###` is measurable with a test clock, a still, a contrast check, or a frame count, without the code.
- [x] Changes to existing behavior quote the full revised text of 0051/FR-008, 0051/SC-009, and 0049/FR-001, each with its note.
- [x] Eight `PRESERVED` statements (PB-1 to PB-8): arrangement, no new fact, motion, light direction, app colors, theme choice, budgets, no new scene data.
- [x] Edge cases cover daylight saving time, a time zone change, sleep and wake, a hidden window, two windows, reduce motion, forced colors, an invalid or failed save, a floor with no lamp, the Preparing text or error, and an unconnected window.
- [x] Every visible state of the User experience table is covered by an `FR-###` or a scenario.
- [x] Assumptions A1 to A9 record each default; of the six product choices, OQ-1, OQ-3, OQ-4, and OQ-5 are owner decisions in Clarifications, and OQ-2 and OQ-6 are accepted assumptions (A3, A6), confirmed by the reviewer as owner proxy on 2026-12-20.

## Readiness

- [x] No `[NEEDS CLARIFICATION]` marker and no open question; the requirements match the owner decisions (Terms Phase and Step, FR-001 to FR-003, FR-007, FR-008).
- [x] Terminology is consistent: "phase", "day look", "night look", "step", "lamp", "Office light", "contrast items".
- [x] Size: 8 added `FR-###`, within the limit of 10. The Settings card touches a second capability; the split is proposed and declined under Out of scope.

## Hostile-reader pass

- Round 1: "every window and glass pane" would have put the night sky in the glass wall of a lead room, which is inside the building; fixed to "every window".
- Round 1: the time of the lamp switch under "Always day" or "Always night" was open; FR-001 sets the whole look, lamps included, for those choices.
- Round 2 (independent read, 8 findings, all fixed):
  - FR-006 could leave a stale look while no frame draws; it now sets the first frame after a hidden window and 1 minute after a wake, a clock set, or a time zone change.
  - The 0051/FR-008 lamp clause named only the dusk and dawn times; a lamp now changes only when the look changes (FR-001).
  - The contrast items now include the text drawn in the scene at 4.5:1, the term Behind defines what lies behind an item, and US2/S1 says at least 4.5:1.
  - The term Step now maps minute m to step m + 1 of 60, the lamps switch in the step frame of the half hour, and SC-003 counts exactly 60 frames.
  - Forced colors showing the day look is now in FR-001, not only in Edge cases.
  - FR-002 keeps every mascot from looking like the faded mascot of 0076; SC-001 checks it.
  - PB-8 keeps 0051/PB-3: the Office light is an app setting, not a stored value of the scene.
  - The 0049/FR-001 note keeps "modified by 0071, 0083".
- Round 3 (review, 2 blocking and 4 other findings, all fixed):
  - FR-003 and the dawn and dusk sentence of 0051/SC-009 now hold only while the Office light is "Follow the time of day" and no forced-colors mode is on, so they do not conflict with "Always day", "Always night", or forced colors.
  - The owner decisions and this check carry the date 2026-12-20.
  - FR-002 and SC-001 now measure the mascot rule: the night to day luminance ratio of each mascot is at least that of the back wall.
  - The MODIFIED 0049/FR-001 keeps the living form, with no story tag.
  - The empty `plan:` field is gone from the frontmatter.
  - FR-001 and Edge cases now show the look that applies within 1 second when a forced-colors mode turns on or off while the scene shows.
