// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  between,
  boundsOf,
  fitTo,
  inGraph,
  onScreen,
  zoomAt,
  type GraphBounds,
  type GraphCamera,
  type GraphSize,
} from "../models/graph-camera";
import { HEAT, openingBounds, type GraphPlan } from "../models/graph-forces";
import {
  isSamePlan,
  litAround,
  litFor,
  planOf,
  type GraphScene,
} from "../models/graph-scene";
import type { GraphStrengths } from "../models/graph-strengths";
import type { Point } from "../models/hub-places";
import type { GraphEntry } from "../models/memory-graph";
import type { GraphOrder, GraphPicture } from "../workers/graph-forces.worker";
import type { GraphColors } from "./graph-colors";
import { GraphPainter, type GraphFrame } from "./graph-painter";

export interface GraphStageOptions {
  canvas: HTMLCanvasElement;
  colors: GraphColors;
  /** The worker that runs the forces; the stage ends it. */
  forces: Worker;
  /** The person asks for less motion: every change shows at once. */
  isStill: () => boolean;
  strengths: GraphStrengths;
  /** The person pressed a dot or a hub, by its key. */
  onpress: (key: string) => void;
}

interface Drag {
  key: string | null;
  start: Point;
  last: Point;
  /** False while it can still be a press. */
  isMoving: boolean;
}

interface Flight {
  from: GraphCamera;
  to: GraphCamera;
  start: number;
}

const STEP_MS = 1000 / 60;
/** After a slow frame the graph moves on by at most this many steps. */
const MOST_STEPS = 3;
/** A window that was hidden does not come back with a graph that stopped. */
const MOST_MISSED_STEPS = 30;
const FLIGHT_MS = 420;
const FOLLOW_SHARE = 0.14;
const DRAG_THRESHOLD = 5;
const GROW_MS = 520;
/** A new entry keeps its name for this time. */
const NEWS_MS = 4200;
const MANY_DOTS = 600;
/** Below this heat the graph moves so slowly that new names can come. */
const CALM_HEAT = 0.05;
const MOST_NAME_SCALE = 1.9;
const SIGHT_RIM = 40;
const WHEEL_ZOOM = 0.0016;
const WHEEL_LINE_ZOOM = 0.05;

const easeOut = (share: number) => 1 - (1 - share) ** 3;
/** Grows a little past its size and comes back. */
const springOut = (share: number) =>
  1 + 2.4 * (share - 1) ** 3 + 1.4 * (share - 1) ** 2;

/**
 * Runs the graph on its canvas: it asks the forces for the next places, moves
 * the camera, and follows the pointer. At rest it draws no frame (0119/FR-012).
 */
export class GraphStage {
  readonly #options: GraphStageOptions;
  readonly #painter: GraphPainter;
  #colors: GraphColors;
  #strengths: GraphStrengths;
  #size: GraphSize = { width: 0, height: 0 };
  #pixelRatio = 1;

  /** The scene that the forces have; its picture can still be on its way. */
  #newest: { scene: GraphScene; plan: GraphPlan; id: number } | null = null;
  #shown: { scene: GraphScene; places: Float32Array; id: number } | null = null;
  #matches: readonly GraphEntry[] | null = null;

  #camera: GraphCamera = { scale: 1, left: 0, top: 0 };
  #fittedScale = 1;
  #flight: Flight | null = null;
  /** The person zoomed or moved the picture, so it stays where it is. */
  #isCameraOwned = false;
  #isFollowing = false;

  #isMoving = false;
  /** How warm the last picture was; it falls to 0 at rest. */
  #heat = 0;
  #heatSerial = 0;
  /** What the open question to the forces was asked after; null without one. */
  #askedAt: number | null = null;
  #lastStep: number | null = null;

  #hotKey: string | null = null;
  #openKey: string | null = null;
  #heldKey: string | null = null;
  /** The point that the person just let go swings back, also when the pointer
   * is still on it. */
  #freedKey: string | null = null;
  #drag: Drag | null = null;
  readonly #fingers = new Map<number, Point>();
  #pinchWay = 0;
  readonly #arrivals = new Map<string, number | null>();
  #frameRequest: number | null = null;

  constructor(options: GraphStageOptions) {
    this.#options = options;
    this.#colors = options.colors;
    this.#strengths = options.strengths;
    this.#painter = new GraphPainter(options.canvas.getContext("2d")!);
    options.forces.onmessage = ({ data }: MessageEvent<GraphPicture>) =>
      this.#receive(data);
    this.#listen(options.canvas);
  }

  end(): void {
    this.#options.forces.terminate();
    if (this.#frameRequest !== null) cancelAnimationFrame(this.#frameRequest);
  }

  resize(size: GraphSize, pixelRatio: number): void {
    // A hidden graph has no size; it keeps its picture for when it shows.
    if (size.width === 0 || size.height === 0) return;
    const { canvas } = this.#options;
    const before = this.#size;
    this.#size = size;
    this.#painter.fitPlatesTo(size);
    this.#pixelRatio = pixelRatio;
    canvas.width = Math.round(size.width * pixelRatio);
    canvas.height = Math.round(size.height * pixelRatio);
    if (this.#isCameraOwned) {
      this.#camera = {
        ...this.#camera,
        left: this.#camera.left + (size.width - before.width) / 2,
        top: this.#camera.top + (size.height - before.height) / 2,
      };
    } else this.#fit(true);
    // A canvas that gets another size is empty, so it cannot wait for a frame.
    this.#paint(performance.now());
  }

  recolor(colors: GraphColors): void {
    this.#colors = colors;
    this.#draw();
  }

  /** Shows another state of the office. `arrivedKeys` came from agents. */
  show(scene: GraphScene, arrivedKeys: readonly string[]): void {
    // Entries can come before the projects and teams that they belong to.
    const isFirst = !this.#newest?.scene.hubs.length;
    const strengths = this.#strengths;
    const { width, height } = this.#size;
    const halfWidths = scene.hubs.map((hub) =>
      this.#painter.halfWidthOf(hub, this.#colors),
    );
    const aspect = width / Math.max(1, height);
    const nameScale = isFirst
      ? this.#open(
          planOf(scene, halfWidths, { aspect, nameScale: 1, strengths }),
        )
      : this.#newest!.plan.nameScale;
    const plan = planOf(scene, halfWidths, { aspect, nameScale, strengths });
    // The size of the window alone moves nothing.
    if (
      this.#newest !== null &&
      isSamePlan(
        { ...plan, aspect: this.#newest.plan.aspect },
        this.#newest.plan,
      )
    ) {
      this.#newest.scene = scene;
      if (this.#shown?.id === this.#newest.id) this.#shown.scene = scene;
      this.#draw();
      return;
    }
    for (const key of arrivedKeys) this.#arrivals.set(key, null);
    // An entry that goes again so soon would keep the graph from its rest.
    for (const key of this.#arrivals.keys())
      if (!scene.numberOf.has(key)) this.#arrivals.delete(key);
    const id = (this.#newest?.id ?? 0) + 1;
    this.#newest = { scene, plan, id };
    this.#order({
      kind: "plan",
      planId: id,
      plan,
      heat: isFirst ? HEAT.open : HEAT.arrival,
    });
    this.#warm();
  }

  /** Uses other forces at once, from the places that the points have. */
  feel(strengths: GraphStrengths): void {
    if (strengths === this.#strengths) return;
    this.#strengths = strengths;
    if (this.#newest === null) return;
    this.show(this.#newest.scene, []);
    if (!this.#isCameraOwned) this.#isFollowing = true;
  }

  /** The entries that shine; null while nothing is left out. */
  lightUp(matches: readonly GraphEntry[] | null): void {
    this.#matches = matches;
    this.#draw();
  }

  /** The keyboard or the pointer is on the row of an entry. */
  pointAt(key: string | null): void {
    if (this.#hotKey === key) return;
    this.#hotKey = key;
    this.#draw();
  }

  markOpen(key: string | null): void {
    if (this.#openKey === key) return;
    this.#openKey = key;
    this.#bringIntoSight(key);
    this.#draw();
  }

  zoomBy(factor: number): void {
    const { width, height } = this.#size;
    this.#ownCamera();
    this.#fly(
      zoomAt(
        this.#camera,
        { x: width / 2, y: height / 2 },
        factor,
        this.#fittedScale,
      ),
    );
  }

  moveBy(x: number, y: number): void {
    this.#ownCamera();
    const from = this.#flight?.to ?? this.#camera;
    this.#fly({ ...from, left: from.left + x, top: from.top + y });
  }

  showAll(): void {
    this.#isCameraOwned = false;
    this.#fit(false);
  }

  // The forces

  #order(order: GraphOrder): void {
    this.#options.forces.postMessage(order);
  }

  #warm(): void {
    this.#heatSerial += 1;
    this.#isMoving = true;
    if (this.#options.isStill()) {
      this.#order({ kind: "settle" });
      this.#askedAt = this.#heatSerial;
    }
    this.#draw();
  }

  #receive(picture: GraphPicture): void {
    const isNewest = this.#askedAt === this.#heatSerial;
    this.#askedAt = null;
    if (this.#newest === null) return;
    if (picture.planId === this.#newest.id) {
      const { scene, id } = this.#newest;
      const before = this.#shown?.scene;
      if (before !== undefined && before !== scene)
        this.#painter.renumber(before, scene);
      this.#shown = { scene, places: picture.places, id };
    } else if (this.#shown?.id === picture.planId)
      this.#shown.places = picture.places;
    // An answer from before a new push says nothing about the rest after it.
    if (isNewest) this.#isMoving = !picture.isAtRest;
    this.#heat = picture.heat;
    if (this.#options.isStill() && !this.#isCameraOwned) this.#fit(true);
    this.#draw();
  }

  #askForSteps(now: number): void {
    if (this.#askedAt !== null || this.#options.isStill()) return;
    this.#lastStep ??= now - STEP_MS;
    const due = Math.round((now - this.#lastStep) / STEP_MS);
    if (due === 0) return;
    const count = Math.min(MOST_STEPS, due);
    const missed = Math.min(MOST_MISSED_STEPS, due - count);
    // Not `now`: the rest of the time counts for the next step.
    this.#lastStep += due * STEP_MS;
    this.#holdPointed();
    this.#order({ kind: "step", count, missed });
    this.#askedAt = this.#heatSerial;
  }

  /** What the pointer is on never runs away from it. */
  #holdPointed(): void {
    if (this.#hotKey !== null && this.#hotKey !== this.#freedKey)
      this.#freedKey = null;
    const wanted =
      this.#hotKey === this.#freedKey || this.#drag?.isMoving === true
        ? null
        : this.#hotKey;
    if (wanted === this.#heldKey) return;
    const held = this.#numberOf(this.#heldKey);
    if (held !== null && this.#heldKey !== this.#drag?.key)
      this.#order({ kind: "letGo", index: held });
    const next = this.#numberOf(wanted);
    if (next !== null) this.#order({ kind: "hold", index: next });
    this.#heldKey = wanted;
  }

  #numberOf(key: string | null): number | null {
    return key === null
      ? null
      : (this.#newest?.scene.numberOf.get(key) ?? null);
  }

  // The camera

  /** Opens at about the last size, so that the dots are seen to spread. */
  #open(plan: GraphPlan): number {
    const bounds = openingBounds(plan);
    if (bounds === null) return 1;
    this.#camera = fitTo(bounds, this.#size);
    this.#fittedScale = this.#camera.scale;
    this.#isFollowing = true;
    if (plan.dots.length > MANY_DOTS) return 1;
    return Math.min(MOST_NAME_SCALE, Math.max(1, 1.05 / this.#camera.scale));
  }

  #bounds(): GraphBounds | null {
    return this.#shown === null ? null : boundsOf(this.#shown.places);
  }

  #fit(isAtOnce: boolean): void {
    const bounds = this.#bounds();
    if (bounds === null) return;
    if (this.#isMoving && !isAtOnce) {
      this.#isFollowing = true;
      this.#draw();
      return;
    }
    const camera = fitTo(bounds, this.#size);
    this.#fittedScale = camera.scale;
    if (isAtOnce) this.#camera = camera;
    else this.#fly(camera);
  }

  #ownCamera(): void {
    this.#isCameraOwned = true;
    this.#isFollowing = false;
  }

  #fly(to: GraphCamera): void {
    if (this.#options.isStill()) this.#camera = to;
    else this.#flight = { from: this.#camera, to, start: performance.now() };
    this.#draw();
  }

  #bringIntoSight(key: string | null): void {
    const point =
      key === null ? undefined : this.#shown?.scene.numberOf.get(key);
    if (point === undefined) return;
    const { places } = this.#shown!;
    const { width, height } = this.#size;
    const { x, y } = onScreen(this.#camera, {
      x: places[2 * point]!,
      y: places[2 * point + 1]!,
    });
    const isInSight =
      x > SIGHT_RIM &&
      y > SIGHT_RIM &&
      x < width - SIGHT_RIM &&
      y < height - SIGHT_RIM;
    if (!isInSight) this.moveBy(width / 2 - x, height / 2 - y);
  }

  /** Returns true while the camera is on its way. */
  #moveCamera(now: number): boolean {
    if (this.#flight !== null) {
      const { from, to, start } = this.#flight;
      const share = Math.min(1, Math.max(0, (now - start) / FLIGHT_MS));
      this.#camera = between(from, to, easeOut(share));
      if (share === 1) this.#flight = null;
      return this.#flight !== null;
    }
    const mayFollow =
      this.#isFollowing && !this.#isCameraOwned && this.#hotKey === null;
    if (!mayFollow || this.#drag?.isMoving === true) return false;
    const bounds = this.#bounds();
    if (bounds === null) return false;
    const goal = fitTo(bounds, this.#size);
    this.#camera = between(this.#camera, goal, FOLLOW_SHARE);
    this.#fittedScale = goal.scale;
    return false;
  }

  // The frames

  #draw(): void {
    this.#frameRequest ??= requestAnimationFrame((now) => {
      this.#frameRequest = null;
      if (this.#isMoving) this.#askForSteps(now);
      else this.#lastStep = null;
      const isFlying = this.#moveCamera(now);
      const isFading = this.#paint(now);
      const isBusy =
        this.#isMoving && !this.#options.isStill() && this.#newest !== null;
      if (isBusy || isFlying || isFading) this.#draw();
    });
  }

  /** Returns true while something on the picture still changes by itself. */
  #paint(now: number): boolean {
    const frame = this.#frameAt(now);
    if (frame === null) return false;
    const isFading = this.#painter.paint(
      frame,
      this.#colors,
      this.#pixelRatio,
      now,
    );
    const isStill = this.#options.isStill();
    return (isFading || this.#arrivals.size > 0) && !isStill;
  }

  #frameAt(now: number): GraphFrame | null {
    if (this.#shown === null) return null;
    const { scene, places } = this.#shown;
    const numberOf = (key: string | null) =>
      key === null ? null : (scene.numberOf.get(key) ?? null);
    const drag = this.#drag?.isMoving === true ? this.#drag : null;
    const dragged = numberOf(drag?.key ?? null);
    if (dragged !== null) {
      // The dot is at the pointer now, not one answer of the forces later.
      const { x, y } = inGraph(this.#camera, drag!.last);
      places[2 * dragged] = x;
      places[2 * dragged + 1] = y;
    }
    const hot = dragged ?? numberOf(this.#hotKey);
    const plainLit =
      this.#matches === null ? null : litFor(scene, this.#matches);
    return {
      scene,
      places,
      camera: this.#camera,
      size: this.#size,
      fittedScale: this.#fittedScale,
      lit: hot === null ? plainLit : litAround(scene, hot),
      hot,
      open: numberOf(this.#openKey),
      isDragging: dragged !== null,
      isStill: this.#options.isStill(),
      isFast: this.#isMoving && this.#heat > CALM_HEAT,
      growth: this.#growthAt(scene, now),
    };
  }

  #growthAt(scene: GraphScene, now: number): Map<number, number> {
    const growth = new Map<number, number>();
    for (const [key, since] of this.#arrivals) {
      const point = scene.numberOf.get(key);
      if (point === undefined) continue;
      const start = since ?? now;
      this.#arrivals.set(key, start);
      if (now - start > NEWS_MS || this.#options.isStill()) {
        this.#arrivals.delete(key);
        continue;
      }
      const share = Math.min(1, (now - start) / GROW_MS);
      growth.set(point, Math.max(0, springOut(share)));
    }
    return growth;
  }

  // The pointer

  #listen(canvas: HTMLCanvasElement): void {
    const spotOf = (event: MouseEvent): Point => {
      const box = canvas.getBoundingClientRect();
      return { x: event.clientX - box.left, y: event.clientY - box.top };
    };
    canvas.addEventListener(
      "wheel",
      (event) => {
        event.preventDefault();
        const speed = event.deltaMode === 0 ? WHEEL_ZOOM : WHEEL_LINE_ZOOM;
        this.#zoomNow(spotOf(event), Math.exp(-event.deltaY * speed));
      },
      { passive: false },
    );
    canvas.addEventListener("pointerdown", (event) => {
      canvas.setPointerCapture(event.pointerId);
      this.#press(event.pointerId, spotOf(event));
    });
    canvas.addEventListener("pointermove", (event) =>
      this.#move(event.pointerId, spotOf(event)),
    );
    for (const type of ["pointerup", "pointercancel"] as const)
      canvas.addEventListener(type, (event) =>
        this.#release(event.pointerId, type === "pointerup"),
      );
    canvas.addEventListener("pointerleave", () => {
      if (this.#drag === null) this.#pointWithPointer(null);
    });
  }

  #zoomNow(spot: Point, factor: number): void {
    this.#ownCamera();
    this.#flight = null;
    this.#camera = zoomAt(this.#camera, spot, factor, this.#fittedScale);
    this.#draw();
  }

  #keyAt(spot: Point): string | null {
    const frame = this.#frameAt(performance.now());
    if (frame === null) return null;
    const point = this.#painter.pointAt(spot, frame);
    if (point === null) return null;
    const { hubs, dots } = frame.scene;
    return (hubs[point] ?? dots[point - hubs.length])!.key;
  }

  #pointWithPointer(key: string | null): void {
    this.#options.canvas.style.cursor = key === null ? "" : "pointer";
    this.pointAt(key);
  }

  #press(finger: number, spot: Point): void {
    this.#fingers.set(finger, spot);
    if (this.#fingers.size === 2) {
      this.#endDrag();
      this.#pinchWay = this.#wayBetweenFingers();
      return;
    }
    this.#drag = {
      key: this.#keyAt(spot),
      start: spot,
      last: spot,
      isMoving: false,
    };
  }

  #wayBetweenFingers(): number {
    const [first, second] = [...this.#fingers.values()];
    return Math.hypot(first!.x - second!.x, first!.y - second!.y);
  }

  #pinch(): void {
    const [first, second] = [...this.#fingers.values()];
    const way = this.#wayBetweenFingers();
    const middle = {
      x: (first!.x + second!.x) / 2,
      y: (first!.y + second!.y) / 2,
    };
    this.#zoomNow(middle, way / Math.max(1, this.#pinchWay));
    this.#pinchWay = way;
  }

  #move(finger: number, spot: Point): void {
    if (this.#fingers.has(finger)) this.#fingers.set(finger, spot);
    if (this.#fingers.size === 2) return this.#pinch();
    const drag = this.#drag;
    if (drag === null) return this.#pointWithPointer(this.#keyAt(spot));
    if (!drag.isMoving) {
      const way = Math.hypot(spot.x - drag.start.x, spot.y - drag.start.y);
      if (way < DRAG_THRESHOLD) return;
      drag.isMoving = true;
      this.pointAt(null);
      this.#options.canvas.style.cursor = "grabbing";
    }
    const { last } = drag;
    drag.last = spot;
    if (drag.key === null) {
      this.#ownCamera();
      this.#flight = null;
      this.#camera = {
        ...this.#camera,
        left: this.#camera.left + spot.x - last.x,
        top: this.#camera.top + spot.y - last.y,
      };
      this.#draw();
      return;
    }
    const index = this.#numberOf(drag.key);
    // The entry left the graph while the person dragged it.
    if (index === null) return this.#endDrag();
    this.#order({ kind: "drag", index, place: inGraph(this.#camera, spot) });
    if (this.#options.isStill()) this.#draw();
    else this.#warm();
  }

  #release(finger: number, isPress: boolean): void {
    this.#fingers.delete(finger);
    const drag = this.#drag;
    if (drag === null) return;
    if (!drag.isMoving && isPress && drag.key !== null) {
      this.#drag = null;
      this.#options.onpress(drag.key);
      return;
    }
    this.#endDrag();
  }

  #endDrag(): void {
    const drag = this.#drag;
    this.#drag = null;
    this.#options.canvas.style.cursor = "";
    if (drag === null || !drag.isMoving || drag.key === null) return;
    this.#freedKey = drag.key;
    this.#heldKey = null;
    const index = this.#numberOf(drag.key);
    if (index === null) return;
    this.#order({ kind: "letGo", index });
    if (!this.#isCameraOwned) this.#isFollowing = true;
    this.#warm();
  }
}
