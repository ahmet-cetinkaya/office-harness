// SPDX-License-Identifier: AGPL-3.0-or-later

// Attachments in the card page (0090/FR-010, US7, SC-009) in the browser on the
// mock core: the picker, a drop, and a paste add files in parts; a refused file
// names the file and the rule; an image shows from a data address with no other
// load; text shows as plain text; a PDF opens from a copy of the core or saves;
// a zip only saves; a missing file can be removed; a remove asks first; live
// events and the delete question of the card.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  cardIdOf,
  chooseAction,
  openBoard,
  sentFields,
  titleButton,
  cardPage,
  expectCardRead,
  startDescription,
  keepDescription,
} from "./support/board-page";
import { installMockCore, type BoardAttachmentSeed } from "./support/mock-core";
import { openView } from "./support/navigation";

const TITLE = "Plan the notes";
const LIVE_UPDATE_LIMIT_MS = 2_000;
const PART_BYTES = 524_288;
const TEN_MB = 10_485_760;
const TINY_PNG_BASE64 =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const PNG_SEED: BoardAttachmentSeed = { name: "shot.png" };

const pageOf = (page: Page): Locator => cardPage(page);
const itemsOf = (card: Locator): Locator =>
  card.locator("[data-part='attachment']");
const itemNamed = (card: Locator, name: string): Locator =>
  itemsOf(card).filter({ hasText: name });
const pickerOf = (card: Locator): Locator => card.locator("input[type='file']");

/** Activates the chip of an attachment, which shows the rest of it. */
async function openChip(item: Locator): Promise<Locator> {
  await item.locator("button[aria-expanded]").click();
  return item;
}

async function openCard(
  page: Page,
  attachments: BoardAttachmentSeed[] = [],
  extra: Record<string, unknown> = {},
): Promise<Locator> {
  await openBoard(page, [
    { title: TITLE, status: "todo", attachments, ...extra },
  ]);
  await titleButton(page, TITLE).click();
  const card = pageOf(page);
  await expectCardRead(card);
  return card;
}

/** Opens the card in an app whose core knows the files of the last drop. */
async function openCardOnLinux(
  page: Page,
  droppedFiles: Array<{ name: string; text: string | null }>,
): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    droppedFiles,
    office: { board: [{ title: TITLE, status: "todo", note: "Kept text" }] },
  });
  await page.goto("/");
  await openView(page, "Tasks");
  await titleButton(page, TITLE).click();
  const card = pageOf(page);
  await expectCardRead(card);
  return card;
}

const keptAttachments = async (page: Page) =>
  page.evaluate(
    (id) => window.__mockCore.board.attachments(id),
    await cardIdOf(page, TITLE),
  );

function pngBytes(): Buffer {
  return Buffer.from(TINY_PNG_BASE64, "base64");
}

/** Sends a drop or a paste of one file to the element, as the system does. */
async function sendFile(
  target: Locator,
  kind: "drop" | "paste",
  file: { name: string; type: string; base64: string },
): Promise<void> {
  await target.evaluate(
    (element, spec) => {
      const data = new DataTransfer();
      const bytes = Uint8Array.from(atob(spec.base64), (c) => c.charCodeAt(0));
      data.items.add(new File([bytes], spec.name, { type: spec.type }));
      const options = { bubbles: true, cancelable: true };
      element.dispatchEvent(
        spec.kind === "drop"
          ? new DragEvent("drop", { ...options, dataTransfer: data })
          : new ClipboardEvent("paste", { ...options, clipboardData: data }),
      );
    },
    { ...file, kind },
  );
}

const NO_FILES_TEXT = {
  drop: "The app did not get the dropped file. Drop it again, or use Attach.",
  paste: "This system does not hand files to the app. Use Attach instead.",
};

/** The content of a drop or a paste, by type, as the web view of Linux gave it. */
type Transferred = Record<string, string>;

const WITHHELD_BY_KIND: Record<"drop" | "paste", Transferred> = {
  drop: {
    "text/uri-list": "",
    "text/html": "<a>file:///home/me/note.txt</a>",
  },
  paste: { "text/uri-list": "" },
};

/** Sends a drop or a paste that hands over no file. */
async function sendWithoutFiles(
  target: Locator,
  kind: "drop" | "paste",
  content: Transferred,
): Promise<void> {
  await target.evaluate(
    (element, spec) => {
      const options = { bubbles: true, cancelable: true };
      const [event, field] =
        spec.kind === "drop"
          ? [new DragEvent("drop", options), "dataTransfer"]
          : [new ClipboardEvent("paste", options), "clipboardData"];
      const transfer = {
        types: Object.keys(spec.content),
        files: [],
        items: [],
        getData: (type: string) => spec.content[type] ?? "",
      };
      Object.defineProperty(event, field, { value: transfer });
      element.dispatchEvent(event);
    },
    { kind, content },
  );
}

const PNG_FILE = {
  name: "image.png",
  type: "image/png",
  base64: TINY_PNG_BASE64,
};

/** Requests that left the page's own origin, with those of `data:` left out. */
function recordOutsideRequests(page: Page, ownOrigin: string): string[] {
  const outside: string[] = [];
  page.on("request", (request) => {
    const url = request.url();
    const isOwn = url.startsWith(`${ownOrigin}/`);
    if (!isOwn && !url.startsWith("data:")) outside.push(url);
  });
  return outside;
}

test("a card with no attachment says so and offers the picker (0090/FR-010)", async ({
  page,
}) => {
  const card = await openCard(page);
  await expect(
    card.getByRole("heading", { name: "Attachments" }),
  ).toBeVisible();
  await expect(itemsOf(card)).toHaveCount(0);
  await expect(
    card.getByRole("button", { name: "Attach", exact: true }),
  ).toBeVisible();
});

test("the picker adds a PNG and a log file, listed with name, type, size, author, and time (0090/SC-009)", async ({
  page,
}) => {
  const card = await openCard(page);

  await pickerOf(card).setInputFiles([
    { name: "shot.png", mimeType: "image/png", buffer: pngBytes() },
    {
      name: "run.log",
      mimeType: "text/plain",
      buffer: Buffer.from("line 1\n"),
    },
  ]);

  const items = itemsOf(card);
  await expect(items).toHaveCount(2);
  const png = await openChip(itemNamed(card, "shot.png"));
  await expect(png.locator("[data-part='attachment-kind']")).toHaveText(
    "PNG image",
  );
  await expect(png.locator("[data-part='attachment-size']")).toHaveText(
    `${pngBytes().length} B`,
  );
  await expect(png.locator("[data-part='attachment-author']")).toHaveText(
    "You",
  );
  await expect(png.locator("time")).toHaveText("just now");
  const log = await openChip(itemNamed(card, "run.log"));
  await expect(log.locator("[data-part='attachment-kind']")).toHaveText(
    "Text file",
  );
  expect((await keptAttachments(page)).map((row) => row.name)).toEqual([
    "shot.png",
    "run.log",
  ]);
});

test("a drop adds a file", async ({ page }) => {
  const card = await openCard(page);

  await sendFile(card, "drop", PNG_FILE);

  await expect(itemNamed(card, "image.png")).toBeVisible();
});

for (const kind of ["drop", "paste"] as const) {
  test(`a ${kind} on the description whose files the system withholds says so and writes nothing (0090/FR-010)`, async ({
    page,
  }) => {
    const card = await openCard(page, [], { note: "Kept text" });
    await startDescription(card);
    const editor = card.getByRole("textbox", { name: "Description" });
    await editor.click();

    await sendWithoutFiles(editor, kind, WITHHELD_BY_KIND[kind]);

    await expect(card.getByRole("alert")).toContainText(NO_FILES_TEXT[kind]);
    await expect(editor).toHaveText("Kept text");
    await expect(itemsOf(card)).toHaveCount(0);

    await sendFile(editor, kind, PNG_FILE);
    await expect(itemNamed(card, "image.png")).toBeVisible();
    await expect(card.getByRole("alert")).toHaveCount(0);
  });

  test(`a ${kind} of a web link or of a path as text goes into the description as before`, async ({
    page,
  }) => {
    const card = await openCard(page, [], { note: "Kept text" });
    await startDescription(card);
    const editor = card.getByRole("textbox", { name: "Description" });
    await editor.click();

    await sendWithoutFiles(editor, kind, {
      "text/plain": "https://example.org/page",
      "text/uri-list": "https://example.org/page",
    });
    await expect(editor).toContainText("https://example.org/page");

    await sendWithoutFiles(editor, kind, { "text/plain": "/home/me/note.txt" });
    await expect(editor).toContainText("/home/me/note.txt");
    await expect(card.getByRole("alert")).toHaveCount(0);
  });
}

test("the files that the web view withholds from a drop come from the core, also over a text field (0090/FR-010)", async ({
  page,
}) => {
  const card = await openCardOnLinux(page, [
    { name: "one.txt", text: "one" },
    { name: "folder", text: null },
    { name: "two.log", text: "two" },
  ]);
  await startDescription(card);
  const editor = card.getByRole("textbox", { name: "Description" });

  await sendWithoutFiles(editor, "drop", WITHHELD_BY_KIND.drop);

  await expect(itemNamed(card, "one.txt")).toBeVisible();
  await expect(itemNamed(card, "two.log")).toBeVisible();
  await expect(card.getByRole("alert")).toHaveText([
    /folder: it is not a regular file/,
  ]);
  await expect(editor).toHaveText("Kept text");
});

test("a drop whose files the web view withholds writes nothing into a field outside the card", async ({
  page,
}) => {
  await openCardOnLinux(page, [{ name: "a.txt", text: "a" }]);
  await page.getByRole("button", { name: "New card" }).click();
  const title = page.getByRole("dialog").getByRole("textbox").first();

  const isLeftToTheField = await title.evaluate((field) => {
    const event = new DragEvent("drop", { bubbles: true, cancelable: true });
    const transfer = { types: ["text/uri-list"], files: [], getData: () => "" };
    Object.defineProperty(event, "dataTransfer", { value: transfer });
    return field.dispatchEvent(event);
  });

  expect(isLeftToTheField).toBe(false);
  expect(await keptAttachments(page)).toEqual([]);
});

/** Sends one drag event and tells what the window did with it. */
const sendDrag = (
  target: Locator,
  kind: "dragover" | "drop",
  type: string,
  address = "",
) =>
  target.evaluate(
    (element, spec) => {
      const event = new DragEvent(spec.kind, {
        bubbles: true,
        cancelable: true,
      });
      const transfer = {
        types: [spec.type],
        files: [],
        getData: () => spec.address,
        dropEffect: "copy",
      };
      Object.defineProperty(event, "dataTransfer", { value: transfer });
      const isLeft = element.dispatchEvent(event);
      return { isTaken: !isLeft, dropEffect: transfer.dropEffect };
    },
    { kind, type, address },
  );

for (const { system, platform, isTakenOffField } of [
  { system: "Linux", platform: "Linux x86_64", isTakenOffField: true },
  { system: "macOS", platform: "MacIntel", isTakenOffField: false },
]) {
  test(`a web link can still be dropped into a text field on ${system}, and a file cannot (0104/FR-013)`, async ({
    page,
  }) => {
    await page.addInitScript(
      (value) =>
        Object.defineProperty(navigator, "platform", { get: () => value }),
      platform,
    );
    const link = "https://example.org/page";
    const card = await openCardOnLinux(page, []);

    /** The web view writes a link only when the page leaves it the drag, for
     * which every list reads as empty. */
    const expectLinkLeftAndFileRefused = async (field: Locator) => {
      expect(await sendDrag(field, "dragover", "text/uri-list")).toEqual({
        isTaken: false,
        dropEffect: "copy",
      });
      expect(
        (await sendDrag(field, "drop", "text/uri-list", link)).isTaken,
      ).toBe(false);
      expect((await sendDrag(field, "dragover", "Files")).isTaken).toBe(true);
      expect((await sendDrag(field, "drop", "Files")).isTaken).toBe(true);
    };

    await card.getByRole("heading").getByRole("button").first().click();
    const title = card.getByRole("textbox", { name: "Title" });
    await expectLinkLeftAndFileRefused(title);

    // A field that nobody can type in does not take a drag, so its drop would
    // open the file in the window.
    await title.evaluate(
      (field) => ((field as HTMLInputElement).readOnly = true),
    );
    for (const place of [title, card]) {
      expect((await sendDrag(place, "dragover", "text/uri-list")).isTaken).toBe(
        isTakenOffField,
      );
    }

    await title.press("Escape");
    await page.getByRole("button", { name: "New card" }).click();
    const newTitle = page.getByRole("dialog").getByRole("textbox").first();
    await expectLinkLeftAndFileRefused(newTitle);
    expect(await sendDrag(newTitle, "dragover", "Files")).toEqual({
      isTaken: true,
      dropEffect: "none",
    });
  });
}

test("a pasted image goes to the attachment flow from the comment box and puts nothing in the text (0090/FR-005)", async ({
  page,
}) => {
  const card = await openCard(page);
  const box = card.getByRole("textbox", { name: "Add a comment" });
  await box.click();

  await sendFile(box, "paste", PNG_FILE);

  await expect(itemNamed(card, "image.png")).toBeVisible();
  await expect(box).toHaveText("");
  await expect(card.getByRole("alert")).toHaveCount(0);
  await expect(box.locator("img")).toHaveCount(0);
});

test("a pasted image goes to the attachment flow from the description editor and never into the body", async ({
  page,
}) => {
  const card = await openCard(page, [], { note: "Kept text" });
  await startDescription(card);
  const editor = card.getByRole("textbox", { name: "Description" });
  await editor.click();

  await sendFile(editor, "paste", PNG_FILE);

  await expect
    .poll(() => keptAttachments(page).then((rows) => rows.length))
    .toBe(1);
  await expect(editor).toHaveText("Kept text");
  await expect(editor.locator("img[src]")).toHaveCount(0);
  await keepDescription(card);
  expect(await sentFields(page, "board.update")).toHaveLength(0);
});

test("a refused file names the file and the rule and keeps nothing of it (0090/FR-010)", async ({
  page,
}) => {
  const card = await openCard(page);

  await pickerOf(card).setInputFiles([
    { name: "run.sh", mimeType: "text/x-sh", buffer: Buffer.from("echo hi") },
    {
      name: "huge.log",
      mimeType: "text/plain",
      buffer: Buffer.alloc(TEN_MB + 1),
    },
    { name: "fine.png", mimeType: "image/png", buffer: pngBytes() },
  ]);

  await expect(itemNamed(card, "fine.png")).toBeVisible();
  const alerts = card.getByRole("alert");
  await expect(alerts).toHaveCount(2);
  await expect(alerts.nth(0)).toContainText(
    "run.sh: the type of the file is not allowed",
  );
  await expect(alerts.nth(1)).toContainText(
    "huge.log: the file is larger than 10 MB",
  );
  expect((await keptAttachments(page)).map((row) => row.name)).toEqual([
    "fine.png",
  ]);
  // The refused 10 MB file stopped at its begin, so no part of it went up.
  expect(await sentFields(page, "board.attachment.part")).toHaveLength(1);
});

test("a file with the content of another type is refused after its parts", async ({
  page,
}) => {
  const card = await openCard(page);

  await pickerOf(card).setInputFiles({
    name: "fake.png",
    mimeType: "image/png",
    buffer: Buffer.from("not a png"),
  });

  await expect(card.getByRole("alert")).toContainText(
    "fake.png: the content of the file is not png",
  );
  expect(await keptAttachments(page)).toEqual([]);
});

test("a 10 MB file goes up in parts of at most 512 KiB, in order, and the files of one drop go one after another (0090/D12)", async ({
  page,
}) => {
  const card = await openCard(page);

  await pickerOf(card).setInputFiles([
    {
      name: "big.log",
      mimeType: "text/plain",
      buffer: Buffer.alloc(TEN_MB, "a"),
    },
    { name: "small.log", mimeType: "text/plain", buffer: Buffer.from("x") },
  ]);

  await expect(itemNamed(card, "small.log")).toBeVisible({ timeout: 30_000 });
  const parts = await sentFields(page, "board.attachment.part");
  expect(parts).toHaveLength(TEN_MB / PART_BYTES + 1);
  expect(parts.slice(0, -1).map((part) => part.index)).toEqual(
    Array.from({ length: TEN_MB / PART_BYTES }, (_, index) => index),
  );
  for (const part of parts) {
    expect(Buffer.from(String(part.data), "base64").length).toBeLessThanOrEqual(
      PART_BYTES,
    );
  }
  const order = await page.evaluate(() =>
    window.__mockCore.calls
      .filter(
        (call) =>
          call.command === "send_request" &&
          String(call.args.kind).startsWith("board.attachment."),
      )
      .map((call) => String(call.args.kind).replace("board.attachment.", "")),
  );
  const marks = order.filter((kind) => kind !== "part");
  expect(marks).toEqual(["begin", "finish", "begin", "finish"]);
  expect((await keptAttachments(page))[0].size).toBe(TEN_MB);
});

test("an image shows inside the page from a data address with no other source and no other load (0090/PB-4)", async ({
  page,
  baseURL,
}) => {
  const card = await openCard(page, [PNG_SEED]);
  const outside = recordOutsideRequests(page, baseURL ?? "");

  await (
    await openChip(itemNamed(card, "shot.png"))
  )
    .getByRole("button", { name: /^Show/ })
    .click();

  const image = card.locator("[data-part='attachment-preview'] img");
  await expect(image).toBeVisible();
  const source = await image.getAttribute("src");
  expect(source).toBe(`data:image/png;base64,${TINY_PNG_BASE64}`);
  expect(
    await image.evaluate((element) => element.getAttributeNames()),
  ).toEqual(
    expect.not.arrayContaining(["srcset", "crossorigin", "referrerpolicy"]),
  );
  await expect
    .poll(() =>
      image.evaluate((element: HTMLImageElement) => element.naturalWidth),
    )
    .toBe(1);
  expect(outside).toEqual([]);
  await itemNamed(card, "shot.png")
    .getByRole("button", { name: /^Hide/ })
    .click();
  await expect(image).toHaveCount(0);
});

test("a text file and a markdown file show as plain text in a pre, never rendered and never in a frame (0016/FR-009)", async ({
  page,
}) => {
  const card = await openCard(page, [
    { name: "notes.txt", text: "first line\n<b>not bold</b>\u001b[31m" },
    { name: "readme.md", text: "# Title\n\n[link](https://example.com)" },
  ]);

  await (
    await openChip(itemNamed(card, "notes.txt"))
  )
    .getByRole("button", { name: /^Show/ })
    .click();
  await (
    await openChip(itemNamed(card, "readme.md"))
  )
    .getByRole("button", { name: /^Show/ })
    .click();

  const texts = card.locator("[data-part='attachment-preview'] pre");
  await expect(texts).toHaveCount(2);
  await expect(texts.nth(0)).toContainText("<b>not bold</b>");
  await expect(texts.nth(0)).not.toContainText("\u001b");
  await expect(texts.nth(1)).toHaveText(
    "# Title\n\n[link](https://example.com)",
  );
  await expect(card.locator("iframe")).toHaveCount(0);
  await expect(card.locator("[data-part='attachment-preview'] a")).toHaveCount(
    0,
  );
  await expect(
    card.locator("[data-part='attachment-preview'] h1, b"),
  ).toHaveCount(0);
});

test("a text file over 512 KiB is not read and says why", async ({ page }) => {
  const card = await openCard(page, [
    { name: "big.log", text: "x".repeat(600_000) },
  ]);

  await (
    await openChip(itemNamed(card, "big.log"))
  )
    .getByRole("button", { name: /^Show/ })
    .click();

  await expect(card.locator("[data-part='attachment-preview']")).toContainText(
    "Content over 512 KiB is not shown",
  );
  expect(await sentFields(page, "board.attachment.read")).toHaveLength(0);
});

test("a PDF offers to open with the system program and to save a copy, and opens from the bytes that the core checks (0090/D14)", async ({
  page,
}) => {
  const card = await openCard(page, [{ name: "spec.pdf" }]);
  const item = await openChip(itemNamed(card, "spec.pdf"));
  await expect(item.getByRole("button", { name: /^Show/ })).toHaveCount(0);

  await item
    .getByRole("button", { name: /^Open with the system program/ })
    .click();

  await expect
    .poll(() =>
      page.evaluate(() =>
        window.__mockCore.calls
          .filter((call) => call.command === "open_attachment_copy")
          .map((call) =>
            String.fromCharCode(
              ...(call.args as unknown as Uint8Array).slice(0, 5),
            ),
          ),
      ),
    )
    .toEqual(["%PDF-"]);

  await item.getByRole("button", { name: /^Save a copy/ }).click();

  await expect(item.getByRole("status")).toHaveText("Saved a copy as spec.pdf");
  const saves = await page.evaluate(() =>
    window.__mockCore.calls
      .filter((call) => call.command === "save_attachment_copy")
      .map((call) => call.args),
  );
  expect(saves).toMatchObject([{ fileName: "spec.pdf" }]);
});

test("a refusal of the core to open a PDF shows its text", async ({ page }) => {
  await installRefusingCore(page);
  const card = pageOf(page);
  await (
    await openChip(itemNamed(card, "spec.pdf"))
  )
    .getByRole("button", { name: /^Open with the system program/ })
    .click();
  await expect(card.getByRole("alert")).toContainText(
    "The PDF was not opened. the content is not a PDF",
  );
});

async function installRefusingCore(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    attachmentCopyRefusal: {
      code: "attachment_copy_failed",
      message: "the content is not a PDF",
    },
    office: {
      board: [
        { title: TITLE, status: "todo", attachments: [{ name: "spec.pdf" }] },
      ],
    },
  });
  await page.goto("/");
  await openView(page, "Tasks");
  await titleButton(page, TITLE).click();
  await expectCardRead(pageOf(page));
}

test("a zip file offers only to save a copy", async ({ page }) => {
  const card = await openCard(page, [{ name: "logs.zip" }]);
  const item = await openChip(itemNamed(card, "logs.zip"));

  await expect(
    item.getByRole("button", { name: /^Save a copy/ }),
  ).toBeVisible();
  await expect(item.getByRole("button", { name: /^Show/ })).toHaveCount(0);
  await expect(
    item.getByRole("button", { name: /Open with the system program/ }),
  ).toHaveCount(0);
});

test("a missing file shows missing with Remove and nothing else to open", async ({
  page,
}) => {
  const card = await openCard(page, [{ name: "gone.png", isMissing: true }]);
  const item = itemNamed(card, "gone.png");

  await expect(item.locator("[data-part='attachment-missing']")).toHaveText(
    "missing",
  );
  await openChip(item);
  // The chip and Remove, and nothing to open.
  await expect(item.getByRole("button")).toHaveCount(2);
  await item.getByRole("button", { name: /^Remove/ }).click();
  await item.getByRole("button", { name: "Remove", exact: true }).click();
  await expect(itemsOf(card)).toHaveCount(0);
});

test("a remove asks first, Keep keeps the file, and Remove records it in Activity (0090/FR-010)", async ({
  page,
}) => {
  const card = await openCard(page, [PNG_SEED, { name: "run.log", text: "x" }]);
  const item = await openChip(itemNamed(card, "shot.png"));

  await item.getByRole("button", { name: /^Remove/ }).click();
  const question = card.getByRole("group", {
    name: "Remove the attachment shot.png?",
  });
  await expect(question).toBeVisible();
  await expect(question.getByRole("button", { name: "Keep" })).toBeFocused();
  expect(await sentFields(page, "board.attachment.delete")).toHaveLength(0);
  await question.getByRole("button", { name: "Keep" }).click();
  await expect(itemsOf(card)).toHaveCount(2);

  await item.getByRole("button", { name: /^Remove/ }).click();
  await question.getByRole("button", { name: "Remove", exact: true }).click();

  await expect(itemsOf(card)).toHaveCount(1);
  await expect(
    card.getByRole("button", { name: "Attach", exact: true }),
  ).toBeFocused();
  expect(await sentFields(page, "board.attachment.delete")).toEqual([
    { attachment_id: "attachment-1" },
  ]);
  await expect(card.locator("[data-part='activity']")).toContainText(
    "You removed the attachment shot.png",
  );
});

test("an attachment of an agent shows live within 2 seconds with the agent as author, and a copy shows in Activity (0090/FR-010)", async ({
  page,
}) => {
  const card = await openCard(page);
  const cardId = await cardIdOf(page, TITLE);

  await page.evaluate(
    (id) => window.__mockCore.board.attachAsAgent(id, "Ada", "notes.txt", "hi"),
    cardId,
  );
  await expect(itemNamed(card, "notes.txt")).toBeVisible({
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  await expect(
    (await openChip(itemNamed(card, "notes.txt"))).locator(
      "[data-part='attachment-author']",
    ),
  ).toHaveText("Ada");
  await expect(card.locator("[data-part='activity']")).toContainText(
    "Ada added the attachment notes.txt",
  );

  await page.evaluate(
    (id) => window.__mockCore.board.copyAsAgent(id, "Ada", "notes.txt"),
    cardId,
  );
  await expect(card.locator("[data-part='activity']")).toContainText(
    "Ada got a copy of the attachment notes.txt",
    { timeout: LIVE_UPDATE_LIMIT_MS },
  );
});

test("a name with a control or direction character shows in visible form and never as part of the author", async ({
  page,
}) => {
  const card = await openCard(page, [{ name: "a‮cod.txt", text: "x" }]);
  const item = await openChip(itemsOf(card).first());

  await expect(item.locator("[data-part='attachment-name']")).not.toHaveText(
    /‮/,
  );
  await expect(item.locator("[data-part='attachment-author']")).toHaveText(
    "You",
  );
});

test("the board card counts its attachments, and the delete question names the comments and the attachments (0090/FR-002)", async ({
  page,
}) => {
  const comments = [{ text: "a" }, { text: "b" }, { text: "c" }];
  await openBoard(page, [
    {
      title: TITLE,
      status: "todo",
      comments,
      attachments: [PNG_SEED, { name: "run.log", text: "x" }],
    },
  ]);
  await expect(
    page.locator("[data-part='count']").filter({ hasText: "2 attachments" }),
  ).toBeVisible();

  await chooseAction(page, TITLE, "Delete");

  await expect(
    page
      .getByRole("dialog", { name: `Delete ${TITLE}?` })
      .getByText("The card with its 3 comments and 2 attachments leaves"),
  ).toBeVisible();
});
