// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  AGENT_LANGUAGE_KEY,
  listedTagOf,
  NO_LANGUAGE,
  SYSTEM_LANGUAGE_KEY,
} from "../models/agent-languages";

/** The typed face of the two language settings. */
export function createAgentLanguageService(client: CoreClient) {
  const read = async (key: string): Promise<string> => {
    const setting = (await client.sendRequest("settings.get", { key })) as {
      value?: unknown;
    } | null;
    return typeof setting?.value === "string" ? setting.value : NO_LANGUAGE;
  };
  const write = async (key: string, value: string): Promise<void> => {
    await client.sendRequest("settings.set", { key, value });
  };
  return {
    readChoice: () => read(AGENT_LANGUAGE_KEY),
    writeChoice: (tag: string) => write(AGENT_LANGUAGE_KEY, tag),
    readSystemLanguage: () => read(SYSTEM_LANGUAGE_KEY),
    writeSystemLanguage: (tag: string) => write(SYSTEM_LANGUAGE_KEY, tag),
  };
}

/**
 * Tells the office the system language of this window, for the agents that
 * start with no window open (0099/FR-001). It writes only a change, and
 * nothing when the web view reports no language.
 */
export async function reportSystemLanguage(
  client: CoreClient,
  reported: string | undefined,
): Promise<void> {
  const tag = listedTagOf(reported);
  if (tag === null) return;
  const service = createAgentLanguageService(client);
  if ((await service.readSystemLanguage()) === tag) return;
  await service.writeSystemLanguage(tag);
}
