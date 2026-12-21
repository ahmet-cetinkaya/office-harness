<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { PICTURE_REFUSAL } from "../models/markdown-paste";
  import type {
    MarkdownEditor,
    MarkdownEditorOptions,
  } from "../services/markdown-editor";

  interface Props {
    /** The markdown that the editor opens with; later changes do not reload it. */
    markdown: string;
    /** The id of the label that names the field. */
    labelId: string;
    /** The id of the message that refuses the text, when one does. */
    errorId?: string;
    /** What the empty editor says. */
    placeholder?: string;
    /** The editor of a comment: no table button and no block menu; a table
     * that is typed or pasted still works. */
    isCompact?: boolean;
    /** True moves the caret into the editor when it has loaded. */
    isFocusedOnOpen?: boolean;
    /** True makes the text read-only, as while a comment is sent. */
    isReadOnly?: boolean;
    /** What the page says when a picture is pasted or dropped. */
    pictureRefusal?: string;
    /** Called with the files of a paste or a drop, which the page sends to the
     * attachment flow. Without it the editor shows `pictureRefusal`. */
    onFiles?: (files: File[]) => void;
    /** The new markdown after a change of the person, or null when the body is
     * back to what it was at the opening. */
    onChange: (markdown: string | null) => void;
    /** Called with an allowed address that the person activated. */
    onOpenLink: (address: string) => void;
  }

  let {
    markdown,
    labelId,
    errorId,
    placeholder,
    isCompact = false,
    isFocusedOnOpen = false,
    isReadOnly = false,
    pictureRefusal = PICTURE_REFUSAL,
    onFiles,
    onChange,
    onOpenLink,
  }: Props = $props();

  const EDITOR_FAILURE =
    "The editor could not be loaded. Close the page and open it again.";

  let notice = $state<string | null>(null);

  // The editor is its own chunk: it loads when a page starts to edit. The
  // parameter is the id of the message that refuses the text, which changes
  // while the editor lives.
  interface Live {
    errorId: string | undefined;
    isReadOnly: boolean;
  }

  function mountEditor(root: HTMLElement, initial: Live) {
    let editor: MarkdownEditor | null = null;
    let current = initial;
    let isDestroyed = false;
    const options: MarkdownEditorOptions = {
      root,
      markdown,
      labelledBy: labelId,
      placeholder,
      isCompact,
      onChange: (changed) => {
        notice = null;
        onChange(changed);
      },
      onPicture: (files) => {
        if (onFiles === undefined) return void (notice = pictureRefusal);
        notice = null;
        onFiles(files);
      },
      onOpenLink,
    };
    void import("../services/markdown-editor")
      .then((module) => module.createMarkdownEditor(options))
      .then((created) => {
        if (isDestroyed) return created.destroy();
        editor = created;
        created.setErrorId(current.errorId);
        created.setEditable(!current.isReadOnly);
        if (isFocusedOnOpen) created.focus();
      })
      .catch(() => (notice = EDITOR_FAILURE));
    return {
      update(next: Live) {
        current = next;
        editor?.setErrorId(next.errorId);
        editor?.setEditable(!next.isReadOnly);
      },
      destroy() {
        isDestroyed = true;
        void editor?.destroy();
      },
    };
  }
</script>

<div use:mountEditor={{ errorId, isReadOnly }}></div>
{#if notice !== null}
  <p role="alert" class="text-ui text-bad">{notice}</p>
{/if}
