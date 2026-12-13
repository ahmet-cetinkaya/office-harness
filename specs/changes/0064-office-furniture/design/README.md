# Mockup page for the furniture look (0064)

This folder holds the mockup page of PLAN T2 (row T2a). The owner uses it to pick the look of each prop kind (blocker B1). The style is already chosen: look A, low-poly solid shapes with one flat color for each face, in the palette and the light ratios of the 0051 room.

- `furniture.html`: the page. One file, hand-written HTML and inline SVG, no dependency, no network request, no font, and no image file. Open it in a browser from disk (`file://`). It follows the light and the dark theme of the system, and a button on the page switches the theme.
- `furniture-light.png` and `furniture-dark.png`: full-page screenshots at 1440 px width.

## How to open it

Open `furniture.html` in any current browser. Click a form (A, B, C) or a color to see it in the team floor scene at the top. Nothing is saved.

## What the page shows

- A team floor of 8 agents at 1200 px (building width 1128, 5 desk columns) in the 0051 look, with desks, laptops, plain block mascots, the lead room in the back left corner, and example props.
- For each room kind and each desk kind, 2 or 3 forms (A, B, C), its footprint cap (width x depth x height, world units), and 3 color choices.
- The numbers of the measurement (R1 and R4 of `research.md`).
- The finding on the wall board, and the B1 questions.

No prop carries a word or a letter. Marks on a board or a book are bars and dots.

## Light

Each face is the tone of the part times a light share: top 1.00, front 0.61, right side 0.35. The shares come from the scene light of 0051 (soft light 0.35, direct light 0.708 from above, in front, and a little from the left). The dark theme uses the dark tokens with the same shares.

## Forms, caps, and tones

The size of a form is its measured extent and is printed under it on the page. Colors are the tones of `tokens.css` (light value, dark value) or the fixed decoration colors of `art/decor-colors.ts` (the same in both themes). Secondary parts use a fixed charcoal (`--lap-k`, `#3a3a3a`), dark wood (`--iso-frame`), glass (`--iso-glass`), or paper.

| Kind                  | Cap (w x d x h) | Form A                                 | Form B                                            | Form C                             | Color 1            | Color 2              | Color 3              |
| --------------------- | --------------- | -------------------------------------- | ------------------------------------------------- | ---------------------------------- | ------------------ | -------------------- | -------------------- |
| Closed cabinet        | 56 x 24 x 40    | tall box, two doors                    | low cabinet on four feet, two drawers             | two stacked boxes, stepped         | `--desk-t`         | `--iso-frame`        | chair `#5d6873`      |
| Seating               | 64 x 30 x 30    | sofa with back and arms                | bench on two legs, seat pad                       | two six-sided poufs                | chair `#5d6873`    | hill `#7ea58a`       | book-red `#c46a4a`   |
| Water or coffee point | 24 x 22 x 44    | cooler: box with a six-sided jug       | tall tapered dispenser                            | coffee point: machine on a stand   | paper `#f7efe0`    | chair `#5d6873`      | book-blue `#4f7fa8`  |
| Floor lamp            | 14 x 14 x 56    | round base, six-sided shade            | square base, boxy shade                           | globe made of two six-sided pieces | paper `#f7efe0`    | screen-lit `#f4e9a8` | book-gold `#d8b24a`  |
| Wall board (hung)     | 52 x 4 x 30     | framed board with bars and dots        | board with a rail, a ledge, and three plain notes | two side-by-side boards            | paper `#f7efe0`    | hill `#7ea58a`       | `--iso-glass`        |
| Cup                   | 10 x 10 x 9     | six-sided cup, wider at the top        | square mug with a handle                          | eight-sided tumbler with a band    | paper `#f7efe0`    | book-red `#c46a4a`   | book-blue `#4f7fa8`  |
| Desk lamp             | 14 x 14 x 14    | small base, thin neck, six-sided shade | dome on a short neck                              | cube lamp with a light bar         | `--lap-k`          | book-gold `#d8b24a`  | chair `#5d6873`      |
| Stack of paper        | 18 x 14 x 6     | three offset sheets                    | two small stacks                                  | stack on a tray                    | paper `#f7efe0`    | screen-lit `#f4e9a8` | hill `#7ea58a`       |
| Small plant           | 14 x 14 x 14    | pot with three leaf points             | pot with a leaf ball                              | pot with a cactus                  | `--pot-t`          | book-red `#c46a4a`   | chair `#5d6873`      |
| Book                  | 18 x 13 x 4     | closed book, pages visible, bars       | two books on top of each other                    | thick book with a band and dots    | book-red `#c46a4a` | book-blue `#4f7fa8`  | book-green `#6a9a6f` |

Themed tone values (light, dark): `--desk-t` `#b48d68`, `#7d654f`. `--iso-frame` `#8a6f4d`, `#6e5a45`. `--pot-t` `#8a6c55`, `#6e5644`. `--iso-glass` `#a0c8d7`, `#5a7a88`. `--lap-k` `#3a3a3a` in both themes. The scene also uses `--iso-floor`, `--iso-plank`, `--iso-wall`, `--iso-rug`, `--iso-carpet`, `--iso-shadow`, and `--pane`.

The mascots in the scene are plain blocks in the book colors and the chair slate. They are not art of any tool.

## Numbers on the page

- SC-001 at 1200 px in the first measurement (T1): team floor 4 of target 4, CEO floor 2 of 2, No team floor 3 of 3. No Deviation.
- Late stop (T5, placed props on the real layout): SC-002 0.999 passes and PB-2 holds, but 0 of 1,000 team floors of 8 agents at 1200 px show a lead room prop (FR-004), and 315 of 1,000 show 4 kinds (SC-001). The lamp's one place lies inside the area that the focus ring of the lead desk can take. With that area open to props: lead room 1,000 of 1,000, 4 kinds on 970 of 1,000, and 13 team floors of 1 or 2 agents still without a lead room prop. Question 4 of the page asks the owner how to go on.
- SC-002 share of the seeded simulation (1,000 offices of 10 teams, target 0.9): no levers 0.000, lever a 0.129, a and b 0.747, a, b, and c 0.999.
- The desk lamp cap is lowered from 22 to 14 high.
- Desk props stand only left or right of the laptop (free height table of R4).
- The lead room fits only the floor lamp, near the left wall.
- The CEO office slots: left of the desk (water point or lamp, lamp only with 3 temp agents) and right of the desk (cabinet, seating, or water point).
- Finding: the wall board fits 0 of 349 back-wall positions, so no wall board shows on any floor as measured. It is not counted toward SC-001.

## Owner decisions

Pending (B1). The owner has not picked yet. When he answers, only the chosen looks stay here and his pick is written in this section and in the Clarifications of `SPEC.md` (row T2b).
