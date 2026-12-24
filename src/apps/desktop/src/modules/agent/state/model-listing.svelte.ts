// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  listingPresetOf,
  NOT_ASKED,
  OFFICE_DID_NOT_ANSWER,
  type ModelListAnswer,
  type ModelListing,
} from "../models/model-list";
import type { ModelSource } from "../models/model-source";

/**
 * What one form knows of the model list of its program. Both fields share it,
 * and it asks only when a list opens or the person presses Refresh.
 */
export function createModelListing(
  source: ModelSource | undefined,
  /** The program and the agent of the form now. */
  target: () => { program: string; agentId?: string },
) {
  let known = $state.raw<{ program: string; listing: ModelListing }>({
    program: "",
    listing: NOT_ASKED,
  });

  const listing = (): ModelListing =>
    known.program === target().program ? known.listing : NOT_ASKED;

  async function askOffice(
    preset: string,
    isRefresh: boolean,
  ): Promise<ModelListAnswer> {
    if (source === undefined) return OFFICE_DID_NOT_ANSWER;
    const { agentId } = target();
    try {
      return await source.askModels({ preset, agentId, isRefresh });
    } catch {
      return OFFICE_DID_NOT_ANSWER;
    }
  }

  async function ask(isRefresh: boolean): Promise<void> {
    const { program } = target();
    const preset = listingPresetOf(program);
    const before = listing();
    if (preset === null || before.isAsking) return;
    const asking = { program, listing: { ...before, isAsking: true } };
    known = asking;
    const answer = await askOffice(preset, isRefresh);
    // The person can change the preset meanwhile; only the answer for the
    // newest ask shows.
    if (known !== asking) return;
    const list = answer.list ?? before.list;
    known = { program, listing: { ...answer, list, isAsking: false } };
  }

  return {
    get current(): ModelListing {
      return listing();
    },
    open: (): Promise<void> => ask(false),
    refresh: (): Promise<void> => ask(true),
  };
}

export type ModelListingState = ReturnType<typeof createModelListing>;
