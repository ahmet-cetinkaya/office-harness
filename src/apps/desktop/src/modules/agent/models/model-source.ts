// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ModelListAnswer, ModelListQuery } from "./model-list";

/** The context key under which the app offers what the Model lists hold. */
export const MODEL_SOURCE = Symbol("model source");

/** What the Model field asks the app, so that no form passes it on (0103/D8). */
export interface ModelSource {
  /** The commands of every agent, archived ones too, and of every template. */
  usedCommands: () => string[];
  /** Asks a program for its models; it rejects when the office does not answer. */
  askModels: (query: ModelListQuery) => Promise<ModelListAnswer>;
}
