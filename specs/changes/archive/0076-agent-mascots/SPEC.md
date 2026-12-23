---
status: shipped
shape: small
capability: office-scene
supersedes:
approved_by: owner (independent spec review PASS, #326 3742ada)
approved_at: 2026-12-18
---

# 0076: Office mascots wherever an agent shows a small icon

## Intent

Each place that shows a small icon of an agent (the rows of the Organization view, the header of the agent region, the header of an archived agent, the Needs you list, and the other small icons) still draws the flat character of the early Office view. The Office view draws solid mascots (0051/FR-009) and the Flat building is gone (0072), so these icons look like an older product. Every such place shows the mascot that the Office view draws for the same agent, so an agent is recognized by one picture everywhere, and the person accepts the provider mascots outside the scene too (owner decision, 2026-12-17).

## Requirements

### ADDED

- **FR-001**: WHILE a place of the app shows a small icon of an agent, THE SYSTEM SHALL draw on it the mascot that the Office view draws for the same agent: the same kind choice, with the same rule for the provider mascot, the kind mascot, the general mascot, and the look-alike of `pi` (0051/FR-009), and the same eyes for the agent's status, the faded form while the agent is not running or is asleep, with no flat character left in that place; the places are the rows of the Organization view (active and archived), the header of the agent region, the header of an archived agent, the Needs you list, and each other place that draws the character of 0032/FR-001 when this change is planned, which the plan names; the mascot colors do not follow the icon color choice (0071/PB-3); IF the mascot of the agent's kind cannot be made, THEN THE SYSTEM SHALL draw the kind mascot of its kind, or else the general mascot, as the Office view does (0051/FR-009); and IF no mascot can be made at all, THEN THE SYSTEM SHALL draw the character of 0032/FR-001 that the place shows today. This is the one fallback rule of this change; 0032/FR-001 and 0051/FR-009 as modified below refer to it.
- **FR-002**: THE SYSTEM SHALL keep each mascot current within 2 seconds of a change of the agent's kind, command, or status, with the status also shown as text and glyph as before (0040/FR-001, 0001/FR-028), and SHALL show for an archived agent the faded mascot.
- **FR-003**: THE SYSTEM SHALL draw each mascot at a size that fits its place (the row height of 0040/FR-001 and the layout of each other place stay), SHALL draw it without the 3D scene being open or ready (a place works while the Office view is Unavailable), and SHALL give it no accessible name of its own, because the accessible name of its place already states the agent's role and status (0040/FR-008), and the kind stays visible as text where the place shows it today.

### MODIFIED

- **0032/FR-001** (US2; 0072/US1): THE SYSTEM SHALL draw the character of each agent wherever the app shows one outside the scene (beside the agent's name in the agent region, in the Organization view, and in the Needs you list) as the mascot that the Office view draws for the agent, with its fallback to the kind mascot and the general mascot (0051/FR-009, 0076/FR-001), hidden from assistive technology, with the eyes that the table "Eyes by status" gives for the agent's status; and IF no mascot can be made at all for an agent, THEN THE SYSTEM SHALL draw the character of the agent's CLI command kind in original art that uses no logo, mascot, or brand color of a CLI vendor, or else a plain placeholder character, and leave the name and the status text unchanged. (modified by 0076: the rule that outside the scene the art uses no logo, mascot, or brand color of a CLI vendor now holds only for the characters that serve as the fallback; the provider mascots of 0051/A15 show outside the scene too)
- **0032/SC-007:** 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command show 5 different character kinds beside their names in the agent region; with every mascot and the art blocked, 5 of 5 show the placeholder character and an unchanged name and status text; a review of the art of the characters that serve as the fallback (0076/FR-001) finds 0 logos, mascots, or brand colors of a CLI vendor. (modified by 0051 for the Isometric style only: in the scene, 0051/SC-012 replaces it; modified by 0072: it holds for the characters beside agent names, "beside their names in the agent region" is added, and "an unchanged plate" reads "an unchanged name and status text"; the note of 0051 is reworded: "it holds for the Flat style; in the Isometric style, 0051/SC-012 replaces it" reads "in the scene, 0051/SC-012 replaces it"; modified by 0076: the mascots of 0076/FR-001 show beside the names too, so the review of 0 logos, mascots, or brand colors holds only for the characters that serve as the fallback, and the blocked-art case also blocks every mascot)
- **0051/A15:** A provider mascot, and the brand color of a provider, are the trademark or the character of their provider, and the repository is public. The owner decides for each provider whether office-harness draws its own likeness of that mascot in its brand color, and the decision is recorded here. Decided by the owner, 2026-12-12: he wants recognizable look-alikes and accepts the trademark risk. Decided by the owner, 2026-12-17: the same look-alikes show wherever the app shows a small icon of an agent, not only in the scene (0076). Each of the kinds `claude`, `codex`, `gemini`, and `opencode` shows its provider mascot, which office-harness builds in code from simple solids in the shape and the colors of a public look of its tool that the owner chose: a blocky orange creature for `claude`, a puffy cloud from lavender to blue for `codex`, a rainbow arch like a letter A without its bar for `gemini`, and a dark tile with a light frame and a dark screen for `opencode`, which stays opaque when faded, with its colors washed toward gray, so that it never looks like glass. Every other program shows the general mascot in a look that the owner chose too: a white robot head with a black visor and two small pointed ears, without arms. No mascot uses a file, logo, wordmark, or icon of a provider. Each of these mascots is one line in the code, so that a later no turns a kind back to its kind mascot. (modified by 0076)
- **0051/FR-009** (US1; 0053): WHILE the Isometric style shows, and, by 0076, wherever the app shows a small icon of an agent, THE SYSTEM SHALL draw each agent's character as the mascot of its kind: the provider mascot of the kind WHERE A15 allows it, or, for `pi`, WHERE 0053/A7 ([Server and terminal](../../../living/server-and-terminal/SPEC.md)) allows it, else the kind mascot of the kind, and the general mascot for every other program; SHALL make each mascot itself, in code or in a model file of its own, and SHALL ship no image or model file taken from a provider; SHALL use no logo, wordmark, or icon of a provider on a mascot, and the brand color of a provider only WHERE that provider's mascot is allowed, except that the provider mascot of `pi` is a look-alike of the Pi logo that the owner chose: simple solid blocks in the shape and the three colors of that logo (0053/A7), with no file of the Pi project; SHALL show on each mascot the eyes of the agent's status, the sleep sign, and the faded look as 0032 does; and IF the model of a mascot cannot be made, THEN THE SYSTEM SHALL draw the kind mascot of its kind, or else the general mascot, and leave the plate unchanged; outside the scene, IF no mascot can be made at all, THEN the place shows the character of 0032/FR-001 (0076/FR-001). (modified by 0053, 0076)

### PRESERVED

- **PB-1:** A place keeps its text, glyph, notes, marks, second line, order, and keys (0040/FR-001, 0040/FR-008, 0033/SC-002).
- **PB-2:** The Office view keeps drawing its mascots as 0051/FR-009 says; this change draws them in more places and changes no mascot.
- **PB-3:** The Organization view loads and works when the scene cannot start (0070/FR-002): rows, actions, and keys do not depend on the scene's check result.
- **PB-4:** The Organization view keeps its speed with many agents: with 200 agents the results of 0040/SC-008 still hold.

## Success criteria

- **SC-001:** For 6 agents of 6 kinds (`claude`, `codex`, `gemini`, `opencode`, `pi`, and a general command), 6 of 6 Organization rows, 6 of 6 agent region headers, and 6 of 6 Needs you entries show the same mascot as the agent's desk in the Office view, compared as the kind choice and the status eyes.
- **SC-002:** 0 flat characters (0032) show in any place that shows a small icon of an agent, in a count of every such place with an agent, except where FR-001 names the fallback.
- **SC-003:** With the scene Unavailable, 6 of 6 rows still show their mascots.
- **SC-004:** Within 2 seconds of a status change, 5 of 5 rows show the new eyes, and an archived agent's row shows the faded form (1 of 1).
- **SC-005:** With the provider mascot of 1 kind made impossible, its places show the same kind mascot or general mascot as its desk (1 of 1); with every mascot made impossible, each place shows the character of 0032/FR-001 that it shows today (1 of 1); and 0 errors show (2 of 2).
- **SC-006:** An automated accessibility scan finds 0 serious or critical violations with the tree open (0040/SC-007 method), and the accessible names of the places are unchanged (0040/FR-008).

## Edge cases

| Case                                          | Kind     | Required behavior                                                                                                                                      |
| --------------------------------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| An agent whose kind the office does not know. | Boundary | The general mascot, as in the Office view (FR-001).                                                                                                    |
| Hundreds of rows shown.                       | Boundary | The tree scrolls as today and PB-4 holds (FR-003).                                                                                                     |
| The person picks another icon color.          | Boundary | The mascots keep their colors, as in the Office view (FR-001, 0071/PB-3).                                                                              |
| The 3D scene cannot draw or is lost.          | Failure  | Places keep their mascots, because they do not need the scene, and never show an error because of it (FR-003).                                         |
| The mascot of a kind cannot be made.          | Failure  | The place shows the kind mascot or the general mascot, as the desk does; with no mascot at all, the character of 0032/FR-001; the text stays (FR-001). |
| A temp row.                                   | Boundary | The temp shows the mascot of its kind, as its desk does (FR-001).                                                                                      |

## Assumptions

- **A1:** "The Organization screen" and "everywhere agents show a small icon" in the owner's request cover each place that draws the small character of an agent today: the Organization rows, the agent region header, the archived header, and the Needs you list; the plan finds any other place by searching for the character, and each shows the mascot too.
- **A2:** The mascot in a small place is a still picture; it needs no motion (0051/FR-007 calm rules).
- **A3:** "Where a mascot exists" means each kind of FR-001; the fallback of FR-001 is for a mascot that cannot be made, because the general mascot covers every other program, and the character of 0032/FR-001 shows only when no mascot can be made at all.

## Out of scope

- New mascots, new colors, and changes to the Office view's drawing.
- Showing the status glyph differently; the glyph and the status text stay.

## Clarifications

- Q: Do provider mascots show outside the scene, which 0032/FR-001 forbade? Answer: yes, the Office view's mascots show wherever the app shows a small icon of an agent, and the icon of today stays only as the fallback when no mascot can be made (FR-001, MODIFIED 0032/FR-001, 0032/SC-007, and 0051/A15). Decided on the owner's behalf, owner may overturn.
