# Contract: the memory of the whole office for the window

The requests of the person that change 0119 adds or extends. The rules of the [Memory tab contract](../../../archive/0101-memory-tab-checks/contracts/memory-tab.md) hold here too: names in snake case, times in Unix milliseconds, texts in visible form with stored secret values replaced, an unknown field refused by name. Every other memory request keeps its fields.

## memory.graph

Every active and every proposed entry of each project and team that is not archived, without texts. It marks nothing as seen.

Request: `{}` or `{"after": "<entry id>"}`

```json
{
  "revision": "a1b2c3",
  "entries": [
    {
      "entry_id": "…",
      "scope": {"kind": "team", "id": "…"},
      "title": "Run the checks with one job",
      "kind": "how-to",
      "state": "active",
      "author": {"kind": "agent", "id": "…", "name": "Lena"},
      "changed_at": 1798617775803,
      "marks": ["pinned", "waiting"],
      "links": ["<entry id>", "<entry id>"]
    }
  ],
  "next": null
}
```

- `state` is `active` or `proposed`. A proposed change or removal is no entry of its own: its active entry has the mark `waiting`.
- `marks` holds any of `pinned`, `new`, `changed`, `waiting`, `needs_look`, with the meaning of `memory.list`, except that `waiting` also stands on an active entry with a waiting change or removal.
- `links` holds the targets of the links in the text of an active entry: each once, never the entry itself, in the order of the text, at most 50. It is empty for a proposed entry. Each target is an active entry of this answer, on this page or another one.
- Pages: entries come in the order of their ids. While `next` is not null, the next request sends it as `after`. `revision` is a text that is only compared: another value than on the first page means that something changed, and the reading starts again, at most 5 times. It changes with every change of an entry, a proposal, or a flag of any memory, and also when a project or a team is archived, restored, or deleted, or a team moves to another project, and when the person has seen a memory.
- The names of the projects and teams, and which team belongs to which project, are not in the answer. The window has them from the tree. An entry whose project or team the window does not know yet waits for the next reading of the tree.

## memory.graph.search

The entries of `memory.graph` that match words, because that answer has no texts.

Request: `{"query": "…"}`, at most 200 characters

```json
{"revision": "a1b2c3", "entry_ids": ["…"]}
```

An entry matches by the rule of the search in the Memory tab (0101/FR-001), and also through a change of it that waits; its id stands once. An empty query gives every entry. A `revision` other than that of the shown entries means that the window reads them again.

## memory.entry, two more fields

The first page also holds:

```json
{
  "links": [
    {"written": "run the checks", "is_self": false, "target": {"entry_id": "…", "title": "Run the checks with one job", "scope": {"kind": "team", "id": "…"}}},
    {"written": "an old rule", "is_self": false, "target": null}
  ],
  "linked_from": [
    {"entry_id": "…", "title": "…", "scope": {"kind": "team", "id": "…"}}
  ],
  "linked_from_more": 0
}
```

- `written` is the text between the brackets exactly as the entry shows it. Two forms that differ only in case or in the spaces at their ends are one link of the 50 that count (FR-002), but each form has its own row here, so that the window finds each `[[written]]` in the text by its exact characters.
- A link also takes the Turkish letters ı, i, I and İ as one letter. Two entries of one memory whose titles differ only by them are two entries, but a link reaches only one of them. Another title for one of them makes both reachable.
- With a target, the words are a control that opens it. With `null`, they are plain words with "No entry with this title", and with `is_self` true they are plain words alone. A link in the text that has no row here is past the 50 and shows as plain words alone.
- "Links to" shows each target once, in the order of the rows.
- `title` is the title that the target has now, which can be another one than `written`.
- `linked_from` holds the active entries of projects and teams that are not archived that link to this one, the newest change first, at most 100, and `linked_from_more` the number of the others.
- For an entry that is not active, `links` and `linked_from` are empty and `linked_from_more` is 0.
- Which characters are a link is fixed by one file of cases that the tests of the server and of the window both read, as for the search.

## The number of the navigation row

It is the sum of `waiting` in `memory.scopes` as today, over the projects and teams that the tree shows. The window leaves out a memory of an archived team, which that answer can hold.

## What agents see

- `memory.search` without `after`, when no entry has every word: `entries` holds the nearest ones, `more` the number of the others with at least one word, and `message` says "No entry has every word. These have some of them." With no such entry, `message` is "No entry matches" as today. No other field changes, and a search with `after` stays as it is.
- `report.send`: where FR-005 applies, the answer also has `message`: "You kept nothing in the memory since your last done report. Add what you learned with memory.add, if it helps the next agent." No other answer of a report has this field.

## Events

No new event. `memory.changed` and `memory.scope_removed` come as today, and each can change the entries and the links of `memory.graph`. A change of the tree that archives, restores, or deletes a project or a team, or moves a team to another project, can change them too and has its own event today.
