---
status: draft
shape: small
capability: task-page
---

# 0105: Attachments for an agent that works in its project folder

## Intent

An agent adds files to a card and gets copies of its attachments from the folder that its own settings name. An agent that works in the folder of its project has no such folder, so the office refuses both requests, although its CLI reads and writes there all the time. This change lets such an agent use attachments too. Its copies then land in the person's repository, so the office also keeps git from listing them.

## Terms

As in 0090: card, board agent, card assignee agent, copy folder. As in 0097: folder agent.

| Term | Meaning |
|---|---|
| Folder now | The folder that an agent works in: for a folder agent, the folder of its running session, else the folder of its project; for every other agent, its own working folder, which is the worktree for an agent with one. An agent with none of these has no folder now. |
| Copy folder (changes 0090) | The folder `.office-attachments` inside the agent's folder now. |

## Requirements

### MODIFIED

- **0090/FR-012** (US7): THE SYSTEM SHALL let a board agent, and the card assignee agent whatever its role, list the attachments of the card, add a regular file from inside its folder now (0105 Terms) as an attachment under the rules of FR-010, and get a copy of an attachment, each under the holds of 0007 and the rate limit for board changes (each kept attachment and each copy one board change); THE SYSTEM SHALL put a copy only in the copy folder of the agent's folder now, which it makes when it is missing, together with one file `.gitignore` in it that keeps git from listing the copies, under a name that it makes from the attachment id and the name in visible form with every path separator and every leading dot replaced, and SHALL answer the path; THE SYSTEM SHALL make that `.gitignore` only when it makes the copy folder itself and never over a file, and SHALL write nothing else in a working folder or a project folder and nothing in a CLI's configuration (0001/FR-021); IF the file to add resolves outside the agent's folder now or is not a regular file, a part of the path to the copy (the copy folder included) is a link or is not a folder, a file of the copy's name exists, the agent has no folder now, or the agent may not read the card (FR-008), THEN THE SYSTEM SHALL refuse it, write nothing, tell the agent the reason, and record the refusal. Every board agent and the card assignee agent can read every attachment of the card; the office does not scan an attachment for secret values. (modified by 0105)

### PRESERVED

- **PB-1:** An agent with a working folder or a worktree of its own adds from the same folder and gets its copies in the same place as before.
- **PB-2:** The rules of the file stay for every agent: no path and no link that leaves the folder, only a regular file, no copy over a file (0090/SC-010).
- **PB-3:** The kept attachment stays in the data folder of the office, never in a repository (0090/FR-011).

## Success criteria

- **SC-001:** A folder agent adds a file of its project folder (1 of 1 kept) and gets a copy of an attachment (1 of 1, in the copy folder of the project folder, path in the answer); a path outside the project folder, a link that leaves it, and a named pipe are refused and recorded (3 of 3).
- **SC-002:** While a folder agent runs and its project gets another folder (0097), its next add and its next copy use the folder of its session (2 of 2); after its next start they use the new folder (2 of 2).
- **SC-003:** In a git repository with no copy folder, after one copy `git status` lists 0 new files. With a copy folder that was there before, with or without a `.gitignore`, a copy changes 0 other files in it (2 of 2).
- **SC-004:** An agent with neither a working folder nor a project is refused with the reason (1 of 1).

## Edge cases

- Two agents of one project use the same copy folder. Each copy has the id of its attachment in its name. When one agent has already copied an attachment, the same request of the other is refused because the file is there, as today for two requests of one agent.
- The office makes the copy folder but cannot write the `.gitignore`: the request is refused with the reason, no copy is made, and the folder that the office just made is removed.
- The project folder does not exist: the request is refused with the reason of today for a working folder that cannot be opened.

## Assumptions

- **A1:** Reading the project folder gives the agent nothing new: its CLI runs there. The board shows an attached file to everyone who can read the card, as for every other agent (0090/A12).
- **A2:** Agents of one project can read each other's copies, as they can read every file of that folder.
- **A3:** The refusal of a second copy says that the file is there. Its name follows from the id and the name of the attachment, which the list of attachments gives, so the second agent can find the file and read it.

## Out of scope

- A `.gitignore` for a copy folder that exists already.
- A change of any other `.gitignore`, or of git settings.
- Removing old copies.
