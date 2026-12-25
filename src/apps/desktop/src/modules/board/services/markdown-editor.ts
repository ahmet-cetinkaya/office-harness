// SPDX-License-Identifier: AGPL-3.0-or-later

import { CrepeBuilder } from "@milkdown/crepe/builder";
import { blockEdit } from "@milkdown/crepe/feature/block-edit";
import { cursor } from "@milkdown/crepe/feature/cursor";
import { listItem } from "@milkdown/crepe/feature/list-item";
import { placeholder } from "@milkdown/crepe/feature/placeholder";
import { table } from "@milkdown/crepe/feature/table";
import {
  editorViewCtx,
  editorViewOptionsCtx,
  parserCtx,
  remarkStringifyOptionsCtx,
  serializerCtx,
  type Editor,
} from "@milkdown/kit/core";
import type { Ctx } from "@milkdown/kit/ctx";
import { indentConfig } from "@milkdown/kit/plugin/indent";
import { uploadConfig } from "@milkdown/kit/plugin/upload";
import { isTextOnlySlice } from "@milkdown/kit/prose";
import {
  Fragment,
  Slice,
  type Node as ProseNode,
} from "@milkdown/kit/prose/model";
import { Plugin, PluginKey, TextSelection } from "@milkdown/kit/prose/state";
import {
  Decoration,
  DecorationSet,
  type EditorView,
} from "@milkdown/kit/prose/view";
import {
  htmlSchema,
  imageSchema,
  linkSchema,
  paragraphSchema,
  remarkPreserveEmptyLinePlugin,
} from "@milkdown/kit/preset/commonmark";
import type { MarkdownNode, SerializerState } from "@milkdown/kit/transformer";
import { $prose } from "@milkdown/kit/utils";
import { allowedAddress, imageAsText } from "../models/markdown";
import type { EditorAction } from "../models/editor-action";
import { isWithoutItsFiles } from "../models/file-transfer";
import { judgePaste, type ClipboardSnapshot } from "../models/markdown-paste";
import { mentionedAgentId, type MentionAgent } from "../models/mention";
import { hiddenCharacters, visibleBodyText } from "../models/visible-body-text";
import { actionKeys, addLink, removeLink, runAction } from "./editor-actions";
import { describeBlockList } from "./editor-block-list";
import {
  insertMention,
  mentionTyping,
  type MentionHooks,
} from "./editor-mentions";
import "@milkdown/crepe/theme/common/prosemirror.css";
import "@milkdown/crepe/theme/common/reset.css";
import "@milkdown/crepe/theme/common/block-edit.css";
import "@milkdown/crepe/theme/common/cursor.css";
import "@milkdown/crepe/theme/common/list-item.css";
import "@milkdown/crepe/theme/common/placeholder.css";
import "@milkdown/crepe/theme/common/table.css";
import "@milkdown/crepe/theme/classic.css";
import "../components/markdown-editor.css";

const BLOCKED_LINK_CLASS = "blocked-link";
const MENTION_CLASS = "mention";
const IMAGE_TEXT_CLASS = "image-text";
const HIDDEN_CHARACTER_CLASS = "hidden-character";
const PLACEHOLDER_TEXT = "Write the description";
const HARD_BREAK_NAME = "hardbreak";
const BLOCKED_ADDRESS_CLASS = "blocked-address";
const SIGNED_CHARACTER_CLASS = "signed-character";
const HTML_NODE_NAME = "html";
const LINK_MARK_NAME = "link";
const TABLE_BLOCK = ".milkdown-table-block";
// ProseMirror marks the HTML of its own copy with this attribute.
const OWN_COPY_MARK = "data-pm-slice";
const NOT_PLAIN_ASCII = /[^\u0020-\u007E]/;
const MIDDLE_BUTTON = 1;
const NO_INDENT = 0;
// The mark that people and agents write most; the library's own is "*".
const BULLET_MARK = "-" as const;

export interface MarkdownEditorOptions {
  root: HTMLElement;
  /** The markdown text that the editor opens with. */
  markdown: string;
  /** The id of the element that names the field. */
  labelledBy: string;
  /** What the empty editor says; the description's own words when left out. */
  placeholder?: string;
  /**
   * The editor of a comment: the same text rules, with no table button and
   * no block menu, which are too large for a box under a list. The markdown
   * schema is the same, so a table that is typed or pasted still reads, saves,
   * and renders as a table.
   */
  isCompact?: boolean;
  /**
   * Called on each change of the document that the person made, with the new
   * markdown, or with null when the document is back to what it was at the
   * opening, so an untouched body is never sent (0090/FR-004).
   */
  onChange: (markdown: string | null) => void;
  /** Called with the files of a paste or a drop from outside, or with none
   * when the system withheld them; none of them goes into the document. */
  onPicture: (files: File[]) => void;
  /** Called with an allowed address that the person activated. */
  onOpenLink: (address: string) => void;
  /** Called with the formatting actions that hold at the selection. */
  onActiveActions: (active: EditorAction[]) => void;
  /** Called when the person asks for a link by its key. */
  onAskLink: () => void;
  /** Called with the active choice of the block list, or null when closed. */
  onActiveBlock: (label: string | null) => void;
  /** Given for a text that can mention agents. */
  mentions?: MentionHooks & {
    /** Tells whether the id is one that this text may show as a mention. */
    isKnown: (agentId: string) => boolean;
  };
}

/** What the attributes of the text box say besides its name. */
export interface FieldState {
  /** The message that refuses the text. */
  errorId?: string;
  /** The open list of agents and its active choice. */
  listId?: string;
  activeOptionId?: string;
}

export interface MarkdownEditor {
  setFieldState: (state: FieldState) => void;
  runAction: (action: Exclude<EditorAction, "link">) => void;
  addLink: (address: string) => void;
  removeLink: () => void;
  insertMention: (agent: MentionAgent) => void;
  /** Moves the caret into the editor. */
  focus: () => void;
  /** False makes the text read-only, as while a comment is sent. */
  setEditable: (isEditable: boolean) => void;
  destroy: () => Promise<void>;
}

// The serializer ends a document with one line feed, which the person never
// typed: a body keeps the text as written.
const FINAL_LINE_FEED = /\n$/;

const withoutFinalLineFeed = (markdown: string): string =>
  markdown.replace(FINAL_LINE_FEED, "");

function snapshotOf(data: DataTransfer | null): ClipboardSnapshot {
  return {
    fileCount: data?.files.length ?? 0,
    isWithoutItsFiles: isWithoutItsFiles(data),
    html: data?.getData("text/html") ?? "",
    plain: data?.getData("text/plain") ?? "",
  };
}

function filesOf(data: DataTransfer | null): File[] {
  return [...(data?.files ?? [])];
}

// Every HTML node becomes the text of its value, so no HTML is kept and no
// text is lost; it is escaped when the document is saved (0090/FR-005).
function withHtmlAsText(node: ProseNode, parent: ProseNode): ProseNode | null {
  if (node.type.name === HTML_NODE_NAME) {
    const value = String(node.attrs.value);
    if (value === "") return null;
    const text = node.type.schema.text(value, node.marks);
    return parent.inlineContent
      ? text
      : node.type.schema.nodes.paragraph.create(null, text);
  }
  if (node.isLeaf) return node;
  return node.copy(childrenWithHtmlAsText(node));
}

function childrenWithHtmlAsText(parent: ProseNode): Fragment {
  const children: ProseNode[] = [];
  parent.content.forEach((child) => {
    const converted = withHtmlAsText(child, parent);
    if (converted !== null) children.push(converted);
  });
  return Fragment.from(children);
}

const isInCodeBlock = (view: EditorView): boolean =>
  view.state.selection.$from.parent.type.spec.code === true;

function insertMarkdown(ctx: Ctx, view: EditorView, markdown: string): void {
  const parsed = ctx.get(parserCtx)(markdown);
  const content = childrenWithHtmlAsText(parsed);
  const isInlineOnly =
    content.childCount === 1 && content.firstChild?.isTextblock === true;
  const openDepth = isInlineOnly ? 1 : 0;
  const slice = new Slice(content, openDepth, openDepth);
  view.dispatch(view.state.tr.replaceSelection(slice).scrollIntoView());
}

// A code block keeps the text as it is; any other place reads it as markdown.
function insertText(ctx: Ctx, view: EditorView, text: string): void {
  if (isInCodeBlock(view)) {
    view.dispatch(view.state.tr.insertText(text).scrollIntoView());
    return;
  }
  insertMarkdown(ctx, view, text);
}

// A copy inside the editor comes back as a plain text node, so tag-like text
// such as `Array<number>` goes back as it was.
function ownPlainText(
  clipboard: ClipboardSnapshot,
  slice: Slice,
): ProseNode | false {
  return clipboard.html.includes(OWN_COPY_MARK) && isTextOnlySlice(slice);
}

/**
 * The paste of the editor: it runs before the default paste (research check
 * 4), and a paste and a drop from outside go through the same rules.
 */
function pasteHandler(ctx: Ctx, onPicture: (files: File[]) => void) {
  return (view: EditorView, event: ClipboardEvent, slice: Slice): boolean => {
    const clipboard = snapshotOf(event.clipboardData);
    const verdict = judgePaste(clipboard);
    if (verdict.kind === "text" && verdict.text === "") return false;
    event.preventDefault();
    if (verdict.kind === "picture") {
      onPicture(filesOf(event.clipboardData));
      return true;
    }
    const plainNode = ownPlainText(clipboard, slice);
    if (plainNode !== false && !isInCodeBlock(view)) {
      view.dispatch(
        view.state.tr.replaceSelectionWith(plainNode, true).scrollIntoView(),
      );
    } else {
      insertText(ctx, view, verdict.text);
    }
    return true;
  };
}

function moveCaretToDrop(view: EditorView, event: DragEvent): void {
  const place = view.posAtCoords({ left: event.clientX, top: event.clientY });
  if (place === null) return;
  const caret = TextSelection.near(view.state.doc.resolve(place.pos));
  view.dispatch(view.state.tr.setSelection(caret));
}

function isOpening(event: MouseEvent): boolean {
  const isCtrlClick =
    event.type === "click" && (event.ctrlKey || event.metaKey);
  const isMiddleClick =
    event.type === "auxclick" && event.button === MIDDLE_BUTTON;
  return isCtrlClick || isMiddleClick;
}

/**
 * The window never navigates (0090/FR-005). One listener on the editor root
 * sees every anchor of it, before any handler of the library: it always stops
 * the navigation, and it opens an allowed address on Ctrl or Meta click or on
 * a middle click.
 */
function guardAnchors(
  root: HTMLElement,
  onOpenLink: (address: string) => void,
): () => void {
  const guard = (event: MouseEvent): void => {
    if (!(event.target instanceof Element)) return;
    const anchor = event.target.closest<HTMLAnchorElement>("a[href]");
    if (anchor === null) return;
    event.preventDefault();
    const address = allowedAddress(anchor.getAttribute("href") ?? "");
    if (address !== null && isOpening(event)) onOpenLink(address);
  };
  root.addEventListener("click", guard, true);
  root.addEventListener("auxclick", guard, true);
  return () => {
    root.removeEventListener("click", guard, true);
    root.removeEventListener("auxclick", guard, true);
  };
}

function isOwnMove(view: EditorView, event: DragEvent): boolean {
  const isInTable =
    event.target instanceof Element &&
    event.target.closest(TABLE_BLOCK) !== null;
  return view.dragging !== null && !isInTable;
}

/**
 * A drop is read before anything places it, in the capture phase of the
 * editor root: the table block of the library lets the browser drop into a
 * cell by itself, which would put a link, a picture, or HTML into the
 * document. Only a drag that started in the editor, and does not end in a
 * table, is left to ProseMirror. Any other drop is read like a paste: a file
 * is refused, and text goes in as markdown. Returns the way to remove the
 * listener.
 */
function guardDrops(
  root: HTMLElement,
  view: EditorView,
  ctx: Ctx,
  onPicture: (files: File[]) => void,
): () => void {
  const guard = (event: DragEvent): void => {
    if (isOwnMove(view, event)) return;
    event.preventDefault();
    const verdict = judgePaste(snapshotOf(event.dataTransfer));
    if (verdict.kind === "picture")
      return onPicture(filesOf(event.dataTransfer));
    if (verdict.text === "") return;
    moveCaretToDrop(view, event);
    insertText(ctx, view, verdict.text);
  };
  root.addEventListener("drop", guard, true);
  return () => root.removeEventListener("drop", guard, true);
}

type IsMention = (address: string) => boolean;

function mentionTest(options: MarkdownEditorOptions): IsMention {
  return (address) => {
    const agentId = mentionedAgentId(address);
    return agentId !== null && options.mentions?.isKnown(agentId) === true;
  };
}

// A link makes an anchor only for an allowed address, and a mention of a known
// agent is a marked name; any other address is shown as the text it was
// written as (research check 2).
const safeLinkRendering = (isMention: IsMention) =>
  linkSchema.extendSchema((previous) => (ctx) => {
    const spec = previous(ctx);
    return {
      ...spec,
      toDOM: (mark, isInline) => {
        const address = String(mark.attrs.href);
        if (allowedAddress(address) !== null)
          return spec.toDOM!(mark, isInline);
        const name = isMention(address) ? MENTION_CLASS : BLOCKED_LINK_CLASS;
        return ["span", { class: name }, 0];
      },
    };
  });

// An image is its text and its address, never a picture.
const textImageRendering = imageSchema.extendSchema((previous) => (ctx) => ({
  ...previous(ctx),
  toDOM: (node) => [
    "span",
    { class: IMAGE_TEXT_CLASS },
    visibleBodyText(
      imageAsText(String(node.attrs.alt), String(node.attrs.src)),
    ),
  ],
}));

// An HTML node of an opened body shows its value as text, in visible form.
const visibleHtmlRendering = htmlSchema.extendSchema((previous) => (ctx) => ({
  ...previous(ctx),
  toDOM: (node) => [
    "span",
    { "data-type": HTML_NODE_NAME },
    visibleBodyText(String(node.attrs.value)),
  ],
}));

// A paragraph with no content is written as an empty text, never as the
// `<br />` line of the preset. A node with no children would stop the
// serializer on an empty task list item, and the editor with it. A paragraph
// of only line breaks is the same: the preset drops a last line break, which
// leaves no children.
const isOnlyLineBreaks = (node: ProseNode): boolean => {
  let onlyBreaks = true;
  node.forEach((child) => {
    if (child.type.name !== HARD_BREAK_NAME) onlyBreaks = false;
  });
  return onlyBreaks;
};

// The check of a task item needs content after it to read back as a check
// and the writer would give it a raw space, which the reader trims. An
// encoded space survives, and any other empty paragraph stays empty.
const taskItemGap: MarkdownNode[] = [{ type: "html", value: "&#x20;" }];
const emptyLineChildren = (state: SerializerState): MarkdownNode[] =>
  typeof state.top()?.props.checked === "boolean" ? taskItemGap : [];

const emptyLineAsEmptyText = paragraphSchema.extendSchema(
  (previous) => (ctx) => {
    const spec = previous(ctx);
    return {
      ...spec,
      toMarkdown: {
        ...spec.toMarkdown,
        runner: (state, node) => {
          if (!isOnlyLineBreaks(node)) {
            return spec.toMarkdown.runner(state, node);
          }
          state.addNode("paragraph", emptyLineChildren(state));
        },
      },
    };
  },
);

function hiddenCharacterWidget(sign: string): () => HTMLElement {
  return () => {
    const widget = document.createElement("span");
    widget.className = HIDDEN_CHARACTER_CLASS;
    widget.textContent = sign;
    return widget;
  };
}

// The signs sit beside the kept text as widgets: the document is not changed
// (research check 8). Each signed character is isolated, so a direction
// character does not reorder the text after it.
const hiddenCharacterSigns = $prose(
  () =>
    new Plugin({
      key: new PluginKey("BODY_HIDDEN_CHARACTERS"),
      props: {
        decorations: ({ doc }) => {
          const decorations: Decoration[] = [];
          doc.descendants((node, position) => {
            const text = node.isText ? node.text : undefined;
            if (text === undefined || !NOT_PLAIN_ASCII.test(text)) return;
            for (const { offset, length, sign } of hiddenCharacters(text)) {
              const from = position + offset;
              decorations.push(
                Decoration.widget(from, hiddenCharacterWidget(sign), {
                  side: -1,
                }),
                Decoration.inline(from, from + length, {
                  class: SIGNED_CHARACTER_CLASS,
                }),
              );
            }
          });
          return DecorationSet.create(doc, decorations);
        },
      },
    }),
);

type MarkdownReport = (markdown: string) => void;

function blockedAddressWidget(address: string): () => HTMLElement {
  return () => {
    const widget = document.createElement("span");
    widget.className = BLOCKED_ADDRESS_CLASS;
    widget.textContent = ` (${visibleBodyText(address)})`;
    return widget;
  };
}

const blockedLinkOf = (node: ProseNode, isMention: IsMention) =>
  node.marks.find(
    (mark) =>
      mark.type.name === LINK_MARK_NAME &&
      allowedAddress(String(mark.attrs.href)) === null &&
      !isMention(String(mark.attrs.href)),
  );

// The address of a link that is not made is shown as text after its label,
// as the page shows it; the kept markdown is not changed (0090/FR-005).
const blockedLinkAddresses = (isMention: IsMention) =>
  $prose(
    () =>
      new Plugin({
        key: new PluginKey("BODY_BLOCKED_ADDRESSES"),
        props: {
          decorations: ({ doc }) => {
            const widgets: Decoration[] = [];
            doc.descendants((parent, parentPosition) => {
              if (!parent.isTextblock) return;
              parent.forEach((child, offset, index) => {
                const mark = blockedLinkOf(child, isMention);
                if (mark === undefined) return;
                if (mark.isInSet(parent.maybeChild(index + 1)?.marks ?? [])) {
                  return;
                }
                widgets.push(
                  Decoration.widget(
                    parentPosition + 1 + offset + child.nodeSize,
                    blockedAddressWidget(String(mark.attrs.href)),
                    // No marks, so the address is not drawn inside the next anchor.
                    {
                      side: 1,
                      marks: [],
                      // A key keeps the widget through a transaction, so a
                      // composition in progress is not cut.
                      key: `${BLOCKED_ADDRESS_CLASS}:${String(mark.attrs.href)}`,
                    },
                  ),
                );
              });
              return false;
            });
            return DecorationSet.create(doc, widgets);
          },
        },
      }),
  );

// Called after each update of the view that changed the document, so a save
// made at once after a keystroke still sees the change.
function documentChanges(report: MarkdownReport) {
  return $prose(
    (ctx) =>
      new Plugin({
        key: new PluginKey("BODY_CHANGES"),
        view: () => ({
          update: (view, previous) => {
            if (view.state.doc.eq(previous.doc)) return;
            report(
              withoutFinalLineFeed(ctx.get(serializerCtx)(view.state.doc)),
            );
          },
        }),
      }),
  );
}

function fieldAttributes(
  labelledBy: string,
  { errorId, listId, activeOptionId }: FieldState,
): Record<string, string> {
  const attributes: Record<string, string> = {
    "aria-labelledby": labelledBy,
    "aria-multiline": "true",
  };
  if (errorId !== undefined) {
    attributes["aria-describedby"] = errorId;
    attributes["aria-invalid"] = "true";
  }
  if (listId !== undefined) attributes["aria-controls"] = listId;
  if (activeOptionId !== undefined) {
    attributes["aria-activedescendant"] = activeOptionId;
  }
  return attributes;
}

function bodyRules(options: MarkdownEditorOptions, report: MarkdownReport) {
  const isMention = mentionTest(options);
  return (editor: Editor): void => {
    editor
      .config((ctx) => {
        ctx.update(editorViewOptionsCtx, (previous) => ({
          ...previous,
          attributes: fieldAttributes(options.labelledBy, {}),
          handlePaste: pasteHandler(ctx, options.onPicture),
        }));
        // Tab leaves the editor: the indent shortcut has nothing to insert.
        ctx.update(indentConfig.key, (previous) => ({
          ...previous,
          size: NO_INDENT,
        }));
        ctx.update(remarkStringifyOptionsCtx, (previous) => ({
          ...previous,
          bullet: BULLET_MARK,
        }));
        // Nothing becomes a picture: the editor has no uploader.
        ctx.update(uploadConfig.key, (previous) => ({
          ...previous,
          uploader: async () => [],
        }));
      })
      .use(safeLinkRendering(isMention))
      .use(textImageRendering)
      .use(visibleHtmlRendering)
      .use(emptyLineAsEmptyText)
      .use(hiddenCharacterSigns)
      .use(blockedLinkAddresses(isMention))
      .use(actionKeys(options.onActiveActions, options.onAskLink))
      .use(documentChanges(report));
    if (options.mentions !== undefined) {
      editor.use(mentionTyping(options.mentions));
    }
  };
}

/**
 * The markdown editor of the card body (0090/D6): the Crepe editor with only
 * the features in use, no image block, no math, no link tooltip, no
 * code-block language packs, and nothing that loads from the network.
 */
export async function createMarkdownEditor(
  options: MarkdownEditorOptions,
): Promise<MarkdownEditor> {
  // The first markdown that the editor holds is the baseline: a document
  // that comes back to it is not a change of the body.
  let baseline: string | null = null;
  const report: MarkdownReport = (markdown) => {
    if (baseline === null) return;
    options.onChange(markdown === baseline ? null : markdown);
  };
  const builder = new CrepeBuilder({
    root: options.root,
    defaultValue: options.markdown,
  })
    .addFeature(cursor)
    .addFeature(listItem)
    .addFeature(placeholder, { text: options.placeholder ?? PLACEHOLDER_TEXT });
  const hasBlocks = options.isCompact !== true;
  if (hasBlocks) builder.addFeature(table);
  if (hasBlocks) builder.addFeature(blockEdit);
  builder.addFeature(bodyRules(options, report));
  // A `<br>` alone in a paragraph stays HTML text, as the body wrote it; the
  // preset would fold it into an empty line and lose it on the next save.
  await builder.editor.remove(remarkPreserveEmptyLinePlugin);
  await builder.create();
  baseline = withoutFinalLineFeed(builder.getMarkdown());
  const releaseAnchors = guardAnchors(options.root, options.onOpenLink);
  const releaseDrops = builder.editor.action((ctx) =>
    guardDrops(options.root, ctx.get(editorViewCtx), ctx, options.onPicture),
  );
  const releaseBlockList = describeBlockList(
    options.root,
    options.onActiveBlock,
  );
  return {
    runAction: (action) =>
      builder.editor.action((ctx) => runAction(ctx, action)),
    addLink: (address) => builder.editor.action((ctx) => addLink(ctx, address)),
    removeLink: () => builder.editor.action(removeLink),
    insertMention: (agent) =>
      builder.editor.action((ctx) => insertMention(ctx, agent)),
    focus: () => builder.editor.action((ctx) => ctx.get(editorViewCtx).focus()),
    setEditable: (isEditable) =>
      builder.editor.action((ctx) =>
        ctx.get(editorViewCtx).setProps({ editable: () => isEditable }),
      ),
    setFieldState: (state) =>
      builder.editor.action((ctx) =>
        ctx.get(editorViewCtx).setProps({
          attributes: fieldAttributes(options.labelledBy, state),
        }),
      ),
    destroy: async () => {
      releaseAnchors();
      releaseDrops();
      releaseBlockList();
      await builder.destroy();
    },
  };
}
