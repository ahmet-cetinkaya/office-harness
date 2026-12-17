---
status: draft
shape: small
capability: organization-view
supersedes:
approved_by:
approved_at:
---

# 0076: Mascots in the Organization view

## Intent

Each agent row of the Organization view shows a small flat character from the early Office view, next to a status glyph. Since the Office view draws solid mascots (0051/FR-009) and the Flat building is gone (0072), the row's character looks like an older product. The row shows the mascot that the Office view draws for the same agent, so an agent is recognized by one picture in both views.

## Requirements

### ADDED

- **FR-001**: WHILE the Organization view shows an agent row, THE SYSTEM SHALL draw on it the mascot that the Office view draws for the same agent: the same kind choice, with the same rule for the provider mascot, the kind mascot, the general mascot, and the look-alike of `pi` (0051/FR-009), and the same eyes for the agent's status, the faded form while the agent is not running or is asleep, with no flat character left in the row; the mascot colors do not follow the icon color choice (0071/PB-3).
- **FR-002**: THE SYSTEM SHALL keep the mascot of a row current within 2 seconds of a change of the agent's kind, command, or status, with the status also shown as text and glyph as before (0040/FR-001, 0001/FR-028), and SHALL show for an archived agent the faded mascot in the Archived group.
- **FR-003**: THE SYSTEM SHALL draw the row's mascot at a size that fits the row (the row height of 0040/FR-001 stays), SHALL draw it without the 3D scene being open or ready (a row works while the Office view is Unavailable), and SHALL give it no accessible name of its own, because the row's accessible name already states the agent's role and status (0040/FR-008), and the kind stays visible as text where the row shows it today.

### PRESERVED

- **PB-1:** An agent row keeps its text, glyph, notes, marks, second line, order, and keys (0040/FR-001, 0040/FR-008, 0033/SC-002).
- **PB-2:** The Office view keeps drawing its mascots as 0051/FR-009 says; this change draws them in a second place and changes no mascot.
- **PB-3:** The Organization view loads and works when the scene cannot start (0070/FR-002): rows, actions, and keys do not depend on the scene's check result.
- **PB-4:** The Organization view keeps its speed with many agents: with 200 agents the results of 0040/SC-008 still hold.

## Success criteria

- **SC-001:** For 6 agents of 6 kinds (`claude`, `codex`, `gemini`, `opencode`, `pi`, and a general command), 6 of 6 rows show the same mascot as the agent's desk in the Office view, compared as the kind choice and the status eyes.
- **SC-002:** 0 flat characters (0032) show in any row of the Organization view, in a count of every row kind with an agent.
- **SC-003:** With the scene Unavailable, 6 of 6 rows still show their mascots.
- **SC-004:** Within 2 seconds of a status change, 5 of 5 rows show the new eyes, and an archived agent's row shows the faded form (1 of 1).
- **SC-005:** An automated accessibility scan finds 0 serious or critical violations with the tree open (0040/SC-007 method), and the rows' accessible names are unchanged (0040/FR-008).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| An agent whose kind the office does not know. | Boundary | The general mascot, as in the Office view (FR-001). |
| Hundreds of rows shown. | Boundary | The tree scrolls as today and PB-4 holds (FR-003). |
| The person picks another icon color. | Boundary | The mascots keep their colors, as in the Office view (FR-001, 0071/PB-3). |
| The 3D scene cannot draw or is lost. | Failure | Rows keep their mascots or show the general mascot; rows never show an error because of it (FR-003). |
| A temp row. | Boundary | The temp shows the mascot of its kind, as its desk does (FR-001). |

## Assumptions

- **A1:** "The Organization screen" in the owner's request is the Organization view of 0040. Other places that show an agent's small character (the Temps view, the switcher, the Needs you list) are not named in the request and stay as they are.
- **A2:** The row's mascot is a still picture; it needs no motion (0051/FR-007 calm rules).

## Clarifications

- Deferred: owner decision on provider mascots outside the scene. 0032/FR-001 allows no logo, mascot, or brand color of a CLI vendor in a character drawn outside the scene, and the owner accepted that risk for the scene only (0051/A15). This change needs a MODIFIED 0032/FR-001 (capability office-scene) with the full revised text, or the row uses the kind mascots without provider looks; to be settled before approval.

## Out of scope

- Other views that show a small character (see A1).
- New mascots, new colors, and changes to the Office view's drawing.
- Showing the status glyph differently; the glyph and the status text stay.
