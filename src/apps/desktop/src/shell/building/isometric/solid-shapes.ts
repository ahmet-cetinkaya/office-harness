// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SceneBox, SceneContent } from "./isometric-layout";
import type { PropKind, ScenePropPlacement } from "./room-furniture";

/*
 * Which mesh draws each part of the scene (0051/D18). Every box is an
 * instance of one unit box, solid or see-through, and every prop an instance
 * of the shape of its kind, so the number of meshes, and of draw calls, does
 * not grow with the number of desks.
 */

export type BoxShape = "solid" | "see-through";

export interface MeshGroups {
  boxes: Map<BoxShape, SceneBox[]>;
  props: Map<PropKind, ScenePropPlacement[]>;
}

export function boxShapeOf(box: SceneBox): BoxShape {
  return box.tone === "glass" ? "see-through" : "solid";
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
