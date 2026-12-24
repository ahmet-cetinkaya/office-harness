// SPDX-License-Identifier: AGPL-3.0-or-later

import { marked } from "marked";
import type { FileRead, PreviewKind } from "./file-view";

/** How a file tab shows a markdown or html file (0091/FR-005). */
export type PreviewView = "rendered" | "source";

export const PREVIEW_VIEWS: readonly PreviewView[] = ["rendered", "source"];

/** Each time a tab mounts it shows the rendered file (0039/FR-005, PB-2). */
export const INITIAL_PREVIEW_VIEW: PreviewView = "rendered";

export const PREVIEW_VIEW_GROUP_NAME = "Show the file as";

const PREVIEW_VIEW_LABELS: Record<PreviewView, string> = {
  rendered: "Rendered",
  source: "Source",
};

export function previewViewLabel(view: PreviewView): string {
  return PREVIEW_VIEW_LABELS[view];
}

/** Only a file that renders has a Rendered or Source choice. */
export function hasPreviewChoice(kind: PreviewKind): boolean {
  return kind !== "plain";
}

/** Whether the tab shows the numbered lines of the file instead of its rendering. */
export function showsSourceLines(
  kind: PreviewKind,
  view: PreviewView,
): boolean {
  return kind === "plain" || view === "source";
}

/** The value that Left or Right selects from the current one, or null for another key. */
export function nextPreviewView(
  current: PreviewView,
  key: string,
): PreviewView | null {
  const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1 };
  const step = steps[key];
  if (step === undefined) return null;
  const count = PREVIEW_VIEWS.length;
  const index = PREVIEW_VIEWS.indexOf(current);
  return PREVIEW_VIEWS[(index + step + count) % count];
}

/** How often a shown file tab asks for its file again, for the live preview. */
export const LIVE_INTERVAL_MS = 2_000;

/**
 * The sandbox tokens of the preview frame: none. No script runs, the frame
 * has an opaque origin, and it cannot submit forms, open windows, or
 * navigate the window.
 */
export const PREVIEW_SANDBOX = "";

/**
 * The frame's own content policy, on top of the policy that it inherits from
 * the app: nothing loads, from the network or anywhere else, except inline
 * styles and images embedded as data.
 */
export const PREVIEW_POLICY =
  "default-src 'none'; style-src 'unsafe-inline'; img-src data:; form-action 'none'; base-uri 'none'";

// System colors follow the light or dark scheme of the window without a raw color.
const PREVIEW_STYLE = `
:root { color-scheme: light dark; }
body { margin: 0; padding: 16px 20px; font: 14px/1.6 system-ui, sans-serif; background: Canvas; color: CanvasText; overflow-wrap: anywhere; }
pre, code { font-family: ui-monospace, monospace; font-size: 13px; }
pre { padding: 8px 12px; overflow-x: auto; border: 1px solid GrayText; border-radius: 6px; }
table { border-collapse: collapse; }
th, td { border: 1px solid GrayText; padding: 4px 8px; }
img { max-width: 100%; }
blockquote { margin-left: 0; padding-left: 12px; border-left: 3px solid GrayText; }
`;

/** Keeps the web view from looking up the hosts of ordinary links. */
const NO_LOOKUP_META =
  '<meta http-equiv="x-dns-prefetch-control" content="off">';

const NO_FILTERS_RULE =
  "*,*::before,*::after{-webkit-filter:none!important;filter:none!important;-webkit-backdrop-filter:none!important;backdrop-filter:none!important}";

/**
 * Graphic filters on nested elements can take all the time and memory of the
 * web view, so the frame draws none. An important rule in the first layer wins
 * over most styles of the file; a web view without layers takes the second
 * copy. Not covered: `!important` in the style attribute of an element, and a
 * picture inside the file, which is a document of its own.
 */
const NO_FILTERS_STYLE = `<style>@layer office{${NO_FILTERS_RULE}}${NO_FILTERS_RULE}</style>`;

/**
 * The first base element wins, so every link without its own target opens a
 * window, which the sandbox refuses: a link does nothing (0039 A4).
 */
const PREVIEW_HEAD = `<meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${PREVIEW_POLICY}">${NO_LOOKUP_META}<base target="_blank">${NO_FILTERS_STYLE}`;

/**
 * A link element makes some web views connect to another host (preconnect,
 * dns-prefetch), which the frame's policy does not govern, and a frame in the
 * file can hide one in its `srcdoc`. The policy stops every other use of both,
 * so each becomes a meta element: it draws nothing, needs no end tag, and may
 * stand in the head, so the page around it keeps its shape.
 */
function withoutHostHints(html: string): string {
  return html.replace(/<(\/?)(?:link|iframe)(?=[\s/>])/gi, "<$1meta");
}

/**
 * A click on a link that opens a window makes WebKit connect to its host
 * before the sandbox refuses the window. The first of two equal attributes
 * wins, so an address and a target at the front replace those of the file.
 * A link in a drawing can keep its address in xlink:href.
 */
function withoutLinkTargets(html: string): string {
  return html.replace(
    /<(a|area)(?=[\s/>])/gi,
    "<$1 href=about:blank xlink:href=about:blank target=_blank ",
  );
}

/** The html of a file, changed so that nothing in it reaches another host. */
function withoutHosts(html: string): string {
  return withoutLinkTargets(withoutHostHints(html));
}

/**
 * The styles of the frame do not reach into a shadow root. The first of two
 * equal attributes wins, and this value makes none.
 */
function withoutShadowRoots(html: string): string {
  return html.replace(
    /<template(?=[\s/>])/gi,
    "<template shadowrootmode=none ",
  );
}

/** The html of a file as the frame may hold it. */
function frameContent(html: string): string {
  return withoutShadowRoots(withoutHosts(html));
}

/**
 * The document of the preview frame for an html file. The policy comes
 * first, so the parser puts it in the head before anything of the file.
 */
export function htmlPreviewDocument(html: string): string {
  return `${PREVIEW_HEAD}${frameContent(html)}`;
}

/** The document of the preview frame for a markdown file, rendered as GitHub does. */
export function markdownPreviewDocument(markdown: string): string {
  const body = marked.parse(markdown, { async: false, gfm: true });
  return `<!doctype html><html><head>${PREVIEW_HEAD}<style>${PREVIEW_STYLE}</style></head><body>${frameContent(body)}</body></html>`;
}

/** Whether two reads of one file show the same thing, so a redraw can be skipped. */
export function isSameRead(left: FileRead | null, right: FileRead): boolean {
  return (
    left !== null &&
    left.state === right.state &&
    left.size === right.size &&
    left.content_base64 === right.content_base64
  );
}

/**
 * How many times one frame document may be drawn again after the frame
 * navigated away from it. A file that reloads its own frame would otherwise
 * redraw it without end.
 */
export const MAX_FRAME_REDRAWS = 3;

/**
 * Counts the redraws of the preview frame per document. The returned check
 * says whether the frame may be drawn again, and a new document starts a new
 * count.
 */
export function createFrameRedraws(
  limit: number = MAX_FRAME_REDRAWS,
): (frameDocument: string) => boolean {
  let countedDocument: string | null = null;
  let redraws = 0;
  return (frameDocument) => {
    if (frameDocument !== countedDocument) {
      countedDocument = frameDocument;
      redraws = 0;
    }
    if (redraws >= limit) return false;
    redraws += 1;
    return true;
  };
}
