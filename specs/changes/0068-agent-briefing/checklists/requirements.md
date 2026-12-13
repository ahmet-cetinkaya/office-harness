# Requirements checklist: 0068-agent-briefing

Spec: `specs/changes/0068-agent-briefing/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 15 of 16 items pass; 1 waits for the owner (8 open decisions, OD-1 to OD-8, each with a recommended default that the requirement text uses until the owner decides).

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
- [ ] Every open decision is settled by the owner. OD-1 to OD-8 wait; the spec cannot be approved before they are answered or accepted as recommended.

## Notes

- **Size rule:** 8 ADDED (FR-001 to FR-008), 0 MODIFIED, 0 REMOVED, 8 in all, under the limit of 10. 6 PRESERVED, 8 success criteria. One capability, the new `agent-briefing`.
- **Open decisions instead of markers:** the dispatch asked for OD-n entries with a recommended default, not `[NEEDS CLARIFICATION]` markers. The requirement text states the recommended default and names no OD inline, so it stays testable as written; the Open decisions section lists which requirement each OD would change.
- **Per-CLI behavior:** FR-002 states the rule (three briefing ways by CLI kind); A1 states the expected way for each program and leaves the check of `codex`, `gemini`, and `opencode` to the plan with the real, signed-in program, as 0066 A1 did. Only `claude` was confirmed: the office already passes it a per-session settings file (0024/FR-001), and the CLI takes added instructions at its start.
- **Constraint found in the living specs:** 0024/FR-002 lets the office settings file hold only status hooks. A2 makes the plan raise a MODIFIED 0024/FR-002 if it needs that file for the briefing or for the switch of FR-003; PB-5 keeps 0024 unchanged otherwise.
- **Agent channel today:** the request "who am I" answers only the agent's id. FR-008 extends its answer; no new request type is added, so the closed list of agent requests (0002) keeps its size.
- **Persona:** the agent entity has no persona today. FR-006 (person) and FR-007 (definition agent, under the 0037 rules and the agent switch) add it; the persona is not part of the 0037 definition, so 0037/FR-008 is not modified, and PB-6 keeps it.
- **Cited ids:** 0001/FR-005, FR-021, FR-025, FR-028; 0002/FR-008, FR-009; 0012; 0013; 0015/FR-003, PB-7; 0018 A10; 0020/FR-007; 0024/FR-001 to FR-004; 0026/FR-012; 0031/FR-005; 0037/FR-008, FR-009, FR-010; 0044; 0058/FR-003, FR-004, A5; 0066 A1. Each was found in the living specs or the archived change specs under `specs/`.
- **Text rules:** 0 em dashes (U+2014), 0 en dashes (U+2013), 0 arrows (U+2190 to U+21FF), checked by a character search over both files. No names of people or agents, no ticket keys.
