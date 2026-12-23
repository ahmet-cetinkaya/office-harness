# Contract: secret changes and the texts for agents (0096)

Amends the contract of 0026 (`secrets-protocol.md`). No request, field, or event kind is new.

| Request | Change |
|---|---|
| `secret.set`, `secret.delete`, `secret.reset` | The office first replaces every value that it knows in the CEO guide, the system prompts, and the personas, and changes the secret after that. |
| `secret.delete` | `refused` with `the secret store is locked: <locked_reason>` while the store is locked. |
| `ceo_guide.save`, `agent.system_prompt.set`, `agent.persona.set`, `agent.create` | A stored secret value in the text is replaced by `[secret NAME]` before the length is checked again and the text is stored. The answer holds the stored text. |

New failures of the three secret requests, both with the code of their cause (`internal` for a storage failure):

| When | Text | Record and event |
|---|---|---|
| The texts cannot change. The secret stays too. | `the texts for the agents could not be changed, so the secret was not: <reason>` | none, as for every failed request |
| The texts changed and the secret then failed to change. | `<n> texts changed, but the secret was not: <reason>` | one `secret_change` entry with this text, and `secret.changed` with the cause `store` |

The text of a `secret_change` entry for a save, a replace, a delete, and a reset ends with `, <n> texts changed`, also for 0.

`agent.definition.changed` goes out for each agent whose persona changed, and `agent.system_prompt.changed` for each agent whose system prompt changed. The guide has no event of its own: a client reads it again after `secret.changed`.
