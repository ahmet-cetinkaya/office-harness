---
status: approved
shape: small
capability: server-and-terminal
supersedes:
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2027-01-01
---

# 0122: Save a copy of the office before an upgrade changes it

## Intent

Nobody loses an office by an update. A new version can change the database, that change cannot be undone, and an older version refuses the changed database. Today the program makes no copy, so a person who forgets to make one by hand has no way back.

## Requirements

Words used here: an **upgrade** is the set of all changes that one server start must make to the structure of an existing office database. A **copy** is a file that the server made under this change.

### ADDED

- **FR-001:** WHEN a server start must upgrade an existing office, THE SYSTEM SHALL first save one complete copy of the office database, with the data that stands only in its write log, SHALL check that the copy is whole and can be read, and SHALL begin the upgrade only after that check passed. THE SYSTEM SHALL make all changes of the upgrade or none of them. It SHALL make no copy when there is nothing to change, when the office is new, or when it refuses the database.
- **FR-002:** IF the copy cannot be written, IF it does not pass the check, or IF a change of the upgrade fails, THEN THE SYSTEM SHALL leave every record as it was, start no agent, serve no client, and end the start. It SHALL remove an unfinished copy first, and then write to the server log the reason, the folder of the copies, and that the version used before can still open the office. WHEN the person used "Start server" or "Restart server" in the app, THE SYSTEM SHALL say under "The server did not start." which of the two failed, the copy or the upgrade, that nothing was changed, that the version used before can still open the office, and that the log has the reason. The start at login SHALL try once for each login and SHALL NOT repeat a failed try by itself. Each start by the person SHALL try again.
- **FR-003:** THE SYSTEM SHALL keep the copies only in the private folder (0080/FR-001), readable only by the OS user who owns the office, also while a copy is written. Each copy SHALL be one file that is complete without any other file, and its name SHALL tell the time and the version that made the upgrade, and SHALL NOT begin with the name of the database file. WHEN an upgrade finished, THE SYSTEM SHALL keep its copy and the newest copy of an earlier finished upgrade, and SHALL remove the other copies. WHILE an upgrade fails again and again, THE SYSTEM SHALL keep only the newest copy of these tries, and SHALL keep the copies of the finished upgrades.

### PRESERVED

- **PB-1:** A server that finds a part of the database at a newer version than it knows refuses to start and changes no record (current behavior).
- **PB-2:** The office stays whole across restarts of the server and of the machine (0001/FR-003).
- **PB-3:** The private files of an older office move into the private folder before anything else, and neither the copies nor the folders `before-update` and `after-update` of the guide make that move fail (0080/FR-004).
- **PB-4:** A hidden agent session cannot read the private folder, the copies included (0080/FR-002).
- **PB-5:** A start with nothing to change makes, checks, and removes no copy.

## Success criteria

- **SC-001:** An office with 5 agents and 20 cards, 10 of the cards only in the write log, is upgraded by 2 changes: 1 copy exists, and it holds every record as it stood before (0 differences).
- **SC-002:** For each of 3 causes of a failed copy (a disk that is too small, a folder without the right to write, a damaged database) and for a change that fails, 0 records changed, 0 agents started, 0 clients were served, and 0 unfinished copies stay; the log names the reason and the folder, and the app says what failed, that nothing was changed, and that the version used before still works. The login start makes 1 try, also after 5 minutes. After the first two causes are gone, the next start finishes the upgrade.
- **SC-003:** When the second of 2 changes fails, the database has neither of them, and the previous version serves every record.
- **SC-004:** After 3 finished upgrades there are 2 copies. After 10 failed tries of a fourth there are 3, and after the fourth finished there are 2.
- **SC-005:** On Linux, macOS, and Windows, only the OS user who owns the office can read a copy.
- **SC-006:** A person who follows only the guide (`docs/operations.md`) goes back with a copy of the server: the previous version serves every record as it was at the copy, also after the next login.

## Edge cases

- **The process is ended during the copy or the upgrade:** the office is as before. An unfinished copy never counts as a copy, and the next start removes it.
- **The process ends after the last change, before the server removed older copies:** the upgrade is finished, and its copy counts as the copy of a finished upgrade. The next finished upgrade removes what is too old.
- **The private files could not move into the private folder (0080/FR-004):** the server makes no copy in the old place, where agents can read files, and so it makes no upgrade. FR-002 applies with this reason. An office that needs no upgrade is served as before.
- **A link, a folder, or a file of another user stands where a copy should go:** the server does not follow, open, or replace it. FR-002 applies.
- **Files of the person in the private folder,** such as `before-update` and `after-update` of the guide for a copy by hand: the server never counts, changes, or removes them.
- **A very big office:** when the copy takes longer than the app waits for a start, the app says that the start failed, as it does today for any slow start. The server goes on, and the app connects when the upgrade is done.
- **An old copy cannot be removed:** the server starts, and the log says why. The next finished upgrade tries again.

## Assumptions

- **A1:** Two copies stay: one for the last upgrade, and one more for a fault that shows only after the next. Each copy holds private data, so more is not better.
- **A2:** A copy also holds texts and sealed secrets that the person deleted later. It can hold a value as plain text that the person saved as a secret only after the copy, because the office replaces such a value only in its own database. The guide says so, and that the person may delete the copies. A copy has no age limit.
- **A3:** A copy is no replacement for the office export (0061): the store key of the secrets is not in it.
- **A4:** This change is released together with or before 0121, which brings the next change of the database.
- **A5:** Going back is done by hand with the guide, which this change updates to name the copies of the server. The name of a copy tells the version that made the upgrade; the guide says to install the version that was used before it.

## Out of scope

- A button or a command that restores a copy, a copy on a schedule or on request, and a copy outside the machine.
- Attachments, session output, kept documents, and every other file outside the database. After going back they are as they are then.
