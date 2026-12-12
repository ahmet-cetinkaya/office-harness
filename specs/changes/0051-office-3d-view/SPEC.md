---
status: draft
shape: full
capability: office-scene
supersedes: 0005/FR-008, 0032/FR-004, 0032/A1, 0032/A2
---

# 0051: Office view in isometric and 3D

## Intent

The owner wants to see the office as a place he can look around in: the same building of 0032, drawn as a solid scene that he can see from an isometric angle or turn freely in 3D, with agents he can point at, open, and jump to. The flat building stays. The new styles are a choice in the Office view, not a replacement. This change adds the two styles, their camera, their pointer and keyboard use, and what happens on a computer that cannot draw them. It changes how the building looks and how the user moves in it, not what the user can do with an agent.

## Context

- This change extends the capability `office-scene` ([living spec](../../office-scene/SPEC.md)). It depends on 0031 (the Office view, the navigation region, the selected agent, and the saved last view), on 0032 (the building, the plate, the character, the Needs you signs, the focus card, and the Floors list), on 0033 (window accessibility), and on 0005/FR-008 (keyboard use of the building).
- The owner asked for the 3D scene to be drawn with three.js, with interactions. This is a constraint for the plan, not a requirement. The plan chooses the exact library versions and any wrapper, checks that each is at least 14 days old, and records the choice. This spec states behavior only.
- The user can turn the camera in both new styles, so the characters cannot be pictures made once, as 0032/A1 said. This change replaces assumptions 0032/A1 and 0032/A2 for the Isometric and the 3D style. The Flat style keeps both.
- Where a requirement of 0005 or 0032 names "the building", "a desk", "a floor", "the plate", "the character", "the focus card", or "the Floors list", it holds in every style. The terms below name only what is new.
- 0032/FR-005 (calm motion) holds for the Flat style. FR-007 of this change replaces it for the scene, and restates its limits.
- 0005/PB-3 (every state shows as text, never by color or eyes alone) stays in every style.
- A computer may not be able to draw a 3D scene, or may draw it in software too slowly. The web view of the desktop app can report a working 3D context while it draws in software, so a failed context alone does not detect it. The spec therefore asks for a speed check as well (FR-008). CI web views also draw in software, so tests need a way to set the scene Available or Unavailable without the check (A12).

## Terms

| Term                                                                                                   | Meaning                                                                                                                                                                                                                          |
| ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Building, floor, desk, plate, character, focus card, Floors list, CEO floor, team floor, No team floor | As defined in 0032.                                                                                                                                                                                                              |
| Style                                                                                                  | One of three ways to draw the building in the Office view: Flat, Isometric, or 3D.                                                                                                                                               |
| Flat                                                                                                   | The building of 0032, unchanged.                                                                                                                                                                                                 |
| Isometric                                                                                              | The building seen from above at a fixed angle, with equal scale for near and far parts. The user can zoom, move the view sideways, and turn it in four quarter steps.                                                            |
| 3D                                                                                                     | The building seen with depth, as through a lens. The user can turn it around the building, tilt it between a low and a high angle, zoom, and move the view sideways.                                                             |
| Camera                                                                                                 | The viewpoint of the scene in Isometric and 3D: its place, angle, and zoom.                                                                                                                                                      |
| Default camera                                                                                         | The camera of a style when the user has not moved it. Isometric: first quarter turn, the whole building in view. 3D: front and above, the whole building in view.                                                                |
| Camera controls                                                                                        | A group of buttons: zoom in, zoom out, turn left, turn right, tilt up, tilt down, and reset view. Turn left and turn right turn the camera one quarter step in Isometric and a smaller step in 3D. Tilt buttons show in 3D only. |
| Scene                                                                                                  | The drawn building in Isometric or 3D, with the camera controls.                                                                                                                                                                 |
| Unavailable                                                                                            | The state of a computer where the scene cannot be drawn well enough: no drawing context, a lost context, or a speed check that fails (FR-008).                                                                                   |

## User stories

### US1: Choose a style and find an agent in it (Priority: P1)

The core of the request: a user who sees the Flat building can see the same office as Isometric or 3D and still find an agent and open it. This is the smallest slice that gives value, because every agent fact is already known to the building.

Independent test: with 12 agents in 3 teams, choose Isometric, find an agent by its name, and open it.

1. Given the Office view shows the Flat style, When the user chooses Isometric, Then the view shows the same floors in the same order, with a desk for each agent of the project choice, each plate with the same two lines as in the Flat style.
2. Given the Isometric style shows, When the user chooses 3D, Then the scene changes to the 3D style, the project choice, the search, and the selected agent stay, and keyboard focus stays on the same desk when it had one.
3. Given the user closes and opens the app, When the Office view shows, Then it shows the style the user chose last.
4. Given the pointer is over a character, When the user clicks it, Then the agent opens as in 0031/FR-004; When the user drags instead, Then the camera moves and no agent opens.

### US2: A computer that cannot draw the scene still shows the building (Priority: P1)

Priority reason: without it, a user on a computer with no 3D support, or with a very slow one, sees a blank view. That would break the Office view that works today.

Independent test: force the Unavailable state and choose Isometric.

1. Given the computer cannot draw the scene, When the user chooses Isometric or 3D, Then the Flat building shows in its place with a notice that says the scene is not available and offers a "Try again" button.
2. Given the scene shows and the drawing context is lost, When the loss happens, Then the Flat building shows within 2 seconds with the same notice, and no blank area shows.
3. Given the notice shows and the computer can draw the scene again, When the user presses "Try again", Then the scene shows in the style the user chose.

### US3: Use the scene with the keyboard and a screen reader (Priority: P1)

Priority reason: 0033 and 0005/FR-008 require that every scene action is available from the keyboard. A scene that only a pointer can use would break that rule.

Independent test: with 30 agents and only the keyboard, reach each desk in the Isometric style and open one.

1. Given the scene shows, When the user presses Tab, Then focus enters the building at one tab stop on the selected agent's desk, or else on the first desk in reading order, as in 0005/FR-008.
2. Given a desk has focus, When the user presses the keys of 0005/FR-008, Then focus moves as in the Flat style, and the scene brings the focused desk into view with its plate unobstructed.
3. Given any pointer camera action, When the user wants the same action without a pointer, Then a camera control button does it, and each button has a visible name.
4. Given a screen reader runs, When an agent's status changes, Then it announces the change once, in every style.

### US4: Look around in 3D (Priority: P2)

Priority reason: the Isometric style already gives the whole value of seeing the building solid. The free 3D camera adds depth and freedom for the user who wants to look closer.

Independent test: in the 3D style, turn the camera to the side, zoom in on a floor, and press reset view.

1. Given the 3D style shows, When the user drags with the primary button, Then the camera turns around the building and tilts, within the limits of FR-004.
2. Given the camera is not the default camera, When the user presses reset view, Then the default camera of the style shows.
3. Given the Floors list shows a row, When the user activates the row, Then the camera shows that floor and keyboard focus goes to its first desk in reading order.

### US5: Keep the scene calm and light (Priority: P2)

Priority reason: 0032 asks for calm motion and a light view, and a 3D scene can easily break both: idle drawing that fills the fan of a laptop, or motion that bothers a user.

Independent test: leave the scene without a change for 10 seconds with the system setting "reduce motion" on, and count the frames that it draws.

1. Given "reduce motion" is on, When nothing changes for 10 seconds, Then the scene draws 0 frames.
2. Given "reduce motion" is on, When the user presses a camera button or a Floors list row, Then the camera moves to its target at once, without a movement in between.
3. Given the window is hidden or minimized, When the scene would animate, Then it draws 0 frames.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL show in the header of the Office view, with the project choice and the search, a style control with the three choices Flat, Isometric, and 3D that shows the current style and works with the keyboard; SHALL store the user's choice on this computer so that it survives a restart; SHALL start with Flat while no choice is stored; and, WHEN the user changes the style, SHALL keep the project choice, the search, the selected agent, and the desk that has keyboard focus.
- **FR-002** (US1): WHILE the Office view shows the Isometric or the 3D style, THE SYSTEM SHALL show every floor and every desk that the Flat style shows for the same project choice and search, in the same order and with the same labels; SHALL show on each plate the same two lines as 0032 (name and role word on line 1, the full status word on line 2); SHALL draw each character in the character kind and with the eyes of its status as 0032/FR-001 says; SHALL show the sleep sign, the Needs you signs, and the selected mark as 0032 does; SHALL keep the text of every plate at least 11 CSS px tall on screen, whatever the zoom and whatever the distance of its desk from the camera; and, WHEN plates cover one another, SHALL show on top the plate of the desk that has keyboard focus, else of the desk under the pointer, else of the selected agent's desk, and else of the desk nearest to the camera.
- **FR-003** (US1): WHILE the Isometric style shows, THE SYSTEM SHALL let the user zoom with the pointer wheel or the zoom buttons, move the view sideways by dragging, and turn the view in four quarter steps with the turn buttons; SHALL keep the camera at the angle of the style; SHALL stop the camera at limits that keep at least one floor of the building in view; and SHALL return to the default camera on the reset view button.
- **FR-004** (US4): WHILE the 3D style shows, THE SYSTEM SHALL let the user turn the camera around the building and tilt it by dragging or with the turn and tilt buttons, zoom with the pointer wheel or the zoom buttons, and move the view sideways by dragging with the secondary button or a modifier key; SHALL keep the camera above the ground and at a tilt between a low and a high angle that keep the building readable; SHALL stop the camera at limits that keep at least one floor of the building in view; and SHALL return to the default camera on the reset view button.
- **FR-005** (US1, US3): WHILE the scene shows, THE SYSTEM SHALL show the camera controls as buttons that take keyboard focus in the tab order of the Office view, each with a visible name and an accessible name, so that every camera action of FR-003 and FR-004 can be done without a pointer; and SHALL NOT trap keyboard focus in the scene.
- **FR-006** (US1): WHILE the scene shows, THE SYSTEM SHALL show the focus card of 0032/FR-002 when the pointer is over a character or a desk, and when the desk has keyboard focus; SHALL open the agent when the user clicks a character or a desk without dragging, as 0031/FR-004 says; SHALL select the agent on Space with focus kept on the desk; SHALL NOT open an agent when a pointer press ends a drag; and SHALL do nothing when the user clicks empty space.
- **FR-007** (US5): WHILE the Isometric or the 3D style shows and the user's system does not ask to reduce motion, THE SYSTEM SHALL move only the characters and the sleep sign in place, each desk on its own timing, with no flash and with no element that changes more than 3 times per second while the camera is still; SHALL change the eyes at a status change at once, without a transition; SHALL move the camera to a target in 1 second or less, with no flash; and SHALL stop the animation of every character outside the visible part of the scene; WHERE the user's system asks to reduce motion, THE SYSTEM SHALL draw no idle animation and SHALL move the camera to a target at once; and, in both cases, THE SYSTEM SHALL draw no frame while nothing changes and no animation runs, and SHALL draw no frame while the window is hidden or minimized.
- **FR-008** (US2): IF the scene is Unavailable, THEN THE SYSTEM SHALL show the Flat building in its place within 2 seconds, with a notice that says in plain words that the scene is not available and why (no 3D support, the scene was lost, or the computer draws it too slowly), SHALL keep the user's stored style choice, SHALL offer a "Try again" button, and SHALL announce the notice once to screen readers. WHEN the user chooses Isometric or 3D and the scene has not shown yet in this session, or WHEN the user presses "Try again", THE SYSTEM SHALL keep the Flat building on screen while it draws the current building in the scene for a check of at most 2 seconds, SHALL show the scene when it has drawn at least 30 frames in that time with a median of 50 ms or less for a frame, and SHALL treat the scene as Unavailable otherwise.

### MODIFIED

- **0005/FR-008** (US3): THE SYSTEM SHALL make every scene action available from the keyboard, in every style; SHALL make the building one tab stop that puts keyboard focus on the selected agent's desk, or else on the first desk in reading order; SHALL move focus with Left and Right to the previous and next desk in reading order on the floor, with Up and Down to the desk above or below and from the edge of a floor to the nearest desk of the floor above or below, with Home and End to the first and last desk of the floor, and with Page Up and Page Down to the first desk of the floor above and below; SHALL open the agent on Enter (0031/FR-004) and select it on Space with focus kept on the desk (0031/FR-004); SHALL show a visible focus mark; SHALL expose each floor as a group named by its label; WHILE the Isometric or the 3D style shows, SHALL bring a desk into view with its plate unobstructed WHEN keyboard focus moves to it or WHEN the selected agent changes; and SHALL announce each change of an agent's status once to screen readers, whatever views have a view tab and whatever style the Office view has. (modified by 0032, 0051)
- **0032/FR-004** (US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, each with the floor's label and its number of Needs you items as text; and WHEN the user activates a row, THE SYSTEM SHALL show the Office view, show that floor (scroll to it in the Flat style, and move the camera so that the floor is in view in the Isometric and the 3D style), and put keyboard focus on its first desk in reading order. (modified by 0051)

### PRESERVED

- **PB-1:** The Flat style keeps every behavior of 0005 and 0032: floors, plates, characters, focus card, Floors list, search, project choice, and motion limits, as they are before this change.
- **PB-2:** A desk starts no action of its own in any style: a click or Enter opens the agent, Space selects it, and nothing else happens (0032/PB-1, 0005/PB-1).
- **PB-3:** The scene stores nothing about agents and needs no new data from the server. The only new stored value is the user's style choice on this computer, and no office data leaves the user's machine (0032/PB-4, 0001/FR-005).
- **PB-4:** The Agents view, the Needs you list, the agent region, and the status announcements work as before, with the same status text for the same agent in every view and style (0005/SC-003, 0005/PB-3).
- **PB-5:** The Office view still shows on the first start, and a user who never opens the style control sees the Flat building and nothing else changes for them.

## User experience

**Flow.** The Office view header shows the project switcher, the search, and a new style control with three choices: Flat, Isometric, and 3D. The user chooses a style, and the building below the header draws in that style. In the Isometric and the 3D style, the camera controls show at one edge of the scene as a group of buttons named "Camera". The Floors list in the navigation region works in every style.

**States.**

| State                 | What the user sees                                                                                                                                                                                         | Covered by          |
| --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| Success               | The building in the chosen style, with the camera controls in the two new styles.                                                                                                                          | FR-001, FR-002      |
| Preparing             | The Flat building stays on screen with the text "Preparing the scene" until the scene has drawn its first frame, for at most 2 seconds; then the scene shows or the notice of the Unavailable state shows. | FR-008              |
| Empty                 | The empty office of 0005 in every style: the text that says there is no agent and the New agent button.                                                                                                    | 0005/FR-004, PB-1   |
| No match              | The text "No agent matches the search" and the Clear search button, in every style.                                                                                                                        | 0005/FR-007         |
| Unavailable           | The Flat building, a notice with the reason, and the "Try again" button.                                                                                                                                   | FR-008              |
| Lost and restored     | The same as Unavailable until the user presses "Try again".                                                                                                                                                | FR-008              |
| A desk needs the user | The Needs you signs on the desk and the text in its accessible name and focus card.                                                                                                                        | FR-002, 0032/FR-003 |

**Design.** There is no fixed design yet. The owner chooses the look from mockups. The plan asks for a fixed copy of the design before it builds the visuals, as 0032 did, and a design change after approval is a spec change.

**Accessibility.**

- Each desk is a button with the accessible name of 0032/FR-002 in every style. Each floor is a group named by its label. The drawn scene itself is not read to a screen reader: the desks, the floors, the camera controls, and the Floors list carry the information.
- The camera controls and the style control work with the keyboard and show a visible focus mark.
- The scene never traps keyboard focus (FR-005).
- No fact shows only by color, by the eyes, or by position in the scene (0005/PB-3).
- Plate text keeps a readable size at every zoom (FR-002).

## Key entities

- **Style choice:** Flat, Isometric, or 3D. One per user on this computer. It is stored with the last view of 0031, survives a restart, and is not stored in the office, so each computer keeps its own.
- **Camera:** place, angle, and zoom in the Isometric or the 3D style. It is kept while the user switches to another view and back in the same session, and it starts at the default camera after a restart or after reset view. It is not stored in the office.

## Success criteria

- **SC-001:** With 12 agents in 3 teams, a user who sees the Flat building chooses Isometric, finds a named agent, and opens it with no more than 4 actions after the choice, and the agent's terminal shows.
- **SC-002:** With the same 12 agents, the status words, names, and floor labels that the plates show are equal in the Flat, the Isometric, and the 3D style: 12 of 12 agents, in each of the 3 styles.
- **SC-003:** With the scene set Unavailable (A12), choosing Isometric or 3D shows the Flat building and the notice within 2 seconds in 100 percent of 10 tries, with 0 blank views; and "Try again" shows the scene when the scene can draw again.
- **SC-004:** With the scene set Available (A12), 30 agents, and only the keyboard, a user reaches each of the 30 desks in the Isometric style and in the 3D style with the keys of 0005/FR-008, with the plate unobstructed and inside the visible scene after each move (30 of 30 in each style), opens one agent with Enter, and selects another with Space.
- **SC-005:** In each of the three styles, 20 status changes give exactly 20 announcements in the live region.
- **SC-006:** With the scene set Available (A12) and 100 agents in 10 teams, the Isometric and the 3D style show in under 2 seconds after the user chooses them, on the reference computer of Assumption A8.
- **SC-007:** With 100 agents in 10 teams, during a 10-second camera move, 95 percent of frames take 33 ms or less, in each of the two styles, on the reference computer of Assumption A8.
- **SC-008:** With 30 agents and no change, and with the window visible, the scene draws 0 frames in 10 seconds with "reduce motion" on, and at most 12 frames per second with it off; with the window hidden it draws 0 frames in 10 seconds.
- **SC-009:** With "reduce motion" off, a 60-second scan of the scene with 30 agents in each new style, while the camera is still, finds 0 flashes and 0 elements that change more than 3 times per second, and a camera move to a target finds 0 flashes; with it on, 0 idle animations, and each camera target is reached at once.
- **SC-010:** After the user chooses Isometric and restarts the app, the Office view shows Isometric; after a switch from Isometric to 3D and back, the project choice, the search, and the selected agent are the same, in 5 of 5 tries.

## Edge cases

| Case                                                                           | Kind       | Required behavior                                                                                                               |
| ------------------------------------------------------------------------------ | ---------- | ------------------------------------------------------------------------------------------------------------------------------- |
| The office has no agent.                                                       | Empty      | The empty office of 0005 shows in every style, with the New agent button.                                                       |
| No desk matches the search.                                                    | Empty      | The text "No agent matches the search" and the Clear search button, in every style.                                             |
| 100 or more agents, or one floor with 100 members.                             | Boundary   | The scene shows in under 2 seconds (SC-006) and the camera stays smooth (SC-007); the camera limits keep the building in reach. |
| An agent is added, removed, or changes status while the scene shows.           | Concurrent | The scene shows the change without moving the camera and without a flash (FR-007).                                              |
| The window is resized, or the zoom of the app is 200 percent.                  | Boundary   | The scene fills the area, the camera controls stay reachable, and the plate text keeps its size (FR-002).                       |
| The window is very narrow, as at 360 CSS px.                                   | Boundary   | The camera controls wrap, and no control is cut off.                                                                            |
| The drawing context is lost while the scene shows.                             | Failure    | FR-008: the Flat building and the notice show; the stored style stays.                                                          |
| The first-show speed check fails on a computer that reports a working context. | Failure    | FR-008: the Flat building and the notice show with the reason "draws too slowly".                                               |
| The user drags the camera over a character and ends the drag there.            | Invalid    | No agent opens (FR-006).                                                                                                        |
| The user presses a camera button while a desk has keyboard focus.              | Concurrent | The camera moves; keyboard focus stays on the camera button, and the next desk key press returns to the desk.                   |
| A desk is behind another object at the current camera.                         | Boundary   | The pointer reaches the object in front; keyboard use brings the desk into view with its plate unobstructed (0005/FR-008).      |
| The selected agent changes in the Agents view while the scene is hidden.       | Concurrent | When the Office view shows again, the scene brings the selected agent's desk into view (0005/FR-008).                           |
| The style choice that is stored names a style that this version does not know. | Invalid    | The Flat style shows, and the stored value is replaced at the next choice.                                                      |
| The user's system asks to reduce motion while the scene shows.                 | Concurrent | The idle animation stops and the next camera move is at once (FR-007).                                                          |

## Assumptions

- **A1:** The default style is Flat for every user, new or old, so that nothing changes until the user chooses a style. [NEEDS CLARIFICATION: should Isometric be the default once it ships?]
- **A2:** Both new styles are one drawn scene with two cameras, so that they have the same facts, the same keyboard use, and the same fallback. The Isometric style is the 3D scene with a fixed angle and equal scale. The plan decides how to build it (a drawn scene, or pictures for the Isometric style only); this spec asks for behavior that pictures made once cannot give, because the user turns the camera.
- **A3:** The interactions are: look around, point at a character to see its focus card, click to open, Space to select, jump to a floor from the Floors list, and reset view. No interaction changes data: the user cannot move an agent to another team or floor by dragging, and no camera action changes an agent. [NEEDS CLARIFICATION: which other interactions does the owner expect, for example "go to the next agent that needs me", or following an agent with the camera? The default is none.]
- **A4:** The Flat style stays for good. It is the guaranteed view for a computer that cannot draw the scene, and the style that the other specs describe. Removing it later is a new change.
- **A5:** The camera is not stored across restarts. The style choice is stored on this computer with the last view, because a different computer may draw the scene better or worse.
- **A6:** The turn step is one quarter in Isometric. In 3D it is 15 degrees per press. The tilt limits keep the camera above the ground and below straight down. The 12 frames per second of SC-008 is also a design value. These values are confirmed by hand in the plan, and a change is recorded as a deviation.
- **A7:** The 11 CSS px floor for plate text (FR-002) is the least readable size in the Flat style, and the plate of a far desk keeps it too. The user scans a large building by moving the view, as he scrolls the Flat building.
- **A8:** The reference computer of SC-007 is a laptop made in the last five years with integrated graphics and 8 GB of memory. The QA report names the model that it used. The owner may name another machine.
- **A9:** A speed check of 50 ms per frame (20 frames per second) at first show catches a software-drawn scene. The web view may report a working context for software drawing, so a check of the context alone is not enough. The plan confirms the value on Linux with and without a graphics driver.
- **A10:** The 3D scene needs no network and no data from outside the app, and the art, the models, and the library come with the app (0032/PB-4).
- **A11:** The scene shows a status change of one agent without moving the camera. The camera moves only on a user action (a drag, a button, a Floors list row, a desk key, or a change of the selected agent that the user made).
- **A12:** The plan provides a way for tests to set the scene Available or Unavailable without the speed check of FR-008, because the web views of the test machines draw in software and would fail the 50 ms median. SC-003, SC-004, SC-005, SC-006, and SC-009 run with that setting. SC-007 and the speed check itself run only on the reference computer.
- **A13:** With many desks in the 3D style, plates of far desks can cover one another. This is accepted: FR-002 says which plate stays on top, and the user zooms in, uses the Flat style, or uses the Agents view to read a covered plate. The desk with keyboard focus is always readable.

## Out of scope

- Moving an agent, a team, or a floor by dragging, or any change of data from the scene.
- Characters that walk between desks, paths, or any simulation of the office.
- Editing the building layout, its furniture, or its colors, and any day and night or weather effect.
- A camera that follows an agent, or a tour of the building.
- Sound, virtual reality, and touch gestures (the desktop app has a pointer and a keyboard).
- A second window for the scene, and a scene with more than one project at once.
- Saving a picture or a video of the scene.
- Removing or changing the Flat style (A4).
- Split: proposed Isometric and 3D as two changes; kept as one: they share the facts, the keyboard rules, the camera controls, and the fallback, and the 3D camera is one requirement (FR-004).

## Clarifications

None yet. Two questions are open: A1 (default style) and A3 (interactions beyond the list).

## Deviations

None.
