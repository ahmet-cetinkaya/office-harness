# Texts between agents: requests and lines

What an agent sends with `office-harnessd agent-call` and what the office types into its terminal. Only the parts that 0121 adds or changes stand here; no field goes away.

## The answer of a text that waits

`directive.send`, `report.send` to a parent, and every other answer with `"delivery":"waiting"` get one more field:

```json
{"delivery":"waiting","position":2,"status_request":"directive.status"}
```

## `report.send` to a parent (0015/FR-010)

- A newer `info` report that replaced a waiting one answers `"replaced":true`. The field is missing otherwise.
- A refusal has the code `refused` and one of these texts:
  - `not delivered: 3 of your reports wait for <name>; send it again after your turn, or put the result into an info report`
  - `not delivered: the queue of <name> has no room for reports: 10 reports wait; send it again after your turn, or put the result into an info report when one of yours waits there`
  - `the queue of <name> is full: 20 directives wait` (unchanged)

## `directive.status` (FR-003, FR-004)

Any running agent. It takes no field; a request with a field is `invalid` and recorded. It passes no hold and no rate limit, and an answered request is not recorded.

```json
{
  "texts": [
    {
      "target_id": "…", "target": "Ivy", "kind": "directive",
      "accepted_at": 1798800000000, "beginning": "Fix the login form and…", "edited": false,
      "state": "waits", "place": 2, "reason": "waits behind 1 entry"
    },
    {
      "target_id": "…", "target": "Ada", "kind": "report", "report_kind": "done",
      "accepted_at": 1798790000000, "beginning": "Tests pass.", "edited": false,
      "state": "arrived", "at": 1798790400000
    },
    {
      "target_id": "…", "target": "Ivy", "kind": "task_directive", "task_id": "login",
      "accepted_at": 1798700000000, "beginning": null, "edited": true,
      "state": "ended", "at": 1798786400000, "reason": "withdrawn before typing: not typed within 24 hours"
    }
  ],
  "left_out": 0
}
```

- `kind` is `directive`, `task_directive`, `report`, or `temp_objective`.
- `beginning` is `null` when the office has none.
- Order: waiting texts, oldest first; then the others, newest end first. At most 50; `left_out` counts the rest.
- A text that is being typed has the state `waits`, its place, and the reason `being typed`.
- Times are Unix milliseconds.

## The outcome notice (FR-001, FR-002)

One line in the terminal of the sender:

```text
[office] Not submitted: to Ivy, "Fix the login form and…": withdrawn before typing: Ivy is no longer running.
[office] 12 texts were not submitted: (1) to Ivy, "Fix…": withdrawn before typing: not typed within 24 hours. (2) to Ada, "Run…": typed but not submitted: the text did not show at the input line; it can still stand at the input line of Ada. … and 2 more, see directive.status.
```

- A cut-off text adds `; a part of it may have arrived`.
- An outcome without a beginning leaves the quotation out.
- A reason never holds a text. For a withdrawal by the person it is `withdrawn by the person`.
- Every name, reason, and beginning is in visible form with the stored secret values replaced.

## Breaking changes

A second `done`, `question`, or `blocked` report no longer replaces the one that waits, and the fourth is refused. An agent that relied on the replacement uses an `info` report.
