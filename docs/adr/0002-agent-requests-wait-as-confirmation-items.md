---
status: accepted
date: 2026-12-18
---

# 0002. Agent requests for confirmed actions wait as their own items and run through the person's request path

- **Context:** An agent may ask for a delete, an archive, a restore, a permanent delete, a grant of a secret, or a change of its own command or working folder, and nothing may change until the person accepts (0074/FR-004, FR-005). The person's own actions already check every rule, compute the agents that an archive also ends, and answer stale when that set moved (`agent.archive`, `agent.restore`, `agent.delete`, `team.delete`, `project.delete`, `secret.grant`). Needs you keeps at most one item per agent in `notification_needs_you`, and its items can only be answered or dismissed. One agent may hold up to 10 open requests.
- **Decision:** A new table `notification_confirmations` in the notification module stores one row per request with the shown action, targets, affected set, and redacted values. The Needs you list joins these rows to its items as entries of the kind `confirmation`. When the person accepts, the host builds the person's own request for the stored action, with the stored expected sets, and sends it through the same gateway that serves the window, under the person as actor, with the asker named in the record detail. The person's handler decides; a stale or refused answer becomes the item's state.
- **Alternatives:**
  - Widen `notification_needs_you` to many rows per agent: every rule of 0008 and 0055 that assumes one row per agent changes, against 0074/PB-6.
  - A second executor that runs the actions with its own checks: two copies of the rules of 0044, 0040, and 0026, which drift apart, against 0074/PB-4.
  - Keep requests only in memory: a server restart drops the person's open decisions without a trace.
- **Consequences:** The person's request kinds are the single place where a confirmed action is checked and run. A new confirmed action kind needs only a mapping to a person request. The Needs you reader and the desktop list must merge two sources and keep the wait-time order (spec A7). An item stores the expected sets and a fingerprint of the target it showed, so an accept never runs a wider action, or a grant for other values, than the one shown.
