// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Card } from "./board";

/** A card for a spec; the revision follows the version unless it is given. */
export function card(overrides: Partial<Card> = {}): Card {
  const version = overrides.version ?? 1;
  return {
    id: "c1",
    title: "Fix it",
    status: "todo",
    projectId: null,
    assigneeId: null,
    changer: { kind: "person" },
    seq: 1,
    version,
    revision: overrides.revision ?? version,
    createdAt: null,
    changedAt: null,
    commentCount: 0,
    attachmentCount: 0,
    excerpt: "",
    ...overrides,
  };
}

const WIRE_NAMES: Record<string, string> = {
  projectId: "project_id",
  assigneeId: "assignee_id",
  createdAt: "created_at",
  changedAt: "changed_at",
  commentCount: "comment_count",
  attachmentCount: "attachment_count",
  // A plain excerpt reads back as itself; null sends no start of the body.
  excerpt: "body_start",
};

/** What the server sends for a value that holds cards: the keys of a card in
 * the wire's spelling, all the way down. */
export function toWire(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(toWire);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(
    Object.entries(value).map(([key, member]) => [
      WIRE_NAMES[key] ?? key,
      toWire(member),
    ]),
  );
}
