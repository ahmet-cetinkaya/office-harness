// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  onScreen,
  type GraphCamera,
  type GraphSize,
} from "../models/graph-camera";
import {
  NAME_HEIGHT,
  placeNames,
  TakenBoxes,
  type Box,
  type NameWish,
} from "../models/graph-names";
import {
  projectHubOf,
  type GraphScene,
  type SceneDot,
  type SceneHub,
} from "../models/graph-scene";
import type { Point } from "../models/hub-places";
import type { EntryKind } from "../models/memory-item";
import { MARK_WORDS } from "../models/memory-text";
import type { GraphColors } from "./graph-colors";
import { outlineOf } from "./outline";

/** One picture of the graph. Points have the numbers of the scene. */
export interface GraphFrame {
  scene: GraphScene;
  places: Float32Array;
  camera: GraphCamera;
  size: GraphSize;
  /** The scale that shows all; closer than that, more names show. */
  fittedScale: number;
  /** The points in full colour; null for all of them. */
  lit: ReadonlySet<number> | null;
  /** The point under the pointer, or the dragged one. */
  hot: number | null;
  open: number | null;
  isDragging: boolean;
  /** The person asks for less motion: nothing fades in. */
  isStill: boolean;
  /** While it moves fast, no new names come. */
  isFast: boolean;
  /** How much of its size a dot that just came has, from 0. */
  growth: ReadonlyMap<number, number>;
}

interface Spot extends Point {
  radius: number;
}

interface PathPair {
  dim: Path2D;
  lit: Path2D;
}

const DIM = 0.16;
/** While the person drags, the rest stays easier to see: it moves too. */
const DIM_WHILE_DRAGGING = 0.5;
const DIM_PLATE = 0.35;
const FULL_CIRCLE = 2 * Math.PI;
const PIN_GAP = 3.4;
const LINE_BEND = 0.12;
const GROUND_RIM = 66;
/** From this number on, dots get no edge of their own, for speed. */
const MANY_DOTS = 600;
const MOST_NAMES = 90;
const NAME_LENGTH = 28;
const FADE_MS = 240;
const NARROW_WIDTH = 480;
/** The corner where the buttons cover the picture. */
const BUTTONS: Box = [0, 0, 44, 140];
const HUB_ICONS = {
  project:
    "M2.5 5.5a1 1 0 0 1 1-1h4l1.5 2h7.5a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1z",
  team: "M7.5 9.5a2.8 2.8 0 1 0 0-5.6 2.8 2.8 0 0 0 0 5.6zM2.5 16c0-2.8 2.2-4.6 5-4.6s5 1.8 5 4.6M13 4.4a2.6 2.6 0 0 1 0 4.8M14.8 11.8c1.7.6 2.7 2.1 2.7 4.2",
} as const;
const ICON_SCALE = 0.72;

const pathPair = (): PathPair => ({ dim: new Path2D(), lit: new Path2D() });

/** Dots grow with the zoom, but less than the ways between them. */
export function dotScaleOf(camera: GraphCamera): number {
  return Math.min(1.9, Math.max(0.42, camera.scale ** 0.72));
}

/** A shape for each kind, so that colour is never the only sign. */
export function traceKind(
  path: Path2D,
  kind: EntryKind,
  { x, y }: Point,
  radius: number,
): void {
  if (kind === "fact") {
    path.moveTo(x + radius, y);
    path.arc(x, y, radius, 0, FULL_CIRCLE);
  } else if (kind === "decision") {
    const half = radius * 1.22;
    path.moveTo(x, y - half);
    path.lineTo(x + half, y);
    path.lineTo(x, y + half);
    path.lineTo(x - half, y);
    path.closePath();
  } else if (kind === "how-to") {
    const half = radius * 0.92;
    path.roundRect(x - half, y - half, 2 * half, 2 * half, radius * 0.28);
  } else {
    const half = radius * 1.24;
    path.moveTo(x, y - half);
    path.lineTo(x + half, y + half * 0.78);
    path.lineTo(x - half, y + half * 0.78);
    path.closePath();
  }
}

/**
 * Draws the graph on a canvas. It remembers which names show, and on which
 * side, so that they stay while the graph moves.
 */
export class GraphPainter {
  readonly #pen: CanvasRenderingContext2D;
  readonly #icons = {
    project: new Path2D(HUB_ICONS.project),
    team: new Path2D(HUB_ICONS.team),
  };
  readonly #widths = new Map<string, number>();
  #shownNames = new Map<number, { side: number; since: number }>();
  #hubBoxes: Box[] = [];
  /** In a narrow picture the plates have no icon and smaller words. */
  #isNarrow = false;

  constructor(pen: CanvasRenderingContext2D) {
    this.#pen = pen;
  }

  /** The points got other numbers, and their names stay. */
  renumber(before: GraphScene, after: GraphScene): void {
    const names = this.#shownNames;
    this.#shownNames = new Map();
    for (const [point, shown] of names) {
      const key = before.dots[point - before.hubs.length]?.key;
      const number = key === undefined ? undefined : after.numberOf.get(key);
      if (number !== undefined) this.#shownNames.set(number, shown);
    }
  }

  fitPlatesTo(size: GraphSize): void {
    this.#isNarrow = size.width < NARROW_WIDTH;
  }

  widthOf(text: string, font: string): number {
    const key = `${font} ${text}`;
    let width = this.#widths.get(key);
    if (width === undefined) {
      this.#pen.font = font;
      width = this.#pen.measureText(text).width;
      this.#widths.set(key, width);
    }
    return width;
  }

  halfWidthOf(hub: SceneHub, colors: GraphColors): number {
    return this.#plateWidth(hub, colors) / 2;
  }

  /** The point at a spot of the last picture, or null. Names come first. */
  pointAt(spot: Point, frame: GraphFrame): number | null {
    const hub = this.#hubBoxes.findIndex(
      ([left, top, right, bottom]) =>
        spot.x > left - 3 &&
        spot.x < right + 3 &&
        spot.y > top - 3 &&
        spot.y < bottom + 3,
    );
    if (hub >= 0) return hub;
    let nearest: number | null = null;
    let least = Infinity;
    spotsOf(frame).forEach(({ x, y, radius }, index) => {
      const way = Math.hypot(x - spot.x, y - spot.y);
      if (way >= least || way >= Math.max(11, radius + 5)) return;
      nearest = frame.scene.hubs.length + index;
      least = way;
    });
    return nearest;
  }

  /** Returns true while a name fades in and needs one more picture. */
  paint(
    frame: GraphFrame,
    colors: GraphColors,
    pixelRatio: number,
    now: number,
  ): boolean {
    const pen = this.#pen;
    const { width, height } = frame.size;
    pen.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
    pen.clearRect(0, 0, width, height);
    pen.lineCap = pen.lineJoin = "round";
    const spots = spotsOf(frame);
    this.#paintGrounds(frame, spots, colors);
    this.#paintLines(frame, spots, colors);
    this.#paintDots(frame, spots, colors);
    const taken = new TakenBoxes();
    taken.take(BUTTONS);
    this.#paintHubs(frame, colors, taken);
    for (const { x, y, radius } of spots)
      taken.take([x - radius, y - radius, x + radius, y + radius]);
    return this.#paintNames(frame, spots, colors, taken, now);
  }

  #paintGrounds(
    frame: GraphFrame,
    spots: readonly Spot[],
    colors: GraphColors,
  ): void {
    const pen = this.#pen;
    const { hubs, dots } = frame.scene;
    pen.fillStyle = pen.strokeStyle = colors.ground;
    pen.lineWidth = GROUND_RIM * dotScaleOf(frame.camera) + 10;
    hubs.forEach((project, number) => {
      if (project.scope.kind !== "project") return;
      const own = hubs.map(
        (hub, index) => index === number || projectHubOf(hubs, hub) === number,
      );
      const points = [
        ...hubs.flatMap((_, index) =>
          own[index] ? [spotOf(frame, index)] : [],
        ),
        ...spots.filter((_, index) => own[dots[index]!.hub]),
      ];
      const ground = outlineOf(points);
      pen.fill(ground);
      pen.stroke(ground);
    });
  }

  #paintLines(
    frame: GraphFrame,
    spots: readonly Spot[],
    colors: GraphColors,
  ): void {
    const { hubs, dots, links } = frame.scene;
    const scale = dotScaleOf(frame.camera);
    const isLit = (point: number) => frame.lit?.has(point) ?? true;
    const line = (path: Path2D, from: Point, to: Point) => {
      path.moveTo(from.x, from.y);
      path.lineTo(to.x, to.y);
    };
    const bow = (path: Path2D, from: Point, to: Point) => {
      path.moveTo(from.x, from.y);
      path.quadraticCurveTo(
        (from.x + to.x) / 2 - (to.y - from.y) * LINE_BEND,
        (from.y + to.y) / 2 + (to.x - from.x) * LINE_BEND,
        to.x,
        to.y,
      );
    };
    const spokes = pathPair();
    const roads = pathPair();
    const near = pathPair();
    const far = pathPair();
    const chosen = new Path2D();
    const hubSpots = hubs.map((_, index) => spotOf(frame, index));
    dots.forEach((dot, index) => {
      const isOn = isLit(hubs.length + index) && isLit(dot.hub);
      line(isOn ? spokes.lit : spokes.dim, hubSpots[dot.hub]!, spots[index]!);
    });
    hubs.forEach((hub, index) => {
      const project = projectHubOf(hubs, hub);
      if (project === null) return;
      const isOn = isLit(index) && isLit(project);
      line(isOn ? roads.lit : roads.dim, hubSpots[index]!, hubSpots[project]!);
    });
    const middle = (frame.hot ?? frame.open ?? -1) - hubs.length;
    for (const [first, second] of links) {
      const from = spots[first]!;
      const to = spots[second]!;
      if (first === middle || second === middle) {
        bow(chosen, from, to);
        continue;
      }
      const pair = dots[first]!.hub === dots[second]!.hub ? near : far;
      const isOn =
        isLit(hubs.length + first) &&
        isLit(hubs.length + second) &&
        (frame.hot === null || frame.hot < hubs.length);
      bow(isOn ? pair.lit : pair.dim, from, to);
    }
    const isMany = dots.length > MANY_DOTS;
    this.#stroke(frame, spokes, colors.spoke, 1, isMany ? 0.5 : 1);
    this.#stroke(frame, roads, colors.plateLine, Math.max(1.5, 3 * scale));
    this.#stroke(frame, far, colors.link, Math.max(0.8, scale), 0.5);
    this.#stroke(frame, near, colors.link, Math.max(0.9, 1.3 * scale));
    this.#pen.strokeStyle = colors.chosen;
    this.#pen.lineWidth = Math.max(1.6, 2 * scale);
    this.#pen.stroke(chosen);
  }

  #stroke(
    frame: GraphFrame,
    { dim, lit }: PathPair,
    color: string,
    width: number,
    strength = 1,
  ): void {
    const pen = this.#pen;
    pen.strokeStyle = color;
    pen.lineWidth = width;
    pen.globalAlpha = dimOf(frame) * strength;
    pen.stroke(dim);
    pen.globalAlpha = strength;
    pen.stroke(lit);
    pen.globalAlpha = 1;
  }

  #paintDots(
    frame: GraphFrame,
    spots: readonly Spot[],
    colors: GraphColors,
  ): void {
    const pen = this.#pen;
    const { hubs, dots } = frame.scene;
    const { width, height } = frame.size;
    const pinGap = PIN_GAP * Math.max(0.7, dotScaleOf(frame.camera));
    const kinds = new Map<EntryKind, PathPair>();
    const rings = pathPair();
    const waiting = pathPair();
    dots.forEach((dot, index) => {
      const { x, y, radius } = spots[index]!;
      if (x < -20 || y < -20 || x > width + 20 || y > height + 20) return;
      const side =
        frame.lit?.has(hubs.length + index) === false ? "dim" : "lit";
      const { kind } = dot.entry;
      if (dot.isWaiting) {
        traceKind(waiting[side], kind, { x, y }, radius * 1.12);
        return;
      }
      let pair = kinds.get(kind);
      if (pair === undefined) kinds.set(kind, (pair = pathPair()));
      traceKind(pair[side], kind, { x, y }, radius);
      if (dot.isPinned) traceKind(rings[side], kind, { x, y }, radius + pinGap);
    });
    const dim = dimOf(frame);
    for (const side of ["dim", "lit"] as const) {
      for (const [kind, pair] of kinds) {
        if (dots.length < MANY_DOTS) {
          // An edge in the colour of the ground sets the dot off from lines.
          pen.strokeStyle = colors.ground;
          pen.lineWidth = 3;
          pen.stroke(pair[side]);
          pen.fillStyle = colors.card;
          pen.fill(pair[side]);
        }
        pen.globalAlpha = side === "lit" ? 1 : dim;
        pen.fillStyle = colors.kinds[kind];
        pen.fill(pair[side]);
        pen.globalAlpha = 1;
      }
      pen.globalAlpha = side === "lit" ? 1 : Math.max(0.3, dim);
      pen.strokeStyle = colors.quiet;
      pen.lineWidth = 1.3;
      pen.stroke(rings[side]);
      pen.fillStyle = colors.card;
      pen.fill(waiting[side]);
      pen.strokeStyle = colors.waiting;
      pen.lineWidth = 2;
      pen.setLineDash([3.4, 3]);
      pen.stroke(waiting[side]);
      pen.setLineDash([]);
      pen.globalAlpha = 1;
    }
    for (const point of new Set([frame.open, frame.hot])) {
      if (point === null || point < hubs.length) continue;
      const dot = dots[point - hubs.length]!;
      const spot = spots[point - hubs.length]!;
      const mark = new Path2D();
      const radius = spot.radius + (dot.isPinned ? 7 : 4.5);
      traceKind(mark, dot.entry.kind, spot, radius);
      pen.strokeStyle = point === frame.open ? colors.chosen : colors.text;
      pen.lineWidth = 2;
      pen.stroke(mark);
    }
  }

  /** Where the name starts on its plate. */
  get #nameLeft(): number {
    return this.#isNarrow ? 9 : 27;
  }

  #hubFont(hub: SceneHub, colors: GraphColors): string {
    const size = hub.scope.kind === "project" ? 13.5 : 12.5;
    return `600 ${this.#isNarrow ? size - 1.5 : size}px ${colors.font}`;
  }

  #plateWidth(hub: SceneHub, colors: GraphColors): number {
    const count = String(hub.entryCount);
    return (
      this.widthOf(hub.name, this.#hubFont(hub, colors)) +
      this.widthOf(count, countFont(colors)) +
      this.#nameLeft +
      14
    );
  }

  #paintHubs(frame: GraphFrame, colors: GraphColors, taken: TakenBoxes): void {
    const { hubs } = frame.scene;
    this.#hubBoxes = hubs.map((hub, index) => {
      const { x, y } = spotOf(frame, index);
      const halfWidth = this.halfWidthOf(hub, colors);
      const halfHeight = hub.scope.kind === "project" ? 14 : 12;
      return [x - halfWidth, y - halfHeight, x + halfWidth, y + halfHeight];
    });
    // The teams first, so that the plate of a project is never under one.
    for (const kind of ["team", "project"] as const)
      hubs.forEach((hub, index) => {
        if (hub.scope.kind !== kind) return;
        const box = this.#hubBoxes[index]!;
        this.#pen.globalAlpha = frame.lit?.has(index) === false ? DIM_PLATE : 1;
        const isMarked = frame.open === index || frame.hot === index;
        this.#paintPlate(hub, box, isMarked, colors);
        this.#pen.globalAlpha = 1;
        taken.take([box[0] - 4, box[1] - 4, box[2] + 4, box[3] + 4]);
      });
  }

  #paintPlate(
    hub: SceneHub,
    [left, top, right, bottom]: Box,
    isMarked: boolean,
    colors: GraphColors,
  ): void {
    const pen = this.#pen;
    const isProject = hub.scope.kind === "project";
    const height = bottom - top;
    const middle = top + height / 2;
    pen.beginPath();
    pen.roundRect(left, top, right - left, height, isProject ? 6 : height / 2);
    pen.fillStyle = isProject ? colors.text : colors.plate;
    pen.fill();
    const edge = isProject ? colors.text : colors.plateLine;
    pen.strokeStyle = isMarked ? colors.chosen : edge;
    pen.lineWidth = isMarked ? 2.5 : 1;
    pen.stroke();
    const ink = isProject ? colors.card : colors.text;
    const quietInk = isProject ? colors.card : colors.quiet;
    if (!this.#isNarrow)
      this.#paintIcon(hub, { x: left + 16, y: middle }, quietInk);
    pen.textBaseline = "middle";
    pen.textAlign = "left";
    const font = this.#hubFont(hub, colors);
    pen.font = font;
    pen.fillStyle = ink;
    pen.fillText(hub.name, left + this.#nameLeft, middle + 0.5);
    pen.font = countFont(colors);
    pen.fillStyle = quietInk;
    const countLeft = left + this.#nameLeft + 6 + this.widthOf(hub.name, font);
    pen.fillText(String(hub.entryCount), countLeft, middle + 0.5);
    if (hub.waitingCount > 0)
      this.#paintBadge(hub.waitingCount, { x: right - 2, y: top + 1 }, colors);
  }

  #paintIcon(hub: SceneHub, { x, y }: Point, color: string): void {
    const pen = this.#pen;
    pen.save();
    pen.translate(x - 10 * ICON_SCALE, y - 10 * ICON_SCALE);
    pen.scale(ICON_SCALE, ICON_SCALE);
    pen.strokeStyle = color;
    pen.lineWidth = 1.6;
    pen.stroke(this.#icons[hub.scope.kind]);
    pen.restore();
  }

  #paintBadge(count: number, { x, y }: Point, colors: GraphColors): void {
    const pen = this.#pen;
    const text = String(count);
    const font = `600 11px ${colors.font}`;
    const width = Math.max(15, this.widthOf(text, font) + 8);
    pen.beginPath();
    pen.roundRect(x - width / 2, y - 7.5, width, 15, 7.5);
    pen.fillStyle = colors.waiting;
    pen.fill();
    pen.font = font;
    pen.textAlign = "center";
    pen.fillStyle = colors.card;
    pen.fillText(text, x, y + 0.5);
  }

  #paintNames(
    frame: GraphFrame,
    spots: readonly Spot[],
    colors: GraphColors,
    taken: TakenBoxes,
    now: number,
  ): boolean {
    const wishes = this.#wishesOf(frame, spots, colors);
    const sides = new Map(
      [...this.#shownNames].map(([point, { side }]) => [point, side]),
    );
    const placed = placeNames(wishes, taken, frame.size, sides, this.#hubBoxes);
    const before = this.#shownNames;
    this.#shownNames = new Map(
      placed
        .slice(0, MOST_NAMES)
        .map(({ point, side }) => [
          point,
          { side, since: before.get(point)?.since ?? now },
        ]),
    );
    const hubCount = frame.scene.hubs.length;
    let isFading = false;
    // The needed names last, so that they stand over the others.
    for (const { point, left, top } of placed.slice(0, MOST_NAMES).reverse()) {
      const dot = frame.scene.dots[point - hubCount]!;
      const importance = importanceOf(frame, point);
      const { since } = this.#shownNames.get(point)!;
      const shown = frame.isStill ? 1 : Math.min(1, (now - since) / FADE_MS);
      if (importance === "needed") {
        const hub = frame.scene.hubs[dot.hub]!;
        const about = point === frame.hot ? aboutOf(dot, hub) : null;
        this.#paintChip(dot.entry.title, about, { x: left, y: top }, colors);
        continue;
      }
      if (shown < 1) isFading = true;
      this.#pen.globalAlpha = 0.15 + 0.85 * shown;
      this.#paintName(dot, importance, { x: left, y: top }, colors);
      this.#pen.globalAlpha = 1;
    }
    return isFading;
  }

  #wishesOf(
    frame: GraphFrame,
    spots: readonly Spot[],
    colors: GraphColors,
  ): NameWish[] {
    const { hubs, dots } = frame.scene;
    const { width, height } = frame.size;
    const isFewLit = frame.lit !== null && frame.lit.size < 60;
    // Closer in, there is room for the names of lesser entries.
    const leastRank = 12 - (frame.camera.scale - frame.fittedScale) * 16;
    return dots.flatMap((dot, index) => {
      const point = hubs.length + index;
      const { x, y, radius } = spots[index]!;
      if (frame.lit?.has(point) === false) return [];
      if (x < 0 || y < 0 || x > width || y > height) return [];
      const importance = importanceOf(frame, point);
      const isShown = this.#shownNames.has(point);
      const ownRank =
        (dot.isWaiting ? 14 : 0) + (dot.isPinned ? 12 : 0) + dot.linkCount * 2;
      if (importance === "plain") {
        if (frame.isFast && !isShown) return [];
        if (!isFewLit && ownRank < leastRank) return [];
      }
      return [
        {
          point,
          x,
          y,
          radius: radius + (dot.isPinned ? 8 : 5),
          width: this.widthOf(
            nameOf(dot, importance),
            nameFont(importance, colors),
          ),
          rank: ownRank + IMPORTANCE_RANK[importance] + (isShown ? 6 : 0),
          isNeeded: importance === "needed",
        },
      ];
    });
  }

  #paintName(
    dot: SceneDot,
    importance: Importance,
    { x, y }: Point,
    colors: GraphColors,
  ): void {
    const pen = this.#pen;
    const text = nameOf(dot, importance);
    pen.font = nameFont(importance, colors);
    pen.textAlign = "left";
    pen.textBaseline = "middle";
    pen.lineWidth = 3.5;
    pen.strokeStyle = colors.ground;
    pen.strokeText(text, x, y + NAME_HEIGHT / 2);
    const plainInk = importance === "near" ? colors.text : colors.quiet;
    pen.fillStyle = dot.isWaiting ? colors.waiting : plainInk;
    pen.fillText(text, x, y + NAME_HEIGHT / 2);
  }

  /** The name on a card of its own; `about` is a second line below it. */
  #paintChip(
    title: string,
    about: string | null,
    { x, y }: Point,
    colors: GraphColors,
  ): void {
    const pen = this.#pen;
    const font = nameFont("needed", colors);
    const aboutFont = nameFont("plain", colors);
    const aboutWidth = about === null ? 0 : this.widthOf(about, aboutFont);
    const width = Math.max(this.widthOf(title, font), aboutWidth);
    const height = about === null ? NAME_HEIGHT : 2 * NAME_HEIGHT;
    pen.beginPath();
    pen.roundRect(x - 6, y - 3, width + 12, height + 6, 5);
    pen.fillStyle = colors.card;
    pen.fill();
    pen.strokeStyle = colors.line;
    pen.lineWidth = 1;
    pen.stroke();
    pen.font = font;
    pen.textAlign = "left";
    pen.textBaseline = "middle";
    pen.fillStyle = colors.text;
    pen.fillText(title, x, y + NAME_HEIGHT / 2 + 0.5);
    if (about === null) return;
    pen.font = aboutFont;
    pen.fillStyle = colors.quiet;
    pen.fillText(about, x, y + 1.5 * NAME_HEIGHT + 0.5);
  }
}

/** How much the person needs a name: that of the dot under the pointer or of
 * the open or new entry, that of a dot joined to it, or that of any other. */
type Importance = "needed" | "near" | "plain";

const IMPORTANCE_RANK: Record<Importance, number> = {
  needed: 1000,
  near: 500,
  plain: 0,
};

function importanceOf(frame: GraphFrame, point: number): Importance {
  if (point === frame.hot || point === frame.open || frame.growth.has(point))
    return "needed";
  const isDotHot = frame.hot !== null && frame.hot >= frame.scene.hubs.length;
  return isDotHot && frame.scene.neighbours[frame.hot!]!.includes(point)
    ? "near"
    : "plain";
}

const countFont = (colors: GraphColors) => `11.5px ${colors.font}`;
const nameFont = (importance: Importance, colors: GraphColors) =>
  `${importance === "plain" ? "12px" : "600 12.5px"} ${colors.font}`;

function nameOf({ entry }: SceneDot, importance: Importance): string {
  if (importance !== "plain" || entry.title.length <= NAME_LENGTH + 2)
    return entry.title;
  return `${entry.title.slice(0, NAME_LENGTH).trimEnd()}…`;
}

/** "fact, Web, pinned": what the shape and the ring say, as words. */
function aboutOf({ entry }: SceneDot, hub: SceneHub): string {
  const marks = entry.marks.map((mark) => MARK_WORDS[mark]);
  return [entry.kind, hub.name, ...marks].join(", ");
}

const dimOf = (frame: GraphFrame) =>
  frame.isDragging ? DIM_WHILE_DRAGGING : DIM;

function spotOf({ places, camera }: GraphFrame, point: number): Point {
  return onScreen(camera, {
    x: places[2 * point]!,
    y: places[2 * point + 1]!,
  });
}

function spotsOf(frame: GraphFrame): Spot[] {
  const scale = dotScaleOf(frame.camera);
  const hubCount = frame.scene.hubs.length;
  return frame.scene.dots.map((dot, index) => ({
    ...spotOf(frame, hubCount + index),
    radius: dot.radius * scale * (frame.growth.get(hubCount + index) ?? 1),
  }));
}
