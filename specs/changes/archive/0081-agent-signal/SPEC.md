---
status: shipped
shape: full
capability: office-scene
supersedes:
approved_by: spec pull request #332 merged to main
approved_at: 2026-12-18
---

# 0081: A light signal between agents in the Office view

## Intent

Agents work together through directives, reports, and calls, but the Office view shows none of it: the person sees each agent on its own desk and learns of the traffic between them only by opening an agent's details. This change makes the traffic visible. When one agent sends something to another agent, a calm pulse of light travels from the sender's desk to the receiver's desk along a thin line, like light in a fiber cable, and fades. It must not tire the eye: it is slow, soft, never flashing, limited in number during a burst, absent when the person's system asks to reduce motion, and absent whenever the scene cannot show it.

## Context

- The scene is the one drawing of the Office view (0051, 0070, 0072): floors with desks, a mascot and a plate on each desk, one fixed view that the person scrolls. Its motion rules today let only the characters and the sleep sign move, in place (0032/FR-005), and ask for no moving element at all when the system asks to reduce motion (0005/FR-009). A signal is a new moving element, so this change modifies those entries.
- The office already sends every action record entry to every user client as it is made, in the `action.recorded` message of the client protocol (0001, `contracts/client-protocol.md`). An entry holds the actor, the target agent, the kind of action, the result, and the time, as that message carries them. The agents' own actions toward other agents are in it, each recorded under the change that owns it: a directive (0002/FR-011), a report to the parent agent (0015/FR-009), the create, start, stop, and definition change of 0001/FR-011, and the new task and continue that 0001 records as shipped, that an agent makes on an agent of its subtree. The signal needs no new data from the server (0051/PB-3).
- The scene draws no frame while nothing changes and no animation runs (0051/FR-007), draws nothing while the window is hidden, and runs no animation on floors outside the visible area (0032/FR-005). A signal is an animation under these rules.
- While the scene is Unavailable, the Office view shows an error and no floor, desk, or building (0051/FR-005), and during the Preparing state it shows the Preparing text (0070/FR-005); so there is no desk to start from.
- The person has no desk, and the office and its schedules have none. A signal needs a sender desk and a receiver desk.
- The requirements describe behavior only. The plan decides how to draw it.

## Terms

| Term                                   | Meaning                                                                                                                                                                                                                                   |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scene, desk, plate, floor, Unavailable | As defined in 0005, 0032, and 0051.                                                                                                                                                                                                       |
| Action record entry                    | As the `action.recorded` message of the client protocol (0001) carries it, with the kinds that Context names.                                                                                                                             |
| Signal event                           | An action record entry with an agent as actor, another agent as target, a result of success, and one of the kinds in FR-001.                                                                                                              |
| Signal                                 | The light effect that shows one signal event: a thin line between the two desks and a short bright pulse that travels along it from the sender's desk to the receiver's desk. It is an effect of light on the scene, not an object of it. |
| Sender, receiver                       | The agent that is the actor of a signal event, and the agent that is its target.                                                                                                                                                          |
| Reduce motion                          | The setting of the user's system that asks for less motion (0005/FR-009).                                                                                                                                                                 |

## User stories

### US1: The person sees traffic between agents (Priority: P1)

When an agent sends something to another agent, a signal travels from the sender's desk to the receiver's desk.

**Why this priority:** it is the owner's request in one slice: the traffic between agents is visible, in the direction it goes.

**Independent test:** with 3 floors and 12 agents showing, a lead sends a directive to one of its members on another floor. A thin line shows between the two desks, a soft pulse of light travels along it from the lead's desk to the member's desk in about a second, and the line fades. Nothing else in the scene moves or changes.

**Scenarios:**

1. Given the scene shows and two agents show with desks, When the office records an accepted directive from one to the other, Then a signal travels from the sender's desk to the receiver's desk.
2. Given a member that sends a report to its team lead, When the office records it, Then a signal travels from the member's desk up to the lead's desk.
3. Given a CEO that starts a team lead, When the office records the start, Then a signal travels from the CEO's desk to the lead's desk.
4. Given a request that the office refused, a read that writes no entry, an action of the person, or an action of a schedule or of the office, When the office records it, Then no signal shows.
5. Given the sender and the receiver are on one floor, or on two floors, When the signal runs, Then it follows the thin line between their desks and ends on the receiver's desk with a soft glow.

### US2: The signals stay calm under load (Priority: P2)

A burst of messages gives a few soft signals, never a storm.

**Why this priority:** a CEO that sends 40 directives would otherwise fill the view with light and make the building hard to read.

**Independent test:** a CEO with 40 members sends a directive to each within 5 seconds. At most 6 signals show at once, at most 3 start in any second, none blinks, and the building stays readable. The scene stays responsive.

**Scenarios:**

1. Given 5 signal events between the same sender and receiver within 2 seconds, When the signals would start, Then one signal shows.
2. Given more signal events than the limits allow, When they arrive, Then the signals that the limits do not allow do not show, and the ones that show are never delayed beyond the time that FR-004 allows.
3. Given the person scrolls while signals run, When the view moves, Then the scroll stays smooth.

### US3: Nothing moves where it must not (Priority: P2)

The signal respects reduced motion and the places where it cannot show.

**Why this priority:** a person who asked for less motion, a scene that cannot be drawn, and an agent with no desk on show must not get a signal or a surprise.

**Independent test:** the person turns on "reduce motion" in the system, and 20 agent messages happen: no signal shows and nothing moves. The person turns it off: the next message shows a signal.

**Scenarios:**

1. Given reduce motion is on, When the office records a signal event, Then no signal shows, and a signal that runs when the person turns reduce motion on ends within 200 milliseconds.
2. Given the sender or the receiver has no desk that shows (it is archived or deleted, or the project choice or the search hides it), When the office records a signal event, Then no signal shows.
3. Given the scene is Unavailable, or shows the Preparing text, or the window is hidden or minimized, When the office records a signal event, Then no signal shows and none shows later for that event.
4. Given a signal whose line lies in part outside the visible part of the building, When it runs, Then only the part inside the visible part shows; a signal whose line is wholly outside it does not run.
5. Given a signal runs, When the person points at or clicks the desk under its line, or moves with the keyboard, Then the desk behaves as without the signal and nothing is announced.

## Requirements

### ADDED

- **FR-001** (US1): WHILE the scene shows and the system does not ask to reduce motion, WHEN the office records a signal event, which is an action record entry of success with an agent as actor and another agent as target, of the kind directive, report, create, start, stop, new task, continue, or definition change, and the desk of the sender and the desk of the receiver both show when the entry arrives or within the 1 second that FR-004 allows, THE SYSTEM SHALL show one signal from the desk of the sender to the desk of the receiver; and SHALL show no signal for a refused or failed entry, for an entry that has the person, a schedule, or the office as actor, for an entry with no target agent, for an entry whose actor and target are one agent, or for a read that writes no entry.
- **FR-002** (US1): THE SYSTEM SHALL draw a signal as a thin line between the two desks, visible only while the signal runs, with a short bright pulse that travels along it from the sender's desk to the receiver's desk and ends in a soft glow on the receiver's desk, in the accent color of the current theme (0071), above the floors and the furniture and below the plates and the focus card, so that no plate or focus card is covered and no text is made harder to read.
- **FR-003** (US1): THE SYSTEM SHALL run each signal for at least 0.8 seconds and at most 2.4 seconds from its start to its end, the longer for the longer line, and SHALL raise and lower the brightness of a signal smoothly, each rise and each fall over at least 300 milliseconds, with no flash and no step; except that a signal that ends early because reduce motion turns on, or because its sender or receiver stops showing, fades out within 200 milliseconds with no flash, and a signal that ends because the window hides or the scene is lost ends with the drawing and draws no fade.
- **FR-004** (US2): THE SYSTEM SHALL join the signal events of one sender and one receiver (the direction counts: A to B is not B to A) that fall within 2 seconds after the first event of the group into one signal, the later events of the group adding no signal and using no start slot, and open a new group at the first event after that time; SHALL show at most 6 signals at once; SHALL start at most 3 signals in any second, at least 350 milliseconds apart; and SHALL show no signal for a signal event that would have to wait more than 1 second to start, and no signal later for it, so that a signal never shows more than 1 second after its event.
- **FR-005** (US3): WHERE the system asks to reduce motion, THE SYSTEM SHALL show no signal and no line, and WHEN the setting turns on while a signal runs, THE SYSTEM SHALL end that signal within 200 milliseconds (FR-003), and WHEN it turns off, THE SYSTEM SHALL show the signals of the signal events that come after it.
- **FR-006** (US3): THE SYSTEM SHALL show no signal, and none later, for a signal event that comes while the scene is Unavailable, shows the Preparing text, or does not show, while the window is hidden or minimized, or while the sender or the receiver has no desk that shows; SHALL decide at the start of a signal whether any part of its line lies in the visible part of the building: a signal whose whole line is outside it at its start does not run, is not retried when the person scrolls, and uses no start slot of FR-004, and a signal that runs draws only the part of its line that is inside the visible part as the person scrolls; and SHALL show no signal for an entry that was recorded before the Office view showed.
- **FR-007** (US2): THE SYSTEM SHALL draw a frame for the signals only while at least one runs, at most 30 frames in a second, and none while none runs, and SHALL keep the scroll budget of 0051/SC-008 and the memory budget of 0051/SC-010 with 6 signals running and the idle budget of 0051/SC-009 while none runs; the open-time budget of 0051/SC-007 is not changed, because no signal runs at open (FR-006).
- **FR-008** (US3): THE SYSTEM SHALL keep each signal out of the keyboard order, out of the announcements to screen readers, and out of the pointer's way (a pointer move or click on a desk under a line reaches the desk), and SHALL make the brightest point of a signal at least 3 to 1 against the floor behind it for every palette of 0071 in the light theme and in the dark theme, taking the accent of the palette and, where that accent gives less than 3 to 1, lightening or darkening it within its hue until it does.
- **FR-009** (US1): THE SYSTEM SHALL play no sound for a signal, SHALL store nothing about a signal, and SHALL take a signal only from the action record entries that the office already sends to every user client in the `action.recorded` message (0001 client protocol).

### MODIFIED

Text taken from the living spec [Office scene](../../../living/office-scene/SPEC.md) as it stands on main (2026-12-18) and checked word for word against it. The entries below only add the signal.

- **0032/FR-005** (US4): WHILE the user's system does not ask to reduce motion, THE SYSTEM SHALL move only the characters, the sleep sign, and the signals of 0081, the characters and the sleep sign in place, each desk on its own timing, with no flash and with no element, a signal excepted, that changes more than 3 times per second; SHALL change the eyes at a status change at once, without a transition; and SHALL stop every animation while the window is hidden and on floors outside the visible area. (modified by 0081)
- **0005/FR-009** (US4): WHERE the user's system asks to reduce motion, THE SYSTEM SHALL show the building with no moving or flashing element, no signal of 0081, each character with the eyes of its status, and the sleep sign still. (modified by 0032 and 0081)
- **0032/SC-006:** With "reduce motion" off, a 60-second scan of the building with 30 agents finds 0 flashes, 0 elements other than signals of 0081 that change more than 3 times per second, and no floor on which all desks blink at the same moment; while the window is hidden, and on floors outside the visible area, 0 animations run. (modified by 0081)

### PRESERVED

- **PB-1:** A desk, a plate, and a focus card behave as before: hover, click, Enter, Space, the agent menu, and the keyboard moves give the same results with and without a signal (0051/PB-2, 0075).
- **PB-2:** The status of each agent, its eyes, its plate, and its announcements stay as they are: 20 status changes give 20 announcements, and a signal gives none (0051/SC-005, 0005/SC-003).
- **PB-3:** The scene stores nothing about agents and needs no new data from the server (0051/PB-3); the office adds no request, event, or setting for signals.
- **PB-4:** The scene draws no frame while nothing changes and no animation runs, and none while the window is hidden (0051/FR-007); the idle budget of 0051/SC-009 and the open-time, scroll, and memory budgets of 0051/SC-007, 0051/SC-008, and 0051/SC-010 hold.
- **PB-5:** The action record, the Needs you list, the notifications, and the agents' details are not changed by a signal, and a signal does not replace any of them.

## User experience

- **Flow:** nothing for the person to do. A line appears between two desks, a soft pulse of light runs along it from the sender to the receiver, the receiver's desk glows for a moment, and the line fades. The person can keep working in the Office view: scrolling, hovering, clicking, and the keyboard keep working.
- **States:**
  - Signal running: a thin line and a pulse, below the plates (FR-002, FR-003; US1).
  - Burst: at most 6 at once, spaced, the rest not shown (FR-004; US2).
  - Reduce motion on: no signal and no line (FR-005; US3 scenario 1).
  - No desk on show, scene Unavailable, Preparing, window hidden: no signal (FR-006; US3 scenarios 2 and 3).
  - Partly outside the visible part: only the visible part shows (FR-006; US3 scenario 4).
  - Loading and error: none of its own; the states of the scene apply.
- **Accessibility:** a signal is decoration only. It is not in the focus order, is not announced, does not capture the pointer, never flashes, and shows no meaning that is not available elsewhere: the same actions show in the details of the agents (0001/FR-011). With reduce motion on, nothing moves (FR-005). Contrast: FR-008.
- **No design link:** the look is fixed by the limits of FR-002 to FR-004 and FR-008. The plan adds a fixed design if it needs one.

## Key entities

| Entity | Represents                                         | Key attributes                                                 | Identity and relationships                                                                        |
| ------ | -------------------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Signal | The light effect of one signal event on the scene. | sender, receiver, start time, end time, line between two desks | Made from one action record entry; lives for at most 2.4 seconds; stored nowhere; never replayed. |

## Success criteria

- **SC-001:** With 3 floors and 12 agents showing and the scene Available, 20 signal events between 20 different pairs, spaced 1 second apart, give 20 signals, each starting on the desk of its sender and ending on the desk of its receiver (20 of 20); 10 refused requests, 10 reads that write no entry, and 10 actions of the person, a schedule, or the office give 0 signals.
- **SC-002:** Each of the 20 signals of SC-001 runs at least 0.8 seconds and at most 2.4 seconds (20 of 20), and the one with the longest line runs longer than the one with the shortest line (1 of 1).
- **SC-003:** With 40 signal events from one sender to 40 receivers within 5 seconds, a count every 100 milliseconds finds at most 6 signals at once (0 counts above 6), no 1-second window with more than 3 starts (0 windows), and 0 signals that start more than 1 second after their event; 5 events between one pair within 2 seconds give 1 signal (1 of 1); events of one pair at 0, 1.5, and 3 seconds give 2 signals (1 of 1); an event from B to A within the group window of A to B gives its own signal (1 of 1).
- **SC-004:** In a 60-second scan with 30 agents and bursts of signal events, the scene shows 0 flashes, 0 steps in brightness, and each signal that runs to its end rises and falls in brightness over at least 300 milliseconds (every such signal of the scan); 0032/SC-006 passes as modified.
- **SC-005:** With "reduce motion" on, 20 signal events give 0 signals and 0 moving elements (20 of 20); turning it on while a signal runs ends that signal within 200 milliseconds (1 of 1); turning it off, the next signal event shows a signal (1 of 1).
- **SC-006:** For 10 signal events whose sender or receiver is archived, deleted, or hidden by the project choice or the search, 0 signals show; with the scene Unavailable and with the Preparing text, 20 signal events give 0 signals and 0 frames drawn for them; with the window hidden for 10 seconds and 20 signal events, 0 frames are drawn, and no signal shows when the window shows again.
- **SC-007:** With 30 agents, no change, and no signal, the scene draws 0 frames in 10 seconds with "reduce motion" on and at most 12 frames per second with it off (0051/SC-009); while signals run, it draws at most 30 frames per second; with 100 agents in 10 teams and 6 signals running, 95 percent of frames in a scroll of 10 seconds take 17 ms or less (0051/SC-008), and the processes of the app use at most 2 MB more memory than without signals and stay inside 0051/SC-010 (1 of 1), on the reference computer of 0051/A8.
- **SC-008:** The brightest point of a signal is at least 3 to 1 against the floor behind it for each of the 14 palettes of 0071 in the light theme and in the dark theme (28 of 28), and its hue is within 10 degrees of the accent of the palette (28 of 28).
- **SC-009:** While 20 signals run, 0 announcements are made, 0 tab stops are added, 5 of 5 clicks on a desk under a line open that agent as without a signal, and 5 of 5 plates under a line stay uncovered and readable.
- **SC-010:** 20 signals play 0 sounds, and a reload of the app after them shows 0 stored signals.

## Edge cases

| Case                                                                                             | Kind         | Required behavior                                                                                                                                      |
| ------------------------------------------------------------------------------------------------ | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| The office has no agent, or only one.                                                            | Empty        | No signal (FR-001).                                                                                                                                    |
| The sender and the receiver are one agent.                                                       | Invalid      | No signal (FR-001).                                                                                                                                    |
| A directive that waits in the queue and is typed later.                                          | Boundary     | The signal shows when the office records the entry, not when the text is typed (FR-001).                                                               |
| A directive that the office refuses (not a descendant, not running, hold, limit).                | Unauthorized | No signal (FR-001).                                                                                                                                    |
| 100 signal events at once.                                                                       | Boundary     | At most 6 signals at once, at most 3 starts in a second, the rest not shown, no signal later than 1 second after its event (FR-004).                   |
| Two signals cross, or end on one desk.                                                           | Boundary     | Both show; the lines cross without effect on each other (FR-004).                                                                                      |
| The line runs between two floors, or across the floor that stays in view.                        | Boundary     | It runs between the desks across the scene, and only the part inside the visible part of the building shows (FR-006).                                  |
| The person scrolls while a signal runs, or scrolls a line into view after its start was refused. | Concurrent   | A running signal stays on its desks and shows only inside the visible part; a signal not started because its line was outside is not retried (FR-006). |
| The window is hidden while a signal runs.                                                        | Boundary     | The signal ends with the drawing and draws no fade; none shows when the window shows again (FR-003, FR-006).                                           |
| The system turns reduce motion on or off while signals run.                                      | Concurrent   | The signals end within 200 milliseconds, or the next ones show (FR-003, FR-005).                                                                       |
| The accent color or the theme changes while a signal runs.                                       | Concurrent   | The signal shows in the new color from the next frame (FR-002, FR-008).                                                                                |
| The sender or the receiver is archived or deleted while the signal runs.                         | Concurrent   | The signal ends within 200 milliseconds (FR-003, FR-006).                                                                                              |
| The scene is lost while a signal runs (the error shows).                                         | Failure      | The signals end with the scene and draw no fade (FR-003, FR-006).                                                                                      |
| The entry stream is interrupted and resumes.                                                     | Failure      | Entries that arrive after the resume show as new events, and entries that were missed show no signal (FR-006).                                         |
| A created or started agent whose desk shows only after its entry arrives.                        | Boundary     | The signal shows when the desk shows within 1 second after the entry; later, or never, no signal shows (FR-001, FR-004, A1).                           |
| The app connects and loads the entries that the office kept.                                     | Boundary     | The stored entries show no signal; only entries recorded while the view shows do (FR-006).                                                             |

## Assumptions

- **A1:** The action record entries that the office sends to the app hold the actor, the target agent, the kind, the result, and the time, and arrive as they are made (the `action.recorded` message of the client protocol, 0001). The plan checks that each kind of FR-001 reaches the app with its actor and its target, and that the desk of a created or started agent shows by the time its entry arrives or within the 1 second that FR-004 allows; a kind or a timing that does not hold is a gap that the plan reports, and this change adds no event for it.
- **A2:** A signal for a report goes to the parent agent of the sender; a report for the person has no receiver desk and shows no signal (FR-001).
- **A3:** The line between the two desks is the straight line in the scene between their points; it may cross walls and floors, because it is light and not an object. A route along the sides of the building is not part of this change.
- **A4:** A signal in the scene is not a solid object of 0051/FR-008; it is an effect of light, as the glow of a window is, and it adds no object to the scene and no model or image file.
- **A5:** The numbers of FR-003 and FR-004 (0.8 to 2.4 seconds, 6 at once, 3 starts in a second, 350 milliseconds apart, 1 second of waiting, 2 seconds of joining) are limits that keep the effect calm; the plan chooses the exact look inside them. A longer line runs longer, up to the limit.
- **A6:** With reduce motion on, the signal does not show at all, not as a still line, because 0005/FR-009 asks for no moving or flashing element and a line that appears and goes would be a change that the setting asks to avoid. The agents' details still show every action.
- **A7:** The person's own messages, answers, and typing have no desk to start from and show no signal; showing the person as a source is not part of this change.

## Out of scope

- A setting that turns signals off, or sets their strength. The owner may ask for one; reduce motion is the only switch.
- A still or text alternative with reduce motion on.
- Sound, a count or badge of messages, a history of signals, and a click on a signal.
- Signals for status changes, terminal output, schedules, the office, or the person.
- Signals in the Organization view, the Agents view, or any view other than the Office view.
- A route of the line along the building, a curve, or a line that stays visible after the signal.
- A new request, event, or stored value of the server.
- Split: no split proposed. The 9 ADDED requirements are one capability (the signal) and fit one plan; the 3 MODIFIED entries restate existing text and only add the signal.

## Clarifications

### Session 2026-12-18

- Q: Which events count? Answer: the accepted action record entries of an agent toward another agent: directive, report to the parent agent, create, start, stop, new task, continue, and definition change. The person's actions, schedule and office actions, refusals, and reads show nothing (FR-001, A2, A7). Decided on the owner's behalf, owner may overturn.
- Q: What shows when the scene is Unavailable? Answer: nothing. The Office view then shows an error and no desk, so there is nothing to start from, and a 2D fallback would add a drawing path that the owner removed with the Flat style (0070, 0072) (FR-006).
- Q: What shows with reduce motion on? Answer: nothing, not a still line (FR-005, A6). Decided on the owner's behalf, owner may overturn.
- Q: How are bursts handled? Answer: joined per pair within 2 seconds, at most 6 at once, at most 3 starts in a second, and never more than 1 second late; a signal that would be later is dropped, so the effect never lags behind the work (FR-004). Decided on the owner's behalf, owner may overturn.
- Q: What about archived, hidden, or off-screen agents? Answer: no desk that shows means no signal; a line partly outside the visible part shows only its visible part; one wholly outside does not run (FR-006).

## Deviations

- **A1, the kind continue:** no `continue` entry has an agent as actor today, because an agent cannot ask for a continue (the office lets it call start, stop, new task, directive, report, create, and a definition change; a directive that wakes an agent records `wake`). Reported as the gap that A1 names; no event added. The app still accepts the kind. Decision: keep FR-001 as written (orchestrator, 2026-12-18).
- **SC-007, reference computer:** the frame counts are proven in the browser tests; the scroll and memory budgets on the reference computer of 0051/A8 were not measured. Decision: report as an open check, not a pass.
