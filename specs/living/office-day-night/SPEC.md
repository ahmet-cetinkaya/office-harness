# Office day and night

## Intent

The Isometric building of [Office isometric](../office-isometric/SPEC.md) follows the time of day: a day look, a night look, and slow steps between them at dawn and dusk, or one look at all hours when the person picks it. The look is decoration only. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0092-office-day-night](../../changes/archive/0092-office-day-night/SPEC.md) (it also modified 0051/FR-008, 0051/SC-009, and the Out of scope line of 0051, which are in [Office isometric](../office-isometric/SPEC.md), and 0049/FR-001, which is in [Settings and About](../settings-and-about/SPEC.md))

## How to read this file

- An id such as `0092/FR-004` names the requirement `FR-004` of change 0092.
- When a later change modifies a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: none.

Changes of other capabilities that this file names:

- 0051, 0070, 0072: [Office isometric](../office-isometric/SPEC.md)
- 0005, 0032, 0076, 0081: [Office scene](../office-scene/SPEC.md)
- 0064, 0089: [Office furniture](../office-furniture/SPEC.md)
- 0071, 0083: [App appearance](../app-appearance/SPEC.md)
- 0049: [Settings and About](../settings-and-about/SPEC.md)

## Change 0092: A day look and a night look for the Office view

### Intent

The owner wants the Office view to feel like a real place that lives through the day. Today the scene has one light at all hours: the same sky in the windows, the same brightness, and lamps that never shine. This change gives the scene a day look and a night look that follow the local time of the person's computer: by day the windows show a quiet flat blue sky with a soft cloud; at night the rooms are darker, the windows show a dark blue sky with a few dim stars, and the floor lamps, the desk lamps, and the ceiling spots are lit and cast warm pools of light on the desks, the floor, and the walls; at dawn and dusk the scene moves slowly from one look to the other. The look is decoration: it changes no fact, no action, and no text of the Office view, keeps every contrast rule, and costs almost no drawing. The person can also keep the scene always in day or always in night.

### Terms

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

### Requirements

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

This change modified 0051/FR-008, 0051/SC-009, and 0051 Out of scope (in [Office isometric](../office-isometric/SPEC.md)), and 0049/FR-001 (in [Settings and About](../settings-and-about/SPEC.md)); those entries stay under their original ids.

### Preserved behaviors

- **0092/PB-1:** The arrangement of every floor and the desk prop set of every desk do not depend on the time: the same kinds in the same places in the day look and the night look (0064/FR-002, 0064/FR-003).
- **0092/PB-2:** The look of the phase carries no fact and no action: every plate, sign, status word, focus card, accessible name, and scene action is the same in every look, and no change of look is announced to screen readers (0005/PB-3, 0032/FR-002).
- **0092/PB-3:** The motion limits hold: with "reduce motion" on, nothing in the scene moves or flashes, and a step or a lamp switch is a still change of one frame (0005/FR-009, 0032/FR-005).
- **0092/PB-4:** The light keeps its direction and casts no shadow (0051/A16); only its strength, the sky picture, and the light pools change.
- **0092/PB-5:** The window around the scene, the header of the Office view, the Floors list, every other view, and the mascots outside the scene keep the colors of the theme and the palette at every local time.
- **0092/PB-6:** The theme choice of 0083 keeps its three choices, its default, and its saved value; the Office light choice changes no theme.
- **0092/PB-7:** The speed budgets of 0051/SC-007 to 0051/SC-010 and 0064/SC-006 hold in every look.
- **0092/PB-8:** 0051/PB-3 holds: the scene stores nothing new; the Office light is an app setting of the person beside the theme choice of 0083, not a stored value of the scene, and no office data leaves the user's machine.

### User experience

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

### Key entities

| Entity       | Represents                                           | Key attributes                                          | Identity and relationships                                                                                      |
| ------------ | ---------------------------------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Office light | The person's pick of how the scene chooses its look. | one of follow the time of day, always day, always night | One per OS user of the desktop app, beside the theme choice of 0083; not office data, not in the office backup. |
| Phase        | The part of the day of the local time.               | dawn, day, dusk, night; the step in dawn and dusk       | Computed from the local time when the scene draws; not stored.                                                  |

### Success criteria

- **0092/SC-001:** With a test clock at 12:00 and at 23:00, in the light theme and in the dark theme, stills of one team floor that holds a floor lamp and a desk lamp show 0 lit lamps at 12:00 and every lamp lit at 23:00, the night sky in every window at 23:00, and the back wall and the floor at 23:00 at most 60 percent of their luminance at 12:00 in the same theme, away from the light pools, the day sky in every window at 12:00 and the night sky with its stars at 23:00 (4 of 4 stills); in each theme, the ratio of the luminance at 23:00 to the luminance at 12:00 of every mascot is at least that of the back wall (FR-002).
- **0092/SC-002:** A test passes the contrast rules of FR-005 for the 2 themes at 12:00, at 23:00, and at every minute from 18:00 to 19:00 and from 06:00 to 07:00 (2 x 124 combinations), and finds the top, the front, and a side of a desk in 3 different shades at 23:00 in both themes.
- **0092/SC-003:** With "reduce motion" on, a test clock that runs from 17:55 to 19:05, 30 agents, and no other change, the scene draws exactly 60 frames: one in each minute from 18:00 to 18:59, the lamps switching in the frame of 18:30, the frame of 18:59 showing the night look, and 0 frames from 17:55 to 17:59 and from 19:00 to 19:05; 0051/SC-009 passes as modified.
- **0092/SC-004:** With the window hidden at 12:00 and shown again after the test clock moves to 23:00, the first frame shows the night look, and the scene draws no frame of a dusk step.
- **0092/SC-005:** An e2e test at 12:00 picks "Always night" and finds the night look within 1 second, reloads and finds it still, picks "Follow the time of day" and finds the day look again, with the theme choice unchanged.
- **0092/SC-006:** In an office of 3 teams, the kinds and places of all room props and desk props at 12:00 equal those at 23:00 on every floor (PB-1).
- **0092/SC-007:** In 4 stills of one team floor (2 themes at 12:00 and at 23:00), every window pane at 12:00 shows the sky of FR-009 and is not black, in both themes, and at 23:00 shows stars, and the pane at 23:00 is darker than at 12:00 in the same theme; each window shows at most one cloud at 12:00, at least 1.3:1 against its sky in both themes, and 3 to 5 stars at 23:00; and the flat sky has a lower contrast against the back wall than the mascot has (4 of 4 stills).
- **0092/SC-008:** In the 2 stills at 23:00, the brightest floor pixel of a light pool is at least 1.25 times as luminous as the floor away from every pool, and in the 2 stills at 12:00 no pixel of the floor is lit by a pool (FR-010).
- **0092/SC-009:** The test of SC-002 also holds with the brightest light pool behind each item on the scene, the sleep sign carries its own dark rim so that it reads over the sky picture, and the ink `--acc-ring` meets at least 3:1, with a target of 4.5:1, against the floor of each theme in the day look, in the night look, and under the brightest pool; one still each shows the Needs you ring in the light theme by day, and in the dark theme by day and by night (FR-012).

### Edge cases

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

### Assumptions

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

### Out of scope

- Sunrise and sunset by location or by season, weather, and a sun or a moon in the windows.
- A change of the app theme by the time of day; the theme follows only the theme choice of 0083.
- Lamps that follow an agent's status, cast shadows, and a drawn ceiling fixture: the ceiling spots show only as light pools.
- Characters that act out the time of day, such as a yawn at night, and any new animation.
- New lamps or new props for the night; the props of 0064 stay as they are.
- A free time range for the phases, or a free choice of colors.
- Split: proposed 0092a "The scene follows the time of day" (US1, US2) and 0092b "The Office light setting" (US3), because the setting touches the Settings view of another capability; kept as one because the setting is one small card that follows the pattern of the theme choice of 0083, and the change holds 8 requirements.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split from the office isometric spec.

- 0092-office-day-night - 2026-12-20
- split - 2026-12-27 - from `specs/living/office-isometric/SPEC.md` (capability `office-isometric`)
