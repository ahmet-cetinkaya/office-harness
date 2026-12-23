---
status: approved
shape: small
capability: task-page
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-23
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

- **0090/FR-012** (US7): THE SYSTEM SHALL let a board agent, and the card assignee agent whatever its role, list the attachments of the card, add a regular file from inside its folder now (0105 Terms) as an attachment under the rules of FR-010, and get a copy of an attachment, each under the holds of 0007 and the rate limit for board changes (each kept attachment and each copy one board change); THE SYSTEM SHALL put a copy only in the copy folder of the agent's folder now, which it makes when it is missing, together with one file `.gitignore` in it that keeps git from listing the copies, under a name that it makes from the attachment id and the name in visible form with every path separator and every leading dot replaced, and SHALL answer the path; THE SYSTEM SHALL make that `.gitignore` only when it makes the copy folder itself and never over a file, so that a copy folder that the office makes appears with its complete `.gitignore` or not at all, SHALL make the two under another name of the office first, a folder that holds at most the `.gitignore` and that a stop of the office may leave, SHALL never replace a folder or file that is there, and SHALL write nothing else in a working folder or a project folder and nothing in a CLI's configuration (0001/FR-021); IF the file to add resolves outside the agent's folder now or inside the data folder of the office, the copy folder resolves inside that data folder (for both, except the worktree there that holds the agent's folder now), the file to add is not a regular file, a part of the path to the copy (the copy folder included) is a link or is not a folder, a file of the copy's name exists, the agent has no folder now, or the agent may not read the card (FR-008), THEN THE SYSTEM SHALL refuse it, write nothing, tell the agent the reason, and record the refusal; the reason for the data folder is one fixed text that does not tell whether the file exists. Every board agent and the card assignee agent can read every attachment of the card; the office does not scan an attachment for secret values. (modified by 0105)

### PRESERVED

- **PB-1:** An agent with a working folder or a worktree of its own adds from the same folder and gets its copies in the same place as before, except in the data folder of the office (0090/FR-012 as modified).
- **PB-2:** The rules of the file stay for every agent: no path and no link that leaves the folder, only a regular file, no copy over a file (0090/SC-010).
- **PB-3:** The kept attachment stays in the data folder of the office, never in a repository (0090/FR-011).

## Success criteria

- **SC-001:** A folder agent adds a file of its project folder (1 of 1 kept) and gets a copy of an attachment (1 of 1, in the copy folder of the project folder, path in the answer); a path outside the project folder, a link that leaves it, and a named pipe are refused and recorded (3 of 3). With a project folder that holds the data folder of the office, an add of a text file in the data folder, by its path, through a link inside the project folder whose name has an allowed ending, and by a path that names no file there, is refused with the reason of the data folder and recorded (3 of 3), and so is a copy whose copy folder would be in the data folder (1 of 1); the same holds for an agent with such a working folder of its own. An agent whose own worktree is in the data folder, and a temp that works in the worktree of its lead there, still add and copy (4 of 4).
- **SC-002:** While a folder agent runs and its project gets another folder (0097), its next add and its next copy use the folder of its session (2 of 2); after its next start they use the new folder (2 of 2).
- **SC-003:** In a git repository with no copy folder, after one copy `git status` lists 0 new files. With a copy folder that was there before, with or without a `.gitignore`, a copy changes 0 other files in it (2 of 2). A server that stops between any two steps of making the copy folder leaves no copy folder without a complete `.gitignore` (0 of all steps), and an empty folder of the person with the name of the copy folder stays (1 of 1).
- **SC-004:** An agent with neither a working folder nor a project is refused with the reason (1 of 1).

## Edge cases

- Two agents of one project use the same copy folder. Each copy has the id of its attachment in its name. When one agent has already copied an attachment, the same request of the other is refused because the file is there, as today for two requests of one agent.
- The office cannot write the `.gitignore`: the request is refused with the reason, no copy is made, and no copy folder appears.
- Two agents ask for a first copy at the same time: one copy folder appears, complete, and both copies land in it.
- A part of the path is swapped while the office answers, so that it leads into the data folder of the office: the office decides on the file and the folder that it has opened, not on their names, and refuses.
- The project folder does not exist: the request is refused with the reason of today for a working folder that cannot be opened.

## Assumptions

- **A1:** Outside the data folder of the office, the project folder gives the agent nothing new: its CLI runs there and can read it. The data folder is different: the server can read it, but the session of an agent cannot see its private part (0080/FR-002), so the office refuses it here. The board shows an attached file to everyone who can read the card, as for every other agent (0090/A12).
- **A2:** Agents of one project can read each other's copies, as they can read every file of that folder.
- **A3:** The refusal of a second copy says only that a file of that name is there. The file belongs to the agent that asked first, which may still be writing it or may have changed it.
- **A4:** The `.gitignore` also applies in the own worktree of an agent. Copies there no longer count as changes that are not committed (0010/FR-005) and go with a removed worktree. The office keeps the attachment itself.
- **A5 (known limit):** A hard link to a file of the data folder, and a mount of the data folder under another path, are not recognised. A hidden session can make neither, and 0080/A7 (8) and (9) name both as open.

## Out of scope

- A `.gitignore` for a copy folder that exists already.
- A change of any other `.gitignore`, or of git settings.
- Removing old copies.
