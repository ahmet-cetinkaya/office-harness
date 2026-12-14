# Data model: 0070 Isometric only

One stored value changes: the `last_view` setting of the desktop app loses its style field. Nothing else is stored, no table changes, and the server needs no change.

## Last view (`last_view` setting)

The desktop app stores the last view as JSON text with `settings.set`. The server checks only the size, that the text is an object, and that `project` and `agent` are text or null and `terminal_open` is a boolean; it stores the text as it is and ignores every other key (`src/modules/agent/domain/src/value_objects/settings.rs`, `parse_last_view`). So removing a key needs no server change and no migration.

| Field           | Before this change                                          | After this change                                             |
| --------------- | ----------------------------------------------------------- | ------------------------------------------------------------- |
| `project`       | text or null                                                | unchanged                                                     |
| `agent`         | text or null                                                | unchanged                                                     |
| `terminal_open` | boolean                                                     | unchanged                                                     |
| `view`          | `office` or `organization` (old aliases read as before)     | unchanged                                                     |
| `agent_tab`     | a tab of the agent region                                   | unchanged                                                     |
| `office_style`  | `isometric` or `flat`; missing or unknown read as Isometric | not read, not written (FR-001)                                |
| `scene_check`   | `{ result, reason, app_version }` or missing                | unchanged; the code already stores `reason` and `app_version` |

### Read rules

- A stored `office_style` of any value or type (`flat`, `isometric`, an unknown word, a number, an object) is ignored. The rest of the last view is read as for a last view without it (FR-001).
- A text that is not the documented shape gives the default view, as before (PB-4).
- `scene_check` is read as before: a malformed value, or one whose `app_version` is empty or differs from the running app, reads as not checked (0051/FR-006).

### Write rules

- The next store after the update writes no `office_style` key (FR-001, SC-002).
- `scene_check.reason` is `cannot_start` or `too_slow` when `result` is `unavailable`, and null when it is `available`. A loss ("lost") is never stored. A result made while the app cannot tell its own version is stored with an empty `app_version`, which no later start reads (0051/FR-006).

### Compatibility

- **Upgrade.** An earlier version's `office_style` stays in the stored text until the first store of this version, which drops it. The app version changed, so the stored `scene_check` reads as not checked and the speed check runs once (SPEC A9).
- **Downgrade.** An earlier version that reads a last view without `office_style` shows its default, Isometric (SPEC edge cases). Before the first store of this version, the earlier version still reads the old value.
- **Rollback.** Reverting this change brings the style control back. Stored views without `office_style` read as Isometric in the reverted code, so no data is lost.
