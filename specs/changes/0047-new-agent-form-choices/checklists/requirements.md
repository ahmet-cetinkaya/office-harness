# Requirements checklist: 0047-new-agent-form-choices

Spec: [SPEC.md](../SPEC.md) (status: draft, shape: full). Checked on 2026-12-12. Passes run: defaults before questions, success-criteria rules, hostile-reader pass. Rounds: 1.

## Content quality

- [x] No implementation detail: no language, framework, storage, API, or file names. The program names of FR-001 are product facts the person sees.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed, not left as "N/A," except User experience.

## Requirement completeness

- [x] Every `FR-###` uses an EARS pattern (FR-006 rewritten from WHERE to WHEN after the advisor read) with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and at least one scenario.
- [x] Every `SC-###` meets the success-criteria rules.
- [x] User experience lists the flow, states, and accessibility, with every state covered by a scenario or `FR-###`.
- [x] Edge cases cover empty, invalid, boundary, concurrent, and failure inputs. Unauthorized: not applicable, the form shows only after the window is authorized (0003/PB-5).
- [x] omitted: Key entities. The change stores no new data; the command stays one text.
- [x] Changes to existing behavior include `PRESERVED` statements (at least two). PB-1 to PB-4.
- [x] Assumptions and dependencies are listed; no silent guess remains in the requirement text.
- [x] Scope is bounded by explicit out-of-scope entries.

## Readiness

- [x] At most three `[NEEDS CLARIFICATION]` markers; none inside an approved spec. Count: 0.
- [x] No vague words and no placeholders without an observable.
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [ ] The spec meets the Size rule: 12 `FR-###` entries and 1 MODIFIED, above the limit of 10. Split declined (Out of scope): the owner asked for one spec for the three changes of one form.

## Notes

- Root cause of "Git worktree isolation not seen" (A4): the reported office had no project, and its only agent's working folder was the parent folder of several repositories, not a repository. The server answered "outside a repository" correctly, and the form showed nothing and said nothing. The fix is FR-011 (place), FR-012 (the note), and FR-007 to FR-009 (a project can be added from the form).
- Hostile-reader findings folded in: a pasted full command (FR-003), a stored command with a path (FR-006, edge case), Escape inside the list (FR-010), cancel of the new project form (FR-009), a lookup that fails (edge case).
- Advisor read (round 2): 8 findings folded in: FR-006 EARS form and empty-command rule, which folder decides Git worktree isolation (FR-012 note text, US3 scenario 1, SC-006, edge row), FR-007 search rule, FR-003 wording, FR-004 from Custom (scenario 6), 0010/FR-001 and A5 for the hierarchy form, FR-009 concurrent create and focus after cancel, `--model m1` in place of a model name.
