# Requirements checklist: 0037

- [x] Every FR traces to a user story, and every story has an independent test and Given/When/Then scenarios.
- [x] Every FR is in EARS form with an observable; every SC has a number an observer can check.
- [x] At most ten FRs (10 ADDED; MODIFIED 0001/FR-011 and 0002/FR-008); one capability (agent-definition), so no split is needed.
- [x] PRESERVED statements name behavior that must keep working (PB-1 to PB-5).
- [x] Every user-experience state (loading, default, locked, saving, saved, refused, failed, changed elsewhere) has an FR, a scenario, or an edge case.
- [x] Edge cases cover empty, boundary, invalid, concurrent, unauthorized, and failure inputs.
- [x] Authorization: agents edit only under FR-008 (CEO or team lead, own subtree, switch on, no hold, rate limit), with a record and a notification; every other agent request is refused and recorded.
- [x] No technology choices, no vendor names, no em dash or zero-width characters.
- [x] No open [NEEDS CLARIFICATION] marker. Three owner choices were not answered on 2026-12-11; the recommended defaults are recorded as A1 to A3 and in Clarifications.
- [x] Owner approval: 2026-12-11 (explicit "Onaylıyorum"), status approved.
- [x] Independent read (2026-12-11): 2 blocking and 8 should-fix findings folded in (effective folder per 0010/FR-002, full create rules, deleted agent and start race, lock of unsaved values, per-field saves, refusal of a pick that cannot continue, MODIFIED 0001/FR-011, agent identity refusal, case rule, A8 wording).
- [x] Owner reply 2026-12-11: A3 changed to CEO/team lead edits under a setting (FR-008, FR-010, US4, MODIFIED 0002/FR-008).
