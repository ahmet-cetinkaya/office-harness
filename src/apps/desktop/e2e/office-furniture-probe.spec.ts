// SPDX-License-Identifier: AGPL-3.0-or-later

// 0064/OD-16: the layout names the sizes of the overlay (plate, Needs you
// sign, selected mark, focus mark, floor sign, floor note) as constants, and
// the components keep them as Tailwind classes. This probe lays the places
// that the layout lists over the rectangles that the real overlay takes, in
// every state and at several widths, and fails when a class has outgrown its
// constant. The sleep sign and the mascot are drawn by the scene, not by the
// overlay, so the unit specs of the layout guard those two.

import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import type { NeedsYouItem } from "../src/modules/needs-you/models/needs-you";
import type {
  ReservedPlace,
  ReservedPlaceKind,
  ScreenBox,
} from "../src/shell/building/isometric/isometric-layout";
import {
  agentId,
  agentName,
  company,
  deskOf,
} from "./support/building-fixtures";
import { sceneCanvas } from "./support/isometric-fixtures";
import { agent, openWindow, searchField } from "./support/window-fixtures";

/** A rectangle may reach this far past a place: subpixel layout and rounding. */
const SLACK_PX = 0.5;
/**
 * Tall enough that the whole building shows, so that no scroll moves the
 * pinned CEO floor against the rest and every rectangle keeps its place.
 */
const WINDOW_HEIGHT = 4000;
/** Windows from the widest to a phone, as CSS px. */
const WINDOW_WIDTHS = [1440, 1000, 700, 360];
const WIDEST_WINDOW = WINDOW_WIDTHS[0];
const MIDDLE_WINDOW = WINDOW_WIDTHS[2];
const LONG_NAME = "A desk name that is far too long for any plate";
const LONG_TEAM_NAME =
  "The team of the very long name that no floor sign can hold in one line";
const FAILED_AGE_MS = 40_000;
const PLACES_SCRIPT = join(
  dirname(fileURLToPath(import.meta.url)),
  "support/furniture-places.ts",
);

type FloorNote = "no-agents" | "no-ceo" | "ceo-outside-choice" | "no-members";

const FLOOR_NOTE_TEXT: Record<FloorNote, string> = {
  "no-agents": "The office has no agents yet.",
  "no-ceo": "The office has no CEO.",
  "ceo-outside-choice": "The CEO is outside the project choice or the search.",
  "no-members": "This team has no members.",
};

/** A rectangle in CSS px from the top left of the building. */
interface Rect {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

interface DeskRects {
  agentId: string;
  art: Rect;
  plate: Rect;
  /** The plate and the outline around it, which the Needs you ring draws. */
  plateWithRing: Rect | null;
  needsYouSign: Rect | null;
  selectedMark: Rect | null;
  /** The four bands of the focus mark, or null while the desk has no focus mark. */
  focusBands: Rect[] | null;
}

interface FloorRects {
  floorId: string;
  sign: Rect;
  note: Rect | null;
}

interface Measured {
  width: number;
  floors: FloorRects[];
  desks: DeskRects[];
}

/** What the layout of the app says about one floor. */
interface LaidFloor {
  id: string;
  reservedPlaces: ReservedPlace[];
  desks: { agentId: string; artBox: ScreenBox }[];
}

interface Office {
  agents: Agent[];
  hierarchy: HierarchyTree;
  needsYou?: NeedsYouItem[];
}

function failedItem(id: string): NeedsYouItem {
  return {
    agent_id: id,
    kind: "failed",
    detail: "the command ended with exit code 2",
    first_event_at: Date.now() - FAILED_AGE_MS,
    latest_at: Date.now() - FAILED_AGE_MS,
    origin_notification_id: null,
    report: null,
  };
}

function boxOf(rect: Rect): ScreenBox {
  return {
    left: rect.left,
    top: rect.top,
    width: rect.right - rect.left,
    height: rect.bottom - rect.top,
  };
}

function holds(place: ScreenBox, rect: Rect): boolean {
  return (
    rect.left >= place.left - SLACK_PX &&
    rect.top >= place.top - SLACK_PX &&
    rect.right <= place.left + place.width + SLACK_PX &&
    rect.bottom <= place.top + place.height + SLACK_PX
  );
}

function placesOf(
  floor: LaidFloor,
  kind: ReservedPlaceKind,
  desk: string | null,
): ReservedPlace[] {
  return floor.reservedPlaces.filter(
    ({ kind: placeKind, agentId: placeDesk }) =>
      placeKind === kind && placeDesk === desk,
  );
}

function expectHeld(places: ReservedPlace[], rect: Rect, what: string): void {
  const isHeld = places.some(({ box }) => holds(box, rect));
  const boxes = JSON.stringify(places.map(({ box }) => box));
  expect(
    isHeld,
    `${what} ${JSON.stringify(rect)} leaves its places ${boxes}`,
  ).toBe(true);
}

/** Reads the rectangles of the overlay, from the top left of the building. */
function measureOverlay(page: Page): Promise<Measured> {
  return page.evaluate(() => {
    const root = document.querySelector("[data-isometric-building]");
    if (root === null) throw new Error("no isometric building");
    const origin = root.getBoundingClientRect();
    const rectOf = (element: Element, outset = 0): Rect => {
      const box = element.getBoundingClientRect();
      return {
        left: box.left - origin.left - outset,
        top: box.top - origin.top - outset,
        right: box.right - origin.left + outset,
        bottom: box.bottom - origin.top + outset,
      };
    };
    const outlineOf = (element: Element): number | null => {
      const style = getComputedStyle(element);
      if (style.outlineStyle === "none") return null;
      return parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    };
    const bandsOf = (button: Element): Rect[] | null => {
      const reach = outlineOf(button);
      if (reach === null) return null;
      const width = parseFloat(getComputedStyle(button).outlineWidth);
      const outer = rectOf(button, reach);
      return [
        { ...outer, bottom: outer.top + width },
        { ...outer, top: outer.bottom - width },
        { ...outer, right: outer.left + width },
        { ...outer, left: outer.right - width },
      ];
    };
    const floors = [...root.querySelectorAll("[data-floor]")].map((group) => {
      const note = group.querySelector(":scope > div.flex-col");
      return {
        floorId: group.getAttribute("data-floor") ?? "",
        sign: rectOf(group.querySelector("h2") as Element),
        note: note === null ? null : rectOf(note),
      };
    });
    const desks = [...root.querySelectorAll("button[data-agent-id]")].map(
      (button) => {
        const plate = button.querySelector(
          ":scope > span:not([data-scene-art])",
        ) as Element;
        const ring = outlineOf(plate);
        const sign = button.querySelector("[data-scene-art] > span");
        const mark = button.querySelector("[data-mark='selected']");
        return {
          agentId: button.getAttribute("data-agent-id") ?? "",
          art: rectOf(button.querySelector("[data-scene-art]") as Element),
          plate: rectOf(plate),
          plateWithRing: ring === null ? null : rectOf(plate, ring),
          needsYouSign: sign === null ? null : rectOf(sign),
          selectedMark: mark === null ? null : rectOf(mark),
          focusBands: bandsOf(button),
        };
      },
    );
    return { width: root.clientWidth, floors, desks };
  });
}

/** The layout of the office at the width that the page measured, made by the app's own code. */
function layoutOfPage(office: Office, width: number, search = ""): LaidFloor[] {
  const output = execFileSync("bun", [PLACES_SCRIPT], {
    input: JSON.stringify({ office, width, search }),
    encoding: "utf8",
  });
  return JSON.parse(output) as LaidFloor[];
}

async function openOffice(page: Page, office: Office): Promise<void> {
  await openWindow(page, {
    agents: office.agents,
    projects: [],
    hierarchy: office.hierarchy,
    needsYou: office.needsYou,
  });
  await expect(sceneCanvas(page)).toBeVisible();
}

function expectDeskHeld(floor: LaidFloor, id: string, rects: DeskRects): void {
  const plates = placesOf(floor, "plate", id);
  expectHeld(plates, rects.plate, `the plate of ${id}`);
  if (rects.plateWithRing !== null) {
    expectHeld(plates, rects.plateWithRing, `the ring of ${id}`);
  }
  if (rects.needsYouSign !== null) {
    const places = placesOf(floor, "needs-you-sign", id);
    expectHeld(places, rects.needsYouSign, `the Needs you sign of ${id}`);
  }
  if (rects.selectedMark !== null) {
    const places = placesOf(floor, "selected-mark", id);
    expectHeld(places, rects.selectedMark, `the selected mark of ${id}`);
  }
  for (const band of rects.focusBands ?? []) {
    const places = placesOf(floor, "focus-mark", id);
    expectHeld(places, band, `the focus mark of ${id}`);
  }
}

/** Every rectangle of the overlay lies inside a place that the layout lists. */
async function expectPlacesHoldOverlay(
  page: Page,
  office: Office,
  search = "",
): Promise<Measured> {
  const measured = await measureOverlay(page);
  const floors = layoutOfPage(office, measured.width, search);
  expect(measured.desks.length).toBe(
    floors.reduce((count, { desks }) => count + desks.length, 0),
  );
  for (const floor of floors) {
    const rects = measured.floors.find(({ floorId }) => floorId === floor.id);
    expect(rects, `floor ${floor.id}`).toBeDefined();
    const signPlaces = placesOf(floor, "floor-sign", null);
    expectHeld(signPlaces, rects!.sign, "the floor sign");
    if (rects!.note !== null) {
      const notePlaces = placesOf(floor, "floor-note", null);
      expectHeld(notePlaces, rects!.note, "the floor note");
    }
    for (const placed of floor.desks) {
      const desk = measured.desks.find(
        (entry) => entry.agentId === placed.agentId,
      );
      expect(desk, `desk ${placed.agentId}`).toBeDefined();
      expect(desk!.art.left).toBeCloseTo(placed.artBox.left, 0);
      expect(desk!.art.top).toBeCloseTo(placed.artBox.top, 0);
      expectDeskHeld(floor, placed.agentId, desk!);
    }
  }
  return measured;
}

/** The office of the probe: a long name on a lead and on a member, and a long team name. */
function longNamesOffice(): Office {
  const shape = company({
    teamSizes: [4, 2, 1],
    looseAgents: 2,
    teamNames: [LONG_TEAM_NAME, "Two", "One"],
  });
  const agents = shape.agents.map((entry, index) =>
    index === 1 || index === 3 ? { ...entry, name: LONG_NAME } : entry,
  );
  return { agents, hierarchy: shape.hierarchy };
}

test.describe("the reserved places hold the real overlay (0064/OD-16, FR-005)", () => {
  for (const width of WINDOW_WIDTHS) {
    test(`at a window ${width} CSS px wide, with long names, a Needs you sign, and a sleeping agent`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: WINDOW_HEIGHT });
      const office = longNamesOffice();
      office.agents = office.agents.map((entry) =>
        entry.id === agentId(5) ? { ...entry, status: "asleep" } : entry,
      );
      office.needsYou = [failedItem(agentId(2)), failedItem(agentId(6))];
      await openOffice(page, office);
      await expect(deskOf(page, agentId(2))).toBeVisible();
      for (const id of [agentId(2), agentId(6)]) {
        await expect(
          deskOf(page, id).locator("[data-sign=bell]"),
        ).toBeVisible();
      }

      const measured = await expectPlacesHoldOverlay(page, office);
      const states = measured.desks.map(({ needsYouSign, plateWithRing }) => [
        needsYouSign,
        plateWithRing,
      ]);
      expect(states.filter(([sign, ring]) => sign && ring)).toHaveLength(2);
    });
  }

  test("a selected desk and a focused desk keep their marks inside their places", async ({
    page,
  }) => {
    await page.setViewportSize({ width: WIDEST_WINDOW, height: WINDOW_HEIGHT });
    const office = longNamesOffice();
    await openOffice(page, office);
    for (const index of [1, 2, 3]) {
      const desk = deskOf(page, agentId(index));
      await expect(desk).toBeVisible();
      await desk.click();
      await expect(desk).toHaveAttribute("aria-current", "true");
      // A key before the focus makes it a keyboard focus, which shows the mark.
      await page.keyboard.press("Shift");
      await desk.focus();
      await expect(desk).toBeFocused();

      const measured = await expectPlacesHoldOverlay(page, office);
      const rects = measured.desks.find(
        (entry) => entry.agentId === agentId(index),
      );
      expect(rects?.selectedMark, "the selected mark shows").not.toBeNull();
      expect(rects?.focusBands, "the focus mark shows").not.toBeNull();
    }
  });

  test("the places fit the overlay closely: the widest plate, the sign, and the mark", async ({
    page,
  }) => {
    await page.setViewportSize({ width: WIDEST_WINDOW, height: WINDOW_HEIGHT });
    const office = longNamesOffice();
    // Opening a desk answers its Needs you, so another desk keeps the sign.
    const signedId = agentId(1);
    const selectedId = agentId(3);
    office.needsYou = [failedItem(signedId)];
    await openOffice(page, office);
    await expect(
      deskOf(page, signedId).locator("[data-sign=bell]"),
    ).toBeVisible();
    await deskOf(page, selectedId).click();
    await expect(deskOf(page, selectedId)).toHaveAttribute(
      "aria-current",
      "true",
    );

    const measured = await measureOverlay(page);
    const floors = layoutOfPage(office, measured.width);
    const floorOfDesk = (id: string) =>
      floors.find(({ desks }) =>
        desks.some((placed) => placed.agentId === id),
      )!;
    const rectsOf = (id: string) =>
      measured.desks.find((entry) => entry.agentId === id)!;
    const [plate] = placesOf(floorOfDesk(signedId), "plate", signedId);
    const [sign] = placesOf(floorOfDesk(signedId), "needs-you-sign", signedId);
    const [mark] = placesOf(
      floorOfDesk(selectedId),
      "selected-mark",
      selectedId,
    );
    const ring = boxOf(rectsOf(signedId).plateWithRing!);
    const signRect = rectsOf(signedId).needsYouSign!;
    const markRect = rectsOf(selectedId).selectedMark!;
    expect(plate.box.width).toBeCloseTo(ring.width, 0);
    expect(plate.box.height).toBeCloseTo(ring.height, 0);
    expect(sign.box.left).toBeCloseTo(signRect.left, 0);
    expect(sign.box.top).toBeCloseTo(signRect.top, 0);
    expect(mark.box.left).toBeCloseTo(markRect.left, 0);
    expect(mark.box.top).toBeCloseTo(markRect.top, 0);
    expect(mark.box.height).toBeCloseTo(boxOf(markRect).height, 0);
  });

  test("a floor sign with a long team name stays inside its place, ellipsis and all", async ({
    page,
  }) => {
    await page.setViewportSize({ width: MIDDLE_WINDOW, height: WINDOW_HEIGHT });
    const office = longNamesOffice();
    await openOffice(page, office);
    await expect(
      page.getByRole("heading", { name: new RegExp(LONG_TEAM_NAME) }),
    ).toBeVisible();

    const measured = await expectPlacesHoldOverlay(page, office);
    const floor = layoutOfPage(office, measured.width).find(
      ({ id }) => id === "team-1",
    )!;
    const [place] = placesOf(floor, "floor-sign", null);
    const sign = measured.floors.find(({ floorId }) => floorId === floor.id)!;
    expect(boxOf(sign.sign).width).toBeCloseTo(place.box.width, 0);
  });

  const NOTE_CASES: {
    note: FloorNote;
    office: () => Office;
    search?: string;
  }[] = [
    {
      note: "no-agents",
      office: () => ({
        agents: [],
        hierarchy: { ceo: null, teams: [], unassigned: [] },
      }),
    },
    {
      note: "no-ceo",
      office: () => ({
        agents: [agent(agentId(1), agentName(1))],
        hierarchy: { ceo: null, teams: [], unassigned: [] },
      }),
    },
    {
      note: "no-members",
      office: () => company({ teamSizes: [1], looseAgents: 0 }),
    },
    {
      note: "ceo-outside-choice",
      office: () => company({ teamSizes: [3], looseAgents: 0 }),
      search: agentName(2),
    },
  ];

  for (const { note, office: officeOf, search } of NOTE_CASES) {
    test(`the floor note "${note}" and its button stay inside the place of the floor`, async ({
      page,
    }) => {
      await page.setViewportSize({
        width: WIDEST_WINDOW,
        height: WINDOW_HEIGHT,
      });
      const office = officeOf();
      await openOffice(page, office);
      if (search !== undefined) await searchField(page).fill(search);
      await expect(page.getByText(FLOOR_NOTE_TEXT[note])).toBeVisible();

      const measured = await expectPlacesHoldOverlay(page, office, search);
      expect(measured.floors.some(({ note: rect }) => rect !== null)).toBe(
        true,
      );
    });
  }

  test("every floor but the No team floor offers New agent, inside the place of its note", async ({
    page,
  }) => {
    await page.setViewportSize({ width: WIDEST_WINDOW, height: WINDOW_HEIGHT });
    const office = company({ teamSizes: [2, 2], looseAgents: 1 });
    await openOffice(page, office);

    const measured = await expectPlacesHoldOverlay(page, office);
    const floorsWithPlace = measured.floors.filter(
      ({ floorId }) => floorId !== "no-team",
    );
    expect(floorsWithPlace.length).toBeGreaterThan(1);
    for (const { floorId } of floorsWithPlace) {
      await expect(
        page
          .locator(`[data-floor="${floorId}"]`)
          .getByRole("button", { name: "New agent" }),
      ).toBeVisible();
    }
    await page.getByRole("button", { name: "New agent" }).first().click();
    await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
  });

  /**
   * Letter spacing that pushes the text past the width of its place on any
   * font, and that 2 lines still hold: the guard does not depend on the fonts
   * of the machine. The button belongs to the "no-agents" note.
   */
  const WIDENED_NOTES: { note: FloorNote; letterSpacing: string }[] = [
    { note: "no-agents", letterSpacing: "8px" },
    { note: "ceo-outside-choice", letterSpacing: "4px" },
  ];
  const WRAPPED_MIN_HEIGHT_PX = 30;

  for (const { note, letterSpacing } of WIDENED_NOTES) {
    test(`the floor note "${note}" with widened letters wraps and stays inside the place of the floor`, async ({
      page,
    }) => {
      await page.setViewportSize({
        width: WIDEST_WINDOW,
        height: WINDOW_HEIGHT,
      });
      const { office: officeOf, search } = NOTE_CASES.find(
        (entry) => entry.note === note,
      )!;
      const office = officeOf();
      await openOffice(page, office);
      if (search !== undefined) await searchField(page).fill(search);
      const text = page.getByText(FLOOR_NOTE_TEXT[note]);
      await expect(text).toBeVisible();
      await text.evaluate((element, spacing) => {
        element.style.letterSpacing = spacing;
      }, letterSpacing);

      const measured = await measureOverlay(page);
      const noteFloorId = await text.evaluate(
        (element) =>
          element.closest("[data-floor]")?.getAttribute("data-floor") ?? "",
      );
      const withNote = measured.floors.find(
        ({ floorId }) => floorId === noteFloorId,
      )!;
      const floor = layoutOfPage(office, measured.width, search).find(
        ({ id }) => id === withNote.floorId,
      )!;
      expect((await text.boundingBox())!.height).toBeGreaterThan(
        WRAPPED_MIN_HEIGHT_PX,
      );
      expectHeld(
        placesOf(floor, "floor-note", null),
        withNote.note!,
        "the widened floor note with its button",
      );
    });
  }
});
