// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  Color,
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
import { propGeometry } from "./furniture";
import {
  characterQuadAt,
  EMPTY_DEPTH,
  sleepSignQuadAt,
  viewMatrix,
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

/** The two faces of a box that the fixed view shows: with no side slant, no side shows. */
type Face = keyof FaceColors;
const FACES: readonly Face[] = ["top", "front"];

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
  return face === "top" ? square.rotateX(-QUARTER_TURN) : square;
}

/** Sets `position` to the centre of a face of the box and `scale` to its size. */
function placeFace(
  face: Face,
  box: SceneBox,
  position: Vector3,
  scale: Vector3,
): void {
  const { center, size } = box;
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

  const material = new MeshBasicMaterial();
  const glassMaterial = new MeshBasicMaterial({
    transparent: true,
    opacity: GLASS_OPACITY,
    depthWrite: false,
  });
  const propMaterial = new MeshBasicMaterial({ vertexColors: true });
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
  let spriteGeometries: BufferGeometry[] = [];
  let faceMeshes: FaceMesh[] = [];
  let characters: PlacedCharacter[] = [];
  let depth = EMPTY_DEPTH;
  let drawnSize = { width: 0, height: 0, pixelRatio: 0 };

  function newMesh(
    geometry: BufferGeometry,
    count: number,
    meshMaterial: Material,
  ): InstancedMesh {
    const mesh = new InstancedMesh(geometry, meshMaterial, count);
    // The bounds of all instances span the whole building, so culling saves nothing.
    mesh.frustumCulled = false;
    if (meshMaterial.transparent) mesh.renderOrder = SEE_THROUGH_RENDER_ORDER;
    meshes.push(mesh);
    scene.add(mesh);
    return mesh;
  }

  function newSpriteMesh(
    count: number,
    meshMaterial: ShaderMaterial,
  ): InstancedMesh {
    const geometry = spriteGeometry(count);
    spriteGeometries.push(geometry);
    return newMesh(geometry, count, meshMaterial);
  }

  function clearContent(): void {
    for (const mesh of meshes) {
      scene.remove(mesh);
      mesh.dispose();
    }
    for (const geometry of spriteGeometries) geometry.dispose();
    meshes = [];
    spriteGeometries = [];
    faceMeshes = [];
    characters = [];
  }

  function placeFaces(
    boxes: readonly SceneBox[],
    meshMaterial: MeshBasicMaterial,
  ): void {
    if (boxes.length === 0) return;
    for (const [face, geometry] of faceGeometries) {
      const mesh = newMesh(geometry, boxes.length, meshMaterial);
      boxes.forEach((box, index) => {
        placeFace(face, box, position, scale);
        mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
      });
      faceMeshes.push({ face, boxes, mesh });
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
      const mesh = newMesh(geometry, ofKind.length, propMaterial);
      ofKind.forEach(({ base }, index) => {
        position.set(base.x, base.y, base.z);
        mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
      });
    }
  }

  /** The faded and the solid characters each share a mesh; the asleep ones also have a sign. */
  function placeCharacters(sceneCharacters: readonly SceneCharacter[]): void {
    const looks = sceneCharacters.map((entry) => lookOf(entry.status));
    const fadedCount = looks.filter((look) => look.isFaded).length;
    const signCount = looks.filter((look) => look.hasSleepSign).length;
    const solidCount = sceneCharacters.length - fadedCount;
    const solid =
      solidCount > 0 ? newSpriteMesh(solidCount, pictureMaterial) : null;
    const faded =
      fadedCount > 0 ? newSpriteMesh(fadedCount, fadedMaterial) : null;
    const signs = signCount > 0 ? newSpriteMesh(signCount, signMaterial) : null;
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

  function paint(): void {
    for (const { face, boxes, mesh } of faceMeshes) {
      boxes.forEach((box, index) =>
        mesh.setColorAt(index, color.set(colors[box.tone][face])),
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
