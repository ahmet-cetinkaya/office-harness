# Character art checklist

The review of the character art of 0032/FR-001 and 0031/D15. Contact sheet: `characters.html`. Art: `src/apps/desktop/src/shell/assets/characters`.

| # | Item | Check | Result |
|---|---|---|---|
| 1 | The art is original: no logo of a CLI vendor | Read the six SVG files and the contact sheet. Each body is a plain rounded shape with one simple feature (antenna, cap, ears, side discs, or none). No feature copies a vendor mark. | Pass |
| 2 | The art uses no mascot of a CLI vendor | The five kinds differ by body colour and one feature only. None is a known mascot. | Pass |
| 3 | The art uses no brand colour of a CLI vendor | Body colours are violet, gold, red, steel grey, brown, and grey. They are not the orange, the green, the blue gradient, or the grey of a vendor palette. | Pass |
| 4 | No text in the art | `character-kind.spec.ts` fails on a `text`, `tspan`, or `image` element in any SVG. No `<text>` was found. | Pass |
| 5 | The art needs no network | The files are bundled with `import.meta.glob`. A scan finds no `href`, `url(`, or `xlink` reference in the SVG files. | Pass |
| 6 | Each file is small | Each SVG is under 20 KB (`character-kind.spec.ts`). The largest is about 1 KB. | Pass |
| 7 | The art stays distinct in both themes | The contact sheet shows the six characters in the eight statuses on the dark and the light floor. The outline is dark, so on the dark floor a body is told by its fill. | Pass |
| 8 | The eyes follow the table "Eyes by status" | The eight statuses on the contact sheet match the table; `character-eyes.spec.ts` checks each. | Pass |
| 9 | The art is hidden from assistive technology | `character.svelte` sets `aria-hidden="true"` on the character. | Pass |
| 10 | A failed load gives the placeholder | `characterArtOf` gives the placeholder for a missing or invalid source (`character-kind.spec.ts`). | Pass |
