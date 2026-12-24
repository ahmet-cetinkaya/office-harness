# Requirements checklist: 0107

Checked on 2026-12-24 against `SPEC.md` (status `draft`, shape `full`).

Content quality:

- [x] No implementation detail: no language, framework, storage, API, or file names. The endings `.md` and `.html` are named because the agent and the person see them.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience. Deviations is empty until the first decision, as the contract says.

Requirement completeness:

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules: each names a count, a time, or a size.
- [x] User experience lists the flow, states, and accessibility, with every state covered by a scenario, an `FR-###`, or an entry of today. No design exists yet, and the spec says so.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] Changes to existing behavior include `PRESERVED` statements (8).
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] At most three `[NEEDS CLARIFICATION]` markers (0).
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [x] The spec meets the Size rule, or Out of scope records the declined split: 13 added requirements, with the split proposed and the reason to keep one spec.

## Notes

- Failing item, one observable behavior per requirement: most entries join several rules, for example FR-009 "SHALL show the list of items in the middle region and the detail of one shown item in the place of the agent region; WHEN the person opens an agent by any route, SHALL show the agent region again". This is the form of the living specs. A finer cut gives more than the 13 entries that the living spec can take before it passes 30 (17 today).
- The 7 MODIFIED entries were copied from the living specs by a script, and only the clauses of 0107 were added. They are 0007/FR-007, 0008/FR-002, 0008/FR-003, 0015/FR-001, 0026/FR-012, 0033/FR-004, and 0074/FR-005.
- 0055/FR-002 needs no change: it already refuses an answer when the report of the item was replaced.
- The office backup needs no change: it carries no Needs you item (table of carried data of 0061), so it cannot restore an item without its document.
- Security topics covered: rendering of untrusted content (FR-005, SC-003), the source of the file (FR-002, SC-002), where the copy lies and who gets it (FR-003), secret values (FR-004, SC-006), floods (edge cases, A3, A4), and the version that the person decides on (FR-011, SC-009).
- Hostile-reader pass: it added the refusal for a `done` report of a temp, the missing copy at the start of the server, the pick of a choice over typed text, and the rule that focus never lands on Accept or Decline by itself.
