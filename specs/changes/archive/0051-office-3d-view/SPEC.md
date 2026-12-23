---
status: shipped
shape: full
capability: office-scene
supersedes: 0032/FR-001 and 0032/SC-007 (Isometric style only), 0005/FR-003 (Isometric style only)
approved_by: ahmet-cetinkaya (owner answers of 2026-12-12 set the direction; approval confirmed on his behalf after an independent review)
approved_at: 2026-12-12
---

# 0051: Office view in an isometric style

## Intent

The owner wants the Office view to show the building as a solid place: the same building of 0032, drawn as rooms with depth, seen from the front and above at one fixed angle. This isometric look becomes the default. The user scrolls down through the building, points at an agent to read about it, clicks to open it, and goes with one action to the next agent that needs him. There are no camera moves. The flat building stays as a choice and as the view for a computer that cannot draw the new style. The new style must be light: it must not slow the app or keep the computer busy while nothing changes.

## Context

- This change extends the capability `office-scene`; its requirements are now in the living spec of `office-isometric` ([living spec](../../../living/office-isometric/SPEC.md)). It depends on 0031 (the Office view, the navigation region, the selected agent, and the saved last view), on 0032 (the building, the plate, the character, the Needs you signs, the focus card, the Floors list, and calm motion), on 0033 (window accessibility), on 0005/FR-008 (keyboard use of the building), and on 0008 (the order of Needs you and the jump shortcut).
- The view is fixed. The user does not turn, tilt, zoom, or move a camera, so the view of 0032/A1 and 0032/A2 holds in both styles: the building is a fixed picture seen from the front and above. 0032/A1 also says that the characters are images made once; that sentence describes the Flat building, and the plan chooses for the Isometric style (A2). No behavior of this change needs a view that changes with depth. The depth is in the look only: floors, walls, desks, and characters drawn as solid objects. Where two drawn objects cover one another, the front one takes the pointer, and a fixed view gives that order once.
- The owner asked for the scene to be drawn with three.js. This is a constraint for the plan, not a requirement. The plan compares it with a lighter way to draw a fixed view, recommends one with measurements, and the owner decides when the plan recommends against three.js. This spec states behavior only.
- Where a requirement of 0005 or 0032 names "the building", "a desk", "a floor", "the plate", "the character", "the focus card", "the Floors list", or "motion", it holds in both styles. This includes 0005/FR-008 (keys), 0005/FR-009 and 0032/FR-005 (motion), and 0032/FR-004 (the Floors list scrolls to a floor). The terms below name only what is new.
- 0005/PB-3 (every state shows as text, never by color or eyes alone) stays in both styles.
- A computer may not be able to draw the new style, or may draw it too slowly. The web view of the desktop app can report a working 3D context while it draws in software, so a failed start alone does not detect a slow scene. The spec therefore asks for a speed check as well (FR-006). CI web views also draw in software, so tests need a way to set the scene Available or Unavailable without the check (A12).

## Terms

| Term                                                                                                   | Meaning                                                                                                                                                                                                                                                                             |
| ------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Building, floor, desk, plate, character, focus card, Floors list, CEO floor, team floor, No team floor | As defined in 0032.                                                                                                                                                                                                                                                                 |
| Style                                                                                                  | One of two ways to draw the building in the Office view: Isometric or Flat.                                                                                                                                                                                                         |
| Isometric                                                                                              | The building drawn as solid rooms: each floor a room with a floor, a back wall, and its desks, seen from the front and above at one fixed angle, without perspective, so that near and far parts have the same scale. The owner calls this view isometric. It is the default style. |
| Flat                                                                                                   | The building of 0032, unchanged.                                                                                                                                                                                                                                                    |
| Scene                                                                                                  | The drawn building in the Isometric style.                                                                                                                                                                                                                                          |
| Unavailable                                                                                            | The state of a computer where the scene cannot be drawn well enough: it cannot start, it was lost while it showed, or it failed the speed check of FR-006.                                                                                                                          |
| Next waiting                                                                                           | The action that moves keyboard focus to the desk of the next agent that has a Needs you item, in the order of Needs you (0008/FR-003).                                                                                                                                              |

## User stories

### US1: See the building in the Isometric style and find an agent (Priority: P1)

The core of the request: the Office view shows the building in the Isometric style, and the user scrolls through it, reads an agent's card, and opens the agent, as he does in the Flat building today.

Independent test: with 12 agents in 3 teams and no stored style, start the app, find an agent by its name in the Isometric style, and open it.

1. Given no style is stored on this computer, When the Office view shows, Then it shows the Isometric style.
2. Given the Isometric style shows, When the user scrolls down, Then the floors show from top to bottom in the order of the Flat style, with a desk for each agent of the project choice, each plate with the same two lines as in the Flat style.
3. Given the pointer is over a character or a desk, When the pointer rests there, Then the focus card of that agent shows; When the user clicks, Then the agent opens as in 0031/FR-004.
4. Given the user chooses Flat, When the Flat building shows, Then the project choice, the search, the selected agent, and the desk that has keyboard focus stay; and after a restart the Office view shows the style the user chose last.

### US2: Go to the next agent that needs me (Priority: P1)

Priority reason: the owner asked for it. In a building with many floors, an agent that needs the user can be far outside the visible part, and the Needs you signs alone do not bring him there.

Independent test: with 5 Needs you items on 3 floors, 2 of them outside the visible part, use Next waiting 6 times.

1. Given Needs you has items for desks that show, When the user presses the Next waiting button, Then keyboard focus goes to the desk of the agent at the top of Needs you, the desk comes into view with its plate unobstructed, and its focus card shows.
2. Given Next waiting has reached a desk, When the user presses the Next waiting button again or the key N on that desk, Then focus goes to the desk of the next agent in the order of Needs you, and after the last one to the first.
3. Given no desk that shows has a Needs you item, When the user presses the Next waiting button, Then the view and the keyboard focus stay, and the app says that no agent needs the user.
4. Given focus is on a desk that Next waiting reached, When the user presses Enter, Then the agent opens and its item leaves Needs you (0008/FR-004); Next waiting itself opens no agent and removes no item.

### US3: A computer that cannot draw the scene still shows the building (Priority: P1)

Priority reason: the Isometric style is the default. Without a fallback, a user on a computer with no 3D support, or with a very slow one, would see a blank Office view at the first start.

Independent test: force the Unavailable state and start the app with no stored style.

1. Given the computer cannot draw the scene, When the Office view shows the Isometric style, Then the Flat building shows in its place with a notice that says the scene is not available and offers a "Try again" button.
2. Given the scene shows and it is lost, When the loss happens, Then the Flat building shows within 2 seconds with the same notice, and no blank area shows.
3. Given the notice shows and the computer can draw the scene again, When the user presses "Try again", Then the scene shows.
4. Given the notice shows, When the user chooses Flat, Then the notice goes away and stays away after a restart.

### US4: Use the scene with the keyboard and a screen reader (Priority: P1)

Priority reason: 0033 and 0005/FR-008 require that every scene action is available from the keyboard. A scene that only a pointer can use would break that rule.

Independent test: with 30 agents and only the keyboard, reach each desk in the Isometric style, open one, and use Next waiting.

1. Given the scene shows, When the user presses Tab, Then focus enters the building at one tab stop on the selected agent's desk, or else on the first desk in reading order, as in 0005/FR-008.
2. Given a desk has focus, When the user presses the keys of 0005/FR-008, Then focus moves as in the Flat style, and the desk comes into view with its plate unobstructed.
3. Given a screen reader runs, When an agent's status changes, Then it announces the change once, in both styles.

### US5: Keep the scene light and calm (Priority: P2)

Priority reason: the owner asked for a highly optimized and light view. A drawn scene can easily keep a laptop busy while nothing changes, or stutter while the user scrolls.

Independent test: leave the scene with 30 agents and no change for 10 seconds with the system setting "reduce motion" on, and count the frames that it draws; then scroll a building of 100 agents from top to bottom and measure the frame times.

1. Given "reduce motion" is on, When nothing changes for 10 seconds, Then the scene draws 0 frames.
2. Given the window is hidden or minimized, When the scene would animate, Then it draws 0 frames.
3. Given 100 agents in 10 teams, When the user scrolls the building, Then it moves smoothly, within the limits of SC-008.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL show in the header of the Office view, with the project choice and the search, a style control with the two choices Isometric and Flat that shows the current style and works with the keyboard; SHALL store the user's choice on this computer so that it survives a restart; SHALL show the Isometric style while no choice is stored, for a new user and for a user from before this change; and, WHEN the user changes the style, SHALL keep the project choice, the search, the selected agent, and the desk that has keyboard focus.
- **FR-002** (US1): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show every floor and every desk that the Flat style shows for the same project choice and search, in the same order and with the same labels; SHALL show on each plate the same two lines as 0032 (name and role word on line 1, the full status word on line 2) with text at least 11 CSS px tall on screen; SHALL draw each character in the character kind and with the eyes of its status as 0032/FR-001 says, and the sleep sign, the Needs you signs, and the selected mark as 0032 does; SHALL keep one fixed view that the user scrolls up and down as he scrolls the Flat building, with no turn, tilt, or zoom of the view and no scroll to the side WHILE the middle region is 360 CSS px wide or wider; SHALL give a pointer hover or click to the desk whose character, desk, or plate is in front at that point; and, WHEN plates cover one another, SHALL show on top the plate of the desk that has keyboard focus, else of the desk under the pointer, else of the selected agent's desk, and else of the front desk.
- **FR-003** (US2): THE SYSTEM SHALL show in the header of the Office view, in both styles, a Next waiting button with a visible name and an accessible name, and SHALL accept the key N while a desk has keyboard focus for the same action; WHEN the user uses Next waiting, THE SYSTEM SHALL take the desk that has keyboard focus, or else the desk that had it last in the building, and SHALL move keyboard focus to the desk of the agent that comes after that desk's agent in the order of Needs you (0008/FR-003), or to the desk of the first agent in that order when that desk's agent has no item or no desk had focus, counting only desks that show and starting again at the first after the last; SHALL show that desk's focus card; and SHALL NOT open or select the agent or remove its item; and IF no desk that shows has a Needs you item, THEN THE SYSTEM SHALL keep the view and the keyboard focus and SHALL say, as visible text and once to screen readers, that no agent needs the user, or, WHILE Needs you has items that the project choice or the search hides, that no agent in the current project choice or search needs the user.
- **FR-004** (US2, US4): WHEN keyboard focus moves to a desk, in either style and by any route (the keys of 0005/FR-008, Next waiting, or a Floors list row), THE SYSTEM SHALL bring the desk into view with its plate unobstructed, not covered by the CEO floor that stays in view (0005/FR-003) and not covered by another plate.
- **FR-005** (US3): IF the scene is Unavailable, THEN THE SYSTEM SHALL show the Flat building in its place within 2 seconds, with a notice that says in plain words that the scene is not available and why (it cannot start on this computer, it was lost, or the computer draws it too slowly), SHALL keep the user's stored style choice, SHALL offer a "Try again" button, and SHALL announce the notice once to screen readers.
- **FR-006** (US3): WHEN the Isometric style is to show for the first time on this computer or for the first time after an update of the app, or WHEN the user presses "Try again", THE SYSTEM SHALL keep the Flat building on screen while it draws the current building in the scene for a check of at most 2 seconds; SHALL show the scene when it has drawn at least 30 frames in that time with a median of 50 ms or less for a frame, and SHALL treat the scene as Unavailable otherwise; and SHALL store the result on this computer and use it until the next check.
- **FR-007** (US5): WHILE the Isometric style shows, THE SYSTEM SHALL draw no frame while nothing changes and no animation runs, SHALL draw no frame while the window is hidden or minimized, and SHALL keep the motion limits of 0032/FR-005 and 0005/FR-009.

### PRESERVED

- **PB-1:** The Flat style keeps every behavior of 0005 and 0032: floors, plates, characters, focus card, Floors list, search, project choice, keys, and motion limits, as they are before this change, plus Next waiting (FR-003) and bring into view (FR-004).
- **PB-2:** A desk starts no action of its own in either style: a click or Enter opens the agent, Space selects it, and nothing else happens (0032/PB-1, 0005/PB-1). Next waiting moves keyboard focus only.
- **PB-3:** The scene stores nothing about agents and needs no new data from the server. The only new stored values are the user's style choice and the result of the speed check, both on this computer, and no office data leaves the user's machine (0032/PB-4, 0001/FR-005).
- **PB-4:** The Agents view, the Needs you list, the jump shortcut (0008/FR-007), the agent region, and the status announcements work as before, with the same status text for the same agent in every view and style (0005/SC-003, 0005/PB-3).
- **PB-5:** The Office view still shows on the first start (0005/FR-001), now in the Isometric style.

## User experience

**Flow.** The Office view header shows the project switcher, the search, the style control with the choices Isometric and Flat, and the Next waiting button. The building below the header shows in the chosen style. The user scrolls it up and down, points at a desk to read its focus card, clicks a desk to open the agent, and presses Next waiting to go to the next agent that needs him. The Floors list in the navigation region works in both styles.

**States.**

| State                 | What the user sees                                                                                                                                                                      | Covered by          |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| Success               | The building in the chosen style.                                                                                                                                                       | FR-001, FR-002      |
| Preparing             | The Flat building stays on screen with the text "Preparing the scene" during the speed check, for at most 2 seconds; then the scene shows or the notice of the Unavailable state shows. | FR-006              |
| Empty                 | The empty office of 0005 in both styles: the text that says there is no agent and the New agent button.                                                                                 | 0005/FR-004, PB-1   |
| No match              | The text "No agent matches the search" and the Clear search button, in both styles.                                                                                                     | 0005/FR-007         |
| Unavailable           | The Flat building, a notice with the reason, and the "Try again" button.                                                                                                                | FR-005              |
| Lost and restored     | The same as Unavailable until the user presses "Try again".                                                                                                                             | FR-005, FR-006      |
| A desk needs the user | The Needs you signs on the desk and the text in its accessible name and focus card.                                                                                                     | FR-002, 0032/FR-003 |
| Nothing waits         | After a press of Next waiting, the text that no agent needs the user; the view and the focus stay.                                                                                      | FR-003              |

**Design.** There is no fixed design yet. The owner chooses the look from mockups. The plan asks for a fixed copy of the design before it builds the visuals, as 0032 did, and a design change after approval is a spec change.

**Accessibility.**

- Each desk is a button with the accessible name of 0032/FR-002 in both styles. Each floor is a group named by its label. The drawn scene itself is not read to a screen reader: the desks, the floors, the Next waiting button, and the Floors list carry the information.
- The style control and the Next waiting button work with the keyboard and show a visible focus mark.
- The key N of Next waiting works only while a desk has keyboard focus, so it does not take a letter from the search or from a terminal.
- No fact shows only by color, by the eyes, or by position in the scene (0005/PB-3).
- Plate text keeps a readable size at the app zoom of 0033 (FR-002).

## Key entities

- **Style choice:** Isometric or Flat. One per desktop app on the machine. It is stored in the last view, which is kept in the office settings, as 0031 keeps it, and it survives a restart.
- **Speed check result:** Available or Unavailable, with the app version of the check. One per desktop app on the machine. It is stored in the last view, with the style choice.

## Success criteria

- **SC-001:** With 12 agents in 3 teams and no stored style, the Office view shows the Isometric style, and a user finds a named agent's desk and opens its terminal in under 10 seconds.
- **SC-002:** With the same 12 agents, the status words, names, and floor labels that the plates show are equal in the Flat and the Isometric style: 12 of 12 agents, in each style.
- **SC-003:** With the scene set Unavailable (A12), the Office view in the Isometric style shows the Flat building and the notice within 2 seconds in 100 percent of 10 tries, with 0 blank views; "Try again" shows the scene when the scene can draw again; and after the user chooses Flat, the notice shows 0 times in 5 restarts.
- **SC-004:** With the scene set Available (A12), 30 agents, and only the keyboard, a user reaches each of the 30 desks in the Isometric style with the keys of 0005/FR-008, with the plate unobstructed and inside the visible part after each move (30 of 30), opens one agent with Enter, and selects another with Space.
- **SC-005:** In each of the two styles, 20 status changes give exactly 20 announcements in the live region.
- **SC-006:** With 5 Needs you items on 3 floors, 2 of them outside the visible part, 5 uses of Next waiting put keyboard focus on the 5 desks in the order of Needs you, each inside the visible part with its plate unobstructed and its focus card shown, and the 6th use returns to the first, in both styles; the 6 uses open 0 agents and remove 0 items; with 0 items, a use keeps the view and the focus and gives exactly 1 announcement that no agent needs the user.
- **SC-007:** With the scene set Available (A12) and 100 agents in 10 teams, the Isometric style shows in under 2 seconds after the Office view opens, on the reference computer of Assumption A8.
- **SC-008:** With 100 agents in 10 teams, during a scroll of the building from top to bottom in 10 seconds, 95 percent of frames take 17 ms or less, on the reference computer of Assumption A8.
- **SC-009:** With 30 agents and no change, and with the window visible, the scene draws 0 frames in 10 seconds with "reduce motion" on, and at most 12 frames per second with it off; with the window hidden it draws 0 frames in 10 seconds; and 0032/SC-006 and 0005/SC-007 pass in the Isometric style.
- **SC-010:** With 100 agents in 10 teams, the processes of the desktop app, its web view included, use at most 50 MB more memory with the Isometric style shown than with the Flat style shown, measured after 60 seconds on the reference computer of Assumption A8, and the Isometric style adds at most 1 MB to the size of the installed app.
- **SC-011:** After the user chooses Flat and restarts the app, the Office view shows Flat; after a switch from Isometric to Flat and back, the project choice, the search, the selected agent, and the focused desk are the same, in 5 of 5 tries.

## Edge cases

| Case                                                                            | Kind       | Required behavior                                                                                                                                                                      |
| ------------------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The office has no agent.                                                        | Empty      | The empty office of 0005 shows, with the New agent button. The style control and Next waiting do not show, as the project choice and the search do not, until the office has an agent. |
| No desk matches the search.                                                     | Empty      | The text "No agent matches the search" and the Clear search button, in both styles.                                                                                                    |
| 100 or more agents, or one floor with 100 members.                              | Boundary   | The scene shows in under 2 seconds (SC-007) and scrolls smoothly (SC-008); the members wrap into more rows, with no scroll to the side (FR-002).                                       |
| An agent is added, removed, or changes status while the scene shows.            | Concurrent | The scene shows the change without a scroll and without a flash (0032/FR-005).                                                                                                         |
| The item of the focused desk leaves Needs you, then the user uses Next waiting. | Concurrent | Focus goes to the first agent in the order of Needs you (FR-003).                                                                                                                      |
| Needs you has items, but the search hides every desk that has one.              | Boundary   | Next waiting keeps the view and focus and says that no agent in the current project choice or search needs the user (FR-003).                                                          |
| Needs you has one item, and its desk has focus.                                 | Boundary   | Next waiting keeps focus on that desk; it is both the next and the first.                                                                                                              |
| The window is resized, or the zoom of the app is 200 percent.                   | Boundary   | The scene fills the area, the header controls stay reachable, and the plate text keeps its size (FR-002).                                                                              |
| The window is very narrow, as at 360 CSS px.                                    | Boundary   | The header controls wrap, no control is cut off, and the building has no scroll to the side.                                                                                           |
| The scene is lost while it shows.                                               | Failure    | FR-005: the Flat building and the notice show; the stored style stays.                                                                                                                 |
| The speed check fails on a computer that reports a working start.               | Failure    | FR-005: the Flat building and the notice show with the reason "draws too slowly", at each start, until "Try again" passes or the user chooses Flat.                                    |
| A desk is partly behind another object in the drawing.                          | Boundary   | The pointer reaches the object in front; keyboard use brings the desk into view with its plate unobstructed (FR-004).                                                                  |
| The style choice that is stored names a style that this version does not know.  | Invalid    | The Isometric style shows, and the stored value is replaced at the next choice.                                                                                                        |
| The user's system asks to reduce motion while the scene shows.                  | Concurrent | The idle animation stops (0005/FR-009).                                                                                                                                                |

## Assumptions

- **A1:** The default style is Isometric for every user without a stored choice, new or old (owner, 2026-12-12).
- **A2:** The view is fixed, from the front and above, as 0032/A1 and 0032/A2 say. The plan chooses how to draw it: a scene drawn live with a fixed camera, or pictures made once. The owner named three.js; the plan compares it with a lighter way and recommends one with measurements, and the owner decides when the plan recommends against three.js.
- **A3:** The interactions are: scroll through the building, the focus card on hover and focus, click or Enter to open, Space to select, the keys of 0005/FR-008, the Floors list, and Next waiting. There is no camera move of any kind, and no camera follows an agent, because the agents stay at their desks (owner, 2026-12-12). No interaction changes data.
- **A4:** The Flat style stays for good. It is the guaranteed view for a computer that cannot draw the scene, and the style that the other specs describe. Removing it later is a new change.
- **A5:** The style choice is stored on this computer with the last view, because a different computer may draw the scene better or worse.
- **A6:** The 12 frames per second of SC-009, the 17 ms frame time of SC-008, and the 50 MB and 1 MB budgets of SC-010 are design values for "highly optimized and light" (owner, 2026-12-12). The plan measures them, and a change is recorded as a deviation.
- **A7:** The 11 CSS px floor for plate text (FR-002) is the least readable size in the Flat style. The fixed view has one scale, so every plate keeps it.
- **A8:** The reference computer of SC-007, SC-008, and SC-010 is a laptop made in the last five years with integrated graphics and 8 GB of memory (owner, 2026-12-12). The QA report names the model that it used.
- **A9:** A speed check of 50 ms per frame (20 frames per second) catches a scene drawn in software. The web view may report a working start for software drawing, so a check of the start alone is not enough. The plan confirms the value on Linux with and without a graphics driver. The result is stored so that the check does not delay every start; an update of the app or "Try again" checks again. If the computer later draws the scene more slowly without a loss, for example after a change of its graphics driver, the scene can stutter with no notice until the next check. This is accepted: the user can choose Flat, and the next update of the app checks again.
- **A10:** The scene needs no network and no data from outside the app, and the art and the code come with the app (0032/PB-4).
- **A11:** The key N is free inside the building: 0005/FR-008 uses arrows, Home, End, Page Up, Page Down, Enter, and Space, and an app shortcut (0036) cannot be a letter alone: it needs Ctrl, Alt, or Cmd, or it is an F-key.
- **A12:** The plan provides a way for tests to set the scene Available or Unavailable without the speed check of FR-006, because the web views of the test machines draw in software and would fail the 50 ms median. SC-003, SC-004, SC-005, SC-006, SC-007, and SC-009 run with that setting. SC-008, SC-010, and the speed check itself run only on the reference computer.
- **A13:** Plates of desks in rows behind can be covered by the row in front. This is accepted: FR-002 says which plate stays on top, and keyboard focus always shows its desk's plate unobstructed (FR-004).
- **A14:** Next waiting follows the order of Needs you (0008/FR-003), not the order of the floors, so that it reaches the most urgent item first, as the jump shortcut does. It moves focus but does not open, so that the user sees the desk and its card before he acts; the jump shortcut still opens the top agent at once (0008/FR-007).

## Out of scope

- Any camera move: turning, tilting, zooming, or moving the view to the side (owner, 2026-12-12).
- A 3D style with perspective and a free camera. The first draft of this change had one; the owner dropped it.
- A camera that follows an agent, or a tour of the building.
- Moving an agent, a team, or a floor by dragging, or any change of data from the scene.
- Characters that walk between desks, paths, or any simulation of the office.
- Editing the building layout, its furniture, or its colors, and any day and night or weather effect.
- Sound, virtual reality, and touch gestures (the desktop app has a pointer and a keyboard).
- A second window for the scene, and a scene with more than one project at once.
- Saving a picture or a video of the scene.
- Removing or changing the Flat style (A4).

## Amendment 1: solid objects and the agents' own mascots

The owner asked for this on 2026-12-12, after he saw the first build of the Isometric style: "Objects in the scene and the mascots must also be 3D; right now it feels like a 2D canvas. Offices are seen straight from the front and from above at an angle. Each mascot must be the agent's own mascot as known on the internet. For custom, create a general mascot." This section was approved on 2026-12-12 (OD-7 of the plan). The sections above stay as approved; where they differ from this section, this section applies.

### Terms (MODIFIED and ADDED)

| Term            | Meaning                                                                                                                                                                                                                                                                                                                                        |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Isometric       | MODIFIED. The building drawn as solid rooms with solid objects: each floor a room with a floor, a back wall, two side walls, its furniture, and its mascots, seen straight from the front and from above at one fixed angle, so that the tops and the fronts of objects show, each floor in perspective (Deviations). It is the default style. |
| Solid object    | ADDED. An object of the scene with a volume: it shows its top, its front, and the sides that face the viewer, and one fixed light gives each of those faces its own shade. A flat picture, or a picture that turns to face the viewer, is not a solid object.                                                                                  |
| Mascot          | ADDED. The character of a desk in the Isometric style: a solid figure. Its kind follows the program of the agent's command, as the character kind of 0032/FR-001 does.                                                                                                                                                                         |
| Kind mascot     | ADDED. The solid form of the 0032 character of a kind: the same body, color, and feature, made with volume. It is original art of office-harness.                                                                                                                                                                                              |
| Provider mascot | ADDED. The provider's own public mascot or character, made by office-harness itself in its likeness, for a kind whose provider has one.                                                                                                                                                                                                        |
| General mascot  | ADDED. The kind mascot of the 0032 general character, the mascot of office-harness for every other program.                                                                                                                                                                                                                                    |

### Requirements

#### MODIFIED

- **FR-002** (US1): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show every floor and every desk that the Flat style shows for the same project choice and search, in the same order and with the same labels; SHALL show on each plate the same two lines as 0032 (name and role word on line 1, the full status word on line 2) with text at least 11 CSS px tall on screen; SHALL draw each character as its mascot (FR-009) with the eyes that the table "Eyes by status" of 0032 gives for its status, and the sleep sign, the Needs you signs, and the selected mark as 0032 does; SHALL keep one fixed view, straight from the front and from above at one angle so that the tops and the fronts of objects show, which the user scrolls up and down as he scrolls the Flat building, with no turn, tilt, or zoom of the view and no scroll to the side WHILE the middle region is 360 CSS px wide or wider; SHALL give a pointer hover or click to the desk whose mascot, desk, or plate is in front at that point; and, WHEN plates cover one another, SHALL show on top the plate of the desk that has keyboard focus, else of the desk under the pointer, else of the selected agent's desk, and else of the front desk.
- **0032/FR-001, in the Isometric style only:** the rule that the art uses no logo, mascot, or brand color of a CLI vendor holds for the Flat style. In the Isometric style, FR-009 and A15 decide which mascot shows and whether a brand color shows. The Flat style does not change (PB-1).
- **0032/SC-007, in the Isometric style only:** it holds for the Flat style; in the Isometric style, SC-012 replaces it.

#### ADDED

- **FR-008** (US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw every object of the scene (the floors, the walls, the windows, the desks, the chairs, the laptops, the shelves and their books, the plants, the picture, and the mascots) as a solid object, lit by one fixed light so that its top, its front, and its sides show in different shades; and SHALL draw no object as a flat picture or as a picture that turns to face the viewer, except the sleep sign of 0032, the eyes of a mascot on a thin panel on its face, and the marks painted on a solid object.
- **FR-009** (US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw each agent's character as the mascot of its kind: the provider mascot of the kind WHERE A15 allows it, else the kind mascot of the kind, and the general mascot for every other program; SHALL make each mascot itself, in code or in a model file of its own, and SHALL ship no image or model file taken from a provider; SHALL use no logo, wordmark, or icon of a provider on a mascot, and the brand color of a provider only WHERE A15 allows that provider's mascot; SHALL show on each mascot the eyes of the agent's status, the sleep sign, and the faded look as 0032 does; and IF the model of a mascot cannot be made, THEN THE SYSTEM SHALL draw the kind mascot of its kind, or else the general mascot, and leave the plate unchanged.

### Success criteria

- **SC-007 to SC-010:** they apply unchanged to the solid scene of this amendment.
- **SC-012 (ADDED):** With 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command, the Isometric style shows 5 different mascots, each the one that FR-009 and A15 give its kind (5 of 5); every face of an object that shows has the shade of its direction, and a still of one floor at 1440 by 900 CSS px shows tops, fronts, and sides in 3 different shades; a review of the scene finds 0 objects drawn as flat pictures other than the sleep sign and the eye panels; and the app holds 0 image or model files taken from a provider.

### Edge cases

| Case                                                                 | Kind     | Required behavior                                                                                             |
| -------------------------------------------------------------------- | -------- | ------------------------------------------------------------------------------------------------------------- |
| The provider mascot of a kind is not allowed (A15).                  | Boundary | The kind mascot shows for that kind, without the provider's brand color (FR-009).                             |
| The command runs the program through another name, such as a script. | Boundary | The kind follows the name of the program in the command, as in 0032; an unknown name gets the general mascot. |
| The model of a mascot cannot be made.                                | Failure  | The kind mascot shows, or else the general mascot, and the plate does not change (FR-009).                    |

### Assumptions

- **A15:** A provider mascot, and the brand color of a provider, are the trademark or the character of their provider, and the repository is public. The owner decides for each provider whether office-harness draws its own likeness of that mascot in its brand color, and the decision is recorded here. Decided by the owner, 2026-12-12: he wants recognizable look-alikes and accepts the trademark risk. Each of the kinds `claude`, `codex`, `gemini`, and `opencode` shows its provider mascot, which office-harness builds in code from simple solids in the shape and the colors of a public look of its tool that the owner chose: a blocky orange creature for `claude`, a puffy cloud from lavender to blue for `codex`, a rainbow arch like a letter A without its bar for `gemini`, and a dark tile with a light frame and a dark screen for `opencode`, which stays opaque when faded, with its colors washed toward gray, so that it never looks like glass. Every other program shows the general mascot in a look that the owner chose too: a white robot head with a black visor and two small pointed ears, without arms. No mascot uses a file, logo, wordmark, or icon of a provider. Each of these mascots is one line in the code, so that a later no turns a kind back to its kind mascot.
- **A16:** One fixed light from above and in front and a soft ambient light, with no cast shadows, keep the scene inside the budgets of SC-007 to SC-010; the dark shape under each desk stands in for a shadow.
- **A17:** A mascot shows the status of its agent with the same eyes as the characters of 0032, also where the original character has other eyes, so that a status looks the same in every kind; on a mascot with a dark face the lines of the eyes are white, so that every eye form shows; the plate still shows the status as text (0005/PB-3).

### Out of scope

- Movement of a mascot other than the breathing, the blink, and the sleep sign of 0032: no walking, waving, or typing.
- Provider logos, wordmarks, and icons, on a mascot or anywhere in the scene; a provider's brand color unless A15 allows it.
- Shadows cast by objects.

## Clarifications

### Session 2026-12-12

- Q: Which style is the default? → A: Isometric, seen from the front. Recorded in FR-001 and A1.
- Q: Which interactions beyond the list? → A: Basic ones are enough: scroll down through the building, information on hover, and click. No camera moves. Add "go to the next agent that needs me". No camera that follows an agent, because the agents stay at their desks for now. Recorded in FR-002, FR-003, A3, A14, and Out of scope; the 3D style with a free camera is removed.
- Q: Which reference computer? → A: The default is accepted, and the view must be highly optimized and light. Recorded in A8, SC-008, SC-010, and A6.
- Q (owner, after the first build): the scene feels like a flat canvas. → A: Objects and mascots are solid, the view is straight from the front and from above at an angle, and each kind shows its provider's mascot, with a general mascot for any other program. Recorded in Amendment 1 (FR-002, 0032/FR-001, and 0032/SC-007 modified, FR-008, FR-009, SC-012, A15 to A17). Until the owner allows a provider's mascot, each kind shows the solid form of its own 0032 character.

## Deviations

The first two were recorded by task T8 (reference measurements) of the plan and change no requirement. The third and the fourth change the look of the Isometric style.

- **The reference computer is not of the A8 class.** Requirement (A8): SC-007, SC-008, and SC-010 are measured on a laptop made in the last five years with integrated graphics and 8 GB of memory. Measured on: a desktop computer, ASUS PRIME X670-P board, AMD Ryzen 7 7800X3D (8 cores, 16 threads), 30.5 GiB of memory, an NVIDIA GeForce RTX 4080 SUPER that drives a 2560 by 1440 display, and the AMD Radeon 610M integrated graphics of the processor. Reason: no computer of the A8 class was available, and the owner allowed the measurements on his own computer. To come near the graphics of A8, each measure of the scene was also taken with the scene drawn on the Radeon 610M. The processor and the memory are stronger than those of A8. Memory was measured with the NVIDIA card only, and T12 measured the delivered scene on this computer (see the QA report). The Radeon 610M only approximates the graphics of A8. The runs with the processor limited only show that the speed check fails on a slow machine: before the solid scene it failed at 25 percent with a median frame of 110 ms, and on the delivered scene it passed at 25 percent and failed at 10 percent with a median frame of 475 ms, so a laptop of the A8 class could get the Flat building. Neither run stands for an A8 laptop. The measurement on an A8 laptop stays an open item for the owner. Recorded 2026-12-12, corrected 2026-12-13 after the documentation review.
- **A9: the speed check passes a scene drawn in software on this computer.** Requirement (A9): a check of 50 ms per frame catches a scene drawn in software. Measured: with software drawing forced (Mesa llvmpipe, no graphics device open), the check passed with a median frame of 16 ms. The processor of this computer draws the scene in software fast enough. The check therefore catches a slow scene whatever the cause, not software drawing as such: with the processor of the app limited to 25 percent, the median frame was 110 ms, the check failed, and the view showed Flat with the reason "draws it too slowly". Decision 2026-12-12, on the owner's behalf, which the owner may overturn: accepted; the check keeps out a slow scene whatever the cause. Recorded 2026-12-12.
- **A2 and the term Isometric: each floor is drawn in perspective.** Requirement (Terms, A2): the Isometric building is seen "at one fixed angle, without perspective, so that near and far parts have the same scale". Changed to: the view stays fixed and straight from the front at the same angle, and the user does not turn, tilt, zoom, or move it (A3 and Out of scope hold). Each floor is drawn in perspective, as an eye before the middle of its room sees it: the floor and the side walls run toward the back, and a desk or a character further back shows smaller, down to three quarters of its size at the back wall. Each floor has its own eye, so the look of a floor does not change while the building scrolls. Reason: the owner found that the view without perspective looks no different from a flat picture and asked for a slant that lets the depth read; pictures at 20, 30, and 40 degrees without perspective did not change that. Effect: the plates of one row must not cover each other at the back of a room, so the desks stand further apart and a row holds fewer desks at a given width, and the building is taller. Decision 2026-12-12, on the owner's behalf, which the owner may overturn. Recorded 2026-12-12.
- **0005/FR-003 in the Isometric style: the lead office is a room in the corner.** Requirement (0005/FR-003): each team floor has the lead office "beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side". Changed to, in the Isometric style only: on every team floor, the lead office is a walled room in the back left corner of the floor, with a door in its right wall, and it has one size on every floor, whatever the width of the floor and the size of the team: one desk column wide, and as deep as the back row with the lead's plate; a floor of one row is deep enough to hold it. The member desks fill the rest of the grid in the order of the Agents view: the back row beside the room first, from the door, then the rows in front, under the room too; on a floor one desk column wide, they all sit in front of the room. The room has its own window on its back wall, centred right behind the lead, as far from its left wall as from its glass wall; the floor sign stands above that window, on the top of the back wall, so that it covers no window; and no window, picture, or shelf on the back wall crosses a wall of the room. The keys of 0005/FR-008 follow the rows as they show, with the lead first. The Flat style keeps 0005/FR-003. Reason: the owner wants the lead room in the top left corner only, not the whole left side of the floor, with one size on every floor, a window of its own right behind the lead, and no window that a wall of the room or the floor sign cuts. Decided by the owner, 2026-12-12. Recorded 2026-12-12, changed 2026-12-13.
