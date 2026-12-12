// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  Color,
  DoubleSide,
  InstancedBufferAttribute,
  InstancedMesh,
  Matrix4,
  MeshBasicMaterial,
  OrthographicCamera,
  PlaneGeometry,
  Quaternion,
  Scene,
  Vector3,
  WebGLRenderer,
  type BufferGeometry,
  type Material,
  type ShaderMaterial,
} from "three";
import {
  lookOf,
  type CharacterLook,
} from "../../assets/characters/character-eyes";
import type { CharacterKind } from "../../assets/characters/character-kind";
import {
  cellIndexOf,
  eyeVariantOf,
  SLEEP_SIGN_CELL,
  uvRectOf,
} from "./character-atlas";
import { characterPose, type CharacterPose } from "./character-pose";
import {
  FLOOR_VIEW_ATTRIBUTE,
  FLOOR_VIEW_SIZE,
  floorViewValues,
  seeInFloorView,
} from "./floor-perspective";
import { propGeometry } from "./furniture";
import {
  characterQuadAt,
  EMPTY_DEPTH,
  floorViewAt,
  sleepSignQuadAt,
  viewMatrix,
  type FloorView,
  type SceneBox,
  type SceneCharacter,
  type SceneContent,
  type ScreenPoint,
  type ViewWindow,
  type WorldPoint,
} from "./isometric-layout";
import type { PropKind, ScenePropPlacement } from "./room-furniture";
import type { FaceColors, SceneColors } from "./scene-colors";
import {
  atlasTexture,
  CELL_RECT_ATTRIBUTE,
  CELL_RECT_SIZE,
  setSpriteTint,
  spriteMaterial,
} from "./sprite-material";

/*
 * The drawn building of the Isometric style (0051/D2, D7, D16). It draws only
 * when asked: the view calls `draw` on a scroll frame, a data change, a
 * resize, or a motion tick, and never on its own. The faces of all rooms,
 * desks, and furniture share a few instanced meshes, and the characters are
 * instances of a picture mesh, so a frame is a handful of draw calls at any
 * office size.
 */

/** A faded character shows at the opacity of the Flat style. */
const FADED_OPACITY = 0.55;
const SOLID_OPACITY = 1;
/** The glass walls of an office, as the design copy draws them. */
const GLASS_OPACITY = 0.25;
/** See-through parts are drawn after the solid parts, which they let show through. */
const SEE_THROUGH_RENDER_ORDER = 1;
const MAX_PIXEL_RATIO = 2;
const RGBA_CHANNELS = 4;
const QUARTER_TURN = Math.PI / 2;
const PROP_KINDS: readonly PropKind[] = ["plant", "hill"];
/** A side face shows the front color in a little shade. */
const SIDE_SHADE = 0.9;

/**
 * The faces of a box that a floor's perspective shows: the top, the front,
 * and the side that turns toward the middle of the floor.
 */
type Face = keyof FaceColors | "side";
const FACES: readonly Face[] = ["top", "front", "side"];

export interface SceneFrame {
  /** The part of the building that the canvas shows. */
  view: ViewWindow;
  /** The height of the pinned CEO floor at the top of the canvas, or 0. */
  pinnedHeight: number;
  pixelRatio: number;
  nowMs: number;
  isMotionOff: boolean;
}

export interface OfficeScene {
  setContent(content: SceneContent): void;
  /** Colors the rooms and the sleep signs for a new theme. */
  setColors(colors: SceneColors): void;
  draw(frame: SceneFrame): void;
  /**
   * The color at a point of the canvas, in CSS px from its top left, read in
   * the same task as the drawing, since the drawing buffer is not kept.
   * Reading back makes the graphics chip finish the frame's work.
   */
  readPixel(point: ScreenPoint): Uint8Array;
  /** Frees every geometry, material, texture, and the drawing context. */
  dispose(): void;
}

/** A unit square at the origin that faces out of a box on the given face. */
function faceGeometry(face: Face): BufferGeometry {
  const square = new PlaneGeometry(1, 1);
  if (face === "top") return square.rotateX(-QUARTER_TURN);
  if (face === "side") return square.rotateY(QUARTER_TURN);
  return square;
}

/**
 * The direction from a box to the middle of its floor, where the eye stands,
 * along x: +1 when the box lies wholly to the left, -1 wholly to the right,
 * and 0 when the box spans it, so that the eye sees neither side.
 */
function sideTowardEye(box: SceneBox, view: FloorView): number {
  const { center, size } = box;
  if (center.x + size.x / 2 <= view.aim.x) return 1;
  if (center.x - size.x / 2 >= view.aim.x) return -1;
  return 0;
}

/** Sets `position` to the centre of a face of the box and `scale` to its size. */
function placeFace(
  face: Face,
  box: SceneBox,
  view: FloorView,
  position: Vector3,
  scale: Vector3,
): void {
  const { center, size } = box;
  if (face === "side") {
    const toward = sideTowardEye(box, view);
    position.set(center.x + (toward * size.x) / 2, center.y, center.z);
    scale.set(1, size.y, size.z);
    return;
  }
  if (face === "top") {
    position.set(center.x, center.y + size.y / 2, center.z);
    scale.set(size.x, 1, size.z);
    return;
  }
  position.set(center.x, center.y, center.z + size.z / 2);
  scale.set(size.x, size.y, 1);
}

/** A unit square that faces the viewer, with a cell rectangle per instance. */
function spriteGeometry(count: number): BufferGeometry {
  const geometry = new PlaneGeometry(1, 1);
  geometry.setAttribute(
    CELL_RECT_ATTRIBUTE,
    new InstancedBufferAttribute(
      new Float32Array(count * CELL_RECT_SIZE),
      CELL_RECT_SIZE,
    ),
  );
  return geometry;
}

function setCell(mesh: InstancedMesh, index: number, cell: number): void {
  const { u0, v0, u1, v1 } = uvRectOf(cell);
  const rects = mesh.geometry.getAttribute(
    CELL_RECT_ATTRIBUTE,
  ) as InstancedBufferAttribute;
  rects.setXYZW(index, u0, v0, u1, v1);
  rects.needsUpdate = true;
}

interface SpriteSlot {
  mesh: InstancedMesh;
  index: number;
}

interface PlacedCharacter {
  agentId: string;
  kind: CharacterKind;
  look: CharacterLook;
  home: WorldPoint;
  picture: SpriteSlot;
  sign: SpriteSlot | null;
  pose: CharacterPose | null;
}

interface FaceMesh {
  face: Face;
  boxes: readonly SceneBox[];
  mesh: InstancedMesh;
}

function isSamePose(first: CharacterPose, second: CharacterPose): boolean {
  return (
    first.lift === second.lift &&
    first.scale === second.scale &&
    first.areEyesClosed === second.areEyesClosed &&
    first.signLift === second.signLift
  );
}

function isGlass(box: SceneBox): boolean {
  return box.tone === "glass";
}

/**
 * The rooms are not lit: each face shows the color of its tone, as the design
 * copy does (0051/D16). The canvas is clear where nothing is drawn, so the
 * background of the view shows through it in either theme. `atlas` holds the
 * painted pictures of the characters.
 */
export function createOfficeScene(
  canvas: HTMLCanvasElement,
  initialColors: SceneColors,
  atlas: HTMLCanvasElement,
): OfficeScene {
  const renderer = new WebGLRenderer({ canvas, antialias: false, alpha: true });
  const scene = new Scene();
  const camera = new OrthographicCamera();

  // A side face turns either way, so both of its sides are drawn.
  const material = new MeshBasicMaterial({ side: DoubleSide });
  const glassMaterial = new MeshBasicMaterial({
    transparent: true,
    opacity: GLASS_OPACITY,
    depthWrite: false,
    side: DoubleSide,
  });
  const propMaterial = new MeshBasicMaterial({ vertexColors: true });
  for (const each of [material, glassMaterial, propMaterial]) {
    seeInFloorView(each);
  }
  const texture = atlasTexture(atlas);
  const pictureMaterial = spriteMaterial(texture, SOLID_OPACITY);
  const fadedMaterial = spriteMaterial(texture, FADED_OPACITY);
  const signMaterial = spriteMaterial(texture, SOLID_OPACITY);
  const faceGeometries = new Map(
    FACES.map((face) => [face, faceGeometry(face)]),
  );
  const propGeometries = new Map(
    PROP_KINDS.map((kind) => [kind, propGeometry(kind)]),
  );

  const matrix = new Matrix4();
  const position = new Vector3();
  const scale = new Vector3();
  const noTurn = new Quaternion();
  const color = new Color();

  let colors = initialColors;
  let meshes: InstancedMesh[] = [];
  let meshGeometries: BufferGeometry[] = [];
  let floorViews: readonly FloorView[] = [];
  let faceMeshes: FaceMesh[] = [];
  let characters: PlacedCharacter[] = [];
  let depth = EMPTY_DEPTH;
  let drawnSize = { width: 0, height: 0, pixelRatio: 0 };

  function viewOfPartAt(y: number): FloorView {
    const view = floorViewAt(floorViews, y);
    if (view === undefined) {
      throw new Error("A part of the scene stands below every floor");
    }
    return view;
  }

  /**
   * A mesh with one instance per floor view. It owns `geometry`, which holds
   * the floor of each instance, so a shared geometry is passed as a copy.
   */
  function newMesh(
    geometry: BufferGeometry,
    views: readonly FloorView[],
    meshMaterial: Material,
  ): InstancedMesh {
    const attribute = new Float32Array(views.length * FLOOR_VIEW_SIZE);
    views.forEach((view, index) =>
      attribute.set(floorViewValues(view), index * FLOOR_VIEW_SIZE),
    );
    geometry.setAttribute(
      FLOOR_VIEW_ATTRIBUTE,
      new InstancedBufferAttribute(attribute, FLOOR_VIEW_SIZE),
    );
    meshGeometries.push(geometry);
    const mesh = new InstancedMesh(geometry, meshMaterial, views.length);
    // The bounds of all instances span the whole building, so culling saves nothing.
    mesh.frustumCulled = false;
    if (meshMaterial.transparent) mesh.renderOrder = SEE_THROUGH_RENDER_ORDER;
    meshes.push(mesh);
    scene.add(mesh);
    return mesh;
  }

  function newSpriteMesh(
    homes: readonly WorldPoint[],
    meshMaterial: ShaderMaterial,
  ): InstancedMesh | null {
    if (homes.length === 0) return null;
    return newMesh(
      spriteGeometry(homes.length),
      homes.map(({ y }) => viewOfPartAt(y)),
      meshMaterial,
    );
  }

  function clearContent(): void {
    for (const mesh of meshes) {
      scene.remove(mesh);
      mesh.dispose();
    }
    for (const geometry of meshGeometries) geometry.dispose();
    meshes = [];
    meshGeometries = [];
    faceMeshes = [];
    characters = [];
  }

  function placeFaces(
    boxes: readonly SceneBox[],
    meshMaterial: MeshBasicMaterial,
  ): void {
    const placed = boxes.map((box) => ({
      box,
      view: viewOfPartAt(box.center.y),
    }));
    for (const [face, geometry] of faceGeometries) {
      const shown = placed.filter(
        ({ box, view }) => face !== "side" || sideTowardEye(box, view) !== 0,
      );
      if (shown.length === 0) continue;
      const mesh = newMesh(
        geometry.clone(),
        shown.map(({ view }) => view),
        meshMaterial,
      );
      shown.forEach(({ box, view }, index) => {
        placeFace(face, box, view, position, scale);
        mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
      });
      faceMeshes.push({ face, boxes: shown.map(({ box }) => box), mesh });
    }
  }

  function placeBoxes(boxes: readonly SceneBox[]): void {
    placeFaces(
      boxes.filter((box) => !isGlass(box)),
      material,
    );
    placeFaces(boxes.filter(isGlass), glassMaterial);
  }

  function placeProps(props: readonly ScenePropPlacement[]): void {
    scale.set(1, 1, 1);
    for (const [kind, geometry] of propGeometries) {
      const ofKind = props.filter((prop) => prop.kind === kind);
      if (ofKind.length === 0) continue;
      const mesh = newMesh(
        geometry.clone(),
        ofKind.map(({ base }) => viewOfPartAt(base.y)),
        propMaterial,
      );
      ofKind.forEach(({ base }, index) => {
        position.set(base.x, base.y, base.z);
        mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
      });
    }
  }

  /** The faded and the solid characters each share a mesh; the asleep ones also have a sign. */
  function placeCharacters(sceneCharacters: readonly SceneCharacter[]): void {
    const looks = sceneCharacters.map((entry) => lookOf(entry.status));
    const homesWhere = (matches: (look: CharacterLook) => boolean) =>
      sceneCharacters
        .filter((_, order) => matches(looks[order]))
        .map(({ home }) => home);
    const solid = newSpriteMesh(
      homesWhere((look) => !look.isFaded),
      pictureMaterial,
    );
    const faded = newSpriteMesh(
      homesWhere((look) => look.isFaded),
      fadedMaterial,
    );
    const signs = newSpriteMesh(
      homesWhere((look) => look.hasSleepSign),
      signMaterial,
    );
    const nextIndex = new Map<InstancedMesh | null, number>();
    const slotIn = (mesh: InstancedMesh | null): SpriteSlot | null => {
      if (mesh === null) return null;
      const index = nextIndex.get(mesh) ?? 0;
      nextIndex.set(mesh, index + 1);
      return { mesh, index };
    };
    sceneCharacters.forEach((entry, order) => {
      const look = looks[order];
      const picture = slotIn(look.isFaded ? faded : solid) as SpriteSlot;
      const sign = look.hasSleepSign ? slotIn(signs) : null;
      if (sign !== null) setCell(sign.mesh, sign.index, SLEEP_SIGN_CELL);
      characters.push({ ...entry, look, picture, sign, pose: null });
    });
  }

  function placeQuad(slot: SpriteSlot, quad: Omit<SceneBox, "tone">): void {
    position.set(quad.center.x, quad.center.y, quad.center.z);
    scale.set(quad.size.x, quad.size.y, 1);
    slot.mesh.setMatrixAt(slot.index, matrix.compose(position, noTurn, scale));
    slot.mesh.instanceMatrix.needsUpdate = true;
  }

  /** Breathing grows a character from the bottom of its picture, as the Flat style does. */
  function breathe(
    quad: Omit<SceneBox, "tone">,
    factor: number,
  ): Omit<SceneBox, "tone"> {
    const bottom = quad.center.y - quad.size.y / 2;
    const size = {
      ...quad.size,
      x: quad.size.x * factor,
      y: quad.size.y * factor,
    };
    return { center: { ...quad.center, y: bottom + size.y / 2 }, size };
  }

  function poseCharacters(nowMs: number, isMotionOff: boolean): void {
    for (const character of characters) {
      const pose = characterPose(
        nowMs,
        character.agentId,
        character.look,
        isMotionOff,
      );
      if (character.pose !== null && isSamePose(pose, character.pose)) continue;
      character.pose = pose;
      const { home, picture, sign } = character;
      placeQuad(picture, breathe(characterQuadAt(home, pose.lift), pose.scale));
      setCell(
        picture.mesh,
        picture.index,
        cellIndexOf(
          character.kind,
          eyeVariantOf(character.look, pose.areEyesClosed),
        ),
      );
      if (sign !== null) {
        placeQuad(sign, sleepSignQuadAt(home, pose.lift, pose.signLift));
      }
    }
  }

  function faceColorOf(box: SceneBox, face: Face): Color {
    const tone = colors[box.tone];
    if (face !== "side") return color.set(tone[face]);
    return color.set(tone.front).multiplyScalar(SIDE_SHADE);
  }

  function paint(): void {
    for (const { face, boxes, mesh } of faceMeshes) {
      boxes.forEach((box, index) =>
        mesh.setColorAt(index, faceColorOf(box, face)),
      );
      if (mesh.instanceColor !== null) mesh.instanceColor.needsUpdate = true;
    }
    setSpriteTint(signMaterial, colors["sleep-sign"].top);
  }

  function resize(frame: SceneFrame): void {
    const pixelRatio = Math.min(frame.pixelRatio, MAX_PIXEL_RATIO);
    const { width, height } = frame.view;
    if (
      drawnSize.width === width &&
      drawnSize.height === height &&
      drawnSize.pixelRatio === pixelRatio
    ) {
      return;
    }
    renderer.setPixelRatio(pixelRatio);
    renderer.setSize(width, height, false);
    drawnSize = { width, height, pixelRatio };
  }

  function drawPass(view: ViewWindow): void {
    const [first, second, third, fourth] = viewMatrix(view, depth);
    camera.projectionMatrix.set(...first, ...second, ...third, ...fourth);
    camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert();
    renderer.render(scene, camera);
  }

  return {
    setContent(content) {
      clearContent();
      depth = content.depth;
      floorViews = content.floorViews;
      placeBoxes(content.boxes);
      placeProps(content.props);
      placeCharacters(content.characters);
      paint();
    },

    setColors(nextColors) {
      colors = nextColors;
      paint();
    },

    draw(frame) {
      resize(frame);
      poseCharacters(frame.nowMs, frame.isMotionOff);
      const { view } = frame;
      const pinned = Math.min(frame.pinnedHeight, view.height);
      if (pinned === 0) {
        renderer.setScissorTest(false);
        drawPass(view);
        return;
      }
      // The floors scroll below the band of the pinned CEO floor, which is
      // drawn from the top of the building into the top of the canvas.
      renderer.setScissorTest(true);
      renderer.setScissor(0, 0, view.width, view.height - pinned);
      drawPass(view);
      renderer.setScissor(0, view.height - pinned, view.width, pinned);
      drawPass({ ...view, top: 0 });
    },

    readPixel(point) {
      const context = renderer.getContext();
      const { height, pixelRatio } = drawnSize;
      const pixel = new Uint8Array(RGBA_CHANNELS);
      // The drawing buffer counts rows from the bottom.
      context.readPixels(
        Math.floor(point.x * pixelRatio),
        Math.floor((height - point.y) * pixelRatio) - 1,
        1,
        1,
        context.RGBA,
        context.UNSIGNED_BYTE,
        pixel,
      );
      return pixel;
    },

    dispose() {
      clearContent();
      for (const geometry of faceGeometries.values()) geometry.dispose();
      for (const geometry of propGeometries.values()) geometry.dispose();
      for (const each of [
        material,
        glassMaterial,
        propMaterial,
        pictureMaterial,
        fadedMaterial,
        signMaterial,
      ]) {
        each.dispose();
      }
      texture.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}
