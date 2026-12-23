// SPDX-License-Identifier: AGPL-3.0-or-later

import type { FileRead, PreviewKind } from "./file-view";

export {
  htmlPreviewDocument,
  markdownPreviewDocument,
  PREVIEW_POLICY,
  PREVIEW_SANDBOX,
} from "../../../shared/preview-document";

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
