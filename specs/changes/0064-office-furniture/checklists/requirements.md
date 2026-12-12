# Requirements checklist: 0064-office-furniture

Spec: `specs/changes/0064-office-furniture/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass after review round 2 (one of them by the house convention for compound requirements, see Notes). No `[NEEDS CLARIFICATION]` marker is open: the direction of A1 to A4 was decided on the owner's behalf, and the owner may overturn it.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names. The room kinds and the desk kinds are closed lists of categories, not models; the owner picks the look from a mockup page (A9).
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience. Clarifications and Deviations are present and empty, as the contract keeps them until a later run or execution fills them.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. House convention: like 0051 and the living spec, a requirement joins several `SHALL` clauses about one behavior, each clause with its own observable (see Notes).
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario. The MODIFIED 0051/FR-008 traces to 0051 US1 and to US1, US2, and US3 of this change.
- [x] Every `SC-###` meets the success-criteria rules: a count, a share, or a budget, checked from the screen, the accessibility tree, a comparison with the props hidden, or the measures of the 0051 QA report. Widths are middle-region widths in CSS px.
- [x] User experience lists the flow, the states, the design status (none fixed; the owner picks from a mockup page, which also measures the lead room corners), and accessibility, with every state covered by a scenario, an `FR-###`, or a `PB-<n>`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized (not applicable: no new data, action, or permission), and failure inputs, including the speed check that runs again after the update.
- [x] Key entities are listed: the arrangement and the desk prop set, both derived and not stored, with their inputs.
- [x] Changes to existing behavior include `PRESERVED` statements (six).
- [x] Assumptions and dependencies are listed; no silent guess remains in a requirement text.
- [x] Scope is bounded by explicit out-of-scope entries, including the proposed living spec split.
- [x] At most three `[NEEDS CLARIFICATION]` markers (none).
- [x] No vague words and no placeholders without an observable. "Small" in the term Desk prop is bounded by FR-005 (no cover of the laptop, the mascot, the plate, or the places of the signs and marks).
- [x] Terminology is consistent across stories, requirements, entities, and criteria (room prop, room kinds, new kind, desk prop, desk kinds, visible prop, arrangement, different arrangements, desk prop set, cover, cross, lead room, floor note).
- [x] The spec meets the spec contract's Size rule: 6 ADDED requirements and 1 MODIFIED requirement in one capability.

## Notes

- **Compound requirements (house convention):** the checklist asks for "one observable behavior" per `FR-###`. 0051 and `specs/office-scene/SPEC.md` write one requirement per behavior with several `SHALL` clauses, for example 0051/FR-002 and 0051/FR-003. This spec follows that style: for example FR-002 holds the inputs of the arrangement, its stability, and its variation in one requirement, each clause testable through SC-002 and SC-003. The item passes under that convention; a reader who wants one clause per requirement should count it as failing, and the split would push the living spec further past its limits.
- **Living spec size (for the ship step):** `specs/office-scene/SPEC.md` has 364 lines and 23 requirements. This change adds 6 requirements (29, under the limit of 30) and about 90 lines (about 450, past the limit of 400). The ship step must stop before the merge and propose a split. Out of scope records the proposal for the owner: a capability `office-isometric` for the entries of 0051 and 0064.
- **Folded into 0051/FR-008:** the solid-object rule for props, the rule against logos and words, the still-props rule, and the rule that a prop that cannot be made is left out are now one MODIFIED entry, 0051/FR-008, which keeps its qualified ID and adds the props to its object list. 0051 is archived with `status: shipped`, so the modification does not block the ship step. `supersedes:` stays empty, as in 0051, which modified 0032 entries the same way.
- **Feasibility of the counts:** the counts of SC-001 for the team floor (4), the CEO floor (2), and the No team floor (3), and the count of SC-004 (5), are design values; A7 lets the plan record a lower count as a deviation. The lead room minimum of 1 is not waived; the second prop depends on the room in the two back corners, which the mockup step measures.
- **Review round 1 (first draft), hostile-reader pass, found and fixed:** a shift of one plant could pass "different arrangements"; FR-002 promised that every pair of teams differs while A5 accepts chance matches; FR-005 forbade desk props to cover the desk top they stand on; "cross" had no meaning.
- **Review round 2 (independent advisor, 12 findings), fixed in place:**
  1. FR-001 excluded the lead room and every 0051 object, rug and plank lines included. It now excludes only the objects that take space, lets props stand on the rug and the plank lines, and leaves the lead room to FR-004.
  2. "Kind = its use" could not carry the counts. The Terms now give closed lists of room kinds and desk kinds, and "new kind" is a listed room kind outside the 0051 set.
  3. The pointer rule broke the hit areas of today. FR-006 and SC-008 now compare with the props hidden: the same desk, or no desk, and the same pointer shape at every point.
  4. The arrangement depended on the raw width and on the desks that show. FR-002 now takes the team or the floor kind, the number of desk columns, and the number of desks. A resize that keeps the columns moves no prop except one that FR-005 leaves out or brings back. SC-003 uses 2 windows of the same width and a resize from 1200 to 1250 CSS px. The resize and search edge cases match.
  5. Chance matches: SC-002 is now at least 9 different arrangements among 10 teams of 8, and SC-004 at least 5 different sets among 8 agents in 9 of 10 new offices. US1 scenario 3 says "within SC-002". Two desk sets differ by kind or by side of the laptop. Two arrangements pair props by kind and then by nearest place, measured against the width of the wider prop of the pair.
  6. Covering went one way only. FR-005 now keeps every prop clear of the places of the Needs you signs, the selected mark, the focus mark, and the sleep sign in every state, and of the mascot in every pose. The term Visible prop counts a prop only when at least half of it shows with no focus card open.
  7. SC-001 uses a middle region of 1200 CSS px. It adds the CEO floor (at least 2 new kinds) and a No team floor of 8 (at least 3). A11 and FR-001 let props stand in the CEO's office.
  8. Size: FR-006 and FR-008 of the first draft are folded into a MODIFIED 0051/FR-008; the size note is corrected; the compound style is recorded as the house convention; the living spec split is proposed under Out of scope.
  9. The lead room needs at least 1 prop, and 2 where each back corner has room for one; the mockup step measures the corners (FR-004, A7).
  10. A new edge case and A12 cover the speed check that runs again after the update. SC-006 bounds its median frame on the integrated graphics setup to at most 10 percent above the value without props.
  11. SC-007 asks 3 shades for kinds that stand on the floor and 2 (a front and one edge) for wall kinds; 0051/FR-008 says the same for wall props.
  12. The Terms define the floor note and the lead room.
- **Hostile-reader pass, round 3 (after review round 2), found and fixed in place:** a desk prop that stands on a desk top crossed the desk under the term Cross; the term now excludes it. "Both back corners hold one" could mean either "a prop stands there" or "there is room"; FR-004, US3, and SC-001 now say "has room for one". Checked with no change: FR-002 forbids the arrangement to follow which agents show, so a member swap at the same count moves nothing; the picture and the shelf are room kinds, so FR-005 keeps wall props off them as "another prop"; a bare `FR-007` inside the MODIFIED 0051/FR-008 names 0051/FR-007, as the living spec reads bare IDs, and the 0064 entries in it are qualified.
- **Text rules:** no vendor, product, person, or office names; no em dash and no zero-width characters.
