# Requirements checklist: 0034-scheduled-temp

Spec: `specs/changes/archive/0034-scheduled-temp/SPEC.md` · Status: shipped · Shape: full · Date: 2026-12-03 · Result: 16 of 16 items pass. No `[NEEDS CLARIFICATION]` marker. Every requirement id that the spec cites was checked against the specs on this branch (base `aca312f`).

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
- [x] The spec meets the spec contract's Size rule.

## Notes

- **Size rule:** 9 ADDED requirements (FR-001 to FR-009), 3 MODIFIED requirements (0025/FR-001, 0025/FR-010, 0025/FR-012), and 2 MODIFIED non-requirement entries (0025/PB-1, 0025 A14). The capability `scheduled-directives` has 14 requirements today and 23 after the merge, under the limit of 30.
- **Design link:** no design exists for this change. The spec adds fields to the existing schedule form and text to the existing row, and says that the plan adds no other visuals without an owner-approved design. This matches 0025 and 0020.
- **Decisions applied (owner may overturn):** recorded as the Clarifications session of 2026-12-03: parent, no stacking, same objective, cap refusal as `failed`, the end of a temp leaves the schedule on, and no temp after a restart without a due time.
- **Decision changed by the code and the specs:** the request named "the CEO or a team lead" as parent. The 0002 tree rules (0002/FR-001) make a child of the CEO a team lead, and a team holds one lead, so a temp under the CEO would need a team without a lead at every run. The spec offers team leads only (A1, Clarifications).
- **Fields added beyond the request:** a create of an agent needs a CLI command (0001/FR-012), and agent names are unique in the office, so the schedule keeps a CLI command (FR-001) and each temp gets the schedule's name and the lowest free number (FR-002, A3).
- **Divergence from 0025 A5 stated:** the "previous temp still exists" skip notifies once (A4), where the 0025 overlap skip does not.
- **Hostile-reader pass:** 2 rounds with findings, a third with none. Round 1: the CLI command rule had no observable (now "not blank" plus the create rules); the creator name after a schedule rename was ambiguous (now the name at the run); Run now on a schedule switched off for a missing parent had no rule (now `failed`, edge case); 0025/FR-007 could be read to count a new-temp run in a schedule window (A6 now says FR-004 rules). Round 2: the last sentence of MODIFIED 0025/FR-010 was not in EARS form (folded into the requirement). Round 3: no new finding.
- **Text rules:** no em dash, no zero-width characters, no vendor names. "Office" is kept where it is the product's own term, as in every living spec.
