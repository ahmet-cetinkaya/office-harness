# Requirements checklist: 0121

Checked on 2027-01-01 against `SPEC.md` (status `draft`, shape `full`). Evaluated again after one review round: 14 of 16 items pass, as before.

Content quality:

- [x] No implementation detail: no language, framework, storage, or file name.
- [x] Focused on user value, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed.

Requirement completeness:

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior. The pattern holds for all; see Notes.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and scenarios.
- [x] Every `SC-###` is a count or a time that an observer can confirm.
- [x] User experience lists the flow, the states, and accessibility. There is no new screen, so there is no design.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities are listed.
- [x] `PRESERVED`: 7.
- [x] Assumptions are listed (A1 to A10). Every change that this one modifies is shipped.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0.
- [x] No vague words and no placeholders. `<k>` in FR-002 is a format with an observable (SC-004).
- [x] Terminology is consistent across stories, requirements, entities, and criteria.
- [ ] Size: at most ten `FR-###` entries and one capability. See Notes.

## Notes

- **More than one behavior:** FR-002 ("SHALL type an outcome notice ...; SHALL keep at most one waiting notice per agent ...") and FR-003 and FR-004 hold several, and so do the three entries with a full text, as they did before.
- **Size:** 5 new and 10 modified `FR-###` entries, 15 in all. 7 of the 10 change one clause only. The entries of other capabilities change because they repeat the old limit or the old report rule. The split and the reason to keep one change are under Out of scope.
- **Modified entries with one clause:** the spec contract asks for the full text. This spec names the old and the new words instead, as 0110 and 0120 do, because the full texts are long and only a few words change.
- **Living specs:** searched for "10 minutes", "10-minute", and for a withdrawal that is only recorded. The hits that mean 0012/FR-005 are in MODIFIED, and so are the lines that give an agent no way to learn of a withdrawal.

## Hostile-reader pass

Found and fixed in the text:

- **Two clocks.** The limit of 0063/FR-002 and a limit from acceptance could both hold. The first can never end earlier, so it goes away (Context, 0063/FR-002).
- **A notice about a cut-off or a loss had no reader.** These are found at a server start, when agents do not run yet. An `interrupted` agent counts as a reachable sender (Terms, A2).
- **The notice could be lost in a full queue or wake a sleeper.** It is outside the 20 places, and it waits for a sleeper without waking it (FR-002).
- **"Not delivered" would be false** for a text at the input line and for a cut-off text. The line says "not submitted" and what may have arrived (FR-001).
- **The words of an edit by the person** pass no secret replacement (0058/A5). Notice and state show the beginning that the sender sent, and the state says that the text was edited (Terms, SC-010).
- **The state needs a text that 0063 removes.** 0063/FR-001 and 0063/SC-009 get an exception of 24 hours for the beginning only.
- **An end notice shared the one place of its sender** and could replace a waiting `blocked` report of a temp. It replaces nothing now, and it does not count toward the 3 (0015/FR-010, SC-009).
- **An agent would not know the request.** The answer "waits" names it (FR-003).
- **A replaced `info` report** would have told a sender about its own action. It gives no notice; the answer to the newer one says it (0015/FR-010).

## Review round

Findings of a second reader, fixed in the text:

- **A sleeping sender lost its notice.** It now waits until the agent runs again, without a time limit (Terms, FR-002, SC-005).
- **A cut-off found during a resume in bulk** had no reader. An agent whose entries are kept is reachable (Terms, A2).
- **An `info` report could block a `done`.** It no longer counts toward the 3 (0015/FR-010, SC-009).
- **An end notice could be refused for the 10 report places.** Now only a full queue refuses it, and then the person is notified, as today (0015/FR-010, 0020/FR-007).
- **Living lines that contradicted the change** were missing: 0059/PB-9, 0058/SC-006, edge cases of 0058, 0059, and 0063, and key entities of 0063. Each has a clause in MODIFIED.
- **0063/FR-002 had lost two clauses:** a hold or a move in the time of `interrupted`, and the record places. Both are back.
- **SC-007 could not run,** because two team leads have no member in common. It uses a CEO and a team lead.
- **An entry edited before the update** has no stored original, so its notice has no beginning (Terms, edge cases).
- **A daily schedule** has the same length as the limit (A9).
