// SPDX-License-Identifier: AGPL-3.0-or-later

import { BufferGeometry, Color, Float32BufferAttribute, Vector3 } from "three";

/** The color of a part: one color, or the color at each point of it. */
export type PartColor = string | ((point: Vector3) => string);

/** One part of a solid shape, in its color. */
export interface ColoredPart {
  geometry: BufferGeometry;
  color: PartColor;
}

/**
 * One geometry for all parts of a shape, colored per vertex, with one normal
 * per face so that the light shades each face on its own (0051/D18). The
 * parts are copied, so they can be shared.
 */
export function mergedParts(parts: readonly ColoredPart[]): BufferGeometry {
  const positions: number[] = [];
  const colors: number[] = [];
  const color = new Color();
  const point = new Vector3();
  for (const part of parts) {
    const isIndexed = part.geometry.index !== null;
    const triangles = isIndexed ? part.geometry.toNonIndexed() : part.geometry;
    const partPositions = triangles.getAttribute("position");
    const paint = part.color;
    if (typeof paint === "string") color.set(paint);
    for (let vertex = 0; vertex < partPositions.count; vertex += 1) {
      point.fromBufferAttribute(partPositions, vertex);
      if (typeof paint !== "string") color.set(paint(point));
      positions.push(point.x, point.y, point.z);
      colors.push(color.r, color.g, color.b);
    }
    if (isIndexed) triangles.dispose();
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(positions, 3));
  geometry.setAttribute("color", new Float32BufferAttribute(colors, 3));
  // Without an index, each triangle gets its own face normal.
  geometry.computeVertexNormals();
  return geometry;
}
