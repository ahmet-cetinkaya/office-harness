---
status: approved
shape: small
capability: agent-form
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-24
---

# 0108: A hint for an agent that runs a plain shell

## Intent

An agent can run any program, so also a plain shell. The office types each directive into the terminal, and a shell runs it as a command, also when the sender meant it as a sentence. The guide of the supported programs says so, but the person who fills in the form does not see it. This change shows it at the Command field.

## Terms

| Term | Meaning |
|---|---|
| Plain shell | A command whose program is `sh`, `bash`, `zsh`, `fish`, `dash`, `ash`, `ksh`, `csh`, `tcsh`, `nu`, `pwsh`, `powershell`, or `cmd`, compared without its folder, its letter case, and the ending `.exe`, and whose arguments, if any, all start with `-`. With any other argument the shell runs that script or command and does not read what the office types. |

## Requirements

### ADDED

- **FR-001:** WHILE the command of a form is a plain shell, THE SYSTEM SHALL show after the hint of the Command field: "This program is a shell. It runs each message from the office as a command, even a plain sentence." It SHALL show this in every form that has the Command field (0103/FR-001), and a screen reader SHALL read it with the field.

### PRESERVED

- **PB-1:** The hint refuses nothing: an agent with a plain shell is created, saved, and started as before.
- **PB-2:** For every other command, and for each preset with a program, the hint of the Command field is as before (0047/FR-002).

## Success criteria

- **SC-001:** The hint shows for `bash`, `/bin/zsh -l`, `PowerShell.exe -NoLogo`, and `fish` (4 of 4), and does not show for `claude`, `my-cli`, `bash run-agent.sh`, `bash -c claude`, and an empty command (0 of 5).
- **SC-002:** In the new agent form the hint appears when the person types `bash`, is part of the description of the field, and leaves when the person types `my-cli`; the agent with `bash` is created with the command `bash` (1 of 1).

## Edge cases

- A shell under another name, or a program that itself reads commands, such as `python`: no hint. The office knows only the names above.
- `cmd` with an option that starts with `/`, such as `cmd /K`: no hint, although it reads the terminal.
- A shell whose path holds a space: no hint, because the form reads the first word as the program (0047/FR-006).

## Out of scope

- A refusal, a question, or another way to deliver a directive to a shell.
- The same hint in the list of agents or before a directive is sent.
