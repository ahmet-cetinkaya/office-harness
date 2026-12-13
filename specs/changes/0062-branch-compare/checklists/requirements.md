# Requirements checklist: 0062 Compare an agent's branch with its base

Checked on 2026-12-13 against `SPEC.md` (status `draft`, shape `full`).

## Content quality

- [x] No implementation detail: no language, framework, storage, git command, or code layout is named.
- [x] Focused on user value: each story says what the owner sees and why.
- [x] Sections that do not apply are removed; every section of a full spec has content.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern with `SHALL` and an observable behavior (FR-001 to FR-008, MODIFIED 0016/FR-005).
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-010).
- [x] User experience lists the flow, the visible states (each maps to an FR or a scenario), the reason for no design link, and accessibility.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities: none stored, with the reason.
- [x] PRESERVED statements: 6 (PB-1 to PB-6).
- [x] Assumptions (A1 to A10) and the dependency on 0010 and 0016 are listed.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. The five open questions are decided on the owner's behalf and recorded in Clarifications ("owner may overturn").
- [x] No vague words or placeholders.
- [x] Terminology is consistent: base, tip, merge base, ahead, behind, Against base, Since last commit.
- [x] Size: 8 ADDED + 1 MODIFIED = 9 FR entries, within the limit of 10.

## Text rules

- [x] No em dash, no en dash, no arrows (`grep -nP '[\x{2013}\x{2014}\x{2190}\x{2192}]'`: no match).
- [x] No people or team names, no ticket keys; "the owner" for the product owner.
- [x] Qualified ids for other changes, bare ids for this change's entries.

## Cited ids

0016/FR-002, FR-003, FR-004, FR-005, FR-007, FR-008, FR-009, A2, A3, A10, PB-1, PB-3, PB-4, SC-001 to SC-006, SC-008, SC-009, and the Deviations of 0016; 0010/FR-003, 0010/A2, 0010/PB-5; 0001/FR-028; 0033/FR-003. The independent read checked them (see below).

## Independent read (fixed)

An independent read found 1 high, 8 medium, and 12 low items. All are fixed in `SPEC.md` unless noted:

1. High: the edge case "base merged into the branch" claimed that only later work shows. Fixed: the merge base is the merged base commit, and all the agent's work still shows.
2. Medium: the base lookup could be shadowed by a tag or another reference, and no trust boundary was stated. Fixed in FR-008, SC-010, and an edge case.
3. Medium: renamed secret-looking files can show under a new name. Fixed: SC-005 is narrowed, and A9 records the residual risk.
4. Medium: FR-002 and FR-005 disagreed on counts. Fixed: FR-002 holds only when the comparison was made.
5. Medium: repository rules could hide a diff as binary. Fixed in FR-004 (binary only by the 0016 content rule); untracked files added to FR-003.
6. Medium: a subfolder root hid changes outside the root. Fixed: Intent, FR-006, A10.
7. Medium: no warning when the tip is not the agent's branch. Fixed in FR-002.
8. Medium: no-fetch rule sat under PRESERVED only. Fixed: FR-008 and the partial copy case in SC-004.
9. Medium: SC-001 counted 3 other files, there are 4. Fixed.
10. Low: front matter `supersedes`, MODIFIED text, citations (0033/FR-003, 0016/A10, 0039), commit-base wording, merge base definition, 10,000 cap wording, list order and kinds, the unreachable "no base recorded" state (removed), the reveal reset on a choice change, the clashing term "Uncommitted changes" (renamed "Since last commit"), and wording. All fixed.
