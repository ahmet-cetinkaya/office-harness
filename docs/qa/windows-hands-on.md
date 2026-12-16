# Windows hands-on QA report

## Summary

- **Date:** 2026-12-16 (the VM clock is UTC+03:00; all times below use it).
- **Build under test:** `main` at `eb4c29a`. The installer is the NSIS `.exe` (an unsigned Windows installer) from the `release` workflow run 49636907990. SHA-256: `37ad0bfafccc3d88c5a8794f23dd8424eb7b3cace425612cc8ddb3b8ad3055df`. Version in the file name: 0.1.0.
- **Machine:** a Windows 10 Pro virtual machine with 4 logical processors, signed in to a normal user account by automatic sign-in. It is slow: after a restart the sign-in itself took about 4 minutes.
- **Overall status:** the install, first start, office server start, agent, terminal, window close, login start, restart, and data checks all PASS. **0001 SC-004 (60 seconds after login) FAILS on this machine:** the server was ready 110 s and 171 s after the login. The server needs only about 21 to 23 s of that time. The rest is the delay of Windows before it starts a Run-key program (see "Finding 3").
- **Method:** the commands ran over SSH. The window is a real desktop window in the signed-in session. It was driven through the WebView2 debugging port (clicks and keys sent to the page), and read back through screenshots of the whole screen. No person used the keyboard or the mouse.
- **Not touched:** any other virtual machine, any real CLI, any CLI configuration file, any credential file.

## Setup and deviations

| Item | What was done |
| --- | --- |
| Installer | `gh workflow run release --ref main` built the installers on three systems and published nothing. The Windows artifact was downloaded as data, copied to the VM, and run with `/S` (silent). Exit code 0. |
| Install place | `%LOCALAPPDATA%\office-harness` of the user: `office-harness-desktop.exe`, `office-harnessd.exe`, `uninstall.exe`. No administrator rights were needed. |
| Agent CLI | A stub batch file (`stubcli.cmd`) that prints `STUB-CLI ready`, then repeats each line it reads as `STUB-CLI got: <line>`. It was set with the Custom command preset. |
| GPU | The WebView2 runtime of the VM draws a blank white window with the default settings (Finding 1). Every run below set `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-gpu --remote-debugging-port=9222 --remote-allow-origins=*` for the app only. The app then shows the flat office (the 3D office message "draws the 3D office too slowly") and everything else works. |
| Restart runs | In restart run 1 my own launcher stopped every `office-harness*` process before it opened the app, so the login-started server of run 1 was stopped before the data check. The data check of run 1 therefore read the data through a second server start on the same data. Restart run 2 used a launcher that stops nothing, and the data check read the server that the login had started. |
| Left on the VM | The installed app, the login Run key that the app wrote, and the data folder with one stub agent stay in place. The scratch scripts and the installer copy are in a scratch folder under `C:\Users\Public` (created for this run). The temporary scheduled tasks were removed. |

## Results

| Step | Result | Evidence |
| --- | --- | --- |
| Download the artifact | PASS | Run 49636907990 passed on all three systems at `eb4c29a`. The Windows artifact holds one file, `office-harness_0.1.0_x64-setup.exe` (7.2 MB). The SHA-256 on the VM equals the SHA-256 on the host. |
| Install | PASS | `office-harness_0.1.0_x64-setup.exe /S` exit code 0. Three files in `%LOCALAPPDATA%\office-harness`. |
| First start | PASS, with Finding 1 | The window opens. The page shows "The office server is not running" with a "Start server" button. |
| Start the office server | PASS, with Finding 2 | The button starts `office-harnessd.exe`. The process started at 23:53:54.17 and `server.json` was written at 23:54:25.10: 30.9 s on the first start with an empty data folder. The data folder holds `office.db`, `token`, `server.json`, `server.log`, `secret-office-id`. |
| Create an office | PASS | The office exists from that start: the status bar shows the host name, "Server running", and "0 agents". |
| Add an agent with a stub CLI | PASS | "New agent", Custom preset, name `Stub`, command `C:\Users\Public\<scratch>\stubcli.cmd`, working folder `C:\Users\Public\<scratch>`. The agent appears as `Stub`, stopped. "Start agent" on the Details tab starts it. The status becomes "working", then "waiting for input", and "Needs you" shows it. |
| Open the terminal and type | PASS | The terminal shows `STUB-CLI ready`. Keys sent to the terminal reach the agent: `hello-from-qa` returns as `STUB-CLI got: hello-from-qa`. |
| Close the window, the server keeps the agent | PASS | A `WM_CLOSE` message to the window (the same as the close button): `office-harness-desktop.exe` exits. `office-harnessd.exe` (process 5036) stays, and the stub batch file (`cmd.exe`, process 412, child of 5036) stays. |
| Start at login | PASS | The app registered the login item on its first start, with no click: `office-harnessd.exe status` prints `registered`, and the user's Run key holds `...\office-harness\data\bin\0.1.0\office-harnessd.exe`. The banner "Server at login" does not show, because the server is already registered. |
| Restart, login, server up within 60 s | **FAIL** (60 s limit), PASS (the server starts by itself) | See the table "Restart timing". |
| All data present after the restart | PASS | See "Data after the restart". |

## Restart timing

The restart was `shutdown /r /f /t 5` over SSH. Times come from the Security log (event 4624, interactive logon), process start times, and the write time of `server.json` (the server writes it when it is ready to answer).

| Time point | Run 1 | Run 2 |
| --- | --- | --- |
| Machine start (boot) | 00:03:21 | 00:23:49 |
| Login of the user (automatic sign-in) | 00:07:31.4 | 00:27:36.9 |
| Desktop shell (`explorer.exe`) starts | 00:07:50.8 | 00:28:00.1 |
| `office-harnessd.exe` starts (Run key) | 00:09:00.97 | 00:30:05.17 |
| `server.json` written (ready) | 00:09:21.43 | 00:30:28.30 |
| **Login to server process** | 89.6 s | 148.3 s |
| Server process to ready | 20.5 s | 23.1 s |
| **Login to ready** | **110.0 s** | **171.4 s** |

The limit of 0001 SC-004 is 60 seconds. It is missed in both runs, and the delay comes before the server process exists. In run 2 the other programs that start at login started at the same late time as the server (00:30:05), within about 20 s of it. A single warm start of the server on the same data (from the app button, run 1 data check) was ready after 7.1 s.

## Data after the restart

Before the restart the office held one agent, `Stub`, with the output `STUB-CLI ready` and `STUB-CLI got: hello-from-qa` (and one empty `got:` line). After each restart:

- The status bar shows "Server running", "1 agent".
- The agent `Stub` is listed as `interrupted` (a running agent becomes `interrupted` when the server starts again; the existing test `running_agents_become_interrupted_at_start_and_none_starts_by_itself` states this).
- The terminal shows "The agent is stopped. The terminal shows the output of its last session." with the same four lines of output.
- In run 2 this was read from the server that the login had started (process 3900, started 00:30:05), without any change to it.

## Findings

I did not fix any of these.

1. **Blank white window with the default WebView2 settings in a VM.** On this VM the window opens, and stays completely white for at least 75 s. The accessibility tree holds one empty pane. With `--disable-gpu` the page loads in about 40 s. Cause is likely the virtual video adapter, not the app, and no other WebView2 program was tried. The app gives no message in this case. Whether a real Windows machine is affected is not known.
2. **The "did not answer in time" message shows while the server is still starting.** On the first start (empty data folder) the page showed "The server did not start. The server started but did not answer in time." about 30 s after the click. The server then became ready at 30.9 s, and the page showed "Server running" a few seconds later without another click. The wait limit that the page uses is not stated in the page. On a slow machine the message is wrong for a first start that works.
3. **Login start does not meet 60 s on Windows when the system is busy after login.** The server is registered as a Run-key program. Windows starts those programs late after login (89.6 s and 148.3 s after the login here, together with the other startup programs of the machine). The server itself needs 21 to 23 s. A logon scheduled task is not delayed by Windows in this way; the product may choose to register one on Windows. This is a design decision for the owner, not a fix made here. The cost of the VM (a slow sign-in, a busy first minutes) adds to the delay, so the numbers are an upper bound for a real machine.

## What this run does not prove

- It used a stub CLI, not `claude`, `codex`, `gemini`, or `opencode` (0001 SC-002 is unchanged).
- It ran in a VM, with the GPU off for the app.
- The measure of the 60 seconds starts at the login event, not at the start of the machine.
- macOS has no hands-on run.
- A toast on Windows, a screen reader, and a person-timed row were not run.
