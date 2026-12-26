# QA report: 0111

Checked on 2026-12-27 with the real app. KDE Plasma ran with Wayland on a private screen, with mouse clicks and keys as input. The Ubuntu runs were closed boxes with no network, an X11 screen, and the programs of this change in the AppImage.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | KDE Plasma, Wayland: an agent rings, another window has the focus, a click on the notification. | 5 of 5: the window is in front with the focus, and the right agent is open. The item stayed until the click and left with the focus. |
| SC-001 | The same with the minimized window. | 1 of 1. |
| SC-002 | KDE Plasma with a notification service that gives no permission for the click. | 1 of 1: the window stays behind, its entry in the task bar asks for attention, the agent is open, and its item stays. The item leaves when the person comes to the window. |
| SC-003 | KDE Plasma: Attach, then a path in the dialog. | The dialog of KDE, and the file is attached. |
| SC-003 | Ubuntu 24.04 and 26.04 with the GTK portal, the same steps. | On both the dialog belongs to the portal, and the file is attached. |
| SC-003 | KDE Plasma, Ubuntu 24.04, and Ubuntu 26.04, each without a portal. | On all three the dialog of before opens, and the file is attached. |
| SC-003 | An editor started from the app. | It has no portal setting, as when the person starts it. |
| SC-004 | A choice that differs, a return to the saved one, and Save (test in `agent-language`). | The text shows and goes 3 of 3 times. |

With and without the portal setting the app shows the same colors.

## Not tried

- GNOME: neither the click on a notification nor its own file dialog. The Ubuntu boxes have no GNOME session.
- A click on a notification on Windows and macOS (A3).
