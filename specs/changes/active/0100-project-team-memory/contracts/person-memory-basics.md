# Contract: what 0100 adds to the requests of the desktop app

## The number in a delete question

| Request | Fields | Answer |
|---|---|---|
| `memory.delete_question.open` | one of `team_id`, `project_id`, `agent_id` (the archived agent of a permanent delete) | `question_id`, `entry_count` (every state) |
| `memory.delete_question.close` | `question_id` | `{}` |

While a question is open, for at most 5 minutes, agents cannot write to its scopes. The desktop opens it before it shows the question, keeps the delete action unavailable until the answer is there, and closes it on Cancel. Several questions for one scope can be open; the scope is free again when the last one ends.

`team.delete`, `project.delete`, and `agent.delete` of an archived agent take the new field `expected_memory_entries`. A number other than the current one answers `conflict` with `fields` = `{"memory_entry_count": <n>}`, and nothing changes. A request without the field, from an older client, passes only when the number is 0.

The line in the question: `12 memory entries are deleted with it`, `1 memory entry is deleted with it`, or `No memory entries`.

A confirmation item (0074) of such a delete carries `expected_memory_entries`; the desktop shows the same line. When the number is another one at the acceptance, the item turns stale.

## The rate limit

The setting `limit_memory_writes_per_agent`: 1 to 100, default 20. Label: "Memory writes by one agent".

## The office file

- `counts.memory_entries` in the export result, the import preview, and the import result; `memory.pinned_titles` in the preview and in the import result.
- `memory` = `{"pinned_titles": [...], "left_out": null}` in the answer of the export before the write and in its result; `left_out` is `"too_large"` when the file has no memory for that reason. A count of 0 may be missing in the import result.
- The export result says that earlier versions are not in the file.
