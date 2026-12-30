# Contract: search by meaning

Two sides: the requests between the window and the office (parts A and B build against them at the same time), and what the office sends to a model program. The rules of the [Memory tab contract](../../../archive/0101-memory-tab-checks/contracts/memory-tab.md) hold: names in snake case, an unknown field refused by name. Every request is for the person; an agent gets `only the person does this`. No request of an agent changes.

## memory.meaning.get

Request: `{}`

```json
{
  "enabled": true,
  "address": "http://127.0.0.1:11434",
  "program": "ollama",
  "model": "embeddinggemma-2:270m",
  "reach": "this_computer",
  "state": "preparing",
  "reason": null,
  "prepared": 340,
  "total": 2000,
  "failed": 0,
  "unknown_secrets": []
}
```

- `address`, `program`, `model`, and `reach` are null before the first switch on. A switch off keeps them, so that the dialog can offer them again.
- `program`: `ollama`, `lm_studio`, or `other`. `reach`: `this_computer` or `private_network`.
- `state`: `off`, `preparing`, `ready`, or `unavailable`. `reason` is set only for `unavailable`: `program_unreachable`, `model_unknown`, `answer_unusable`, `address_public`, `address_unresolved`, `confirm_needed`, `secrets_locked`.
- `unknown_secrets` holds, with `secrets_locked`, the names of the stored secrets whose value the office does not know, and is empty in every other case. Until it can replace every value, it sends no text. The person unlocks the keyring, or stores these secrets again or deletes them.

## memory.meaning.models

Request: `{}` asks `http://127.0.0.1:11434` and `http://127.0.0.1:1234`. `{"address": "…"}` asks that address only. No text of an entry or a query is sent.

```json
{
  "programs": [
    {
      "address": "http://127.0.0.1:11434",
      "program": "ollama",
      "reach": "this_computer",
      "models": [{"name": "embeddinggemma-2:270m", "size_bytes": 319000000}]
    }
  ]
}
```

- `{}`: a default address without an answer is left out; `programs` can be empty. A program without a model that can embed has `"models": []`.
- `size_bytes` is null when the program does not tell it.
- With `address`, a failure answers as a refusal of the list below.

## memory.meaning.set

Request: `{"enabled": true, "address": "…", "model": "…", "confirmed_reach": "this_computer"}` or `{"enabled": false}`.

`confirmed_reach` is what the person saw and confirmed (the window knows the reach from `memory.meaning.models`). Another reach at this moment is refused with `confirm_needed`, and that entry of `fields` also holds `reach`.

`address` comes back in every answer in one form: `http://`, the host, the port, and the path without a closing `/`.

The answer is the one of `memory.meaning.get`. A refusal answers `invalid` with `field` (`address`, `model`, or `enabled`), `rule`, and `message` in `fields`, and changes nothing:

| `rule` | When |
|---|---|
| `address_invalid` | Not an address of FR-002 |
| `https_not_supported` | It starts with `https://` |
| `address_public` | A resolved address is neither this computer nor private |
| `address_unresolved` | The host has no address |
| `program_unreachable` | No answer, or not a model program |
| `model_unknown` | The program does not offer this model, or FR-003 leaves it out |
| `answer_unusable` | The test text gives no usable vector (FR-007) |
| `confirm_needed` | `confirmed_reach` is not the reach of the address |
| `cancelled` | The person cancelled it; `field` is `enabled` |

## memory.meaning.cancel

Request: `{}`. It ends the check of a running `memory.meaning.set` with `enabled` true, in the whole office, also when another window sent it. That request is then refused with `cancelled`. A switch on whose check is done is not undone. While nothing runs, it changes nothing.

The answer is the one of `memory.meaning.get`, given when the ended request is over. An agent cannot call it. An office that does not know this request answers `not_found`; the window then waits for the answer to its switch on, as before.

## The command of FR-010

WHERE Ollama holds no model that can embed, the window shows `ollama pull embeddinggemma-2:270m`, with Copy, and the size text `about 300 MB`. The office runs no command.

## Event memory.meaning.changed

Body: the answer of `memory.meaning.get`. Sent when the setting or the state changes, and while preparing at most once a second.

## Address table (SC-003)

| Entered | Result |
|---|---|
| `127.0.0.1:11434`, `http://[::1]:1234`, `http://localhost:11434`, `http://[::ffff:127.0.0.1]` | this computer |
| `http://10.0.0.5:11434`, `http://172.16.4.2`, `http://192.168.1.20:11434`, `http://100.64.1.1:11434`, `http://169.254.10.1`, `http://[fd00::5]:11434`, `http://[::ffff:192.168.1.20]` | private network |
| `http://8.8.8.8`, `http://[2001:4860:4860::8888]`, `http://[::ffff:8.8.8.8]`, `http://0.0.0.0:11434`, `http://[::]` | refused, `address_public` |
| a name that resolves to `192.168.1.20` and `8.8.8.8` | refused, `address_public` |
| `https://192.168.1.20` | refused, `https_not_supported` |
| `http://user:pass@192.168.1.20`, `ftp://192.168.1.20`, `http://192.168.1.20?x=1`, `http://[fe80::1%eth0]` (no network card names), 201 characters | refused, `address_invalid` |

A name is judged by what it resolves to at each connection, and the office connects to the address that it judged.

## What an agent gets (`memory.search`)

No field changes. Where 0100/FR-003 as changed by 0120 adds entries, `message` is:

| Case | `message` |
|---|---|
| No entry has every word | `No entry has every word. These may be near in meaning, or have some of the words.` |
| Some have every word; `<n>` added ones do not | `<n> of these do not have every word. They may be near in meaning.` |

`entries` then holds at most 10. `more` is as FR-003 says. In every other case the answer is the one of 0119, its `message` included.

## What the office sends to a model program

All under the entered address. No proxy, no redirect, no header with a secret or the office token.

| Use | Request | Read from the answer |
|---|---|---|
| Which program, and its models | `GET /api/tags`: Ollama. `POST /api/show` only for a model whose entry has no `capabilities` | `name`, `size`, `digest`, `remote_host`, `capabilities` with `embedding` |
| | else `GET /api/v1/models`: LM Studio | entries with `type` = `embedding`: `key`, `size_bytes` |
| | else `GET /v1/models`: other | `data[].id` |
| Vectors | `POST /v1/embeddings` with `{"model": "…", "input": ["…"]}` | `data[].embedding` by `data[].index` |

One entry is sent as its title, a line break, and its text, unless the table below gives another form. A batch has at most 16 texts and never none.

Words before the text, by the start of the model name; a model that matches no row gets none:

| Model name starts with | Before a query | Before an entry |
|---|---|---|
| `embeddinggemma` | `task: search result \| query: ` | the whole entry as `title: <title> \| text: <text>` |
| `nomic-embed-text` | `search_query: ` | `search_document: ` |
| `qwen3-embedding` | `Instruct: Given a search query, retrieve relevant notes\nQuery: ` | none |
| `mxbai-embed-large` | `Represent this sentence for searching relevant passages: ` | none |

The name is matched without a leading publisher part (`text-embedding-`, `ai/`, `hf.co/…/`). These rows are from the makers' model descriptions; part A checks each one again before it uses it, because a maker can change them.
