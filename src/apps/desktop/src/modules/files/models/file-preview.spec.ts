// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  createFrameRedraws,
  hasPreviewChoice,
  htmlPreviewDocument,
  INITIAL_PREVIEW_VIEW,
  isSameRead,
  MAX_FRAME_REDRAWS,
  markdownPreviewDocument,
  nextPreviewView,
  PREVIEW_POLICY,
  PREVIEW_SANDBOX,
  previewViewLabel,
  showsSourceLines,
} from "./file-preview";
import type { FileRead } from "./file-view";

const POLICY_META = `<meta http-equiv="Content-Security-Policy" content="${PREVIEW_POLICY}">`;

function read(fields: Partial<FileRead> = {}): FileRead {
  return {
    path: "a.md",
    state: "text",
    size: 2,
    content_base64: "aGk=",
    read_at: 1,
    ...fields,
  };
}

describe("the isolated frame", () => {
  test("has no sandbox token, so no script runs and the origin is opaque", () => {
    expect(PREVIEW_SANDBOX).toBe("");
  });

  test("loads nothing but inline styles and data images", () => {
    expect(PREVIEW_POLICY).toContain("default-src 'none'");
    expect(PREVIEW_POLICY).toContain("img-src data:");
    expect(PREVIEW_POLICY).toContain("form-action 'none'");
    expect(PREVIEW_POLICY).not.toContain("script-src");
    expect(PREVIEW_POLICY).not.toContain("http");
  });
});

describe("htmlPreviewDocument", () => {
  test("puts the policy before anything of the file", () => {
    const html =
      '<!doctype html><script>alert(1)</script><img src="https://x.test/a.png">';
    const document = htmlPreviewDocument(html);
    expect(document.indexOf(POLICY_META)).toBeLessThan(document.indexOf(html));
    expect(document.startsWith('<meta charset="utf-8">')).toBe(true);
  });
});

describe("markdownPreviewDocument", () => {
  test("renders markdown as elements, with the policy in the head", () => {
    const document = markdownPreviewDocument(
      "# Title\n\n- one\n\n| a |\n| - |\n| b |",
    );
    expect(document).toContain("<h1>Title</h1>");
    expect(document).toContain("<li>one</li>");
    expect(document).toContain("<td>b</td>");
    expect(document.indexOf(POLICY_META)).toBeLessThan(
      document.indexOf("<body>"),
    );
  });

  test("keeps raw html inside the frame document, where the sandbox holds it", () => {
    const document = markdownPreviewDocument("<script>alert(1)</script>");
    expect(document.indexOf("<script>")).toBeGreaterThan(
      document.indexOf("<body>"),
    );
  });
});

describe("isSameRead", () => {
  test("is true only for the same state, size, and content", () => {
    expect(isSameRead(read(), read({ read_at: 2 }))).toBe(true);
    expect(isSameRead(null, read())).toBe(false);
    expect(isSameRead(read(), read({ content_base64: "aG8=" }))).toBe(false);
    expect(isSameRead(read(), read({ size: 3 }))).toBe(false);
    expect(
      isSameRead(read(), read({ state: "secret", content_base64: null })),
    ).toBe(false);
  });
});

describe("createFrameRedraws", () => {
  test("allows a few redraws of one document, then no more", () => {
    const mayRedraw = createFrameRedraws();
    const answers = Array.from({ length: MAX_FRAME_REDRAWS + 2 }, () =>
      mayRedraw("<p>a</p>"),
    );
    expect(answers).toEqual([
      ...Array<boolean>(MAX_FRAME_REDRAWS).fill(true),
      false,
      false,
    ]);
  });

  test("starts a new count for a new document", () => {
    const mayRedraw = createFrameRedraws(1);
    expect(mayRedraw("<p>a</p>")).toBe(true);
    expect(mayRedraw("<p>a</p>")).toBe(false);
    expect(mayRedraw("<p>b</p>")).toBe(true);
  });
});

describe("Rendered or Source (US3/S5, PB-2)", () => {
  test("a tab opens on Rendered, whatever the last tab showed", () => {
    expect(INITIAL_PREVIEW_VIEW).toBe("rendered");
    expect(previewViewLabel(INITIAL_PREVIEW_VIEW)).toBe("Rendered");
  });

  test("only a markdown or html file has the choice", () => {
    expect(hasPreviewChoice("markdown")).toBe(true);
    expect(hasPreviewChoice("html")).toBe(true);
    expect(hasPreviewChoice("plain")).toBe(false);
  });

  test("Source shows numbered lines and Rendered shows the frame", () => {
    expect(showsSourceLines("markdown", "source")).toBe(true);
    expect(showsSourceLines("html", "source")).toBe(true);
    expect(showsSourceLines("markdown", INITIAL_PREVIEW_VIEW)).toBe(false);
    expect(showsSourceLines("plain", INITIAL_PREVIEW_VIEW)).toBe(true);
  });

  test("Left and Right move between the two values and wrap", () => {
    expect(nextPreviewView("rendered", "ArrowRight")).toBe("source");
    expect(nextPreviewView("source", "ArrowRight")).toBe("rendered");
    expect(nextPreviewView("rendered", "ArrowLeft")).toBe("source");
    expect(nextPreviewView("rendered", "Enter")).toBeNull();
  });
});

describe("link elements", () => {
  test("never reach the frame as link elements", () => {
    const html = `<link rel="dns-prefetch" href="//a.test"><LINK
rel=preconnect href=//b.test></link>`;

    for (const frameDocument of [
      htmlPreviewDocument(html),
      markdownPreviewDocument(html),
    ]) {
      expect(frameDocument).not.toMatch(/<\/?link[\s/>]/i);
    }
  });
});
