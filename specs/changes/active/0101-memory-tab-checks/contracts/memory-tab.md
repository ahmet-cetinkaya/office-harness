# Contract: the Memory tab (0101)

Every request here is for the person; an agent gets `only the person does this`. `scope` is `{"kind": "team" or "project", "id": "..."}`. Texts come in visible form, which for a kept entry is the stored text: the characters that this form changes are refused at the save, and it leaves joiners and emoji as they are. So an edit can start from the shown text.

## Reading

| Request | Fields | Answer |
|---|---|---|
| `memory.scopes` | none | `scopes`: one row for each scope with something new, changed, or waiting: `scope`, `new`, `changed`, `waiting` |
| `memory.list` | `scope`, optional `after` | `items`, `next`, `newest_change`, `counts` (`active`, `waiting`, `needs_look`, `archived`, `rejected`), `checks`, `review` |
| `memory.entry` | `entry_id`, optional `after` | the entry with `flags`, `last_read_at`, and `parts` (its versions, then its proposals), `next` |
| `memory.seen` | `scope`, `newest_change` (of the first page of the list) | `{}` |

**Pages.** A message on the connection has at most 1 MiB, so both answers come in pages of at most 512 KiB. `next` is the value for `after` of the next page, or null on the last one. The items come in the order of their ids, which no change moves; the window sorts them. It reads every page before it shows the list, and sends `memory.seen` with the `newest_change` of the first page, so that a write in between still counts as new. `newest_change`, `counts`, `checks`, and `review` are in each page. Each page also has `revision`, a number that every change of the scope moves, those of the person too. When a page has another one than the first page, the reading starts again, for the export too, at most 5 times; then the window shows that the memory changes at the moment, with Try again; the folder name is that of the first page.

An item of the list: `item_id`, `entry_id`, `proposal_id` or null, `item_kind` (`entry`, `proposed_entry`, `change`, `removal`), `title`, `text`, `kind`, `source`, `state`, `version`, `author` (`kind`, `id`, `name`), `changed_at`, `reason` (of a removal, else null), `base_version` (of a change or a removal, else null), `marks` (any of `pinned`, `new`, `changed`, `waiting`, `needs_look`), `flags`. A list has at most 200 active entries, 200 waiting, 200 archived, and 200 rejected items, so the window can hold all of them and searches and filters by itself with the rule of 0100/FR-003.

`flags`: `reason` (`similar_title`, `not_read`, `source_gone`), `other_entry_id` or null, `found_at`. `checks`: `daily_check`, `last_check_at`, `sources_checked`, `is_near_cap`, `weekly_review` (`schedule_id`, `agent_id`, `agent_name`, `repeat`, `is_on`, `off_reason`) or null. `sources_checked` is false only when the last check did not find the folder of the project. `review`: `review_id`, `agent_id`, `agent_name`, `started_at`, or null.

## Changing

Each request that changes an entry names `version`, the one that the window shows; another current version answers `conflict` and changes nothing. A broken rule of a field answers `invalid`, with `field`, `rule`, and `message` in the list `fields` of the error, as every form of the office does; a title in use counts as a rule of `title`, and a reached cap names no field. A change that the state of the entry does not allow any more, and a decision on a proposal that another decision settled, answer `conflict`; an entry, a proposal, or a scope that is gone answers `not_found`. Each request that worked answers `entry_id`, `version`, and `state` of the entry after it; after `memory.delete` only `entry_id`. After a `conflict` the window reads `memory.entry` again.

| Request | Fields |
|---|---|
| `memory.save` | `scope` for a new entry, or `entry_id` and `version`; `title`, `text`, `kind`, `source` |
| `memory.pin` | `entry_id`, `version`, `is_pinned` |
| `memory.confirm` | `entry_id`, `version` |
| `memory.archive` / `memory.restore` | `entry_id`, `version`; restore takes an archived or a rejected entry |
| `memory.delete` | `entry_id`, `version` |
| `memory.decide` | `item_id`, `version`, `decision` (`approve`, `approve_edited`, `reject`), and for `approve_edited` `title`, `text`, `kind`, `source` |
| `memory.undo.preview` | `scope`, optional `agent_id` with `since` |
| `memory.undo.run` | `scope`, `agent_id`, `since`, `plan_id` from the preview |
| `memory.export` | `scope`, optional `after` |
| `memory.checks.set` | `scope`, `daily_check` |
| `memory.weekly_review.set` | `scope`, and `agent_id` with `repeat`, or `is_on: false` |
| `memory.review.agents` | `scope` |
| `memory.review.start` | `scope`, `agent_id` |
| `memory.review.end` | `review_id` |

- `memory.decide`: `version` is the current version of the entry that the window shows, for a proposed entry its own. `approve` is refused with `conflict` when `base_version` of the proposal is another one than the current version; `approve_edited` and `reject` pass then. A proposal that another window decided answers `conflict`, also when it is gone because it was approved.
- A title that another active entry has answers `invalid` with `field` `title`; a reached cap answers `invalid` without a field; a save for a scope that is gone answers `not_found`.
- `repeat` has the weekly form of `schedule.save` with one day.
- `memory.checks.set`, `memory.weekly_review.set`, and `memory.review.end` answer `{}`, the last one also when the review had ended already. `memory.review.start` answers `review_id`, `conflict` while a review of the scope is open or a delete is asked, `invalid` on `agent_id` for an agent that cannot review, and `refused` with the reason when its queue takes no request.
- `memory.weekly_review.set` with an agent makes the review schedule, or changes the one that is there and switches it on. `is_on: false` deletes it, so `weekly_review` is null after it. A broken rule answers `invalid` with a line in `fields` for `agent_id` or `repeat`, as `schedule.save` does; a scope that is gone or archived answers `not_found`. The window offers the agents of `memory.review.agents`. The office takes each agent that is no temp and whose reach holds the scope, also a stopped one that is set already.
- `memory.undo.preview` without an agent answers only `writers`; its lists are empty. With one it also answers what the undo does. `since` is Unix time in milliseconds.
  - `writers`: the agents that wrote in the scope, deleted ones too, by name: `agent_id`, `name`, `kind` (`agent` or `temp`).
  - `plan_id`: names exactly this list for the run, or null when there is nothing to undo.
  - `archived` and `reverted`: `entry_id` and the `title` of now. `rejected`: `item_id` and `title`.
  - `kept`: `entry_id`, `title`, `reason` (`changed_later`, `title_in_use`, `version_gone`), and `changed_by`, the author of the later change for `changed_later`, else null.
- `memory.undo.run` answers the numbers `archived`, `reverted`, and `rejected`. When an entry of the list changed, it answers `conflict` and changes nothing; the error data (`fields`) holds the new answer of the preview as `preview`.
- `memory.export` changes nothing and answers `folder_name`, `files` (`name`, `text`), `next`, and `revision`, in pages like the list, with every secret placeholder and every stored secret value already written as "[secret]". The desktop core reads all pages first, then writes them, as it writes the office file: it makes a new folder in the picked one, with "-2", "-3", and so on at the end when the name is taken, replaces no file, and removes what it wrote when a write fails. It refuses a name with anything but ASCII letters, digits, "-", "_", and ".", so the names come from ids and kinds alone. An export without files is refused before a folder is made.
- `memory.review.agents` answers `agents`, those that can review: `agent_id`, `name`, `status`.
- The request of a review shows in the waiting list of the agent with the kind `memory_review` and the person as sender. The person can withdraw it, which ends the review, and cannot edit it.

## Events

| Event | Body | When |
|---|---|---|
| `memory.changed` | `scope`, `new`, `changed`, `waiting`, `newest_change` | an entry, a proposal, a flag, a check setting, or a review of the scope changed, its review schedule changed in any place, or the tab was seen |
| `memory.scope_removed` | `scope` | the project or the team was deleted |

After `client.resync` the window reads `memory.scopes` and an open list again.

## Schedules

A schedule row gets `memory_scope` (`kind`, `id`, and `name` of the scope, or null). With a value the window shows the text as fixed. `schedule.save` then refuses another text, a new temp as target, and a repeat other than weekly on one day. Agent, day, and time stay the person's to change. A schedule of an archived team is off with the reason `scope_archived`.
