---
status: completed
spec: specs/changes/archive/0081-agent-signal/SPEC.md
commits: per-task
approved_by: orchestrator dispatch (implement while the spec gate runs; spec changes are forwarded)
approved_at: 2026-12-18
---

# Plan: A light signal between agents in the Office view (0081)

## Summary

When the office records an accepted action of one agent toward another agent, a thin line in the theme accent shows between the two desks, a soft pulse of light runs along it from the sender to the receiver, the receiver's desk glows, and the line fades. The signal is drawn in a separate SVG layer over the scene canvas and under the plates, so the WebGL scene and its files do not change. A pure scheduler applies the limits of FR-004 (join per pair, 6 at once, 350 ms apart, drop after 1 s), and a pure envelope gives the smooth rise and fall of FR-003.

**Shape of the work:** 6 tasks (T0 to T5), one pull request, one signed commit per task. **Main risk:** the frame and memory budgets of 0051/SC-007 to SC-010 on the reference computer cannot be measured here; the plan proves the frame cap and the idle rule in e2e and reports the rest as an owner check. **Blockers:** none for the work; the spec is `draft` with its gate running, and the orchestrator forwards any spec change (the decisions that a gate finding can move are marked "adjustable").

## Goal

FR-001 to FR-009, the three MODIFIED entries, PB-1 to PB-5, and SC-001 to SC-010 of the spec hold on the delivered state, with SC-007 (reference computer budgets) partly proven and the rest reported.

## Start gate

The orchestrator's dispatch starts the work before the spec is approved. The gate's findings were folded into the spec at 0126130 (merged to main as dde8243, still `draft`); this plan follows that text. D6, D8, and D10 changed with it (early fade, wait for a new desk, color rule).

## A1: the event kinds reach the app

Checked in the server code (read only; no server change). Every entry carries a target (`bridges/action_recorder.rs:48`), and the actor is the scope's actor (`agent/application/.../action_journal.rs:78`).

| Kind                  | Agent actor, other agent target                             | Published as `action.recorded`        | Notes                                                                                                                                                                                                                                         |
| --------------------- | ----------------------------------------------------------- | ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| directive             | yes (`send_directive_handler.rs:1534`, `:1465` when queued) | yes (`server/agent_call.rs:442`)      | a queued directive is recorded when queued; typing it later writes no entry (matches the spec edge case)                                                                                                                                      |
| report                | yes, to the parent (`directive_bridges.rs:949`)             | yes (`agent_call.rs:517`)             | a report to the person has the sender as target: filtered as "self" (A2)                                                                                                                                                                      |
| create                | yes (`create_agent_handler.rs:190`)                         | yes (`server/agent_requests.rs:527`)  | target is the new agent; its desk may show after the entry (D8)                                                                                                                                                                               |
| start, stop, new_task | yes (their handlers)                                        | yes (`agent_requests.rs:527`)         |                                                                                                                                                                                                                                               |
| definition_change     | yes (`update_definition_handler.rs:257`)                    | yes (`agent_requests.rs:397`, `:527`) |                                                                                                                                                                                                                                               |
| continue              | **no**                                                      | n/a                                   | an agent cannot request a continue (`agent_call.rs:37-48` allowlist); a directive that wakes an agent records `wake`. **Gap reported; no event added (A1).** The filter still accepts `continue`, so it shows if the office ever records one. |

Refusals with an agent actor record the caller as target or kind `refused`: both filtered. Only the directive kind has a server test that asserts the published agent-actor entry (`tests/agent_directive.rs`); the plan adds no server test (no server change).

## Context (paths found)

All frontend paths are under `src/apps/desktop/`.

- **The entry:** `src/modules/audit/models/action-entry.ts` (`ActionEntry { id, actor, agent_id, action, result, at, detail }`; `actor` is `"user"`, `"office"`, `"agent:<id>"`, or `"schedule:<id>"`; `result` is `"ok"` or error text; `ACTION_OK`).
- **The event:** `src/modules/agent/state/office-events.ts` (`EVENT_ACTION_RECORDED`, `readActionRecorded`), handled in `src/modules/agent/state/office-controller.ts` (`case EVENT_ACTION_RECORDED`, about line 429). The controller watches the one event channel once (`core/api/tauri-core-client.ts` fan-out has no unsubscribe, so a view must not call `watchEvents` itself).
- **The view:** `src/shell/building/building-view.svelte` mounts `isometric/isometric-building.svelte` only while the scene shows (not in Preparing or Unavailable). The building root holds a sticky `canvas` (`pointer-events-none`, `aria-hidden`), then the CEO floor (sticky `z-10` while pinned), then the scrolling floors; desks are positioned divs with `z-(--layer)`. `drawFrame` computes the view window (`view.top` = canvas top minus root top).
- **Geometry:** `isometric-layout.ts` (`IsometricLayout.floors[]: IsometricFloor { floor, top, height, isPinned, desks: IsometricDesk[] }`, `IsometricDesk.artBox: ScreenBox`, `layout.pinnedHeight`). `motion-tick.ts` `isInView` shows the pinned rule (a pinned floor is always in view; others show below `view.top + pinnedHeight`).
- **Motion:** `src/shell/building/motion.ts` (`REDUCED_MOTION_QUERY`, `isMotionOff`); the view re-reads the query on focus because some web views send no change event.
- **Colors:** the theme accent of 0071 is the token `--pri` (`styles/tokens.css`; `modules/icon-color` sets it per palette: 14 palettes, a dark and a light accent each). The floor is `--iso-floor` (`#3b3026` dark, `#e3c8a0` light), which no palette changes. `src/shared/contrast.ts` (`contrastRatio`). Measured: every accent is 3.85:1 or more against its theme's floor (28 of 28).
- **Tests:** unit `bun test src scripts`; e2e `e2e/` with `e2e/support/mock-core.ts` (`window.__mockCore.pushEvent(event)` injects a server event), `e2e/support/isometric-fixtures.ts` (`openOfficeWindow`, `setPageHidden`, `loseSceneContext`, `recordLiveTexts`, `timesSaid`), `page.emulateMedia({ reducedMotion })`.
- **Parallel change:** PR #329 (0076) edits `shell/building/isometric/` (moves `shadeOf` to `light.ts`, edits `scene.ts`). This plan does not touch `scene.ts`; its edits to `isometric-building.svelte` and `building-view.svelte` are small additions, expected to rebase cleanly.

## Decisions

- **D1 (drawing layer):** the signals draw in one `<svg>` overlay, `signal-layer.svelte`, placed right after the scene canvas in `isometric-building.svelte`, with the canvas's placement (sticky, same top and height, negative bottom margin), `aria-hidden="true"`, `pointer-events: none`, no tab stop. DOM order puts it over the canvas and under every floor group, plate, and card (FR-002, FR-008, SC-009). It renders no element while no signal runs. Reason: an SVG layer adds no WebGL object (A4), keeps `scene.ts` unchanged (parallel PR), costs no backing store while idle (a full-view 2D canvas would cost several MB, over the 2 MB budget of SC-007), and its clip is the view box (FR-006).
- **D2 (the source):** the office controller gets `watchActions(listener): () => void`; its `EVENT_ACTION_RECORDED` branch calls the listeners with the entry, before its own details merge. The building view subscribes while it is mounted and passes entries to the signal layer. Only live events reach it, so the entries loaded with an agent's details, and those recorded before the view showed, give no signal (FR-006, FR-009, SC-010). No server change (PB-3).
- **D3 (signal event filter, FR-001):** `signalPairOf(entry)` returns `{ sender, receiver }` only when `result === "ok"`, `actor` is `agent:<id>`, `agent_id` is not null, the two ids differ, and `action` is one of `directive`, `report`, `create`, `start`, `stop`, `new_task`, `continue`, `definition_change`; otherwise null. Direction counts: A to B and B to A are two pairs.
- **D4 (scheduler, FR-004; adjustable):** a pure `createSignalSchedule()` with `now` passed in:
  - join: the first event of a directed pair opens a 2 s window, fixed from that event; later events of the pair inside the window add nothing (they are absorbed whether its signal waits, runs, or has ended);
  - a new signal waits in arrival order; it starts when fewer than 6 run and the last start is 350 ms or more ago (350 ms spacing also caps starts at 3 in any second);
  - a signal that has waited more than 1 s is dropped and never shown;
  - at start, the layer's `canStart` check runs (both desks show and part of the line is in view); a signal that fails it is dropped, is not retried, and uses no slot (gate finding 7);
  - `endAll()` clears running and waiting signals (reduce motion, hidden window, scene loss).
- **D5 (timing and light, FR-003; adjustable):** duration = clamp(800 + 1.6 ms per px of line length, 800, 2400). Brightness rises over the first 360 ms and falls over the last 360 ms with a smoothstep curve (no step, no flash); the pulse runs from sender to receiver between 0 and duration − 360 ms with an ease-in-out; the receiver glow rises as the pulse arrives and falls with the line. The line peaks at 45 percent opacity, 1.5 px wide; the pulse core is the full accent, 3 px radius, with a soft radial halo; the glow is a radial gradient of 14 px radius at 60 percent.
- **D6 (early end, FR-003):** a signal that ends because reduce motion turns on, or because its sender or receiver stops showing, fades out over 160 ms (`EARLY_FADE_MS`, smoothstep, keeping its last line when a desk has gone); a hidden window or a lost scene ends every signal at once with no fade.
- **D7 (geometry, FR-006):** a desk's point is the center of its `artBox`, in view coordinates: `y = artBox.center − floor.top` on the pinned CEO floor, and `y = artBox.center − view.top` on every other floor. A desk shows when its agent has a desk in the layout (the layout already leaves out archived agents and those hidden by the project choice and the search) and, on a scrolling floor, its point is not under the pinned band. The line is in view when the segment meets the view rectangle below the pinned band (or the full view when one end is on the pinned floor). A signal between two scrolling floors is clipped to below the pinned band; one with an end on the pinned floor is not, as it must cross the band.
- **D8 (new desk, FR-001):** when a desk of the pair is not in the layout, the start check answers `DESK_NOT_YET` and the signal keeps waiting; it starts if the desk shows within its 1 s wait, otherwise it is dropped. A line wholly outside the view at start is dropped, not retried, and takes no slot (FR-006).
- **D9 (frames, FR-007):** the layer runs its own `requestAnimationFrame` loop only while at least one signal runs or waits, and redraws at most once per 33 ms (30 per second). It never asks the scene to draw. The scene's idle rule (0 frames) is unchanged because the scene is not drawn for a signal.
- **D10 (color, FR-002, FR-008):** `signal-color.ts` `signalColorOf(accent, floor)` keeps the palette accent (`--pri`) where it reaches 3:1 on `--iso-floor`, and otherwise mixes it in 5 percent steps toward white on a dark floor or black on a light one (a mix with white or black keeps the hue). The layer reads both tokens from its computed style on each drawing, so a theme or palette change shows from the next frame. A unit test checks 28 of 28 palette accents at 3:1 or more and within 10 degrees of hue (SC-008).
- **D11 (stops):** new events are dropped while reduce motion is on, the window is hidden, or the scene has not drawn its first frame. Reduce motion turning on (query `change`, the focus re-read, or a frame that finds it on) fades the running signals (D6); `visibilitychange` to hidden ends them at once. Unmounting the layer (Preparing, Unavailable, scene loss, another view) ends them (FR-006).
- **Constitution check:** the repo has no CLAUDE.md; the project rules applied are the module boundaries (`src/boundaries.spec.ts`: shell imports modules only through their index), no raw colors in components (`shell/theme/no-raw-colors.spec.ts`: colors come from tokens), SPDX headers, and the public-text rules (no em dash, no names of the office).

## Scope

In: FR-001 to FR-009, the MODIFIED entries (merged in T4), PB-1 to PB-5, SC-001 to SC-010 (SC-007 partly). Out: the spec's Out of scope list; any server change; a signal setting; changes to `scene.ts`.

## Tasks

### T0 The signal source and filter (D2, D3; FR-001, FR-009)

Add `watchActions` to the office controller (with its unit test) and `isometric/signal-events.ts` with `signalPairOf` and its unit tests (each FR-001 kind accepted; refused, failed, person, office, schedule, no target, self, other kinds rejected). **Acceptance:** unit tests pass; `signalPairOf` returns a pair for 8 of 8 kinds and null for every excluded case; a listener receives each live entry once and stops after its release function runs.

### T1 The scheduler and the light envelope (D4, D5, D6, D8; FR-003, FR-004)

`isometric/signal-schedule.ts` (`createSignalSchedule`, `signalDurationMs`, `signalLightAt`) with unit tests. **Acceptance:** with a fake clock, 40 events to 40 receivers in 5 s give at most 6 running at every 100 ms sample, no 1 s window with more than 3 starts, starts 350 ms or more apart, and no start more than 1 s after its event (SC-003); 5 events of one pair in 2 s give 1 signal; B to A is not joined into A to B; `canStart` false drops and frees the slot; `endAll` empties both lists; durations are 800 to 2400 ms and longer for a longer line (SC-002); sampled every 1 ms, brightness never changes by more than the smoothstep slope allows and takes 300 ms or more to rise and to fall (SC-004).

### T2 The signal layer in the scene (D1, D7, D9, D10, D11; FR-002, FR-005 to FR-008)

`isometric/signal-geometry.ts` (desk points, line in view, clip rule) with unit tests; `isometric/signal-layer.svelte`; additions to `isometric-building.svelte` (mount the layer, pass layout, view, and first-frame state) and `building-view.svelte` (subscribe through `watchActions`); the palette contrast unit test. **Acceptance:** unit tests for geometry (pinned and scrolling floors, partly and wholly outside, clip rule) and contrast (28 of 28) pass; `bun run check`, `lint`, `format:check` clean; in the built app with the mock, a pushed directive entry shows one line and pulse between the two desks that ends within 2.4 s.

### T3 End-to-end tests (all SC)

`e2e/office-signal.spec.ts`, which reads the layer through its DOM (`[data-signal-layer] [data-signal]` with `data-sender`, `data-receiver`) and counts frames with a `MutationObserver` on the layer. **Acceptance:** SC-001 (20 of 20 pairs from sender to receiver on 3 floors and 12 agents; 30 excluded entries give 0), SC-002 (durations from DOM timing, longest line runs longer), SC-003 (burst counts), SC-005 (reduce motion: 0 of 20; on mid-signal ends within 200 ms; off then the next shows), SC-006 (archived, search-hidden, Preparing, Unavailable, hidden window: 0 signals and no signal after showing again), SC-007 part (no layer mutation while idle for 2 s; at most 30 layer frames in any second while 6 run), SC-009 (0 live-region texts, 0 added tab stops, 5 of 5 clicks on a desk under a line open the agent, plates stay over the layer), SC-010 (reload shows 0 signals), and an axe scan with signals running. The file runs twice green.

### T4 Ship: living spec and docs

Merge the MODIFIED entries and the ADDED requirements into `specs/living/office-scene/SPEC.md` (or the capability the size rules of the spec contract pick), record D6/D8 as the spec's resolution if the gate's revision has not, archive the change directory with this plan, and add one line on the signal layer to `docs/ARCHITECTURE.md` (office scene section). **Acceptance:** links resolve; public-text scan clean (no em or en dash, no office names, no card keys); prettier clean.

### T5 Final verification

Gates on the final tree: `bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, the full Playwright suite once through the heavy-run lock. **Acceptance:** all green; report counts, the reduced-motion e2e result, and the SC-007 gap.

## Commit strategy

One signed commit per task, Conventional Commits: `feat(desktop)` for T0 to T2, `test(desktop)` for T3, `docs(spec)` for T4. No attribution lines, no office or agent names. Never `git add` a whole desktop folder; stage files by name and check that no `node_modules` path is in the commit.

## QA and evidence

Unit tests per module; `e2e/office-signal.spec.ts` twice; the existing office e2e files (`office-isometric`, `office-scene`, `building-motion`, `office-menus`) once after T2; the full suite in T5. Evidence under `.agents/work/0081-agent-signal/evidence/` (not committed): a still of a running signal in the dark and the light theme.

## Final verification

T5's gates on the delivered head, plus the reduced-motion check of SC-005 in the e2e file.

## Rollback

Revert the pull request. No data, setting, request, event, or stored value changes.

## Traceability

| Entry                                   | Tasks and evidence                                                                       |
| --------------------------------------- | ---------------------------------------------------------------------------------------- |
| FR-001, US1/S1 to S4, SC-001            | T0 (filter unit), T3 (20 of 20, 30 excluded give 0)                                      |
| FR-002, US1/S5                          | T2 (layer order, accent), T3 (SC-009 plates over layer)                                  |
| FR-003, SC-002, SC-004                  | T1 (envelope, duration units), T3 (DOM timing)                                           |
| FR-004, US2/S1, US2/S2, SC-003          | T1 (scheduler units), T3 (burst counts)                                                  |
| US2/S3                                  | T3 (scroll while signals run: no long task over 50 ms in the page's performance entries) |
| FR-005, US3/S1, SC-005, 0005/FR-009 mod | T2 (D11), T3 (reduce motion)                                                             |
| FR-006, US3/S2 to S4, SC-006            | T2 (geometry units, D11), T3 (hidden, Preparing, Unavailable, archived, search)          |
| FR-007, SC-007                          | T2 (D9), T3 (idle and 30 per second counts); reference computer budgets: owner check     |
| FR-008, US3/S5, SC-008, SC-009          | T2 (contrast 28 of 28), T3 (clicks, tab stops, announcements, axe)                       |
| FR-009, SC-010                          | T0 (live-only source), T3 (reload)                                                       |
| 0032/FR-005 mod, 0032/SC-006 mod        | T1 (smooth envelope), T3; existing `building-motion` e2e unchanged                       |
| PB-1, PB-2                              | T3 (clicks and keys under a line; 0 announcements), existing office e2e files            |
| PB-3, PB-5                              | T0 (no server change; controller merge unchanged)                                        |
| PB-4                                    | T2 (D9: scene not drawn for a signal), T3 (idle count)                                   |

## Risks

- Desk points from `artBox` centers may sit on the plate rather than the desk top; mitigation: the point is a named offset in `signal-geometry.ts`, set from a still in T2.
- WebKitGTK sends no reduced-motion change event in some versions; mitigation: D11 re-reads on focus, as the scene does.
- Software WebGL in e2e is slow; the layer is DOM, so its timing does not depend on the scene's frame rate.
