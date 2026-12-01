// SPDX-License-Identifier: AGPL-3.0-or-later

/** Below this floor area height the CEO floor scrolls with the others (D13). */
export const CEO_PIN_MIN_HEIGHT = 500;

/** The width one member column takes, gap included. */
export const MEMBER_COLUMN_WIDTH = 141;
/** The lead office and the gap that separates it from the member columns. */
export const LEAD_OFFICE_WIDTH = 168;
export const LEAD_OFFICE_GAP = 16;
/** The padding of the view and the border and padding of a floor, both sides. */
export const FLOOR_INSET = 82;
/** What a lead office beside the member rows takes before any member column. */
export const LEAD_OFFICE_FIXED_PART =
  FLOOR_INSET + LEAD_OFFICE_WIDTH + LEAD_OFFICE_GAP;

import type { FloorKind } from "./building";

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

function columnsIn(width: number): number {
  return Math.max(1, Math.floor(width / MEMBER_COLUMN_WIDTH));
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

/** Desks per row on a floor of this kind: the No team floor has no lead office. */
export function columnsFor(layout: FloorLayout, kind: FloorKind): number {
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
