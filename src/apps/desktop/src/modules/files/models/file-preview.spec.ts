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

describe("hints that reach a host", () => {
  test("never reach the frame, also not inside a frame of the file", () => {
    const html = `<link rel="dns-prefetch" href="//a.test"><LINK
rel=preconnect href=//b.test></link>
<iframe srcdoc="&lt;link rel=preconnect href=https://c.test&gt;"></iframe>`;

    for (const frameDocument of [
      htmlPreviewDocument(html),
      markdownPreviewDocument(html),
    ]) {
      expect(frameDocument).not.toMatch(/<\/?(link|iframe)[\s/>]/i);
      expect(frameDocument).toContain(
        '<meta http-equiv="x-dns-prefetch-control" content="off">',
      );
    }
  });
});

describe("links of the file", () => {
  test("get an address of nothing before their own, for every way to write one", () => {
    const links = [
      '<a href="https://a.test/">',
      "<A\nhref=https://a.test/>",
      "<a/href=https://a.test/ target=_top>",
      '<area download href="https://a.test/">',
      '<svg><a xlink:href="https://a.test/"><text>a</text></a></svg>',
    ];

    for (const link of links) {
      for (const frameDocument of [
        htmlPreviewDocument(link),
        markdownPreviewDocument(link),
      ]) {
        expect(frameDocument).toMatch(
          /<(a|area) tabindex=-1 href=about:blank xlink:href=about:blank target=_blank /i,
        );
        expect(frameDocument).not.toMatch(
          /<(a|area)(?! tabindex=-1 href=about:blank)[\s/>]/i,
        );
      }
    }
    expect(markdownPreviewDocument("[a](https://a.test/)")).toContain(
      '<a tabindex=-1 href=about:blank xlink:href=about:blank target=_blank  href="https://a.test/">',
    );
  });

  test("get no address back from an animation of a drawing", () => {
    const animations = [
      '<set attributeName="href" to="https://a.test/"/>',
      "<SET\nattributename=xlink:href to=https://a.test/ />",
      '<animate attributeName="href" values="https://a.test/;https://b.test/"/>',
      "<animate/attributeName=href to=https://a.test/ />",
      '<animateTransform attributeName="href" to="https://a.test/"/>',
    ];

    for (const animation of animations) {
      for (const toDocument of [htmlPreviewDocument, markdownPreviewDocument]) {
        const frameDocument = toDocument(`<div><a>${animation}</a></div>`);
        expect(frameDocument).toMatch(
          /<(set|animate|animateTransform) attributeName=none /i,
        );
        expect(frameDocument).not.toMatch(
          /<(set|animate|animateTransform)(?! attributeName=none )[\s/>]/i,
        );
      }
    }
  });

  test("are not made by the elements of a formula", () => {
    const formulas = [
      '<math href="https://a.test/"><mi>x</mi></math>',
      "<math><mi/HREF = https://a.test/>x</mi></math>",
      "<math><foo title=\"t\"href='https://a.test/'>x</foo></math>",
      '<MATH\n><mrow xlink:href="https://a.test/">x</mrow></MATH>',
      '<math><mi href="&#35;/../https://a.test/">x</mi></math>',
    ];

    for (const formula of formulas) {
      for (const toDocument of [htmlPreviewDocument, markdownPreviewDocument]) {
        const frameDocument = toDocument(`<div>${formula}</div>`);
        expect(frameDocument).toMatch(/data-href\s*=/i);
        expect(frameDocument).not.toMatch(/[\s"'/:]href\s*=/i);
      }
    }
  });

  test("keep the places of the same document beside a formula, and every address without one", () => {
    const drawing = '<svg><use href="#shape"/></svg>';
    const picture = '<svg><image href="data:image/png;base64,AA=="/></svg>';

    expect(htmlPreviewDocument(`<math></math>${drawing}`)).toContain(drawing);
    expect(htmlPreviewDocument(picture)).toContain(picture);
  });

  test("leave other elements that start with the same letter alone", () => {
    expect(htmlPreviewDocument("<article><abbr>a</abbr></article>")).toContain(
      "<article><abbr>a</abbr></article>",
    );
  });
});

describe("Tab in the frame", () => {
  test("passes the links, buttons, and fields of the file", () => {
    for (const name of ["a", "area", "button", "INPUT", "select", "textarea"]) {
      expect(htmlPreviewDocument(`<${name} tabindex=0>`)).toContain(
        `<${name} tabindex=-1`,
      );
    }
  });
});

describe("graphic filters of the file", () => {
  test("are switched off by a rule that stands before every style of the file", () => {
    const style = "<style>p{filter:blur(1px)!important}</style>";

    for (const frameDocument of [
      htmlPreviewDocument(style),
      markdownPreviewDocument(style),
    ]) {
      const ruleStart = frameDocument.indexOf("<style>@layer office{");
      expect(ruleStart).toBeGreaterThan(-1);
      expect(ruleStart).toBe(frameDocument.indexOf("<style>"));
      // Once in the layer, once for a web view without layers.
      expect(frameDocument.split(/[{}]\*\{-webkit-filter/)).toHaveLength(3);
    }
  });

  test("are switched off in each generated box by a rule of its own when the file has a style", () => {
    const boxes = ["::before", "::details-content", "::-webkit-slider-thumb"];

    for (const toDocument of [htmlPreviewDocument, markdownPreviewDocument]) {
      const withStyle = toDocument("<STYLE>p{color:red}</STYLE>");
      const withoutStyle = toDocument("<p>text</p>");
      for (const box of boxes) {
        // A name that a web view does not know must not end another rule.
        expect(withStyle.split(`}${box}{-webkit-filter`)).toHaveLength(3);
        expect(withoutStyle).not.toContain(box);
      }
    }
  });

  test("find no shadow root to hide in", () => {
    const html = `<template shadowrootmode="open">a</template><TEMPLATE\nshadowrootmode=open>b</TEMPLATE>`;

    for (const frameDocument of [
      htmlPreviewDocument(html),
      markdownPreviewDocument(html),
    ]) {
      expect(frameDocument).not.toMatch(
        /<template(?! shadowrootmode=none )[\s/>]/i,
      );
    }
  });
});
