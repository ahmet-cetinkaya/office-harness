# QA report: 0113

Checked on 2026-12-28 on Linux: with the installed Claude Code 2.1.358 and a stand-in model in a closed box without a network, with automated tests, and with browser tests.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | The office started a CEO with `claude`. It asked who it is, then sent a report, a directive, and a card, and one more call in a new session. | Claude Code asked at the first call and offered "Yes, and don't ask again for: office-harnessd agent-call *". After that answer: 0 questions at 3 of 3 further calls and at 1 of 1 call in the new session. |
| SC-002 | With the same rule, the CEO asked to archive an agent. | Claude Code asked nothing. The request waited in Needs you, and the agent was not archived. |
| SC-003 | Another `office-harnessd` stood in a folder that the start file of the shell puts first. One run with bash, one with zsh. | 0 calls reached the other program in 2 of 2 runs. The run with zsh used an earlier build of this change. The part that sets the `PATH` was written anew after it, and only bash was run again. |
| SC-004 | The briefing of a CEO, a team lead, and a member was built for each of the 6 known kinds. | `claude`: 0 variables in 3 of 3 roles. The other 5 kinds: 0 changed characters. |
| FR-002 | The entry of the call folder was removed, led elsewhere, or had another entry beside it; the program was gone; the path of the folder had a `:`, which no `PATH` can hold. | The next start made the folder right. In the last two cases the `PATH` stayed as it was, and the office counts the folder as not made, so the briefing names the variable. |
| FR-004 | The CEO step of the setup in a browser, with `claude` and with another program. | The line and its button are there only for `claude`. All 46 browser tests of the setup pass. |

Tests: `only_claude_with_a_call_folder_calls_the_office_by_its_plain_name` and `a_custom_text_keeps_the_words_of_the_person` in `briefing_facts.tests.rs`; `the_folder_stands_before_the_folders_of_the_person`, `a_changed_folder_is_right_again_before_the_next_session`, `a_program_that_is_gone_leaves_the_path_as_it_is`, and `a_folder_that_no_path_can_hold_is_not_ready` in `call_folder.tests.rs`; `claude_finds_the_helper_of_the_running_server_by_name` in the server tests; and the test of the CEO step in `setup-wizard.spec.ts`.

## Not tried

- macOS and Windows. For Windows only the types were checked.
- The auto mode of Claude Code, and versions other than 2.1.358.

## Known limits

- On Windows the entry of a running server may not be removable. When it is the wrong entry, the call folder may then not be made right, and the briefing names the variable. A second entry beside the right one goes without a change of the right one.
