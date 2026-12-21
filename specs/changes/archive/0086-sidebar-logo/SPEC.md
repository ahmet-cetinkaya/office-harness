---
status: shipped
shape: small
capability: app-appearance
supersedes: 0083/FR-007, 0083/SC-005
approved_by: ahmet-cetinkaya
approved_at: 2026-12-20
---

# 0086: A larger tiled app icon in the sidebar

## Intent

The owner found the app icon at the top of the sidebar too small and hard to make out. 0083/FR-007 showed the building alone at 24 CSS px: the size of the view icons under it, and in the light theme its roof in the main text color hid the shape. This change shows the app icon on its tile, larger, so it reads as the app icon in both themes.

## Modified requirements

- **0083/FR-007** (US3): THE SYSTEM SHALL show the app icon in the navigation header at 36 CSS px, in the colors of the current icon color choice, on its tile cut close to the building (52 of the 512 view box units off each side), and centered in the sidebar while the sidebar shows icons only.
  - Was: the building alone, without its tile, at 24 CSS px.
  - Why: the bare building was too small, matched the size of the view icons, and lost its shape in the light theme; the tile carries its own dark ground.
- **0083/SC-005:** An e2e test finds the navigation header icon on its tile, 36 CSS px wide, and centered over the view icons while the sidebar shows icons only.
  - Was: the test found the icon without its tile.
  - Why: follows the change of 0083/FR-007.

## Out of scope

- The app icon in the About screen and the Settings previews: unchanged.
- A contrast rule for the tile edge against the sidebar ground.
