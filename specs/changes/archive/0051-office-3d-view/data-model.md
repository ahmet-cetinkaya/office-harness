# Data model: 0051

No server change and no migration. Two new keys go into the existing `last_view` setting, which is one per desktop app on the machine (0003 A4, 0031). The server checks only the documented keys of `last_view` and ignores unknown keys (`holds_the_documented_shape` in `src/modules/agent/domain/src/value_objects/settings.rs`), and the whole value stays under its limit of 1,024 bytes.

## `last_view` (extended)

| Key            | Type                                                                                                                                    | Meaning                                                                                                                                                                                        |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `office_style` | `"isometric"` or `"flat"`, optional                                                                                                     | The style choice (FR-001). Missing, or a value this version does not know, reads as `"isometric"`.                                                                                             |
| `scene_check`  | object, optional: `result` (`"available"` or `"unavailable"`), `reason` (`"cannot_start"`, `"too_slow"`, or null), `app_version` (text) | The stored speed check result (FR-006). Missing, malformed, or with an `app_version` other than the running app's means "not checked": the check runs at the next show of the Isometric style. |

Example:

```json
{
  "project": null,
  "agent": "a-1",
  "terminal_open": false,
  "view": "office",
  "agent_tab": "terminal",
  "office_style": "isometric",
  "scene_check": {
    "result": "available",
    "reason": null,
    "app_version": "0.9.0"
  }
}
```

## Rules

- The desktop app writes both keys with every write of `last_view`, so a write of another field never drops them.
- An older app reads the value and ignores both keys, and its next write drops them: the next start of a newer app shows Isometric and checks again. This is accepted, as a downgrade is rare.
- A loss of the scene (a lost context), or a failed drawing after a check, makes the scene Unavailable for the rest of the session only and is not stored: the next start shows the scene again under the stored result. A start that fails, in a check or after it, stores `cannot_start`, and a failed drawing during a check stores it too. A scene that shows but draws no frame within 2 seconds counts as a start that fails. A check that is too slow stores `too_slow`. A stored `cannot_start` or `too_slow` stays until "Try again" or an app update.
- Tests set the scene Available or Unavailable by giving `scene_check` with the running app version in the mock `last_view` (spec A12). No other test-only path exists.
