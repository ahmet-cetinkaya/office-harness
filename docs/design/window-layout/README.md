# Window layout design

A fixed copy of the design chosen for the window layout. The owner chose the dark design on 2026-11-28 and approved the light theme on 2026-11-30.

- `index.html`: the dark theme.
- `light.html`: the light theme.
- `deck.css`: the styles of both pages.
- `characters.html`: the contact sheet of the character art.
- `art-checklist.md`: the review of the character art.

## How to read it

- The pages use sample data: 30 agents, 7 Needs you items, wait times such as "15 min".
- Some text in the pages is under 12 px. The build does not follow that: the text floor is 12 CSS px (see `specs/changes/archive/0033-window-accessibility/SPEC.md`).
- The Turkish captions of the contrast tables are the design author's.
- The specs under `specs/changes/archive/0031-window-regions`, `0032-office-building`, and `0033-window-accessibility` rule. Where a page and a spec differ, the spec is right.
- The colour tokens are ported to `src/apps/desktop/src/styles/tokens.css`. That file is the one source of colours. These pages do not change.

The pages open in a browser with no network access. No text was removed from the copy.
