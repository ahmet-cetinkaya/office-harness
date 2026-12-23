# Requirements checklist: 0103

Checked on 2026-12-23 against `SPEC.md` (status `approved`, shape `full`).

Content quality:

- [x] No implementation detail: no language, framework, storage, or file names. The options and list commands of the programs are named, because the person sees and types them.
- [x] Focused on user value and business need, readable by a non-technical stakeholder.
- [x] Sections that do not apply are removed. Key entities is left out, because the change stores no data.

Requirement completeness:

- [ ] Every `FR-###` uses an EARS pattern with `SHALL` and one observable behavior.
- [x] Every `FR-###` traces to a user story; every story has a priority reason, an independent test, and scenarios.
- [x] Every `SC-###` is a count that an observer can confirm.
- [x] User experience lists the flow, the states with what covers them, and accessibility. No design file exists.
- [x] Edge cases cover empty, invalid, boundary, concurrent, unauthorized, and failure inputs.
- [x] Key entities: none, no data is added.
- [x] Changes to existing behavior include `PRESERVED` statements (8).
- [x] Assumptions (A1 to A17) and the dependency on 0098 are listed.
- [x] Scope is bounded by explicit out-of-scope entries.

Readiness:

- [x] `[NEEDS CLARIFICATION]` markers: 0.
- [x] No vague words and no placeholders without an observable. `<m>`, `<l>`, and `<text>` are defined by the option table and FR-004.
- [x] Terminology is consistent across stories, requirements, and criteria.
- [x] Size: 9 new and 4 changed `FR-###`, three over ten together. Out of scope records the proposed split, why the change is kept as one, and its delivery in two pull requests.

## Notes

- Failing item: FR-001 to FR-009 each hold several `SHALL` clauses on one topic, as the living specs of this repository do. For example FR-008: "SHALL say in the list which one of these it is ... SHALL end a command that takes longer than 10 seconds". Splitting them would go further over the size limit without a new behavior.

## Hostile-reader pass

- "The fields read the command" did not say which of two model options counts. FR-003 shows the last one and says how many there are, and FR-002 leaves one after a pick.
- A chosen level of one program would stop the start of another after a change of preset. 0047/FR-004 now removes both options.
- A list command built from the command text would run any program. FR-007 allows only the fixed list commands and never a program of the working folder.
- "Only when the form needs it" could mean at each opening of a form. FR-006 ties it to opening a list or Refresh.
- A list got with the variables of one agent could show for another. FR-006 and A4 keep lists apart by program and environment.
- Opening a list could run code of a cloned project folder. FR-007 runs each list command in the home folder, and the list says what it leaves out.
- `opencode models` would leave a background service with the variables of one agent. The list command has `--standalone`, and FR-007 ends what is left of its process group. A17 names what can survive.
- "The last option" is wrong for Codex, where `-m` wins over a later `-c model=`, and for Pi, where `--thinking` wins over a level in the name. Terms define the option that counts.
- A chosen model would switch the sign-in check off. 0019/FR-010 no longer counts such an option as an own argument.
- The check could refuse an agent that works through a gateway. 0019/FR-010 checks only own model names, and the reason names the way out.
- A name in a list could carry an option or a quotation mark into the arguments. FR-004 leaves such a name out.
- A model in the flags of the office additions would make the field wrong without a sign. FR-003 says so at the field.
- "Names used before" could mean a new record or a look into the data of the program. FR-004 reads only the stored commands of the office and stores nothing.
- The model option of OpenCode does not exist in the program and would stop its start. FR-009 takes it out of every start and passes it as the inline configuration.
- An inline configuration of the person could be lost without a sign. FR-009 sets only its model, says so at the field, and refuses a start with one that it cannot read.
- A continued OpenCode session would not follow the field (checked with a run, A14). FR-009 says so at the field.
- A new option before a pasted program name would send the program twice. The edge case puts it after that word.
