---
status: shipped
shape: small
capability: office-furniture
supersedes:
approved_by: ahmet-cetinkaya
approved_at: 2026-12-20
---

# 0089: Furniture that stands where it would in a real office

## Intent

In the Isometric Office view, some room props of 0064 look placed at random: a cabinet stands alone in the middle of the floor, a water point stands between two desks, and seating floats in a gap of the last row of desks. The owner asks that the furniture stands where a person would put it in a real office. Each room prop of the open floor now backs onto a side wall and faces into the room, so the floor between the desks stays clear. This modifies the placement rules of [Office furniture](../../../living/office-furniture/SPEC.md) (change 0064).

The owner also reports that the computer on each desk looks like a tablet: its lid stands at the character's side with its dark screen toward the viewer. The desk laptop now reads as a laptop seen from the front: a keyboard on a base, and a lid open toward the viewer, its screen to the character and its back to the viewer.

## Terms

| Term       | Meaning                                                                                                                                                  |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Side wall  | The left wall or the right wall of a floor's room. On a team floor, the part of the left wall inside the lead room belongs to the lead room.             |
| Open floor | The floor of a room outside a lead room and outside the CEO's office.                                                                                    |
| Walkway    | The floor between the desks of a room: between two columns of desks, between two rows of desks, and in a gap of a row that has fewer desks than columns. |

## Requirements

### ADDED

- **0089/FR-001**: WHILE the Office view shows the Isometric style, THE SYSTEM SHALL stand each room prop of the open floor with its back against a side wall, at most 6 world units from it, with its long side along the wall, and SHALL NOT stand a room prop of the open floor on a walkway or in the middle of the floor.
- **0089/FR-002**: WHILE the Office view shows the Isometric style, THE SYSTEM SHALL turn each room prop that backs onto a side wall so that its front, such as the doors of a cabinet or the seat of the seating, faces into the room.
- **0089/FR-003**: THE SYSTEM SHALL show each kind of room prop at most once on the open floor of a floor; the lead room may show a kind that the open floor also shows.
- **0089/FR-004**: WHILE the Office view shows the Isometric style, THE SYSTEM SHALL stand the room prop of the right side of the CEO's office with its back against the right wall of the CEO's office, facing into the office.
- **0089/FR-005**: WHEN the width of the window changes and the number of desk columns stays the same, THE SYSTEM SHALL keep each room prop that backs onto a side wall at the same place along that wall and against it, except a prop that 0064/FR-005 leaves out or brings back.

#### The desk laptop

- **0089/FR-006**: WHILE the Office view shows the Isometric style, THE SYSTEM SHALL draw an open laptop on a desk as a base with a keyboard toward the character and a lid hinged at the front of the base, leaning toward the viewer at about 110 degrees from the keyboard, so that its screen faces the character and its back faces the viewer, with the back of the keyboard in view over the lid.
- **0089/FR-007**: WHILE an agent works, THE SYSTEM SHALL show the light of its laptop's screen on the back of the lid and over the top edge of the lid; WHILE the laptop is open and the agent does not work, THE SYSTEM SHALL show the lid without that light. This sets where the lit screen of 0032 ("working: the laptop screen is lit") shows on the new lid; it does not change when the screen is lit.
- **0089/FR-008**: WHILE an agent has exited, THE SYSTEM SHALL draw its laptop closed, with the lid folded flat on the base, lower than an open lid. This sets how the closed laptop of 0032 ("exited: the laptop is closed") looks with the new lid; it does not change when the laptop is closed.

### MODIFIED

- **0064/FR-001** (US1): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show on each floor, the CEO floor, every team floor, and the No team floor alike, visible room props of new kinds WHERE FR-005 leaves room for them; SHALL let room props stand inside the CEO's office beside the CEO's desk or, for the right prop, against the right wall of the office (0089/FR-004), and keep that office in its place; and SHALL place room props inside a lead room only as FR-004 says. (modified by 0089: the right prop of the CEO's office stands against the right wall of the office, not beside the CEO's desk)
- **0064/FR-002** (US1): THE SYSTEM SHALL decide the arrangement of a floor only from the floor's team (for a team floor) or the floor's kind (for the CEO floor and the No team floor), the number of desk columns of the floor, and the number of desks that show on it; SHALL show the same arrangement for the same inputs after a restart, in every window of the same width, and in both themes; SHALL NOT let the arrangement depend on the time, on chance, on the floor's number or place in the building, on another floor, on the team's name, or on which agents the desks show; WHILE the number of desk columns and of desks stays the same, SHALL change, at a change of width, the kind of no room prop of the arrangement, and the place of none relative to the desks, or for a prop against a side wall relative to that wall (0089/FR-005), except a prop that FR-005 leaves out or brings back; and SHALL vary the arrangement with the team, so that floors of different teams show different arrangements at least as often as SC-002 sets. (modified by 0089: a prop against a side wall keeps its place relative to its wall, not to the desks)
- **0064/SC-002:** Over 1,000 new offices, each with 10 teams of 8 agents in a middle region 1200 CSS px wide, at most 10 percent of the pairs of team floors do not show different arrangements. (modified by 0089: was "In 9 of 10 new offices, at most 1 pair of team floors does not show different arrangements"; a room that keeps its furniture against the walls has fewer natural places, so fewer arrangements differ)
- **0064/A11:** Room props may stand inside the CEO's office beside the CEO's desk, because the compact CEO office is wider than its one desk; the right one stands against the right wall of the office (0089/FR-004); the office keeps its place and its size. (modified by 0089: "beside the CEO's desk" no longer sets the place of the right prop)

### PRESERVED

- **0089/PB-1:** The kinds, forms, sizes, and shades of the room props of 0064 do not change; only their places and the way they face.
- **0089/PB-2:** The lead room keeps its floor lamp in its back left corner and its water point against its left wall (0064/FR-004, OD-22).
- **0089/PB-3:** Every rule of 0064/FR-005 holds: no room prop crosses or covers a desk, a chair, a mascot, a plate, a window, a sign, a note, the door of a lead room, or another prop, and a prop that would is left out.
- **0089/PB-4:** The arrangement stays a pure function of the inputs of 0064/FR-002: the same office shows the same furniture after a reload.
- **0089/PB-5:** The speed budgets of 0064/SC-006 hold.
- **0089/PB-6:** The laptop keeps its width and its place on the desk, so the desk props of 0064/FR-003 keep their places beside it, and its open lid stands no higher than the lid it replaces, so it covers no part of a character's face.

## Success criteria

- **0089/SC-001:** Over team sizes 1 to 14, at the widest width of 1 to 5 desk columns, on the CEO floor, every team floor, and the No team floor, a check finds 0 room props of the open floor farther than 6 world units from a side wall, and 0 room props of the open floor nearer to a desk than to a side wall.
- **0089/SC-002:** On the same floors, a check finds 0 open floors that show a kind of room prop twice.
- **0089/SC-003:** The counts of 0064/SC-001 hold: a team floor of 8 agents shows at least 4 new kinds, the CEO floor with the CEO alone at least 2, and a No team floor of 8 agents at least 3.
- **0089/SC-004:** In a still of desks of a working, a waiting, and an exited agent at a middle region 1200 CSS px wide, a person names each open computer a laptop, sees the lit one glow, and sees the exited one closed; no lid covers a character's eyes.

## Edge cases

- A floor of one row is shallow: its side walls hold fewer props, and a prop that does not fit is left out (0064/FR-005).
- A floor narrow enough that the space between the last desk column and the right wall cannot hold a prop shows no prop there; the props of the left wall still show.
- A team floor whose lead room fills the back of its left wall uses the left wall only in front of the lead room.

## Assumptions

- **A1:** The owner's report names the cabinet, the side cabinet, and the water point; the rule applies to every room prop of the open floor, so the seating and the floor lamp follow it too. Decided on the owner's behalf, 2026-12-20; the owner may overturn it.
- **A2:** The back wall is left to the windows, the wall board, and the desks of the back row, and the front of a floor has no wall, so the side walls are the walls that props back onto.

## Out of scope

- New kinds of room props, and a change of their forms.
- The desk props of 0064/FR-003 and the 0051 set (shelf, plants, picture, rug).
