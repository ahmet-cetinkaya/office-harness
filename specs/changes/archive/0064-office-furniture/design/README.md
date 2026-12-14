# Mockup page for the furniture look (0064)

This folder holds the mockup page of PLAN T2. The owner picked the look of each prop kind from it on 2026-12-13 (blocker B1), and the page is now the fixed copy of the chosen design (row T2b). The style is look A: low-poly solid shapes with one flat color for each face, in the palette and the light ratios of the 0051 room.

- `furniture.html`: the page. One file, hand-written HTML and inline SVG, no dependency, no network request, no font, and no image file. Open it in a browser from disk (`file://`). It follows the light and the dark theme of the system, and a button on the page switches the theme.
- `furniture-light.png` and `furniture-dark.png`: full-page screenshots at 1440 px width.

## How to open it

Open `furniture.html` in any current browser. It shows the chosen form and color of each kind. Nothing is saved.

## What the page shows

- A team floor of 8 agents at 1200 px (building width 1128, 5 desk columns) in the 0051 look, with desks, laptops, plain block mascots, the lead room in the back left corner, and example props.
- For each room kind and each desk kind, the chosen form and color, with its footprint cap (width x depth x height, world units).
- The numbers of the measurement (R1 and R4 of `research.md`).
- The wall board in place of the second window strip of the back wall (SPEC FR-007), the two lead room places, and the owner's decisions.

No prop carries a word or a letter. Marks on a board or a book are bars and dots.

## Light

Each face is the tone of the part times a light share: top 1.00, front 0.61, right side 0.35. The shares come from the scene light of 0051 (soft light 0.35, direct light 0.708 from above, in front, and a little from the left). The dark theme uses the dark tokens with the same shares.

## Forms, caps, and tones

The size of a form is its measured extent and is printed under it on the page. Colors are the tones of `tokens.css` (light value, dark value) or the fixed decoration colors of `art/decor-colors.ts` (the same in both themes). Secondary parts use a fixed charcoal (`--lap-k`, `#3a3a3a`), dark wood (`--iso-frame`), glass (`--iso-glass`), or paper.

| Kind                  | Cap (w x d x h) | Chosen form (A)                        | Chosen color (1)   |
| --------------------- | --------------- | -------------------------------------- | ------------------ |
| Closed cabinet        | 56 x 24 x 40    | tall box, two doors                    | `--desk-t`         |
| Seating               | 64 x 30 x 30    | sofa with back and arms                | chair `#5d6873`    |
| Water or coffee point | 24 x 22 x 44    | cooler: box with a six-sided jug       | paper `#f7efe0`    |
| Floor lamp            | 14 x 14 x 56    | round base, six-sided shade            | paper `#f7efe0`    |
| Wall board (hung)     | 52 x 4 x 30     | framed board with bars and dots        | paper `#f7efe0`    |
| Cup                   | 10 x 10 x 9     | six-sided cup, wider at the top        | paper `#f7efe0`    |
| Desk lamp             | 14 x 14 x 14    | small base, thin neck, six-sided shade | `--lap-k`          |
| Stack of paper        | 18 x 14 x 6     | three offset sheets                    | paper `#f7efe0`    |
| Small plant           | 14 x 14 x 14    | pot with three leaf points             | `--pot-t`          |
| Book                  | 18 x 13 x 4     | closed book, pages visible, bars       | book-red `#c46a4a` |

Themed tone values (light, dark): `--desk-t` `#b48d68`, `#7d654f`. `--iso-frame` `#8a6f4d`, `#6e5a45`. `--pot-t` `#8a6c55`, `#6e5644`. `--iso-glass` `#a0c8d7`, `#5a7a88`. `--lap-k` `#3a3a3a` in both themes. The scene also uses `--iso-floor`, `--iso-plank`, `--iso-wall`, `--iso-rug`, `--iso-carpet`, `--iso-shadow`, and `--pane`.

The mascots in the scene are plain blocks in the book colors and the chair slate. They are not art of any tool.

## Numbers on the page

From R5 of `research.md`, measured again after the owner's answers (2026-12-13), at 1200 px unless named:

- Lead room: two places, back left (floor lamp) and left middle (floor lamp or water point); 0 of 1,456 scenes without a lead room prop (FR-004).
- Wall board: visible on 1,000 of 1,000 team floors of 8; at building widths 791 and 984 on 2 and 3 of 14 team sizes, where the window strip stays otherwise; never on the CEO floor and the No team floor.
- SC-001: team floor at least 4 kinds on every floor (965 of 1,000 show 5), CEO floor 2, No team floor 3. No count change.
- SC-002: 1.000 on placed props (target 0.9).
- The desk lamp cap is lowered from 22 to 14 high; desk props stand only left or right of the laptop (R4).
- The CEO office slots: left of the desk (water point or lamp, lamp only with 3 temp agents) and right of the desk (cabinet, seating, or water point).

## Owner decisions

Decided on 2026-12-13 (B1), the owner may overturn them:

- Forms and colors: form A in color 1 for each of the 10 kinds, one form each. A9's "number of each kind" is read as the number of forms (looks) a kind may use, not how many props of a kind stand on a floor (PLAN OD-12).
- Wall board: kept, 52 x 4 x 30 (PLAN OD-19). It hangs in place of the second window strip of a back wall where it fits: window and board, or window, board, and window; where neither fits, the windows of 0051 stay (SPEC FR-007).
- Lead room: a room prop may stand where the focus ring of a desk can show, because the ring is drawn over the scene; the lead room has two places (SPEC FR-005, A13; PLAN D6).
