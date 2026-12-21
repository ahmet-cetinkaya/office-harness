# CEO guide requests (0073)

What the person's window asks of the office for the CEO guide, and what an agent gets when it asks the same. The envelope of every request is the one of the [desktop requests of 0068](../../0068-agent-briefing/contracts/desktop-requests.md): `{ "id", "type", ...fields }` and an answer `{ "id", "ok", "result" }` or `{ "id", "ok": false, "error": { "code", "message" } }`.

## Requests of the person

The three requests have the type prefix `ceo_guide.` and are answered on the window connection only. Each answers the same view.

| Request           | Fields                    | What it does                                                                                                                 |
| ----------------- | ------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `ceo_guide.get`   | none                      | Answers the view.                                                                                                            |
| `ceo_guide.save`  | `text` (text, required)   | Saves `text` as the CEO guide of the office, with the version of the default guide that is current, and answers the view.   |
| `ceo_guide.reset` | none                      | Removes the saved guide, so every CEO gets the default guide again, and answers the view.                                    |

A field that the request does not take is `invalid`, and so is a missing `text`.

### The view (FR-003, FR-010)

| Field               | Type             | Meaning                                                                                                                                         |
| ------------------- | ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `source`            | `default`, `custom` | `custom` when the person saved a guide.                                                                                                      |
| `text`              | text             | The guide in force, with each stored secret value replaced by `[secret NAME]` and each control character in visible form; line breaks are kept. |
| `length`            | whole number     | The characters of the guide in force, as stored.                                                                                                |
| `saved_at`          | whole number or `null` | The time of the save in milliseconds; `null` for the default guide.                                                                       |
| `has_newer_default` | boolean          | `true` for a custom guide that was saved against an older default guide.                                                                        |
| `default_text`      | text             | The default guide that comes with the app, in the same form as `text`.                                                                          |

### Rules of a save (FR-005)

CRLF becomes LF. The answer is `invalid` with one of these texts, and nothing is stored:

- "A guide holds line breaks and no other control character": a lone CR, another C0 character, DEL, or a C1 character.
- "A guide has at most 4,000 characters": the count is in Unicode scalar values after the CRLF change.
- "A guide cannot be blank": the person resets to go back to the default guide.

A save of the text that is already saved with the current version of the default guide, and a reset of the default guide, change nothing and write no record. A save of a text equal to the default guide stores a custom guide.

### Record (FR-007)

A save or a reset that changes something adds one entry of the kind `guide_change`: the person is the actor, no agent is the target, the result is ok, and the detail is `from "<old>" to "<new>"`. Each text has its stored secret values replaced and is in visible form. The old text of a first save is the default guide, and the new text of a reset is the default guide.

## Refusal for an agent (FR-008)

An agent that sends any request of the prefix `ceo_guide.` on the agent connection gets the code `refused` with the message "only the person does this", and the refusal is recorded with the agent as actor. The three requests are not in the list of requests that an agent may send, so the guide has no request for an agent. A CEO carries the guide in its own briefing and in the `briefing` field of the answer of `agent.whoami`; the briefing of a team lead, a member, a temp, and an agent with no role carries none.

## Backup

The saved guide is not carried by the office backup (Deviation 1 of the spec): a restored office has the default guide until the person saves a guide again.
