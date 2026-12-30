// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  actorText,
  actionText,
  detailText,
  failedStartReason,
  mergeEntry,
  resultText,
  visibleDetail,
  type ActionEntry,
} from "./action-entry";

function entry(id: number): ActionEntry {
  return {
    id,
    actor: "user",
    agent_id: "a",
    action: "start",
    result: "ok",
    at: id,
    detail: null,
  };
}

describe("action entries", () => {
  test("an entry that is known is not added twice", () => {
    const entries = [entry(1)];
    expect(mergeEntry(entries, entry(1))).toBe(entries);
  });

  test("a new entry goes in by its id", () => {
    expect(mergeEntry([entry(1), entry(3)], entry(2)).map((e) => e.id)).toEqual(
      [1, 2, 3],
    );
  });

  test("results and actions read as text", () => {
    expect(resultText("ok")).toBe("Succeeded");
    expect(resultText("no such folder")).toBe("Failed: no such folder");
    expect(actionText("new_task")).toBe("Started a new task");
    expect(actionText("hold")).toBe("Put on hold");
    expect(actionText("release")).toBe("Released from hold");
    expect(actionText("report")).toBe("Sent a report");
    expect(actorText("office")).toBe("the office");
    expect(actorText("user")).toBe("user");
  });
});

describe("schedule change entries (0035)", () => {
  test("a schedule change reads as text with a Detail line", () => {
    expect(actionText("schedule_change")).toBe("Changed a schedule");
    const changed = {
      ...entry(1),
      action: "schedule_change",
      detail: "nightly: edited by Ana",
    };
    expect(detailText(changed)).toBe("Detail: nightly: edited by Ana");
  });
});

describe("definition change entries (0037)", () => {
  test("each memory write of an agent or the person reads as text with a Detail line (0100, 0101)", () => {
    for (const [action, text] of [
      ["memory_entry_add", "Added a memory entry"],
      ["memory_entry_replace", "Replaced a memory entry"],
      ["memory_entry_propose", "Proposed a memory entry"],
      ["memory_change_propose", "Proposed a change of a memory entry"],
      ["memory_removal_propose", "Proposed the removal of a memory entry"],
      ["memory_entry_pin", "Pinned a memory entry"],
      ["memory_meaning_on", "Switched search by meaning on"],
      ["memory_meaning_off", "Switched search by meaning off"],
      ["memory_meaning_change", "Changed search by meaning"],
      ["memory_entry_unpin", "Unpinned a memory entry"],
      ["memory_entry_confirm", "Confirmed a memory entry"],
      ["memory_entry_archive", "Archived a memory entry"],
      ["memory_entry_restore", "Restored a memory entry"],
      ["memory_entry_delete", "Deleted a memory entry"],
      ["memory_proposal_approve", "Approved a memory proposal"],
      [
        "memory_proposal_approve_edited",
        "Edited and approved a memory proposal",
      ],
      ["memory_proposal_reject", "Rejected a memory proposal"],
      ["memory_undo", "Undid the memory writes of an agent"],
    ]) {
      expect(actionText(action)).toBe(text);
      expect(
        detailText({
          id: 1,
          actor: "agent:a",
          agent_id: "a",
          action,
          result: "ok",
          at: 1,
          detail: "team Web: Port",
        }),
      ).toBe("Detail: team Web: Port");
    }
  });

  test("a definition change reads as text with a Detail line", () => {
    expect(actionText("definition_change")).toBe("Changed the definition");
    const changed = {
      ...entry(1),
      action: "definition_change",
      detail: "name, command",
    };
    expect(detailText(changed)).toBe("Detail: name, command");
  });
});

describe("place change entries (0040)", () => {
  test("a change of team, role, or parent reads as text with a Detail line", () => {
    expect(actionText("place_change")).toBe("Changed the place");
    const moved = {
      ...entry(1),
      action: "place_change",
      detail: "team: Web -> API; role: member -> member; parent: Bo -> Eve",
    };
    expect(detailText(moved)).toBe(
      "Detail: team: Web -> API; role: member -> member; parent: Bo -> Eve",
    );
  });
});

describe("task session entries (0052)", () => {
  test("the five task session actions read as text with a Detail line", () => {
    const texts: [string, string][] = [
      ["task_session_opened", "Opened a task session"],
      ["task_session_named", "Named the session in the CLI"],
      ["task_name_in_office", "Kept the session name in the office"],
      ["task_session_reopened", "Reopened a task session"],
      ["task_cut_off", "Cut off a task"],
    ];
    for (const [action, text] of texts) {
      expect(actionText(action)).toBe(text);
      expect(detailText({ ...entry(1), action, detail: "task T-2" })).toBe(
        "Detail: task T-2",
      );
    }
  });
});

describe("session rename entries (0102)", () => {
  test("a rename reads as text with a Detail line", () => {
    const renamed = {
      ...entry(1),
      action: "session_rename",
      detail: 'from none to "Fix login"',
    };
    expect(actionText(renamed.action)).toBe("Renamed the session");
    expect(detailText(renamed)).toBe('Detail: from none to "Fix login"');
  });
});

describe("kept entries records (0063)", () => {
  test("the two record kinds read as text with a Detail line", () => {
    expect(actionText("entries_kept")).toBe("Kept across restart");
    expect(actionText("entries_lost")).toBe("Lost at start");
    expect(
      detailText({ ...entry(1), action: "entries_kept", detail: "2 entries" }),
    ).toBe("Detail: 2 entries");
    expect(
      detailText({ ...entry(1), action: "entries_lost", detail: "1 entry" }),
    ).toBe("Detail: 1 entry");
  });
});

describe("answer entries (0055)", () => {
  test("the answer reads as text with a Detail line that stays visible", () => {
    expect(actionText("answer")).toBe("Answered from Needs you");
    expect(
      detailText({
        ...entry(1),
        action: "answer",
        detail: "answer accepted at place 1: use B\u202E",
      }),
    ).toBe("Detail: answer accepted at place 1: use B\\u{202e}");
    expect(
      detailText({
        ...entry(1),
        action: "answer",
        detail: "answer refused: the answer is blank",
      }),
    ).toBe("Detail: answer refused: the answer is blank");
  });
});

describe("sweep entries", () => {
  const LEFTOVER_DETAIL =
    "identity 12: ended by force: pid 4242, session s1, node server.js";

  test("the sweep actions read as text", () => {
    expect(actionText("end_leftover")).toBe("Checked a leftover process");
    expect(actionText("helper_limit")).toBe("Stopped storing helpers");
  });

  test("the detail of a sweep action is labelled Detail, any other Reason", () => {
    const sweep = {
      ...entry(1),
      action: "end_leftover",
      detail: LEFTOVER_DETAIL,
    };
    expect(detailText(sweep)).toBe(`Detail: ${LEFTOVER_DETAIL}`);
    expect(detailText({ ...entry(2), detail: "why" })).toBe("Reason: why");
    expect(detailText(entry(3))).toBeNull();
  });

  test("a control or bidirectional-control character is written as an escape", () => {
    expect(visibleDetail("run\u001b[2Jx")).toBe("run\\u{1b}[2Jx");
    expect(visibleDetail("a\u202Eb\u2066c")).toBe("a\\u{202e}b\\u{2066}c");
    expect(visibleDetail("tab\there")).toBe("tab\\u{9}here");
    expect(visibleDetail("a\u200Db\uFEFFc\u00ADd\u2028e\u2029f")).toBe(
      "a\\u{200d}b\\u{feff}c\\u{ad}d\\u{2028}e\\u{2029}f",
    );
  });

  test("text the server already escaped stays as it is", () => {
    const escaped = "cmd \\u{1b}[0m and an ellipsis... 1a2b3c4d";
    expect(visibleDetail(escaped)).toBe(escaped);
  });
});

describe("actorText", () => {
  const scheduleId = "0a1b2c3d-1111-2222-3333-444455556666";

  test("the four kinds read as text", () => {
    expect(actorText("user")).toBe("user");
    expect(actorText("office")).toBe("the office");
    expect(actorText("agent:a1")).toBe("agent:a1");
    expect(actorText(`schedule:${scheduleId}`)).toBe("schedule 0a1b2c3d");
  });

  test("a schedule with a label shows the label, never a maker it cannot know", () => {
    expect(actorText(`schedule:${scheduleId}`, "Morning sweep")).toBe(
      "Morning sweep (schedule 0a1b2c3d)",
    );
  });

  test("a schedule id is never read as an agent, even one that no agent has", () => {
    expect(actorText("schedule:unknown-id-0000")).toBe("schedule unknown-");
  });

  test("a board card delete by an agent reads as text with the card's title", () => {
    const deleted: ActionEntry = {
      ...entry(1),
      actor: "agent:a",
      action: "board_card_delete",
      detail: "Fix the login test",
    };
    expect(actionText(deleted.action)).toBe("Deleted a board card");
    expect(detailText(deleted)).toBe("Detail: Fix the login test");
  });
});

describe("archive entries (0044)", () => {
  test("an archive and a restore read as text with a Detail line", () => {
    expect(actionText("archive")).toBe("Archived");
    expect(actionText("restore")).toBe("Restored");
    expect(
      detailText({
        ...entry(1),
        action: "archive",
        detail: "set: 3 agents",
      }),
    ).toBe("Detail: set: 3 agents");
    expect(
      detailText({
        ...entry(2),
        action: "restore",
        detail: "place: no team (lead_not_active)",
      }),
    ).toBe("Detail: place: no team (lead_not_active)");
  });
});

describe("office export and import entries (0061)", () => {
  test("an export and an import read as text with a Detail line of counts", () => {
    expect(actionText("export")).toBe("Exported the office");
    expect(actionText("import")).toBe("Imported the office");
    expect(
      detailText({ ...entry(1), action: "import", detail: "agents: 12" }),
    ).toBe("Detail: agents: 12");
  });
});

describe("office structure entries (0074)", () => {
  test("each new kind reads as text, and its detail is a Detail line", () => {
    const texts: [string, string][] = [
      ["structure_change", "Changed the office structure"],
      ["confirmation_requested", "Asked you to confirm an action"],
      ["confirmation_decided", "Confirmation decided"],
      ["pending_change_dropped", "Dropped a pending change"],
    ];
    for (const [action, text] of texts) {
      expect(actionText(action)).toBe(text);
      expect(detailText({ ...entry(1), action, detail: "team Web" })).toBe(
        "Detail: team Web",
      );
    }
  });
});

describe("private files entries (0080)", () => {
  test("a start that agents could read the private files at names its cause", () => {
    expect(actionText("private_files_not_hidden")).toBe(
      "Started while agents can read the private files",
    );
    expect(
      detailText({
        ...entry(1),
        action: "private_files_not_hidden",
        detail: "this system does not allow it (namespaces-off)",
      }),
    ).toBe("Reason: this system does not allow it (namespaces-off)");
  });
});

describe("keep-awake change entries (0088)", () => {
  test("the kind has its text and a detail label", () => {
    expect(actionText("keep_awake_change")).toBe(
      "Changed the keep-awake switch",
    );
    expect(
      detailText({ ...entry(1), action: "keep_awake_change", detail: "on" }),
    ).toBe("Detail: on");
  });
});

describe("the words of an action", () => {
  // Each kind of the server has its own words, or the panel shows its raw name.
  test("every action that the server records has words that start with a capital letter", async () => {
    const kinds = await Bun.file(
      new URL(
        "../../../../../../modules/audit/domain/src/action_kind.rs",
        import.meta.url,
      ),
    ).text();
    const recorded = [...kinds.matchAll(/=> "([a-z_]+)"/g)].map(
      ([, kind]) => kind,
    );
    expect(recorded.length).toBeGreaterThan(50);
    expect(recorded.filter((kind) => !/^[A-Z]/.test(actionText(kind)))).toEqual(
      [],
    );
  });
});

describe("failedStartReason", () => {
  const started = (
    id: number,
    action: string,
    result: string,
  ): ActionEntry => ({
    ...entry(id),
    action,
    result,
  });

  test("the reason is of the last start only", () => {
    const failed = started(2, "start", "no program ghost");
    expect(failedStartReason([])).toBeNull();
    expect(failedStartReason([started(1, "create", "ok")])).toBeNull();
    expect(
      failedStartReason([
        started(1, "start", "ok"),
        failed,
        started(3, "hold", "ok"),
      ]),
    ).toBe("no program ghost");
    expect(
      failedStartReason([failed, started(3, "continue", "ok")]),
    ).toBeNull();
  });
});
