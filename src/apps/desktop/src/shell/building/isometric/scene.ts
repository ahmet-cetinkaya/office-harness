// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  AmbientLight,
  BoxGeometry,
  CapsuleGeometry,
  Color,
  CylinderGeometry,
  DirectionalLight,
  IcosahedronGeometry,
  InstancedMesh,
  Matrix4,
  MeshLambertMaterial,
  OctahedronGeometry,
  OrthographicCamera,
  Quaternion,
  Scene,
  Vector3,
  WebGLRenderer,
  type BufferGeometry,
} from "three";
import {
  lookOf,
  type CharacterLook,
} from "../../assets/characters/character-eyes";
import {
  CHARACTER_KINDS,
  type CharacterKind,
} from "../../assets/characters/character-kind";
import { KIND_COLORS } from "./art/character-colors";
import { characterPose, type CharacterPose } from "./character-pose";
import {
  CHARACTER_SIZE,
  EMPTY_DEPTH,
  liftToWorld,
  viewMatrix,
  type SceneBox,
  type SceneCharacter,
  type SceneContent,
  type ViewWindow,
  type WorldPoint,
} from "./isometric-layout";
import type { SceneColors } from "./scene-colors";

/*
 * The drawn building of the Isometric style (0051/D2, D7). It draws only when
 * asked: the view calls `draw` on a scroll frame, a data change, a resize, or
 * a motion tick, and never on its own. Every box of the rooms and desks is one
 * instance of a single box mesh, and the characters of one kind share one
 * mesh, so a frame is a handful of draw calls at any office size.
 */

/** A faded character lies halfway between its own color and the floor. */
const FADED_SHARE = 0.5;
const WHITE_LIGHT = 0xffffff;
const AMBIENT_INTENSITY = 1.2;
const SUN_INTENSITY = 1.6;
const SUN_DIRECTION = new Vector3(-0.35, 1, 0.6);
const MAX_PIXEL_RATIO = 2;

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
  /** Colors the rooms and the faded characters for a new theme. */
  setColors(colors: SceneColors): void;
  draw(frame: SceneFrame): void;
  /** Frees every geometry, material, and the drawing context. */
  dispose(): void;
}

/** A shape of unit height standing on y = 0, one per character kind. */
function kindGeometry(kind: CharacterKind): BufferGeometry {
  const shapes: Record<CharacterKind, () => BufferGeometry> = {
    claude: () => new IcosahedronGeometry(0.5, 1),
    codex: () => new BoxGeometry(1, 1, 1),
    gemini: () => new OctahedronGeometry(0.5),
    opencode: () => new CylinderGeometry(0.5, 0.5, 1, 8),
    general: () => new CapsuleGeometry(0.4, 0.2, 2, 8),
  };
  return shapes[kind]().translate(0, 0.5, 0);
}

interface PlacedCharacter {
  agentId: string;
  kind: CharacterKind;
  look: CharacterLook;
  home: WorldPoint;
  mesh: InstancedMesh;
  index: number;
  pose: CharacterPose | null;
}

function isSamePose(first: CharacterPose, second: CharacterPose): boolean {
  return (
    first.lift === second.lift &&
    first.scale === second.scale &&
    first.areEyesClosed === second.areEyesClosed
  );
}

/**
 * The canvas is clear where nothing is drawn, so the background of the view
 * shows through it in either theme.
 */
export function createOfficeScene(
  canvas: HTMLCanvasElement,
  initialColors: SceneColors,
): OfficeScene {
  const renderer = new WebGLRenderer({ canvas, antialias: false, alpha: true });
  const scene = new Scene();
  const camera = new OrthographicCamera();
  const sun = new DirectionalLight(WHITE_LIGHT, SUN_INTENSITY);
  sun.position.copy(SUN_DIRECTION);
  scene.add(new AmbientLight(WHITE_LIGHT, AMBIENT_INTENSITY), sun);

  const material = new MeshLambertMaterial();
  const boxGeometry = new BoxGeometry(1, 1, 1);
  const kindGeometries = new Map(
    CHARACTER_KINDS.map((kind) => [kind, kindGeometry(kind)]),
  );

  const matrix = new Matrix4();
  const position = new Vector3();
  const scale = new Vector3();
  const noTurn = new Quaternion();
  const color = new Color();
  const floorColor = new Color();

  let colors = initialColors;
  let meshes: InstancedMesh[] = [];
  let boxes: readonly SceneBox[] = [];
  let boxMesh: InstancedMesh | null = null;
  let characters: PlacedCharacter[] = [];
  let depth = EMPTY_DEPTH;
  let drawnSize = { width: 0, height: 0, pixelRatio: 0 };

  function newMesh(geometry: BufferGeometry, count: number): InstancedMesh {
    const mesh = new InstancedMesh(geometry, material, count);
    // The bounds of all instances span the whole building, so culling saves nothing.
    mesh.frustumCulled = false;
    meshes.push(mesh);
    scene.add(mesh);
    return mesh;
  }

  function clearContent(): void {
    for (const mesh of meshes) {
      scene.remove(mesh);
      mesh.dispose();
    }
    meshes = [];
    boxes = [];
    boxMesh = null;
    characters = [];
  }

  function placeBoxes(): void {
    if (boxes.length === 0) return;
    const mesh = newMesh(boxGeometry, boxes.length);
    boxes.forEach((box, index) => {
      position.set(box.center.x, box.center.y, box.center.z);
      scale.set(box.size.x, box.size.y, box.size.z);
      mesh.setMatrixAt(index, matrix.compose(position, noTurn, scale));
    });
    boxMesh = mesh;
  }

  function placeCharacters(sceneCharacters: readonly SceneCharacter[]): void {
    for (const [kind, geometry] of kindGeometries) {
      const ofKind = sceneCharacters.filter((entry) => entry.kind === kind);
      if (ofKind.length === 0) continue;
      const mesh = newMesh(geometry, ofKind.length);
      ofKind.forEach((entry, index) => {
        const look = lookOf(entry.status);
        characters.push({ ...entry, look, mesh, index, pose: null });
      });
    }
  }

  function paint(): void {
    boxes.forEach((box, index) =>
      boxMesh?.setColorAt(index, color.set(colors[box.tone])),
    );
    floorColor.set(colors.floor);
    for (const { mesh, index, look, kind } of characters) {
      color.set(KIND_COLORS[kind]);
      if (look.isFaded) color.lerp(floorColor, FADED_SHARE);
      mesh.setColorAt(index, color);
    }
    for (const mesh of meshes) {
      if (mesh.instanceColor !== null) mesh.instanceColor.needsUpdate = true;
    }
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
      const { home } = character;
      position.set(home.x, home.y + liftToWorld(pose.lift), home.z);
      scale.set(
        CHARACTER_SIZE.width * pose.scale,
        CHARACTER_SIZE.height * pose.scale,
        CHARACTER_SIZE.depth * pose.scale,
      );
      character.mesh.setMatrixAt(
        character.index,
        matrix.compose(position, noTurn, scale),
      );
      character.mesh.instanceMatrix.needsUpdate = true;
    }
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
      boxes = content.boxes;
      placeBoxes();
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

    dispose() {
      clearContent();
      boxGeometry.dispose();
      for (const geometry of kindGeometries.values()) geometry.dispose();
      material.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
    },
  };
}
