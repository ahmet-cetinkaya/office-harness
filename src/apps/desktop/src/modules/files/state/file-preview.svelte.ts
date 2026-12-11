// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError, type CoreClient } from "../../../core/api";
import { isSameRead } from "../models/file-preview";
import { decodeContent, type FileRead } from "../models/file-view";
import {
  createFileViewService,
  type FileViewService,
} from "../services/file-view-service";

const REQUEST_FAILED = "The office did not answer.";

export interface FilePreview {
  phase: "loading" | "ready" | "failed";
  read: FileRead | null;
  /** The decoded text of a text file; empty for every other state. */
  text: string;
  failure: string | null;
  /** A reveal lasts while the tab stays open (0016/FR-004 for a tab). */
  revealed: boolean;
}

/**
 * The file of one file tab. `load` asks the office again and changes the
 * preview only when the answer differs, so a live reload of an unchanged
 * file redraws nothing. An answer that comes after a newer request is dropped.
 */
export function createFilePreview(
  service: FileViewService,
  agentId: string,
  path: string,
) {
  const preview = $state<FilePreview>({
    phase: "loading",
    read: null,
    text: "",
    failure: null,
    revealed: false,
  });
  let request = 0;
  let isAsking = false;

  /** A live reload: skipped while an ask waits, so at most one waits (0039/FR-007). */
  function reload(): void {
    if (!isAsking) void load();
  }

  async function load(): Promise<void> {
    const current = ++request;
    isAsking = true;
    try {
      const read = await service.read(agentId, path, preview.revealed);
      if (current !== request) return;
      if (preview.phase === "ready" && isSameRead(preview.read, read)) return;
      preview.phase = "ready";
      preview.read = read;
      preview.failure = null;
      preview.text =
        read.content_base64 === null ? "" : decodeContent(read.content_base64);
    } catch (rejection) {
      if (current !== request) return;
      preview.phase = "failed";
      preview.read = null;
      preview.text = "";
      preview.failure = toCoreRequestError(rejection).message || REQUEST_FAILED;
    } finally {
      if (current === request) isAsking = false;
    }
  }

  function reveal(): Promise<void> {
    preview.revealed = true;
    return load();
  }

  return { preview, load, reload, reveal };
}

export type FilePreviewState = ReturnType<typeof createFilePreview>;

/** The preview of one file tab, kept by the shell while the tab stays open. */
export function createFileTabPreview(
  client: CoreClient,
  agentId: string,
  path: string,
): FilePreviewState {
  return createFilePreview(createFileViewService(client), agentId, path);
}
