// SPDX-License-Identifier: AGPL-3.0-or-later

import { GraphForces, type GraphPlan } from "../models/graph-forces";
import type { Point } from "../models/hub-places";

export type GraphOrder =
  | { kind: "plan"; planId: number; plan: GraphPlan; heat: number }
  | { kind: "step"; count: number; missed: number }
  | { kind: "settle" }
  | { kind: "drag"; index: number; place: Point }
  | { kind: "hold" | "letGo"; index: number };

export interface GraphPicture {
  /** The plan whose points the places are of. */
  planId: number;
  /** x and y by turns, the hubs first. */
  places: Float32Array<ArrayBuffer>;
  isAtRest: boolean;
  heat: number;
}

let forces: GraphForces | null = null;
let planId = 0;

/** Only a step and a settle answer, so there is one picture for each frame. */
self.onmessage = ({ data: order }: MessageEvent<GraphOrder>) => {
  if (order.kind === "plan") {
    forces = new GraphForces(order.plan, forces);
    forces.warm(order.heat);
    planId = order.planId;
    return;
  }
  if (forces === null) return;
  if (order.kind === "drag") forces.drag(order.index, order.place);
  else if (order.kind === "hold") forces.hold(order.index);
  else if (order.kind === "letGo") forces.letGo(order.index);
  else {
    if (order.kind === "step") {
      forces.step(order.count);
      forces.skip(order.missed);
    } else forces.settle();
    const places = forces.places();
    const picture: GraphPicture = {
      planId,
      places,
      isAtRest: forces.isAtRest,
      heat: forces.heat,
    };
    self.postMessage(picture, { transfer: [places.buffer] });
  }
};
