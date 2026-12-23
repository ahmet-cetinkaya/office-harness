---
status: draft
shape: small
capability: agent-secrets
supersedes: 0026/FR-009, 0026/FR-012, 0026/FR-019, 0068/A4, 0073/FR-010
---

# 0096: A stored secret value does not stay in a briefing text

## Intent

The person can type or paste a secret value into the CEO guide, a system prompt, or a persona. Today the office stores the text as typed and replaces the value only when the text leaves the store. When the secret is replaced or deleted, the office forgets the old value, so a later briefing or record shows it in clear. After this change the stored text itself holds the placeholder `[secret NAME]`.

**Briefing texts** in this spec: the custom CEO guide (0073), the custom system prompt of an agent (0079), and the persona of an agent (0068), also of an archived agent.

## Requirements

### ADDED

- **0096/FR-001:** WHEN the person saves a briefing text, in any form or request that writes one, THE SYSTEM SHALL replace each exact occurrence of a stored secret value by `[secret NAME]` before it stores the text, and SHALL store, answer, and record only the replaced text. THE SYSTEM SHALL check the length limit of the text (0068/FR-006, 0073/FR-005, 0079/FR-006) on the typed text and again on the replaced text; IF the replaced text is too long, THEN THE SYSTEM SHALL refuse the save with the same rule, SHALL name no value, and SHALL keep the earlier text.
- **0096/FR-002:** WHEN the person saves a new secret, replaces a value, deletes a secret, or resets the store, THE SYSTEM SHALL first replace in every briefing text each value that it knows, the old value and the new one included, and SHALL change the secret only after that. IF the texts cannot be changed, THEN THE SYSTEM SHALL refuse the request, keep the secret, and say that the texts could not be changed. THE SYSTEM SHALL let no save of a briefing text run between the two steps. THE SYSTEM SHALL keep a text whole when a placeholder makes it longer than its limit, and SHALL add the number of changed texts, with no text and no value, to the action record entry of the secret change.
- **0096/FR-003:** WHILE a briefing text that the desktop app shows holds a placeholder, THE SYSTEM SHALL show below the text a line that names each placeholder once and says that the agent does not get the value, for example "[secret API_KEY] stands for a stored secret. The agent does not get its value.", and SHALL give the line to a screen reader when it appears. WHEN a save is kept, THE SYSTEM SHALL show the stored text in the field, and not the typed one. The persona field SHALL say in its hint that a stored secret value is saved as its placeholder, because the new agent form closes after the save.

### MODIFIED

- **0026/FR-009** (US4): WHEN the person deletes a secret, THE SYSTEM SHALL first do the replacement of 0096/FR-002 and then remove its sealed value and all its grants; WHILE the store is locked, THE SYSTEM SHALL refuse the delete (0026/FR-019). WHEN an agent is deleted, THE SYSTEM SHALL remove its grants. (modified by 0096)
- **0026/FR-012** (last paragraph only; the rest stays): It does not cover the live stream to an attached terminal (A3), text that the person typed in the desktop app other than a briefing text (0096/FR-001, 0096/FR-002), the content of an attachment file (0090/FR-012), or text other than a briefing text that the office stored before the secret was saved (A13). (modified by 0090, 0096)
- **0026/FR-019** (US2, US4): WHILE the store is locked, THE SYSTEM SHALL refuse every read, every save, and every delete with the reason `the secret store is locked: <custody>`, SHALL try the store key again at the next request without a server restart, and SHALL NOT overwrite or drop a sealed record except by the person's reset (0026/FR-015). (modified by 0096)
- **0068/A4:** The persona that the person types is not agent-supplied text, but it is a briefing text: a stored secret value in it is replaced before the office stores it (0096/FR-001). (modified by 0096)
- **0073/FR-010** (US1, US2): THE SYSTEM SHALL replace each stored secret value in the guide as 0026/FR-012 does, in the stored text (0096/FR-001, 0096/FR-002) and again in each text built from it, and SHALL show the guide in visible form (0015/FR-003) in the briefing and in Settings; WHILE the guide is the default guide and the app has a newer default, THE SYSTEM SHALL use the newer one, and WHILE the guide is custom, THE SYSTEM SHALL keep it and show "A newer default guide exists" with a way to read it. (modified by 0096)

The edge case "The custom guide holds a stored secret value." of 0073 becomes: the briefing and the card show `[secret NAME]`, and the stored guide holds it too (0096).

### PRESERVED

- **0096/PB-1:** The replacement in the briefing, in the whoami answer, in the views, and in the action record stays as it is (0068/FR-001, 0068/FR-008, 0079/PB-7). It is the second line of defense for a text that was stored while the office did not know the value.
- **0096/PB-2:** The command, the flags, the environment variables, and the startup prompt that the person gives an agent stay as typed, because the agent starts with them.
- **0096/PB-3:** Text from an agent is replaced when it arrives, as before (0026/FR-012).
- **0096/PB-4:** A revoke of a grant and a reset work while the store is locked (0026/FR-005, 0026/FR-015).
- **0096/PB-5:** No value is in a log, an event, an error, a refusal, or a record (0026/FR-010, 0026/FR-013).

## Success criteria

- **0096/SC-001:** With one stored secret, a save of a text with its value in each of the 4 ways (guide, system prompt, persona of an agent, persona of a new agent) leaves the value 0 times in the stored texts, and the answer holds the placeholder (4 of 4).
- **0096/SC-002:** After SC-001 the secret is replaced in one run and deleted in another: the next briefing, the whoami answer, the views, and the record of the next save or reset hold the old value 0 times.
- **0096/SC-003:** A text that already holds the value in the store, saved by an earlier version or before the secret was saved, holds the placeholder after a save of the secret, a replace, a delete, and a reset (4 of 4), for a running, a stopped, and an archived agent.
- **0096/SC-004:** When the write of the texts fails, the request is refused and the secret and the texts are unchanged (replace and delete, 2 of 2). When the office stops between the two steps, the text holds the placeholder, the secret still has its old value, and the repeated request ends well (1 of 1).
- **0096/SC-005:** With a locked store a delete is refused with the locked reason and changes nothing; after the unlock it works without a restart (1 of 1).
- **0096/SC-006:** In the built app each of the 3 fields shows the placeholder and the line of FR-003 after a save, with no reload (3 of 3).
- **0096/SC-007:** A search for the test values in the server log, the events, the answers, the refusals, and the action record finds 0.

## Edge cases

| Input | Required behavior |
|---|---|
| The value is a part of a longer word. | It is replaced there too, as everywhere (0026/A3, 0026/A4). The rest of the word stays. |
| One value holds another one. | The longer value is replaced first, as today. |
| The replaced text is over the limit at a save. | Refused; the typed text stays in the field (FR-001). |
| The replaced text is over the limit at a secret change. | The text stays whole and in use; the briefing is cut as 0068/FR-009 says. The person's next save of it must fit. |
| The person wants the value back after a save. | The office has no copy. The person can type it again, and that save replaces it again. |
| The person has unsaved text in a form while a secret changes. | The form keeps it as typed; the save replaces each value that is stored at that moment. A value that was replaced or deleted before the save is stored as typed. |
| The replaced text equals the stored text. | A save of the guide or of a persona changes and records nothing, as today for an equal text. |
| A secret change alters the text of a running agent. | The agent gets one briefing update, as for each change of the text (0068/FR-004). |
| A text is saved while the store is locked, and the office does not know the value. | It is stored as typed. The next change of a secret after the unlock replaces it (FR-002). |
| The store is reset while it is locked. | The office replaces the values that it still knows. It may know none, so the confirmation says: "A text for an agent can still hold a value. Check the CEO guide, the system prompts, and the personas." |
| A secret whose record does not open is deleted or replaced. | It goes ahead, because the person has no other way. The office may not know its old value, so a text can keep it. |
| The person types `[secret NAME]`. | It stays as it is. |

## Known limits

- A secret that was replaced or deleted before this version: the office does not know the old value, so a text that holds it keeps it. The release notes tell the person to check the three texts.
- The replacement is exact (0026/A3): it does not find an encoded or a split value.
- An action record entry and a given briefing that were stored before the secret was saved are not rewritten (0026/A13).

## Assumptions

- **A1:** A delete with a locked store is refused, not kept for the unlock. A kept delete needs a new state of a secret that the person must understand. No agent can read a secret while the store is locked, the person can revoke the grants, and a reset stays possible.
- **A2:** The two steps are ordered and not one transaction. The order alone is safe: a stop in between leaves a placeholder in a text and the secret unchanged, never a value in clear.

## Out of scope

- The names of agents, teams, and projects. They reach the briefing too, with the value replaced there, but the store keeps them as typed, so the same gap stays for them.
- Schedule texts, board cards, task names, and answers that the person types.
- A migration, and a search through the stored texts at a start of the office.
