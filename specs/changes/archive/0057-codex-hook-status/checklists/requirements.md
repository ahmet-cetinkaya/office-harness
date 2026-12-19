# Requirements checklist: 0057 Exact status for Codex sessions

Checked on 2026-12-13 against `SPEC.md` (status `draft`). One hostile-reader round by the writer, then one independent read; all findings were fixed in place (see Independent read).

## Content quality

- [x] No implementation detail. `codex` options, events, and folders appear in the Context facts table (input to the plan) and where a requirement must name what the office may not touch or pass (FR-002, FR-003), as in 0053. The sending program, the event names used, and the minimum version are left to the plan (A2, A7).
- [x] Focused on user value: each story says what the person sees and why.
- [x] Every section of a full spec has content.

## Requirement completeness

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. Partial: every FR uses EARS with `SHALL`, but FR-002, FR-003, and FR-006 each hold several related prohibitions or conditions of one guarantee (no change to the person's setup, when no option is added, how a hook behaves).
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and Given/When/Then scenarios.
- [x] Every `SC-###` is a count, a percentage, or a time an observer can check without the code (SC-001 to SC-013).
- [x] User experience lists the flow, the states (exact working, turn done, permission ask, compacting, late, estimated, and the 0001 states), the reason for no design, and accessibility.
- [x] Edge cases cover empty (no report yet), boundary, concurrent, unauthorized (untrusted hooks, unsafe characters, forged report), and failure inputs (rejected options, unreachable listener, hung check).
- [x] Key entities are listed (status options, option check result, and the 0024 entities).
- [x] PRESERVED statements: 6 (PB-1 to PB-6).
- [x] Assumptions (A1 to A9) and dependencies (0053 and 0052 must ship first) are listed.
- [x] Scope is bounded by Out of scope.

## Readiness

- [x] `[NEEDS CLARIFICATION]` markers: 0. Seven decisions are recorded in Clarifications as decided on the owner's behalf; the owner may overturn each.
- [x] No vague words or placeholders (grep for fast, secure, robust, intuitive, TODO, `???`: none).
- [x] Terminology is consistent: status options, status hook, Codex question, and the 0024 terms are used as the Terms table defines them.
- [x] Size: 7 ADDED + 2 MODIFIED FR entries = 9, within the limit of 10. The MODIFIED 0024/SC-008 and 0053/PB-1 are not FR entries.

## Text rules

- [x] No em dash or en dash (`grep -nP '[\x{2013}\x{2014}]'`: no match).
- [x] No people or team names, no ticket keys; "the owner" for the product owner. Only CLI, OS, and protocol names.
- [x] Qualified ids for other changes, bare ids for this change's entries.

## Cited ids verified

0001/FR-014, FR-020, FR-021, FR-024, FR-025, FR-026, FR-027; 0019/FR-003; 0022 (prompted change); 0024/FR-001 to FR-004, FR-006, FR-007, FR-009 to FR-021, FR-023, FR-024, PB-1 to PB-4, PB-8, A2, A3, A5, A10, SC-008, SC-010; 0053/FR-005, PB-1 (on branch `spec/0053-pi-agent-kind`). 0012, 0018, and 0052 are cited as whole changes.

## Independent read (fixed)

An independent read found 3 high, 10 medium, and 11 low items. All are fixed in `SPEC.md`:

1. High: a command-only hook could put the secret or the prompt on a process command line. Fixed: FR-006 (secret only from the environment, nothing of the payload on any command line); SC-010 samples the hook processes too.
2. High: a `codex` that rejects the options could fail every start, or show a hook review notice. Fixed: FR-005 checks that the version accepts the options without a notice, and falls back for that version after a configuration error; edge row and SC-009.
3. High: SC-007 and US4 needed the office to read the person's `codex` configuration. Fixed: SC-007 covers only what the office knows from its own inputs; SC-008 covers hooks off in the person's configuration with reason `no report yet`; US4 reasons narrowed; PB-3 names the person's configuration.
4. Medium: the positive guarantee of 0024/FR-003 was lost. Fixed in FR-002 (every hook, trust, and state of the person in effect, turned-off status hooks stay off); SC-005 extended.
5. Medium: 0024/FR-024 and 0024/A10 were not mapped for `codex`. Fixed in MODIFIED 0024/FR-021.
6. Medium: 0024/SC-008 and other 0024 entries would contradict the living spec. Fixed: MODIFIED 0024/SC-008, `supersedes` lists 0024 US3 scenario 6, and Context says how the other 0024 entries read.
7. Medium: a hook's result was constrained only for accepted or refused reports. Fixed in FR-006 (no effect in every case); SC-006 extended.
8. Medium: report order with async hooks. Fixed in FR-006 (the CLI waits for each hook).
9. Medium: only the start command was guarded against shell reading. Fixed in FR-003 (each part of a hook is one literal word; no value can add a key, hook, or trust entry); SC-011.
10. Medium: approvals of helper sub-agents got no `asks permission`. Fixed in FR-004 and a Clarification; SC-003 includes helper approvals.
11. Medium: work without a turn started report would show `waiting for input`. Fixed: FR-007 (estimated rules until the next report), US1 scenario 6, SC-013, A1.
12. Medium: no platform scope, ambiguous Windows rule. Fixed: FR-003 wording, SC-001 to SC-003 per platform, A9.
13. Medium: SC-004 was not testable. Fixed: compare with control sessions and check that no file holds text of the options.
14. Low items: FR-001 split (FR-001, FR-005, FR-006); start list now "the agent's own run (0024/A10)"; version check in the agent's environment with a per-version cache; Intent shortened to five sentences; dependency on 0052 stated; edge rows for `--`, Ctrl+C, a decision by the person's hook, a compaction after the turn, the hook manager; SC gaps closed (SC-003 dismissed item, SC-012 compaction and decided approval, SC-008 as modified covers custom commands); US1 scenario 3 states the item; the hook status setting names `codex`; A1 lists the sandbox, environment, and silent-question checks; FR-001 says "those hooks and no other"; FR-003 allows `resume` and `fork`.
15. Not taken: relabel the Clarifications as "default (spec writer)". The dispatch requires "decided on the owner's behalf, owner may overturn"; the owner confirms each at approval.

## Notes

One partial item (packed FRs, see Requirement completeness). Nothing is open: the decisions are recorded in Clarifications, and the owner can change any of them before approval.
