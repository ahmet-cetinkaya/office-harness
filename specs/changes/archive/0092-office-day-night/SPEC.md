---
status: shipped
shape: full
capability: office-isometric
supersedes:
approved_by: owner
approved_at: 2026-12-20
---

# 0092: A day look and a night look for the Office view

## Intent

The owner wants the Office view to feel like a real place that lives through the day. Today the scene has one light at all hours: the same sky in the windows, the same brightness, and lamps that never shine. This change gives the scene a day look and a night look that follow the local time of the person's computer: by day the windows show a quiet flat blue sky with a soft cloud; at night the rooms are darker, the windows show a dark blue sky with a few dim stars, and the floor lamps, the desk lamps, and the ceiling spots are lit and cast warm pools of light on the desks, the floor, and the walls; at dawn and dusk the scene moves slowly from one look to the other. The look is decoration: it changes no fact, no action, and no text of the Office view, keeps every contrast rule, and costs almost no drawing. The person can also keep the scene always in day or always in night.

## Context

- The scene is lit by one fixed light from above and in front and a soft light from all sides, with no cast shadows (0051/A16, 0051/FR-008). Its colors come from the light theme or the dark theme; the palette of 0071 and 0083 does not change them (0083/PB-2).
- The plates, their signs, the Needs you signs, the focus card, and the focus mark are drawn over the scene and follow the theme (0032, 0033/FR-007).
- The scene draws no frame while nothing changes and no animation runs, and none while the window is hidden (0051/FR-007, 0051/SC-009).
- A room prop or a desk prop does not change with the time, and only its shades change with the theme (0051/FR-008 as modified by 0064). The floor lamp is a room kind and the desk lamp a desk kind of 0064; not every desk has a desk lamp.
- The laptop of a working agent shows the light of its screen (0089/FR-007).
- The theme choice "Match system", "Light", or "Dark" is in the Appearance group of Settings (0083/FR-005).

## Terms

| Term           | Meaning                                                                                                                                                                                                |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Local time     | The time of day on the clock of the computer that shows the window, in that computer's time zone.                                                                                                      |
| Phase          | One of four parts of the day: dawn from 06:00 to 07:00, day from 07:00 to 18:00, dusk from 18:00 to 19:00, and night from 19:00 to 06:00 local time. Each phase starts at its first minute.            |
| Day look       | The scene in full light, with the day sky picture in the windows, every fixture unlit, and no light pool.                                                                                              |
| Night look     | The scene with less light on its rooms, the night sky picture in the windows, and every fixture lit, with its light pools on the desks, the floor, and the walls.                                      |
| Step           | One of 60 changes of the scene's light in dawn or dusk: in minute m of the phase (m from 0 to 59), the scene shows step m + 1, and step 60 is the look of the phase after.                             |
| Lamp           | A floor lamp or a desk lamp of 0064.                                                                                                                                                                   |
| Fixture        | A lamp, or a ceiling spot, which is a light over a desk that the scene shows only as its light pools.                                                                                                  |
| Light pool     | The warm patch of light that a lit fixture casts on a desk, the floor, or the back wall.                                                                                                               |
| Sky picture    | The picture in the windows: one flat muted blue, with at most one soft cloud in a window by day and a few dim stars at night, and the mix of both in dawn and dusk.                                    |
| Office light   | The person's choice of how the scene picks its look: "Follow the time of day", "Always day", or "Always night".                                                                                        |
| Contrast items | The plate text, the text of the floor signs and any other text drawn in the scene, the plate signs and the Needs you signs of 0032, the focus mark, the sleep sign, and the signal of 0081.            |
| Behind         | For a contrast item: every scene color that can lie directly behind it in that look and step, such as a wall, a floor, a sky picture with its clouds and stars, a lamp shade, a light pool, or a desk. |

## User stories

### US1: The office follows the time of day (Priority: P1)

Why P1: it is the owner's request, and it delivers the whole effect without a setting. Independent test: set the computer's clock to noon, then to 23:00, and look at the Office view in each theme.

- S1: Given the local time is 12:00, when the Office view shows, then the scene shows the day look: the day sky in the windows and every lamp unlit.
- S2: Given the local time is 23:00, when the Office view shows, then the scene shows the night look: darker rooms, the night sky in the windows, and every floor lamp and desk lamp lit.
- S3: Given the local time is 18:00 and the Office view shows, when the hour of dusk passes, then the light of the scene goes down in small steps, the lamps come on once at 18:30, and at 19:00 the scene shows the night look.
- S4: Given the night look in the dark theme, when the person changes to the light theme, then the scene shows the night look of the light theme, not the day look.

### US2: Text and signs stay readable at night (Priority: P1)

Why P1: a darker scene must not make a plate, a status, or a sign harder to read. Independent test: check the contrast of every contrast item in the day look, the night look, and every step of dusk, in both themes.

- S1: Given the night look, when the person reads a plate, then its name and status show with at least 4.5:1, as in the day look.
- S2: Given the night look, when an agent has a Needs you item or sends a signal of 0081, then its signs and its signal show with at least 3:1 against the scene behind them.
- S3: Given the dark theme in the day look or in the night look, when an agent has a Needs you item, then its ring shows in a pale amber that holds at least 3:1 against the floor, and the ring of the light theme keeps its dark brown.

### US3: The person keeps the scene in day or in night (Priority: P2)

Why P2: some people find a dark scene at night tiring, and some work at night and want a fixed look. Independent test: pick each Office light choice and restart.

- S1: Given Settings, when the person opens Appearance, then an "Office light" card shows "Follow the time of day", "Always day", and "Always night", with "Follow the time of day" selected when no choice is saved.
- S2: Given the local time is 12:00, when the person picks "Always night", then the scene shows the night look within 1 second and keeps it after a restart.
- S3: Given "Always day" or "Always night", when the person picks "Follow the time of day", then the scene shows the look of the current phase within 1 second.

### US4: The windows show the sky (Priority: P1)

Why P1: the owner asked for it after the first stills; the color of the panes of the first build said little about the time. Independent test: look at the Office view at 12:00 and at 23:00 in each theme.

- S1: Given the local time is 12:00, when the Office view shows, then every window shows a flat pale blue sky with at most one soft cloud, in the light theme and in the dark theme.
- S2: Given the local time is 23:00, when the Office view shows, then every window shows a flat dark blue sky with a few dim stars.
- S3: Given the dark theme and the local time is 12:00, when the Office view shows, then no window is black.

### US5: The night office lights itself (Priority: P1)

Why P1: the owner found the night office too dark. Independent test: look at one team floor at 23:00 and at 12:00 in each theme.

- S1: Given the local time is 23:00, when the Office view shows, then the floor lamps, the desk lamps, and the ceiling spots cast warm light pools on the desks, the floor, and the walls, besides the starlight of the windows.
- S2: Given the local time is 12:00, when the Office view shows, then no light pool shows and the room is lit by the day light alone.

## Requirements

### ADDED

- **0092/FR-001** (US1): WHILE the Office light is "Follow the time of day", THE SYSTEM SHALL show the scene in the look of the phase of the local time: the day look in the day phase, the night look in the night phase, and the step of the current minute in dawn and dusk; WHILE it is "Always day" or "Always night", THE SYSTEM SHALL show the day look or the night look at every local time; and IF a system forced-colors mode is on, THEN THE SYSTEM SHALL show the day look, whatever the Office light; and WHEN a forced-colors mode turns on or off while the scene shows, THE SYSTEM SHALL show the look that applies within 1 second.
- **0092/FR-002** (US1): WHILE the scene shows the night look, THE SYSTEM SHALL show the rooms darker than in the day look of the same theme, with the back wall and the floor, away from every light pool, at most 60 percent of their day look luminance, the night sky picture in every window, and every floor lamp and desk lamp lit, with its shade brighter than in the day look, and the light pools of 0092/FR-010; and SHALL show the laptop light of 0089/FR-007 only on the laptops of working agents, as in the day look; and SHALL keep, for each mascot, the ratio of its night look luminance to its day look luminance at least the same ratio of the back wall, so that no mascot looks like the faded mascot of a stopped or archived agent (0076).
- **0092/FR-003** (US1): WHILE the Office light is "Follow the time of day", no forced-colors mode is on, and the phase is dawn or dusk, THE SYSTEM SHALL change the light of the rooms and the sky of the windows from the look of the phase before to the look of the phase after in the 60 steps of the phase, one step at the start of each minute, each step drawn in one frame with no fade and no flash; and SHALL switch every lamp and every light pool on in the frame of the step of 18:30 and off in the frame of the step of 06:30, all lamps and pools in that one frame.
- **0092/FR-004** (US1): THE SYSTEM SHALL apply the look of the phase on top of the theme: each theme has its own day look and night look, a change of theme keeps the phase, a change of phase keeps the theme, and the palette of 0071 and 0083 changes neither look; the sky picture is the same in both themes (0092/FR-011).
- **0092/FR-005** (US2): THE SYSTEM SHALL keep, in the day look, the night look, and every step, in the light theme and in the dark theme, a contrast of at least 4.5:1 for the plate text and the text drawn in the scene, and of at least 3:1 for the other contrast items, against every color behind them (Terms, Behind), and SHALL show the top, the front, and the sides of every solid object in different shades (0051/FR-008).
- **0092/FR-006** (US1): WHEN the window shows again after it was hidden, THE SYSTEM SHALL show the look of the current local time in the first frame that it draws; WHEN the computer wakes from sleep, the clock of the computer is set, or the time zone changes while the window shows, THE SYSTEM SHALL show the look of the new local time within 1 minute; and in both cases SHALL draw no frame of a step that it missed.
- **0092/FR-007** (US3): THE SYSTEM SHALL show in the Appearance group of Settings, after "Theme", an "Office light" card with a group of three choices, "Follow the time of day", "Always day", and "Always night", the current choice selected, one stop in the Tab order, and the arrow keys moving the choice.
- **0092/FR-008** (US3): WHEN the person picks an Office light choice, THE SYSTEM SHALL show its look within 1 second without a restart and save the choice for this OS user; WHEN the app starts, THE SYSTEM SHALL show the saved choice from the first frame of the scene; IF no valid choice is saved, THEN THE SYSTEM SHALL use "Follow the time of day"; IF the save fails, THEN THE SYSTEM SHALL keep the choice for this session and show "Could not save the office light. It applies until you close the app." on the card.
- **0092/FR-009** (US4): THE SYSTEM SHALL draw in every window pane a sky picture that the app draws itself, with no image file and no new dependency: one flat muted blue for each theme and look, with no gradient: in the day look a pale blue of low saturation with at most one soft cloud in each window, soft but plain to see at normal size, at least 1.3:1 against the sky, and no cloud in some windows; in the night look a dark blue with 3 to 5 small dim stars of one color in each window, apart from each other; and in each step of dawn and dusk the mix of both, with the clouds gone by step 30 and the stars showing after it; the picture SHALL stand out against the back wall less than a mascot does; and the picture SHALL NOT move, flash, or twinkle, so it needs no frame of its own and holds under "reduce motion" (0092/PB-3). The sleep sign of 0032 in the scene SHALL carry a dark rim, so that it reads over a pane as over a floor.
- **0092/FR-010** (US5): WHILE the lamps are lit (the night look, and the steps after the lamp switch of 18:30 until the switch of 06:30), THE SYSTEM SHALL light every fixture of the floor, which is every floor lamp, every desk lamp, and one ceiling spot over every desk, and SHALL show their warm light as light pools: a pool on the floor round each floor lamp and in front of each desk, a pool on the top of each desk, and a pool on the back wall behind each floor lamp and each desk, every pool brighter than the same place without it, drawn under the objects that stand on it, so that no pool lies over a mascot, a laptop, or a prop; and WHILE the lamps are unlit, THE SYSTEM SHALL show no pool, so that the room is lit by the day light alone.
- **0092/FR-011** (US4): THE SYSTEM SHALL show the day sky picture of 0092/FR-009 in the windows of the dark theme in the day look, with no black pane, and the night sky picture and the light pools of 0092/FR-010 in the dark theme in the night look, as in the light theme.
- **0092/FR-012** (US2): THE SYSTEM SHALL draw the Needs you ring and its badge with the ink `--acc-ring`: `#452800` in the light theme, and in the dark theme a pale amber of the same hue family, `#fff0cc`, each with a contrast of at least 3:1 against the floor of its theme in the day look, in the night look, in every step, and under the brightest light pool.

### MODIFIED

- **0051/FR-008** (0051 US1; 0064 US1, US2, US3; 0092 US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw every object of the scene (the floors, the walls, the windows, the desks, the chairs, the laptops, the shelves and their books, the plants, the picture, the mascots, and the room props and desk props of 0064) as a solid object, lit by one fixed light so that its top, its front, and its sides show in different shades, in the light theme and in the dark theme, in the day look and in the night look (0092/FR-002); and SHALL draw no object as a flat picture or as a picture that turns to face the viewer, except the sleep sign of 0032, the eyes of a mascot on a thin panel on its face, and the marks painted on a solid object. In addition, for the props of 0064, THE SYSTEM SHALL show a room prop that hangs on a wall with at least its front and one edge in different shades, which for such a prop takes the place of the top, front, and sides of the rule above because a thin object on a wall shows little of its top and sides, and which changes that rule for no other object; SHALL show on no prop a logo, a wordmark, a brand, or a readable word; SHALL ship no image or model file for a prop that is taken from another party; SHALL animate no prop: a prop does not move, flash, or change with an agent's status, a Needs you item, the pointer, or keyboard focus, its shades change only with the theme and the look (0092/FR-001), and a lamp changes only between lit and unlit, only when the look changes (0092/FR-001); SHALL draw no frame because of a prop while nothing else changes (FR-007); and IF a prop cannot be made, THEN THE SYSTEM SHALL leave that prop out and leave the rest of the scene unchanged. (modified by 0064; modified by 0092: "change with the time" is removed from the list of what a prop does not change with, and the shades and the lamps follow the look of the phase)
- **0051/SC-009:** With 30 agents and no change, and with the window visible, the scene draws 0 frames in 10 seconds with "reduce motion" on, and at most 12 frames per second with it off, in the day phase and in the night phase; in dawn and in dusk, while the Office light is "Follow the time of day" and no forced-colors mode is on, it draws at most 1 frame per minute more than in the day phase, and otherwise no more than in the day phase; with the window hidden it draws 0 frames in 10 seconds; and 0032/SC-006 and 0005/SC-007 pass in the Isometric style. (modified by 0092: the phases of the day are named, and a step of dawn or dusk may add 1 frame per minute while the scene follows the time of day)
- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, the light of the office, and the colors of the app icon and the window.", with Theme, Office light, and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0083; modified by 0092: the Office light card is added after Theme, and the description of Appearance names the light of the office)

### PRESERVED

- **0092/PB-1:** The arrangement of every floor and the desk prop set of every desk do not depend on the time: the same kinds in the same places in the day look and the night look (0064/FR-002, 0064/FR-003).
- **0092/PB-2:** The look of the phase carries no fact and no action: every plate, sign, status word, focus card, accessible name, and scene action is the same in every look, and no change of look is announced to screen readers (0005/PB-3, 0032/FR-002).
- **0092/PB-3:** The motion limits hold: with "reduce motion" on, nothing in the scene moves or flashes, and a step or a lamp switch is a still change of one frame (0005/FR-009, 0032/FR-005).
- **0092/PB-4:** The light keeps its direction and casts no shadow (0051/A16); only its strength, the sky picture, and the light pools change.
- **0092/PB-5:** The window around the scene, the header of the Office view, the Floors list, every other view, and the mascots outside the scene keep the colors of the theme and the palette at every local time.
- **0092/PB-6:** The theme choice of 0083 keeps its three choices, its default, and its saved value; the Office light choice changes no theme.
- **0092/PB-7:** The speed budgets of 0051/SC-007 to 0051/SC-010 and 0064/SC-006 hold in every look.
- **0092/PB-8:** 0051/PB-3 holds: the scene stores nothing new; the Office light is an app setting of the person beside the theme choice of 0083, not a stored value of the scene, and no office data leaves the user's machine.

## User experience

**Flow:** The person opens the Office view at any hour and sees the look of the local time. Nothing needs a click. In Settings, Appearance, the Office light card comes after the Theme card; a pick applies at once, with no Save button.

**Visible states:**

| State                         | What the person sees                                                                                                                                                                     | Covered by               |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------ |
| Day                           | Full light, the flat pale blue sky with a soft cloud in the windows, lamps unlit, no light pool.                                                                                         | FR-001, US1/S1           |
| Night                         | Darker rooms, the dark blue sky with a few dim stars in the windows, every lamp lit with its warm light pools on the desks, the floor, and the walls, the lit laptops of working agents. | FR-002, US1/S2           |
| Dawn or dusk                  | The light changes in small steps over the hour; the lamps switch once, at the half hour.                                                                                                 | FR-003, US1/S3           |
| Theme changed                 | The same phase in the new theme.                                                                                                                                                         | FR-004, US1/S4           |
| Back after a hidden window    | The look of the current time at once, with no catch-up of missed steps.                                                                                                                  | FR-006                   |
| Office light choice shown     | Three choices, the current one selected.                                                                                                                                                 | FR-007, US3/S1           |
| Office light applied          | The picked look, or the look of the time for "Follow the time of day".                                                                                                                   | FR-008, US3/S2, US3/S3   |
| Office light save failed      | The look applies, with "Could not save the office light. It applies until you close the app."                                                                                            | FR-008                   |
| Preparing text or error shows | No scene, so no look; the Preparing text and the error of 0070 and 0072 are unchanged.                                                                                                   | 0070/FR-005, 0051/FR-005 |

**Accessibility:** the contrast rules of FR-005 hold for both themes and every look and step. The Office light choices are native radio buttons in a group named "Office light": one Tab stop, the arrow keys, and the selected state for assistive technology. The look is decoration and is not announced. A system forced-colors mode shows the day look (Edge cases).

## Key entities

| Entity       | Represents                                           | Key attributes                                          | Identity and relationships                                                                                      |
| ------------ | ---------------------------------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Office light | The person's pick of how the scene chooses its look. | one of follow the time of day, always day, always night | One per OS user of the desktop app, beside the theme choice of 0083; not office data, not in the office backup. |
| Phase        | The part of the day of the local time.               | dawn, day, dusk, night; the step in dawn and dusk       | Computed from the local time when the scene draws; not stored.                                                  |

## Success criteria

- **0092/SC-001:** With a test clock at 12:00 and at 23:00, in the light theme and in the dark theme, stills of one team floor that holds a floor lamp and a desk lamp show 0 lit lamps at 12:00 and every lamp lit at 23:00, the night sky in every window at 23:00, and the back wall and the floor at 23:00 at most 60 percent of their luminance at 12:00 in the same theme, away from the light pools, the day sky in every window at 12:00 and the night sky with its stars at 23:00 (4 of 4 stills); in each theme, the ratio of the luminance at 23:00 to the luminance at 12:00 of every mascot is at least that of the back wall (FR-002).
- **0092/SC-002:** A test passes the contrast rules of FR-005 for the 2 themes at 12:00, at 23:00, and at every minute from 18:00 to 19:00 and from 06:00 to 07:00 (2 x 124 combinations), and finds the top, the front, and a side of a desk in 3 different shades at 23:00 in both themes.
- **0092/SC-003:** With "reduce motion" on, a test clock that runs from 17:55 to 19:05, 30 agents, and no other change, the scene draws exactly 60 frames: one in each minute from 18:00 to 18:59, the lamps switching in the frame of 18:30, the frame of 18:59 showing the night look, and 0 frames from 17:55 to 17:59 and from 19:00 to 19:05; 0051/SC-009 passes as modified.
- **0092/SC-004:** With the window hidden at 12:00 and shown again after the test clock moves to 23:00, the first frame shows the night look, and the scene draws no frame of a dusk step.
- **0092/SC-005:** An e2e test at 12:00 picks "Always night" and finds the night look within 1 second, reloads and finds it still, picks "Follow the time of day" and finds the day look again, with the theme choice unchanged.
- **0092/SC-006:** In an office of 3 teams, the kinds and places of all room props and desk props at 12:00 equal those at 23:00 on every floor (PB-1).
- **0092/SC-007:** In 4 stills of one team floor (2 themes at 12:00 and at 23:00), every window pane at 12:00 shows the sky of FR-009 and is not black, in both themes, and at 23:00 shows stars, and the pane at 23:00 is darker than at 12:00 in the same theme; each window shows at most one cloud at 12:00, at least 1.3:1 against its sky in both themes, and 3 to 5 stars at 23:00; and the flat sky has a lower contrast against the back wall than the mascot has (4 of 4 stills).
- **0092/SC-008:** In the 2 stills at 23:00, the brightest floor pixel of a light pool is at least 1.25 times as luminous as the floor away from every pool, and in the 2 stills at 12:00 no pixel of the floor is lit by a pool (FR-010).
- **0092/SC-009:** The test of SC-002 also holds with the brightest light pool behind each item on the scene, the sleep sign carries its own dark rim so that it reads over the sky picture, and the ink `--acc-ring` meets at least 3:1, with a target of 4.5:1, against the floor of each theme in the day look, in the night look, and under the brightest pool; one still each shows the Needs you ring in the light theme by day, and in the dark theme by day and by night (FR-012).

## Edge cases

| Case                                                                   | Kind         | Required behavior                                                                                                                   |
| ---------------------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------- |
| The clock changes for daylight saving time.                            | Boundary     | The scene shows the look of the new local time within 1 minute; a repeated or skipped hour is no error (FR-006).                    |
| The person changes the time zone while the scene shows.                | Concurrent   | As above: the look of the new local time within 1 minute, with no catch-up of steps (FR-006).                                       |
| The computer sleeps over dusk and wakes at night.                      | Boundary     | The night look within 1 minute of the wake (FR-006).                                                                                |
| The window stays hidden or minimized across a step or the lamp switch. | Boundary     | No frame while hidden (0051/FR-007); the current look when it shows (FR-006).                                                       |
| The scene shows in two windows at once.                                | Concurrent   | Both show the same look, as both read the same clock; each window may draw its step in a different second of the same minute.       |
| "Reduce motion" turns on or off during dusk.                           | Concurrent   | The steps go on as before; a step is a still change, not motion (PB-3).                                                             |
| A system forced-colors mode is on.                                     | Boundary     | The scene shows the day look, whatever the Office light, so a dark scene does not fight the system colors around it (FR-001).       |
| A system forced-colors mode turns on or off while the scene shows.     | Concurrent   | The scene shows the look that applies within 1 second (FR-001).                                                                     |
| An unknown, empty, or unreadable saved Office light value.             | Invalid      | "Follow the time of day", with no error (FR-008).                                                                                   |
| The Office light cannot be saved.                                      | Failure      | The pick applies for this session, and the card shows the message of FR-008.                                                        |
| A floor has no lamp.                                                   | Empty        | The night look shows its darker rooms, its night sky, and the light pools of its ceiling spots; no lamp is added (PB-1).            |
| The Preparing text or the error shows in place of the scene.           | Boundary     | Nothing to light; the Floors list and the error are unchanged (0070/FR-005, 0051/FR-005).                                           |
| The window is not connected to the office server.                      | Unauthorized | The Office light applies from the saved value at launch, as the theme choice does; only the Settings card needs a connected window. |

## Assumptions

A1, A2, A4, A5, A7, and A8 are owner decisions of 2026-12-20, and A6 was changed by the owner review of 2026-12-20 (Clarifications); A3 is an accepted assumption, confirmed by the reviewer as owner proxy on 2026-12-20 (Open questions).

- **A1** The local time of the computer that shows the window sets the phase, not the time of the office server or of an agent's computer: the look is for the person who looks at it.
- **A2** The phases use fixed hours (dawn 06:00 to 07:00, day 07:00 to 18:00, dusk 18:00 to 19:00, night 19:00 to 06:00), the same all year and everywhere. Sunrise and sunset by place would need the person's location, which office-harness does not ask for and does not send anywhere (0005/PB-5).
- **A3** The look applies on top of the theme (FR-004): the light theme has a light day and a darker night, and the dark theme a dark day and a darker night. The look never changes the theme, and the palette of 0071 and 0083 changes neither look.
- **A4** Dawn and dusk last one hour each and change in 60 steps, one per minute, each drawn in one frame with no fade, so each step is too small to notice and the scene draws at most one extra frame per minute. The lamps switch once per phase, at 18:30 and at 06:30.
- **A5** Every lamp is lit at night, whatever the status of the agent at its desk: the status shows on the plate and the laptop, and a lamp that followed the status would add a second meaning to a decoration (0032 Terms, Character). The laptops keep the light of 0089/FR-007, only for working agents.
- **A6** The sky in a window is a picture that the app draws itself, with no image file: a flat muted blue with a soft cloud by day and a few dim stars at night, with no gradient, sun, moon, or weather, quiet enough that it does not draw the eye. The owner review of 2026-12-20 asked for a sky picture in place of the plain color of the first design, and the review of 2026-12-22 asked for this plainer one.
- **A7** The default Office light is "Follow the time of day", because the owner asked for it; a person who dislikes it picks "Always day".
- **A8** The Office light is stored per OS user beside the theme choice and is not office data, as for the theme choice of 0083.
- **A9** The night look darkens the rooms by at least 40 percent luminance (FR-002); the plan picks the colors of each look in each theme within FR-002 and FR-005, and the owner reviews stills before approval of the design.

## Out of scope

- Sunrise and sunset by location or by season, weather, and a sun or a moon in the windows.
- A change of the app theme by the time of day; the theme follows only the theme choice of 0083.
- Lamps that follow an agent's status, cast shadows, and a drawn ceiling fixture: the ceiling spots show only as light pools.
- Characters that act out the time of day, such as a yawn at night, and any new animation.
- New lamps or new props for the night; the props of 0064 stay as they are.
- A free time range for the phases, or a free choice of colors.
- Split: proposed 0092a "The scene follows the time of day" (US1, US2) and 0092b "The Office light setting" (US3), because the setting touches the Settings view of another capability; kept as one because the setting is one small card that follows the pattern of the theme choice of 0083, and the change holds 8 requirements.

## Clarifications

- Q (OQ-1): Which clock and which hours set the phase? → A: The local clock of the computer that shows the window, with fixed hours: dawn 06:00 to 07:00, day 07:00 to 18:00, dusk 18:00 to 19:00, and night 19:00 to 06:00 (Terms, Phase; A1, A2; FR-001). Owner decision, 2026-12-20.
- Q (OQ-3): Smooth or stepped change at dawn and dusk? → A: A gradual change over one hour, in 60 steps of one minute, each step drawn in one frame with no fade; the lamps switch once, on at 18:30 and off at 06:30 (Terms, Step; A4; FR-003). Owner decision, 2026-12-20.
- Q (OQ-4): Can the person turn it off or pin a look? → A: Yes: an "Office light" card after "Theme" in Appearance, with "Follow the time of day" (default), "Always day", and "Always night", saved per OS user (A7, A8; FR-007, FR-008). Owner decision, 2026-12-20.
- Q (OQ-5): Do the lamps follow the agent's status at night? → A: No: every floor lamp and desk lamp is lit at night, and the laptops show their light as in 0089/FR-007, only for working agents (A5; FR-002). Owner decision, 2026-12-20.

### Owner review 2026-12-20

The owner looked at the stills of the first build and asked for four changes. They are decisions of the owner and they change this spec as follows.

1. "Windows show the sky. By day: a sky picture (soft blue sky, light clouds), not a flat sky color. By night: a starry night sky behind the glass." → FR-009, A6, US4, SC-007.
2. "The night office is too dark. Light it with its own fixtures: spot lights, desk lamps and ceiling lamps / lamp shades cast warm light pools on desks, floor and walls, together with the starlight from the windows. By day the room is fully lit by natural light." → FR-010, FR-002 and FR-003 as changed, US5, SC-008, Out of scope as changed.
3. "Dark theme by day: the windows are still black, so nothing says it is day. Fix it: the dark theme day look shows the day sky in the windows too (and the dark theme night shows the starry sky and the lamp light, same as the light theme)." → FR-011, US4/S3, SC-007.
4. "Needs you ring: the owner likes the new light theme ring (#452800). He asks for the same treatment in the dark theme so the ring is clearly visible there too: pick the dark theme ring ink in the same hue family that is clearly visible on the dark day and dark night floors, meet at least 3:1 against both floors (prefer higher), and show it in a still." → FR-012, US2/S3, SC-009.

### Owner review 2026-12-22

The owner looked at the stills of the second build and did not approve the sky in the windows. It changes this spec as follows.

- "The picture in the glass must be plainer. When I look at the scene it draws more attention than anything else; you must fix this. A plain sky: a slight cloud over a flat color, or a few stars at night, would be enough." → FR-009, A6, US4, SC-007, the Sky picture term. It replaces the gradient, the bright clouds, and the dense stars of point 1 above.

The owner looked at the third stills and accepted them but for one thing: "Only in the light theme by day the cloud cannot be seen at all; with that fixed, this is done." → FR-009 and SC-007: a day cloud is at least 1.3:1 against its sky.

## Open questions

None open. The owner kept the recommended answer of OQ-2 and OQ-6 as accepted assumptions on 2026-12-20, and the reviewer confirmed both as owner proxy on 2026-12-20; a later change can still revise them.

- **OQ-2: How does the look work with the Light and Dark themes?** Accepted assumption A3, confirmed by the reviewer as owner proxy on 2026-12-20: on top of the theme, each theme with its own day look and night look, and the palette of 0071 and 0083 changes neither (FR-004). Reason: it keeps the Light choice of the person at night and keeps one source for the palette. Alternatives not taken: night always shows the dark scene, which makes the scene ignore the person's Light choice at night; or day and night only in one theme.
- **OQ-6: How much detail in the window sky?** Accepted assumption A6, confirmed by the reviewer as owner proxy on 2026-12-20: a plain sky color per look and step. Reason: no extra art and fewer contrast cases, for no added fact. Alternative not taken: stars and a moon at night, more art to draw and check for contrast, with no added fact. Revised by the owner review of 2026-12-20: the sky is a picture with clouds by day and stars at night, without a moon (A6, FR-009). Revised by the owner review of 2026-12-22: a flat color with a soft cloud or a few dim stars.

## Deviations
