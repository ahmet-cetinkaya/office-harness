// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import type { CeoGuideView } from "../models/ceo-guide";

/** The typed face of the three CEO guide requests (0073 contract). */
export function createCeoGuideService(client: CoreClient) {
  return {
    get: async (): Promise<CeoGuideView> =>
      (await client.sendRequest("ceo_guide.get", {})) as CeoGuideView,
    save: async (text: string): Promise<CeoGuideView> =>
      (await client.sendRequest("ceo_guide.save", { text })) as CeoGuideView,
    reset: async (): Promise<CeoGuideView> =>
      (await client.sendRequest("ceo_guide.reset", {})) as CeoGuideView,
  };
}
