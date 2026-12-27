// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  announcementOfChange,
  automaticHoldText,
  holdOfAgent,
  NO_HOLDS,
  readHoldState,
  type Hold,
} from "./hold";
import {
  agentsChangeStructureOf,
  agentsChangeStructureValue,
  agentsManageSchedulesOf,
  agentsManageSchedulesValue,
  firstLimitProblem,
  LIMIT_INVALID_MESSAGE,
  LIMIT_SETTINGS,
  limitProblem,
  MEMORY_SETTINGS,
  SCHEDULE_SETTINGS,
  STRUCTURE_SETTINGS,
  TEMP_SETTINGS,
  tempProblem,
  type TempSetting,
} from "./limits";

const ada: Hold = { agent_id: "ada", set_by: "user", since: 1 };
const bo: Hold = {
  agent_id: "bo",
  set_by: "office",
  reason: 'the limit "agents created by one agent"',
  since: 2,
};
const OFFICE: Hold = { set_by: "user", since: 3 };

const nameOf = (agentId: string) => agentId.toUpperCase();

describe("hold state", () => {
  test("a list answer becomes the office hold and the agent holds", () => {
    expect(readHoldState({ office: OFFICE, agents: [ada, bo] })).toEqual({
      office: OFFICE,
      agents: [ada, bo],
    });
  });

  test("an answer without holds, or not an object, is no hold", () => {
    expect(readHoldState({ agents: [] })).toEqual(NO_HOLDS);
    expect(readHoldState(null)).toEqual(NO_HOLDS);
    expect(readHoldState("x")).toEqual(NO_HOLDS);
    expect(readHoldState({ office: 7, agents: [{ set_by: 1 }, ada] })).toEqual({
      office: null,
      agents: [ada],
    });
  });

  test("an agent's hold is found by its id", () => {
    const state = { office: null, agents: [ada, bo] };
    expect(holdOfAgent(state, "bo")).toBe(bo);
    expect(holdOfAgent(state, "cy")).toBeNull();
  });

  test("only a hold by the office shows as automatic, with its reason", () => {
    expect(automaticHoldText(ada)).toBeNull();
    expect(automaticHoldText(null)).toBeNull();
    expect(automaticHoldText(bo)).toBe(
      'Held automatically: the limit "agents created by one agent"',
    );
    expect(automaticHoldText({ ...bo, reason: null })).toBe(
      "Held automatically",
    );
  });
});

describe("hold announcements", () => {
  test("holding and releasing the office are announced", () => {
    const held = { office: OFFICE, agents: [] };
    expect(announcementOfChange(NO_HOLDS, held, nameOf)).toBe("Office on hold");
    expect(announcementOfChange(held, NO_HOLDS, nameOf)).toBe(
      "Office released from hold",
    );
  });

  test("holding and releasing an agent name the agent", () => {
    const held = { office: null, agents: [ada] };
    expect(announcementOfChange(NO_HOLDS, held, nameOf)).toBe("ADA on hold");
    expect(announcementOfChange(held, NO_HOLDS, nameOf)).toBe(
      "ADA released from hold",
    );
  });

  test("an agent that the app does not know is not announced", () => {
    const known = (agentId: string) => (agentId === "ada" ? "ADA" : null);
    const held = { office: null, agents: [ada] };
    expect(announcementOfChange(held, NO_HOLDS, () => null)).toBeNull();
    expect(announcementOfChange(NO_HOLDS, held, () => null)).toBeNull();
    expect(
      announcementOfChange(held, { office: OFFICE, agents: [] }, known),
    ).toBe("Office on hold. ADA released from hold");
  });

  test("a state that changed nothing announces nothing", () => {
    const held = { office: OFFICE, agents: [ada] };
    expect(announcementOfChange(held, held, nameOf)).toBeNull();
  });
});

describe("limit rows", () => {
  test("the reports limit is listed after the first four, defaulting to 5 (0015)", () => {
    expect(LIMIT_SETTINGS.at(4)).toEqual({
      key: "limit_reports_per_agent",
      label: "Reports sent by one agent",
      defaultValue: 5,
    });
  });

  test("the secret reads limit is listed before the board limit, defaulting to 20 (0026)", () => {
    expect(LIMIT_SETTINGS.at(-3)).toEqual({
      key: "limit_secret_reads_per_agent",
      label: "Reads of secrets by one agent",
      defaultValue: 20,
    });
  });

  test("the board changes limit is listed before the schedule changes limit, defaulting to 20 (0030)", () => {
    expect(LIMIT_SETTINGS.at(-2)).toEqual({
      key: "limit_board_changes_per_agent",
      label: "Board changes by one agent",
      defaultValue: 20,
    });
  });

  test("the schedule changes limit is listed last, defaulting to 10 per 60 seconds (0035)", () => {
    expect(LIMIT_SETTINGS.at(-1)).toEqual({
      key: "limit_schedule_changes_per_agent",
      label: "Schedule changes by one agent",
      defaultValue: 10,
    });
  });

  test("the schedules per agent limit is a whole number from 1 to 50 (0035)", () => {
    const setting = SCHEDULE_SETTINGS.find(
      (item) => item.key === "limit_schedules_per_agent",
    );
    expect(setting?.defaultValue).toBe(10);
    expect(tempProblem("50", setting as TempSetting)).toBeNull();
    expect(tempProblem("51", setting as TempSetting)).not.toBeNull();
    expect(tempProblem("0", setting as TempSetting)).not.toBeNull();
  });

  test("the agent switch reads on unless it is stored as off (0035)", () => {
    expect(agentsManageSchedulesOf("")).toBe(true);
    expect(agentsManageSchedulesOf("on")).toBe(true);
    expect(agentsManageSchedulesOf("off")).toBe(false);
    expect(agentsManageSchedulesValue(false)).toBe("off");
    expect(agentsManageSchedulesValue(true)).toBe("on");
  });
});

describe("limit values", () => {
  test("whole numbers from 1 to 1000 are limits", () => {
    for (const text of ["1", "10", " 3 ", "1000"]) {
      expect(limitProblem(text)).toBeNull();
    }
  });

  test("zero, negatives, text, fractions, and big numbers are refused with the server's words", () => {
    for (const text of ["0", "-1", "abc", "", "2.5", "1001", "1e3"]) {
      expect(limitProblem(text)).toBe(LIMIT_INVALID_MESSAGE);
    }
    expect(LIMIT_INVALID_MESSAGE).toBe(
      "a limit is a whole number of at least 1 and at most 1000",
    );
  });
});

describe("temp settings", () => {
  const [cap, idle] = TEMP_SETTINGS;

  test("the cap is 1 to 100 and the idle limit 5 to 1440", () => {
    for (const text of ["1", "8", " 100 "])
      expect(tempProblem(text, cap)).toBeNull();
    for (const text of ["0", "101", "2.5", "abc", ""]) {
      expect(tempProblem(text, cap)).toBe(
        "temp_cap is a whole number from 1 to 100",
      );
    }
    for (const text of ["5", "30", "1440"]) {
      expect(tempProblem(text, idle)).toBeNull();
    }
    for (const text of ["4", "1441", "x"]) {
      expect(tempProblem(text, idle)).toBe(
        "temp_idle_minutes is a whole number of minutes from 5 to 1440",
      );
    }
  });

  test("the first refused setting names its label", () => {
    const values = {
      ...Object.fromEntries(
        LIMIT_SETTINGS.map((limit) => [limit.key, String(limit.defaultValue)]),
      ),
      temp_cap: "8",
      temp_idle_minutes: "4",
      schedule_cap: "50",
    };
    expect(firstLimitProblem(values)?.limit.label).toBe(
      "Temp idle limit, minutes",
    );
  });
});

describe("schedule cap setting", () => {
  const [cap] = SCHEDULE_SETTINGS;

  test("the cap is 1 to 200 with the default 50", () => {
    expect(cap.defaultValue).toBe(50);
    for (const text of ["1", "50", " 200 "])
      expect(tempProblem(text, cap)).toBeNull();
    for (const text of ["0", "201", "2.5", "abc", ""]) {
      expect(tempProblem(text, cap)).toBe(
        "schedule_cap is a whole number from 1 to 200",
      );
    }
  });

  test("a refused cap names its label in the first problem", () => {
    const values = {
      ...Object.fromEntries(
        LIMIT_SETTINGS.map((limit) => [limit.key, String(limit.defaultValue)]),
      ),
      temp_cap: "8",
      temp_idle_minutes: "30",
      schedule_cap: "201",
    };
    expect(firstLimitProblem(values)?.limit.label).toBe("Schedule cap");
  });
});

describe("structure settings", () => {
  const [limit] = STRUCTURE_SETTINGS;

  test("the limit row is named, defaults to 20, and takes 1 to 100", () => {
    expect(limit.label).toBe("Structure changes by one agent");
    expect(limit.key).toBe("limit_structure_changes_per_agent");
    expect(limit.defaultValue).toBe(20);
    for (const text of ["1", "20", " 100 "]) {
      expect(tempProblem(text, limit)).toBeNull();
    }
    for (const text of ["0", "101", "2.5", "abc", ""]) {
      expect(tempProblem(text, limit)).toBe(limit.invalidMessage);
    }
  });

  test("a refused structure limit names its label in the first problem", () => {
    const values = {
      ...Object.fromEntries(
        [...LIMIT_SETTINGS, ...TEMP_SETTINGS, ...SCHEDULE_SETTINGS].map(
          (setting) => [setting.key, String(setting.defaultValue)],
        ),
      ),
      [limit.key]: "101",
    };
    expect(firstLimitProblem(values)?.limit.label).toBe(limit.label);
  });

  test("the structure switch reads on unless it is stored as off", () => {
    expect(agentsChangeStructureOf("")).toBe(true);
    expect(agentsChangeStructureOf("on")).toBe(true);
    expect(agentsChangeStructureOf("off")).toBe(false);
    expect(agentsChangeStructureValue(false)).toBe("off");
    expect(agentsChangeStructureValue(true)).toBe("on");
  });
});

describe("memory settings", () => {
  const [limit] = MEMORY_SETTINGS;

  test("the limit of memory writes is named, defaults to 20, and takes 1 to 100 (0100)", () => {
    expect(limit.label).toBe("Memory writes by one agent");
    expect(limit.key).toBe("limit_memory_writes_per_agent");
    expect(limit.defaultValue).toBe(20);
    for (const text of ["1", "20", "100"]) {
      expect(tempProblem(text, limit)).toBeNull();
    }
    for (const text of ["0", "101", "2.5", ""]) {
      expect(tempProblem(text, limit)).toBe(limit.invalidMessage);
    }
  });
});
