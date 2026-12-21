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
    /** The editor of a comment: no table and no block menu. */
    isCompact?: boolean;
    /** What the page says when a picture is pasted or dropped. */
    pictureRefusal?: string;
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
    pictureRefusal = PICTURE_REFUSAL,
    onChange,
    onOpenLink,
  }: Props = $props();

  const EDITOR_FAILURE =
    "The editor could not be loaded. Close the page and open it again.";

  let notice = $state<string | null>(null);

  // The editor is its own chunk: it loads when a page starts to edit. The
  // parameter is the id of the message that refuses the text, which changes
  // while the editor lives.
  function mountEditor(root: HTMLElement, initialErrorId: string | undefined) {
    let editor: MarkdownEditor | null = null;
    let currentErrorId = initialErrorId;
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
      onPicture: () => (notice = pictureRefusal),
      onOpenLink,
    };
    void import("../services/markdown-editor")
      .then((module) => module.createMarkdownEditor(options))
      .then((created) => {
        if (isDestroyed) return created.destroy();
        editor = created;
        created.setErrorId(currentErrorId);
      })
      .catch(() => (notice = EDITOR_FAILURE));
    return {
      update(changedErrorId: string | undefined) {
        currentErrorId = changedErrorId;
        editor?.setErrorId(changedErrorId);
      },
      destroy() {
        isDestroyed = true;
        void editor?.destroy();
      },
    };
  }
</script>

<div use:mountEditor={errorId}></div>
{#if notice !== null}
  <p role="alert" class="text-ui text-bad">{notice}</p>
{/if}
