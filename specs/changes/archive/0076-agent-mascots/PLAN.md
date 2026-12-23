---
status: completed
spec: specs/changes/archive/0076-agent-mascots/SPEC.md
commits: per-task
approved_by: owner (go-ahead to implement, 2026-12-18)
approved_at: 2026-12-18
---

# Plan: Office mascots wherever an agent shows a small icon (0076)

## Summary

Every small icon of an agent goes through one component, `character.svelte`. The plan changes that component, so all places change together: it shows a still picture of the agent's Office mascot, with the status eyes and the sleep sign on top, and the 0032 character only when no picture loads. The pictures are SVG files made at build time from the same three.js parts that the scene draws, by a generator script that a unit test checks against the files. The runtime loads only the files, so a place works while the scene is Unavailable.

Most of the generator exists already: the stopped change 0069 (local branch `feat/0069-flat-mascots`, commits `ed84689`, `11786da`, `b1cd3eb`) built it for the removed Flat view and passed an independent plan review. This plan ports those three commits onto `main`, adds the `pi` mascot (shipped after 0069 stopped), keeps the 0032 art as the last fallback, and drops the parts that belonged to the Flat desk (the laptop layer).

**Shape of the work:** 6 tasks (T0 to T5), one pull request, one signed commit per task. **Main risk:** picture size (the `gemini` arch was 204 KB in 0069) and the speed of the Organization view with 200 rows (PB-4). **Blockers:** none.

## Goal

FR-001 to FR-003, the MODIFIED entries, PB-1 to PB-4, and SC-001 to SC-006 of the spec hold on the delivered state.

## Context (paths found)

Frontend paths are under `src/apps/desktop/src/`. `C/` = `shell/assets/characters/`, `I/` = `shell/building/isometric/`.

- **One component, five places.** `C/character.svelte` (`command`, `status` props) draws the 0032 art (`C/<kind>.svg`, `C/placeholder.svg` through `C/character-sources.ts` and `characterArtOf` in `C/character-kind.ts`) with eyes from `C/eye-shapes.ts` at `C/eye-anchors.ts`. It is used by `app.svelte:352` (the `character` snippet for `organization-row.svelte` and `needs-you-section.svelte`), `shell/agent-region/agent-header.svelte:69`, `shell/agent-region/archived-header.svelte:26`, `shell/short-needs-you.svelte:77`, and `shell/building/desk.svelte:172` (the branch `sceneArt === null`, which no caller reaches since 0072: `isometric-building.svelte:447` always passes `sceneArt`). That is the full list of places of FR-001.
- **The scene's mascots.** `I/mascots.ts`: `CHOSEN_MASCOTS` (claude, codex, gemini, opencode, pi, general), `partMakersOf(kind)` (chosen, kind mascot, general chosen, general kind), `mascotGeometry(kind, isFaded)`, `eyeInkOf`, `isSeeThroughWhenFaded`, `FADED_OPACITY` 0.55. Colors in `I/art/mascot-colors.ts` (the raw-color rule allows hex only there and in `C/`). The scene picks the eyes with `lookOf(status)` and `eyeVariantOf` (`I/character-atlas.ts`); `lookOf` fades only `stopped` (and closes the eyes with a sleep sign for `asleep`, not faded).
- **The 0069 work.** `ed84689` adds `C/mascot-looks.ts` (eye ink per look, three.js-free), `I/light.ts` (`shadeOf`), and a parts map in `I/mascots.ts`; `11786da` adds `I/flat-mascot-picture.ts` (BSP-sorted projection to SVG, linear-space gradients), `scripts/flat-mascot-pictures.ts` (`bun run art:flat-mascots`), the drift test, and 20 files in `C/mascots/`; `b1cd3eb` changes the component, `characterArtOf`, moves `svgImageSource` to `C/svg-image-source.ts`, adds `data-mascot` on the component and on the scene desk span, and adds `flat-eyes-place.spec.ts`. Dry-run merges onto `main` conflict in `I/mascots.ts`, its spec, `package.json`, `character-kind.spec.ts`, `desk.svelte`, and `e2e/office-building.spec.ts` (pi and 0072 landed since).
- **Security policy.** `src-tauri/tauri.conf.json` allows `img-src 'self' data:`, so an `<img>` with a `data:image/svg+xml` URL needs no change.
- **Archived agents** are stopped by the archive (0044), so their status `stopped` gives the faded look through `lookOf`.
- **Tests and fixtures.** `e2e/support/building-fixtures.ts` `openUnavailableWindow`, `e2e/support/mock-core.ts` `checkedUnavailable`; `e2e/organization-criteria.spec.ts` holds the 200-agent checks of 0040/SC-008; `expectNoSeriousViolations` for scans.
- **Living specs.** `specs/living/office-scene/SPEC.md` (249 lines) holds 0032/FR-001 and 0032/SC-007; `specs/living/office-isometric/SPEC.md` (360 lines) holds 0051/FR-009 and 0051/A15.
- **Gates.** `bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, `bun run e2e`; heavy runs only through the floor's heavy-run lock, one at a time.

## Decisions

- **D1 Pictures at build time (FR-003).** Ported from 0069 D1/D2 unchanged in method: the generator takes the merged triangles of `mascotGeometry` for each look, keeps the front faces, projects them with the scene camera, sorts them with a BSP tree, shades them with the scene light (`I/light.ts`), and writes SVG in the 0032 view box 0 0 64 64. The runtime reads only the files, so it loads no three.js and needs no WebGL (FR-003, SC-003). Rejected: rendering with three.js at run time (needs WebGL, which is often the reason the scene is Unavailable) and hand drawing (drifts from the scene).
- **D2 Files and fallback chain (FR-001, SC-005).** `C/mascots/` holds, per kind of `CHARACTER_KINDS` (now 6 with `pi`), `<kind>-kind.svg` and `<kind>-kind-faded.svg`, and for each kind with a chosen look `<kind>.svg` and `<kind>-faded.svg`: 24 files. `characterArtOf` tries the chosen look, the kind mascot, the general chosen look, the general kind mascot (the order of `partMakersOf`), then the 0032 art of the kind (`C/<kind>.svg`, which stays in place), then `C/placeholder.svg`, then nothing. This differs from 0069, which moved the 0032 art away: FR-001 of 0076 names the 0032 character as the last fallback. The 0032 art keeps its laptop groups; the mascot pictures have no laptop (D4).
- **D3 Eyes, sleep sign, and fade follow the scene (FR-001, SC-001, SC-004).** The component keeps `lookOf(status)` for the eye shape and gaze, draws them in `eyeInkOf` of the look that shows (`C/mascot-looks.ts`), keeps the sleep sign, and picks the `-faded` picture when `look.isFaded`. A see-through kind fades as a whole at 0.55; `opencode` keeps its picture opaque (washed colors), as in the scene. Reading of the spec: "the faded form while the agent is not running or is asleep" is taken as the scene draws it, which is the reference of FR-001 and SC-001: faded while stopped (archived agents are stopped), closed eyes and the sleep sign while asleep. A scale factor `s` (from 0069 T2) keeps the tallest picture inside the frame and applies to the picture, the eyes, and the sleep sign together.
- **D4 No laptop on a small mascot.** The Office mascot has no laptop (the desk carries it), so the small icon shows none either; the status stays readable through the eyes, the glyph, and the text (FR-002). The `laptop.svg` of 0069 is not ported.
- **D5 Picture as `<img>` (FR-003, PB-4).** The component shows the picture as an `<img alt="">` with a `data:image/svg+xml` URL made once per file in `C/character-sources.ts`, so 200 rows share 24 decoded images and gradient ids never collide; the wrapper keeps `aria-hidden="true"`, so the places keep their accessible names (FR-003, SC-006). Size of each place is unchanged: the component fills the box its place gives it.
- **D6 Size limit.** 0069 Amendment 1 holds: at most 240 KB per picture and 800 KB for the set, checked by a unit test; T4 confirms PB-4 with the 200-agent checks of `organization-criteria.spec.ts`.
- **D7 Test hooks.** The component gets `data-mascot="<kind>:<look>"` (`chosen`, `kind`, `art`, `placeholder`) and the scene desk span (`desk.svelte`, `data-scene-art`) gets the same from `mascotLookOf(kind)`, so SC-001 compares the two in one e2e run. Both are hidden from assistive technology.
- **D8 Icon color.** The pictures carry fixed colors and no CSS variable, so the icon color choice (0071) does not change them (FR-001).
- **D9 Shared files.** The agent briefing branch in flight touches the agent server; this plan touches only frontend files under `C/`, `I/`, `desk.svelte`, `package.json` (one script line), tests, and specs, and no agent server file.
- **D10 Constitution check.** Desktop only; no server, wire, or stored value; no new dependency; SPDX header on each new source file (generated SVGs, like the 0032 art, carry none); no provider file, logo, or wordmark; public text names no vendor beyond the CLI names; signed Conventional Commits with no attribution lines.
- **D11 Ship.** The MODIFIED 0032/FR-001 and 0032/SC-007 replace their text in `office-scene`; the MODIFIED 0051/FR-009 and 0051/A15 replace theirs in `office-isometric`; the ADDED FR-001 to FR-003, PB-1 to PB-4, SC-001 to SC-006, edge cases, and A1 to A3 go to `office-scene` (about 40 lines, stays under 400). The change directory moves to `specs/changes/archive/`.

## Scope

In: D1 to D11, the generated pictures, the tests named per task, the living spec merge, and the archive move. Out: the spec's Out of scope list; new mascots or colors; any change to the scene output; any server or wire change.

## Tasks

### T0 Approve the spec and the plan

Write `status: approved`, `approved_by`, `approved_at` in the spec (approval by the independent spec review of #326) and in this plan, and tick the last checklist box. **Acceptance:** frontmatter set; `prettier --check` on the change directory. Commit `docs(spec): approve the agent mascots plan (0076)`.

### T1 Mascot looks and light apart from the scene (port of `ed84689`; D3)

Cherry-pick `ed84689`, resolve `I/mascots.ts` and its spec against `main` (pi in `CHOSEN_MASCOTS`, `PI_CELLS`), and add `pi` to `C/mascot-looks.ts` (chosen look `dark` ink, kind mascot ink by contrast). **Acceptance:** scene output unchanged (`mascots.spec.ts`, `character-atlas.spec.ts`, `scene` unit tests pass); the test that both kind lists match covers `pi`; `bun test src`, `check`, `lint`, `format:check`. Depends on T0.

### T2 The picture generator and the 24 pictures (port of `11786da`; D1, D2, D6)

Cherry-pick `11786da` without its spec files, resolve `package.json` (one script `art:flat-mascots`), run the generator, and commit the 24 files including `pi`. **Acceptance:** the drift test regenerates every picture and matches its file; every picture fits the frame after `s`; size test: each file at most 240 KB, set at most 800 KB; `bun test src scripts` green. Depends on T1.

### T3 The component draws the mascot (port of `b1cd3eb` without the laptop; D2 to D5, D7, D8)

Port the component, `characterArtOf` chain with the 0032 art and the placeholder at the end, `C/svg-image-source.ts`, `data-mascot` on the component and the scene desk span, and `flat-eyes-place.spec.ts`. Do not move the 0032 art; do not add `laptop.svg`. **Acceptance:** unit tests: the chain for each kind with the chosen picture, the kind picture, the general pictures, the 0032 art, and the placeholder missing in turn (SC-005, 6 kinds); eyes and sleep sign at the picture's anchors within 0.5 art unit; `opencode` faded keeps an opaque picture; no CSS variable in any picture (D8). `bun test src`, `check`, `lint`, `format:check`. Depends on T2.

### T4 End-to-end checks (SC-001 to SC-006, PB-1 to PB-4)

New `e2e/agent-mascots.spec.ts`: 6 agents of the 6 kinds; Organization rows, the agent header, the archived header, and the Needs you list (both lists) show `data-mascot` equal to the desk's and the eye shape of the status (SC-001); no `.character` without `data-mascot` and no `img` with the 0032 art where a picture exists (SC-002); with the scene Unavailable, 6 of 6 rows show their mascots (SC-003); status changes within 2 s and the archived row faded (SC-004); `expectNoSeriousViolations` with the tree open and the row accessible names unchanged (SC-006); row height and header layout unchanged (PB-1, FR-003). Adjust existing e2e files that assert the 0032 art in these places. **Acceptance:** the new file passes twice; `organization-criteria.spec.ts` (PB-4), `organization*.spec.ts`, `agent-region.spec.ts`, `agent-archived-region.spec.ts`, `next-waiting.spec.ts`, `office-building.spec.ts`, `office-isometric-only.spec.ts` pass; full Playwright suite once through the lock. Depends on T3.

### T5 Ship and docs (D11)

Merge the entries into `office-scene` and `office-isometric` as D11 says, archive the change directory, and add one line to the Isometric scene bullet of `docs/ARCHITECTURE.md` (the small icons use the generated pictures, made by `bun run art:flat-mascots`). **Acceptance:** links resolve; living specs under 400 lines; public-text scan clean (no office or agent names, no card keys, no em or en dash, no arrows); `format:check`. Depends on T4.

## Traceability

| Criterion                                                | Tasks      | Evidence                                                                     |
| -------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------- |
| FR-001                                                   | T1, T2, T3 | chain unit tests, `data-mascot` e2e in every place                           |
| FR-002                                                   | T3, T4     | status change e2e (2 s), archived faded e2e                                  |
| FR-003                                                   | T2, T3, T4 | no three.js import in `C/`, Unavailable e2e, accessible names and layout e2e |
| MODIFIED 0032/FR-001, 0032/SC-007, 0051/FR-009, 0051/A15 | T5         | living spec diff                                                             |
| PB-1                                                     | T4         | layout and text assertions in the places                                     |
| PB-2                                                     | T1         | scene unit tests unchanged                                                   |
| PB-3                                                     | T4         | Unavailable e2e                                                              |
| PB-4                                                     | T2, T4     | size test, `organization-criteria.spec.ts` 200-agent checks                  |
| SC-001                                                   | T4         | 6 kinds x 3 places compared with the desk                                    |
| SC-002                                                   | T4         | count of `.character` without `data-mascot` = 0                              |
| SC-003                                                   | T4         | Unavailable e2e 6 of 6                                                       |
| SC-004                                                   | T4         | status e2e 5 of 5, archived 1 of 1                                           |
| SC-005                                                   | T3         | chain unit tests, no error thrown                                            |
| SC-006                                                   | T4         | axe scan, accessible names                                                   |

## Commit strategy

One signed commit per task, Conventional Commits (`docs(spec)` T0, `refactor(desktop)` T1, `feat(desktop)` T2 and T3, `test(desktop)` T4, `docs` T5); every commit passes the unit tests and the e2e files it touches; no attribution lines; no push.

## QA and evidence

Unit tests per task; the new e2e file twice; the touched e2e files once; the full Playwright suite once through the heavy-run lock; a screenshot of the Organization view with the 6 kinds, light and dark, as evidence under `.agents/work/0076-agent-mascots/evidence/`.

## Final verification

All gates green on the last commit: `bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, the full e2e suite; the traceability table has evidence for every row; the deviation of D3 (asleep shows the sleep sign, not the faded form, as the scene does) is reported.
