// SPDX-License-Identifier: AGPL-3.0-or-later

import { commandsCtx, editorViewCtx } from "@milkdown/kit/core";
import type { Ctx } from "@milkdown/kit/ctx";
import {
  blockquoteSchema,
  bulletListSchema,
  codeBlockSchema,
  emphasisSchema,
  headingSchema,
  inlineCodeSchema,
  liftListItemCommand,
  linkSchema,
  listItemSchema,
  orderedListSchema,
  paragraphSchema,
  strongSchema,
} from "@milkdown/kit/preset/commonmark";
import { strikethroughSchema } from "@milkdown/kit/preset/gfm";
import {
  lift,
  setBlockType,
  toggleMark,
  wrapIn,
} from "@milkdown/kit/prose/commands";
import { keydownHandler } from "@milkdown/kit/prose/keymap";
import type {
  Attrs,
  MarkType,
  Node as ProseNode,
  NodeType,
} from "@milkdown/kit/prose/model";
import {
  Plugin,
  PluginKey,
  type Command,
  type EditorState,
} from "@milkdown/kit/prose/state";
import { $prose } from "@milkdown/kit/utils";
import { EDITOR_ACTIONS, type EditorAction } from "../models/editor-action";
import { handleKeysFirst } from "./editor-keys";

/** An action that needs nothing more from the person; a link needs its
 * address. */
type DirectAction = Exclude<EditorAction, "link">;

const HEADING_LEVELS = { heading1: 1, heading2: 2, heading3: 3 } as const;
const isHeading = (
  action: EditorAction,
): action is keyof typeof HEADING_LEVELS => action in HEADING_LEVELS;

function markOf(ctx: Ctx, action: EditorAction): MarkType | null {
  switch (action) {
    case "bold":
      return strongSchema.type(ctx);
    case "italic":
      return emphasisSchema.type(ctx);
    case "strikethrough":
      return strikethroughSchema.type(ctx);
    case "code":
      return inlineCodeSchema.type(ctx);
    case "link":
      return linkSchema.type(ctx);
    default:
      return null;
  }
}

function isMarkActive(state: EditorState, mark: MarkType): boolean {
  const { from, to, empty, $from } = state.selection;
  return empty
    ? mark.isInSet(state.storedMarks ?? $from.marks()) !== undefined
    : state.doc.rangeHasMark(from, to, mark);
}

interface Ancestor {
  node: ProseNode;
  position: number;
}

/** The nearest block around the caret of one of the types. */
function ancestorOf(state: EditorState, types: NodeType[]): Ancestor | null {
  const { $from } = state.selection;
  for (let depth = $from.depth; depth > 0; depth -= 1) {
    const node = $from.node(depth);
    if (types.includes(node.type))
      return { node, position: $from.before(depth) };
  }
  return null;
}

const isTaskItem = (item: Ancestor | null): boolean =>
  typeof item?.node.attrs.checked === "boolean";

function activeList(ctx: Ctx, state: EditorState): EditorAction | null {
  const bullet = bulletListSchema.type(ctx);
  const list = ancestorOf(state, [bullet, orderedListSchema.type(ctx)]);
  if (list === null) return null;
  if (isTaskItem(ancestorOf(state, [listItemSchema.type(ctx)]))) {
    return "taskList";
  }
  return list.node.type === bullet ? "bulletList" : "orderedList";
}

function isActive(ctx: Ctx, state: EditorState, action: EditorAction): boolean {
  const mark = markOf(ctx, action);
  if (mark !== null) return isMarkActive(state, mark);
  const block = state.selection.$from.parent;
  if (isHeading(action)) {
    return (
      block.type === headingSchema.type(ctx) &&
      block.attrs.level === HEADING_LEVELS[action]
    );
  }
  if (action === "codeBlock") return block.type === codeBlockSchema.type(ctx);
  if (action === "quote") {
    return ancestorOf(state, [blockquoteSchema.type(ctx)]) !== null;
  }
  return activeList(ctx, state) === action;
}

/** The actions that hold at the selection, for the pressed state. */
function activeActions(ctx: Ctx, state: EditorState): EditorAction[] {
  return EDITOR_ACTIONS.map((item) => item.action).filter((action) =>
    isActive(ctx, state, action),
  );
}

function listCommand(
  ctx: Ctx,
  action: "bulletList" | "orderedList" | "taskList",
): Command {
  return (state, dispatch, view) => {
    const itemType = listItemSchema.type(ctx);
    const current = activeList(ctx, state);
    if (current === action) {
      const liftItem = ctx.get(commandsCtx).get(liftListItemCommand.key)();
      return liftItem(state, dispatch, view);
    }
    const isTask = action === "taskList";
    const listType = (
      action === "orderedList" ? orderedListSchema : bulletListSchema
    ).type(ctx);
    if (current === null) {
      const attributes: Attrs | null = isTask ? { checked: false } : null;
      // A list item alone gets its bullet list around it from the schema.
      return wrapIn(isTask ? itemType : listType, attributes)(
        state,
        dispatch,
        view,
      );
    }
    const item = ancestorOf(state, [itemType]);
    const list = ancestorOf(state, [
      bulletListSchema.type(ctx),
      orderedListSchema.type(ctx),
    ]);
    if (item === null || list === null) return false;
    dispatch?.(
      state.tr
        .setNodeMarkup(list.position, listType)
        .setNodeMarkup(item.position, undefined, {
          ...item.node.attrs,
          listType: action === "orderedList" ? "ordered" : "bullet",
          checked: isTask ? false : null,
        }),
    );
    return true;
  };
}

function commandOf(ctx: Ctx, action: DirectAction): Command {
  const mark = markOf(ctx, action);
  if (mark !== null) return toggleMark(mark);
  switch (action) {
    case "bulletList":
    case "orderedList":
    case "taskList":
      return listCommand(ctx, action);
    case "quote":
      return (state, dispatch, view) =>
        isActive(ctx, state, action)
          ? lift(state, dispatch, view)
          : wrapIn(blockquoteSchema.type(ctx))(state, dispatch, view);
    default:
      return (state, dispatch, view) => {
        if (isActive(ctx, state, action)) {
          return setBlockType(paragraphSchema.type(ctx))(state, dispatch, view);
        }
        return isHeading(action)
          ? setBlockType(headingSchema.type(ctx), {
              level: HEADING_LEVELS[action],
            })(state, dispatch, view)
          : setBlockType(codeBlockSchema.type(ctx))(state, dispatch, view);
      };
  }
}

/** Runs an action on the selection and gives the editor the focus back. */
export function runAction(ctx: Ctx, action: DirectAction): void {
  const view = ctx.get(editorViewCtx);
  commandOf(ctx, action)(view.state, view.dispatch, view);
  view.focus();
}

/** Makes the selected text a link; with nothing selected the address is the
 * text too. */
export function addLink(ctx: Ctx, address: string): void {
  const view = ctx.get(editorViewCtx);
  const { state } = view;
  const mark = linkSchema.type(ctx).create({ href: address });
  const { from, to, empty } = state.selection;
  const change = empty
    ? state.tr.replaceSelectionWith(state.schema.text(address, [mark]), false)
    : state.tr.addMark(from, to, mark);
  view.dispatch(change.removeStoredMark(mark.type).scrollIntoView());
  view.focus();
}

/** Takes the link off the text around the caret or in the selection. */
export function removeLink(ctx: Ctx): void {
  const view = ctx.get(editorViewCtx);
  const { state } = view;
  const type = linkSchema.type(ctx);
  const { $from, from, to, empty } = state.selection;
  let start = from;
  let end = to;
  if (empty) {
    $from.parent.forEach((child, offset) => {
      const childStart = $from.start() + offset;
      const childEnd = childStart + child.nodeSize;
      const isAtCaret = childStart <= from && from <= childEnd;
      if (isAtCaret && type.isInSet(child.marks)) {
        start = childStart;
        end = childEnd;
      }
    });
  }
  view.dispatch(state.tr.removeMark(start, end, type));
  view.focus();
}

/**
 * The keys of the actions, and a report of the active ones after each change
 * of the selection. The keys of the library do most of these too; one table
 * keeps the toolbar and the keys the same.
 */
export function actionKeys(
  onActive: (active: EditorAction[]) => void,
  onAskLink: () => void,
) {
  return $prose((ctx) => {
    const bindings: Record<string, Command> = {};
    for (const { action, key } of EDITOR_ACTIONS) {
      bindings[key] = (state, dispatch, view) => {
        if (action !== "link") {
          return commandOf(ctx, action)(state, dispatch, view);
        }
        onAskLink();
        return true;
      };
    }
    handleKeysFirst(ctx, keydownHandler(bindings));
    return new Plugin({
      key: new PluginKey("BODY_ACTIONS"),
      view: () => ({
        update: (view) => onActive(activeActions(ctx, view.state)),
      }),
    });
  });
}
