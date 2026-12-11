# Requirements checklist: 0040-organization-screen

Spec: `specs/changes/0040-organization-screen/SPEC.md` · Status: approved · Shape: full · Date: 2026-12-11 · Result: 16 of 16 items pass (before the review round: 16 of 16 claimed, with 4 cited ids not checked). No `[NEEDS CLARIFICATION]` marker. A script checked all 58 qualified ids that SPEC.md and inventory.md cite against the living specs on this branch: 0 are missing.

## Checklist

- [x] No implementation detail: no language, framework, storage, API, or file names.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.
- [x] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, a fixed design link when a design exists, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed when the change involves data.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two).
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.
- [x] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] The spec meets the spec contract's Size rule, or Out of scope records the declined split.

## Notes

- **Size rule:** 8 ADDED (FR-001 to FR-008) and 3 MODIFIED (0031/FR-001, 0002/FR-004, 0036/FR-001) requirements, 11 in all; 0 REMOVED. The owner put the lead and role change in scope; it shares the rules of a move inside FR-006 instead of a new requirement, and the split stays declined (Out of scope). The 3 MODIFIED success criteria (0031/SC-001, 0002/SC-002, 0033/SC-004) do not count. Out of scope records the declined split into an organization view change and a rename-and-move change.
- **Cross-capability modify:** 0002/FR-004 and 0002/SC-002 are in `agent-hierarchy`, and 0033/SC-004 is in `window-accessibility`. The ship step merges their final text there, as 0031 did for the office scene. `supersedes:` lists all five.
- **Unchanged under new terms:** Context lists every entry that keeps its text because "the Agents view", "the agent list", "a row of the Agents view", "the hierarchy view", and "the Team view" now mean the Organization view or an agent row. 0002/SC-002 left that list, because its "under their correct parents" does not fit the tree of FR-001; it is now MODIFIED. 0031/FR-005 keeps its text with the term "selected item", and 0033/FR-004 with the term "one region at a time".
- **Design link:** no design exists. layout.md is a sketch of regions and says so; the spec states that the plan adds a fixed design before it builds the visuals. This item passes on that condition, as in 0031.
- **Implementation detail:** the spec names no file or technology. Tree roles (level, set size, expanded, selected, toggle buttons with a pressed state) and the menu sign that is not an accessible control inside a tree item are stated as accessibility behavior.
- **New office behavior that the plan must build:** move (FR-006), rename (FR-005), the hold that an agent keeps as its own after a change of place (FR-006, FR-007, A-15), the project delete refusal for teams (FR-007), and the team delete that keeps temps under their parent (A-13; today a team delete removes the place of every agent of the team, temps included).
- **Inventory and layout:** both read and linked. inventory.md now marks the behavior changes (Enter or click on an agent row opens it; the agent shortcuts 1 to 9 are removed; the header add actions no longer follow the selection) and has rows for the delete result text, the "The hierarchy did not change." refusal, the "Stopping" text, the character drawing on rows, and the create buttons that followed the selected place. layout.md describes the menu sign as pointer only.
- **Text rules:** 0 em dashes, 0 en dashes, 0 arrows, 0 zero-width characters in the change folder (checked by a character search). No person-like names in SPEC.md, inventory.md, layout.md, or this file.

## Hostile-reader pass

Round 1 and 2 (spec writer). Findings fixed in place:

- **Members' order** was "server order", which 0005/FR-003 reads as "the order of the Agents view", a loop under the new terms. Now: the order of creation (FR-001, A-3). Teams follow the floor order of 0032, the newest first.
- **Project and team rows with no matching agent** had no rule while the search is empty and the filter is All. FR-002 now shows every project row of the project choice with its team rows in that state.
- **The CEO row** is the agent row of the CEO (Terms), so its menu has every agent action plus New team (FR-007).
- **Row action menus per row kind** are listed in FR-007, and FR-004 says which place each add action fills in.
- **Group rows** have no detail and no actions; Enter only expands or collapses them (Terms, FR-003).
- **0003/FR-002** requires the last output line and the task line: FR-001 shows both (A-14).
- **Move targets** leave out the current place (FR-006).
- **0031/FR-005** would hide a team detail; Terms define the selected item.
- **Rename side effects** on branches and folders are forbidden (FR-005, A-10).
- **A malicious agent** cannot rename or move (PB-3).

Round 3 (independent review, folded in 2026-12-11):

- **Reports:** the old A-11 kept waiting reports with the old parent, which contradicts 0015/FR-005. A-11 now withdraws and records them; FR-006 applies the new tree to 0002/FR-008, 0007/FR-004, 0012/FR-005, 0015/FR-005, 0020/FR-004, and 0035; the team delete applies it the same way (FR-007); US4 scenario 7 tests it.
- **Holds:** a move or a team delete could silently end or start a hold that covers an agent (0007/FR-004). FR-006 and FR-007 now allow the change and release no hold: an agent that loses its held ancestor keeps a hold of its own, named in its action record entry, and an agent put under a held ancestor is covered by that hold, named in the result (A-15, owner decision 2026-12-12). FR-001 shows "held by" and the ancestor's name; the Move to choice names the new parent; US4 scenarios 8 and 9, US6 scenario 7, SC-004, and SC-012 test it.
- **Notices:** a move types nothing into a terminal and sends no notice to an agent (FR-006, A-16, an owner question).
- **Success criteria that the change breaks:** 0002/SC-002 and 0033/SC-004 (11 middle views) are now MODIFIED; SC-011 replaces tests of the Agents table columns and the Team tree nesting with tests of FR-001 or FR-008.
- **Races between two windows:** FR-005 (name changed elsewhere), FR-006 (agent or team no longer at its place), and FR-007 (the agents that a question named changed) now change nothing; the two-windows edge case says that focus follows a moved row without scrolling.
- **Control inside a tree item:** FR-007 now opens the menu from a secondary click, a pointer-only menu sign, and the keys, with no accessible control inside the tree item.
- **Focus:** FR-008 covers every way a focused row can leave the tree, with a fallback to the Organization view heading and an announcement; FR-005 announces a refused name.
- **Empty states and collapse:** the no-match message shows only while a search or a filter is set; a search or filter expands the rows above a match whatever their collapsed state and gives back the person's state when cleared; a new selection expands its ancestors once.
- **Narrow layout:** FR-003 and the Terms say what selecting a project or team does while one region shows at a time; US2 scenario 1 is limited to three regions, and scenario 6 covers one region.
- **Open places:** temps of members, temps without a parent, and other projects' rows while one project is chosen now have a place and a count rule (FR-001).
- **Refused project delete** names the agents and the teams, as the office names the agents today (FR-007, US3 scenario 6).
