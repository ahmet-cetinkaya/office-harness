# Contract: the protection state (0080)

One request and one event on the client protocol. Agent connections do not answer them (0002 `ALLOWED_REQUESTS` is unchanged).

## `office.protection` (request)

No fields. Result:

| Field    | Type                                                     | Meaning                                                                                                                                                                                                                                                    |
| -------- | -------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `state`  | `"not_hidden"`, `"no_session"`, or `"hidden_file_reads"` | The worst state of the running sessions, or `not_hidden` while the move did not finish.                                                                                                                                                                    |
| `reason` | string or null                                           | The reason in words for `not_hidden` (`this system does not allow it`, `Windows does not offer this yet.`, `the move did not finish`), and `Windows does not offer this yet.` for `no_session` on a system that cannot hide; null for `hidden_file_reads`. |

When several running sessions are not hidden for different reasons, `reason` is the reason of the oldest of them. The order is fixed: a failed move, or any running session that started not hidden, gives `not_hidden`; else no running session gives `no_session`; else `hidden_file_reads`.

## `protection.changed` (event)

The same body as the result, sent to every user client when a session starts or ends, or when the move outcome is known. The app also asks once when the card opens.

## Action record kind

`private_files_not_hidden`: actor the office, target the agent, `detail` the reason in words. One entry for each session start that cannot be hidden.

## Errors

None of its own. The app shows "The protection state could not be read" with Retry when the request fails.
