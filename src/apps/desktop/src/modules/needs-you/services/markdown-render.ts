// SPDX-License-Identifier: AGPL-3.0-or-later

/** A drawing that is not prepared after this long cannot be shown (0107). */
export const RENDER_LIMIT_MS = 3_000;

/** The part of a web worker that a rendering uses. */
export interface RenderWorker {
  onmessage: ((event: MessageEvent<string>) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
  postMessage(markdown: string): void;
  terminate(): void;
}

/**
 * The frame document of a markdown text, made in a worker so that the window
 * never stops; null when it fails or takes too long (0107/FR-006).
 */
export function renderMarkdown(
  markdown: string,
  createWorker: () => RenderWorker,
  limitMs: number = RENDER_LIMIT_MS,
): Promise<string | null> {
  const worker = createWorker();
  return new Promise((resolve) => {
    const finish = (frameDocument: string | null) => {
      clearTimeout(timer);
      worker.terminate();
      resolve(frameDocument);
    };
    const timer = setTimeout(() => finish(null), limitMs);
    worker.onmessage = (event) => finish(event.data);
    worker.onerror = () => finish(null);
    worker.postMessage(markdown);
  });
}
