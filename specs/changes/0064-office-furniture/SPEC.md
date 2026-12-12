---
status: draft
shape: full
capability: office-scene
supersedes:
---

# 0064: Furniture and props in the office

## Intent

The owner wants the Isometric office to look like a furnished office that people live in, not like rows of the same desks. This change adds more kinds of solid furniture and small props to each room, to each desk, and to the lead room. The props are decoration only: they change no fact that the building shows, no action, and no key. A floor keeps its look after a restart and in every window, and the floors of different teams do not all look the same. The owner chooses the look later from a mockup page, so this spec states behavior only.

## Context

- This change extends the capability `office-scene` ([living spec](../../office-scene/SPEC.md)). It builds on 0051 (the Isometric style, the solid objects of 0051/FR-008, the lead room of the 0051 Deviations, the speed check of 0051/FR-006, and the budgets 0051/SC-007 to 0051/SC-010), on 0032 (the building, the plate, the Needs you signs, and the motion limits), and on 0005 (the keys of 0005/FR-008).
- The rooms of 0051 already hold some objects: the window strips with their sills, the open shelf with its books, the picture, the plants, the rug, and the plank lines on the floor. This change adds other kinds. It moves no desk and makes no floor larger: the props use only space that is free today.
- Where this spec names "the building", "a floor", "a room", "a desk", "the plate", "the mascot", "the Needs you signs", "the selected mark", "the sleep sign", "the focus card", or "the floor sign", the term has its meaning from 0032 and 0051.

## Terms

| Term                   | Meaning                                                                                                                                                                                                                                                                                                                                  |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Lead room              | The lead office of 0032, drawn as the walled corner room of the 0051 Deviations, with its glass wall, its door, and its window.                                                                                                                                                                                                          |
| Floor note             | The text on the back wall of a floor that says that the office has no agents, that it has no CEO, that the CEO is outside the project choice or the search, or that the team has no members.                                                                                                                                             |
| Room prop              | A solid object of one of the room kinds below that stands on the floor of a room or hangs on one of its walls.                                                                                                                                                                                                                           |
| Room kinds             | A closed list of categories. The 0051 set: open shelf, plant, picture, and rug. The new kinds: closed cabinet, seating, water or coffee point, wall board, and floor lamp. The owner chooses the look of each kind; a second form of a kind, such as a taller plant, is the same kind.                                                   |
| New kind               | A room kind that is not in the 0051 set.                                                                                                                                                                                                                                                                                                 |
| Desk prop              | A small solid object of one of the desk kinds that stands on the top of a desk beside the laptop.                                                                                                                                                                                                                                        |
| Desk kinds             | A closed list of categories: cup, desk lamp, stack of paper, small plant, and book.                                                                                                                                                                                                                                                      |
| Prop                   | A room prop or a desk prop. The floors, the walls, the windows, the signs, the desks, the chairs, the laptops, and the mascots are not props.                                                                                                                                                                                            |
| Visible prop           | A prop of which at least half shows on screen while no focus card is open. Only visible props count toward FR-001, FR-004, and SC-001, so a plate may not hide a prop that counts.                                                                                                                                                       |
| Arrangement            | Which room props of new kinds a floor shows and where they stand, the lead room included. The 0051 set and the desk props are not part of it.                                                                                                                                                                                            |
| Different arrangements | Two arrangements of floors with the same number of desk columns and desks are compared as follows: their room props are paired by kind first, then by nearest place. The arrangements differ when at least 2 room props have no partner of their kind, or stand further from their partner than the width of the wider prop of the pair. |
| Desk prop set          | Which desk props one desk shows and on which side of the laptop each one stands. Two sets differ when at least one desk prop differs in kind or stands on the other side of the laptop.                                                                                                                                                  |
| Cover                  | One object covers another when, on screen, it is drawn over any part of the other object.                                                                                                                                                                                                                                                |
| Cross                  | One object crosses another when the two share space or one passes through the other. A prop that stands on the rug or on the plank lines does not cross them, and a desk prop that stands on the top of a desk does not cross the desk.                                                                                                  |

## User stories

### US1: See furnished rooms (Priority: P1)

Priority reason: this is the core of the request. Rooms that hold only desks look empty and the same on every floor. Furniture in the free space makes the building read as an office at a glance, and the rule that keeps each floor's look fixed makes a floor easy to recognize.

Independent test: with 3 teams of 8 agents each, a CEO, and 8 agents without a role, open the Office view in the Isometric style with a middle region 1200 CSS px wide, count the new kinds on each floor, restart the app, and compare each floor with its first look.

1. Given a team floor of 8 agents in a middle region 1200 CSS px wide, When the floor shows, Then its room shows visible room props of at least 4 new kinds in its free floor and wall space.
2. Given the Office view shows a floor, When the user restarts the app or opens the same office in a second window of the same width, Then the floor shows the same arrangement.
3. Given two teams with the same number of agents, When both floors show at the same width, Then their arrangements differ, within SC-002.
4. Given a team floor, When a team above it is deleted and the floor takes a new number, Then the floor keeps its arrangement.
5. Given a floor is too narrow for a room prop, When the floor shows, Then that prop is left out, no prop crosses a wall, a desk, or another prop, and no floor grows.
6. Given a floor shows, When the user resizes the window and the floor keeps its number of desk columns, Then no room prop changes kind or place, except one that no longer fits or fits again.

### US2: Each desk has its own props (Priority: P2)

Priority reason: the owner wants desks that differ from each other, but the furnished rooms of US1 already deliver a lived-in look alone. Desk props add character to each agent and are a smaller part of the request.

Independent test: with 8 agents on one team floor, note the desk prop set of each desk, then restart the app, change the order of the agents, rename one agent, and move one agent to another team, and compare.

1. Given a team floor of 8 agents, When the floor shows, Then each desk shows at least one desk prop, and the desks show different desk prop sets, within SC-004.
2. Given an agent's desk shows a desk prop set, When the user restarts the app, renames the agent, or the agent moves to another place in the order, another team, or another floor, Then its desk shows the same desk prop set.
3. Given a desk shows its desk props, When the agent's status changes, Then the desk props stay the same, and the laptop, the mascot, and the plate show the status as before.

### US3: The lead room is an office of its own (Priority: P2)

Priority reason: the lead room is the one walled room on each team floor, and today it holds only the lead's desk. It depends on the placement rules of US1, so it comes after them.

Independent test: with a team of 8 agents in a middle region 1200 CSS px wide and 336 CSS px wide, look into the lead room.

1. Given a team floor, When the floor shows, Then its lead room shows at least 1 visible room prop inside its walls, and 2 of different kinds where each of the two back corners beside the lead's chair has room for one.
2. Given the lead room shows its props, When the user looks at it, Then the lead's desk, plate, and mascot, the room's window, the door opening, and the floor sign above the window show whole.
3. Given the lead does not match the search, When the floor shows the empty lead room, Then the room keeps its props and its label.

## Requirements

### ADDED

- **FR-001** (US1): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show on each floor, the CEO floor, every team floor, and the No team floor alike, visible room props of new kinds; SHALL let a room prop stand only in space that no desk, chair, laptop, mascot, window, sign, wall, lead room glass wall, open shelf, or plant takes; SHALL let a room prop stand on the rug and on the plank lines; SHALL let room props stand inside the CEO's office beside the CEO's desk and keep that office in its place; and SHALL place room props inside a lead room only as FR-004 says.
- **FR-002** (US1): THE SYSTEM SHALL decide the arrangement of a floor only from the floor's team (for a team floor) or the floor's kind (for the CEO floor and the No team floor), the number of desk columns of the floor, and the number of desks that show on it; SHALL show the same arrangement for the same inputs after a restart, in every window, and in both themes; SHALL NOT let the arrangement depend on the time, on chance, on the floor's number or place in the building, on another floor, on the team's name, or on which agents the desks show; WHILE the number of desk columns and of desks stays the same, SHALL change, at a change of width, the kind and the place relative to the desks of no room prop, except a prop that FR-005 leaves out or brings back; and SHALL vary the arrangement with the team, so that floors of different teams show different arrangements at least as often as SC-002 sets.
- **FR-003** (US2): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show on the top of every desk, the desks of the CEO, the leads, the members, the temps, and the agents without a role included, at least one desk prop; SHALL decide the desk prop set only from the agent, so that the same agent shows the same desk prop set after a restart, a rename, and a change of its place in the order, its team, its role, its floor, the project choice, or the search; and SHALL vary the desk prop set with the agent, so that the desks of one floor show different sets at least as often as SC-004 sets.
- **FR-004** (US3): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show inside the walls of each lead room at least 1 visible room prop, and 2 of different kinds where each of the two back corners beside the lead's chair has room for one, with the lead room at the size it has without them (0051 Deviations); SHALL keep the door opening free; and SHALL NOT let a prop cover the lead's desk, chair, laptop, plate, or mascot, the room's window, or the floor sign.
- **FR-005** (US1, US2, US3): IF a prop would cross a wall, a window, the glass wall or the door of a lead room, the edge of its floor, a desk, a chair, or another prop, or would cover a plate, a mascot, a laptop, a window, the floor sign, the floor note, or any other text that the scene shows, or, for a room prop, the top of a desk, THEN THE SYSTEM SHALL leave that prop out; THE SYSTEM SHALL keep every prop, in every state of every desk, clear of the places where the Needs you signs, the selected mark, the focus mark, and the sleep sign show, also while they do not show, and clear of the mascot in every pose; and THE SYSTEM SHALL NOT change the size or the place of a floor, a room, a lead room, a desk, or a plate to make room for a prop.
- **FR-006** (US1, US2, US3): THE SYSTEM SHALL keep every prop out of the accessibility tree and out of the tab order; SHALL, at every point of the scene, give a pointer hover or click to the same desk, or to no desk, and show the same pointer shape, as with the props hidden; and SHALL leave the tab stop of the building, the keys of 0005/FR-008, Next waiting (0051/FR-003), and bring into view (0051/FR-004) as they are.

### MODIFIED

- **0051/FR-008** (0051 US1; 0064 US1, US2, US3): WHILE the Isometric style shows, THE SYSTEM SHALL draw every object of the scene (the floors, the walls, the windows, the desks, the chairs, the laptops, the shelves and their books, the plants, the picture, the mascots, and the room props and desk props of 0064) as a solid object, lit by one fixed light so that its top, its front, and its sides show in different shades, and so that a prop that hangs on a wall shows its front and at least one edge in different shades, in the light theme and in the dark theme; SHALL draw no object as a flat picture or as a picture that turns to face the viewer, except the sleep sign of 0032, the eyes of a mascot on a thin panel on its face, and the marks painted on a solid object; SHALL show on no prop a logo, a wordmark, a brand, or a readable word; SHALL animate no prop: a prop does not move, flash, or change with the time, an agent's status, a Needs you item, the pointer, or keyboard focus, and only its shades change with the theme; SHALL change an arrangement or a desk prop set only when its inputs change (0064/FR-002, 0064/FR-003); SHALL draw no frame because of a prop (FR-007); and IF a prop cannot be made, THEN THE SYSTEM SHALL leave that prop out and leave the rest of the scene unchanged.

### PRESERVED

- **PB-1:** The Flat style shows no prop and keeps every behavior of 0051/PB-1. A computer where the scene is Unavailable shows the Flat building and the notice of 0051/FR-005, without props.
- **PB-2:** Every floor, room, lead room, desk, and plate keeps its size and its place at every width and team size, so the height of the building, the scroll, the CEO floor that stays in view and its height limit (0005/FR-003), the Floors list (0032/FR-004), and bring into view (0051/FR-004) work as before.
- **PB-3:** The Isometric style shows the same floors, desks, labels, and order as the Flat style; the same plate text; each mascot with the eyes, the sleep sign, and the faded look of 0051/FR-009; the Needs you signs and the selected mark; and the plate order of 0051/FR-002, with plates on top.
- **PB-4:** The scene stores nothing new and needs no new data from the server; no office data leaves the user's machine (0051/PB-3, 0032/PB-4); and the app holds no image or model file taken from another party (0051/FR-009).
- **PB-5:** The speed check of 0051/FR-006 keeps its limits, 30 frames in at most 2 seconds with a median of 50 ms or less, and checks the scene with its props.
- **PB-6:** A desk starts no action of its own, and a prop starts none (0051/PB-2).

## User experience

**Flow.** Nothing new to do. The user opens the Office view in the Isometric style and sees furnished rooms, a furnished lead room on each team floor, and props on each desk. He scrolls, points, clicks, and uses the keys and Next waiting as before. There is no control for the props.

**States.**

| State                 | What the user sees                                                                                                              | Covered by             |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ---------------------- |
| Furnished             | Each room with room props of new kinds, each lead room with its props, and props on each desk.                                  | FR-001, FR-003, FR-004 |
| Narrow floor          | Fewer room props; a prop that does not fit is left out. No floor grows and no prop sticks out.                                  | FR-005, US1 scenario 5 |
| Team without members  | The lead room with its props, and the floor note that the team has no members, which no prop covers.                            | FR-004, FR-005         |
| Empty lead room       | The lead does not match the search: the room shows its props and its label.                                                     | US3 scenario 3, FR-004 |
| Empty office          | The CEO floor with its props and the floor note that the office has no agents, which no prop covers, with the New agent action. | FR-001, FR-005         |
| A prop cannot be made | The scene without that prop; the rest does not change.                                                                          | 0051/FR-008            |
| Theme change          | The same props in the same places, in the shades of the new theme.                                                              | FR-002, 0051/FR-008    |
| Unavailable or Flat   | The Flat building without props, with the notice of 0051/FR-005 when the scene is Unavailable.                                  | PB-1                   |

**Design.** There is no fixed design yet. The owner chooses the look of each kind, its model, and its colors from a mockup page that the plan provides; the mockup step also measures the back corners of the lead room. The plan keeps a fixed copy of the chosen design before it builds the visuals, as 0051 did. A design change after approval is a spec change.

**Accessibility.**

- Props are decoration. A screen reader does not read them, and the keyboard does not reach them (FR-006).
- No fact shows only by a prop. Status, Needs you, and selection keep their text, signs, and marks (0005/PB-3).
- No prop covers a plate, the focus mark, or text of the scene, so the plate text keeps its size and contrast at the app zoom of 0033 (FR-005).

## Key entities

- **Arrangement:** the room props of new kinds on one floor and their places. Its inputs are the team for a team floor, or the floor kind for the CEO floor and the No team floor, with the number of desk columns and the number of desks that show. It is not stored: the same inputs give it again (FR-002).
- **Desk prop set:** the desk props of one desk. Its input is the agent, which keeps its identity through a rename and a move. It is not stored (FR-003).

## Success criteria

- **SC-001:** In a middle region 1200 CSS px wide, a team floor of 8 agents (a lead and 7 members) shows visible room props of at least 4 new kinds, and its lead room at least 1 visible room prop and 2 of different kinds where each of its two back corners has room for one, on 10 of 10 team floors of that size; the CEO floor with the CEO and no temp shows at least 2 new kinds; and a No team floor of 8 agents shows at least 3 new kinds. Desk props do not count.
- **SC-002:** In a middle region 1200 CSS px wide, 10 teams of 8 agents each show at least 9 different arrangements.
- **SC-003:** In an office of 3 teams, a CEO, and 8 agents without a role, each floor shows the same arrangement and each desk the same desk prop set after 10 of 10 restarts, in 2 windows of the same width open at once, in the light and in the dark theme, and after a team above a floor is deleted and the floor takes a new number; and after a resize of the middle region from 1200 to 1250 CSS px and back, which keeps the number of desk columns, 0 room props change kind or place relative to the desks, apart from props that FR-005 leaves out or brings back.
- **SC-004:** 10 of 10 agents keep the same desk prop set after a restart, after a rename, and after a move to another team floor; and in 9 of 10 new offices, each with 8 agents on one team floor, the desks show at least 5 different desk prop sets.
- **SC-005:** Over team sizes 1 to 14, each in middle regions 336, 480, 700, 1200, and 1600 CSS px wide, plus the CEO floor with 0, 1, and 3 temps and the No team floor with 1 to 14 agents at the same widths, with every desk in turn focused, selected, with a Needs you item, and asleep, a check of every floor finds 0 props that cross or cover an object or a place that FR-005 names, 0 props outside their floor, and the height of every floor and of the building equal to the height without props.
- **SC-006:** With the props, the budgets of 0051/SC-007 to 0051/SC-010 are met (first show under 2 seconds, 95 percent of scroll frames at 17 ms or less, 0 idle frames with "reduce motion" on and at most 12 frames per second with it off, 0 frames while hidden, at most 50 MB more memory than Flat, and at most 1 MB more app size than before 0051), measured on the computers and with the setups of the 0051 QA report; and on the integrated graphics setup of that report, the median frame of the speed check of 0051/FR-006 with the props is at most 10 percent above the value without them.
- **SC-007:** A still of one team floor in a middle region 1200 CSS px wide, in the light theme and in the dark theme, shows each new kind that stands on the floor with its top, its front, and a side in 3 different shades, and each new kind that hangs on a wall with its front and one edge in 2 different shades; a review of the scene finds 0 props drawn as flat pictures and 0 props with a logo, a wordmark, a brand, or a readable word.
- **SC-008:** With 30 agents, the accessibility tree holds 0 props, the building is still one tab stop, and the keys of 0005/FR-008 and 6 uses of Next waiting reach the same desks in the same order as before this change; and 20 of 20 pointer points on props give the same desk, or no desk, and the same pointer shape on hover and on click as with the props hidden.

## Edge cases

| Case                                                                              | Kind         | Required behavior                                                                                                                                                                                                                                                                   |
| --------------------------------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A team has only its lead.                                                         | Empty        | The floor shows its room props and the furnished lead room; no prop covers the floor note that the team has no members (FR-005).                                                                                                                                                    |
| The office has no agent.                                                          | Empty        | The CEO floor shows its room props; no prop covers the floor note or the New agent action (FR-001, FR-005).                                                                                                                                                                         |
| The CEO is outside the project choice or the search.                              | Empty        | The CEO's office shows empty with its props; no prop covers the floor note that says so (FR-005).                                                                                                                                                                                   |
| The middle region is 336 CSS px wide, one desk column.                            | Boundary     | Props that do not fit are left out; the lead room keeps at least 1 prop, since it has one size on every floor; no floor grows and no prop sticks out of its floor (FR-004, FR-005, PB-2).                                                                                           |
| A team of 14 fills the floor.                                                     | Boundary     | Room props use only the space left; each desk still shows its desk props (FR-001, FR-003, FR-005).                                                                                                                                                                                  |
| 100 agents in 10 teams.                                                           | Boundary     | The budgets of 0051 hold (SC-006).                                                                                                                                                                                                                                                  |
| The window is resized, or the zoom of the app changes to 200 percent.             | Boundary     | While the number of desk columns stays the same, no room prop changes kind or place relative to the desks, except one that FR-005 leaves out or brings back. When the number of columns changes, the arrangement may change, and it comes back when the number comes back (FR-002). |
| Two teams get the same arrangement by chance.                                     | Boundary     | Accepted as rare; SC-002 bounds how often it may happen (A5).                                                                                                                                                                                                                       |
| A mascot breathes, is faded, or sleeps.                                           | Boundary     | No prop covers it in any pose, and no prop stands where the sleep sign shows (FR-005).                                                                                                                                                                                              |
| An agent is added, removed, or moves while the scene shows.                       | Concurrent   | The number of desks that show changes, so the arrangement may change, with no flash and no frame while nothing else changes (0032/FR-005, 0051/FR-008); the agent's desk props go with it (FR-003).                                                                                 |
| The search hides some desks of a floor.                                           | Concurrent   | The arrangement follows the number of desks that show; the same number gives the same arrangement, and when the search is cleared, the floor shows its earlier arrangement again (FR-002).                                                                                          |
| A team is renamed, or a team above it is deleted.                                 | Concurrent   | The floor keeps its arrangement (FR-002).                                                                                                                                                                                                                                           |
| An agent is renamed.                                                              | Concurrent   | Its desk keeps its desk prop set (FR-003).                                                                                                                                                                                                                                          |
| The user changes the theme while the scene shows.                                 | Concurrent   | The same props in the same places, in the shades of the new theme (FR-002, 0051/FR-008).                                                                                                                                                                                            |
| The office shows in two windows at once.                                          | Concurrent   | Two windows of the same width show the same arrangements; every window shows the same desk prop sets (FR-002, FR-003).                                                                                                                                                              |
| The app is updated to this change, and the speed check of 0051/FR-006 runs again. | Failure      | A computer that passed the check before may now fail it and show the Flat building with the notice of 0051/FR-005. SC-006 bounds the extra cost of the props on the check.                                                                                                          |
| A prop cannot be made.                                                            | Failure      | That prop is left out; the rest of the scene does not change (0051/FR-008).                                                                                                                                                                                                         |
| The scene is Unavailable.                                                         | Failure      | The Flat building shows without props (PB-1).                                                                                                                                                                                                                                       |
| The pointer rests on a prop that stands near a desk.                              | Invalid      | The pointer reaches the same desk, or no desk, as with the props hidden (FR-006).                                                                                                                                                                                                   |
| A user without the right to change agents.                                        | Unauthorized | Not applicable: props add no data, no action, and no permission (PB-4, PB-6).                                                                                                                                                                                                       |

## Assumptions

- **A1:** Each room shows more kinds of solid furniture and props in its free floor and wall space, placed by fixed rules, so that a floor looks the same after a restart and in every window, and the floors of different teams do not all look the same. This is the P1 story. Decided on the owner's behalf, 2026-12-13; the owner may overturn it.
- **A2:** Each desk carries small solid props that differ from desk to desk and stay with the agent after a restart, a reorder, or a move to another floor (P2). Decided on the owner's behalf, 2026-12-13; the owner may overturn it.
- **A3:** The lead room is furnished as an office of its own inside its fixed size, without covering the lead's desk, plate, or mascot, its window, or the floor sign above it (P2). Decided on the owner's behalf, 2026-12-13; the owner may overturn it.
- **A4:** Floors keep their size: props use space that exists today, so the height of the building, the scroll, and bring into view (0051/FR-004) do not change. Props are static, so 0051/FR-007 holds as is. The CEO floor and the No team floor get props by the same rules, and the CEO's office keeps its place. Decided on the owner's behalf, 2026-12-13; the owner may overturn it.
- **A5:** The arrangement follows the team, and the desk prop set follows the agent; each has a lasting identity in the office that a rename keeps. Because each choice follows its own team or agent alone, two teams or two agents can match by chance. This is accepted within SC-002 and SC-004; a rule that compares floors would let one team's change alter another team's floor.
- **A6:** The arrangement follows the number of desk columns and the number of desks that show, not the exact width and not which agents show, so that a small resize or a change of members does not move the furniture. When the number of columns or of desks changes, the free space changes, and the arrangement may change with it.
- **A7:** The counts of SC-001 for the team floor, the CEO floor, and the No team floor, and the count of SC-004, are design values. The free space of those floors is not yet measured. The plan measures it, and a lower count is recorded as a deviation with its reason. The minimum of 1 prop in the lead room (FR-004) is not a design value: the lead room has one size on every floor, and its two back corners beside the lead's chair are its only free floor. The mockup step measures them.
- **A8:** SC-006 is measured as in the 0051 QA report, on the computer and the setups that the 0051 Deviations accept for the reference computer.
- **A9:** The room kinds and the desk kinds are closed lists of categories, not lists of models. The owner chooses the look, the colors, and the number of each kind from the mockup page. Adding or removing a kind is a spec change.
- **A10:** A prop shows no readable word, so the scene needs no translation and shows no brand by accident; marks painted on a board or a book are not words.
- **A11:** Room props may stand inside the CEO's office beside the CEO's desk, because the compact CEO office is wider than its one desk; the office keeps its place and its size.
- **A12:** The speed check of 0051/FR-006 runs again after each update of the app, and the props add work to it, so a computer near its limit may show the Flat building after this update. This is accepted within the bound of SC-006.

## Out of scope

- Props that change with an agent's status or activity. The eyes, the laptop, and the plate already show the status, and a prop that changes would cost frames.
- Props that the user places, moves, or chooses, and any setting for the props.
- Props in the Flat style (0051/A4).
- Sound, and any prop that moves or animates.
- Larger floors, more space between desks, or any other change of the layout to make room for props.
- New mascots, a change of the mascots, or a change of the 0051 set objects and their places.
- Shadows cast by props (0051/A16).
- Living spec split (proposal for the owner): the merge of this change takes `specs/office-scene/SPEC.md` to about 29 requirements and about 450 lines, past the limit of 400 lines. Proposed: a new capability `office-isometric` that receives the entries of 0051 and of this change, while `office-scene` keeps 0005 and 0032. The ship step stops before the merge and asks the owner, as the contract says.

## Clarifications

None yet.

## Deviations

None yet.
