---
status: approved
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-27
shape: small
capability: needs-you-queue
---

# 0111: Faults of the Linux desktop app in daily use

## Intent

A run of the app on a Linux desktop showed three faults. A click on a system notification opens the agent, but the window stays behind the others, and the question of the agent leaves Needs you although nobody has seen it. Attach opens a file dialog that is not the one of the desktop. And a language that the person chose but did not save is lost without a word. This change repairs them.

## Terms

| Term | Meaning |
|---|---|
| Notification click | A click on the body of a system notification that names an agent. |
| Portal | The service of a Linux desktop that shows its own file dialog for an app (XDG Desktop Portal). |

## Requirements

### ADDED

- **FR-001:** WHERE the app runs on Linux, WHEN the person clicks on a system notification that names an existing agent, THE SYSTEM SHALL open that agent and bring the window of the app to the front, also from the minimized state, with the permission that the desktop gives for this click. IF the desktop gives none or refuses it, THEN THE SYSTEM SHALL still open the agent and ask for the attention of the person as the desktop offers it.
- **FR-002:** WHERE the app runs on Linux with a portal that offers a file dialog, WHEN the person activates Attach, THE SYSTEM SHALL show the file dialog of the portal. IF no such portal answers within 2 seconds at the start of the app, THEN THE SYSTEM SHALL show the file dialog that it shows today. The programs that the app starts SHALL NOT take over this choice.
- **FR-003:** WHILE the chosen agent language is not the saved one, THE SYSTEM SHALL say beside Save that the choice is not saved.

### MODIFIED

- **0008/FR-004:** The first condition, "WHEN the user opens an agent (0031/FR-004) by any route", gets an exception: WHEN a notification click opens the agent WHILE the window of the app has no focus, THE SYSTEM SHALL count this as an open only once the window has the focus and still shows that agent; until then the item stays. This holds on every system, because the item is about what the person has seen. The rest of the entry stays.
- **0003/FR-009:** gets the same exception: the notifications of the agent show as read once the window has the focus and still shows that agent, not at the click.
- **0022/PB-2:** except for a notification click, as 0008/FR-004 and 0003/FR-009 say.

### PRESERVED

- **PB-1:** An agent that the person opens in a window with the focus leaves Needs you at once (0008/FR-004).
- **PB-2:** Which events notify stays as it is (0003/FR-006). Outside a notification click, a notification is read as before (0003/FR-009).
- **PB-3:** Attach takes the same files with the same rules (0090/FR-010).
- **PB-4:** The agent language changes only at Save (0099/FR-003).
- **PB-5:** On Windows and macOS the way in which notifications are sent, what a click does with the window, and the file dialogs stay as they are. Only the item in Needs you follows the changed 0008/FR-004.

## User experience

- FR-003: the text "Not saved yet." stands before Save while the choice differs, and screen readers read it when it comes.

## Success criteria

- **SC-001:** On a KDE Plasma desktop with Wayland, a notification click brings the window in front of another window that has the focus, and opens the right agent (5 of 5), and from the minimized state (1 of 1).
- **SC-002:** With a desktop that refuses the front, the agent is open, and its item stays in Needs you until the window gets the focus (1 of 1).
- **SC-003:** Attach opens the dialog of the desktop on KDE Plasma (1 of 1) and on the supported Ubuntu versions (1 of 1 each), and the dialog of today on a system without a portal (1 of 1). A chosen file is attached in each case. An editor that the app starts has the same portal setting as when the person starts it (1 of 1).
- **SC-004:** The text of FR-003 shows after each choice that differs from the saved one, and goes at Save and at a return to the saved choice (3 of 3).

## Edge cases

- Another agent is opened before the window gets the focus: the item of the first agent stays.
- The agent of the notification was deleted: nothing opens, as today.
- The notification service restarts while a notification shows: a click on it does nothing, and the item stays.
- The app gets the setting for the file dialog from the person: it stays as the person set it.
- Two notifications show, and the person clicks on the older one: its agent opens.

## Assumptions

- **A1:** On GNOME the permission of a click goes only to the program that sent the notification. So on Linux the app sends its notifications itself.
- **A2:** GNOME was not in the hands-on run. SC-001 is checked there when a desktop with GNOME is at hand; the report says so when it was not.

- **A3:** Nobody has tried whether a click brings the window to the front on Windows and macOS. When it does not, the item now stays until the person comes to the window.

## Out of scope

- Files that the person drops on the window on Linux (0090/FR-010 says what happens).
- Settings other than the agent language.
