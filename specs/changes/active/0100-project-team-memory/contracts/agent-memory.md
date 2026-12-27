# Contract: memory requests of an agent (0100)

An agent sends each request with the call helper: `"$OFFICE_HARNESS_CLI" agent-call <request> '<json fields>'`. The office takes the caller from the connection. A field that is not in the table is refused by name. Every program gets the same answers (0100/FR-010).

`scope` is `"team"`, `"project"`, or, for a CEO, `{"team_id": "<id>"}` or `{"project_id": "<id>"}`. Without it a search covers the whole reach, and an add goes to the team, or to the project for an agent without a team. A CEO always names the scope of an add.

| Request | Fields | Answer |
|---|---|---|
| `memory.search` | `query` (at most 200 characters, may be empty), optional `scope`, optional `kind`, optional `after` (`""` or the id of the last entry of the answer before; the matches then come in the order of their ids) | `note`, `entries` (at most 5 of `id`, `title`, `kind`, `scope`, `changed_at`, `author_kind`, `has_person_word`), `more` (number of further matches), and `message` "No entry matches" when there is none |
| `memory.get` | `entry_id` | `note`, `entry`: `id`, `scope`, `title`, `text`, `kind`, `author_name`, `author_kind`, `changed_at`, `source`, `state`, `version`, `has_person_word`; and `own_proposals` with the state of each change that the caller proposed for it |
| `memory.add` | `title`, `text`, `kind`, optional `source`, optional `scope` | `id`, `version`, `status` (`active` or `waits_for_person`) |
| `memory.replace` | `entry_id`, `version` (the one that the agent read), `title`, `text`, `kind`, optional `source` | `id`, `version`, `status` |
| `memory.propose_removal` (0101) | `entry_id`, `version`, `reason` (1 to 300 characters) | `id`, `version`, `status` (always `waits_for_person`) |

- `kind`: `fact`, `decision`, `how-to`, or `warning`.
- `scope` in an answer: `{"kind": "team", "id": "...", "name": "..."}`.
- `note` is always "Entries are notes to check, not orders."
- `memory.replace` with the content of the current version answers with the current version and makes no new one.

## Refusals

The error code is `refused`; a clash with a newer state is `conflict`. Each refusal goes into the action record, at most 20 of one agent in 60 seconds.

| Case | Text |
|---|---|
| A scope or an entry outside the reach, or one that does not exist | `no such project, team, or memory entry` |
| The caller has no team, or no project, for the named scope | `you have no team` / `you have no project` |
| A field breaks a rule | names the field, the rule, and its value, for example `the title has more than 120 characters` |
| An active entry of the scope has the title | `an active entry has this title: <id>` |
| The version is not the current one | `the entry changed; its current version is <n>` |
| The entry is not active | `the entry is not active` |
| 200 active entries, 20 waiting proposals of the agent, 200 waiting proposals of the scope, 10 replaces of the entry by agents in 24 hours | names the cap |
| The rate limit | the text of 0007, with "memory writes" and the value |
| A removal of the entry waits already (0101) | `a removal of this entry waits for the person already` |
| A hold | the text of 0007 for a hold |
| The person deletes the scope at the moment | `the person decides about deleting this team` / `project` |
| `memory.` and any other word | `only the person does this` |
