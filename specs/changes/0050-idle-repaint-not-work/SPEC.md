---
status: approved
shape: small
capability: server-and-terminal
supersedes:
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
---

# 0050: Idle repaint is not work

## Intent

An agent that sits idle at its prompt keeps changing between `working` and `waiting for input` while the person types nothing. Its CLI draws the same screen again, for example when the terminal gains or loses focus, when the pointer moves over it, or when its size changes, and every such byte counts as output today. This change counts only output that changes what the screen shows, and asks for a short run of such changes before an idle agent shows `working` again, so that one stray redraw cannot change the status.

## Requirements

### MODIFIED

- **0001/FR-014** (US1): THE SYSTEM SHALL show every agent of the office with its name and its status as text, where the status is one of `starting`, `working`, `waiting for input`, `exited`, `failed`, `stopped`, `interrupted`, or `asleep`; for an estimated or late session, `waiting for input` means that the CLI runs and produced no visible output during the quiet period (0050/FR-001); for an exact session it means that no turn runs and no compaction runs, or that a permission ask is open (0024/FR-011, 0024/FR-013); and `asleep` means that the office ended the CLI after an idle time and keeps its last session for a wake (0018/FR-003). (modified by 0018, 0024, 0050)
- **0024/FR-014** (US3): IF, in an exact session, a turn is open or a compaction runs, no permission ask is open, and the terminal has produced no visible output (0050/FR-001) for the quiet period, THEN THE SYSTEM SHALL treat the session as late: it SHALL follow the estimated rules, so that the status is `waiting for input` with the event of an estimated session, until the next accepted report makes the session exact again. (modified by 0050)
- **0008/SC-005:** An agent that produces visible output (0050/FR-001) at least once per quiet period, rings no bell, and does not exit never gets an item. (modified by 0050)
- **0022/A10:** The work bound is the quiet period plus 10 seconds. A single redraw of a hint line no longer shows `working` (0050/FR-002), but a short run of visible output does, and the status then stays `working` until one quiet period passes with no visible output, so such a run shows `working` for about one quiet period. A fixed 10 seconds would make every such run count as work once the person sets a quiet period of 10 seconds or more. 10 more seconds keep these runs inside the bound and still end the wait for real work within seconds. A CLI that prints by itself without a break for longer than the bound while it waits, such as a long animation, gives 1 new item and 1 notification at its return. (modified by 0050)

### ADDED

- **0050/FR-001**: THE SYSTEM SHALL count terminal output as visible output only WHEN it changes the text or the look of a cell on the agent's screen, and output that leaves every cell as it was (terminal mode, cursor, and title sequences, or a redraw of the same content) SHALL NOT end or restart the quiet period.
- **0050/FR-002**: WHILE an estimated or late session shows `waiting for input`, THE SYSTEM SHALL change it to `working` only WHEN visible output arrives at least 3 times, each at least 100 milliseconds after the one before it, all within 1 second, or WHEN visible output arrives after the person typed into the terminal since the quiet period; visible output that does neither SHALL NOT change the status. Focus and pointer reports, and the answers to the CLI's queries for device attributes, a mode, or a colour, that the terminal sends on its own are not typing.

### PRESERVED

- **0050/PB-1:** A CLI that works and draws a moving indicator or new text shows `working` within 1 second of the start of that output, and `waiting for input` one quiet period after its last visible output, as before.
- **0050/PB-2:** An exact session follows its reports as before (0024/FR-011); output and the quiet period still do not decide its status, and a silent open turn still turns it late (0024/FR-014).
- **0050/PB-3:** The first output of a new session changes `starting` to `working` as before, whatever it draws.
- **0050/PB-4:** Every byte the CLI writes still reaches the attached terminals, the screen, and the recent output unchanged; only the status decision changes.

## Success criteria

- **0050/SC-001:** A recorded byte stream of a real idle `claude` at its prompt, replayed with focus changes, pointer moves, and a size change every 5 seconds for 2 minutes, causes 0 changes from `waiting for input` to `working`.
- **0050/SC-002:** Output that changes the screen every 100 milliseconds after a quiet period shows `working` within 1 second in 10 of 10 tries.
- **0050/SC-003:** One visible change after a quiet period, with no more output, leaves the status `waiting for input` in 10 of 10 tries.
- **0050/SC-004:** A line that the person types after a quiet period, answered by the CLI with one short burst, shows `working` in 10 of 10 tries.

## Edge cases

- A size change redraws the whole screen with the same content: no visible output (FR-001).
- A size change after which the CLI lays its screen out anew is one visible output, which alone does not change the status (FR-002).
- A status line or hint that changes once, or about once per second, while the agent is idle: no status change (FR-002).
- A burst that changes the screen many times within 100 milliseconds counts as one visible output for FR-002.
- A CLI that prints one line and then works silently stays `waiting for input`; its next run of visible output shows `working` (FR-002).
- The person types a line and the CLI answers with one short burst: the answer shows `working` (FR-002).

## Assumptions

- **A1:** The run of 3 visible outputs, 100 milliseconds apart, within 1 second fits the moving indicators of the supported CLIs, which redraw several times per second while they work. These numbers are defaults that the plan may tighten, not loosen past PB-1.
- **A2:** The idle time of 0018 and the temp idle limit of 0020 count from the last visible output before the quiet period began, or from the visible output that ended the quiet period (FR-002). Visible output that does not end the quiet period does not move them, because a redraw of the same screen or one stray change is not activity.

## Out of scope

- The status of an exact session (0024), the quiet period length, and the statuses themselves.
- A redraw that keeps an agent `working` forever because it changes the screen at least once per quiet period, such as a clock in a status line.

## Clarifications

- Q: Does visible output right after the person typed end the quiet period at once, or does it also need a run? → A: At once: a typed line answered by one short burst shows `working` (FR-002, SC-004). FR-002 was extended with this case after the first approval. Owner decision, 2026-12-12.
- Q: From which output do the idle time and the temp idle limit count? → A: From the visible output that ended the last quiet period, or the last visible output before it began, not from every single visible change (A2). Owner decision, 2026-12-12.
- Q: Which other rules that speak of output change their meaning? → A: 0024/FR-014 and 0008/SC-005 now mean visible output, and the rationale of 0022/A10 changes with FR-002; they are listed as MODIFIED. Decided in review, 2026-12-12.
