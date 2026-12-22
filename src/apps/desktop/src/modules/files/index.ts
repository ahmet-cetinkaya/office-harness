// SPDX-License-Identifier: AGPL-3.0-or-later

export { default as FileBrowser } from "./components/file-browser.svelte";
export { default as FilePreview } from "./components/file-preview.svelte";
export { default as FileIcon } from "./components/file-icon.svelte";
export { createFileViewService } from "./services/file-view-service";
export {
  createFileViewState,
  type FileViewState,
} from "./state/file-view.svelte";
export {
  contentLines,
  decodeContent,
  fileTypeOfName,
  visibleLine as visibleFileName,
} from "./models/file-view";
export type { ReferenceDraft, ReferenceSource } from "./models/reference-draft";
export {
  createFileTabPreview,
  type FilePreviewState,
} from "./state/file-preview.svelte";
