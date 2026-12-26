// SPDX-License-Identifier: AGPL-3.0-or-later

import { afterEach, describe, expect, test } from "bun:test";
import type { SystemReading } from "../models/system-values";
import {
  readGraphicsRenderer,
  readSystem,
  setAgentKindsSource,
  setSystemReader,
} from "./system-info";

const RENDERER = "Mesa Intel(R) Graphics";
const CORE_ANSWER = {
  operatingSystem: "Ubuntu 24.04.1 LTS",
  architecture: "x86_64",
  displayServer: "Wayland",
  computerName: "work-pc",
  accountName: "person",
  homeFolder: "/home/person",
};

type CoreAnswers = Record<string, unknown>;

function installTauri(answers: CoreAnswers): void {
  const internals = {
    async invoke(command: string) {
      const answer = answers[command];
      if (answer instanceof Error) throw answer;
      return answer;
    },
  };
  Object.assign(globalThis, { window: globalThis });
  Object.assign(globalThis, { __TAURI_INTERNALS__: internals });
}

function webglContext(extensions: Record<string, unknown>) {
  return {
    getExtension: (name: string) => extensions[name] ?? null,
    getParameter: (parameter: number) =>
      parameter === 37446 ? RENDERER : null,
  };
}

function canvasWith(
  contexts: Record<string, unknown>,
): () => HTMLCanvasElement {
  return () =>
    ({
      getContext: (name: string) => contexts[name] ?? null,
    }) as unknown as HTMLCanvasElement;
}

afterEach(() => {
  Reflect.deleteProperty(globalThis, "__TAURI_INTERNALS__");
  setSystemReader(null);
  setAgentKindsSource(null);
});

describe("readGraphicsRenderer", () => {
  test("reads the unmasked renderer of a webgl2 context", () => {
    const context = webglContext({
      WEBGL_debug_renderer_info: { UNMASKED_RENDERER_WEBGL: 37446 },
    });
    expect(readGraphicsRenderer(canvasWith({ webgl2: context }))).toEqual({
      graphicsAvailable: true,
      graphicsRenderer: RENDERER,
    });
  });

  test("falls back to a webgl context when webgl2 gives none", () => {
    const context = webglContext({
      WEBGL_debug_renderer_info: { UNMASKED_RENDERER_WEBGL: 37446 },
    });
    expect(readGraphicsRenderer(canvasWith({ webgl: context }))).toEqual({
      graphicsAvailable: true,
      graphicsRenderer: RENDERER,
    });
  });

  test("a context without the extension is available with no renderer", () => {
    expect(
      readGraphicsRenderer(canvasWith({ webgl2: webglContext({}) })),
    ).toEqual({ graphicsAvailable: true, graphicsRenderer: null });
  });

  test("the made-up name of the Linux web view is no renderer, on macOS it is one", () => {
    const context = {
      ...webglContext({
        WEBGL_debug_renderer_info: { UNMASKED_RENDERER_WEBGL: 37446 },
      }),
      getParameter: () => "Apple GPU",
    };
    const rendererOn = (platform: string) => {
      const before = globalThis.navigator;
      Object.defineProperty(globalThis, "navigator", {
        value: { platform },
        configurable: true,
      });
      try {
        return readGraphicsRenderer(canvasWith({ webgl2: context }))
          .graphicsRenderer;
      } finally {
        Object.defineProperty(globalThis, "navigator", {
          value: before,
          configurable: true,
        });
      }
    };

    expect(rendererOn("Linux x86_64")).toBeNull();
    expect(rendererOn("MacIntel")).toBe("Apple GPU");
  });

  test("no context means no 3D drawing", () => {
    expect(readGraphicsRenderer(canvasWith({}))).toEqual({
      graphicsAvailable: false,
      graphicsRenderer: null,
    });
  });

  test("a canvas that cannot be made means no 3D drawing", () => {
    const failing = () => {
      throw new Error("no canvas");
    };
    expect(readGraphicsRenderer(failing)).toEqual({
      graphicsAvailable: false,
      graphicsRenderer: null,
    });
  });
});

describe("readSystem", () => {
  test("gives the values of the core, the version, and the kinds, and the values to remove", async () => {
    installTauri({
      system_info: CORE_ANSWER,
      "plugin:app|version": "1.2.3",
    });
    setAgentKindsSource(() => ["claude", "codex", "other"]);

    const reading = await readSystem();

    expect(reading.values).toMatchObject({
      appVersion: "1.2.3",
      operatingSystem: "Ubuntu 24.04.1 LTS",
      architecture: "x86_64",
      displayServer: "Wayland",
      agentKinds: ["claude", "codex", "other"],
    });
    expect(reading.redactions).toEqual({
      computerName: "work-pc",
      accountName: "person",
      homeFolder: "/home/person",
    });
  });

  test("the kinds are null while the app is not connected", async () => {
    installTauri({ system_info: CORE_ANSWER, "plugin:app|version": "1.2.3" });

    expect((await readSystem()).values.agentKinds).toBeNull();
  });

  test("a failed read gives null values and removes nothing", async () => {
    installTauri({
      system_info: new Error("failed"),
      "plugin:app|version": new Error("failed"),
    });

    const reading = await readSystem();

    expect(reading.values).toMatchObject({
      appVersion: null,
      operatingSystem: null,
      architecture: null,
      displayServer: null,
    });
    expect(reading.redactions).toEqual({
      computerName: "",
      accountName: "",
      homeFolder: "",
    });
  });

  test("a replaced reader gives its own values, and null puts the real one back", async () => {
    const replaced: SystemReading = {
      values: {
        appVersion: "9.9.9",
        operatingSystem: "Test OS",
        architecture: "test-arch",
        graphicsRenderer: "Test GPU",
        graphicsAvailable: true,
        displayServer: "X11",
        agentKinds: [],
      },
      redactions: { computerName: "a", accountName: "b", homeFolder: "c" },
    };
    setSystemReader(async () => replaced);
    expect(await readSystem()).toBe(replaced);

    installTauri({ system_info: CORE_ANSWER, "plugin:app|version": "1.2.3" });
    setSystemReader(null);
    expect((await readSystem()).values.appVersion).toBe("1.2.3");
  });
});
