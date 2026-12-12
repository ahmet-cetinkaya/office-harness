// SPDX-License-Identifier: AGPL-3.0-or-later

import { BufferGeometry, Color, Float32BufferAttribute } from "three";

/** One part of a solid shape, in one color. */
export interface ColoredPart {
  geometry: BufferGeometry;
  color: string;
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
  for (const part of parts) {
    const isIndexed = part.geometry.index !== null;
    const triangles = isIndexed ? part.geometry.toNonIndexed() : part.geometry;
    const partPositions = triangles.getAttribute("position");
    color.set(part.color);
    for (let vertex = 0; vertex < partPositions.count; vertex += 1) {
      positions.push(
        partPositions.getX(vertex),
        partPositions.getY(vertex),
        partPositions.getZ(vertex),
      );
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
