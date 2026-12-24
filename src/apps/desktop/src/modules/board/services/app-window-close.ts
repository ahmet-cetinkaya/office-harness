// SPDX-License-Identifier: AGPL-3.0-or-later

// Keeps the app window open while the card page holds typed text (0104/FR-010).

import type { CardPageStore } from "../state/card-page-state";

/** The calls of the shell, so that a test can stand in for them. */
export interface AppWindowClose {
  setUnsavedText: (hasUnsavedText: boolean) => Promise<void>;
  confirmCloseQuestion: () => Promise<void>;
  close: () => Promise<void>;
  onCloseRequested: (onclose: () => void) => () => void;
}

/** Reports the typed text to the shell and asks when it stops a close. */
export function holdWindowForText(
  store: CardPageStore,
  appWindow: AppWindowClose,
): () => void {
  let reported: boolean | null = null;
  const stopReporting = store.subscribe(() => {
    const hasUnsavedText = store.unsavedParts().length > 0;
    if (hasUnsavedText === reported) return;
    reported = hasUnsavedText;
    void appWindow.setUnsavedText(hasUnsavedText);
  });
  const stopListening = appWindow.onCloseRequested(() => {
    store.askToClose(() => void appWindow.close());
    void appWindow.confirmCloseQuestion();
  });
  return () => {
    stopReporting();
    stopListening();
  };
}
