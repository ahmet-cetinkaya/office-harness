// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  readAppVersion,
  readSystemInfo,
  type SystemInfo,
} from "../../../core/api/tauri-core-client";
import { dataFolderPlatform } from "../../../core/connection/data-folder-place";
import type {
  Redactions,
  SystemReading,
  SystemValues,
} from "../models/system-values";

const WEBGL_CONTEXTS = ["webgl2", "webgl"] as const;
const RENDERER_EXTENSION = "WEBGL_debug_renderer_info";
/** The web view of Linux gives this name to every page, whatever draws. */
const MADE_UP_RENDERER = "Apple GPU";
const LOSE_CONTEXT_EXTENSION = "WEBGL_lose_context";

/** What the 3D probe found: no context, a context with no renderer text, or both. */
export interface GraphicsReading {
  graphicsAvailable: boolean;
  graphicsRenderer: string | null;
}

type SystemReader = () => Promise<SystemReading>;
type AgentKindsSource = () => string[] | null;

let replacedReader: SystemReader | null = null;
let agentKindsSource: AgentKindsSource = () => null;

/** Tests give the values; null puts the real reader back (0072/A17, D6). */
export function setSystemReader(reader: SystemReader | null): void {
  replacedReader = reader;
}

/**
 * The app gives the kinds of the agents of the office snapshot, or null while
 * it is not connected; only kinds reach the issue, never a command.
 */
export function setAgentKindsSource(source: AgentKindsSource | null): void {
  agentKindsSource = source ?? (() => null);
}

function rendererOf(context: WebGLRenderingContext): string | null {
  try {
    const extension = context.getExtension(RENDERER_EXTENSION);
    if (extension === null) return null;
    const renderer: unknown = context.getParameter(
      extension.UNMASKED_RENDERER_WEBGL,
    );
    const isMadeUp =
      renderer === MADE_UP_RENDERER && dataFolderPlatform() === "linux";
    return typeof renderer === "string" && renderer !== "" && !isMadeUp
      ? renderer
      : null;
  } catch {
    return null;
  } finally {
    context.getExtension(LOSE_CONTEXT_EXTENSION)?.loseContext();
  }
}

/** The renderer text of the 3D drawing system of the web view. */
export function readGraphicsRenderer(
  createCanvas: () => HTMLCanvasElement = () =>
    document.createElement("canvas"),
): GraphicsReading {
  try {
    const canvas = createCanvas();
    for (const name of WEBGL_CONTEXTS) {
      const context = canvas.getContext(name) as WebGLRenderingContext | null;
      if (context !== null) {
        return {
          graphicsAvailable: true,
          graphicsRenderer: rendererOf(context),
        };
      }
    }
  } catch {
    // A web view that cannot make a canvas has no 3D drawing.
  }
  return { graphicsAvailable: false, graphicsRenderer: null };
}

async function settled<Value>(read: Promise<Value>): Promise<Value | null> {
  try {
    return await read;
  } catch {
    return null;
  }
}

/** An empty text replaces nothing, so a value the app could not read removes nothing. */
function redactionsOf(info: SystemInfo | null): Redactions {
  return {
    computerName: info?.computerName ?? "",
    accountName: info?.accountName ?? "",
    homeFolder: info?.homeFolder ?? "",
  };
}

async function readFromApp(): Promise<SystemReading> {
  const [info, appVersion] = await Promise.all([
    settled(readSystemInfo()),
    settled(readAppVersion()),
  ]);
  const values: SystemValues = {
    appVersion,
    operatingSystem: info?.operatingSystem ?? null,
    architecture: info?.architecture ?? null,
    ...readGraphicsRenderer(),
    displayServer: info?.displayServer ?? null,
    agentKinds: agentKindsSource(),
  };
  return { values, redactions: redactionsOf(info) };
}

/** The values for the System lines of an issue and the values to remove from it. */
export function readSystem(): Promise<SystemReading> {
  return (replacedReader ?? readFromApp)();
}
