---
status: approved
shape: full
capability: needs-you-queue
supersedes:
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-24
---

# 0107: One screen for every question, with a document that explains it

## Intent

The person runs many agents in many projects. A question from an agent arrives as one short line, so the person opens a terminal or looks for a file before the answer is possible. This change makes Needs you the one screen for this work. It shows the questions, the requests for approval, and the reports of all agents of all projects. Each report for the person and each request for a confirmed action can carry one document, in Markdown or HTML, that explains it. The person reads the preview and answers in the same place.

## Terms

| Term | Meaning |
|---|---|
| Needs you, item, latest event, wait time, jump shortcut | As defined in 0008. |
| Report, report for the person, kind, visible form | As defined in 0015. |
| Answer action, answer field, answer waits, shown item state | As defined in 0055. |
| Confirmed action, confirmation item | As defined in 0074. Each request makes one item. |
| Folder now | As defined in 0105: the folder that the agent works in now. |
| Isolated frame | As defined in 0039: an area that shows rendered content and has no rights. |
| Document | One Markdown or HTML file that an agent names in a report for the person or in a request for a confirmed action. |
| Kept copy | The copy of the document that the office makes when it accepts the request. The person sees the kept copy, never the file of the agent. |
| Question | The text that says what the agent wants: the text of the report, or, for a confirmation item, the sentence that the office writes (0074/FR-005). For every other item, the latest event as the office saw it. |
| Office-made item | An item that holds no report and is no confirmation item, for example a question on the screen, a bell, an exit, a failure, a hold, or a kept leftover. |
| Choice | A short answer that an agent offers with a report for the person. |
| Shown item | The item whose detail the window shows. To show an item does not open its agent (0031/FR-004). |
| Detail | The full content of the shown item: its question, its actions, and the preview of its document. |
| Middle region, agent region, selected agent | As defined in 0031. |
| Queue order | The one order of all items of 0008/FR-003, with no regard to projects and filters. |
| Project group | The items of the agents of one project. An agent with no project is in the group "No project". A confirmation item is in the group of the agent that asks. |
| View kind | Decisions, Reports, or Problems. The table under FR-008 gives each item exactly one. |

## User stories

### US1: Read the document and answer (Priority: P1)

Why this priority: this is the wish itself. With one agent and one report it already has value.

Independent test: an agent sends a question with an HTML file. The person reads the file in Needs you and answers there.

1. **S1** Given a running agent with a Markdown file in its folder, When it sends a `question` report for the person that names the file, Then the item shows the question first and the rendered document below the actions.
2. **S2** Given that item, When the person sends an answer, Then the agent gets the answer as today, and the item and its kept copy are gone.
3. **S3** Given that item, When the agent changes or deletes its file, Then the preview stays the same and names the time of the copy.
4. **S4** Given an HTML document with a script, a remote picture, and a form, When the person reads it and activates everything in it, Then no script runs, nothing loads from the network, and nothing is sent.
5. **S5** Given an agent that names a file outside its folder, When it sends the report, Then the office refuses the whole report with the reason, and no item appears.
6. **S6** Given a shown document, When the person chooses "Full screen", reads, and chooses "Close", Then the document covered the whole app window in between, and the detail shows again. When the person did not scroll in between, the document is at the place from before.

### US2: Decide a request with its document (Priority: P2)

Why this priority: a wrong approval costs more than a late answer, but these requests are fewer than reports.

Independent test: a CEO asks to archive an agent and names a document. The person reads it and accepts.

1. **S1** Given a CEO that asks to archive an agent and names a document, When the person shows the item, Then the action and its targets show first, in the words of the office, then Accept and Decline, then the document.
2. **S2** Given a document that describes another action than the item, When the person accepts, Then exactly the action that the office shows runs.
3. **S3** Given an item that the person reads, When the agent sends a newer request for the same action and target, Then a decision on the old item is refused with "the item changed".

### US3: One screen for all projects (Priority: P2)

Why this priority: it saves the search over projects, and it also helps items that have no document.

Independent test: agents of three projects wait. The person works through all of them in Needs you with the keyboard.

1. **S1** Given items of agents in three projects, When the person opens Needs you, Then the items show in one group per project, each with its number of items.
2. **S2** Given those items, When the person picks one project and the view kind Decisions, Then only the decisions of that project show, and the number of all items next to Needs you stays.
3. **S3** Given a shown item, When the person answers it, Then the next item shows and has keyboard focus.
4. **S4** Given a window less than 960 CSS px wide, When the person shows an item, Then the detail takes the place of the list, and "Back to the list" leads back to the item in the list.
5. **S5** Given an agent whose screen shows a question, When the person shows its item, Then the detail says what the office saw, offers "Open terminal", and shows no document area.
6. **S6** Given a wide window with a shown item, When the person chooses "Open terminal", Then the terminal of the agent shows where the detail was, and the list stays.
7. **S7** Given an item that holds a report, When the person chooses "Open terminal" in its detail, looks at another tab of the agent, and returns to the terminal, Then the item stays in the list, and the notifications of the agent are read.

### US4: Answer with a choice (Priority: P3)

Why this priority: it only saves typing. The free text answers every question.

Independent test: an agent sends a question with two choices. The person picks one, adds two words, and sends.

1. **S1** Given a report with the choices "Keep" and "Remove", When the person picks "Keep", Then the answer field holds "Keep" and nothing is sent.
2. **S2** Given that field, When the person adds text and chooses Send, Then the agent gets the choice and the added text as one answer.

## Requirements

### ADDED

- **FR-001** (US1, US2): WHERE a report for the person or a request for a confirmed action names a document, THE SYSTEM SHALL read the named file once, at the moment of the request, keep the copy with the item that the request makes, and tell the agent the file name and the time of the copy; a later change of the file SHALL change nothing in the kept copy. A request names one file by its path, with a name that ends in `.md` or `.html` in any case of letters. This is the only way to hand over a document.
- **FR-002** (US1, US2): IF a request with a document meets a row of the table "Refusals", THEN THE SYSTEM SHALL refuse the whole request, keep nothing of it (when only the item could not be stored, its notification can stay; it names the kind of the report and holds no text and no document), leave an earlier item of the agent and its kept copy as they are, tell the agent the rule that it broke, record the refusal, and count it toward no rate limit and no automatic hold. THE SYSTEM SHALL check the receiver, the ending of the name, and the choices before it reads the file, SHALL read no more than 1 MiB and one byte of it, and SHALL read no document of an agent that has had 10 documents refused in the last 60 seconds after the office began to take the file (a refusal for the receiver, the ending, or the choices does not count here), and refuse such a request with that reason. IF a hold, a rate limit, or the role of the agent refuses the request, THEN THE SYSTEM SHALL answer with that reason as today and read no file.

  Refusals:

  | Rule | The request is refused when |
  |---|---|
  | Receiver | the report goes to a parent agent, or it is a `done` report of a temp, which ends the temp and its item (0020/FR-005) |
  | One file | it names more than one document, a name with another ending, a text in place of a file, or an attachment of a card |
  | Place | the file does not exist, resolves outside the agent's folder now, or is no regular file, or the agent has no folder now. The first two give the same reason, so that the answer does not tell whether a file outside the folder exists |
  | Data folder | the file resolves inside the data folder of the office, except in the worktree there that holds the agent's folder now. The reason is one fixed text that does not tell whether the file exists |
  | Content | the file is empty, is larger than 1 MiB (1,048,576 bytes), also after the replacement of secret values (FR-004), is not valid UTF-8, or is a binary file (0016) |
  | Office total | the kept copies of the office would be larger than 100 MB (100,000,000 bytes) together, without the copy that this request replaces |
  | Storage | the office cannot read the file to its end or cannot keep the copy whole |

- **FR-003** (US1, US2): THE SYSTEM SHALL keep each kept copy in the private folder of the office (0080/FR-001), readable only by the OS user who owns the office, never in a repository or in a folder of an agent; SHALL offer it to the windows of the person only and through no request of an agent; SHALL keep it while the app is closed and over a restart of the background server; and WHEN its item leaves Needs you by any route, or a newer report for the person replaces its report, with or without a document, SHALL remove it within 2 seconds. WHEN the background server starts, THE SYSTEM SHALL remove each kept copy that has no item.
- **FR-004** (US1, US2, US4): BEFORE the office keeps a document or a choice, THE SYSTEM SHALL replace each exact occurrence of a stored secret value in the content, in the file name, and in the choices by `[secret NAME]` (0026/FR-012), and SHALL do the same again each time before it shows them; SHALL try to open a locked store before the first replacement (0096/FR-001); WHEN the person saves, replaces, or deletes a secret or resets the store, SHALL replace the values in every kept copy, file name, and choice in the step of 0096/FR-002, one document after the other and before the briefing texts; IF a kept copy is no UTF-8 text in this step, THEN SHALL remove that copy, record this in the log without its content, keep its item, which then says that the document is missing, and go on; IF something other than a file stands in the place of a kept copy, THEN SHALL treat the copy as missing and go on; IF a kept copy cannot be read, written, or removed, THEN SHALL refuse the change of the secret and leave the briefing texts as they are, while the documents before it keep the placeholder, and a second try SHALL replace the rest; and SHALL show each control character and each bidirectional format character of the file name and of a choice in visible form.
- **FR-005** (US1, US2): THE SYSTEM SHALL show the kept copy only in an isolated frame, rendered as the files view renders the same content (0039/FR-006): no script runs, nothing loads from the network or from the disk, and no link, form, or self-refresh in it navigates, opens, or sends anything; raw HTML inside Markdown SHALL show only there. THE SYSTEM SHALL draw around the frame a visible border and above it a label with the name of the agent as the author, the file name, the time of the copy, and the words "Buttons and links in this document do nothing", all outside the frame, so that the document can neither change nor cover them, the question, or an action. The document SHALL scroll inside its own area, which is at least 320 CSS px high; the detail as a whole scrolls when the window is lower.
- **FR-006** (US1, US2, US3): WHEN the person shows an item, THE SYSTEM SHALL show its detail in this order: the agent and its project, the question in full, the choices, the actions of the item (Answer, Accept and Decline, "Open terminal", and Dismiss, as each item offers them today; "Open terminal" is the open action of 0031/FR-004), and last the document. THE SYSTEM SHALL let the person use the question and the actions while the document loads, when it cannot be shown, and when its kept copy is missing, with a text that says which of these holds. THE SYSTEM SHALL prepare the drawing of a document without a stop of the window, and IF that takes more than 3 seconds, THEN SHALL end it and say that the document cannot be shown. IF the last drawing of a document began and did not end, also before a restart of the app, THEN THE SYSTEM SHALL draw it again only when the person chooses "Show the document". WHILE an item has no document, THE SYSTEM SHALL show no document area.
- **FR-007** (US4): THE SYSTEM SHALL let a report for the person name at most 4 choices, each with 1 to 80 characters, not blank, and different from the others. IF a report breaks one of these rules, goes to a parent agent, or a request for a confirmed action names choices, THEN THE SYSTEM SHALL refuse it as FR-002 says. WHILE the item offers the Answer action, WHEN the person picks a choice, THE SYSTEM SHALL open the answer field and put the choice into it: in place of the content when the field is empty or holds only a choice of this or of an earlier report of the agent, and otherwise after the content, with a space between. THE SYSTEM SHALL send nothing before the person chooses Send. The limits of a choice hold for the choice as the agent wrote it; after a replacement of secret values it may be longer, and two choices may read the same. WHILE the item offers no Answer action, THE SYSTEM SHALL show the choices as plain text.
- **FR-008** (US3): THE SYSTEM SHALL show in the Needs you view the items of all agents of all projects, whatever project the window has chosen elsewhere, in one group per project, in the order of the project names with "No project" last, each group with its name and its number of shown items as text, and inside a group in the queue order. THE SYSTEM SHALL offer a filter for the project and a filter for the view kind, each with "All" as the first and default choice and each choice with the number of items that it would show with the other filter as it is; SHALL show only the items that meet both; and SHALL keep the filters for each window until the app closes. IF items exist and none meets the filters, THEN THE SYSTEM SHALL say how many items the filters hide and offer one action that clears them.

  The first row that holds decides the view kind:

  | View kind | Item |
  |---|---|
  | Problems | The latest event is a failure, an exit, a turn that ended with an error, an automatic hold, a resume hold, or a kept leftover. |
  | Decisions | It is a confirmation item, its latest event is `asks permission`, or it holds a report of the kind `question` or `blocked`. |
  | Reports | Every other item: a report of the kind `done` or `info`, a finished turn, a quiet agent, or a bell. |

- **FR-009** (US3): WHILE the Needs you view shows, THE SYSTEM SHALL show the list of items in the middle region and the detail of one shown item in the place of the agent region; WHEN the person opens an agent by any route, SHALL show the agent region again in that place, with the list still in the middle region; WHEN the person shows an item, also the one that was shown before, SHALL show its detail there again and leave keyboard focus on the item in the list, or, while one region shows, put it on the heading of the detail; and WHEN the person leaves the view, SHALL show the agent region as it was, which is no open of the agent. WHILE one region shows at a time (0033/FR-004), THE SYSTEM SHALL show the list or the detail, with the action "Back to the list" and the key Escape, which move keyboard focus to the item in the list. THE SYSTEM SHALL show the first item when the view opens, without a move of keyboard focus, IF the window has room for both and shows no item; IF an item arrives while the person uses the agent in the agent region, THEN SHALL keep that agent there and add the item only to the list; SHALL show for each item in the list the name of the agent, its view kind, its latest event, its wait time, its answer state, and whether it has a document, all as text; and SHALL let the person reach each item, the filters, each action, and the document with the keyboard alone, with no place that holds the focus.
- **FR-010** (US3): WHEN the office accepts an answer, a decision, or a dismiss of the shown item, THE SYSTEM SHALL say the outcome once as text, show the next item of the list, and put keyboard focus on its Answer action or, when it offers none, on its heading, and never on Accept or Decline; IF the person shows another item or opens an agent before the office answers, THEN SHALL only say the outcome and leave the shown content and keyboard focus as they are. THE SYSTEM SHALL let Accept, Decline, and Dismiss of a detail act only after that detail has been in view for 500 ms; they stay focusable, and an activation that began before that SHALL do nothing. The next item is the first one below that has no waiting answer, or else the first such item of the list. IF there is none, THEN THE SYSTEM SHALL put the focus on the heading of the view and say in the place of the detail that the person can choose an item, or that no agent needs the person.
- **FR-011** (US1, US2): IF the report or the request of the shown item was replaced, or the item left Needs you, before the person answers or decides, THEN THE SYSTEM SHALL refuse the answer, the acceptance, or the decline of the person with "the item changed", or with "the item is gone" when no newer item took its place, keep the text in the answer field, and change nothing; the office SHALL decide this itself, also for a window that has not yet heard of the change. WHEN a window hears of such a change, THE SYSTEM SHALL keep the question and the document that it shows, say that the item changed or is gone, and offer one action that shows the current item or the list.
- **FR-012** (US1, US2): THE SYSTEM SHALL add to the action record entry of each accepted report and each accepted request the file name, the size, and a fingerprint of the kept copy, and the choices, and to the entry of the person's answer or decision the fingerprint of the copy that the person saw, which is the same one unless a change of a secret rewrote the copy in between, or, IF the window did not load the copy whole, THEN that the copy was missing or not opened, SHALL write its part of an entry apart from the text of the agent, so that the text cannot imitate it, and SHALL NOT put the content of a document into the action record, a notification, a log, or the terminal of an agent.
- **FR-013** (US1, US2, US4): THE SYSTEM SHALL name the document and the choices, with the limits of FR-002 and FR-007, in the line of the briefing that tells how to send a report (0068/FR-001) and in the parts of the default role texts that speak of a report to the person or of a confirmed action (0073/FR-001, 0079/FR-003), inside the length limits that these texts have today. A custom text of the person SHALL stay as it is.
- **FR-014** (US1, US2): WHILE the detail has a document area, THE SYSTEM SHALL offer the action "Full screen" in the label of the document, with its shortcut (Ctrl+Shift+F, or Cmd+Shift+F on macOS) in its hover text. WHEN the person uses it, THE SYSTEM SHALL show the document area over the whole app window: the label of FR-005 as a bar with the action "Close", and below it the document in the same frame, with the same protections, and with no second read or drawing; Markdown in lines of a readable width, HTML in the full width. WHILE it shows, THE SYSTEM SHALL show no question, choice, or action of the item and let the keyboard reach only the bar and the document; the rules of FR-006 for a drawing hold there too. WHEN the person chooses "Close" or presses Escape while the focus is in the bar, THE SYSTEM SHALL show the detail as it was; the bar SHALL name that key. The links, buttons, and fields of a document SHALL take no keyboard stop, so that Tab leads from the document to the bar. WHILE a terminal has the focus, or an app shortcut of the person has the same keys, the shortcut SHALL do nothing here. WHEN it opens or closes, THE SYSTEM SHALL put keyboard focus on that action and leave the scroll distance of the document as it is: the line at the top can be another one, because the text wraps in another way, and a close without a scroll in between goes back to the line from before. IF the item changes or leaves while it shows, THEN THE SYSTEM SHALL close it and give the notice of FR-011.

### MODIFIED

Each entry is the complete text of today with only the clauses of 0107 added.

Rate limits: a request refused for its document or its choices counts for none.

- **0007/FR-007** (US3): IF an agent's agent-made action would exceed one of the rate limits in the table under Assumption A3, with the row added by 0015, the row added by 0026, the row added by 0030, the row added by 0035, and the row added by 0074, THEN THE SYSTEM SHALL refuse the action with a reason that names the limit and its value, counting each kept board change by an agent, each kept comment, each kept attachment, and each copy of an attachment that an agent gets from a card (0090), each kept schedule change by an agent, each kept definition change of an agent by an agent (0037), and each kept structure change by an agent, each kept change of CLI settings by an agent, and each request for a confirmed action (0074) as one action, except one that 0107/FR-002 refuses, and a read of the board, of a card, of schedules, or of the structure as none.

The item in the list and in the detail.

- **0008/FR-002** (US1): THE SYSTEM SHALL show each item with the agent's name, project, latest event as the office saw it (for an exact session `finished its turn`, `its turn ended with an error`, or `asks permission`; for any other session `asks permission` while a screen ask is open (0093/FR-001); otherwise quiet for the quiet period, bell, exit with its exit code, put on hold by the office with the limit it hit, or a report with its kind), and wait time, as text, and, while the item holds a report, the report's kind and its text in visible form, which the list may shorten and the detail (0107/FR-006) shows whole, with the choices and the document of the report (0107/FR-005, 0107/FR-007).

The queue order stays; the view shows it inside each project group.

- **0008/FR-003** (US1): THE SYSTEM SHALL keep one order of all items, which the jump shortcut, "Next that needs you", "Next waiting", and the short Needs you list use, and which the Needs you view uses inside each project group (0107/FR-008): in groups by their latest event, `failed` first, then `waiting for input`, bell, automatic hold (the resume hold of 0013 included), report, permission ask (`permission_asked`, 0024), and kept leftover (`leftover_kept`, 0017), then `exited`, and inside each group by wait time, longest first, and items with the same wait time by agent name.

What a report for the person may name.

- **0015/FR-001** (US1, US2, US3): WHEN a running agent sends a report with a kind of `done`, `question`, `blocked`, or `info` and a text of 1 to 1,000 characters that is not blank, and each document and each choice that it names keeps the rules of 0107/FR-002 and 0107/FR-007, THE SYSTEM SHALL accept it; otherwise THE SYSTEM SHALL refuse it, tell the sender the reason, and record the refusal.

The person reads a report in its lines.

- **0015/FR-003** (US3): WHEN the system accepts a report, THE SYSTEM SHALL replace each control character (C0, DEL, C1, including line breaks), escape code, and bidirectional format character in the text with its visible form, and SHALL use only the visible form in the parent's terminal, in Needs you, and in the action record; only in Needs you, a line break SHALL stay a line break: the list shows it as a space, and the detail (0107/FR-006) shows the lines as one block, marked as the text of the agent, so that no line can look like another item or like words of the office. (modified by 0107)

The places where a stored secret value is replaced.

- **0026/FR-012** (US5): BEFORE the office stores or sends agent-supplied text, THE SYSTEM SHALL replace each exact occurrence of any stored secret value, also an occurrence that is split across two chunks of terminal output, by the placeholder `[secret NAME]`. This covers every place below, and no place is left to a caller's judgment:
  - (a) stored recent output of a session and the replay shown when the person attaches;
  - (b) action record texts, including the entries of the 0017 sweep and the entries of directives, reports, refusals, and reads;
  - (c) the stored display text of every process identity and every helper identity (0017), where the hash of the whole command line is computed from the original command line before the replacement, so that the sweep still matches the process;
  - (d) notification texts, Needs you items, and reports (0015), including the report line typed into a parent's terminal;
  - (e) the stored task text of an agent (0011);
  - (f) a directive (0012): its entry in a target's queue, the text typed into the target's terminal, and its record entries;
  - (g) the name, objective, and startup prompt that an agent gives to a new agent or a temp (0002, 0020), as stored and as typed, and the finished temp records (0020);
  - (h) events and answers that the office sends to a client and that carry text from (a) to (g) or (i);
  - (i) the title and the body of a card, a comment, and the name of an attachment that an agent sends (0030, 0090), and the old and new values of the activity entries made from them;
  - (j) the content and the file name of a document of a Needs you item, and the choices of a report, before the office keeps them and again each time before it shows them (0107/FR-004).

  It does not cover the live stream to an attached terminal (A3), text that the person typed in the desktop app other than a briefing text (0096/FR-001, 0096/FR-002), the content of an attachment file (0090/FR-012), or text other than a briefing text that the office stored before the secret was saved (A13).

Who gets the room of the agent region.

- **0033/FR-004** (US2): WHILE the window is 1300 CSS px wide or more, THE SYSTEM SHALL show the three regions, where the detail of the Needs you view takes the place of the agent region as 0107/FR-009 says, here and at every smaller width; WHILE it is 960 to 1299 CSS px wide, SHALL show the navigation region as icons, each with its accessible name, its label on focus and on hover, and its count as text, and with no short Needs you list (0031/FR-002) and no Floors list (0032/FR-004), which stay reachable from the Needs you view and the Office view; and WHILE it is less than 960 CSS px wide, SHALL show one region at a time, the middle region by default, the agent region in full when the user opens an agent, or the detail in full when the user shows an item of the Needs you view, each with a Back action and the focus shortcut that return to the middle region, and the navigation region as a drawer that opens and closes from the keyboard.

An open does not lose a document or a question that waits for an answer.

- **0008/FR-004** (US1, US3): WHEN the user opens an agent (0031/FR-004) by any route, switches the agent region of the selected agent to its Terminal tab, or dismisses the agent's item, or an answer to that agent is submitted (0055/FR-005) and the item holds no report for the person that the office accepted after that answer, THE SYSTEM SHALL remove that agent's item from Needs you, but for the exceptions that follow; selecting an agent without opening it (0031/FR-004) SHALL leave its item, and so SHALL an answer that waits (0055/FR-005), and so, for an item that holds a report, SHALL "Open terminal" in its detail (0107/FR-009), a switch of the selected agent to its Terminal tab, and the restore of the last view after a start of the app, each of which marks the notifications of the agent read as an open does; none of these SHALL remove a confirmation item of 0074, which stays until the person accepts or declines it or it turns stale (0074/FR-005). An item that holds a report of the kind `question` SHALL stay after an open by any route and after a read of its notification, and SHALL leave only WHEN the person dismisses it, an answer to that agent is submitted as above, the person sends that agent a message in its terminal, the agent sends a newer report, or the agent is stopped, archived, or deleted; after its program ends by itself, with or without a failure, and after a restart of the server, it SHALL stay. A message is a line with text that the person typed or pasted and sends with Enter, also one that starts with a path such as `/home/me`; what the person types at a question or a menu on the agent's screen, a command of the agent's program, which starts with `/`, and an Enter after keys that show no text, such as an arrow key, or on a line that a word erase emptied, are none. While an answer from the item waits or was not delivered, a message SHALL leave the item. WHEN a notification click (0111, Terms) opens the agent WHILE the window of the app has no focus, THE SYSTEM SHALL count this as an open only once the window has the focus and still shows that agent; until then the item stays. This holds on every system, because the item is about what the person has seen. (modified by 0031, 0055, 0074, 0111, 0107)

The jump passes a question that stays.

- **0008/FR-007** (US2): WHEN the user presses the jump shortcut and Needs you has items, THE SYSTEM SHALL open the terminal of the agent at the top of Needs you with keyboard focus. The next presses SHALL pass an item that the jump opened and that stays because it holds a question (0008/FR-004), until each other item had its turn; then the jump SHALL start again at the top. (modified by 0107)
- **0008/SC-002:** With 5 items, 5 presses of the jump shortcut open the 5 agents' terminals in the order of FR-003, and Needs you then holds only the items that hold a question. (modified by 0107)

A request for a confirmed action may name a document.

- **0074/FR-005** (US3): WHEN a CEO asks to delete or archive a project or a team of its own subtree, to change the folder of a project, to archive an agent of its own subtree, to restore or permanently delete an archived agent whose last place was in its own subtree (the asking agent names it by the id it knew before the archive, and the office never lists an archived agent to an agent), or to grant a secret to an agent of its own subtree, or a team lead asks the same for an agent of its own subtree, or either asks for an own change (FR-004), THE SYSTEM SHALL change nothing and put one confirmation item in Needs you that shows the asking agent, the action, each target by name, and every agent that the action also ends, removes, or restores (as the person's own confirmation shows it, 0044/FR-001, 0044/FR-006, 0044/FR-007), and, for a change of the folder of a project, its folder now, the new folder, and each folder agent (0097 Terms), and, for a grant, the secret name and never its value, and the content of FR-010, and, WHERE the request names a document that keeps the rules of 0107/FR-002, that document below the actions, which changes nothing in what the office shows or runs; IF the document breaks one of those rules, THEN THE SYSTEM SHALL refuse the request and make no item; THE SYSTEM SHALL run exactly the shown action as the person's confirmed action only when the person accepts that item, and SHALL check again every rule of the person's action when the person accepts (the target exists, the switches and holds, 0044, 0026/FR-005) and refuse a failed check with its reason; IF the agents that the action would also end, remove, or restore at acceptance differ from those that the item shows, THEN THE SYSTEM SHALL change nothing and make the item stale (0040/FR-007); every request SHALL need its own acceptance each time, so that no earlier acceptance, no setting, and no "always allow" lets a later request pass; a newer request for the same action and target SHALL make the earlier item stale; THE SYSTEM SHALL keep at most 10 open confirmation items per asking agent and refuse a further request with the reason until the person answers one; THE SYSTEM SHALL tell the asking agent when its item is accepted and done, declined, stale, or refused at acceptance, with the reason; an agent SHALL NOT accept, decline, or dismiss an item; the notification of the item SHALL carry no secret value and no command value; THE SYSTEM SHALL refuse at request time, with the reason that only an archived agent is deleted permanently, tell the asking agent the reason, record the refusal, and make no item for a request to delete permanently an agent that is not archived; and a revoke of a grant of an agent of its own subtree SHALL need no item.

### REMOVED

none

### PRESERVED

- **PB-1:** The jump shortcut, "Next that needs you", and the short Needs you list open the terminal of the agent, and the open removes its item, except a confirmation item, as today, also when the item holds a report other than a question (0008/FR-004, 0008/FR-007, 0031/FR-002, 0031/FR-004). The filters and the project groups do not change which agent the jump opens.
- **PB-2:** An answer takes the way of 0055: the same text rule, the same queue, the same answer heading, and the same answer states (0055/FR-001 to 0055/FR-007). The heading quotes the report, never the document, and stays on one line: a line break of the report shows there as its sign.
- **PB-3:** A report or a request that names no document and no choice has the same result as before. The text of a report keeps its limit of 1,000 characters (0015/FR-001).
- **PB-4:** A report to a parent agent is typed into the terminal of the parent as before (0015/FR-004).
- **PB-5:** Each confirmed action needs its own acceptance, one agent has at most 10 open confirmation items, and no text of an agent changes the action that runs (0074/FR-005).
- **PB-6:** The files view keeps its own limit of 512 KiB, its frame, and its rules (0016, 0039/FR-006), and the attachments of a card stay as they are (0090).
- **PB-7:** The office backup carries no item of Needs you (0061), so it carries no kept copy.
- **PB-8:** The office reads no text of a CLI question to the person and writes nothing into a CLI's configuration (0008/PB-2). No office data leaves the machine (0008/PB-5).

## User experience

- **Flow:** The person opens Needs you, sees the project groups and the filters, and shows an item with a click, Enter, or Space. The detail starts with the question. Then come the choices as buttons and the actions, then the document in its frame. The person answers or decides, and the next item shows.
- **Layout:** a list with the detail beside it.
  - 960 CSS px wide or more: the list is in the middle region. The detail has the room that the agent region has in the other views, with the same separator (0033/FR-006).
  - Less than 960 CSS px wide: the view shows the list or the detail. "Back to the list" and Escape return to the item in the list, with keyboard focus on it.
  - "Open terminal" opens the agent. Its terminal then shows where the detail was. The item leaves as today, but a confirmation item and an item that holds a report stay (0008/FR-004). The next item that the person shows brings the detail back.
- **Escape in the answer field** closes only the field and keeps the draft, as today (0055).
- **States:**
  - No items: "No agent needs you", with no filter and no detail (0008).
  - Items, but none meets the filters: the number of hidden items and "Clear filters" (FR-008; US3/S2).
  - Document shown: the frame with its border and label (FR-005; US1/S1).
  - Document in full screen: the bar with the label and "Close", and the document over the whole app window (FR-014; US1/S6).
  - Document loading: "Loading the document" in place of the frame; the actions work (FR-006).
  - Last drawing did not end: "Show the document" in place of the frame; the actions work (FR-006).
  - Document missing or not shown: "The document is missing" or "The document cannot be shown", with the file name; the actions work (FR-006).
  - Items, but none shown: "Choose an item" in the place of the detail (FR-010).
  - Office-made item: what the office saw, the action "Open terminal", and no document area (FR-006; US3/S5).
  - Item changed or gone while it shows: the notice and one action (FR-011; US2/S3).
  - Answer refused, answer waits, not delivered: as in 0055.
  - The office cannot be reached, or it rejects the token: the state that the app has today for every view (0001). No action of an item works until the office answers.
- **Accessibility:** An item in the list has an accessible name with the agent, the project, the view kind, the latest event, the wait time, "has a document" where it applies, and the answer state. Up, Down, Home, and End move between items. F6 moves from the list to the detail, as to every region (0033/FR-001). The frame has the name "Document <file name> from <agent>". The keyboard scrolls the document. While the focus is inside the frame, the keys of the app, Escape and F6 included, do not reach it; Tab and Shift+Tab lead out of the frame, in full screen to "Close". The outcome and the notice of FR-011 are announced once, without a move of focus for the notice. No state shows by color alone.
- **Design link:** the section "The screen" of [design.md](design.md).

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Document (kept copy) | The file that explains one item. | file name in visible form, type (Markdown or HTML), size, content with secret values replaced, time of the copy, fingerprint, author (the agent) | At most one per report for the person and one per confirmation item. It never changes. It ends with its item or with the report that it belongs to. |
| Report for the person (extends 0015) | The last report on the item of an agent. | adds: document or none, 0 to 4 choices in their order | One per agent, so at most one document per agent from reports. |
| Confirmation item (extends 0074) | One request that waits for the person. | adds: document or none | At most 10 open per agent, so at most 10 documents per agent from requests. |
| Action record entry (extends 0002) | One recorded action. | adds: file name, size, and fingerprint of the document, and the choices | It stays after the kept copy is gone. |
| View filter | What the list shows. | project, view kind | One per window. Not kept when the app closes. |

## Success criteria

- **SC-001:** Of 20 reports for the person from 20 agents, each with a document of at most 100 KiB (10 Markdown, 10 HTML), 20 items show within 2 seconds after the agent sends them, and 20 previews show within 2 seconds after the person shows the item, with the question above the document in 20 of 20.
- **SC-002:** For each row of the table "Refusals", a request that breaks it is refused with the rule named and recorded once (7 of 7 rows). After each, 0 new items and 0 new kept copies exist, the earlier item and its document are unchanged, and the next correct request is accepted. 6 such refusals in 60 seconds cause 0 rate limit refusals and 0 automatic holds.
- **SC-003:** An HTML and a Markdown document, each with a script, an event handler, a remote picture, a remote style, a form, a link, a self-refresh, a nested frame, a link with `target="_self"`, `autofocus`, a `dns-prefetch` and a `preconnect` element, and content placed to cover the whole window, are shown and everything in them is activated: 0 scripts run, 0 network requests leave the app, 0 files of the disk load, 0 windows open, no name of another host is looked up or connected to, the app window does not navigate, and the question, the label, the border, and the actions stay visible and usable (2 of 2).
- **SC-004:** A document of 1,048,576 bytes is accepted and one of 1,048,577 bytes is refused. With kept copies of 99,500,000 bytes in the office, a document of 500,000 bytes is accepted and one of 500,001 bytes is refused (4 of 4).
- **SC-005:** After the app closes and the background server restarts, 5 of 5 documents still show. After an answer that is submitted, a decision, a dismiss, an open of the agent, and a newer report without a document, 0 of the 5 kept copies exist within 2 seconds.
- **SC-006:** With a stored secret value in the content, the file name, and a choice, the value shows 0 times in the kept copy, the item, the notification, and the action record. After the person saves another value that a kept copy holds, the next show of the item holds it 0 times.
- **SC-007:** With 30 agents in 4 projects and 12 items, the view shows 4 groups with the right numbers, each combination of a project and a view kind shows exactly its items, the 3 view kinds together hold each of the 12 items once, and the number next to Needs you stays 12.
- **SC-008:** With the keyboard alone, the person answers 5 items of 3 projects in a row with no other key to select an item in between, and keyboard focus never lands on Accept or Decline by itself (0 of 5). The view in each state of User experience has 0 serious or critical accessibility violations, and at 360, 959, 960, and 1300 CSS px and at 200% zoom the window has 0 sideways scrolling and no clipped text. At 959 and 360 CSS px one region shows, and "Back to the list" puts the focus on the item that was shown (2 of 2). At 960 and 1300 CSS px the list and the detail show together, "Open terminal" puts the terminal in the place of the detail with the list in view, and a show of the same item and of another item brings the detail back (2 of 2).
- **SC-014:** With 5 confirmation items waiting, 5 double clicks on Accept decide exactly 5 items, one for each double click; with 5 other items, 5 double clicks on Dismiss remove exactly 5.
- **SC-015:** With one Markdown and one HTML document, at 360 and 1500 CSS px, light and dark, "Full screen" and "Close" each work with the mouse and with the keyboard: the document covers the whole app window, 0 actions of the item can be reached, the focus is on the action after each change, a close without a scroll in between shows the line that was at the top of the document before, 0 further reads of the document happen, and there are 0 serious or critical accessibility violations (8 of 8). From a click into a document with 100 links, at most 2 presses of Tab reach "Close". The headless Chromium of the browser tests has one more stop of its own, so the test there presses Tab 3 times. A newer report and an item that leaves each close it with the notice (2 of 2).
- **SC-009:** Of 10 answers and 10 decisions on an item that a newer report or request replaced after the person showed it, 20 are refused with "the item changed", 0 answers are typed, 0 actions run, and 10 answer texts stay in the field.
- **SC-010:** Of 10 picks of a choice, 10 fill the answer field and 0 send anything; a pick with 5 typed words in the field keeps the 5 words. Of 5 sends that follow, 5 agents get the content of the field.
- **SC-011:** A Markdown document of 1 MiB that is one table of 20,000 rows, a Markdown document of long runs of `[`, `*`, and `>`, and an HTML document with 10,000 nested elements and heavy styles are shown: the question and the actions show within 1 second, and each action answers within 1 second, also while the document loads (3 of 3). After the app is ended while a document draws and started again, that document draws only after "Show the document". A document that the window ends after 3 seconds with "The document cannot be shown" (FR-006) counts as shown when the question and the actions meet these times.
- **SC-012:** Of 5 accepted reports and 5 accepted requests with a document, 10 record entries hold the file name, the size, and the fingerprint, the entry of the person's answer or decision holds the same fingerprint (10 of 10), and a known phrase of the documents shows 0 times in the record, the notifications, and the terminals.
- **SC-013:** The next briefing of a CEO, a team lead, and a member with default texts names the document, its endings, its size limit, and the choices with their limits (3 of 3), in a text within the limits of today.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A report has only its text. | Empty | As before; no document area and no choices (PB-3, FR-006). |
| The file has 0 bytes, or a report names an empty list of choices. | Empty | The file: refused (FR-002). The empty list: accepted as no choices (FR-007). |
| A name such as `plan.md.txt`, `page.htm`, or `REPORT.HTML`. | Boundary | The last ending decides: the first two are refused, the third is accepted (FR-001, FR-002). |
| A replaced secret value makes the kept copy larger than 1 MiB. | Boundary | Refused as too large when the document is taken. A secret that the person saves later can make a kept copy larger; it stays, and the office total counts it (FR-002, FR-004). |
| A choice has 81 characters, or a report has 5 choices or two equal ones. | Invalid | Refused with the rule (FR-007). |
| A choice holds a line break, an escape character, or a right-to-left override. | Invalid | It shows in visible form on one line and goes into the answer field in that form (FR-004). |
| The file is a link inside the folder to a file inside the folder. | Boundary | Accepted; the ending of the named path and the file behind it both follow the rules (FR-002). |
| The file is a link to the data folder of the office, or to a file outside the folder. | Unauthorized | Refused with the fixed reason of its rule (FR-002). |
| A part of the path is swapped while the office reads. | Concurrent | The office decides on the file that it opened, not on its name, and refuses when that file breaks a rule (FR-002). |
| The agent writes the file while the office copies it, or it grows over the limit. | Concurrent | The kept copy is what the office read, or the request is refused as too large. The label names the time of the copy (FR-001, FR-002). |
| The agent changes or deletes its file after the request. | Concurrent | The preview stays (FR-001). |
| The disk is full. | Failure | Refused with the storage rule; no item and no part of a copy stay (FR-002). |
| The background server stops between the keeping of the copy and the making of the item. | Failure | At the next start, a copy without an item is removed. An item never shows a part of a document (FR-003). |
| The kept copy is damaged or was deleted by hand. | Failure | "The document is missing" or "The document cannot be shown"; the person can still answer or decide (FR-006). The next change of a secret removes a damaged copy and does not fail on it (FR-004). |
| The document has a self-refresh, a link that looks like Accept, or a form that asks for a password. | Unauthorized | Nothing happens on any use. The border, the author, and the line about its buttons show outside the frame (FR-005). |
| The document has a huge table, a very long line, or thousands of nested elements. | Failure | It scrolls inside its area. The question and the actions stay usable (FR-005, FR-006, SC-011). |
| An agent sends many reports with documents. | Failure | The limit of reports refuses the 6th in 60 seconds (0015/FR-006), and each accepted one replaces the document before it. |
| An agent sends many requests with documents. | Failure | At most 10 are open (0074/FR-005). One agent holds at most 11 documents, about 11 MiB. |
| Another agent asks for the document, or an agent without the right to ask for the confirmed action names one. | Unauthorized | No request of an agent gives a kept copy (FR-003). The second is refused for its role, and no file is read (FR-002). |
| Two windows show the same item, and one answers or decides. | Concurrent | The other shows that the item is gone or that an answer waits, and its own answer or decision is refused (FR-011, 0055/FR-002). |
| The person writes an answer while a newer report comes. | Concurrent | The text stays, the old question and document stay in view with the notice, and Send is refused with "the item changed" (FR-011). |
| A bell or another event changes the latest event of the shown item. | Concurrent | The document stays, because it belongs to the report. An answer follows 0055/FR-002. |
| The agent of the shown item stops, is archived, or is deleted. | Concurrent | The item leaves as 0008/FR-005 says; the window says that it is gone (FR-011). |
| The person opens the agent or uses the jump before reading the document. | Boundary | Through the jump or another route, the item of a question and its kept copy stay (0008/FR-004); every other item and its kept copy go, as today (PB-1, FR-003); the file of the agent stays in its folder, and the action record names it. Through "Open terminal" of the detail, both stay (0008/FR-004). |
| An agent is selected, and the person opens the Needs you view. | Boundary | The detail takes the place of the agent region. The agent keeps running, and its item stays. An event of that agent notifies, because its terminal does not show. After the view closes, the agent region shows that agent again (FR-009). |
| The window gets narrower than 960 CSS px while a detail shows. | Boundary | The detail stays, with the answer text, and "Back to the list" appears (FR-009). |
| The person changes a filter so that it hides the shown item. | Boundary | The detail and the answer text stay until the person shows another item (FR-008, FR-009). |
| The last item of the chosen project leaves. | Empty | The filter stays, and the view says how many items it hides or that no agent needs the person (FR-008). |
| The person saves a secret after the copy was made. | Boundary | The kept copy, the file name, and the choices are rewritten with the placeholder before the secret changes (FR-004). |

## Assumptions

- **A1:** "Floor" in the wish means a project. Since 0032 a floor of the Office view is one team, so this change uses the word project on the screen.
- **A2:** A document has at most 1 MiB, more than the 512 KiB of the files view (0016), because a report can hold its pictures as data, and these make it large. The limits are fixed, not settings.
- **A3:** The office total stays at 100 MB. One agent can hold at most about 11 MiB, so no single agent can fill it. When it is full, an agent can still send the report without the document.
- **A4:** The existing cap of 10 open confirmation items per agent (0074/FR-005) is enough, so this change adds no other cap.
- **A5 (known limit):** A value in another writing, such as an encoded one, is not found. A store that cannot be opened when the copy is made leaves the values that the office does not know in the copy, until the next change of a secret.
- **A6:** Hidden or reordered text inside a document is possible, as in the files view (0039). The question, the action, and the targets come from outside the frame, so the person decides on those.
- **A7:** A `done` report ends a temp and removes its item, so the person would never see its document. The office refuses it and says so. A temp sends its document with an `info` report for the person first.
- **A8:** A pick of a choice is a help for typing. It replaces the line "Quick replies, buttons with fixed answers" of the 0055 Out of scope only this far.
- **A9:** After an answer, focus goes to the Answer action of the next item, as in 0055, and now also the detail of that item shows. The order of the list is the order of the project groups, not the queue order.
- **A10:** The hidden private folder of 0080 keeps the kept copies from agent sessions. Where the OS cannot hide it, the limits that 0080 names hold here too.
- **A11:** 0106 also changes the briefing (0068). FR-013 adds words to the lines that are there when this change ships, so the two can ship in either order.
- **A12 (decided for the owner, who can change it):** The layout is the list with the detail beside it, in the room of the agent region (Clarifications). The other form was one column in which each item opens in its place.
- **A13:** The three view kinds and their table are a default of this spec. They change only what the filter shows.
- **A15 (decided by the writer, the owner can change it):** "Open terminal" in the detail, a switch to the Terminal tab, and the restore of the last view keep an item that holds a report, with or without a document, so that a look does not delete what the person has not decided on. The jump shortcut and the other routes remove it as today, except a question, which stays until it is answered (0008/FR-004).
- **A14:** A hard link to a file of the data folder is not recognised, as for an attachment (0105/A5).

## Out of scope

- A document in a report to a parent agent, in a directive, or in an answer of the person.
- More than one document per item, other file types, pictures as own files, and links that work in the preview.
- A document written inside the request, or taken from an attachment of a card.
- A history of past documents, a search, a comparison of two versions, a save of the document, and a print.
- The text of a question that a CLI shows on its screen, and an answer to it from Needs you.
- Answers or decisions for several items at once, and a standing approval.
- A change of the short Needs you list, of the banner of the agent region, or, but for a question (0008/FR-004, 0008/FR-007), of the jump shortcut or of the rule that an open removes the item.
- A Needs you view with the list, the detail, and a terminal at the same time.
- Kept copies in the office backup.
- Split: proposed `needs-you-documents` (FR-001 to FR-007 and FR-011 to FR-013, with US1, US2, and US4), then `needs-you-one-screen` (FR-008 to FR-010, with US3); kept as one, because the wish is one screen and the request asks for one spec. The 13 requirements are over the usual ten, and the user can still ask for the split before approval.

## Clarifications

### Session 2026-12-24

Decided for the owner by his delegate. The owner can change each answer before approval.

- Q: Which layout does the Needs you view get, a list with the detail beside it or one column in which an item opens in its place? → A: The list with the detail. The detail takes the room of the agent region, "Open terminal" opens the agent, and a narrow window shows the list or the detail with a way back (FR-009).
- Q: Does a choice send the answer at once? → A: No. It fills the answer field, and Send sends (FR-007).
- Q: What stays of a document after its item leaves? → A: The document goes with the item. The action record keeps its name and its fingerprint (FR-003, FR-012).

### Amendments after a real run, 2026-12-24

Decided for the owner by his delegate.

- Q: Does an open of the agent answer its question? → A: No. A question leaves when the person answers or dismisses it, writes to the agent in its terminal, or the agent sends a newer report or is stopped, archived, or deleted (0008/FR-004). After a failure or a restart of the server it stays, so that no question is lost.
- Q: Does a report with several lines keep them? → A: Yes, in Needs you. The terminal of a parent, the action record, and the quote in an answer keep one line (0015/FR-003).

### Amendments after the security review of the server, 2026-12-24

Decided for the owner by his delegate.

- Q: What happens to a kept copy that is damaged when a secret changes? → A: The copy goes, the item stays, and the secret changes (FR-004).
- Q: Does a failed change of a secret leave every text as it was? → A: The briefing texts, yes. Documents before the failure keep the placeholder (FR-004).
- Q: Does the limit of 1 MiB hold for the kept copy too? → A: Yes, when the document is taken (FR-002).

### After approval, 2026-12-24

- Wish of the owner: a full screen button that opens the content over the whole page, to read it in peace. Added as FR-014, SC-015, and US1/S6. The details are decided for him by his delegate. The reading place is not kept when the text wraps in another way: the web view of the Linux app keeps the distance and not the line, the frame has no rights with which the app could move it, and a style that aligns paragraphs pulls the text away from where the person stopped.
- SC-011: "cannot be shown" after 3 seconds, with fast actions, counts as met. Decided by his delegate.

### After the code review of the screen, 2026-12-25

Decided for the owner by his delegate.

- Q: What happens to an open agent when an item arrives in an empty view? → A: It stays, with the focus and the typed keys (FR-009).
- Q: What does a late outcome do when the person went elsewhere? → A: It is only said (FR-010).

## Deviations
