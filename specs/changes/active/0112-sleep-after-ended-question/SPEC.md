---
status: approved
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-27
shape: small
capability: idle-sleep
---

# 0112: Sleep after a question that has ended

## Intent

An agent asks for permission on its screen, the person answers, and the agent waits again. It should then go to sleep like any idle agent. When the server pauses for about a second at the moment in which the question leaves the screen, it sees no work after the answer. The item in Needs you then stays, and because it once recorded a permission ask, it keeps the agent awake until the person opens the agent or dismisses the item. This change lets the agent sleep.

## Terms

| Term | Meaning |
|---|---|
| Permission ask, screen ask, question line | As defined in 0024 and 0093. |
| Waiting item, plain waiting item | As defined in 0022, with the change below. |

## Requirements

### MODIFIED

- **0018/FR-002 (b):** "an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, or a permission ask (0024)" becomes "an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, or a kept leftover, an item whose latest event is a permission ask (0024)". The rest of the requirement stays.
- **0022 Terms, Waiting item:** becomes "An item in Needs you whose events since it was added are only waits for input and permission asks, whose latest event is a wait for input, and that holds no report for the person. A wait for input is a change to `waiting for input`, or the event that an item gets when its screen ask ended and the agent still waits (0093/FR-002)."
- **0022 Key entities, Item:** the attribute "whether it recorded any event other than a change to `waiting for input`" becomes "whether it recorded any event other than a wait for input or a permission ask". "Whether it is a waiting item follows from this attribute and its report" becomes "Whether it is a waiting item follows from this attribute, its latest event, and its report". The rest of the row stays.

### PRESERVED

- **PB-1:** An item whose latest event is `asks permission` keeps its agent awake (0024/FR-017), and so does an open permission ask or screen ask without an item (0018/FR-002 g).
- **PB-2:** A waiting item keeps the agent awake while the screen shows an open question under the question check, or cannot be read (0018/FR-002 b, 0022/FR-002).
- **PB-3:** An item that recorded a bell, a failure, an exit, a hold, or a kept leftover, or that holds a report, keeps the agent awake, also when a permission ask came and ended after it (0022/PB-1).
- **PB-4:** The item stays in Needs you when the agent goes to sleep, with its wait time and its latest event (0022/FR-001).
- **PB-5:** A temporary agent with an item in Needs you is not ended because it is idle (0020/FR-004).

## User experience

none: no text and no control changes.

## Success criteria

- **SC-001:** Of 10 agents whose question left the screen, and whose end the office saw later than the quiet period after their last output, 10 go to sleep in the time of 0018/SC-002, and 10 of 10 items are still in Needs you.
- **SC-002:** Of 10 agents whose question still shows, 0 go to sleep in 3 times the idle time.
- **SC-003:** For each other cause in PB-3, an item with that cause, then a permission ask, then its end keeps the agent awake.

## Edge cases

- A second question comes after the first one ended: its ask is the latest event, so the agent stays awake until this one ends too.
- The question leaves the bottom lines without an answer, for example behind new output: the ask is over by 0093/FR-002. The agent sleeps only when the question check finds no open question on its screen, and the item stays for the person.
- The item was stored by an earlier version after its ask had ended: it keeps the agent awake as before, until it leaves.

## Assumptions

- **A1:** The office may see the end of a question late on a busy or paused machine. How late does not matter after this change.

## Out of scope

- An exact session whose turn stops while its permission ask is open: its item stays at `asks permission` and keeps the agent awake, as before.
- What the office takes as a question (0093), and when an ask ends.
- The status that shows after an ask.
