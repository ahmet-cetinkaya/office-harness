// SPDX-License-Identifier: AGPL-3.0-or-later

// The search by meaning of a mocked office (0120). It answers the requests of
// the window itself, so no test asks a model program of this computer.

import type { Page } from "@playwright/test";
import type {
  MeaningOverview,
  ModelProgram,
  Reach,
} from "../../src/modules/search-by-meaning/models/meaning";

export interface MeaningMockOptions {
  /** What the setting is at the start; off when left out. */
  overview?: Partial<MeaningOverview>;
  /** The programs of this computer. */
  found?: ModelProgram[];
  /** The programs at other addresses. */
  elsewhere?: ModelProgram[];
  /** Another reach at the switch on than the one that the window shows. */
  reachAtSwitchOn?: Reach;
  /** An office older than the window, which knows no cancel. */
  isOlderOffice?: boolean;
}

export interface MeaningMock {
  answer(kind: string, fields: Record<string, unknown>): unknown;
  /** The `memory.meaning.set` requests, in order. */
  sets: Record<string, unknown>[];
  /** Holds the next answer to a request with this kind and address. */
  hold(kind: string, address?: string): void;
  /** Lets the held answer go, as an answer or as the refusal that it is. */
  release(): void;
  /** The office changes the state, and its event goes to the window. */
  change(changes: Partial<MeaningOverview>): void;
}

declare global {
  interface Window {
    __mockMeaning?: MeaningMock;
  }
}

export const OFF: MeaningOverview = {
  enabled: false,
  address: null,
  program: null,
  model: null,
  reach: null,
  state: "off",
  reason: null,
  prepared: 0,
  total: 0,
  failed: 0,
  unknown_secrets: [],
};

export async function installMockMeaning(
  page: Page,
  options: MeaningMockOptions = {},
): Promise<void> {
  await page.addInitScript(
    ({ mock, off }) => {
      let overview = { ...off, ...mock.overview };
      const sets: Record<string, unknown>[] = [];
      const refuse = (field: string, rule: string, more: object): never => {
        const message = `refused: ${rule}`;
        throw {
          code: "invalid",
          message,
          fields: [{ field, rule, message, ...more }],
        };
      };
      const programs = [...(mock.found ?? []), ...(mock.elsewhere ?? [])];
      const programAt = (address: unknown) =>
        programs.find((program) => program.address === address) ??
        refuse("address", "program_unreachable", {});
      const set = (fields: Record<string, unknown>) => {
        sets.push(fields);
        if (fields.enabled !== true) {
          overview = { ...overview, enabled: false, state: "off" };
          return overview;
        }
        const { address, program, reach } = programAt(fields.address);
        const reachNow = mock.reachAtSwitchOn ?? reach;
        if (fields.confirmed_reach !== reachNow) {
          refuse("address", "confirm_needed", { reach: reachNow });
        }
        overview = {
          ...overview,
          enabled: true,
          address,
          program,
          reach: reachNow,
          model: String(fields.model),
          state: "preparing",
          reason: null,
          total: 2000,
        };
        return overview;
      };
      const answerNow = (kind: string, fields: Record<string, unknown>) => {
        if (kind === "memory.meaning.set") return set(fields);
        if (kind === "memory.meaning.get") return overview;
        return {
          programs:
            fields.address === undefined
              ? (mock.found ?? [])
              : [programAt(fields.address)],
        };
      };
      let heldRequest: { kind: string; address?: string } | null = null;
      let release = () => {};
      let isCancelled = false;
      const cancel = () => {
        if (mock.isOlderOffice)
          throw { code: "not_found", message: "unknown request" };
        isCancelled = true;
        release();
        return overview;
      };
      window.__mockMeaning = {
        sets,
        async answer(kind, fields) {
          if (kind === "memory.meaning.cancel") return cancel();
          const isHeld =
            heldRequest?.kind === kind &&
            heldRequest.address === fields.address;
          if (isHeld) {
            heldRequest = null;
            await new Promise<void>((resolve) => (release = resolve));
            if (isCancelled) refuse("enabled", "cancelled", {});
          }
          return answerNow(kind, fields);
        },
        hold: (kind, address) => void (heldRequest = { kind, address }),
        release: () => release(),
        change(changes) {
          overview = { ...overview, ...changes };
          window.__mockCore.pushEvent({
            type: "memory.meaning.changed",
            ...overview,
          });
        },
      };
    },
    { mock: options, off: OFF },
  );
}
