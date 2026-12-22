// SPDX-License-Identifier: AGPL-3.0-or-later

import { editorViewOptionsCtx } from "@milkdown/kit/core";
import type { Ctx } from "@milkdown/kit/ctx";
import type { EditorView } from "@milkdown/kit/prose/view";

type KeyHandler = (view: EditorView, event: KeyboardEvent) => boolean;

/** Lets `handler` see each key before the keys of the library, such as the
 * Enter that splits a line. Runs before the view of the editor is made. */
export function handleKeysFirst(ctx: Ctx, handler: KeyHandler): void {
  ctx.update(editorViewOptionsCtx, (previous) => ({
    ...previous,
    handleKeyDown(view, event) {
      return (
        handler(view, event) ||
        previous.handleKeyDown?.call(this, view, event) === true
      );
    },
  }));
}
