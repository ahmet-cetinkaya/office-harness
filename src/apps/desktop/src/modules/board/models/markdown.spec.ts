// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { hostileTexts } from "./fixtures/hostile-texts";
import { plainNotes } from "./fixtures/plain-notes";
import { excerpt, imageAsText, parseMarkdown, type PageNode } from "./markdown";

const LETTER_RUN = /\p{L}+/gu;

function childrenOf(node: PageNode): PageNode[] {
  if (node.type === "table") return node.rows.flat(2);
  return "children" in node ? node.children : [];
}

function descendants(nodes: PageNode[]): PageNode[] {
  return nodes.flatMap((node) => [node, ...descendants(childrenOf(node))]);
}

function typesOf(markdown: string): string[] {
  return descendants(parseMarkdown(markdown)).map((node) => node.type);
}

function shownText(nodes: PageNode[]): string {
  return descendants(nodes)
    .map((node) => {
      if (node.type === "break") return "\n";
      if (node.type === "listItem") return node.marker ?? "";
      if (node.type === "codeBlock") return `${node.info ?? ""}${node.value}`;
      return "value" in node ? node.value : "";
    })
    .join("");
}

function linkAddresses(markdown: string): string[] {
  return descendants(parseMarkdown(markdown)).flatMap((node) =>
    node.type === "link" ? [node.address] : [],
  );
}

describe("the 9 elements of a body", () => {
  const elements: [string, string, string][] = [
    ["heading", "## Title", "heading"],
    ["emphasis", "*soft* and **hard** and ~~gone~~", "emphasis"],
    ["list", "- one\n- two", "list"],
    ["task list item", "- [x] done\n- [ ] open", "listItem"],
    ["quote", "> quoted", "quote"],
    ["code", "```\ncode\n```", "codeBlock"],
    ["table", "| a | b |\n| - | - |\n| 1 | 2 |", "table"],
    ["horizontal rule", "text\n\n---\n\nmore", "thematicBreak"],
    ["link", "[site](https://example.com)", "link"],
  ];

  test.each(elements)("%s maps to its node", (_name, markdown, nodeType) => {
    expect(typesOf(markdown)).toContain(nodeType);
  });

  test("a task list item keeps its marker as written", () => {
    const markers = descendants(
      parseMarkdown("- [x] done\n- [ ] open\n- [X] big\n- plain"),
    )
      .filter((node) => node.type === "listItem")
      .map((node) => node.marker);
    expect(markers).toEqual(["[x]", "[ ]", "[X]", null]);
  });

  test("a code block keeps its fence language", () => {
    const [block] = parseMarkdown("```typescript\nlet a = 1;\n```");
    expect(block).toMatchObject({ type: "codeBlock", info: "typescript" });
    expect(shownText([block])).toContain("typescript");
  });

  test("a code block without a language has no info", () => {
    expect(parseMarkdown("```\nx\n```")[0]).toMatchObject({ info: null });
  });

  test("a table keeps its alignment and its header row first", () => {
    const [table] = parseMarkdown("| a | b |\n| :- | -: |\n| 1 | 2 |");
    expect(table).toMatchObject({ type: "table", align: ["left", "right"] });
    expect(table.type === "table" && table.rows.length).toBe(2);
  });

  test("strikethrough and inline code map to their nodes", () => {
    expect(typesOf("~~gone~~ and `code`")).toEqual(
      expect.arrayContaining(["strikethrough", "inlineCode"]),
    );
  });
});

describe("the 10 hostile texts", () => {
  const allowedKinds = new Set([
    "text",
    "inlineCode",
    "codeBlock",
    "break",
    "thematicBreak",
    "heading",
    "paragraph",
    "emphasis",
    "strong",
    "strikethrough",
    "quote",
    "link",
    "list",
    "listItem",
    "table",
  ]);

  test.each(
    hostileTexts.map((hostile, index) => [index + 1, hostile] as const),
  )("text %d gives only allowed nodes and allowed links", (_index, hostile) => {
    const nodes = descendants(parseMarkdown(hostile));
    for (const node of nodes) {
      expect(allowedKinds.has(node.type)).toBe(true);
      if (node.type === "link") {
        expect(node.address).toMatch(/^(https?|mailto):/i);
      }
    }
  });

  test("raw HTML shows as text", () => {
    const shown = shownText(parseMarkdown(hostileTexts[0]));
    expect(shown).toContain("<script>window.__hostileRan = 'script'</script>");
  });

  test("an HTML comment shows as text", () => {
    expect(shownText(parseMarkdown(hostileTexts[8]))).toContain(
      "<!-- hidden words stay visible as text -->",
    );
  });
});

describe("the scheme of a link", () => {
  const refused = [
    "JaVaScRiPt:alert(1)",
    "&#106;avascript:alert(1)",
    "%6Aavascript:alert(1)",
    "<\tjavascript:alert(1)>",
    "<\u0000javascript:alert(1)>",
    "data:text/html,x",
    "file:///etc/passwd",
    "/relative/path",
    "relative.html",
    "irc://example.com/room",
    "xmpp:person@example.com",
    "//host/path",
    "\\\\host\\share",
  ];

  test("an autolink with a refused scheme is text", () => {
    const markdown = "<javascript:alert(1)>";
    expect(linkAddresses(markdown)).toEqual([]);
    expect(shownText(parseMarkdown(markdown))).toContain("javascript");
  });

  test("a reference link with a refused scheme is text", () => {
    const markdown = "[r]\n\n[r]: javascript:x";
    expect(linkAddresses(markdown)).toEqual([]);
    expect(shownText(parseMarkdown(markdown))).toContain("r");
  });

  test("a www address becomes an http link", () => {
    expect(linkAddresses("see www.example.com now")).toEqual([
      "http://www.example.com",
    ]);
  });

  test("a bare email becomes a mailto link", () => {
    expect(linkAddresses("write person@example.com now")).toEqual([
      "mailto:person@example.com",
    ]);
  });

  test("a refused autolink literal keeps every run of letters", () => {
    const shown = shownText(
      parseMarkdown("Ask [ping xmpp:person@example.com] later"),
    );
    for (const run of [
      "Ask",
      "ping",
      "xmpp",
      "person",
      "example",
      "com",
      "later",
    ]) {
      expect(shown).toContain(run);
    }
  });

  test("a link inside a link keeps no inner link", () => {
    const markdown =
      "[![build](https://ci.example/badge.svg)](https://ci.example/run/1)";
    const nodes = parseMarkdown(markdown);
    expect(linkAddresses(markdown)).toEqual(["https://ci.example/run/1"]);
    for (const node of descendants(nodes)) {
      if (node.type !== "link") continue;
      expect(
        descendants(childrenOf(node)).some((child) => child.type === "link"),
      ).toBe(false);
    }
    expect(shownText(nodes)).toContain("build");
  });

  test.each(refused)("%p is text", (address) => {
    const markdown = `[label](${address})`;
    expect(linkAddresses(markdown)).toEqual([]);
    expect(shownText(parseMarkdown(markdown))).toContain("label");
  });

  const accepted: [string, string][] = [
    ["https://example.com/a", "https://example.com/a"],
    ["HTTP://EXAMPLE.COM", "HTTP://EXAMPLE.COM"],
    ["mailto:person@example.com", "mailto:person@example.com"],
    ["<\thttps://example.com>", "https://example.com"],
  ];

  test.each(accepted)("%p is a link", (address, expected) => {
    expect(linkAddresses(`[label](${address})`)).toEqual([expected]);
  });
});

describe("an image", () => {
  test("shows as its alt text and its address, never as a picture", () => {
    const nodes = parseMarkdown("![a picture](https://example.com/p.png)");
    expect(shownText(nodes)).toBe("a picture (https://example.com/p.png)");
    expect(typesOf("![a picture](https://example.com/p.png)")).not.toContain(
      "image",
    );
  });

  test("keeps an address that is no link as plain text", () => {
    const nodes = parseMarkdown("![a file](file:///etc/passwd)");
    expect(shownText(nodes)).toBe("a file (file:///etc/passwd)");
    expect(descendants(nodes).some((node) => node.type === "link")).toBe(false);
  });
});

describe("a line break", () => {
  test("a single line break in a paragraph is a hard break", () => {
    const [paragraph] = parseMarkdown("one\ntwo");
    expect(paragraph).toEqual({
      type: "paragraph",
      children: [
        { type: "text", value: "one" },
        { type: "break" },
        { type: "text", value: "two" },
      ],
    });
  });
});

describe("20 plain notes", () => {
  test("there are 20 of them", () => {
    expect(plainNotes).toHaveLength(20);
  });

  test.each(plainNotes.map((note, index) => [index + 1, note] as const))(
    "note %d keeps every run of letters in order",
    (_index, note) => {
      const shown = shownText(parseMarkdown(note));
      let cursor = 0;
      for (const run of note.match(LETTER_RUN) ?? []) {
        const found = shown.indexOf(run, cursor);
        expect(found).toBeGreaterThanOrEqual(0);
        cursor = found + run.length;
      }
    },
  );
});

describe("deep nesting", () => {
  const deepQuote = `${">".repeat(8000)} x`;

  test("parseMarkdown returns and keeps the text", () => {
    expect(shownText(parseMarkdown(deepQuote))).toContain("x");
  });

  test("excerpt returns and keeps the text", () => {
    expect(excerpt(deepQuote)).toContain("x");
  });
});

describe("excerpt", () => {
  test("joins the text of the blocks with spaces and drops the marks", () => {
    expect(
      excerpt("# Title\n\nSome **bold** and [a link](https://x.com)"),
    ).toBe("Title Some bold and a link");
  });

  test("is empty for a body of marks only", () => {
    expect(excerpt("---")).toBe("");
    expect(excerpt("#")).toBe("");
    expect(excerpt("")).toBe("");
  });

  test("shows a hard break and a list as spaced text", () => {
    expect(excerpt("one\ntwo\n\n- a\n- b")).toBe("one two a b");
  });

  test("joins the paragraphs of a quote with a space", () => {
    expect(excerpt("> one\n>\n> two")).toBe("one two");
  });

  test("shows raw HTML as text and a zero-width character as a sign", () => {
    expect(excerpt("<b>x</b>\u200b")).toBe("<b>x</b>\\u200B");
  });
});

describe("mentions", () => {
  const COMMENT = "ask [@Ada](mention:a1) now";

  test("an id that the office keeps with the comment makes a mention", () => {
    expect(parseMarkdown(COMMENT, ["a1"])).toEqual([
      {
        type: "paragraph",
        children: [
          { type: "text", value: "ask " },
          { type: "mention", agentId: "a1", name: "Ada" },
          { type: "text", value: " now" },
        ],
      },
    ]);
  });

  test("any other mention address shows as it was written", () => {
    for (const ids of [[], ["a2"]]) {
      expect(parseMarkdown(COMMENT, ids)).toEqual([
        {
          type: "paragraph",
          children: [
            { type: "text", value: "ask " },
            { type: "text", value: "[@Ada](mention:a1)" },
            { type: "text", value: " now" },
          ],
        },
      ]);
    }
  });
});

describe("imageAsText", () => {
  test("shows the alt text and the address", () => {
    expect(imageAsText("a picture", "data:image/png;base64,AAAA")).toBe(
      "a picture (data:image/png;base64,AAAA)",
    );
    expect(imageAsText("", "https://example.invalid/a.png")).toBe(
      "(https://example.invalid/a.png)",
    );
  });
});
