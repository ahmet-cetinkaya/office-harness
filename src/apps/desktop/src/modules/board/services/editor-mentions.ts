// SPDX-License-Identifier: AGPL-3.0-or-later

import { editorViewCtx } from "@milkdown/kit/core";
import type { Ctx } from "@milkdown/kit/ctx";
import { linkSchema } from "@milkdown/kit/preset/commonmark";
import { Plugin, PluginKey, type EditorState } from "@milkdown/kit/prose/state";
import { $prose } from "@milkdown/kit/utils";
import {
  mentionAddress,
  mentionQuery,
  type MentionAgent,
} from "../models/mention";
import { handleKeysFirst } from "./editor-keys";

/** The keys that the open list of agents takes from the editor. */
export type MentionKey = "ArrowUp" | "ArrowDown" | "Enter" | "Tab" | "Escape";

const MENTION_KEYS = new Set<string>([
  "ArrowUp",
  "ArrowDown",
  "Enter",
  "Tab",
  "Escape",
]);
const isMentionKey = (key: string): key is MentionKey => MENTION_KEYS.has(key);

export interface MentionHooks {
  /** Called with the letters after an open `@`, or null when none is open. */
  onQuery: (query: string | null) => void;
  /** Called with a key while an `@` is open; true takes it from the editor. */
  onKey: (key: MentionKey) => boolean;
}

interface OpenMention {
  query: string;
  /** Where the `@` stands in the document. */
  from: number;
}

function openMentionOf(state: EditorState): OpenMention | null {
  const { empty, $from } = state.selection;
  if (!empty || $from.parent.type.spec.code === true) return null;
  // Every leaf counts as one character, so an offset in the text is an offset
  // in the block.
  const before = $from.parent.textBetween(
    0,
    $from.parentOffset,
    undefined,
    "\uFFFC",
  );
  const query = mentionQuery(before);
  if (query === null) return null;
  return { query, from: $from.pos - query.length - 1 };
}

/** Follows the open `@` before the caret. Escape closes the list for that `@`
 * and keeps the text. */
export function mentionTyping(hooks: MentionHooks) {
  return $prose((ctx) => {
    let dismissedAt: number | null = null;
    let isOpen = false;

    function follow(state: EditorState, hasFocus: boolean): void {
      const open = hasFocus ? openMentionOf(state) : null;
      if (open === null) dismissedAt = null;
      const isShown = open !== null && open.from !== dismissedAt;
      if (!isShown && !isOpen) return;
      isOpen = isShown;
      hooks.onQuery(isShown ? open.query : null);
    }

    handleKeysFirst(ctx, (view, event) => {
      if (!isOpen || event.isComposing || !isMentionKey(event.key)) {
        return false;
      }
      if (!hooks.onKey(event.key)) return false;
      if (event.key === "Escape") {
        dismissedAt = openMentionOf(view.state)?.from ?? null;
        follow(view.state, true);
      }
      return true;
    });
    return new Plugin({
      key: new PluginKey("COMMENT_MENTIONS"),
      props: {
        handleDOMEvents: {
          blur: (view) => {
            follow(view.state, false);
            return false;
          },
        },
      },
      view: () => ({
        update: (view) => follow(view.state, view.hasFocus()),
      }),
    });
  });
}

/** Puts the mention in the place of the open `@` and its letters. */
export function insertMention(ctx: Ctx, agent: MentionAgent): void {
  const view = ctx.get(editorViewCtx);
  const { state } = view;
  const open = openMentionOf(state);
  if (open === null) return;
  const mark = linkSchema.type(ctx).create({ href: mentionAddress(agent.id) });
  const { schema } = state;
  view.dispatch(
    state.tr
      .replaceWith(open.from, state.selection.from, [
        schema.text(`@${agent.name}`, [mark]),
        schema.text(" "),
      ])
      .removeStoredMark(mark.type)
      .scrollIntoView(),
  );
  view.focus();
}
