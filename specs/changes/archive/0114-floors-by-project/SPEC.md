---
status: shipped
shape: full
capability: office-scene
supersedes: 0005/FR-003, 0032/A9, 0032/FR-004, 0032/SC-001, 0040/FR-001, 0051/FR-008, 0064/A10, 0064/FR-007, 0064/PB-2, 0064/SC-007
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-28
---

# 0114: Teams of one project stand together

## Intent

The Office view orders its floors by the age of the teams, so the teams of one project can stand far apart, and nothing in the building or in the Floors list says which project a team works on. This change puts the teams of one project next to each other, in one frame with one label, and names the team and its project under each floor and on a board on its wall.

## Terms

| Term          | Meaning                                                                                                     |
| ------------- | ----------------------------------------------------------------------------------------------------------- |
| Project group | The floors of the teams of one project. A team without a project is in no group.                            |
| Project frame | The softly tinted ground with round corners under a project group, with the project label at its top.       |
| Project label | The name of the project.                                                                                    |
| Caption       | The line of text under a floor, for example "Floor 4 · Payments · Garden Planner · 3 agents · 1 need you".  |
| Name board    | The board on the back wall of a team floor that shows the team and its project as if written with a marker. |

## User stories

- **US1 (P1): See which teams belong together.** The person sees at a glance which teams work on the same project. _Why first:_ it is the wish itself; the other two add detail. _Independent test:_ an office with 3 projects shows 3 closed groups.
  - **S1:** Given two projects whose teams were created in turns, when the Office view shows, then the floors of each project stand next to each other in one frame with one label.
  - **S2:** Given the same office, when the person reads the Floors list, then it has the same groups in the same order.
- **US2 (P2): Read a floor alone.** The person has scrolled to one floor and knows its team and project without looking for the label. _Why second:_ a tall group hides its label. _Independent test:_ a reader of one caption alone names the team and the project.
  - **S1:** Given a floor in the middle of a group, when the label is out of view, then the caption names the team and the project.
- **US3 (P3): The office feels lived in.** The board on the wall carries the names. _Why last:_ it repeats the caption. _Independent test:_ a reader of one board alone names the team and the project.
  - **S1:** Given a floor wide enough for a board, when the Office view shows, then the board shows the team and the project as if written with a marker.
  - **S2:** Given a team without a project, when its board shows, then it has the team and no second line.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL draw one project frame with one project label around the floors of each project group that shows at least one floor, also around a group of one floor. The CEO floor, the floor of a team without a project, and the No team floor SHALL stand outside every frame. A frame SHALL have no line around it, except WHILE a forced-colors mode is on, where a border SHALL take the place of the tint. All frames SHALL look alike; the label, never a color, tells the projects apart.
- **FR-002** (US1): THE SYSTEM SHALL give each project group, in the building and in the Floors list, the role of a group with the accessible name "Project NAME, N teams", where N is the number of its floors that show ("1 team" for one). The frame and the label SHALL be no tab stop, SHALL do nothing on a press, and SHALL cover no desk, floor menu, or other target; only the tooltip of a cut label reacts to the pointer.
- **FR-003** (US1): WHILE the Floors list shows, THE SYSTEM SHALL show in it the same project groups, in the same order, each with its label at the top of the same tinted ground, SHALL show the rows of the other floors plain, and SHALL let the list grow to 320 CSS px before it scrolls (240 today).
- **FR-004** (US2): THE SYSTEM SHALL show under each team floor the caption with, in this order, the floor number, the team, the project label, the number of agents that show on the floor, as today, and, WHILE the floor has a Needs you item, the number of its items, as today and as in the Floors list (0032/FR-004). Under the floor of a team without a project the caption SHALL have no project, and nothing in its place. Under the CEO floor and the No team floor the caption SHALL have the floor's name in place of the team and no project. IF the caption is wider than its floor, THEN THE SYSTEM SHALL cut only the team and the project, each with an ellipsis, SHALL take the missing width from the two in proportion to their lengths, so that the longer name loses more, SHALL never cut a name of 8 letters or fewer, SHALL keep at least the first 3 letters of each, and SHALL give both in full to assistive technology and in a tooltip.
- **FR-005** (US3): WHERE a team floor shows a wall board (0064/FR-007), THE SYSTEM SHALL draw it as a name board: the team on the first line and the project on the second, with no second line for a team without a project. The names SHALL show in the font of the app, never in a font of their own, and SHALL look written with a marker by three things only: an ink color for each line, a line drawn under the team, and a slant of the letters of at most 8 degrees. The letters SHALL have a size of 12 CSS px for the team and 10 CSS px for the project, at every width. A name that is too long SHALL be cut with an ellipsis. In both themes, in the day look and in the night look (0092), the contrast of each ink to the board SHALL be at least 4.5:1.
- **FR-006** (US1): WHEN a change moves a floor to another place (a new, deleted, moved, or renamed team or project), THE SYSTEM SHALL keep keyboard focus on the same desk, on the same row of the Floors list, or on the same floor without a desk (0075/FR-010), SHALL keep a focused desk in view WHILE it was in view before the change, and SHALL say the change in no live region.
- **FR-007** (US3): WHERE the back wall of the team floors holds a window strip that a name board may replace (0064/FR-007), THE SYSTEM SHALL draw the back wall of every team floor of that width higher, by the same height, so that its name board and its window strips hang above every head, sign, and focus mark of the back row. The top of each side wall SHALL rise from its front to the top of the back wall at the corner, so that wall meets wall. The lead room with its own window and every place inside the room SHALL stay as they are. WHILE the back wall is higher, the floor sign SHALL end at the lead room and cover no window strip.

### MODIFIED

Each entry has its full text. What changes, in short: the order and the numbers of the floors (0005/FR-003, 0032/A9, 0032/SC-001), the groups in the Floors list (0032/FR-004), the size and the names of the wall board on a team floor (0051/FR-008, 0064/A10, 0064/FR-007, 0064/SC-007), the height of the building (0064/PB-2), and the words, not the behavior, of 0040/FR-001.

- **0005/FR-003** (US1; 0072/US1): THE SYSTEM SHALL arrange the desks as a building: at the top, the CEO floor with the CEO's desk in its own office, which stays in view while the other floors scroll WHILE the floor area is at least 604 CSS px tall and the CEO floor holds no temp, and scrolls with them as the top floor WHILE the floor area is less tall or the CEO floor holds a temp; below it, one team floor per team, in project groups: from the top, the groups follow the order of the projects in the Organization view (by name, ignoring case), and the floors of the teams without a project stand below the last group; inside a group, and among the teams without a project, the newest team is on top; the team floors are numbered from the bottom up from 1, with no gaps, over all teams of the office; each team floor with the lead's desk alone in a lead office, which stays as an empty room with the text "no lead" WHILE the team has no lead, and the member desks in rows in the order of the Agents view, the lead office beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side; each temp's desk on the floor of its parent, the desk of a temp of the CEO on the CEO floor outside the CEO's office; and, at the bottom, the No team floor with the desks of agents without a role. (modified by 0032; modified by 0051 and 0072: the rule that follows holds in the scene, which is the only drawing of the building; on every team floor, the lead office is a walled room in the back left corner with a door in its right wall, of one size on every floor: one desk column wide, and as deep as the back row with the lead's plate; the member desks fill the rest of the grid in reading order, beside the room first and then in the rows in front, under the room too, and on a floor one desk column wide all in front of it; the room has its own window on its back wall, centred behind the lead, with the floor sign above it; no window, picture, or shelf on the back wall crosses a wall of the room) (modified by 0098)
- **0032/FR-004** (US1; 0072/US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, in the project groups of 0114/FR-003, each with the floor's label and its number of Needs you items as text, also WHILE the Preparing text or the error shows (the rows and their counts follow the office, not the drawing); and WHEN the user activates a row, THE SYSTEM SHALL show the Office view and, WHILE the scene shows, scroll to that floor and put keyboard focus on its first desk in reading order, or, WHILE the Preparing text or the error shows, keep keyboard focus on the row and announce the Preparing text (0070/FR-005) or the error text once, also when the activation itself makes the Office view show the error (0072/FR-001); and WHILE the scene shows, WHEN the user presses the Menu key or Shift+F10 on a row, THE SYSTEM SHALL open the floor menu of that floor (0075/FR-008), which leaves the activation of the row as it is. (modified by 0072: the clauses about the Preparing text and the error are added; modified by 0075: the floor menu key is added)
- **0032/SC-001:** With a CEO, 3 teams, 2 agents without a role, and 1 temp, the building shows the CEO floor on top, the 3 team floors in the order and with the numbers of 0005/FR-003, the No team floor with 2 desks at the bottom, each lead alone in its lead office, the members in the order of the Agents view, and the temp on its parent's floor with "temp", in 100% of 10 samples; after a fourth team is created, the numbers of the floors below it do not change, and each team floor above it has a number one higher.
- **0064/FR-007** (US1): WHILE the Office view shows the Isometric style, WHERE the back wall of a room holds 2 or more window strips, THE SYSTEM SHALL show one wall board in place of the second window strip from the left, or, WHERE the back wall of a team floor holds, besides the window of the lead room, only one window strip and that strip has its full width, in place of that strip, centred where that strip stands, on a team floor with the size of that strip with its sill and the names of 0114/FR-005, and on every other floor with the size it has today, so that the back wall reads window and board, or window, board, and window where it holds a third strip, and SHALL keep the other window strips, the picture, and the open shelf at their 0051 places; WHERE the back wall holds fewer window strips than that, or FR-005 leaves the wall board out, or the wall board would not be a visible prop, THE SYSTEM SHALL show the window strips of the 0051 set and no wall board; and THE SYSTEM SHALL decide the wall board only from the window strips of the back wall and from the check of FR-005 and the visible prop rule against what the floor already shows, the room props of the arrangement included, so that it follows a change of width as they do and shows the same after a restart, in every window of the same width, and in both themes, and SHALL NOT let it change the kind or the place of a room prop of the arrangement.
- **0064/PB-2:** Every floor, room, lead room, desk, plate, and object of the 0051 set keeps, at every width and team size, the size and the place it has with the props hidden (A14), except the window strip that a shown wall board takes the place of (FR-007), which shows with the props hidden; a project frame adds height between the floors, and the back wall of 0114/FR-007 adds the same height to each team floor of one width, on top; neither moves anything inside a room; so the scroll, the CEO floor that stays in view and its height limit (0005/FR-003), the Floors list (0032/FR-004), and bring into view (0051/FR-004) work as before.
- **0064/SC-007:** A still of one team floor in a middle region 1200 CSS px wide, in the light theme and in the dark theme, shows each new kind that stands on the floor with its top, its front, and a side in 3 different shades, and each new kind that hangs on a wall with at least its front and one edge in 2 different shades; a review of the scene finds 0 props drawn as flat pictures and 0 props with a logo, a wordmark, a brand, or a readable word, the two names on a name board (0114/FR-005) excepted.
- **0051/FR-008** (0051 US1; 0064 US1, US2, US3; 0092 US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw every object of the scene (the floors, the walls, the windows, the desks, the chairs, the laptops, the shelves and their books, the plants, the picture, the mascots, and the room props and desk props of 0064) as a solid object, lit by one fixed light so that its top, its front, and its sides show in different shades, in the light theme and in the dark theme, in the day look and in the night look (0092/FR-002); and SHALL draw no object as a flat picture or as a picture that turns to face the viewer, except the sleep sign of 0032, the eyes of a mascot on a thin panel on its face, and the marks painted on a solid object. In addition, for the props of 0064, THE SYSTEM SHALL show a room prop that hangs on a wall with at least its front and one edge in different shades, which for such a prop takes the place of the top, front, and sides of the rule above because a thin object on a wall shows little of its top and sides, and which changes that rule for no other object; SHALL show on no prop a logo, a wordmark, a brand, or a readable word, the two names on a name board (0114/FR-005) excepted; SHALL ship no image or model file for a prop that is taken from another party; SHALL animate no prop: a prop does not move, flash, or change with an agent's status, a Needs you item, the pointer, or keyboard focus, its shades change only with the theme and the look (0092/FR-001), and a lamp changes only between lit and unlit, only when the look changes (0092/FR-001); SHALL draw no frame because of a prop while nothing else changes (FR-007); and IF a prop cannot be made, THEN THE SYSTEM SHALL leave that prop out and leave the rest of the scene unchanged. (modified by 0064; modified by 0092: "change with the time" is removed from the list of what a prop does not change with, and the shades and the lamps follow the look of the phase)
- **0032/A9:** The number of a team floor is its place from the bottom in the order of 0005/FR-003 among the existing teams. A new, deleted, or moved team changes the numbers of the floors above its place, and of no floor below it.
- **0064/A10:** A prop shows no readable word but the two names on a name board (0114/FR-005), which are the person's own words, so the scene needs no translation and shows no brand by accident; marks painted on a board or a book are not words.
- **0040/FR-001** (US1, US5): WHILE the Organization view shows, THE SYSTEM SHALL show the active agents of the project choice in a tree with, at level 1, the CEO row first, then one project row per project in the order of the project list (by name, ignoring case), then the No project group WHILE it holds rows, then the Archived group last WHILE it holds rows (0044/FR-005); under a project row (or the No project group), its teams in the order of the floors inside a project group (0005/FR-003, the newest team first), then a No team group WHILE the project has agents without a team; under a team row, its lead first WHILE it has one, then its members in the order of creation; under an agent row, its temps, and the temps of those temps at the next level, also when the parent is a member of a team; an agent without a team, and a temp without a parent, in the No team group of its own project, or of No project WHILE it has no project; and a team's lead or member whose own project differs from the team's project under that team, with its own project as text on its row. WHILE one project is chosen, THE SYSTEM SHALL show the row of another project, or the No project group, only above a shown agent row, and SHALL count in it only the agents of the project choice. Each agent row SHALL show the agent's name, "CEO", "lead", or "temp" where it applies, its status as text with a glyph and the notes `asks permission` and `compacting` (0024/FR-020), "On hold" while the agent is on hold, or "held by" and the ancestor's name while the hold of an ancestor covers it (0007/FR-004), a Needs you mark while it has an item, and a second line with the task line and its age (0011/FR-001) followed by the last output line, or the last output line alone while it has no task text. Each project and team row SHALL show its name and, as text, the number of agents under it in the project choice, the number of them that are running, and the number of them with an item, without archived agents, and the memory mark of 0101/FR-006 WHILE it applies. The tree SHALL show each change of these values within 2 seconds. (modified by 0044, 0098, 0101)

Words around these entries that follow them when this change ships: in office-scene the note "Floors are numbered by team creation time"; in organization-view A-3 ("the floor order of 0032"); in office-furniture the row "Wall board" of the table of terms, and the edge cases "The back wall holds fewer than 2 window strips" and "A change of width adds or removes a window strip".

### PRESERVED

- **PB-1:** The project choice and the search show the same agents and floors as before, and a floor keeps the number that it has in the whole building (0005/FR-007). A frame goes with its last floor.
- **PB-2:** The CEO floor stays on top and stays in view under the same conditions (0005/FR-003). The No team floor stays at the bottom with the number 0.
- **PB-3:** The building is one tab stop, and the keys of 0005/FR-008 and Next waiting go through the desks from the top floor down. They only follow the new order of the floors.
- **PB-4:** A floor keeps its furniture when it moves or gets another number (0064/FR-002, 0064/SC-003).
- **PB-5:** The props stay out of the accessibility tree (0064/FR-006, 0064/SC-008). The board is one of them; the caption holds the same facts.
- **PB-6:** The building stores nothing and needs no new data from the server (0032/PB-4).

## User experience

- **Office view, wide:** a softly tinted ground with round corners under each project group, inside the margin that the floors have today, so no floor gets narrower. It lies behind the drawing and changes no color of it. The label is a small header at the top of the ground, at the left. The label is cut with an ellipsis when it is wider than its frame or its list, and its tooltip has the full name.
- **The higher wall:** a team floor with a board gets about 46 CSS px taller. The CEO floor, the No team floor, and every floor of a narrow window keep their height.
- **Office view, narrow:** the same frame. No board. The caption cuts the names.
- **Floors list:** the label as a small heading over the rows of its group.
- **States:** one project only: one frame. A team without a project: a plain floor below the last frame, with no label. No project in the office: no frame at all. A search with one hit: one frame with one floor. No team at all: no frame.
- **Keyboard and focus:** nothing new to reach; FR-002 and FR-006.
- **Accessibility:** FR-002. Heading levels stay. The contrast of the label, and of the other texts that stand on the ground, is at least 4.5:1, in both themes. The ground is quiet, since the label and the group name carry the meaning; in a forced-colors mode the frame is a border.

## Success criteria

- **SC-001:** With 3 teams in one project, 1 in a second, and 1 without a project, created in mixed order, the Office view and the Floors list show the same order, the same 2 groups, and below them one plain floor, in 10 of 10 samples; and a reader who gets one still picture of the building and no other word names the project of 4 of 4 teams and the 1 team that has none.
- **SC-002:** After a new team, a deleted team, a team that moves to another project, and a renamed project, the floors have the numbers of 0005/FR-003 without a gap, and the focus is on the same desk (4 of 4).
- **SC-003:** With a team name and a project name of 60 letters each, in a window 360, 700, and 1200 CSS px wide, the caption shows a part of both names and the full number of the Needs you items, on one line (3 of 3).
- **SC-004:** On a computer that has fonts for these scripts, the names "Ödeme ve Şifre", "İğde Bahçesi", a Chinese name, and an Arabic name each show on the board with 0 empty boxes and in the right direction of reading (4 of 4), and the app holds 0 font files more than before.
- **SC-005:** With 30 agents on 10 name boards, 0064/SC-006 holds: 95 percent of the scroll frames take 17 ms or less, an idle scene draws as few frames as before, and the median frame is at most 10 percent above the value without the names. A scroll and a change of an agent's status draw 0 board texts again.
- **SC-006:** An accessibility check of the building and the Floors list finds each project group with its name and 0 board texts, and the number of tab stops is as before.
- **SC-007:** With 1 to 14 agents in a team, at every width where the back wall holds a window strip of full width, the board shows on 14 of 14 floors with 0 heads, signs, or focus marks over it, and the desks and the furniture stand where they stood in the room (difference 0 px).

## Edge cases

- Two teams were created in the same millisecond: their id decides, in the Office view and in the Organization view alike. Today only the Office view does this.
- Two projects have the same name in other letters: the order of the Organization view holds.
- A team points to a project that no longer exists: it stands as a team without a project.
- A project without a team: no frame. The Organization view shows it.
- An agent works in another project than its team: the floor follows the team. The focus card of the desk names the project of the agent, as today.
- A name holds signs of code, or marks that turn the direction of reading: it shows as plain text, and the other name and the numbers of the caption keep their places.
- The computer has no font for the letters of a name: the board shows what the caption shows, as the app does everywhere.
- The names change while the office shows (a rename): the caption, the label, and the board show the new name together.
- A floor is too narrow for a board, so its back wall holds no window strip of full width: the floor shows its window strip, and the caption holds both names.
- A window gets wider or narrower while the office shows: at the width where a board fits, all team floors get the higher wall together, and a focused desk stays in view.
- The check of 0064/FR-005 leaves out the board of one floor. No case is known on the higher wall (SC-007); it stays as a fallback: that floor keeps the higher wall and shows its window strip.
- A focused desk goes away with a deleted team: the rule of today for a desk that is gone holds.
- The group is taller than the window: its label scrolls out of view with the top of the frame, and the caption names the project on each floor.
- The project choice is on one project: its frame shows, and the numbers can have gaps, as today.

## Assumptions

- **A1:** A floor number names a place, not a team. The number is stored nowhere and no agent uses it, so nobody loses a reference when it changes.
- **A2:** The board keeps the place of a window strip, also where that is right of the middle: the middle is often behind the wall of the lead office. A wall with one strip gives it to the board, because at the usual window size, with the agent region open, there is only one; the lead room keeps its own window.
- **A3:** The owner has seen the mockup and accepted it on 2026-12-28. The writing on its boards is a drawing aid; FR-005 says how the writing looks.

## Out of scope

- Moving a floor by hand, and a color for each project.
- The project on the board of the CEO floor and of the No team floor.
- Any change of the Organization view other than the first edge case. Its No project group stays (0040/FR-001).
- A handwriting font, with the app or from the computer.
- A project label that stays in view while its group scrolls.
- Folding a project group.

## Clarifications

### Session 2026-12-28

- Q: Which part of the mockup comes into the first release? → A: All of it.
- Q: Does the board need a handwriting font? → A: No. It would be nice, but not if it needs a font of its own (FR-005).
- Q: May a floor get another number when a team is added? → A: Yes (0005/FR-003, A1).
- Q: Does the project label stay in view in a tall group? → A: No, the caption names the project (Edge cases).
- Q: How tall may the Floors list get? → A: 320 CSS px (FR-003).
- Q: May the board stand right of the middle? → A: Yes (A2).
- Q: In the real layout a head covers the board on 12 of 14 team sizes. Does the board get smaller, or the wall higher? → A: The wall gets higher, the same on all team floors of one width (FR-007).
- Q: Can a project be folded in the Office view? → A: Not in this change (Out of scope).
- Q: Do teams without a project need a "No project" label? → A: No. They stand plain, with no label and no frame (Terms, FR-001 to FR-004).
- Q: At the usual window size the wall beside the lead room has only one window. Does the board take its place? → A: Yes, approved on 2026-12-28 (0064/FR-007, A2).
- Q: The line around each project makes the view crowded. Is there a softer way? → A: Yes, a soft tinted ground without a line, in the Office view and in the Floors list (Terms, FR-001, FR-003).
