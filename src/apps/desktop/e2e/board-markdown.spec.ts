// SPDX-License-Identifier: AGPL-3.0-or-later

// The markdown editor of the card body (0090/FR-004, FR-005, SC-004, SC-005,
// SC-006) in the browser on the mock core: what it keeps, what it refuses,
// and that no text of a body makes it run or load anything.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { fromMarkdown } from "mdast-util-from-markdown";
import { hostileTexts } from "../src/modules/board/models/fixtures/hostile-texts";
import { plainNotes } from "../src/modules/board/models/fixtures/plain-notes";
import {
  keptCards,
  openBoard,
  sentFields,
  titleButton,
  cardPage,
  expectCardRead,
  startDescription,
  keepDescription,
  renameCard,
  descriptionOf,
} from "./support/board-page";
import { PREVIEW_URL } from "./support/preview-address";

const TITLE = "Notes";
const HOSTILE_FLAG = "__hostileRan";
const LETTER_RUN = /\p{L}+/gu;
const ADDED_WORD = "extra";
const FORBIDDEN_ELEMENTS = "script, iframe, object, embed, link, img[src]";
const HOSTILE_ADDRESSES = [
  "javascript:window.__hostileRan='link'",
  "data:text/html,hostile",
  "file:///etc/passwd",
  "/etc/passwd",
  "//evil.example/p",
];
const LINK_BODY = "[good](https://example.com/page) and [bad](/etc/passwd)";
const DATA_IMAGE =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

const pageOf = (page: Page): Locator => cardPage(page);
const editorOf = (card: Locator): Locator =>
  card.getByRole("textbox", { name: "Description" });

async function openEditor(
  page: Page,
  note: string,
  title = TITLE,
): Promise<{ card: Locator; editor: Locator }> {
  await openBoard(page, [{ title, status: "todo", note }]);
  await titleButton(page, title).click();
  const card = pageOf(page);
  await expectCardRead(card);
  await startDescription(card);
  const editor = editorOf(card);
  await expect(editor).toBeVisible();
  return { card, editor };
}

async function save(card: Locator): Promise<void> {
  await keepDescription(card);
}

async function keptNote(page: Page): Promise<string> {
  return (await keptCards(page))[0].note;
}

const letterRuns = (text: string): string[] => text.match(LETTER_RUN) ?? [];

function isSubsequence(wanted: string[], actual: string[]): boolean {
  let next = 0;
  for (const run of actual) if (run === wanted[next]) next += 1;
  return next === wanted.length;
}

/** Each run of letters of the text is in the kept text, in order. */
function expectLetterRunsKept(text: string, kept: string): void {
  expect(
    isSubsequence(letterRuns(text), letterRuns(kept)),
    `the kept text is ${JSON.stringify(kept)}`,
  ).toBe(true);
}

type SyntaxNode = ReturnType<typeof fromMarkdown>;

function htmlNodeCount(markdown: string): number {
  const count = (node: SyntaxNode | SyntaxNode["children"][number]): number =>
    (node.type === "html" ? 1 : 0) +
    ("children" in node
      ? node.children.reduce((sum, child) => sum + count(child), 0)
      : 0);
  return count(fromMarkdown(markdown));
}

/** Requests that left the page's own origin, and every file request. */
function recordOutsideRequests(page: Page): string[] {
  const outside: string[] = [];
  page.on("request", (request) => {
    const url = request.url();
    const isOwn = url.startsWith(`${PREVIEW_URL}/`);
    if (!isOwn && !url.startsWith("data:")) outside.push(url);
  });
  return outside;
}

async function pasteInto(
  editor: Locator,
  flavours: Record<string, string>,
  fileName?: string,
): Promise<void> {
  await editor.evaluate(
    (element, { flavours: texts, fileName: name }) => {
      const data = new DataTransfer();
      for (const [type, text] of Object.entries(texts))
        data.setData(type, text);
      if (name !== undefined) {
        data.items.add(new File(["x"], name, { type: "image/png" }));
      }
      element.dispatchEvent(
        new ClipboardEvent("paste", {
          clipboardData: data,
          bubbles: true,
          cancelable: true,
        }),
      );
    },
    { flavours, fileName },
  );
}

test("typing markdown and using the formatting keys keep markdown text (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "");

  await editor.click();
  await page.keyboard.type("intro");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.type("after the blank line");
  await page.keyboard.press("Enter");
  await page.keyboard.type("# Plan");
  await page.keyboard.press("Enter");
  await page.keyboard.type("- first step");
  await page.keyboard.press("Enter");
  await page.keyboard.type("second step");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.type("bold");
  await page.keyboard.press("Shift+Home");
  await page.keyboard.press("Control+b");
  await save(card);

  const note = await keptNote(page);
  expect(note).toContain("# Plan");
  expect(note).toMatch(/^[-*] first step$/m);
  expect(note).toMatch(/^[-*] second step$/m);
  expect(note).toContain("**bold**");
  expect(note).toMatch(/intro\n{2,}after the blank line/);
  expect(note).not.toContain("<");
});

test("opening and closing the editor with no edit sends no body change, and a title-only edit keeps an agent's body byte for byte (0090/SC-004)", async ({
  page,
}) => {
  const body = "  - odd\tbody\n* mixed marks\n\n\n# heading\ntext_with_*stars*";
  const { card, editor } = await openEditor(page, body);
  await expect(editor).toContainText("mixed marks");

  await keepDescription(card);
  expect(await sentFields(page, "board.update")).toHaveLength(0);

  await startDescription(card);
  await expect(editorOf(card)).toContainText("mixed marks");
  await renameCard(card, "Renamed");

  const [sent] = await sentFields(page, "board.update");
  expect(Object.keys(sent)).not.toContain("note");
  expect(await keptNote(page)).toBe(body);
});

test("a body that ends in a code block stays byte for byte after a title-only edit (0090/FR-004)", async ({
  page,
}) => {
  const body = "Run this\n\n```sh\nbun test\n```";
  const { card, editor } = await openEditor(page, body);
  await expect(editor).toContainText("bun test");

  await renameCard(card, "Renamed");

  const [sent] = await sentFields(page, "board.update");
  expect(Object.keys(sent)).not.toContain("note");
  expect(await keptNote(page)).toBe(body);
});

test("a change that the person undoes sends no body change (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "Keep me\n- one");
  await editor.click();
  await page.keyboard.press("Control+Home");
  await page.keyboard.type("x");
  await page.keyboard.press("Backspace");
  await renameCard(card, "Renamed");

  const [sent] = await sentFields(page, "board.update");
  expect(Object.keys(sent)).not.toContain("note");
});

test("the label names the field, and Tab leaves the editor (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "Some text");
  const labelId = await editor.getAttribute("aria-labelledby");
  await expect(card.locator(`[id="${labelId}"]`)).toHaveText("Description");

  await editor.click();
  await page.keyboard.press("Tab");
  expect(
    await page.evaluate(
      () => document.activeElement?.closest(".milkdown") ?? null,
    ),
  ).toBeNull();
  // The description shows as text again once the focus has left it.
  await expect(editor).toHaveCount(0);
});

for (const [index, text] of hostileTexts.entries()) {
  test(`hostile text ${index + 1} in the editor runs nothing, loads nothing, and keeps raw markup as text (0090/SC-005)`, async ({
    page,
  }) => {
    const outside = recordOutsideRequests(page);
    const { editor } = await openEditor(page, text);

    await expect(editor).toContainText("Before");
    await expect(editor.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
    await expect(editor.locator("a[href]")).toHaveCount(0);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );
    expect(outside).toEqual([]);
  });
}

for (const address of HOSTILE_ADDRESSES) {
  test(`the address ${address} is a span in the editor, and a click, a middle click, and a Ctrl+click open nothing and keep the window on its page (0090/SC-005)`, async ({
    page,
  }) => {
    const { editor } = await openEditor(page, `[bad](${address}) and text`);
    const pageUrl = page.url();
    const target = editor.locator(".blocked-link");

    await expect(target).toHaveCount(1);
    await expect(editor).toContainText(`bad (${address})`);
    await expect(editor.locator("a[href]")).toHaveCount(0);
    await expect(editor.locator("[href]")).toHaveCount(0);
    await target.click();
    // A real middle click pastes the system's primary selection on Linux, so
    // the event is sent as it is.
    await target.dispatchEvent("auxclick", { button: 1, bubbles: true });
    await target.click({ modifiers: ["Control"] });

    expect(page.url()).toBe(pageUrl);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );
    const opened = await page.evaluate(() =>
      window.__mockCore.calls.filter(
        (call) => call.command === "open_body_link",
      ),
    );
    expect(opened).toEqual([]);
  });
}

test("an allowed link opens through the core on Ctrl+click and middle click only, and the window keeps its page", async ({
  page,
}) => {
  const { editor } = await openEditor(page, LINK_BODY);
  const pageUrl = page.url();
  const link = editor.locator("a[href]");
  const openedAddresses = () =>
    page.evaluate(() =>
      window.__mockCore.calls
        .filter((call) => call.command === "open_body_link")
        .map((call) => call.args.address),
    );

  await link.click();
  expect(await openedAddresses()).toEqual([]);
  await link.click({ modifiers: ["Control"] });
  await expect.poll(openedAddresses).toEqual(["https://example.com/page"]);
  await link.click({ button: "middle" });
  await expect
    .poll(openedAddresses)
    .toEqual(["https://example.com/page", "https://example.com/page"]);
  expect(page.url()).toBe(pageUrl);
});

test("a data image shows as the text alt (address), never as a picture (0090/FR-005)", async ({
  page,
}) => {
  const outside = recordOutsideRequests(page);
  const { editor } = await openEditor(
    page,
    `Look ![a tiny dot](${DATA_IMAGE}) and ![remote](https://example.invalid/pixel.png)`,
  );

  await expect(editor).toContainText(`a tiny dot (${DATA_IMAGE})`);
  await expect(editor).toContainText(
    "remote (https://example.invalid/pixel.png)",
  );
  await expect(editor.locator("img[src]")).toHaveCount(0);
  await expect(editor.locator("a[href]")).toHaveCount(0);
  expect(outside).toEqual([]);
});

test("a bidirectional and a zero-width character show as signs, and the kept text does not change (0090/FR-005)", async ({
  page,
}) => {
  const body = "Before \u202Egnirts\u202C and a\u200Bb after";
  const { card, editor } = await openEditor(page, body);

  const signs = editor.locator(".hidden-character");
  await expect(signs).toHaveText(["\\u202E", "\\u202C", "\\u200B"]);
  await renameCard(card, "Renamed");
  expect(await keptNote(page)).toBe(body);
});

const roundTripTexts = [...plainNotes, ...hostileTexts];
for (const [index, text] of roundTripTexts.entries()) {
  test(`a one-word edit of text ${index + 1} of ${roundTripTexts.length} keeps every run of letters outside the edit (0090/SC-006)`, async ({
    page,
  }) => {
    const { card, editor } = await openEditor(page, text);
    await expect(
      editor.locator("p, li, h1, h2, h3, pre").first(),
    ).toBeVisible();

    await editor.click();
    // Not the end of the first line: a long line wraps, and its end is then
    // right before the next word. The editor also takes a caret that jumps to
    // the start just after the focus back to where it was.
    await page.keyboard.press("Control+End");
    await page.keyboard.type(` ${ADDED_WORD}`);
    await save(card);

    const kept = await keptNote(page);
    expect(kept).toContain(ADDED_WORD);
    expectLetterRunsKept(text, kept);
  });
}

for (const [index, text] of hostileTexts.entries()) {
  test(`a paste of hostile text ${index + 1} as HTML keeps no HTML element (0090/SC-005)`, async ({
    page,
  }) => {
    const outside = recordOutsideRequests(page);
    const { card, editor } = await openEditor(page, "");

    await editor.click();
    await pasteInto(editor, { "text/html": text });
    await expect(editor.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );

    await save(card);
    const kept = await keptNote(page);
    expect(htmlNodeCount(kept)).toBe(0);
    expectLetterRunsKept(text, kept);
    expect(outside).toEqual([]);
  });
}

test("a picture paste puts nothing into the document and goes to the attachment flow (0090/FR-005)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "Kept text");

  await editor.click();
  await pasteInto(
    editor,
    { "text/html": '<img src="https://example.invalid/a.png">' },
    "a.png",
  );

  await expect
    .poll(async () => (await sentFields(page, "board.attachment.begin")).length)
    .toBe(1);
  await expect(editor.locator("img[src]")).toHaveCount(0);
  await expect(editor).toHaveText("Kept text");
  await save(card);
  expect(await sentFields(page, "board.update")).toHaveLength(0);
});

test("a dropped file puts nothing into the document and goes to the attachment flow (0090/FR-005)", async ({
  page,
}) => {
  const { editor } = await openEditor(page, "Kept text");

  await editor.evaluate((element) => {
    const data = new DataTransfer();
    data.items.add(new File(["x"], "a.png", { type: "image/png" }));
    element.dispatchEvent(
      new DragEvent("drop", {
        dataTransfer: data,
        bubbles: true,
        cancelable: true,
      }),
    );
  });

  await expect
    .poll(async () => (await sentFields(page, "board.attachment.begin")).length)
    .toBe(1);
  await expect(editor.locator("img[src]")).toHaveCount(0);
  await expect(editor).toHaveText("Kept text");
});

const HTML_PASTES = [
  { name: "a plain text with an img", plain: "<img src=x onerror=alert(1)>" },
  {
    name: "a plain text that forms HTML when a tag is cut",
    plain: "<<b></b>script>alert(1)<<b></b>/script>",
  },
  { name: "tag-like text", plain: "use Array<number> here" },
  { name: "a lone line break tag", plain: "a\n\n<br>\n\nb" },
];

for (const { name, plain } of HTML_PASTES) {
  test(`a paste of ${name} keeps no HTML node and every letter (0090/FR-005)`, async ({
    page,
  }) => {
    const { card, editor } = await openEditor(page, "");

    await editor.click();
    await pasteInto(editor, { "text/plain": plain });
    await expect(editor.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
    await save(card);

    const kept = await keptNote(page);
    expect(htmlNodeCount(kept)).toBe(0);
    expectLetterRunsKept(plain, kept);
  });
}

test("a clipboard with HTML and a plain text that holds HTML keeps no HTML node (0090/FR-005)", async ({
  page,
}) => {
  const plain = "Before <script>window.__hostileRan = 1</script> after";
  const { card, editor } = await openEditor(page, "");

  await editor.click();
  await pasteInto(editor, { "text/html": "<p>rich</p>", "text/plain": plain });
  await save(card);

  const kept = await keptNote(page);
  expect(htmlNodeCount(kept)).toBe(0);
  expectLetterRunsKept(plain, kept);
  expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
    false,
  );
});

test("a drop of HTML text keeps no HTML node and every letter (0090/FR-005)", async ({
  page,
}) => {
  const html =
    "<p>Before</p><img src=x onerror=alert(1)><script>run()</script>";
  const { card, editor } = await openEditor(page, "Start");

  await editor.evaluate((element, dropped) => {
    const data = new DataTransfer();
    data.setData("text/html", dropped);
    data.setData("text/plain", dropped);
    const box = element.getBoundingClientRect();
    element.dispatchEvent(
      new DragEvent("drop", {
        dataTransfer: data,
        bubbles: true,
        cancelable: true,
        clientX: box.left + 20,
        clientY: box.top + 10,
      }),
    );
  }, html);
  await expect(editor.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
  await expect(page.locator(".crepe-drop-cursor:visible")).toHaveCount(0);
  await save(card);

  const kept = await keptNote(page);
  expect(htmlNodeCount(kept)).toBe(0);
  expectLetterRunsKept(html, kept);
});

test("tag-like text that is copied in the editor and pasted again stays as it was (0090/FR-005)", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const { card, editor } = await openEditor(page, "");
  const typed = "use Array<number> here";

  await editor.click();
  await page.keyboard.type(typed);
  await page.keyboard.press("Shift+Home");
  await page.keyboard.press("Control+c");
  await page.keyboard.press("End");
  await page.keyboard.press("Control+v");
  await save(card);

  const kept = await keptNote(page);
  expect(htmlNodeCount(kept)).toBe(0);
  expect(kept.replaceAll("\\", "")).toBe(`${typed}${typed}`);
});

test("a paste into a code block keeps the text as it is (0090/FR-005)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "```ts\nlet a = 1;\n```");

  await editor.locator("pre").click();
  await pasteInto(editor, { "text/plain": "Array<T>" });
  await expect(editor.locator("pre")).toContainText("Array<T>");
  await save(card);

  expect(await keptNote(page)).toContain("Array<T>");
});

test("the link tooltip is not in the editor, and no anchor has a target or a blocked address (0090/FR-005)", async ({
  page,
}) => {
  const { editor } = await openEditor(
    page,
    "[x](//evil.example/p) [good](https://example.com/p)",
  );
  const root = page.locator(".milkdown");

  await editor.locator(".blocked-link").hover();
  await editor.locator("a[href]").hover();
  await expect(root.locator(".milkdown-link-preview")).toHaveCount(0);
  await expect(root.locator("a[target]")).toHaveCount(0);
  await expect(root.locator("a[href]")).toHaveCount(1);
  await expect(root.locator("a[href]")).toHaveAttribute(
    "href",
    "https://example.com/p",
  );
});

test("a text that breaks a rule marks the field as invalid and names the message (0090/FR-003)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "");

  await editor.fill("n".repeat(8_193));
  await card.getByRole("button", { name: "Save", exact: true }).click();

  await expect(editor).toHaveAttribute("aria-invalid", "true");
  await expect(editor).toHaveAttribute("aria-describedby", /-failure$/);
  await expect(
    card.getByText(/description must have at most/).first(),
  ).toBeVisible();
});

test("the toolbar formats the selected text as markdown (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "");

  await editor.click();
  await page.keyboard.type("strong");
  await page.keyboard.press("Shift+Home");
  await descriptionOf(card).getByRole("button", { name: "Bold" }).click();
  await save(card);

  expect(await keptNote(page)).toBe("**strong**");
});

test("a body with an ordered list, a table, and a heading stays byte for byte after a title-only edit (0090/SC-004)", async ({
  page,
}) => {
  const body =
    "1. one\n2. two\n\n| a | b |\n| - | - |\n| 1 | <br> |\n\n<br>\n\n# Head";
  const { card, editor } = await openEditor(page, body);

  await editor.getByText("two").click();
  await renameCard(card, "Renamed");

  const [sent] = await sentFields(page, "board.update");
  expect(Object.keys(sent)).not.toContain("note");
  expect(await keptNote(page)).toBe(body);
});

test("a lone line break tag stays in the text after a one-word edit (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(
    page,
    "Step one\n\n<br>\n\nStep two\n\n| a | <br> |\n| - | - |\n| 1 | 2 |",
  );

  await editor.locator("p").first().click();
  await page.keyboard.press("End");
  await page.keyboard.type(" extra");
  await save(card);

  const kept = await keptNote(page);
  expect(kept).toContain("extra");
  expect(kept.match(/<br\s*\/?>/g)).toHaveLength(2);
});

test("a real drag of rich content onto a table cell puts no link, picture, or HTML into the document (0090/FR-005)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(
    page,
    "| a | b |\n| - | - |\n| 1 | 2 |",
  );
  await page.evaluate(() => {
    const source = document.createElement("span");
    source.id = "drag-source";
    source.draggable = true;
    source.textContent = "dragword";
    source.style.cssText = "position:fixed;left:8px;bottom:8px;z-index:99999";
    source.addEventListener("dragstart", (event) => {
      event.dataTransfer?.setData(
        "text/html",
        '<a href="https://example.invalid/x">dragword</a><img src="https://example.invalid/p.png"><span data-type="html" data-value="<u>raw</u>">raw</span>',
      );
      event.dataTransfer?.setData("text/plain", "dragword <u>raw</u>");
    });
    // Inside the description, so that the press leaves the focus there.
    document.querySelector("[data-part='description']")?.append(source);
  });

  const source = await page.locator("#drag-source").boundingBox();
  const cell = await editor.locator("td").first().boundingBox();
  if (source === null || cell === null) throw new Error("nothing to drag");
  await page.mouse.move(source.x + 4, source.y + 4);
  await page.mouse.down();
  await page.mouse.move(cell.x + 10, cell.y + 10, { steps: 12 });
  await page.mouse.move(cell.x + 12, cell.y + 12);
  await page.mouse.up();
  await expect(editor).toContainText("dragword");
  await expect(page.locator(".crepe-drop-cursor:visible")).toHaveCount(0);
  await expect(editor.locator("a[href]")).toHaveCount(0);
  await expect(editor.locator("img[src]")).toHaveCount(0);
  await save(card);

  const kept = await keptNote(page);
  expect(htmlNodeCount(kept)).toBe(0);
  expect(kept).not.toContain("](");
  expect(isSubsequence(["dragword", "raw"], letterRuns(kept))).toBe(true);
});

// A real mouse drag does not start from the row handle in the headless
// browser (no `dragstart` arrives), so the events of the library's own drag
// are sent in order: the library reads its state one frame after `dragstart`.
test("a table row dragged by its handle moves, and the drop inserts no text (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(
    page,
    "| head | other |\n| - | - |\n| rowone | a |\n| rowtwo | b |",
  );

  await editor.getByRole("cell", { name: "rowone" }).hover();
  const target = await editor
    .getByRole("cell", { name: "rowtwo" })
    .boundingBox();
  if (target === null) throw new Error("nothing to drop on");
  await page.evaluate(
    async ([x, y]) => {
      const handle = document.querySelector('[data-role="row-drag-handle"]')!;
      const cell = document.elementFromPoint(x, y)!;
      const data = new DataTransfer();
      const nextFrame = () =>
        new Promise((resolve) => requestAnimationFrame(resolve));
      const fire = (element: Element, type: string) =>
        element.dispatchEvent(
          new DragEvent(type, {
            dataTransfer: data,
            bubbles: true,
            cancelable: true,
            clientX: x,
            clientY: y,
          }),
        );
      fire(handle, "dragstart");
      await nextFrame();
      await nextFrame();
      fire(cell, "dragover");
      await nextFrame();
      fire(cell, "drop");
      fire(handle, "dragend");
    },
    [target.x + 20, target.y + target.height - 4],
  );
  await save(card);

  const kept = await keptNote(page);
  expect(kept.indexOf("rowtwo")).toBeGreaterThan(-1);
  expect(kept.indexOf("rowtwo")).toBeLessThan(kept.indexOf("rowone"));
  expect(letterRuns(kept).sort()).toEqual(
    ["a", "b", "head", "other", "rowone", "rowtwo"].sort(),
  );
  await expect(page.locator(".crepe-drop-cursor:visible")).toHaveCount(0);
});

test("the text of a task item stands beside its marker", async ({ page }) => {
  await openBoard(page, [
    { title: TITLE, status: "todo", note: "- [x] done item\n- [ ] open item" },
  ]);
  await titleButton(page, TITLE).click();

  for (const [marker, text] of [
    ["[x]", "done item"],
    ["[ ]", "open item"],
  ]) {
    const row = pageOf(page).getByRole("listitem").filter({ hasText: text });
    const textElement = await row.getByText(text).elementHandle();
    // Both boxes come from one reading: the comments above load in the
    // meantime and move the description down.
    const [markerBox, textBox] = await row
      .getByText(marker)
      .evaluate(
        (element, other) => [
          element.getBoundingClientRect(),
          other!.getBoundingClientRect(),
        ],
        textElement,
      );
    expect(textBox.left).toBeGreaterThan(markerBox.right);
    expect(Math.abs(textBox.top - markerBox.top)).toBeLessThan(
      markerBox.height / 2,
    );
  }
});

test("a task item counts in a numbered list", async ({ page }) => {
  await openBoard(page, [
    { title: TITLE, status: "todo", note: "1. [x] first\n2. second" },
  ]);
  await titleButton(page, TITLE).click();

  // Only an element with this display value takes a number of the list.
  const items = pageOf(page).locator("ol > li");
  await expect(items).toHaveCount(2);
  for (const item of await items.all()) {
    await expect(item).toHaveCSS("display", "list-item");
  }
});

for (const marker of ["[ ]", "[x]"]) {
  test(`typed task items ${marker} keep every item and every letter (0090/FR-004)`, async ({
    page,
  }) => {
    const { card, editor } = await openEditor(page, "");

    await editor.click();
    await page.keyboard.type(`- ${marker} first task item`);
    await page.keyboard.press("Enter");
    await page.keyboard.type("second task item");
    await save(card);

    const kept = await keptNote(page);
    expect(kept).toMatch(/^[-*] \[[ x]\] first task item$/m);
    expect(kept).toMatch(/^[-*] (\[[ x]\] )?second task item$/m);
  });
}

test("a task item typed after a paragraph keeps the paragraph and both items (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "");

  await editor.click();
  await page.keyboard.type("intro words");
  await page.keyboard.press("Enter");
  await page.keyboard.type("- [ ] one item");
  await page.keyboard.press("Enter");
  await page.keyboard.type("two item");
  await save(card);

  const kept = await keptNote(page);
  expect(kept).toContain("intro words");
  expect(kept).toMatch(/^[-*] \[ \] one item$/m);
  expect(kept).toMatch(/^[-*] (\[ \] )?two item$/m);
});

test("an opened task list keeps both items after a one-word edit (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "- [ ] first\n- [x] second");

  await editor.getByText("first").click();
  await page.keyboard.press("End");
  await page.keyboard.type(" more");
  await save(card);

  const kept = await keptNote(page);
  expect(kept).toMatch(/^[-*] \[ \] first more$/m);
  expect(kept).toMatch(/^[-*] \[x\] second$/m);
});

test("a line break typed in an empty task item keeps the typed text and the editor keeps reporting (0090/FR-004)", async ({
  page,
}) => {
  const failures: string[] = [];
  page.on("pageerror", (error) => failures.push(error.message));
  const { card, editor } = await openEditor(page, "");

  await editor.click();
  await page.keyboard.type("- [ ] ");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("after the break");
  await save(card);

  expect(failures).toEqual([]);
  expect(await keptNote(page)).toContain("after the break");
});

test("a refused link directly followed by an allowed link shows its address outside both anchors (0090/FR-005)", async ({
  page,
}) => {
  const { editor } = await openEditor(
    page,
    "[bad](/etc/passwd)[good](https://example.com/p)",
  );

  await expect(editor.locator("a[href]")).toHaveCount(1);
  await expect(editor.getByText("(/etc/passwd)")).toBeVisible();
  await expect(editor.locator("a[href]").getByText("passwd")).toHaveCount(0);
});

test("an empty task item is saved as a task item and opens as one again (0090/FR-004)", async ({
  page,
}) => {
  const { card, editor } = await openEditor(page, "");

  await editor.click();
  await page.keyboard.type("- [ ] ");
  await save(card);

  expect(await keptNote(page)).toMatch(/^[-*] \[ \] &#x20;$/m);
  await startDescription(card);
  // A bullet item with the literal text "[ ]" is the lost task item.
  const reopened = editorOf(card);
  await expect(reopened.locator("li")).toHaveCount(1);
  await expect(reopened.locator("li .label.bullet")).toHaveCount(0);
  await expect(reopened.getByText("[ ]")).toHaveCount(0);
});
