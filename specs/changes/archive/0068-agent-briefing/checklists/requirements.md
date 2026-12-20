# Requirements checklist: 0068-agent-briefing

Spec: `specs/changes/archive/0068-agent-briefing/SPEC.md` · Status: draft · Shape: full · Date: 2026-12-13 · Result: 16 of 16 items pass. Revised after the spec gate (M1 to M4, L1 to L6); the open decisions are recorded in Clarifications.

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
- [x] Every open decision is settled: the owner decided the CLI's own messaging question; the other seven are decided on the owner's behalf in Clarifications, and the owner may overturn them.
- [x] The spec meets the spec contract's Size rule: 9 ADDED and 1 MODIFIED, 10 in all, within the limit of ten.

## Notes

- **Size rule:** 9 ADDED (FR-001 to FR-009), 1 MODIFIED (0031/FR-005), 0 REMOVED, 10 in all, within the limit of 10. 7 PRESERVED, 9 success criteria. One capability, the new `agent-briefing`.
- **Decisions instead of markers:** 0 `[NEEDS CLARIFICATION]` markers. The eight former open decisions are in Clarifications: the CLI's own messaging is decided by the owner (off in every office session, no per-agent setting); the briefing of commands that are not a known kind is decided on the owner's behalf from the way a comparable office app works; the other six take the recommended defaults on the owner's behalf.
- **Gate findings:** M1 (a removed program named six times) replaced by "a script" or "a program that is not a known kind". M2 Clarifications, FR-002, FR-003, A1, US1 scenarios 4 and 7, SC-001, edge cases, Out of scope. M3 Terms, FR-001, US1 scenario 6, edge case, SC-007. M4 FR-009, FR-005, US4 scenario 4, UX state Shortened, SC-009, A7. L1 FR-008 and A6. L2 Context (0044 ships first). L3 MODIFIED 0031/FR-005 and PB-6 (why 0001 and 0037 keep their text). L4 Terms, Lead. L5 A3. L6 FR-001 (names in visible form).
- **Per-CLI behavior:** FR-002 states the rule (four briefing ways, the first that the known kind takes); A1 states the expected way for each program and leaves the check of `codex`, `gemini`, `opencode`, and `agy` to the plan with the real, signed-in program, as 0066 A1 did. The order of the ways (added instructions, then first prompt, then typed) follows a comparable office app. Only `claude` was confirmed: the office already passes it a per-session settings file (0024/FR-001), and the CLI takes added instructions at its start.
- **Constraint found in the living specs:** 0024/FR-002 lets the office settings file hold only status hooks. A2 makes the plan raise a MODIFIED 0024/FR-002 if it needs that file for the briefing or for the switch of FR-003; PB-5 keeps 0024 unchanged otherwise.
- **Agent channel today:** the request "who am I" answers only the agent's id. FR-008 extends its answer; no new request type is added, so the closed list of agent requests (0002) keeps its size.
- **Persona:** the agent entity has no persona today. FR-006 (person) and FR-007 (definition agent, under the 0037 rules and the agent switch) add it; the persona is an attribute beside the 0037 definition, so 0001/FR-012, 0037/FR-002, and 0037/FR-008 keep their text (PB-6). The Settings and Details tabs of 0031/FR-005 change, so that requirement is MODIFIED.
- **Cited ids:** 0001/FR-005, FR-021, FR-025, FR-028; 0002/FR-008, FR-009; 0012; 0013; 0015/FR-003, PB-7; 0018 A10; 0020/FR-007; 0024/FR-001 to FR-004; 0026/FR-012; 0031/FR-005; 0037/FR-002, FR-008, FR-009, FR-010; 0040/FR-001; 0044; 0066; 0058/FR-003, FR-004, A5; 0066 A1. Each was found in the living specs or the archived change specs under `specs/`.
- **Gate round 2 findings:** M5, change 0069 also restates 0031/FR-005 (the small mascot in the header): A9 names the order (the change that ships second restates 0031/FR-005 on the text of the other and keeps both, "modified by 0068 and 0069"), and the 0031/FR-005 entry points to it. L7: FR-002 says that a first prompt is passed as one argument of the CLI's start, never through a shell.
- **Text rules:** 0 em dashes (U+2014), 0 en dashes (U+2013), 0 arrows (U+2190 to U+21FF), checked by a character search over both files. No names of people or agents, no ticket keys.
