// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  AdditiveBlending,
  AmbientLight,
  BoxGeometry,
  CanvasTexture,
  Color,
  DirectionalLight,
  InstancedBufferAttribute,
  InstancedMesh,
  LinearFilter,
  Matrix4,
  MeshBasicMaterial,
  MeshLambertMaterial,
  OrthographicCamera,
  PlaneGeometry,
  Quaternion,
  Scene,
  SRGBColorSpace,
  Vector3,
  WebGLRenderer,
  type BufferGeometry,
  type Material,
} from "three";
import {
  lookOf,
  type CharacterLook,
} from "../../assets/characters/character-eyes";
import {
  eyeInkOf,
  isSeeThroughWhenFaded,
} from "../../assets/characters/mascot-looks";
import type { ArtKind } from "../../assets/characters/character-kind";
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
import {
  isRoundKind,
  propGeometry,
  ROUND_PROP_TONES,
  tintRoundProps,
  type TintedPropMesh,
} from "./furniture";
import {
  EMPTY_DEPTH,
  eyesQuadAt,
  floorViewAt,
  liftToWorld,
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
import {
  AMBIENT_LIGHT_SHARE,
  DIRECT_LIGHT_SHARE,
  LIGHT_DIRECTION,
  lightShareOf,
  poolShareOf,
} from "./light";
import { DAY_LOOK, type OfficeLook } from "./office-look";
import { lightPoolsOf, type LightPool } from "./light-pools";
import { LAMP_GLOW_INTENSITY, POOL_STRENGTH } from "./office-look-colors";
import { poolTextureOf } from "./pool-texture";
import { setSkyCells, skyMaterialOf } from "./sky-material";
import { paintSky, SKY_HEIGHT, SKY_WIDTH, type SkyColors } from "./sky-picture";
import { FADED_OPACITY, mascotGeometry } from "./mascots";
import type { CellRect } from "./board-picture";
import { corkBoardsKey, paintCorkBoards, type CorkBoard } from "./cork-boards";
import { nameBoardsKey, paintNameBoards, type NameBoard } from "./name-boards";
import type { PropKind, ScenePropPlacement } from "./room-furniture";
import type { SceneColors } from "./scene-colors";
import { meshGroupsOf, type BoxShape } from "./solid-shapes";
import {
  atlasTexture,
  CELL_RECT_ATTRIBUTE,
  CELL_RECT_SIZE,
  spriteMaterial,
} from "./sprite-material";

/*
 * The drawn building of the Isometric style (0051/D2, D7, D18). It draws only
 * when asked: the view calls `draw` on a scroll frame, a data change, a
 * resize, or a motion tick, and never on its own. All rooms, desks, and
 * furniture are solid boxes and props in a few instanced meshes, lit by one
 * fixed light, and the characters are solid mascots in one more mesh with
 * their eyes on a picture mesh, so a frame is a handful of draw calls at any
 * office size.
 */

const SOLID_OPACITY = 1;
/** The glass walls of an office, as the design copy draws them. */
const GLASS_OPACITY = 0.25;
/** See-through parts are drawn after the solid parts, which they let show through. */
const SEE_THROUGH_RENDER_ORDER = 1;
const MAX_PIXEL_RATIO = 2;
const RGBA_CHANNELS = 4;

/** A lit surface reflects its color over pi, so a light of pi shows it in full. */
const FULL_LIGHT = Math.PI;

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
  /**
   * Sets the light of the rooms, the sky of the windows, and the lamps for a
   * look of the time of day (0092). The day look is the scene as it was; a
   * theme change keeps the look.
   */
  setLook(look: OfficeLook): void;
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

/** The unit box with the top edge of its front pulled down to its foot. */
function slopeGeometryOf(): BufferGeometry {
  const geometry = new BoxGeometry(1, 1, 1);
  const corners = geometry.getAttribute("position");
  for (let index = 0; index < corners.count; index += 1) {
    const isTopFront = corners.getY(index) > 0 && corners.getZ(index) > 0;
    if (isTopFront) corners.setY(index, -corners.getY(index));
  }
  geometry.computeVertexNormals();
  return geometry;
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
  setCellRect(mesh, index, [u0, v0, u1, v1]);
}

function setCellRect(
  mesh: InstancedMesh,
  index: number,
  [u0, v0, u1, v1]: CellRect,
): void {
  const rects = mesh.geometry.getAttribute(
    CELL_RECT_ATTRIBUTE,
  ) as InstancedBufferAttribute;
  rects.setXYZW(index, u0, v0, u1, v1);
  rects.needsUpdate = true;
}

/** One instance of a mesh. */
interface InstanceSlot {
  mesh: InstancedMesh;
  index: number;
}

interface PlacedCharacter {
  agentId: string;
  kind: ArtKind;
  look: CharacterLook;
  home: WorldPoint;
  body: InstanceSlot;
  eyes: InstanceSlot;
  sign: InstanceSlot | null;
  pose: CharacterPose | null;
}

interface MascotGroup {
  kind: ArtKind;
  isFaded: boolean;
  homes: WorldPoint[];
}

/** The mesh of a mascot: one for each kind, and its faded ones apart. */
function mascotKeyOf(kind: ArtKind, isFaded: boolean): string {
  return `${kind}:${isFaded ? "faded" : "solid"}`;
}

/** What decides and what draws the picture of one kind of wall board. */
interface BoardPainting<Board> {
  keyOf: (boards: readonly Board[], pixelRatio: number) => string;
  /** Paints the boards into the canvas, and tells where each one is. */
  paint: (
    canvas: HTMLCanvasElement,
    boards: readonly Board[],
    pixelRatio: number,
  ) => CellRect[];
}

interface BoardLayer<Board> {
  place(boards: readonly Board[]): void;
  /** Paints the picture when it changed, before a drawing. */
  paint(pixelRatio: number): void;
  light(share: number): void;
  /** Forgets the mesh, which `clearContent` disposed. */
  clear(): void;
  dispose(): void;
}

interface BoxMesh {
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

/** The color of an unlit lamp shade, which glows with nothing. */
const UNLIT_GLOW = new Color(0, 0, 0);
/** A pool on a floor or a desk lies flat: the unit square, which faces the viewer, turns to face up. */
const FLAT_TURN = new Quaternion().setFromAxisAngle(
  new Vector3(1, 0, 0),
  -Math.PI / 2,
);

/**
 * The sky picture of the panes, painted for a step in the sky colors of the
 * theme. The texture is marked for upload only here, so a frame that keeps
 * both uploads nothing.
 */
function skyTextureOf(): {
  texture: CanvasTexture;
  paint(step: number, colors: SkyColors): void;
} {
  const canvas = document.createElement("canvas");
  canvas.width = SKY_WIDTH;
  canvas.height = SKY_HEIGHT;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("The sky picture needs a 2D canvas");
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  // Mipmaps would average the few small stars into the sky.
  texture.generateMipmaps = false;
  texture.minFilter = LinearFilter;
  return {
    texture,
    paint(step, colors) {
      paintSky(context, step, colors);
      texture.needsUpdate = true;
    },
  };
}

/** The room props whose shade glows while the lamps are lit (0092/D5). */
const LAMP_SHADE_KINDS: ReadonlySet<PropKind> = new Set([
  "lamp-shade",
  "desk-lamp-shade",
]);

function lightsOf(): { ambient: AmbientLight; direct: DirectionalLight } {
  const direct = new DirectionalLight(
    0xffffff,
    DIRECT_LIGHT_SHARE * FULL_LIGHT,
  );
  direct.position.copy(LIGHT_DIRECTION);
  const ambient = new AmbientLight(0xffffff, AMBIENT_LIGHT_SHARE * FULL_LIGHT);
  return { ambient, direct };
}

/**
 * The canvas is clear where nothing is drawn, so the background of the view
 * shows through it in either theme. `atlas` holds the painted eyes and the
 * sleep sign.
 */
export function createOfficeScene(
  canvas: HTMLCanvasElement,
  initialColors: SceneColors,
  atlas: HTMLCanvasElement,
): OfficeScene {
  const renderer = new WebGLRenderer({ canvas, antialias: false, alpha: true });
  const scene = new Scene();
  const { ambient, direct } = lightsOf();
  scene.add(ambient, direct);
  const camera = new OrthographicCamera();

  const material = new MeshLambertMaterial();
  const glassMaterial = new MeshLambertMaterial({
    transparent: true,
    opacity: GLASS_OPACITY,
    depthWrite: false,
  });
  const sky = skyTextureOf();
  sky.paint(DAY_LOOK.step, initialColors);
  const skyMaterial = skyMaterialOf(sky.texture);
  const poolTexture = poolTextureOf();
  // A pool adds its warm light to what is drawn under it and hides nothing.
  const poolMaterial = new MeshBasicMaterial({
    color: initialColors["lamp-glow"],
    map: poolTexture,
    opacity: POOL_STRENGTH,
    transparent: true,
    blending: AdditiveBlending,
    depthWrite: false,
  });
  const propMaterial = new MeshLambertMaterial({ vertexColors: true });
  const lampShadeMaterial = new MeshLambertMaterial({
    vertexColors: true,
    emissive: UNLIT_GLOW,
    emissiveIntensity: LAMP_GLOW_INTENSITY,
  });
  const mascotMaterial = new MeshLambertMaterial({ vertexColors: true });
  const fadedMascotMaterial = new MeshLambertMaterial({
    vertexColors: true,
    transparent: true,
    opacity: FADED_OPACITY,
  });
  const boxMaterials: Record<BoxShape, Material> = {
    solid: material,
    slope: material,
    "see-through": glassMaterial,
    sky: skyMaterial,
  };
  const litMaterials = [
    material,
    glassMaterial,
    propMaterial,
    lampShadeMaterial,
    mascotMaterial,
    fadedMascotMaterial,
  ];
  for (const each of [...litMaterials, poolMaterial]) seeInFloorView(each);
  const texture = atlasTexture(atlas);
  const eyesMaterial = spriteMaterial(texture, SOLID_OPACITY);
  const fadedEyesMaterial = spriteMaterial(texture, FADED_OPACITY);
  const signMaterial = spriteMaterial(texture, SOLID_OPACITY);
  const nameBoardFont = getComputedStyle(canvas).fontFamily;
  const nameBoards = createBoardLayer<NameBoard>({
    keyOf: (boards, pixelRatio) =>
      nameBoardsKey(boards, pixelRatio, nameBoardFont),
    paint: (picture, boards, pixelRatio) =>
      paintNameBoards(picture, boards, pixelRatio, nameBoardFont),
  });
  const corkBoards = createBoardLayer<CorkBoard>({
    keyOf: corkBoardsKey,
    paint: paintCorkBoards,
  });
  const boardLayers = [nameBoards, corkBoards];
  const boxGeometry = new BoxGeometry(1, 1, 1);
  const slopeGeometry = slopeGeometryOf();
  /** The geometry of each kind's mascot, faded or not, made when first drawn. */
  const mascotGeometries = new Map<string, BufferGeometry>();
  const propGeometries: Record<PropKind, BufferGeometry> = {
    plant: propGeometry("plant"),
    hill: propGeometry("hill"),
    "lamp-base": propGeometry("lamp-base"),
    "lamp-shade": propGeometry("lamp-shade"),
    "water-jug": propGeometry("water-jug"),
    "cup-body": propGeometry("cup-body"),
    "desk-lamp-shade": propGeometry("desk-lamp-shade"),
    "plant-pot": propGeometry("plant-pot"),
  };

  const matrix = new Matrix4();
  const position = new Vector3();
  const scale = new Vector3();
  const noTurn = new Quaternion();
  const color = new Color();
  const glow = new Color();

  let colors = initialColors;
  let look = DAY_LOOK;
  let meshes: InstancedMesh[] = [];
  let poolMesh: InstancedMesh | null = null;
  let meshGeometries: BufferGeometry[] = [];
  let floorViews: readonly FloorView[] = [];
  let boxMeshes: BoxMesh[] = [];
  let tintedPropMeshes: TintedPropMesh[] = [];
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

  /** A mesh with one instance on each home, or none when there is no home. */
  function newMeshOn(
    homes: readonly WorldPoint[],
    geometryFor: (count: number) => BufferGeometry,
    meshMaterial: Material,
  ): InstancedMesh | null {
    if (homes.length === 0) return null;
    return newMesh(
      geometryFor(homes.length),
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
    boxMeshes = [];
    tintedPropMeshes = [];
    characters = [];
    poolMesh = null;
    for (const layer of boardLayers) layer.clear();
  }

  function placeBoxes(boxes: readonly SceneBox[], shape: BoxShape): void {
    const mesh = newMesh(
      (shape === "slope" ? slopeGeometry : boxGeometry).clone(),
      boxes.map(({ center }) => viewOfPartAt(center.y)),
      boxMaterials[shape],
    );
    boxes.forEach(({ center, size }, index) => {
      position.set(center.x, center.y, center.z);
      scale.set(size.x, size.y, size.z);
      mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
    });
    if (shape === "sky") setSkyCells(mesh.geometry, boxes.length);
    boxMeshes.push({ boxes, mesh });
  }

  function placeProps(
    props: readonly ScenePropPlacement[],
    kind: PropKind,
  ): void {
    const mesh = newMesh(
      propGeometries[kind].clone(),
      props.map(({ base }) => viewOfPartAt(base.y)),
      LAMP_SHADE_KINDS.has(kind) ? lampShadeMaterial : propMaterial,
    );
    scale.set(1, 1, 1);
    props.forEach(({ base }, index) => {
      position.set(base.x, base.y, base.z);
      mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
    });
    if (isRoundKind(kind)) {
      tintedPropMeshes.push({ mesh, tone: ROUND_PROP_TONES[kind] });
    }
  }

  /** One mesh for every light pool; it shows only while the lamps are lit. */
  function placePools(pools: readonly LightPool[]): void {
    if (pools.length === 0) return;
    const mesh = newMesh(
      new PlaneGeometry(1, 1),
      pools.map(({ center }) => viewOfPartAt(center.y)),
      poolMaterial,
    );
    pools.forEach(({ facing, center, width, depth }, index) => {
      position.set(center.x, center.y, center.z);
      scale.set(width, depth, 1);
      const turn = facing === "up" ? FLAT_TURN : noTurn;
      mesh.setMatrixAt(index, matrix.compose(position, turn, scale));
    });
    mesh.visible = look.areLampsLit;
    poolMesh = mesh;
  }

  function mascotGeometryOf(kind: ArtKind, isFaded: boolean): BufferGeometry {
    const key = mascotKeyOf(kind, isFaded);
    const known = mascotGeometries.get(key);
    if (known !== undefined) return known;
    const made = mascotGeometry(kind, isFaded);
    mascotGeometries.set(key, made);
    return made;
  }

  /** One mesh for the mascots of each kind, solid or faded, by `mascotKeyOf`. */
  function placeMascots(
    sceneCharacters: readonly SceneCharacter[],
    looks: readonly CharacterLook[],
  ): Map<string, InstancedMesh> {
    const groups = new Map<string, MascotGroup>();
    sceneCharacters.forEach(({ kind, home }, order) => {
      const { isFaded } = looks[order];
      const key = mascotKeyOf(kind, isFaded);
      const group = groups.get(key) ?? { kind, isFaded, homes: [] };
      group.homes.push(home);
      groups.set(key, group);
    });
    const meshes = new Map<string, InstancedMesh>();
    for (const [key, { kind, isFaded, homes }] of groups) {
      const mesh = newMeshOn(
        homes,
        () => mascotGeometryOf(kind, isFaded).clone(),
        isFaded && isSeeThroughWhenFaded(kind)
          ? fadedMascotMaterial
          : mascotMaterial,
      );
      if (mesh !== null) meshes.set(key, mesh);
    }
    return meshes;
  }

  /**
   * The mascots of each kind share a mesh, the solid and the faded ones apart,
   * and the solid and the faded ones share a mesh for their eyes; the asleep
   * ones also have a sign.
   */
  function placeCharacters(sceneCharacters: readonly SceneCharacter[]): void {
    const looks = sceneCharacters.map((entry) => lookOf(entry.status));
    const homesWhere = (matches: (look: CharacterLook) => boolean) =>
      sceneCharacters
        .filter((_, order) => matches(looks[order]))
        .map(({ home }) => home);
    const solidHomes = homesWhere((look) => !look.isFaded);
    const fadedHomes = homesWhere((look) => look.isFaded);
    const bodies = placeMascots(sceneCharacters, looks);
    const eyes = newMeshOn(solidHomes, spriteGeometry, eyesMaterial);
    const fadedEyes = newMeshOn(fadedHomes, spriteGeometry, fadedEyesMaterial);
    const signs = newMeshOn(
      homesWhere((look) => look.hasSleepSign),
      spriteGeometry,
      signMaterial,
    );
    const nextIndex = new Map<InstancedMesh | null, number>();
    const slotIn = (mesh: InstancedMesh | null): InstanceSlot | null => {
      if (mesh === null) return null;
      const index = nextIndex.get(mesh) ?? 0;
      nextIndex.set(mesh, index + 1);
      return { mesh, index };
    };
    sceneCharacters.forEach((entry, order) => {
      const look = looks[order];
      const bodyMesh =
        bodies.get(mascotKeyOf(entry.kind, look.isFaded)) ?? null;
      const body = slotIn(bodyMesh) as InstanceSlot;
      const face = slotIn(look.isFaded ? fadedEyes : eyes) as InstanceSlot;
      const sign = look.hasSleepSign ? slotIn(signs) : null;
      if (sign !== null) setCell(sign.mesh, sign.index, SLEEP_SIGN_CELL);
      characters.push({ ...entry, look, body, eyes: face, sign, pose: null });
    });
  }

  /**
   * The faces of all wall boards of one kind: one mesh and one picture, which
   * is painted only when `keyOf` or the pixel density changes.
   */
  function createBoardLayer<Board extends Omit<SceneBox, "tone">>({
    keyOf,
    paint,
  }: BoardPainting<Board>): BoardLayer<Board> {
    const picture = document.createElement("canvas");
    let pictureTexture = atlasTexture(picture);
    const boardMaterial = spriteMaterial(pictureTexture, SOLID_OPACITY);
    let placed: readonly Board[] = [];
    let mesh: InstancedMesh | null = null;
    let paintedKey: string | null = null;
    let rects: CellRect[] = [];
    /** The pixel density that the placed boards show; null before they do. */
    let shownPixelRatio: number | null = null;

    return {
      place(boards) {
        placed = boards;
        shownPixelRatio = null;
        const placedMesh = newMeshOn(
          boards.map(({ center }) => center),
          spriteGeometry,
          boardMaterial,
        );
        mesh = placedMesh;
        if (placedMesh === null) return;
        boards.forEach((board, index) =>
          placeQuad({ mesh: placedMesh, index }, board),
        );
      },

      paint(pixelRatio) {
        const shownMesh = mesh;
        if (shownMesh === null || shownPixelRatio === pixelRatio) return;
        shownPixelRatio = pixelRatio;
        const key = keyOf(placed, pixelRatio);
        if (key !== paintedKey) {
          rects = paint(picture, placed, pixelRatio);
          // A texture keeps the size of its first upload, so a new picture is a new one.
          pictureTexture.dispose();
          pictureTexture = atlasTexture(picture);
          boardMaterial.uniforms.atlas.value = pictureTexture;
          paintedKey = key;
        }
        rects.forEach((rect, index) => setCellRect(shownMesh, index, rect));
      },

      light(share) {
        boardMaterial.uniforms.tint.value.setScalar(share);
      },

      clear() {
        mesh = null;
      },

      dispose() {
        boardMaterial.dispose();
        pictureTexture.dispose();
      },
    };
  }

  function lightBoards(): void {
    // The papers keep their full color by day, so they stand out from the wall.
    const share = lightShareOf(look.step);
    for (const layer of boardLayers) layer.light(share);
  }

  function placeQuad(slot: InstanceSlot, quad: Omit<SceneBox, "tone">): void {
    position.set(quad.center.x, quad.center.y, quad.center.z);
    scale.set(quad.size.x, quad.size.y, 1);
    slot.mesh.setMatrixAt(slot.index, matrix.compose(position, noTurn, scale));
    slot.mesh.instanceMatrix.needsUpdate = true;
  }

  /** A mascot stands on `base` and breathes by growing from it. */
  function placeBody(slot: InstanceSlot, base: WorldPoint, factor: number) {
    position.set(base.x, base.y, base.z);
    scale.set(factor, factor, factor);
    slot.mesh.setMatrixAt(slot.index, matrix.compose(position, noTurn, scale));
    slot.mesh.instanceMatrix.needsUpdate = true;
  }

  /** A picture on a mascot grows with it from the mascot's base. */
  function breatheFrom(
    base: WorldPoint,
    quad: Omit<SceneBox, "tone">,
    factor: number,
  ): Omit<SceneBox, "tone"> {
    const { center, size } = quad;
    return {
      center: {
        x: base.x + (center.x - base.x) * factor,
        y: base.y + (center.y - base.y) * factor,
        z: center.z,
      },
      size: { ...size, x: size.x * factor, y: size.y * factor },
    };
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
      const { home, body, eyes, sign } = character;
      const base = { ...home, y: home.y + liftToWorld(pose.lift) };
      placeBody(body, base, pose.scale);
      placeQuad(
        eyes,
        breatheFrom(base, eyesQuadAt(home, pose.lift), pose.scale),
      );
      setCell(
        eyes.mesh,
        eyes.index,
        cellIndexOf(
          eyeVariantOf(character.look, pose.areEyesClosed),
          eyeInkOf(character.kind),
        ),
      );
      if (sign !== null) {
        placeQuad(sign, sleepSignQuadAt(home, pose.lift, pose.signLift));
      }
    }
  }

  function paint(): void {
    for (const { boxes, mesh } of boxMeshes) {
      if (mesh.material === skyMaterial) continue;
      boxes.forEach((box, index) =>
        mesh.setColorAt(index, color.set(colors[box.tone])),
      );
      if (mesh.instanceColor !== null) mesh.instanceColor.needsUpdate = true;
    }
    tintRoundProps(tintedPropMeshes, colors);
  }

  /** The color that the lamp shades glow with in the look, or none. */
  function glowOf(): Color {
    return look.areLampsLit ? glow.set(colors["lamp-glow"]) : UNLIT_GLOW;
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

  lightBoards();

  return {
    setContent(content) {
      clearContent();
      depth = content.depth;
      floorViews = content.floorViews;
      const groups = meshGroupsOf(content);
      for (const [shape, boxes] of groups.boxes) placeBoxes(boxes, shape);
      for (const [kind, props] of groups.props) placeProps(props, kind);
      placeCharacters(content.characters);
      nameBoards.place(content.nameBoards);
      corkBoards.place(content.corkBoards);
      placePools(lightPoolsOf(content));
      paint();
    },

    setColors(nextColors) {
      colors = nextColors;
      sky.paint(look.step, colors);
      poolMaterial.color.set(colors["lamp-glow"]);
      lampShadeMaterial.emissive.set(glowOf());
      paint();
    },

    setLook(nextLook) {
      if (nextLook.step !== look.step) sky.paint(nextLook.step, colors);
      look = nextLook;
      if (poolMesh !== null) poolMesh.visible = look.areLampsLit;
      const share = lightShareOf(look.step);
      ambient.intensity = AMBIENT_LIGHT_SHARE * FULL_LIGHT * share;
      direct.intensity = DIRECT_LIGHT_SHARE * FULL_LIGHT * share;
      lampShadeMaterial.emissive.set(glowOf());
      poolMaterial.opacity = POOL_STRENGTH * poolShareOf(look.step);
      lightBoards();
    },

    draw(frame) {
      resize(frame);
      for (const layer of boardLayers) layer.paint(drawnSize.pixelRatio);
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
      boxGeometry.dispose();
      slopeGeometry.dispose();
      for (const geometry of mascotGeometries.values()) geometry.dispose();
      for (const geometry of Object.values(propGeometries)) geometry.dispose();
      for (const each of [
        ...litMaterials,
        skyMaterial,
        poolMaterial,
        eyesMaterial,
        fadedEyesMaterial,
        signMaterial,
      ]) {
        each.dispose();
      }
      texture.dispose();
      sky.texture.dispose();
      for (const layer of boardLayers) layer.dispose();
      poolTexture.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}
