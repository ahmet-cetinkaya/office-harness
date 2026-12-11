// SPDX-License-Identifier: AGPL-3.0-or-later

import { marked } from "marked";
import type { FileRead } from "./file-view";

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

/**
 * The first base element wins, so every link without its own target opens a
 * window, which the sandbox refuses: a link does nothing (0039 A4).
 */
const PREVIEW_HEAD = `<meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${PREVIEW_POLICY}"><base target="_blank">`;

/**
 * The document of the preview frame for an html file. The policy comes
 * first, so the parser puts it in the head before anything of the file.
 */
export function htmlPreviewDocument(html: string): string {
  return `${PREVIEW_HEAD}${html}`;
}

/** The document of the preview frame for a markdown file, rendered as GitHub does. */
export function markdownPreviewDocument(markdown: string): string {
  const body = marked.parse(markdown, { async: false, gfm: true });
  return `<!doctype html><html><head>${PREVIEW_HEAD}<style>${PREVIEW_STYLE}</style></head><body>${body}</body></html>`;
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
