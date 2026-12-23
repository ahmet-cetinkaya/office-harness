// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { CoreRequestError } from "../../../core/api";
import { createDocumentDrawing, type DocumentView } from "./document-drawing";

const HTML = {
  id: "d1",
  name: "plan.html",
  format: "html" as const,
  size: 4,
  copied_at: 0,
};

function drawingOf(overrides: {
  isNoted?: boolean;
  read?: () => Promise<string>;
  format?: "html" | "markdown";
}) {
  const views: DocumentView[] = [];
  const noted = new Set<string>(overrides.isNoted ? ["d1"] : []);
  const drawing = createDocumentDrawing({
    document: { ...HTML, format: overrides.format ?? "html" },
    read: overrides.read ?? (async () => "<p>a</p>"),
    renderMarkdown: async () => null,
    notes: {
      has: async (id) => noted.has(id),
      set: async (id, isDrawing) => {
        if (isDrawing) noted.add(id);
        else noted.delete(id);
      },
    },
    show: (view) => views.push(view),
  });
  const kinds = () => views.map((view) => view.kind);
  return { drawing, kinds, noted };
}

describe("createDocumentDrawing", () => {
  test("holds the note from before the frame until it has drawn", async () => {
    const { drawing, kinds, noted } = drawingOf({});

    await drawing.start();
    expect(kinds()).toEqual(["loading", "shown"]);
    expect(noted.has("d1")).toBe(true);

    await drawing.drawn();
    expect(noted.has("d1")).toBe(false);
  });

  test("asks first when the last drawing did not end", async () => {
    const { drawing, kinds } = drawingOf({ isNoted: true });

    await drawing.start();
    expect(kinds()).toEqual(["held"]);

    await drawing.draw();
    expect(kinds()).toEqual(["held", "loading", "shown"]);
  });

  test("leaves no note when the window itself ends the drawing", async () => {
    const { drawing, noted } = drawingOf({});

    await drawing.start();
    await drawing.stop();

    expect(noted.has("d1")).toBe(false);
  });

  test("shows nothing after a stop during the read", async () => {
    let finish: (text: string) => void = () => {};
    const { drawing, kinds, noted } = drawingOf({
      read: () => new Promise((resolve) => (finish = resolve)),
    });
    const started = drawing.start();
    await Bun.sleep(0);

    await drawing.stop();
    finish("<p>late</p>");
    await started;

    expect(kinds()).toEqual(["loading"]);
    expect(noted.has("d1")).toBe(false);
  });

  test("says whether the document is missing or cannot be shown", async () => {
    const failing = (code: string) => async () => {
      throw new CoreRequestError(code, "x");
    };
    const missing = drawingOf({ read: failing("not_found") });
    const refused = drawingOf({ read: failing("refused") });
    const tooSlow = drawingOf({ format: "markdown" });

    await missing.drawing.start();
    await refused.drawing.start();
    await tooSlow.drawing.start();

    expect(missing.kinds()).toEqual(["loading", "missing"]);
    expect(refused.kinds()).toEqual(["loading", "failed"]);
    expect(tooSlow.kinds()).toEqual(["loading", "failed"]);
  });
});
