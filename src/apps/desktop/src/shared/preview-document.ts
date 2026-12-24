// SPDX-License-Identifier: AGPL-3.0-or-later

// The documents of the isolated preview frame (0039/FR-006, 0107/FR-005).
// Here and not in the files module, because a web worker builds them too.

import { marked } from "marked";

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
th, td { border: 1px solid GrayText; padding: 4px 8px; overflow-wrap: break-word; }
img { max-width: 100%; }
blockquote { margin-left: 0; padding-left: 12px; border-left: 3px solid GrayText; }
`;

const READING_WIDTH_STYLE = "body { max-width: 46rem; margin: 0 auto; }";

/** Keeps the web view from looking up the hosts of ordinary links. */
const NO_LOOKUP_META =
  '<meta http-equiv="x-dns-prefetch-control" content="off">';

const NO_FILTERS =
  "{-webkit-filter:none!important;filter:none!important;-webkit-backdrop-filter:none!important;backdrop-filter:none!important}";
const OF_ELEMENTS = "*";
const OF_GENERATED_CONTENT_TOO = "*,*::before,*::after";
const STYLE_ELEMENT = /<style/i;

/**
 * Graphic filters on nested or large elements can take all the time and memory
 * of the web view, so the frame draws none. An important rule in the first
 * layer wins over most styles of the file; a web view without layers takes the
 * second copy. Not covered: `!important` in the style attribute of an element,
 * and a picture inside the file, which is a document of its own.
 *
 * Only a style element of the file can make generated content, and the rule
 * for it makes a large document clearly slower to draw, so other files go
 * without it.
 */
function noFiltersStyle(content: string): string {
  const targets = STYLE_ELEMENT.test(content)
    ? OF_GENERATED_CONTENT_TOO
    : OF_ELEMENTS;
  const rule = `${targets}${NO_FILTERS}`;
  return `<style>@layer office{${rule}}${rule}</style>`;
}

/**
 * What stands before the content of the file. The first base element wins, so
 * every link without its own target opens a window, which the sandbox refuses:
 * a link does nothing (0039 A4).
 */
function previewHead(content: string): string {
  return `<meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${PREVIEW_POLICY}">${NO_LOOKUP_META}<base target="_blank">${noFiltersStyle(content)}`;
}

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

/**
 * Links, buttons, and fields do nothing in the frame, so Tab passes them: a
 * long report would else hold the keyboard for a stop at each of its links.
 */
function withoutTabStops(html: string): string {
  return html.replace(
    /<(a|area|button|input|select|textarea)(?=[\s/>])/gi,
    "<$1 tabindex=-1",
  );
}

/** The html of a file as the frame may hold it. */
function frameContent(html: string): string {
  return withoutTabStops(withoutShadowRoots(withoutHosts(html)));
}

/**
 * The document of the preview frame for an html file. The policy comes
 * first, so the parser puts it in the head before anything of the file.
 */
export function htmlPreviewDocument(html: string): string {
  const content = frameContent(html);
  return `${previewHead(content)}${content}`;
}

/** The document of the preview frame for a markdown file, rendered as GitHub does. */
export function markdownPreviewDocument(markdown: string): string {
  return markdownDocument(markdown, PREVIEW_STYLE);
}

/** The same document with lines that stay easy to read in a wide frame. */
export function markdownReadingDocument(markdown: string): string {
  return markdownDocument(markdown, `${PREVIEW_STYLE}${READING_WIDTH_STYLE}`);
}

function markdownDocument(markdown: string, style: string): string {
  const body = frameContent(
    marked.parse(markdown, { async: false, gfm: true }),
  );
  return `<!doctype html><html><head>${previewHead(body)}<style>${style}</style></head><body>${body}</body></html>`;
}
