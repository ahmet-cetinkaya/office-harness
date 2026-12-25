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
const STYLE_ELEMENT = /<style/i;

/** The boxes that `*` does not reach and that a style element can filter. */
const GENERATED_BOXES = [
  "::before",
  "::after",
  "::details-content",
  "::details-content::before",
  "::details-content::after",
  "::file-selector-button",
  "::placeholder",
  "::backdrop",
  "::picker-icon",
  "::checkmark",
  "::scroll-marker",
  "::scroll-marker-group",
  "::scroll-button(*)",
];

/** The same, inside fields and media players: the names that Chromium and WebKit know. */
const BOXES_IN_CONTROLS = [
  "::-webkit-slider-container",
  "::-webkit-slider-runnable-track",
  "::-webkit-slider-thumb",
  "::-webkit-progress-inner-element",
  "::-webkit-progress-bar",
  "::-webkit-progress-value",
  "::-webkit-meter-inner-element",
  "::-webkit-meter-bar",
  "::-webkit-meter-optimum-value",
  "::-webkit-meter-suboptimum-value",
  "::-webkit-meter-even-less-good-value",
  "::-webkit-textfield-decoration-container",
  "::-webkit-search-cancel-button",
  "::-webkit-search-decoration",
  "::-webkit-search-results-button",
  "::-webkit-search-results-decoration",
  "::-webkit-inner-spin-button",
  "::-webkit-list-button",
  "::-webkit-color-swatch-wrapper",
  "::-webkit-color-swatch",
  "::-webkit-calendar-picker-indicator",
  "::-webkit-date-and-time-value",
  "::-webkit-datetime-edit",
  "::-webkit-datetime-edit-fields-wrapper",
  "::-webkit-datetime-edit-text",
  "::-webkit-datetime-edit-year-field",
  "::-webkit-datetime-edit-month-field",
  "::-webkit-datetime-edit-week-field",
  "::-webkit-datetime-edit-day-field",
  "::-webkit-datetime-edit-hour-field",
  "::-webkit-datetime-edit-minute-field",
  "::-webkit-datetime-edit-second-field",
  "::-webkit-datetime-edit-millisecond-field",
  "::-webkit-datetime-edit-ampm-field",
  "::-webkit-datetime-edit-meridiem-field",
  "::-webkit-media-controls",
  "::-webkit-media-controls-enclosure",
  "::-webkit-media-controls-panel",
  "::-webkit-media-controls-overlay-enclosure",
  "::-webkit-media-controls-overlay-play-button",
  "::-webkit-media-controls-play-button",
  "::-webkit-media-controls-mute-button",
  "::-webkit-media-controls-fullscreen-button",
  "::-webkit-media-controls-toggle-closed-captions-button",
  "::-webkit-media-controls-current-time-display",
  "::-webkit-media-controls-time-remaining-display",
  "::-webkit-media-controls-timeline-container",
  "::-webkit-media-controls-timeline",
  "::-webkit-media-controls-volume-control-container",
  "::-webkit-media-controls-volume-control-hover-background",
  "::-webkit-media-controls-volume-slider",
  "::-webkit-media-slider-container",
  "::-webkit-media-slider-thumb",
];

/**
 * Graphic filters on nested or large elements can take all the time and memory
 * of the web view, so the frame draws none. An important rule in the first
 * layer wins over most styles of the file; a web view without layers takes the
 * second copy. Not covered: `!important` in the style attribute of an element,
 * and a picture inside the file, which is a document of its own.
 *
 * Only a style element of the file can filter a generated box, and the rules
 * for them make a large document clearly slower to draw, so other files go
 * without them. Each box has a rule of its own: a name that the web view does
 * not know makes the whole rule invalid.
 */
function noFiltersStyle(content: string): string {
  const boxes = STYLE_ELEMENT.test(content)
    ? [...GENERATED_BOXES, ...BOXES_IN_CONTROLS]
    : [];
  const rules = ["*", ...boxes].map((box) => `${box}${NO_FILTERS}`).join("");
  return `<style>@layer office{${rules}}${rules}</style>`;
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

/**
 * An animation in a drawing can give a link its address back while the
 * document shows. The first of two equal attributes wins, so each animation
 * changes an attribute that no element has.
 */
function withoutAnimations(html: string): string {
  return html.replace(
    /<(set|animate(?:color|transform)?)(?=[\s/>])/gi,
    "<$1 attributeName=none ",
  );
}

const FORMULA_ELEMENT = /<math(?=[\s/>])/i;

/**
 * WebKit makes a link of every element in a formula that has an address, also
 * of one with an unknown name. So in a file with a formula no attribute keeps
 * the name `href`, except for a place in the same document.
 */
function withoutFormulaLinks(html: string): string {
  if (!FORMULA_ELEMENT.test(html)) return html;
  return html.replace(/([\s"'/:])href(?=\s*=(?!\s*["']?#))/gi, "$1data-href");
}

/** The html of a file, changed so that nothing in it reaches another host. */
function withoutHosts(html: string): string {
  const withoutHints = withoutAnimations(withoutHostHints(html));
  return withoutLinkTargets(withoutFormulaLinks(withoutHints));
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
