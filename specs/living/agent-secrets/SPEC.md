# Secrets that reach running agents

## Intent

The person saves secrets in the office. The office seals each value and gives it to running agents. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0026-agent-secrets](../../changes/archive/0026-agent-secrets/SPEC.md)
- [0096-secret-in-stored-text](../../changes/archive/0096-secret-in-stored-text/SPEC.md)
- [0080-agent-private-files](../../changes/archive/0080-agent-private-files/SPEC.md) (updates the threat row T3 and A2 only; its entries are in [Private files out of the agents' reach](../agent-confinement/SPEC.md))

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0026/FR-017, 0026/FR-018 | 0049 | Change 0026, Requirements |
| 0026/FR-005, 0026/FR-007 | 0074 | Change 0026, Requirements |
| 0026/FR-012 | 0090, 0096, 0100, 0107 | Change 0026, Requirements |
| 0026/FR-009, 0026/FR-019 | 0096 | Change 0026, Requirements |
| 0026/A13 | 0096 | Change 0026, Assumptions |

Changes of other capabilities that this file names:

- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0012: [Directive delivery](../directive-delivery/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0009: [Agent and team templates](../agent-templates/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0017: [Leftover processes and ended commands](../process-cleanup/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0049: [Settings and About](../settings-and-about/SPEC.md)
- 0068, 0073, 0079: [Agent briefing](../agent-briefing/SPEC.md)
- 0107: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0074, 0102: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0100: [Memory of projects and teams](../project-team-memory/SPEC.md)

## Change 0026: Secrets that reach running agents

### Intent

Today the person gives an agent an API key as an environment variable in the agent's office additions (0001/FR-022). The key sits in the office's storage as plain text, it is applied only at the next session start (0001/FR-023), and a key that changes means a restart of every agent that uses it. This change adds a secret store. The person saves a secret once in the desktop app. The office keeps it sealed at rest, with a key that the OS keyring or an owner-only file protects. A running agent reads the secrets that the person granted to it, at the moment it needs them, through an office command it can call. Replacing a secret reaches every running agent at its next read, with no restart. This change also fixes what may never hold a secret value: logs, the action record, notifications, exports, crash files, and stored terminal output.

### Requirements

- **0026/FR-001** (US1): THE SYSTEM SHALL let the person save a secret with a name and a value in the desktop app, and SHALL show it in a list with its name, its version, the time of its last change, and the agents that hold a grant.
- **0026/FR-002** (US1, US5): THE SYSTEM SHALL keep every secret value sealed, and SHALL NOT write a value as readable text to the office database file, its write log, its shared-memory file, or any other file the office creates. THE SYSTEM SHALL keep the store key outside the office database file.
- **0026/FR-003** (US1, US4): THE SYSTEM SHALL keep the store key in the OS keyring where the OS offers one for the owner (macOS Keychain, Windows Credential Manager, Linux Secret Service) and otherwise in an owner-only key file, SHALL decide this once, when the store key is created, SHALL show the key custody as text in the Secrets dialog, and SHALL NOT move or recreate the store key without the person's reset (FR-015).
- **0026/FR-004** (US1, US5): THE SYSTEM SHALL NOT return a stored value to a user client in any answer, event, export, or screen. The person can replace a value and delete a secret and cannot read a value back.
- **0026/FR-005** (US1, US2): THE SYSTEM SHALL let the person grant a secret to an agent and revoke the grant, SHALL give a grant to no agent until the person does, SHALL NOT pass a grant to an agent's parent, children, or later agents, and SHALL let an agent read only the secrets it holds a grant for; WHILE the structure switch of 0074 is on, a CEO or a team lead MAY ask for a grant to an agent of its own subtree, and the grant SHALL be made only when the person accepts the confirmation item of 0074/FR-005, which shows the target's command and working folder and marks agent-made changes to them (0074/FR-010), and MAY revoke a grant of an agent of its own subtree. (modified by 0074)
- **0026/FR-006** (US2): WHEN a running agent asks the office for its secrets, THE SYSTEM SHALL answer the names and versions of the secrets that agent may read. WHEN it reads a granted secret by name, THE SYSTEM SHALL answer the current value and version, in the same session, without a restart of the agent.
- **0026/FR-007** (US2, US4): IF an agent reads a secret that does not exist, was deleted, or was never granted to it, THEN THE SYSTEM SHALL answer `not_found` with one text that is the same in all three cases, so that an agent learns nothing about a secret it may not read. A user client cannot call the read request, and an agent cannot save, replace, or delete a secret, or grant a secret without the confirmation item of 0074/FR-005; both are refused as any request outside the caller's allowlist (0002). (modified by 0074)
- **0026/FR-008** (US3): WHEN the person saves a value under the name of an existing secret, THE SYSTEM SHALL replace the value, raise the version by 1, keep the grants, and answer every later read with the new value. THE SYSTEM SHALL show for each grant the version that the agent read last and the time, or `not read yet`.
- **0026/FR-009** (US4): WHEN the person deletes a secret, THE SYSTEM SHALL first do the replacement of 0096/FR-002 and then remove its sealed value and all its grants; WHILE the store is locked, THE SYSTEM SHALL refuse the delete (0026/FR-019) and SHALL say beside the Delete button that a delete needs the open store and that, when the store key is gone for good, only the reset removes the secret. WHEN an agent is deleted, THE SYSTEM SHALL remove its grants. (modified by 0096)
- **0026/FR-010** (US2, US5): THE SYSTEM SHALL record every read of an agent, accepted or refused, in the action record with the agent as actor, the secret name, and the version when there was one, and SHALL record every save, replace, delete, grant, revoke, and reset of the person with the person as actor and the name, and SHALL NOT put a value in any of these entries.
- **0026/FR-011** (US2): THE SYSTEM SHALL refuse a read while the office or the agent is on hold (0007/FR-004), and SHALL limit the reads of one agent to the number in the setting `limit_secret_reads_per_agent` per rolling 60 seconds (1 to 1000, default 20), as 0007 limits the other actions of an agent. A refusal names the hold or the limit.
- **0026/FR-012** (US5): BEFORE the office stores or sends agent-supplied text, THE SYSTEM SHALL replace each exact occurrence of any stored secret value, also an occurrence that is split across two chunks of terminal output, by the placeholder `[secret NAME]`. This covers every place below, and no place is left to a caller's judgment:
  - (a) stored recent output of a session and the replay shown when the person attaches;
  - (b) action record texts, including the entries of the 0017 sweep and the entries of directives, reports, refusals, and reads;
  - (c) the stored display text of every process identity and every helper identity (0017), where the hash of the whole command line is computed from the original command line before the replacement, so that the sweep still matches the process;
  - (d) notification texts, Needs you items, and reports (0015), including the report line typed into a parent's terminal;
  - (e) the stored task text of an agent (0011);
  - (f) a directive (0012): its entry in a target's queue, the text typed into the target's terminal, and its record entries;
  - (g) the name, objective, and startup prompt that an agent gives to a new agent or a temp (0002, 0020), as stored and as typed, and the finished temp records (0020);
  - (h) events and answers that the office sends to a client and that carry text from (a) to (g), (i), (j), or (k);
  - (i) the title and the body of a card, a comment, and the name of an attachment that an agent sends (0030, 0090), and the old and new values of the activity entries made from them;
  - (j) the content and the file name of a document of a Needs you item, and the choices of a report, before the office keeps them and again each time before it shows them (0107/FR-004);
  - (k) the title, the text, and the source of each version of a memory entry and of each proposal (0100), also when the person typed them.

  It does not cover the live stream to an attached terminal (A3), text that the person typed in the desktop app other than a briefing text (0096/FR-001, 0096/FR-002) and (k), the content of an attachment file (0090/FR-012), or text other than a briefing text that the office stored before the secret was saved (A13). (modified by 0090, 0096, 0100, 0107)
- **0026/FR-013** (US5): THE SYSTEM SHALL NOT put a value, or any part of it, in the server log, in an error text, in a panic message, in a refusal reason, or in a debug print, and SHALL ask the OS not to write a memory dump of the server process where the OS lets a process do so (A5).
- **0026/FR-014** (US5): THE SYSTEM SHALL NOT include a secret name, value, or grant in a template, in an export of templates (0009), or in any other file the person can export.
- **0026/FR-015** (US4): WHEN the store is locked or its store key is lost, THE SYSTEM SHALL let the person reset the store after a confirmation that names how many secrets it will remove. A reset removes every secret, grant, and the store key, and the next save creates a new store key under FR-003.
- **0026/FR-016** (US1): THE SYSTEM SHALL accept a secret name of 1 to 64 characters that starts with a letter A to Z and holds only the letters A to Z, digits, and underscore; a value of 8 to 8192 bytes of UTF-8 text without a NUL character; and at most 100 secrets. It SHALL refuse anything else with the reason named.
- **0026/FR-017** (US1, US4): THE SYSTEM SHALL make every action of the Secrets card and its dialogs available from the keyboard (0001/FR-028), SHALL show the state of every grant and every version as text and not only as color, and SHALL confirm a delete and a reset in a dialog before it acts. (modified by 0049)
- **0026/FR-018** (US1, US5): THE SYSTEM SHALL show every secret value field as masked input, only inside a dialog, SHALL empty it when the person saves, cancels, closes the dialog by its Close button or by Escape, or when the server refuses the value, and SHALL NOT keep a typed value in the app's saved state, its URL, its logs, or an error text. (modified by 0049)
- **0026/FR-019** (US2, US4): WHILE the store is locked, THE SYSTEM SHALL refuse every read, every save, and every delete with the reason `the secret store is locked: <custody>`, SHALL try the store key again at the next request without a server restart, and SHALL NOT overwrite or drop a sealed record except by the person's reset (0026/FR-015). (modified by 0096)

This change modified: 0002/FR-008, 0007/FR-007, 0007/FR-009. The final text is under the change that owns each id. The table of rate limits under Assumption A3 of 0007 gained one row, which is in Rate limits above.

### Preserved behaviors

- **0026/PB-1:** The environment variables in office additions keep their behavior: stored as before, applied at the next session start (0001/FR-022, 0001/FR-023), blanked in an export (0009 A6).
- **0026/PB-2:** The agent connection keeps its proof and its allowlist. This change adds `secret.available` and `secret.get` to it and nothing else (0002).
- **0026/PB-3:** The office token never appears in an agent's environment, and a user client still proves the office token (0001/FR-007, 0002).
- **0026/PB-4:** A session's recent output is still stored and replayed in order, capped by lines and by bytes (0001/FR-003, 0001/FR-016); only a secret value in it changes to the placeholder (FR-012).
- **0026/PB-5:** The server log keeps its rule: ids, status, and error kinds, and now never a secret value (FR-013).
- **0026/PB-6:** The action record keeps its entry fields and its display in the agent's details (0001/FR-011); this change adds two kinds (the contract lists them).
- **0026/PB-7:** A hold and every rate limit of 0007 keep their text and order for the actions they cover; reads join them as one more agent-made action (FR-011).
- **0026/PB-8:** The 0017 sweep still matches a process by the hash of its whole original command line, and ends it as before, also when the stored display text holds a placeholder (0017/FR-003 to 0017/FR-007).

### Terms

Terms that this change defines. The other terms are as in 0001, 0002, 0007, 0009, 0011, 0012, 0015, 0017, and 0020.

| Term | Meaning |
|---|---|
| Secret | One named value that the person saved in the office: a name, a value, a version, and a list of grants. |
| Value | The text of a secret. Only the person's save request and a granted agent's read carry it. |
| Sealed | Stored encrypted and authenticated, so that the stored bytes show nothing about the value, and a stored record cannot be moved to another secret without detection. |
| Store key | The key that seals every secret. It is never kept in the office database file. |
| Key custody | Where the store key lives: `os_keyring` (macOS Keychain, Windows Credential Manager, Linux Secret Service) or `key_file` (an owner-only file in the office's private data folder). Shown to the person as text. |
| Locked | The state in which the office has sealed secrets and cannot get the store key at this moment, for example a keyring that is locked or not running. |
| Grant | The person's permission for one agent to read one secret. It belongs to the pair of that secret and that agent. |
| Version | A whole number that starts at 1 for a new secret and grows by 1 each time the person replaces the value. |
| Read | One accepted `secret.get` of an agent: it returns the value to that agent. |
| Placeholder | The text `[secret NAME]` that stands for a value in anything the office stores or sends (FR-012). |
| Agent-supplied text | Text that an agent or its processes produced or sent, and that the office stores or sends on: terminal output, a command line of a process (0017), a directive (0012), a report (0015), a task text (0011), a name or objective that an agent gives to a new agent or a temp (0002, 0020), and the texts the office builds from them. Text that the person typed in the desktop app is not agent-supplied text. |
| Agent, action record, hold, limit, office token | As defined in 0001, 0002, and 0007. |

### Threat model

Assets: the secret values, and the store key. Trust boundary: the office process and its owner-only folder, with the OS keyring, on the owner's machine (0001/FR-005, 0001/FR-008, 0001/FR-009).

| # | Actor and attack | Answer in this change | Left over, stated plainly |
|---|---|---|---|
| T1 | Another OS user reads the office's files or the keyring. | Owner-only files (0001/FR-009); the keyring item belongs to the owner's login (FR-002, FR-003). | None above 0001/FR-009. |
| T2 | A copy of the office database leaves the machine alone: a backup, a sync folder, a support attachment. | Sealed values; the store key is not in the database (FR-002). With `os_keyring` the copy is useless without the keyring. With `key_file` the copy is useless without the key file, which sits in another file of the same folder. | With `key_file` a copy of the whole data folder opens the secrets. The dialog shows the custody, so the person knows. |
| T3 | A program that runs as the owner reads the keyring item or the key file, or the office token file. | Not stopped outside an agent session. On Linux an agent session cannot read the key file or the office token file (0080/FR-002); the keyring stays reachable (0080/A5). (updated by 0080) | A hostile program with the owner's rights outside an agent session can read every secret, and the reaches of 0080/A7 stay open. This change does not claim otherwise (A2). |
| T4 | An agent that is prompt-injected or hostile reads a secret it should not, or all of them. | Per-agent grants, no inheritance (FR-005); the same `not_found` for denied and missing names (FR-007); holds and a rate limit (FR-011); every read recorded (FR-010). | An agent that holds a grant can use or leak that one value (A1). Revoke the grant and rotate the value. |
| T5 | An agent changes or grants secrets, or reads another agent's secrets. | The agent allowlist has no write request; a user request is not offered (FR-007). | None. |
| T6 | A value reaches a log, an action record entry, a notification, a Needs you item, an event, or an export. | Placeholders at every storing point (FR-012); no value in logs or errors (FR-013); exports hold no secrets (FR-014); events and entries carry names only (FR-010). | None for an exact value. A changed form of a value (base64, split by an agent over several lines) is not recognized (A3). The replacement is a weak guessing oracle (A14). |
| T7 | A value reaches the stored terminal output, because the agent printed it. | Placeholder in stored and replayed output (FR-012). | The live stream to the attached terminal shows what the agent printed (A3). The CLI's own transcript, which the CLI keeps in its own folders, can hold it (Out of scope). |
| T8 | A crash or a panic writes memory or a message to disk. | No value in panic text or errors; the server asks the OS for no memory dump (FR-013). | An OS that writes a dump anyway (A5). |
| T9 | A sealed record is copied over another, or edited. | A sealed record is bound to its secret and its version, so a moved, old, or edited record fails to open and the read is refused with an internal error that holds no value (contract). | None. |
| T10 | The keyring is missing, locked, or replaced. | A locked state, no silent new key (FR-003, FR-019); a reset by the person only (FR-015). | The secrets are unreadable until the keyring returns or the person resets. |
| T11 | A leaked or stale client keeps using a grant. | A grant is checked at every request, so a revoke applies at the next read (FR-005). | A value that the agent already read stays with it (A1). |
| T12 | The desktop app keeps the typed value. | Masked input, cleared at save, cancel, and close (FR-018); the app's saved state and logs never hold it. | A screenshot tool or an input logger on the machine (T3). |

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Secret | One named value the person saved. | name, version, sealed value, created, last changed | Name is unique in the office. Has zero or more grants. The value never leaves the office except in a read answer. |
| Grant | One agent's permission to read one secret. | last read version, last read time | One per pair of secret and agent. Deleted with its secret or its agent. |
| Store key | The key that seals every secret. | custody (`os_keyring` or `key_file`) | One per office. Created at the first save. Replaced only by a reset. |
| Action record entry (extends 0001) | A read or a change. | two new kinds: `secret_read`, `secret_change` | Names a secret and a version, never a value. |

### Success criteria

- **0026/SC-001:** After 20 secrets are saved, each with a unique marker, and the server stops, a byte search of the database file, its `-wal` and `-shm` files, and every file under the office's data folder (the key file excluded, which holds only the store key) finds 0 of the 20 markers.
- **0026/SC-002:** With 5 agents that read 3 secrets each, print every value to their terminals, send one in a report and one in a directive to a child, give one to a new agent as its task text and one to a temp as its objective, run one helper process whose command line carries a value for more than 10 seconds and then kill the server and start it again, and cause one failed read, a byte search of the same files, of the action record, of every notification and Needs you item, and of every message that a recording client received finds 0 of the markers in any of them, including the stored process identities, the sweep entries, the directive queue, the stored task texts, and the stored temp objectives. The stored output and the records show `[secret NAME]` at 100% of the occurrences that an agent printed whole, and the sweep ends the helper process that carried a value in its command line (0017/SC-005 test).
- **0026/SC-003:** With 30 running agents that each hold a grant and read the secret once, replacing the value makes 100% of the 30 next reads return the new value and version 2, with 0 sessions restarted and 0 environment changes.
- **0026/SC-004:** In 100 reads by agents that hold no grant, that hold a grant for another name, or that name a deleted secret, 100% are answered `not_found` with the same text and none is answered with a value; a read by a user client is not offered.
- **0026/SC-005:** After a delete, a read of the deleted name is `not_found` for 100% of the agents that held a grant, the office holds 0 sealed records and 0 grants of it, and the database file and its `-wal` and `-shm` files hold 0 copies of its sealed bytes after the next server start.
- **0026/SC-006:** With the keyring unavailable at the first save on Linux, the store key is in the key file, the dialog says `key file`, the key file is readable only by the owner (mode 0600 on Linux and macOS, an owner-only access list on Windows), and a later start with the keyring available does not change the custody.
- **0026/SC-007:** With the keyring locked after secrets were saved, every read and every save is refused with the locked reason within 1 second, the sealed records stay unchanged byte for byte, and the first request after the keyring unlocks succeeds without a server restart.
- **0026/SC-008:** In a template export of an office that has 5 secrets with grants, a byte search finds 0 secret names, 0 values, and 0 grants.
- **0026/SC-009:** A person who has the dialog open saves a secret, grants it to an agent, replaces the value, revokes the grant, and deletes the secret, using the keyboard only, in under 2 minutes, and the value field is empty after each save.
- **0026/SC-010:** An agent that reads more than the limit within 60 seconds gets a refusal that names `limit_secret_reads_per_agent` on read 21 (default), and a read while the agent is on hold is refused with the hold reason; both are recorded with the agent as actor.

### Assumptions

The bare `A1` to `A14` in the text above and in the threat model name these assumptions of 0026.

- **A1:** A value that an agent reads is in that agent's hands. The office cannot take it back, cannot see where the agent puts it, and cannot stop the agent from writing it to a file or sending it to a tool. Revoke and rotate is the answer (FR-005, FR-008). Granting is the person's decision, per agent.
- **A2:** The office defends against copies of its files, other OS users, and agents. It does not defend against a hostile program that runs as the owner outside an agent session, which can read the office token and the keyring (T3); on Linux an agent session cannot read the token or the key file, and 0080/A7 names the reaches that stay open. (updated by 0080)
- **A3:** Replacement of values (FR-012) is exact-match and best effort: it finds each occurrence of the value as it is, also across chunk borders, and not an encoded or re-split form. It runs at the points where the office stores or sends text. The live stream to an attached terminal is the person's own screen, and changing it would break escape sequences, so it is not changed. The end of a chunk that could be the start of a value is held back for at most 100 ms of silence and then goes to the screen and the stored output as it is, so a screen and an input-line check never wait for more output; a value split across a longer pause is not replaced. At the end of a session its kept output is written anew as finished lines (0001/FR-016), and these lines are replaced once more, so a value that was saved during the session, or that was drawn in parts, leaves them too. (modified by a repair of the kept output)
- **A4:** FR-012 replaces text by value. A value of 8 bytes or more is the minimum (FR-016), because a one- or two-character value would replace unrelated text across all stored output, which the person cannot undo. A value that is a common word of 8 or more characters can still match unrelated text; the person chooses the value.
- **A5:** Asking the OS for no memory dump means: core dump size 0 on Linux and macOS for the server process, and on Linux also marking the process not dumpable, which stops a same-user debugger or a read of its memory through `/proc`. Windows has no per-process switch that the office can rely on; the plan records what it can do there, and a dump written by the OS anyway is outside the office's reach.
- **A6:** Key custody per OS: macOS uses the Keychain; Windows uses the Credential Manager, whose items are protected for the logged-in user; Linux uses the Secret Service on the session D-Bus when it answers (GNOME Keyring, KWallet), and falls back to the key file when it does not, for example on a headless machine. The key file sits in the office's private data folder with the same owner-only rule as the office token (0001/FR-009).
- **A7:** The value reaches the server over the office connection, which accepts only the same machine and a valid token (0001/FR-007, 0001/FR-008). It is not encrypted again on that hop.
- **A8:** The value reaches an agent only in the answer of `secret.get`. Nothing is added to the agent's environment or to its startup prompt.
- **A9:** The Secrets dialog is the person's "Settings" for this change. A full settings screen is a separate change.
- **A10:** The person who reads the dialog is the owner. The office has one owner, so no per-person rights exist (0001).
- **A12:** The office knows the values only while it holds them open. After a server start with a locked store it knows none, so it cannot replace a value in text that an agent produced during that time (FR-012). No agent can read a secret while the store is locked (FR-019), so such an agent holds a value only from an earlier read. Revoke and rotate answers it (A1).
- **A13:** Other than a briefing text and a line of the action record (0096/FR-002), the office does not rewrite text that it stored before a secret was saved, or text of a value that was replaced by a newer one: the replacement works on what the office stores from then on. The kept output of a session that still runs is replaced at its end (A3). From the first step of a save on, the office also replaces the new value in every text that arrives, and when the save fails it goes back to the values from before. A person who saves a value that an agent already printed should rotate it (A1). (modified by 0096 and by repairs of the action record and of the kept output)
- **A14:** The replacement is a weak oracle: an agent that holds no grant can send a guess in a directive to its own child and see whether it arrives as `[secret NAME]`. For a high-entropy key this tells it nothing in practice, and the minimum length (FR-016) keeps short values out.
- **A11:** The sealing method, the crates, the table layout, and how the placeholder search runs on a stream are for the plan.

### Out of scope

- A secret mark on environment variables, and moving existing environment values into the store.
- A secret that an agent saves, grants, or shares with another agent.
- Grants through templates, teams, or inheritance (0009, 0002).
- Placing a secret in an agent's environment or startup prompt at session start.
- Changing the transcripts that the CLIs keep in their own folders (0001/FR-021).
- Rotating the store key itself while secrets exist (a reset is the way, FR-015).
- Moving the store key between the keyring and the key file.
- Syncing secrets to another machine (0006), and import or export of secrets.
- A settings screen for anything else, and a master password.
- Replacing values in the live terminal stream, or recognizing encoded forms (A3).
- Defending against a hostile program that runs as the owner (A2).

### Notes from Deviations

- **No requirement is deferred or changed.** The Deviations section of 0026 is empty.
- **Held tail (0026/A3).** The redaction releases the end of a chunk that could begin a value after 100 ms of silence, so the screen and the 0012 input-line check never wait for more output. A value split across a longer pause is not replaced. Spec review r3 of PR #141 asked for this.
- **One keyring account for each office.** The account is `secret-store-key-` and a random id that the office keeps in `secret-office-id` in its data folder, so two offices of one OS user never share a key. A keyring that already holds a key for the account is never written over: the key goes to the key file. This was added after spec review r3 and is not a change of a requirement text.
- **Gaps stated as PARTIAL or NOT RUN in the QA report.** 0026/SC-006 is PARTIAL (the owner-only access list on Windows and the keyring on macOS and Windows were not run). 0026/SC-007 is PARTIAL (the 1-second bound was not timed, and the lock is a fake keyring). 0026/FR-013 is PARTIAL (no Windows memory dump switch, A5). A hands-on run with a real signed-in CLI was NOT RUN.
- **Names with format characters (follow-up after #143).** A schedule name with a zero-width or bidi format character is refused with the rule `format_character`, so "Nightly" and "Nightly" with a hidden character are never two schedules. The edge case row of the archived spec that names a name "with a control character" holds for this rule too. A directive text may keep these characters, because an emoji sequence needs the joiner. The schedule tables also carry SQL CHECK constraints for the lengths, the hours range, the columns of each repeat kind, and the run results; they add no requirement.
- **A reset that leaves the key, and the reset control (0026/FR-015).** A reset removes the secrets and grants first. The store keeps its custody mark until the key is gone, so a reset that cannot remove the key (a locked keyring) can be repeated, also with no secret left, and the next save does not find the old key in the keyring. The answer names why the key stayed, in plain words ("the keyring is locked"). When the key is gone but the custody mark cannot be cleared, the reset still counts: the answer carries a note and the record keeps the reset, and a repeated reset finishes the clearing. The Secrets dialog shows that note as plain text right after the reset, and the window's live region speaks it; a reset with no note shows and speaks nothing more. The Secrets dialog shows the reset control for a locked store, and also for a ready store with no secret, so the person can repeat a reset that left the key. After the person deleted the last secret the control shows too; a reset there only removes the key, and a new key is made at the next save.
- **Edge cases, user stories, and the user experience** are in the archived spec.

## Change 0096: A stored secret value does not stay in a briefing text

The person can type or paste a secret value into the CEO guide, a system prompt, or a persona. Today the office stores the text as typed and replaces the value only when the text leaves the store. When the secret is replaced or deleted, the office forgets the old value, so a later briefing or record shows it in clear. After this change the stored text itself holds the placeholder `[secret NAME]`.

**Briefing texts** in this spec: the custom CEO guide (0073), the custom system prompt of an agent (0079), and the persona of an agent (0068), also of an archived agent.

### Requirements

- **0096/FR-001:** WHEN the person saves a briefing text, in any form or request that writes one, THE SYSTEM SHALL replace each exact occurrence of a stored secret value by `[secret NAME]` before it stores the text, and SHALL store, answer, and record only the replaced text; the earlier text that the record of a save, a reset of the guide, a restore of a system prompt, or a cleared persona names SHALL be replaced with the values of the same moment. WHILE the office knows no value, THE SYSTEM SHALL try to open the store before the replacement (0026/FR-019), so that a store that was unlocked after the start counts at the first save. THE SYSTEM SHALL check the length limit of the text (0068/FR-006, 0073/FR-005, 0079/FR-006) on the typed text and again on the replaced text; IF the replaced text is too long, THEN THE SYSTEM SHALL refuse the save with the same rule, SHALL name no value, and SHALL keep the earlier text.
- **0096/FR-002:** WHEN the person saves a new secret, replaces a value, deletes a secret, or resets the store, THE SYSTEM SHALL first replace in every briefing text, and in the words of every stored line of the action record, each value that it knows, the old value and the new one included, and SHALL change the secret only after that. A line of the record SHALL keep its place, time, kind, actor, and agent, and SHALL count as a text in the number of changed texts. THE SYSTEM SHALL run every check of the request, open or make the store key, and seal a new value before it changes a text. IF the texts cannot be changed, THEN THE SYSTEM SHALL refuse the request, keep the secret, and say that the texts could not be changed. IF the texts were changed and the change of the secret then fails, THEN THE SYSTEM SHALL keep the placeholders, SHALL say in the answer that the texts were changed and the secret was not, and SHALL record the failure with the number of changed texts. THE SYSTEM SHALL let no save, reset, or restore of a briefing text run between the first step and the moment when it replaces the new set of values. A store that is locked at the end SHALL NOT make the office forget a value that it knows. THE SYSTEM SHALL leave a value alone where it is a part of the placeholder of a stored secret, so that a second replacement changes nothing. THE SYSTEM SHALL keep a text whole when a placeholder makes it longer than its limit, and SHALL add the number of changed texts, with no text and no value, to the action record entry of the secret change. (modified by a repair of the action record)
- **0096/FR-003:** WHILE a briefing text that the desktop app shows holds a placeholder, THE SYSTEM SHALL show below the text a line that names each placeholder once and says that the agent does not get the value, for example "[secret API_KEY] stands for a stored secret. The agent does not get its value.", and SHALL give the line to a screen reader when it appears. WHEN a save is kept, THE SYSTEM SHALL show the stored text in the field, and not the typed one. The persona field SHALL say in its hint that a stored secret value is saved as its placeholder, because the new agent form closes after the save.

### Must keep

- **0096/PB-1:** The replacement in the briefing, in the whoami answer, in the views, and in the action record stays as it is (0068/FR-001, 0068/FR-008, 0079/PB-7). It is the second line of defense for a text that was stored while the office did not know the value.
- **0096/PB-2:** The command, the flags, the environment variables, and the startup prompt that the person gives an agent stay as typed, because the agent starts with them.
- **0096/PB-3:** Text from an agent is replaced when it arrives, as before (0026/FR-012).
- **0096/PB-4:** A revoke of a grant and a reset work while the store is locked (0026/FR-005, 0026/FR-015).
- **0096/PB-5:** No value is in a log, an event, an error, a refusal, or a record (0026/FR-010, 0026/FR-013).

### Success criteria

- **0096/SC-001:** With one stored secret, a save of a text with its value in each of the 4 ways (guide, system prompt, persona of an agent, persona of a new agent) leaves the value 0 times in the stored texts, and the answer holds the placeholder (4 of 4).
- **0096/SC-002:** After SC-001 the secret is replaced in one run and deleted in another: the next briefing, the whoami answer, the views, and the record of the next save or reset hold the old value 0 times.
- **0096/SC-003:** A text that already holds the value in the store, saved by an earlier version or before the secret was saved, holds the placeholder after a save of the secret, a replace, a delete, and a reset (4 of 4), for a running, a stopped, and an archived agent.
- **0096/SC-004:** When the write of the texts fails, the request is refused and the secret and the texts are unchanged (replace and delete, 2 of 2). When the texts were changed and the write of the secret fails, the texts hold the placeholder, the running agent gets its update, and the answer and the record name the failure and the number of texts (save and delete, 2 of 2). When the office stops between the two steps, the text holds the placeholder, the secret still has its old value, and the repeated request ends well (1 of 1).
- **0096/SC-005:** With a locked store a delete is refused with the locked reason and changes nothing; after the unlock it works without a restart (1 of 1).
- **0096/SC-006:** In the built app each of the 3 fields shows the placeholder and the line of FR-003 after a save, with no reload (3 of 3).
- **0096/SC-007:** A search for the test values in the server log, the events, the answers, the refusals, and the action record finds 0.
- **0096/SC-008:** With a pause between the write and the record of a save and of a restore, a delete of the secret at the same time leaves the value 0 times in the action record (2 of 2).
- **0096/SC-009:** An office that starts with a locked store, is unlocked, and then saves a text with a stored value, with no read of a secret in between, stores the value 0 times (1 of 1). A store that locks between the save of a secret and the end of the request leaves every known value known (1 of 1).
- **0096/SC-010:** With a secret DB_PASSWORD and another secret with the value PASSWORD, a second run of the replacement changes 0 texts.

### Edge cases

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
| A text is saved while the store is still locked, and the office does not know the value. | It is stored as typed. The next change of a secret after the unlock replaces it (FR-002). |
| The store is reset while it is locked. | The office replaces the values that it still knows. It may know none, so the confirmation says: "A text for an agent can still hold a value. Check the CEO guide, the system prompts, and the personas." |
| A secret whose record does not open is deleted or replaced. | It goes ahead, because the person has no other way. The office may not know its old value, so a text can keep it. |
| The person types `[secret NAME]`. | It stays as it is. |

### Known limits

- A secret that was replaced or deleted before this version: the office does not know the old value, so a text that holds it keeps it. The release notes tell the person to check the three texts.
- The replacement is final. A value that is a common word of 8 or more letters is replaced in every briefing text, also of an archived agent, and a delete of the secret does not bring the word back (0026/A4). The release notes say so.
- A copy of the data folder that was made earlier keeps the old text.
- The replacement is exact (0026/A3): it does not find an encoded or a split value.
- A given briefing that was stored before the secret was saved is not rewritten (0026/A13).

### Assumptions

- **A1:** A delete with a locked store is refused, not kept for the unlock. A kept delete needs a new state of a secret that the person must understand. No agent can read a secret while the store is locked, the person can revoke the grants, and a reset stays possible. A store whose key is gone for good is locked too, so there one secret cannot be deleted alone; the reset of all is the way out, and the app says so.
- **A2:** The two steps are ordered and not one transaction. The order alone is safe: a stop in between leaves a placeholder in a text and the secret unchanged, never a value in clear.

### Out of scope

- The names of agents, teams, and projects. They reach the briefing too, with the value replaced there, but the store keeps them as typed, so the same gap stays for them.
- Schedule texts, board cards, task names, and answers that the person types.
- The office backup: it carries none of the three texts today, and that stays.
- A migration, and a search through the stored texts at a start of the office.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0026-agent-secrets - 2026-11-23
- 0049-settings-calm - 2026-12-17 - modified 0026/FR-017 and 0026/FR-018; the change itself is folded into [Settings and About](../settings-and-about/SPEC.md)
- 0074-ceo-office-control - 2026-12-18
- 0080-agent-private-files - 2026-12-20 - updated the threat row T3 and A2; the change itself is folded into [Private files out of the agents' reach](../agent-confinement/SPEC.md)
- 0096-secret-in-stored-text - 2026-12-23 - modified 0026/FR-009, 0026/FR-012, 0026/FR-019, 0026/A13, and, in [Agent briefing](../agent-briefing/SPEC.md), 0068/A4 and 0073/FR-010
- 0102-session-rename - 2026-12-23 - 0102/FR-008 replaces the values in the session names in the step of 0096/FR-002; the change itself is folded into [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0107-needs-you-documents - 2026-12-27 - modified 0026/FR-012; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
- 0100-project-team-memory - 2026-12-27 - modified 0026/FR-012; its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
