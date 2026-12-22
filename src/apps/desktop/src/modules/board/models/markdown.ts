// SPDX-License-Identifier: AGPL-3.0-or-later

import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { gfm } from "micromark-extension-gfm";
import { LINE_BREAKS } from "../../agent";
import { mentionedAgentId } from "./mention";
import { visibleBodyText } from "./visible-body-text";

type Tree = ReturnType<typeof fromMarkdown>;
type SyntaxNode = Tree["children"][number];
type InlineSyntaxNode = Extract<
  SyntaxNode,
  { type: "paragraph" }
>["children"][number];

export type ColumnAlignment = "left" | "right" | "center" | null;

/**
 * The closed set of things the page shows of a body (0090/D3). A new kind of
 * the parser has no place here: it becomes the `text` of its source.
 */
export type PageNode =
  | { type: "text"; value: string }
  | { type: "inlineCode"; value: string }
  // The info string after the opening fence (language and more), or null.
  | { type: "codeBlock"; value: string; info: string | null }
  | { type: "break" }
  | { type: "thematicBreak" }
  | { type: "heading"; depth: 1 | 2 | 3 | 4 | 5 | 6; children: PageNode[] }
  | {
      type: "paragraph" | "emphasis" | "strong" | "strikethrough" | "quote";
      children: PageNode[];
    }
  | { type: "link"; address: string; children: PageNode[] }
  // An agent by its id and the name that the text holds for it.
  | { type: "mention"; agentId: string; name: string }
  | { type: "list"; ordered: boolean; start: number; children: PageNode[] }
  // The marker of a task list item as written (`[ ]`, `[x]`, or `[X]`), or null.
  | { type: "listItem"; marker: string | null; children: PageNode[] }
  // The first row holds the header cells.
  | { type: "table"; align: ColumnAlignment[]; rows: PageNode[][][] };

const ALLOWED_SCHEMES = new Set(["http", "https", "mailto"]);
const SCHEME = /^([a-z][a-z0-9+.-]*):/i;
const WHITESPACE_RUN = /\s+/g;
// A browser drops these inside an address, so a scheme cannot hide behind them.
const IGNORED_INSIDE_ADDRESS = /[\t\n\r]/g;
const CONTROL_OR_SPACE_AT_EDGE = /^[\p{Cc}\s]+|[\p{Cc}\s]+$/gu;
// A bigger nesting shows as the text it was written as: it cannot overflow the
// stack of the renderer.
const MAX_NESTING = 32;
const TASK_MARKER = /^(?:[-*+]|\d+[.)])\s+(\[[ xX]\])/;

function stripIgnoredCharacters(address: string): string {
  return address
    .replace(IGNORED_INSIDE_ADDRESS, "")
    .replace(CONTROL_OR_SPACE_AT_EDGE, "");
}

function hasAllowedScheme(address: string): boolean {
  const scheme = SCHEME.exec(address)?.[1];
  return scheme !== undefined && ALLOWED_SCHEMES.has(scheme.toLowerCase());
}

/**
 * The address a link may use, or null. The parser already decoded character
 * references. A scheme holds no `%`, so an escape such as `%6A` ends the
 * scheme and the address has none: it is refused.
 */
export function allowedAddress(address: string): string | null {
  const stripped = stripIgnoredCharacters(address);
  return hasAllowedScheme(stripped) ? stripped : null;
}

/** The text that a tree was parsed from, and the agents that it mentions. */
interface Source {
  text: string;
  mentionIds: readonly string[];
}

const NAME_SIGN = /^@/;

function mentionNode(
  address: string,
  label: PageNode[],
  source: Source,
): PageNode | null {
  const agentId = mentionedAgentId(address);
  if (agentId === null || !source.mentionIds.includes(agentId)) return null;
  const name = plainTextOf(label).replace(NAME_SIGN, "");
  return { type: "mention", agentId, name };
}

function text(value: string): PageNode {
  return { type: "text", value };
}

function sourceText(
  node: SyntaxNode | InlineSyntaxNode,
  source: Source,
): PageNode {
  const start = node.position?.start.offset;
  const end = node.position?.end.offset;
  if (start === undefined || end === undefined) return text("");
  return text(source.text.slice(start, end));
}

// A single line break shows as a line break (0090/A2).
function textWithBreaks(value: string): PageNode[] {
  return value.split(LINE_BREAKS).flatMap((line, index): PageNode[] => {
    const lineNodes = line === "" ? [] : [text(line)];
    return index === 0 ? lineNodes : [{ type: "break" }, ...lineNodes];
  });
}

function addressNodes(address: string): PageNode[] {
  const allowed = allowedAddress(address);
  return allowed === null
    ? [text(address)]
    : [{ type: "link", address: allowed, children: [text(address)] }];
}

function imageLead(alt: string): string {
  return alt === "" ? "(" : `${alt} (`;
}

/** An image as its text and its address, never as a picture (0090/FR-005). */
export function imageAsText(alt: string, address: string): string {
  return `${imageLead(alt)}${address})`;
}

function imageNodes(alt: string, address: string): PageNode[] {
  return [text(imageLead(alt)), ...addressNodes(address), text(")")];
}

// A link inside a link would call the opener twice for one click, so an inner
// link keeps its children only.
function withoutLinks(nodes: PageNode[]): PageNode[] {
  return nodes.flatMap((node): PageNode[] => {
    if (node.type === "link") return withoutLinks(node.children);
    if (!("children" in node)) return [node];
    return [{ ...node, children: withoutLinks(node.children) } as PageNode];
  });
}

function taskMarkerOf(node: SyntaxNode, source: Source): string | null {
  const start = node.position?.start.offset;
  const end = node.position?.end.offset;
  if (node.type !== "listItem" || node.checked == null) return null;
  if (start === undefined || end === undefined) return null;
  return TASK_MARKER.exec(source.text.slice(start, end))?.[1] ?? null;
}

function codeInfo(
  lang: string | null | undefined,
  meta: string | null | undefined,
) {
  const info = [lang, meta].filter(Boolean).join(" ");
  return info === "" ? null : info;
}

function inlineNodes(nodes: InlineSyntaxNode[], source: Source): PageNode[] {
  return nodes.flatMap((node) => inlineNode(node, source));
}

function inlineNode(node: InlineSyntaxNode, source: Source): PageNode[] {
  switch (node.type) {
    case "text":
      return textWithBreaks(node.value);
    case "inlineCode":
      return [{ type: "inlineCode", value: node.value }];
    case "break":
      return [{ type: "break" }];
    case "emphasis":
    case "strong":
      return [
        { type: node.type, children: inlineNodes(node.children, source) },
      ];
    case "delete":
      return [
        { type: "strikethrough", children: inlineNodes(node.children, source) },
      ];
    case "link": {
      const address = allowedAddress(node.url);
      const children = inlineNodes(node.children, source);
      if (address !== null) {
        return [{ type: "link", address, children: withoutLinks(children) }];
      }
      const mention = mentionNode(node.url, children, source);
      if (mention !== null) return [mention];
      // An autolink literal has no position: its children are its text.
      return node.position === undefined
        ? children
        : [sourceText(node, source)];
    }
    case "image":
      return imageNodes(node.alt ?? "", node.url);
    default:
      return [sourceText(node, source)];
  }
}

function blockNodes(
  nodes: SyntaxNode[],
  source: Source,
  depth: number,
): PageNode[] {
  return nodes.map((node) => blockNode(node, source, depth));
}

function blockNode(node: SyntaxNode, source: Source, depth: number): PageNode {
  if (depth >= MAX_NESTING) {
    return { type: "paragraph", children: [sourceText(node, source)] };
  }
  const deeper = depth + 1;
  switch (node.type) {
    case "paragraph":
      return {
        type: "paragraph",
        children: inlineNodes(node.children, source),
      };
    case "heading":
      return {
        type: "heading",
        depth: node.depth,
        children: inlineNodes(node.children, source),
      };
    case "blockquote":
      return {
        type: "quote",
        children: blockNodes(node.children, source, deeper),
      };
    case "code":
      return {
        type: "codeBlock",
        value: node.value,
        info: codeInfo(node.lang, node.meta),
      };
    case "thematicBreak":
      return { type: "thematicBreak" };
    case "list":
      return {
        type: "list",
        ordered: node.ordered ?? false,
        start: node.start ?? 1,
        children: blockNodes(node.children, source, deeper),
      };
    case "listItem":
      return {
        type: "listItem",
        marker: taskMarkerOf(node, source),
        children: blockNodes(node.children, source, deeper),
      };
    case "table":
      return {
        type: "table",
        align: node.align ?? [],
        rows: node.children.map((row) =>
          row.children.map((cell) => inlineNodes(cell.children, source)),
        ),
      };
    default:
      return { type: "paragraph", children: [sourceText(node, source)] };
  }
}

/**
 * The page nodes of a syntax tree, from the allowlist of `PageNode` only. The
 * source is the text the tree was parsed from: a node outside the allowlist
 * shows as the text it was written as.
 */
export function toPageNodes(
  tree: Tree,
  text: string,
  mentionIds: readonly string[] = [],
): PageNode[] {
  return blockNodes(tree.children, { text, mentionIds }, 0);
}

/** The page nodes of a body or a comment. Only an id in `mentionIds`, which
 * the office keeps with a comment, makes a mention (0090/D15). */
export function parseMarkdown(
  body: string,
  mentionIds: readonly string[] = [],
): PageNode[] {
  const tree = fromMarkdown(body, {
    extensions: [gfm()],
    mdastExtensions: [gfmFromMarkdown()],
  });
  return toPageNodes(tree, body, mentionIds);
}

function plainText(node: PageNode): string {
  switch (node.type) {
    case "text":
    case "inlineCode":
    case "codeBlock":
      return node.value;
    case "mention":
      return `@${node.name}`;
    case "break":
      return " ";
    case "thematicBreak":
      return "";
    case "table":
      return node.rows.flat().map(plainTextOf).join(" ");
    case "quote":
    case "list":
    case "listItem":
      return node.children.map(plainText).join(" ");
    default:
      return plainTextOf(node.children);
  }
}

function plainTextOf(nodes: PageNode[]): string {
  return nodes.map(plainText).join("");
}

/**
 * The text of a body without its marks, for the card: the text of the blocks
 * joined with spaces, in visible form. A body of marks only gives "".
 */
export function excerpt(body: string): string {
  const joined = parseMarkdown(body).map(plainText).join(" ");
  // Visible form first: `\s` would swallow a byte order mark before its sign.
  return visibleBodyText(joined).replace(WHITESPACE_RUN, " ").trim();
}
