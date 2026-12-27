// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  namesOfDroppedFiles,
  readDroppedFile,
  toCoreRequestError,
} from "../../../core/api";
import { refusalText } from "../models/attachment";

/** Gives one file of a drop, or fails with the text that says why not. */
export type FileSource = () => Promise<File>;

/**
 * The files of the last drop that the web view gave the page without its files
 * (0090/FR-010), or none where the core knows none, as outside Linux. Each one
 * is read only when it is its turn, so a large drop is never held whole.
 */
export async function droppedFileSources(
  namesOf: typeof namesOfDroppedFiles = namesOfDroppedFiles,
  read: typeof readDroppedFile = readDroppedFile,
): Promise<FileSource[]> {
  const drop = await namesOf().catch(() => null);
  if (drop === null) return [];
  return drop.names.map((name, place) => async () => {
    try {
      return new File([await read(drop.drop_number, place)], name);
    } catch (rejection) {
      const { message } = toCoreRequestError(rejection);
      throw new Error(refusalText(name, message), { cause: rejection });
    }
  });
}
