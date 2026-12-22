# QA report: first-run setup wizard (0078)

Date: 2026-12-22. Code: `a14e14e`. System: Linux, the debug build of the desktop app and its server, WebKitGTK 2.54.2, a private display, and scratch folders for the home, the configuration, and the office data.

The CLI was a stand-in script, given by its full path with the Custom preset. No real CLI was checked or started.

## Run in the built app: 28 of 28 checks pass

| Step | Result |
| --- | --- |
| A fresh office | The welcome shows with the focus on its heading. Escape three times leaves it open. Tab and Enter start the setup. |
| CLI step | Not found, not signed in, cannot be checked, and signed in each show their text. Next is off, off, on, on. No agent exists after the 4 checks. |
| CEO step, relative folder | Refused with "working folder must be an absolute path"; nothing is made. |
| App closed at the CEO step | The next start shows the CEO step with the name and the folder. |
| App closed after the CEO was made | The next start shows the project step; the office ends with one CEO. |
| Project and team | The project, the team, and its lead are made; both agents stay stopped. |
| Look | Dark and Nord apply at once. |
| Done and end | The step names what was made, the default CEO guide, and the structure setting. Only the CEO starts, with the CEO guide in its briefing. The state is done. |
| Run setup again | The CEO step shows the CEO and has no name field. |
| Window 360 px wide, CEO step | No sideways scroll, no cut text. |
| Skip setup, then a new start | The agents stay, the state is skipped, and no wizard shows. |

## Not run

- The folder picker of the system: the test driver cannot use a system dialog. The paths were typed.
- 200 percent zoom in the built app. The browser tests check all 6 screens at that size and at 360 px.
- The whole setup with the keyboard alone in the built app. A browser test moves through the steps with the keyboard, but it puts the focus on some controls itself.
- A real CLI, signed in and signed out (steps for the owner below).
- macOS and Windows.

## Seen

- The reason of "Found, not signed in" is the sentence of a start (0019/FR-007), so it ends with "then start the agent again", although no agent exists yet at this step. The requirement asks for that reason, so the text stays.

## Steps for the owner

Use an office with no agents, on a machine or an account where that is safe.

1. Start the app. The welcome shows. Choose "Start setup".
2. Keep "Claude Code" and choose "Check". Expected with a signed-in `claude`: "Found and signed in", and "Next" is on.
3. Sign out of `claude` in your own terminal and choose "Check again". Expected: "Found, not signed in" with one line of what `claude` said, and "Next" is off. Sign in again and check again.
4. In the CEO step, choose the folder with the folder button. Expected: the path is in the field.
5. Go through all steps with the keyboard only, and once at 200 percent zoom. Expected: every control has a visible focus mark, and no text is cut.
6. Choose "Open the Office view". Expected: the CEO starts.
