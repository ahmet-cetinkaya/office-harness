---
status: approved
shape: small
capability: agent-panel
supersedes: 0047/FR-001
approved_by: ahmet-cetinkaya (decided on his behalf on 2026-12-13; he may overturn it)
approved_at: 2026-12-13
---

# 0066: Antigravity CLI preset

## Intent

The owner wants the app to name the agent kind that follows Gemini CLI as Antigravity. Antigravity CLI follows Gemini CLI, and it is a separate program, `agy`; `gemini` still runs Gemini CLI. A preset that says Antigravity CLI must therefore start `agy`, and an agent that runs `agy` shows the same character as an agent that runs `gemini`. Agents that already run `gemini` keep working as before.

## Requirements

### MODIFIED

- **0047/FR-001** (US1): THE SYSTEM SHALL show a Command preset field directly below the Command field of the new agent form, with the presets Claude Code (program `claude`), Codex (`codex`), Antigravity CLI (`agy`), OpenCode (`opencode`), and Custom, in this order. _Was:_ Gemini CLI (`gemini`) in the place of Antigravity CLI. (modified by the removal of the Aider preset, owner decision: Aider removed, no release since 2025)

### ADDED

- **0066/FR-001**: THE SYSTEM SHALL show an agent whose command runs the program `agy` with the character kind of `gemini` (0032/FR-001), in every place that shows a character.

### PRESERVED

- **0066/PB-1:** An agent whose command runs `gemini` keeps its command, starts, continues its sessions, and is checked for the sign-in screen as before, and shows the character kind of `gemini`.
- **0066/PB-2:** The command of an existing agent is never changed by this change; the form only shows it under the preset that 0047/FR-006 picks.
- **0066/PB-3:** The kind of every other program, and the general kind for unknown programs, stays as before (0032/FR-001).

## Success criteria

- **0066/SC-001:** In the new agent form, the preset list shows the 6 presets of 0047/FR-001 in its order, and choosing Antigravity CLI with no arguments gives the command `agy` (1 of 1).
- **0066/SC-002:** Agents with the commands `agy`, `agy --flag`, `/home/user/.local/bin/agy`, `AGY`, and `gemini` show the character kind of `gemini` (5 of 5).
- **0066/SC-003:** The Command field of an agent with the command `gemini --model m1` shows the Custom preset with the whole command `gemini --model m1` (1 of 1).

## Edge cases

- A command with arguments: the kind follows the program, which is the first word of the command, without its folder (this change reads 0032/FR-001 so; `agy --flag` is the kind of `gemini`; `codex --model m1` is the kind of `codex`).
- A folder named `agy` in the path of another program (`/opt/agy/run`) does not count; the program is `run`, so the kind is general.
- An existing agent with the command `gemini`: the form shows Custom, because no preset has the program `gemini` (0047/FR-006); the agent keeps working (PB-1, PB-2).

## Assumptions

- **A1:** The server has no adapter of its own for `agy` yet, so an agent that runs `agy` starts as a generic command: it cannot continue a session, gets no sign-in check, and its status comes from its terminal only. The README says so. An adapter for `agy` is a later change, because its session and sign-in behavior must be checked with the real program signed in.
- **A2:** The program name `agy` comes from the install guide of Antigravity CLI, as 0047 A1 takes the other program names from each CLI's own install guide.
- **A3:** The stored kind key stays `gemini`; only the program `agy` maps to it. Decided on the owner's behalf on 2026-12-13; he may overturn it.

## Out of scope

- A server adapter for `agy` (session continue, sign-in check, status hooks).
- A Gemini CLI preset next to Antigravity CLI; an agent that runs `gemini` is edited under Custom.
- A change of the character art of the `gemini` kind.

## Clarifications

- Q: Is the change only the label, with the preset still starting `gemini`? → A: No. Antigravity CLI is the program `agy`, so a label alone would start the wrong program. The preset starts `agy`, `agy` shows the kind of `gemini`, and agents that run `gemini` stay as they are. Decided on the owner's behalf, 2026-12-13.
