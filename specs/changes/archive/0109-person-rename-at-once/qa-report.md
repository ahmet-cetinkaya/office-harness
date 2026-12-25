# QA report: 0109

Checked on 2026-12-25 with the built server, `claude` 2.1.354, and a stand-in for the model, in a closed box with no network and an empty home folder.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | The person renames before the first message. | The name is in the data of `claude`; 0 requests to the model. |
| SC-001 | The person gives six names to a session that waits: `@src /name $HOME "now" 'x' #1`, `/compact now`, `/`, `"Fix 'the' login"`, `` `id` $(id) & \| ; ``, and `resume`. | 6 of 6 arrive character for character. Five are in the answer to the rename, after about 0.6 seconds. The first waited for the pause of 30 seconds after a key of the person. 0 requests, no change of the status. |
| SC-001 | A second `claude` opens its `/resume` list. | The new name is on the line of the session. |
| SC-002 | "half a thought" stands at the line, and the person renames. | The text stays, nothing is typed. After the person clears the line the name arrives. |
| SC-002 | `claude` asks whether a command may run, and the person renames. | The question stays open and the command does not run. After the answer it runs, and the name arrives. |
| SC-002 | `claude` works, and the person renames twice. | The turn goes on. After it only the last name is typed. |
| SC-003 | A lead renames the session. | Nothing is typed. The name arrives with the next message. |

A1 holds: after a rename by the person the next request says "The user named this session ...".

SC-004 is proven by the server tests with a stand-in for `claude`, and SC-005 by the unit tests and the browser test of the session line.
