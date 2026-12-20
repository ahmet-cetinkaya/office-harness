// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  announcementText,
  eventText,
  isNeverReadOnArrival,
  isUnread,
  leftoverKeptBody,
  opensSchedules,
  osNotificationTitle,
  rowText,
  sortRows,
  unreadCount,
  type NotificationRow,
} from "./notification";

function row(overrides: Partial<NotificationRow> = {}): NotificationRow {
  return {
    id: "n-1",
    agent_id: "agent-ada",
    agent_name: "Ada",
    event: "exited",
    created_at: 1_000,
    read_at: null,
    ...overrides,
  };
}

describe("notification rows", () => {
  test("an event reads as the house voice words it", () => {
    expect(eventText("exited")).toBe("exited");
    expect(eventText("failed")).toBe("failed");
    expect(eventText("waiting_for_input")).toBe("waits for your input");
    expect(eventText("bell")).toBe("rang the bell");
    expect(eventText("permission_asked")).toBe("asks permission");
    expect(eventText("waiting_for_input", "turn_stopped")).toBe(
      "finished its turn",
    );
    expect(eventText("waiting_for_input", "turn_failed")).toBe(
      "its turn ended with an error",
    );
    expect(eventText("waiting_for_input", "5000")).toBe("waits for your input");
    expect(eventText("surprise_kind")).toBe("surprise kind");
  });

  test("an automatic hold names the limit from the detail (0007 D7)", () => {
    const hold = row({
      event: "auto_hold",
      detail: "directives sent by one agent",
    });
    expect(announcementText(hold)).toBe(
      'Ada was put on hold after 3 refusals by the limit "directives sent by one agent"',
    );
    expect(rowText(hold, true)).toBe(
      'Ada, was put on hold after 3 refusals by the limit "directives sent by one agent"',
    );
  });

  test("an automatic hold without a detail still says it was put on hold", () => {
    expect(announcementText(row({ event: "auto_hold" }))).toBe(
      "Ada was put on hold after 3 refusals",
    );
  });

  test("a leftover that could not be ended names the OS reason (0017)", () => {
    expect(
      announcementText(row({ event: "leftover_kept", detail: "denied" })),
    ).toBe("Ada has a leftover process that could not be ended: denied");
    expect(announcementText(row({ event: "leftover_kept" }))).toBe(
      "Ada has a leftover process that could not be ended",
    );
    expect(isNeverReadOnArrival("leftover_kept")).toBe(true);
  });

  test("the one OS notification names each agent once", () => {
    expect(leftoverKeptBody(["Ada", "Bo", "Ada"])).toBe(
      "Could not end a leftover process of: Ada, Bo",
    );
  });

  test("a failed resume names the reason from the detail (0013 D7)", () => {
    expect(
      announcementText(row({ event: "resume_hold", detail: "ended at once" })),
    ).toBe("Ada was put on hold: ended at once");
    expect(announcementText(row({ event: "resume_hold" }))).toBe(
      "Ada was put on hold",
    );
  });

  test("a report names its kind from the detail (0015)", () => {
    expect(announcementText(row({ event: "report", detail: "blocked" }))).toBe(
      "Ada sent a report: blocked",
    );
    expect(announcementText(row({ event: "report" }))).toBe(
      "Ada sent a report",
    );
  });

  test("an ended temp names the end reason from the detail (0020)", () => {
    const ended = row({
      event: "temp_ended",
      detail: "no output for 30 minutes",
    });
    expect(announcementText(ended)).toBe("Ada ended: no output for 30 minutes");
    expect(rowText(ended, false)).toBe(
      "Ada, ended: no output for 30 minutes, agent deleted",
    );
    expect(announcementText(row({ event: "temp_ended" }))).toBe("Ada ended");
  });

  test("a row reads as one sentence in its reading order (D11)", () => {
    expect(rowText(row(), true)).toBe("Ada, exited");
    expect(rowText(row({ event: "bell" }), true)).toBe("Ada, rang the bell");
  });

  test("a row of a deleted agent says so from the kept name (edge case)", () => {
    expect(rowText(row(), false)).toBe("Ada, exited, agent deleted");
  });

  test("an announcement names the agent and its event once", () => {
    expect(announcementText(row({ event: "waiting_for_input" }))).toBe(
      "Ada waits for your input",
    );
  });

  test("a row without a read time is unread", () => {
    expect(isUnread(row())).toBe(true);
    expect(isUnread(row({ read_at: 2_000 }))).toBe(false);
  });

  test("the unread count counts the rows without a read time", () => {
    const rows = [
      row({ id: "a" }),
      row({ id: "b", read_at: 5 }),
      row({ id: "c" }),
    ];
    expect(unreadCount(rows)).toBe(2);
    expect(unreadCount([])).toBe(0);
  });

  test("the list sorts unread first, then newest first (D4)", () => {
    const sorted = sortRows([
      row({ id: "old-read", read_at: 5, created_at: 1_000 }),
      row({ id: "new-read", read_at: 9, created_at: 3_000 }),
      row({ id: "old-unread", created_at: 2_000 }),
      row({ id: "new-unread", created_at: 4_000 }),
    ]);
    expect(sorted.map((entry) => entry.id)).toEqual([
      "new-unread",
      "old-unread",
      "new-read",
      "old-read",
    ]);
  });
});

describe("schedule notifications (0025)", () => {
  const missed: NotificationRow = {
    id: "m1",
    agent_id: null,
    agent_name: "2 schedules missed runs",
    event: "schedule",
    created_at: 1,
    read_at: null,
  };

  test("a row without an agent reads as plain text and never as deleted", () => {
    expect(rowText(missed, false)).toBe("2 schedules missed runs");
    expect(announcementText(missed)).toBe("2 schedules missed runs");
  });

  test("a result row names the schedule and then the detail", () => {
    const result = {
      ...missed,
      agent_id: "a1",
      agent_name: "nightly",
      detail: "Ana: skipped: stopped",
    };
    expect(rowText(result, true)).toBe("nightly, Ana: skipped: stopped");
  });

  test("a schedule row opens the schedules view", () => {
    expect(opensSchedules(missed)).toBe(true);
    expect(opensSchedules({ ...missed, event: "exited" })).toBe(false);
  });
});

describe("waiting entries lost notifications (0063)", () => {
  const lost: NotificationRow = {
    id: "w1",
    agent_id: null,
    agent_name: "",
    event: "waiting_entries_lost",
    detail: "1 waiting entry could not be read at the server start.",
    created_at: 1,
    read_at: null,
  };

  test("the OS title is fixed and the body is the detail as sent", () => {
    expect(osNotificationTitle(lost)).toBe("Waiting entries lost at the start");
    expect(announcementText(lost)).toBe(lost.detail ?? "");
  });

  test("the row reads title then detail, opens nothing, and is never deleted", () => {
    expect(rowText(lost, false)).toBe(
      "Waiting entries lost at the start, 1 waiting entry could not be read at the server start.",
    );
    expect(opensSchedules(lost)).toBe(false);
  });
});

describe("definition change notifications (0037)", () => {
  const changed: NotificationRow = {
    id: "n1",
    agent_id: "a1",
    agent_name: "Ada",
    event: "definition_changed",
    detail: "Lead changed name, command",
    created_at: 1,
    read_at: null,
  };

  test("the row names the target, the asker, and the fields", () => {
    expect(rowText(changed, true)).toBe(
      "Ada, had its definition changed: Lead changed name, command",
    );
    expect(announcementText(changed)).toBe(
      "Ada had its definition changed: Lead changed name, command",
    );
  });

  test("a row without a detail still reads", () => {
    expect(eventText("definition_changed")).toBe("had its definition changed");
  });
});

describe("office structure events (0074)", () => {
  test("a structure change and a confirmation request read with their detail", () => {
    expect(eventText("structure_changed", "made team Web")).toBe(
      "changed the office structure: made team Web",
    );
    expect(eventText("confirmation_requested", "asks to archive Bo")).toBe(
      "asks you to confirm an action: asks to archive Bo",
    );
  });

  test("an event without a detail still reads", () => {
    expect(eventText("structure_changed")).toBe("changed the office structure");
    expect(eventText("confirmation_requested")).toBe(
      "asks you to confirm an action",
    );
  });
});

describe("keep-awake waiting notifications (0088)", () => {
  const waiting: NotificationRow = {
    id: "k1",
    agent_id: "a1",
    agent_name: "Ada",
    event: "keep_awake_waiting",
    detail: "Ada is kept awake but waits for you: a process may still run",
    created_at: 1,
    read_at: null,
  };

  test("the text says what the CEO waits for and does not repeat the name", () => {
    expect(eventText("keep_awake_waiting", waiting.detail ?? null)).toBe(
      "is kept awake but waits for you: a process of its last session may still run",
    );
    expect(announcementText(waiting)).toBe(
      "Ada is kept awake but waits for you: a process of its last session may still run",
    );
  });
});
