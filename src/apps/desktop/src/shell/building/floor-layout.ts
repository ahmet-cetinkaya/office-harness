// SPDX-License-Identifier: AGPL-3.0-or-later

import { CEO_PIN_MIN_HEIGHT } from "../layout-mode";

/** The width one member column takes. */
export const MEMBER_COLUMN_WIDTH = 141;
/** The carpet of the lead office, which ends at its glass partition. */
export const LEAD_OFFICE_WIDTH = 207;
/** The member columns that fit the compact CEO floor, which the mockup draws centred. */
export const CEO_FLOOR_COLUMNS = 3;
/** The width of the compact CEO floor. */
export const CEO_FLOOR_WIDTH = CEO_FLOOR_COLUMNS * MEMBER_COLUMN_WIDTH;
/** The padding of the view, both sides. */
export const FLOOR_INSET = 24;
/** What a lead office beside the member rows takes before any member column. */
export const LEAD_OFFICE_FIXED_PART = FLOOR_INSET + LEAD_OFFICE_WIDTH;

import type { Floor, FloorKind } from "./building";

export interface FloorLayoutInput {
  /** The width of the middle region in CSS px. */
  regionWidth: number;
  /** The height of the area in which the floors scroll, in CSS px. */
  floorAreaHeight: number;
}

export interface FloorLayout {
  /** True while the lead office fits beside at least one member column. */
  isLeadBeside: boolean;
  /** Desks per row next to or below a lead office. */
  officeColumns: number;
  /** Desks per row on a floor that has no lead office. */
  openColumns: number;
  isCeoPinned: boolean;
}

/** The desk columns that fit a width, at least one. */
export function columnsIn(
  width: number,
  columnWidth = MEMBER_COLUMN_WIDTH,
): number {
  return Math.max(1, Math.floor(width / columnWidth));
}

/** The layout rules of 0005/FR-003 for one region width and floor area height. */
export function floorLayout(input: FloorLayoutInput): FloorLayout {
  const { regionWidth, floorAreaHeight } = input;
  const openColumns = columnsIn(regionWidth - FLOOR_INSET);
  const isLeadBeside =
    regionWidth >= LEAD_OFFICE_FIXED_PART + MEMBER_COLUMN_WIDTH;
  return {
    isLeadBeside,
    officeColumns: isLeadBeside
      ? columnsIn(regionWidth - LEAD_OFFICE_FIXED_PART)
      : openColumns,
    openColumns,
    isCeoPinned: floorAreaHeight >= CEO_PIN_MIN_HEIGHT,
  };
}

/**
 * True when this floor stays in view while the floor area scrolls. Temps stack
 * in rows below the CEO's office, so a CEO floor with temps is taller than
 * half of the pin height and scrolls with the other floors instead.
 */
export function isFloorPinned(
  layout: FloorLayout,
  floor: Pick<Floor, "kind" | "others">,
): boolean {
  if (floor.kind !== "ceo" || !layout.isCeoPinned) return false;
  return !floor.others.some((desk) => desk.tag === "temp");
}

/**
 * Desks per row on a floor of this kind: the No team floor has no lead
 * office, and the CEO floor is compact, so its office is never beside rows.
 */
export function columnsFor(layout: FloorLayout, kind: FloorKind): number {
  if (kind === "ceo") return Math.min(layout.openColumns, CEO_FLOOR_COLUMNS);
  return kind === "no-team" ? layout.openColumns : layout.officeColumns;
}

/** The member desks cut into rows of at most `columns`, in reading order. */
export function memberRows(
  agentIds: readonly string[],
  columns: number,
): string[][] {
  const rows: string[][] = [];
  for (let start = 0; start < agentIds.length; start += columns) {
    rows.push(agentIds.slice(start, start + columns));
  }
  return rows;
}
