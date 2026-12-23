---
status: shipped
shape: full
capability: office-isometric
supersedes: 0051/FR-001, 0051/FR-005, 0051/FR-006, 0051/SC-001, 0051/SC-003, 0051/SC-005, 0051/SC-011, 0051/PB-1, 0051/PB-3, 0051/A1, 0051/A4, 0051/A5, 0051/A9, 0051/A12
approved_by: owner (independent spec review PASS at 15158c3)
approved_at: 2026-12-14T12:42:17Z
---

# 0070: The Isometric office is the only office view

## Intent

The owner wants one office view: the Isometric building, the 3D scene of 0051. Today the header of the Office view has a style control with the choices Isometric and Flat, and the app stores the choice. This change removes that choice. The Flat building stays only as the fallback for a computer where the scene cannot show, and it never shows without a message that says why and what the user can do.

## Context

- This change alters the capability `office-isometric` ([living spec](../../../living/office-isometric/SPEC.md)), which change 0064 split from `office-scene`. It changes the entries of 0051 about the style control, the stored style choice, the default style, the Flat style, and the fallback. It does not change the scene itself, the mascots, the props of 0064, or the layout and the characters of the Flat building.
- The term "Unavailable" is modified below: the scene cannot start on this computer (now also when the Preparing state reaches its limit of 10 seconds, FR-005), it was lost while it showed or while it was checked, or it failed the speed check of 0051/FR-006. Each of these is a **reason**: "cannot start", "too slow", or "lost". The app knows these three reasons today, and this change adds none.
- At the ship step, the header of the living spec (the list of requirements that a later change removed) and its table of modified requirements get the rows of this change.
- Today the Unavailable notice says "The isometric view is not available" and the reason, with a "Try again" button. The app returns to the scene only through "Try again", through the new check after an update of the app, or, after a loss, the next start. It does not return by itself when the computer gives the 3D drawing back.
- Where an entry of 0051 or 0064 names more than one style ("in both styles", "in either style", "in each style", "the two styles"), it now means the scene and the Flat fallback (see the MODIFIED term Style).
- The last view of the agent panel (0003, 0031) holds the stored style choice beside the stored speed check result. This change modifies its two Last view rows in [Agent panel](../../../living/agent-panel/SPEC.md) (MODIFIED below). The ship step also merges these two rows into `specs/living/agent-panel/SPEC.md`.
- Change 0064 (furniture, in progress) splits this living spec when it ships: the entries of 0051 and 0064 move to a new capability `office-isometric` (0064 Clarifications). Qualified IDs do not change, so the deltas below hold in either file (A7). No requirement of this change touches a requirement of 0064; 0064/PB-1 (the Flat building shows no prop) stays true for the fallback.
- The owner stopped change 0069 (Flat mascots) on 2026-12-14, because the Flat building is now only a fallback. Its work is not used. The fallback keeps the Flat characters of 0032 (0032/FR-001).

## Terms

| Term                                                                                                                | Meaning                                                                                                                                                                                                                              |
| ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Building, floor, desk, plate, character, focus card, Floors list, Next waiting, scene, Isometric, Flat, Unavailable | As defined in 0032 and 0051, with the MODIFIED terms below.                                                                                                                                                                          |
| Reason                                                                                                              | Why the scene is Unavailable: "cannot start", "too slow", or "lost" (FR-002).                                                                                                                                                        |
| Notice                                                                                                              | The message that shows with the Flat fallback: the reason's text of FR-002 and the "Try again" button.                                                                                                                               |
| Preparing state                                                                                                     | The text "Preparing the 3D office." in place of the building, with no building, while the app has not yet read the stored check result and its own version, or while the check of 0051/FR-006 runs, for at most 10 seconds (FR-005). |
| Stored style value                                                                                                  | The style choice that an earlier version of the app stored in the last view: Flat, Isometric, or any other value.                                                                                                                    |

## User stories

### US1: The Office view always shows the Isometric building (Priority: P1)

Priority reason: this is the request. One view, with no control that can switch the user away from it.

Independent test: on a computer where the scene is Available, start the app once with a stored style value of Flat, once of Isometric, once with no stored value, and once with an unknown value, and look at the Office view and its header.

1. Given a stored style value of Flat from an earlier version, When the app starts and the Office view shows, Then the Isometric building shows, and the stored project choice, selected agent, and agent tab are restored as before.
2. Given any stored style value or none, When the Office view shows, Then its header shows the project choice, the search, and Next waiting, and no control that switches between Isometric and Flat.
3. Given the app started after an update to this change, When it next stores the last view, Then the stored last view holds no style value.
4. Given the scene is Available, When the user moves through the app (other views, back to the Office view, a restart), Then the Flat building never shows.
5. Given no check result of this app version is stored, When the Office view opens, Then only the text "Preparing the 3D office." shows in place of the building, and then the scene shows.

### US2: A computer that cannot show the scene says why (Priority: P1)

Priority reason: with no Flat choice, the fallback is the only way a user on such a computer sees the office, and the message is the only way the user learns why the view looks different and what to do.

Independent test: with the scene set Unavailable for each of the three reasons (A8), open the Office view, read the notice, and select "Try again" with the scene still Unavailable and then with it Available.

1. Given the scene cannot start on this computer, When the Office view shows, Then the Flat building shows with the notice text for "cannot start" and the "Try again" button.
2. Given the speed check fails, When the Office view shows, Then the Flat building shows with the notice text for "too slow".
3. Given the scene shows and a desk has keyboard focus, When the scene is lost, Then within 2 seconds the Flat building shows with the notice text for "lost", and keyboard focus is on the same agent's desk.
4. Given the notice shows, When a screen reader runs, Then it reads the notice once.
5. Given the notice shows and the scene can show again, When the user selects "Try again", Then the Preparing state shows and then the scene; and when the scene still cannot show, the notice shows again with the reason of the new check.
6. Given a reason "cannot start" or "too slow" is stored, When the user restarts the app, Then the Flat building and the notice show again, with no way to hide the notice.
7. Given the Preparing state shows, When the scene load, the version read, or the check has not ended after 10 seconds, Then the Flat building shows with the notice text for "cannot start", and the reason is stored.

## Requirements

### MODIFIED

- **0051/FR-001** (0051 US1; 0070 US1): THE SYSTEM SHALL draw the building of the Office view in the Isometric style for every user, whatever style value an earlier version stored, and SHALL offer no way to switch between the Isometric and the Flat style: no control in the header of the Office view, and no setting, key, or menu item; the Flat building shows only as 0070/FR-004 says. (modified by 0070) _Was:_ a style control with the choices Isometric and Flat in the header, the choice stored on this computer, Isometric while no choice is stored, and the project choice, search, selected agent, and focused desk kept on a change of style.
- **0051/FR-005** (0051 US3; 0070 US2): IF the scene is Unavailable, THEN THE SYSTEM SHALL show the Flat building in place of the scene within 2 seconds, with the notice of 0070/FR-002 under the header of the Office view, above the top floor, and below the text of a search without a match, and a "Try again" button beside the notice; SHALL announce the notice to screen readers once each time it shows, which is when the Office view opens with the fallback, after a loss, and after a "Try again" that ends with the scene Unavailable, and not again on a change of the search, the project choice, keyboard focus, or the visibility of the window; and WHEN the user selects "Try again", SHALL start the check of 0051/FR-006 and move keyboard focus to the heading of the Office view. (modified by 0070) _Was:_ a notice that the scene is not available and why, which kept the user's stored style choice.
- **0051/FR-006** (0051 US3; 0070 US1, US2): WHEN the Office view is to show the scene and no check result of this app version is stored on this computer, which holds at the first show on this computer, at the first show after an update of the app, and at each start WHILE the app cannot tell its own version, or WHEN the user selects "Try again", THE SYSTEM SHALL show the Preparing state of 0070/FR-005 while it loads the scene and then draws the current building in it, unseen, for at most 2 seconds counted from its first frame; SHALL show the scene when it has drawn at least 30 frames in that time with a median of 50 ms or less for a frame, and SHALL treat the scene as Unavailable otherwise, also when no first frame comes within 2 seconds; and IF the Preparing state reaches its limit of 10 seconds of 0070/FR-005 before the check ends, THEN SHALL treat the scene as Unavailable with the reason "cannot start"; and SHALL store the result with its reason and the app version on this computer and use it until the next check, except the reason "lost", which it SHALL NOT store, and except WHILE the app cannot tell its own version, when it SHALL store no result that a later start uses. (modified by 0070) _Was:_ "WHEN the Isometric style is to show for the first time on this computer or for the first time after an update of the app, or WHEN the user presses Try again"; the Flat building stayed on screen during "a check of at most 2 seconds" in total; the stored result held no reason and no app version; and there was no rule for a missing first frame, a check that does not end, a loss during the check, or an unknown app version.
- **0051/SC-001:** With 12 agents in 3 teams and any stored style value or none, the Office view shows the Isometric style, and a user finds a named agent's desk and opens its terminal in under 10 seconds. (modified by 0070) _Was:_ "and no stored style".
- **0051/SC-003:** With the scene set Unavailable (0051/A12) for each of the reasons "cannot start", "too slow", and "lost", the Office view shows the Flat building and the notice text of 0070/FR-002 for that reason within 2 seconds in 100 percent of 10 tries per reason, with 0 blank views; "Try again" shows the scene when the scene can draw again, 3 of 3. (modified by 0070) _Was:_ it also checked that after the user chose Flat, the notice showed 0 times in 5 restarts.
- **0051/SC-005:** In the scene and in the Flat fallback, 20 status changes give exactly 20 announcements of status in the live region; the one announcement of the notice each time the fallback shows (0051/FR-005) is not counted. (modified by 0070) _Was:_ "In each of the two styles, 20 status changes give exactly 20 announcements in the live region."
- **0051/PB-1:** The Flat fallback keeps every behavior of 0005 and 0032: floors, plates, characters, focus card, Floors list, search, project choice, keys, and motion limits, as they are before this change, plus Next waiting (FR-003) and bring into view (FR-004). (modified by 0070) _Was:_ "The Flat style keeps every behavior".
- **0051/PB-3:** The scene stores nothing about agents and needs no new data from the server. The only stored value of the scene is the result of the speed check, on this computer, and no office data leaves the user's machine (0032/PB-4, 0001/FR-005). (modified by 0070) _Was:_ the stored values were the user's style choice and the result of the speed check.
- **0051 Terms, Style:** The way the building is drawn in the Office view. Isometric is the style of the Office view; Flat is the fallback of 0070/FR-004. Where an entry names more than one style ("in both styles", "in either style", "in each style", "the two styles"), it means the scene and the Flat fallback. _Was:_ one of two ways to draw the building, Isometric or Flat.
- **0051 Terms, Flat:** The building of 0032, unchanged, which shows only as the fallback of 0070/FR-004. _Was:_ the building of 0032, unchanged.
- **0051 Terms, Unavailable:** The state of a computer where the scene cannot be drawn well enough: it cannot start, which includes a Preparing state that reaches its limit of 10 seconds (0070/FR-005) and a shown scene that draws no first frame within 2 seconds (0070/FR-007); it was lost while it showed or while it was checked; or it failed the speed check of FR-006. _Was:_ "it cannot start, it was lost while it showed, or it failed the speed check of FR-006".
- **0051 Terms, Isometric,** last sentence: It is the style of the Office view (0070). _Was:_ "It is the default style."
- **0051 Intent,** two sentences: "This Isometric style is the only style of the Office view (0070)." and "The Flat building of 0032 stays as the view for a computer that cannot draw the new style (0070)." _Was:_ "This Isometric style is the default." and the Flat building stayed "as a choice and as the view for a computer that cannot draw the new style".
- **0051 Key entities, Speed check result:** Available or Unavailable, with the reason "cannot start" or "too slow" when Unavailable, and the app version of the check. One per desktop app on the machine. Stored in the last view. _Was:_ "Available or Unavailable, the app version of the check", with no reason, stored in the last view "with the style choice".
- **0051 Edge cases, the office has no agent:** The empty office of 0005 shows, with the New agent button. Next waiting does not show, as the project choice and the search do not, until the office has an agent. WHILE the scene is Unavailable, the notice and "Try again" show above the empty office; during the Preparing state, the Preparing text and the New agent button show (0070/FR-005). _Was:_ the style control did not show either.
- **0051 Edge cases, the scene is lost while it shows:** 0051/FR-005: the Flat building and the notice for "lost" show, and keyboard focus stays on the same agent's desk (0070/FR-006). _Was:_ "the stored style stays".
- **0051 Edge cases, the speed check fails on a computer that reports a working start:** 0051/FR-005: the Flat building and the notice for "too slow" show at each start, until "Try again" passes or the check after an update of the app passes. _Was:_ "or the user chooses Flat".
- **0051 Edge cases, the stored style choice names an unknown style:** A stored style value of any kind (Flat, Isometric, or unknown) has no effect: the Isometric style shows (0070/FR-001). _Was:_ the Isometric style showed, and the value was replaced at the next choice.
- **0051/A1:** The Isometric style is the style of the Office view for every user, whatever an earlier version stored (owner, 2026-12-12 and 2026-12-14). _Was:_ the default for every user without a stored choice.
- **0051/A4:** The Flat building stays as the fallback for a computer that cannot draw the scene, and as the building that the other specs describe. It is no longer a choice (owner, 2026-12-14). Removing the fallback is a new change. _Was:_ the Flat style stays for good, as a choice; removing it later is a new change.
- **0051/A9,** last two sentences: If the computer later draws the scene more slowly without a loss, the scene can stutter with no notice until the next check. This is accepted: "Try again" is not offered while the scene shows, but the next update of the app checks again. _Was:_ "the user can choose Flat".
- **0051/A12:** Tests can set the scene Available, or Unavailable with a given reason ("cannot start", "too slow", or "lost"), without the speed check of FR-006, because the web views of the test machines draw in software; tests can also hold the check for a set time and then end it with a set result, to measure the Preparing state of 0070/FR-005 and its limit. SC-003, SC-004, SC-005, SC-006, SC-007, and SC-009 run with that setting. SC-008, SC-010, and the speed check itself run only on the reference computer. (modified by 0070) _Was:_ the setting gave Available or Unavailable with no reason and could not hold the check.
- **0051 Out of scope,** last entry: Removing the Flat building as the fallback (0051/A4). _Was:_ "Removing or changing the Flat style (A4)".
- **0003 Key entities, Last view** ([Agent panel](../../../living/agent-panel/SPEC.md)): Represents: where the user was when the desktop app closed. Key attributes: project choice, selected agent, agent tab, last middle view (Office or Agents), `scene_check` (an object with `result`, `reason`, and `app_version`). Identity and relationships: one per desktop app on the machine. The open view tabs are not kept (0031/A4). `scene_check` is stored on this computer; a value that is missing or not known reads as not checked. A style value that an earlier version stored is ignored and left out at the next store (0070/FR-001). (modified by 0005, 0031; extended by 0051; modified by 0070) _Was:_ the key attributes also held `office_style` (`isometric` or `flat`), and a missing or unknown `office_style` read as `isometric`.
- **0031 Key entities, Last view (modified, extends 0003 and 0005)** ([Agent panel](../../../living/agent-panel/SPEC.md)): Represents: where the user left the app. Key attributes: project choice, selected agent, agent tab, last middle view (Office or Agents), `scene_check`. Identity and relationships: one per desktop app on the machine, as in 0003 A4. The open view tabs are not kept. `scene_check` has `result` (`available` or `unavailable`), `reason` (`cannot_start`, `too_slow`, or null), and `app_version` (extended by 0051). A style value that an earlier version stored is ignored and left out at the next store (0070/FR-001). (modified by 0070) _Was:_ the key attributes also held `office_style`, which was `isometric` or `flat`.

### REMOVED

- **0051/SC-011:** it measured that a stored Flat choice survives a restart and that a switch of style keeps the user's place; there is no style choice and no switch (0051/FR-001 as modified).
- **0051 Key entities, Style choice:** the app no longer stores a style choice (FR-001).
- **0051/A5:** it explained why the style choice is stored per computer; there is no style choice. The speed check result stays per computer (0051/A9).

### ADDED

- **FR-001** (US1): WHEN the app reads a last view that holds a stored style value, whether Flat, Isometric, a value it does not know, or a value that is not text, THE SYSTEM SHALL restore the project choice, the selected agent, the middle view, the agent tab, and the stored speed check result as it does for a last view without that value; SHALL treat the Office view as for a last view without a style value (0051/FR-001); and SHALL leave the style value out of the last view the next time it stores the last view.
- **FR-002** (US2): WHILE the scene is Unavailable, THE SYSTEM SHALL show as the notice the text of its reason from the table "Notice by reason" below, as visible text that does not rely on color, and the "Try again" button.
- **FR-003** (US2): WHILE a reason "cannot start" or "too slow" is stored for this app version, THE SYSTEM SHALL show the Flat building and its notice at each start, with no control that hides or dismisses the notice; and WHEN a check that "Try again" started ends with the scene Unavailable, THE SYSTEM SHALL show the notice of the new reason.
- **FR-004** (US1, US2): THE SYSTEM SHALL show the Flat building in the Office view only WHILE the notice of FR-002 shows.
- **FR-005** (US1, US2): WHILE the app has not yet read the stored check result and its own version, or WHILE the check of 0051/FR-006 runs, THE SYSTEM SHALL show in place of the building only the text "Preparing the 3D office." as a status that screen readers announce once each time the Preparing state shows, with no desk and no floor, the header of the Office view as usual, and, WHILE the office has no agent, the New agent button below the text; WHEN the user uses Next waiting or a row of the Floors list during the Preparing state, THE SYSTEM SHALL keep keyboard focus where it is and announce the Preparing text; and IF the Preparing state has shown for 10 seconds, with the scene load and the version read counted, and the check has not ended, THEN THE SYSTEM SHALL end the check, treat the scene as Unavailable with the reason "cannot start", store that result as 0051/FR-006 says, and show the Flat building with its notice.
- **FR-006** (US2): WHEN the Office view changes between the scene, the Preparing state, and the Flat fallback, in either direction, THE SYSTEM SHALL keep the project choice, the search, and the selected agent; and WHEN a desk had keyboard focus at the change and the new view shows that agent's desk, THE SYSTEM SHALL put keyboard focus on that desk.
- **FR-007** (US1, US2): WHEN the scene is to show with a stored Available result of this app version, THE SYSTEM SHALL show the Isometric building with its plates and keys, as today, while the scene draws its first frame; and IF no first frame comes within 2 seconds, THEN THE SYSTEM SHALL treat the scene as Unavailable with the reason "cannot start", store that result, and show the Flat building with its notice.

**Notice by reason** (read with FR-002; the texts are defaults, A5):

| Reason       | When it applies                                                                                                                                                                                                                                                          | Notice text                                                                                                                  |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| cannot start | The computer or the app gives no 3D drawing, the scene fails to start when it is to show, a drawing fails during the speed check, the Preparing state reaches its limit of 10 seconds (FR-005), or a shown scene draws no first frame within 2 seconds (FR-007). Stored. | "The 3D office cannot start on this computer. The flat office shows instead. Select Try again to check again."               |
| too slow     | The speed check of 0051/FR-006 ends with fewer than 30 frames, with a median above 50 ms for a frame, or with no first frame. Stored.                                                                                                                                    | "This computer draws the 3D office too slowly. The flat office shows instead. Close other busy apps, then select Try again." |
| lost         | The 3D drawing context is lost, while the scene shows or during the speed check, or a drawing fails while the scene shows. Not stored: the next start uses the stored result, or checks again when no result of this app version is stored.                              | "The 3D office stopped drawing. The flat office shows instead. Select Try again to start it again."                          |

### PRESERVED

- **PB-1:** The Flat fallback keeps every behavior of 0051/PB-1 as modified above, with the characters of 0032/FR-001, and shows no prop (0064/PB-1).
- **PB-2:** The speed check keeps its limits (30 frames in at most 2 seconds from the first frame, a median of 50 ms or less), checks again after each update of the app (0051/FR-006, 0064/PB-5), and measures the same work as today: it draws the current building at the size of the visible Office view, in a canvas that the page composites as it does today, also while only the Preparing text shows.
- **PB-3:** The scene itself does not change: its mascots (0051/FR-009), its solid objects and props (0051/FR-008, 0064), its keys, plates, and Next waiting, and the budgets of 0051/SC-007 to 0051/SC-010.
- **PB-4:** The last view restores the project choice, the selected agent, the middle view, and the agent tab as before (0031); a stored last view that the app cannot read gives the default view, as before.
- **PB-5:** A desk starts no action of its own (0051/PB-2); every status shows as text, never by color or eyes alone (0005/PB-3); every action of the Office view works from the keyboard (0005/FR-008, 0001/FR-028).

## User experience

**Flow.** The user opens the Office view. While the app reads the stored check result, and while the scene is checked, only the text "Preparing the 3D office." shows where the building will be. Then the Isometric building shows. The header shows the project choice, the search, and Next waiting; the style control is gone. On a computer where the scene cannot show, the Flat building shows with the notice under the header, above the top floor. The notice says what happened, that the flat office shows instead, and what to do, with a "Try again" button beside it. The user works in the Flat building as before, or selects "Try again".

**States.**

| State                                                | What the user sees                                                                                                                | Covered by                                          |
| ---------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| Success                                              | The Isometric building, with no control that switches to Flat.                                                                    | 0051/FR-001, US1                                    |
| Preparing                                            | Only the text "Preparing the 3D office." in place of the building, no desk, for at most 10 seconds; then the scene or the notice. | FR-005, 0051/FR-006, US1 scenario 5, US2 scenario 7 |
| Preparing, empty office                              | The Preparing text and the New agent button.                                                                                      | FR-005, 0051 Edge cases (modified)                  |
| Unavailable, cannot start                            | The Flat building, the notice for "cannot start", and "Try again".                                                                | FR-002, US2 scenario 1                              |
| Unavailable, too slow                                | The Flat building, the notice for "too slow", and "Try again".                                                                    | FR-002, US2 scenario 2                              |
| Unavailable, lost                                    | The Flat building, the notice for "lost", and "Try again"; focus stays on the same agent's desk.                                  | FR-002, FR-006, US2 scenario 3                      |
| Try again fails                                      | The notice of the new reason.                                                                                                     | FR-003, US2 scenario 5                              |
| Empty                                                | The empty office of 0005 with the New agent button, and the notice above it while the scene is Unavailable.                       | 0051 Edge cases (modified)                          |
| No match                                             | "No agent matches the search" and Clear search, above the notice while the fallback shows.                                        | 0005/FR-007, 0051/FR-005                            |
| Office not loaded, server stopped, or token rejected | The states of 0001 and 0031, as before; no notice.                                                                                | PB-4                                                |

**Design.** No new design. The header loses the style control; the notice keeps the place and the look that it has today, with the new text. The Preparing text uses the look of the status texts of the Office view.

**Accessibility.**

- The notice is announced as 0051/FR-005 says, and the Preparing text as FR-005 says.
- The notice is plain text, readable without color, at least the size of other body text, and wraps at 360 CSS px and at 200 percent zoom with "Try again" in reach.
- "Try again" is a button with a visible name, works from the keyboard, and shows a visible focus mark. After a selection, keyboard focus goes to the heading of the Office view (0051/FR-005).
- The building stays one tab stop with the keys of 0005/FR-008 in the scene and in the fallback.

## Key entities

- **Last view:** as the two MODIFIED Last view rows above say: it no longer holds a style choice, and a style value that an earlier version stored is ignored and left out at the next store (FR-001). The rows keep "last middle view (Office or Agents)" as the living rows have it, although 0040 renamed the Agents view to the Organization view; aligning that name is not part of this change.
- **Speed check result:** as modified above: Available or Unavailable with its reason, and the app version of the check.

## Success criteria

- **SC-001:** With the scene set Available (0051/A12) and 12 agents in 3 teams, for each of 5 stored states (style value Flat, Isometric, an unknown word, a number, and none), the Office view shows the Isometric building after start in 5 of 5, with 0 controls that switch between the Isometric and the Flat building in the header of the Office view, the settings, the list of keyboard shortcuts, the command palette, and the menus of the app, and the restored project choice, selected agent, and agent tab equal the stored ones in 5 of 5.
- **SC-002:** After a start with a stored style value of Flat and one store of the last view, the stored last view holds no style value, 5 of 5 tries.
- **SC-003:** With the scene set Available, across 20 starts and 20 returns to the Office view from other views, the Flat building shows 0 times. With the check held for 3 seconds and then ended Available (0051/A12), in 10 of 10 starts with no check result of this app version stored, the Preparing text shows with 0 desks until the scene shows, and is announced exactly once; with the app unable to read its version, the same holds in 5 of 5 starts. With the check held longer than 10 seconds, the Flat building and the notice for "cannot start" show within 10.5 seconds of the start of the Preparing state, and the reason is stored, 5 of 5. With a stored Available result and no first frame of the shown scene, the notice for "cannot start" shows within 2.5 seconds, 5 of 5.
- **SC-004:** For each of the 3 reasons, a reviewer who reads only the notice names what happened and the next step, 3 of 3; each notice has at most 25 words; and the live region gets exactly 1 announcement of the notice per show in 10 of 10 shows.
- **SC-005:** With a stored reason "too slow", the notice shows at 5 of 5 restarts with 0 controls that hide it; after a "Try again" that passes, the notice shows 0 times in 5 restarts; after a "Try again" that fails, the notice of the new reason shows, 5 of 5.
- **SC-006:** With 30 agents, a desk with keyboard focus, a search, and a selected agent, a loss of the scene leaves keyboard focus on the same agent's desk in the Flat building and the search and the selected agent unchanged, 10 of 10; and after a passing "Try again", the search and the selected agent are unchanged, 10 of 10.

## Edge cases

| Case                                                                        | Kind         | Required behavior                                                                                                                                                                  |
| --------------------------------------------------------------------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Stored style value Flat, from a user who chose Flat.                        | Boundary     | The Preparing state for the first check after this update, then the Isometric building (FR-001, 0051/FR-006). No message about the removed choice (A1).                            |
| Stored style value Isometric.                                               | Boundary     | As before: the Isometric building. The value is left out at the next store (FR-001).                                                                                               |
| No stored last view, or one without a style value.                          | Empty        | The Preparing state, then the Isometric building (0051/FR-001, 0051/FR-006).                                                                                                       |
| Stored style value unknown, or not text.                                    | Invalid      | Ignored; the rest of the last view is restored (FR-001).                                                                                                                           |
| The whole stored last view cannot be read.                                  | Invalid      | The default view, as before (PB-4); the scene is checked as never checked.                                                                                                         |
| The user returns to an earlier version after the style value was left out.  | Boundary     | The earlier version reads no stored choice and shows its default, Isometric (0051 as shipped). Before the first store, the earlier version still reads the old value.              |
| The app cannot tell its own version.                                        | Failure      | The scene is checked at each start, the scene can show, and no result is stored that a later start uses (0051/FR-006); the Flat building shows only with the notice (FR-004).      |
| The scene is lost during the speed check.                                   | Failure      | The Flat building and the notice for "lost"; the stored result does not change, so the next start uses the stored result of this app version, or checks again when none is stored. |
| The computer gives the 3D drawing back after a loss.                        | Concurrent   | The notice stays until the user selects "Try again" or the app starts again (A4).                                                                                                  |
| The scene is lost again after each "Try again".                             | Failure      | Each loss shows the notice for "lost" (0051/FR-005); the app does not retry by itself.                                                                                             |
| The user uses Next waiting or a Floors list row during the Preparing state. | Boundary     | Keyboard focus stays, and the Preparing text is announced (FR-005). "Try again" does not show during the Preparing state; it shows only with the notice.                           |
| The scene load, the version read, or the check hangs.                       | Failure      | After 10 seconds of the Preparing state, the Flat building and the notice for "cannot start" show, and the reason is stored (FR-005).                                              |
| A stored Available result, but the shown scene draws no first frame.        | Failure      | The Isometric building with its plates shows as today; after 2 seconds, the Flat building and the notice for "cannot start" show, and the reason is stored (FR-007).               |
| The window is hidden or minimized while the notice shows.                   | Boundary     | The notice stays; it is not announced again when the window shows (0051/FR-005).                                                                                                   |
| No desk matches the search while the fallback shows.                        | Empty        | "No agent matches the search" and Clear search, above the notice (0051/FR-005, 0005/FR-007).                                                                                       |
| The middle region is 360 CSS px wide, or the zoom is 200 percent.           | Boundary     | The notice and the Preparing text wrap, "Try again" stays in reach, and the building has no scroll to the side.                                                                    |
| A user has no right to change agents, or the server rejects the token.      | Unauthorized | Not applicable to the style: no data or permission changes. The states of 0001 show before the Office view, as before.                                                             |

## Assumptions

- **A1:** A stored Flat choice is ignored, not turned into anything else, and the user gets no one-time message about the removed choice; release notes may mention it. This keeps the change simple. A message could show once, because the stored Flat value itself is the signal and FR-001 leaves it out at the next store; the owner may ask for that message. Default adopted; the owner may overturn it.
- **A2:** While the app reads the stored check result and while the scene is checked, the Office view shows only the Preparing text, with no building. The owner asked that the Flat building shows only as a fallback, together with an error message; the Flat building during the check would be a Flat view without one. Two limits keep this safe: the Preparing state lasts at most 10 seconds, after which the scene is Unavailable with the reason "cannot start" (FR-005), so a scene load that hangs never leaves the user without desks; and the check still draws at the size of the visible Office view in a canvas that the page composites, so it measures what it measures today (PB-2). 10 seconds holds the scene load, the version read, the wait of up to 2 seconds for the first frame, and the 2 seconds of the check, with room for a slow start. Default adopted, the limit included; the owner may overturn it.
- **A3:** The notice cannot be hidden. The owner asked for the fallback together with an error message, and a hidden notice would leave a user who does not know the Flat building with no reason for the different look. On a computer that can never draw the scene, the notice shows at every start. Default adopted; the owner may overturn it.
- **A4:** The app returns to the scene only through "Try again", the check after an update, or, after a loss, the next start, as today. An automatic return when the computer gives the 3D drawing back is a new change.
- **A5:** The notice texts are defaults in plain words: what happened, that the flat office shows instead, and one next step. They say "3D office" and "flat office" because the user no longer sees the words Isometric and Flat in a control; for the same reason the Preparing text changes from "Preparing the scene." to "Preparing the 3D office.". The plan may change the words if each text keeps its meaning, its next step, and the limit of 25 words (SC-004).
- **A6:** The owner stopped change 0069 (Flat mascots) on 2026-12-14, because the Flat building is now only a fallback. Its work is not used. The fallback keeps the Flat characters of 0032 (0032/FR-001).
- **A7 (dependency on 0064):** no requirement of this change touches 0064. If 0064 ships first and splits the living spec, this change's `capability` and its links to the living spec become `office-isometric` before its ship step, and the 0051 deltas merge into `specs/living/office-isometric/SPEC.md`; the two Last view rows stay in `specs/living/agent-panel/SPEC.md`. The budgets of 0051/SC-010 and 0064/SC-006 that compare with "Flat shown" are measured with the scene set Unavailable (0051/A12).
- **A8:** Tests can set the scene Available, or Unavailable with a given reason, without the real check, and can hold the check for a set time, as 0051/A12 as modified allows; "lost" is set by losing the drawing context, since it is never stored. Tests reach the Flat building only through the Unavailable setting. SC-001, SC-003 to SC-006, and 0051/SC-003 run with that setting. Counts of announcements in the fallback, such as 0051/SC-005, leave out the one announcement of the notice.
- **A9:** After the update to this change, every computer runs the speed check at the first show of the Office view, because the app version changed (0051/FR-006). A user who had chosen Flat therefore sees the Preparing state once and then the scene, or, on a computer that cannot draw it, the fallback with the notice.
- **A10:** The plan updates the developer documentation that describes the style choice and the stored last view.

## Out of scope

- An automatic return to the scene when the computer gives the 3D drawing back (A4).
- A control, setting, key, or menu item that hides the notice or forces the Flat building, for example to save battery (A3).
- Showing the technical error to the user; the notice gives the reason only.
- New reasons, new checks, or advice per graphics driver.
- Any change to the look or the characters of the Flat building, or to the scene, its mascots, or its props (0051, 0064).
- Removing the Flat building as the fallback (0051/A4).

## Clarifications

### Session 2026-12-14

- Q: Should the Office view keep the switch between the Flat and the Isometric style? A: No. Isometric is the only office view; the Flat view shows only as a fallback when the 3D scene cannot render, together with an error message that says why (owner request). Recorded in 0051/FR-001, 0051/FR-005, FR-002, and FR-004.
- Q: Does the fallback get the mascots of change 0069? A: No. The owner stopped 0069; the fallback keeps the Flat characters of 0032. Recorded in A6.

## Deviations

None yet.
