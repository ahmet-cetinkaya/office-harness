---
status: approved
shape: full
capability: project-team-memory
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-30
---

# 0120: Search by meaning in the memory

## Intent

A search of an agent in the memory finds entries only by words. An entry that says the same thing in other words, or in another language, is not found. This change lets the person switch on a search by meaning: the office asks a model program that the person already has, on this computer or on another one in the private network, to turn texts into numbers, and adds to an agent's search the entries whose meaning is nearest. Nothing that a search finds by words gets lost. It is off until the person switches it on, and the app ships no model and no program to run one. Agents can search again with other words, so the gain is small for a small memory.

## Parts

Two people can build the change at the same time. Each requirement and each criterion names its part.

| Part | What | Requirements |
|---|---|---|
| A | The office: the setting, the model program, the prepared numbers, and the search | FR-001 to FR-007; modified 0100/FR-003, 0001/FR-005, 0119/PB-9 |
| B | The window: the card and the dialog in Settings | FR-008 to FR-010; modified 0049/FR-001 |

The requests between the two parts are fixed in the [contract](contracts/memory-meaning.md). Part B reaches no model program by itself.

This change builds on 0119, which changes 0100/FR-003 first.

## Terms

| Term | Meaning |
|---|---|
| Entry, reach, scope, state, memory write | As defined in 0100 and 0119. |
| Model program | A program that the person runs and that turns a text into numbers over HTTP: Ollama, LM Studio, or another one with the common embeddings interface. |
| Address | The one address of a model program that the setting holds. |
| Model | The model of that program that the person picked. |
| Vector | The numbers that the model gave for one text. |
| This computer, private network | What an address reaches, as FR-002 says. |
| Meaning is ready | The setting is on, and the first preparing under it (FR-005) is done. |
| Word search | The search of agents as 0119 leaves it: the entries with every word, or, when none has every word, those with most of them. |

## User stories

### US1: The agents find an entry that says it in other words (Priority: P1)

**Why this priority:** this is what the person switches the feature on for.

**Independent test:** with meaning ready, let an agent search with words that no entry holds but that mean what one entry says.

- **S1:** Given meaning is ready, When an agent searches with words that no entry holds, Then it gets the entries that are nearest by meaning and the sentence that no entry has every word.
- **S2:** Given 2 entries that hold every word, When the agent searches, Then these 2 come first, the 5 nearest ones by meaning follow, and the answer says that 5 of them do not have every word.
- **S3:** Given the model program is stopped, When the agent searches, Then it gets the answer by words, as without this change.
- **S4:** Given an entry that was saved a moment ago and has 3 of the 4 words, and none has all 4, When the agent searches, Then this entry is in the answer.

### US2: The person decides where the texts go (Priority: P1)

**Why this priority:** the memory holds what the agents learned about the person's work, and nothing of it leaves the machine today.

**Independent test:** on a new office, watch the network, then switch the feature on once with a program on this computer and once with one on another computer.

- **S1:** Given a new or an updated office, When the person changes nothing, Then no entry text and no query goes to any program.
- **S2:** Given an address on another computer, When the person wants to switch on, Then the office first says where the texts go and that others in that network can read them, and switches on only after the person confirms.
- **S3:** Given the feature is on, When the person switches it off, Then nothing more is sent and the prepared vectors are removed.
- **S4:** Given a public address or one that starts with `https://`, When the person enters it, Then the office refuses it and says why.

### US3: The person sets it up without knowing how it works (Priority: P2)

**Why this priority:** a setting that the person cannot set up is not used.

**Independent test:** with a model program that holds one embedding model, open Settings and switch the feature on; then do the same with a program that holds none.

- **S1:** Given a model program on this computer with an embedding model, When the person opens the dialog, Then the model is offered and can be picked without typing.
- **S2:** Given Ollama without an embedding model, When the person opens the dialog, Then it shows one command that gets a model, with Copy.
- **S3:** Given the first preparing runs, When the person looks at Settings, Then it shows how many entries of how many are done and that searches use words until then.

## Requirements

### ADDED: part A

- **FR-001** (A; US2): THE SYSTEM SHALL keep search by meaning off in a new office and in an office that was updated to this change, until the person switches it on; WHILE it is off, SHALL keep no vector and open no connection to a model program, except that the person's opening of the dialog of FR-008 asks the two default addresses of this computer, and an address that the person entered there, for their models, without any text of an entry or a query.
- **FR-002** (A; US2): THE SYSTEM SHALL take as an address only one that starts with `http://`, or with no scheme, which means `http://`, with a host and at most a port and a path, at most 200 characters, without a user name, a password, a query, or a fragment; SHALL resolve its host at each connection and check every resolved address: "this computer" WHERE all are loopback, "private network" WHERE all are loopback, private IPv4 (10/8, 172.16/12, 192.168/16), 100.64/10, link-local, or unique local IPv6, and refused WHERE any is another one, the unspecified address and an IPv6 form of a public IPv4 address included; SHALL connect only to an address that it checked in this way, use no proxy, and follow no redirect; and IF an address that the person confirmed as "this computer" now reaches the private network, THEN SHALL send no text and report that the person must confirm it again.
- **FR-003** (A; US2, US3): WHEN the person asks for the models at an address, THE SYSTEM SHALL name the program there: for Ollama, only its models that can embed, and none that it marks as running on another host; for LM Studio, only its models of the embedding type; for another program with the common embeddings interface, every model that it names.
- **FR-004** (A; US2): WHEN the person switches search by meaning on, or changes its address or model while it is on, THE SYSTEM SHALL first check the address (FR-002), refuse a model that FR-003 leaves out for that program, and ask the model for the vector of a fixed text of the app, never of an entry; SHALL refuse with the reason IF the address reaches the private network and the request does not say that the person confirmed this, or IF the program or the model does not answer as FR-007 says, and SHALL then keep the setting as it was; on success SHALL keep the setting; SHALL give up asking for the models after 5 seconds and for the fixed text after 30 seconds; WHEN the person switches it off, SHALL stop sending at once, remove every vector, and keep no answer that comes later; SHALL record each switch on, switch off, and change in the action record with the person as actor and with the address and the model; and IF an agent asks to read or change this setting, THEN SHALL refuse it, because only the person does this; and WHEN the person cancels while the office checks a switch on or a change of the address or model, SHALL end that check and its request to the model program, keep the setting as it was, and record nothing.
- **FR-005** (A; US1): WHILE search by meaning is on, THE SYSTEM SHALL prepare in the background a vector for the title and the text of each active entry of each project and team that is not archived, after it replaced each stored secret value (0100/FR-004); WHILE the office does not know the value of every stored secret, SHALL send no text of an entry or a query, search by words, report `secrets_locked` with the names of those secrets and never a value, and try again; SHALL prepare it again when that sent text changes; SHALL make no save, read, or search wait for this preparing; for a model of a family that the app knows to need it, SHALL send the words that the maker of the model asks for before a query and before an entry; IF the program fails, SHALL wait and try again; SHALL send a text only WHERE it saw in the last minute that FR-003 still offers the model at the address, a search without such a sight looking first, within its 0.7 seconds, and else SHALL send none and report `model_unknown`, or `program_unreachable` when the program did not answer; and IF one entry gets no usable vector while others do, SHALL count it as failed, leave it to the words, and try it again when its text changes.
- **FR-006** (A; US1, US2): THE SYSTEM SHALL keep the vectors on this machine only, with the store of the office, each with the model, the address, and the text that it belongs to; SHALL put no vector, address, or model of this setting into the office backup or the export of a memory, and an import SHALL change nothing of this setting; SHALL remove the vector of an entry when the entry is deleted or is no longer active, its scope is deleted or its team archived, or a replaced secret value changes its text, in the same step, and SHALL not count the entries of an archived team; and WHEN the address or the model changes, or the program reports another content of the same model, SHALL remove every vector and prepare all again.
- **FR-007** (A; US1, US2): THE SYSTEM SHALL take the answer of a model program as data only: SHALL refuse an answer of more than 16 MiB, another number of vectors than of texts, vectors of different lengths, of more than 4,096 values, or of another length than the kept ones, a value that is not a finite number, and a vector of zeros alone; SHALL take at most 200 models of a program, leave out a name of more than 200 characters, and show each name in visible form (0015/FR-003); SHALL give up a connection that does not open within 2 seconds and a preparing request that does not end within 5 minutes; and SHALL show no text of an answer to an agent.
- **FR-011** (A; US1): WHILE search by meaning is on, every entry that the word search of the same request gives SHALL stay in the answer, an entry without a vector included; the search by meaning only adds entries and orders them.
- **FR-012** (A; US1, US2): THE SYSTEM SHALL take the entries that the search by meaning adds only from the active entries that the word search of the same request covers, by reach, scope choice, and kind choice, and SHALL return, count, or hint at no other entry.

### ADDED: part B

- **FR-008** (B; US3): THE SYSTEM SHALL offer in the Settings view a card "Search by meaning" that shows as text whether it is off, ready, preparing with the number of entries done and the number of all, or on but searching by words with the reason, and the number of entries that could not be prepared WHERE there is one; that says "Helps your agents find entries. Your own search finds by words."; and a dialog that asks where the model runs, on this computer or on another one, and which model to use; that shows only the part of the chosen place: the models of the programs found at the two default addresses of this computer, or a field for an address with an action that shows its models; that counts only a model of the place that shows, and takes the only one that is offered without a pick WHERE no model is saved; that opens, WHERE a model is saved, on the place of its program with this model picked, a program at an address other than the two default ones with its address in the field, asks that address for its models, says so IF the program does not answer or does not offer the model any more, and then picks no other model; and that offers the switch on and the switch off; that lets the person cancel a running switch on or change, and then closes; and that shows on the card what is set.
- **FR-009** (B; US2): WHILE the picked address reaches the private network, THE SYSTEM SHALL show under "What happens with your texts" the sentences "The texts of your memory entries and of your agents' searches go to <address>. The connection is not encrypted: others in that network can read them." and "They go to whatever computer has this address in the network you are in, so use it only in networks you trust.", the second one on request, and SHALL switch on only after a question with both sentences and the address that the person confirms; WHILE it reaches this computer, SHALL show there, before the switch on, "The texts of your memory entries and of your agents' searches go to the model program on this computer." and, on request, "What it does with them is set in that program." and "While that program is not running, another program on this computer can take its place and receive these texts."
- **FR-010** (B; US3): WHERE a found Ollama holds no model that can embed, THE SYSTEM SHALL show the one command that gets the model that the app suggests, with its size and a Copy action; WHERE a found LM Studio holds none, SHALL say that an embedding model is downloaded in LM Studio; WHERE no program is found, SHALL say in steps how to get one, which programs work, and that one with an address of its own is entered under "Another computer"; and SHALL offer no download itself.

### MODIFIED

Each entry names only the clause that changes. The rest of the requirement stays.

- **0100/FR-003** (US1; part A): for a search of an agent without a page mark and with at least one word, WHILE meaning is ready, fewer than 5 entries have every word, and the model gives the vector of the query within 0.7 seconds, the answer holds, in this order: the entries with every word, as before; the at most 5 other entries that are nearest to the query by meaning (FR-012); and, when no entry has every word, those entries of the word search that are not among them. So an answer holds at most 10 entries in this case. The number of further matches is the one of the word search less those that the answer shows, and the sentence of the contract says, outside the text of any entry, that entries without every word are in the answer. In every other case the search answers as 0119 says. WHEN the vector does not come within 0.7 seconds, the search answers as 0119 says, and THE SYSTEM SHALL let that request finish, for at most 60 seconds, so that the program goes on loading its model; WHILE one such request runs on, a further search sends none and answers as 0119 says.
- **0001/FR-005** (US2; part A): one more exception: WHILE the person has switched search by meaning on, the titles and texts of active entries and the queries of agents, with each stored secret value replaced, go to the one address that the person confirmed, which can be another computer in the private network.
- **0119/PB-9** (US2; part A): "the office runs and calls no model for the memory" becomes "the office runs no model, and calls one only WHILE the person has switched search by meaning on".
- **0049/FR-001** (US3; part B): the group "Agents" also holds "Search by meaning".

### PRESERVED

- **PB-1:** The requests of agents keep their names, fields, ids, and refusals, and their limits (0100/PB-7) with one exception that 0100/FR-003 names here: a search with meaning can answer up to 10 entries instead of 5. No answer says where vectors are kept or which program or model is used (0100/SC-012).
- **PB-2:** WHILE search by meaning is off, not ready, or does not answer in time, every search answers as 0119 says.
- **PB-3:** A search with a page mark, which a review uses, and an empty query answer as before (0100/FR-003).
- **PB-4:** The search of the person in the Memory tab and the Memory view finds by words only (0101/FR-001, 0119/PB-6).
- **PB-5:** The office backup and the export of a memory hold what they held (0100/FR-008, 0101/FR-005).
- **PB-6:** The office writes nothing in the configuration of a CLI or of a model program (0001/FR-021), and starts, stops, or installs no program for this feature.

## User experience

### Flow

The person opens Settings, group "Agents", and presses "Set up" on the card "Search by meaning". The dialog asks where the model runs, "This computer" first, and shows the models that it found there. The person picks one and switches on. For a program on another computer, the person chooses "Another computer", enters its address, presses "Show models", reads where the texts go, picks a model, switches on, and confirms. The card then shows the preparing and, when it is done, "Ready". When the person opens the dialog again, it shows the saved model, and there is nothing to save until the person picks another one.

### States

| State | What shows | Covered by |
|---|---|---|
| Off | "Off. Agents search by words." with "Set up" | FR-008 |
| Looking for models | "Looking for model programs" in the dialog | FR-008 |
| No program found | The steps to get one, and which programs work | FR-010 |
| The saved program or model is not there | "<address> is not reachable as a model program." or "The model program does not offer <model> any more."; for an address of its own, the reason at the field | FR-008 |
| Program without an embedding model | The command with Copy, or the sentence for LM Studio | FR-010 |
| Preparing | "Preparing 340 of 2,000. Searches use words until it is done." | FR-008 |
| Ready | "Ready", the model, and the address | FR-008 |
| Program not reachable, model gone, address now refused | "On, but searching by words" with the reason | FR-008 |
| Refused at switch on | The reason at the field, with what the person typed kept | FR-004 |
| Not authorized, or the server is not reachable | As for every view (0040/PB-5) | FR-008 |

### Accessibility

- The card, the dialog, and the question work with the keyboard alone and follow 0045 and 0033.
- The state of the card is text. A change of the state is announced once, and the numbers of the preparing are not announced one by one.
- The first sentence of FR-009 belongs to the address field, so a screen reader reads it with the field. A sentence that shows on request is a "Read more" that the keyboard opens.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Meaning setting | The person's choice. | On or off, address, program, model, confirmed reach | One per office. |
| Vector | The numbers of one text. | Model, address, length, the text it belongs to | At most one for one active entry. |

## Success criteria

- **SC-001** (A): In a new office and in an updated one, after 50 searches of agents and 20 saves, a model program at each default address has received 0 requests, and the office keeps 0 vectors.
- **SC-002** (A): With a test model program whose nearest entry is known, 10 searches whose words stand in no entry give the expected entry first (10 of 10). With the program stopped, the same 10 give the answers of 0119, each within 1 second. After the program unloaded its model, the first search answers within 1 second by words, and a search 5 seconds later uses meaning (3 of 3), as does a search after 2 minutes without any search (3 of 3).
- **SC-003** (A): Each row of the address table of the contract is accepted or refused as the table says (all rows), and a redirect of an accepted address leads to 0 requests at its target.
- **SC-004** (A): With a stored secret value in the title and the text of an entry and in a query, the model program receives the value 0 times.
- **SC-005** (A): After a change of the model, an archive, a delete, a new stored secret, and a switch off, 0 vectors of the old text or model are kept (5 of 5), and an export of the office and of a memory holds 0 vectors and 0 addresses.
- **SC-006** (A): With a test model program that answers each batch in 10 ms, 2,000 entries are ready within 60 seconds, and 20 saves and 20 searches during the preparing are answered within 1 second each.
- **SC-009** (A): With meaning ready, an entry without a vector that has 3 of 4 words, none having all 4, is in the answer, and for 30 searches every entry of the word search is in the answer (30 of 30).
- **SC-010** (A): For 10 searches whose nearest entries lie outside the reach of the agent, outside its scope choice, or are of another kind, 0 of them are in the answers, and the counts and sentences are those of an office without them. Of 3 requests of an agent to the setting, 3 are refused and recorded.
- **SC-007** (B): From the Settings view, the person switches on a model of this computer with at most 4 actions. For an address of the private network, the model program receives 0 texts of entries before the person confirmed (10 of 10).
- **SC-008** (B): An automated accessibility scan of the card, the dialog with models, the dialog with the warning, and the question finds 0 serious or critical violations, at 1440 and 360 CSS px.

## Edge cases

| Case | Kind | Behavior |
|---|---|---|
| No active entry exists. | Empty | Ready at once. |
| The address is a name that resolves to a private and a public address. | Invalid | Refused. |
| The program answers on the address but is no model program. | Invalid | Refused at switch on; later, "not reachable as a model program". |
| The model was removed from the program. | Failure | Searches by words, the card says it, and the office tries again. |
| The first search after a pause, while the program loads the model. | Boundary | It can take longer than 0.7 seconds; that search answers by words, and its request goes on. |
| The switch off while a request to the model runs. | Concurrent | Its answer is not kept. |
| The person cancels when the check is just done. | Concurrent | The setting is taken; the card shows it as on, and the person can switch it off. |
| The model of that name now runs on another host. | Concurrent | No text is sent; the card says that the model is gone. |
| The computer is in another network, where another computer has the address. | Boundary | The texts go there. The person was told (FR-009, A5). |
| The person changes the model while the preparing runs. | Concurrent | Vectors of the old model are removed, and late answers of it are not kept. |
| An entry changes while its vector is prepared. | Concurrent | The late vector is not kept; the new text is prepared. |
| A secret is stored after a text with its value was already sent. | Boundary | The vector is removed and prepared again with the placeholder. The office cannot take back what the program received. |
| The store of the secrets is locked after a start, or the value of one secret is lost. | Failure | No text goes out, searches use words, and the card names the secrets. It goes on when the store opened, or when the person stored the secret again or deleted it. |
| The office is on hold. | Boundary | Agents' searches are refused as before (0100/A6). The preparing goes on. |
| An entry text holds orders for a model. | Unauthorized | An embedding model gives numbers only; the office reads nothing else from the answer. |
| The disk is full. | Failure | The entry is saved or refused as before; its missing vector leaves it to the words. |

## Assumptions

- **A1:** The person's own search stays by words. The request was about the memory as agents use it, and the window part stays small.
- **A2:** There is no threshold of nearness, because it differs from model to model. So a search with meaning can give entries that are not about the query, and the sentence of 0100/FR-003 tells the agent. The added entries make an answer longer by up to 5 titles.
- **A3:** 0.7 seconds for the model keeps an agent search within the 1 second of 0100/SC-004.
- **A4:** The suggested model is `embeddinggemma-2:270m` of Ollama (a download of about 300 MB, Apache 2.0). In a trial with 40 invented entries and 30 searches in other words, in English, Turkish, German, and Japanese, the word search found the entry 4 times and this model 30 times among its first 5. That shows that it works, not how good it is on the person's own memory.
- **A5** (stated limit): Over the private network the texts travel unencrypted, and a private address names another computer in another network. The office does not recognise networks. Encryption, public addresses, and a key for an address are not in this change.
- **A6** (stated limit): "This computer" says where the office sends, not what the program does then. A program can pass the texts on, for example LM Studio with a linked device, and the office cannot see it.
- **A7** (stated limit): WHILE the model program does not run, another process of this machine, an agent included, can take its port and receive the texts, entries outside its reach included. The office cannot tell the two apart. The owner's proxy accepted this limit on 2026-12-30, with the sentence of FR-009 and a part of the documentation.
- **A8** (stated limit): On Windows, and wherever 0080 cannot hide the private folder, an agent process can use the files of the office and so change this setting or read vectors. There "only the person" holds for the requests of the agent channel only.

## Out of scope

- A model or a program to run one in the app's packages, and a download from the app.
- `https`, public addresses, and a key or password for an address.
- Search by meaning for the person, which is a later change, links or graph places by meaning, and a use of vectors for the daily check.
- A threshold of nearness, a second address as a fallback, and another interface than the common embeddings one.

This change ends the lines "Search by meaning" of the Out of scope of 0100, 0101, and 0119 for the search of agents, with a model that the office calls and does not run.

## Texts that change with this change

Each says today that office data stays on the machine. Each gets the exception: "unless you switch on search by meaning and give it the address of another computer".

| Where | Text today |
|---|---|
| `README.md`, "Local only" | "sends no office data to any outside service" |
| `CHANGELOG.md`, 0.1.0 | "runs on your machine only and sends no office data to any outside service" (on branch `docs/readme-landing`) |
| `docs/PRD.md`, R4 and NFR-02 | "sends no data out"; "sends no office data or telemetry outside the machine" |
| `docs/operations.md`, `docs/ARCHITECTURE.md` | a new part that says what goes where, the limits A5 to A8 included |
| Landing page, `src/i18n/en.json` and `tr.json`, keys `download.text` and `group.safe.1` | "sends no office data out" |
| Release notes of 0.1.0 | the new setting, off by default, and the same sentence |

`docs/mvp-readiness.md` records a past measurement and stays as it is.

## Deviations

- 2026-12-30: FR-005: said nothing about a locked store of the secrets → amended: no text goes out until the office can replace every stored value. After a start with a locked keyring, or when one secret cannot be opened, it would have sent an entry that holds such a value as it is. Found in the review of part A. Approved by delegated review, 2026-12-30.
- 2026-12-30: FR-008, FR-009, FR-010, Flow, States, Accessibility: the dialog showed the programs of this computer and a free address one under the other, with every sentence about the texts in full → amended: two questions, only the part of the chosen place, and the first sentence about the texts with the others on request. The question before texts go to another computer keeps both sentences. The dialog opens on the saved model, because a program at an address of its own was not shown and another model could take its place. The person asked for a form that is easier to understand. Approved by delegated review, 2026-12-30.
- 2026-12-30: FR-004, FR-008, Edge cases: nothing ended a running switch on, and the dialog stayed open until the model program answered, up to about 35 seconds → amended: the person can cancel it. Approved by delegated review, 2026-12-30.
