// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SceneBox, SceneContent } from "./isometric-layout";
import type { PropKind, ScenePropPlacement } from "./room-furniture";

/*
 * Which mesh draws each part of the scene (0051/D18). Every box is an
 * instance of one unit box, solid or see-through, or of one unit slope, and every prop an instance
 * of the shape of its kind, so the number of meshes, and of draw calls, does
 * not grow with the number of desks.
 */

/** A pane shows the sky picture (0092/FR-009), so it has a mesh of its own. */
export type BoxShape = "solid" | "slope" | "see-through" | "sky";

export interface MeshGroups {
  boxes: Map<BoxShape, SceneBox[]>;
  props: Map<PropKind, ScenePropPlacement[]>;
}

export function boxShapeOf(box: SceneBox): BoxShape {
  if (box.isSlope) return "slope";
  if (box.tone === "glass") return "see-through";
  return box.tone === "pane" ? "sky" : "solid";
}

function groupBy<Item, Key>(
  items: readonly Item[],
  keyOf: (item: Item) => Key,
): Map<Key, Item[]> {
  const groups = new Map<Key, Item[]>();
  for (const item of items) {
    const key = keyOf(item);
    const group = groups.get(key);
    if (group === undefined) groups.set(key, [item]);
    else group.push(item);
  }
  return groups;
}

/** The boxes and the props of the content, by the mesh that draws them. */
export function meshGroupsOf(
  content: Pick<SceneContent, "boxes" | "props">,
): MeshGroups {
  return {
    boxes: groupBy(content.boxes, boxShapeOf),
    props: groupBy(content.props, ({ kind }) => kind),
  };
}
