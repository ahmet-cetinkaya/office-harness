// SPDX-License-Identifier: AGPL-3.0-or-later

// The close of the app window while text is unsaved (0104). The shell holds
// the window and decides; the page only reports and asks.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** The event of the shell for a close that it stopped. */
const CLOSE_REQUESTED_EVENT = "office://close-requested";

/** A call that fails keeps the window as the shell decides it, so none of
 * these has a failure for the person to act on. */
async function tell(command: string, args?: Record<string, unknown>) {
  try {
    await invoke(command, args);
  } catch {
    // The shell closes the window on a later request by itself.
  }
}

/** True holds the window at its next close. */
export const setUnsavedText = (hasUnsavedText: boolean): Promise<void> =>
  tell("set_unsaved_text", { hasUnsavedText });

/** Says that the question about the text shows. */
export const confirmCloseQuestion = (): Promise<void> =>
  tell("confirm_close_question");

export const closeAppWindow = (): Promise<void> => tell("close_window");

/** Calls `onclose` for each close that the shell stopped; returns the stop. */
export function onCloseRequested(onclose: () => void): () => void {
  const listening = listen(CLOSE_REQUESTED_EVENT, onclose).catch(
    () => () => {},
  );
  return () => void listening.then((stop) => stop());
}
