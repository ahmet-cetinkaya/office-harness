// SPDX-License-Identifier: AGPL-3.0-or-later

import { getCurrentWindow } from "@tauri-apps/api/window";

export type Theme = "light" | "dark";

export const LIGHT_SCHEME_QUERY = "(prefers-color-scheme: light)";

/** The theme for the system setting; no setting means dark (0033/FR-007). */
export function resolveTheme(isLight: boolean): Theme {
  return isLight ? "light" : "dark";
}

/** The part of the Tauri window that reports the system theme. */
export interface ThemeEventWindow {
  /** The theme now, or null where the system gives none. */
  theme(): Promise<Theme | null>;
  onThemeChanged(
    handler: (event: { payload: Theme }) => void,
  ): Promise<() => void>;
}

type MediaWindow = Pick<Window, "matchMedia">;
type ThemeRoot = Pick<HTMLElement, "dataset">;

/**
 * The Tauri window, or undefined where there is none (a browser tab, the
 * tests). On Linux the webview does not always fire the media query when the
 * system setting changes, but the window reports the change.
 */
export function currentThemeEventWindow(): ThemeEventWindow | undefined {
  return "__TAURI_INTERNALS__" in window ? getCurrentWindow() : undefined;
}

/**
 * Sets `data-theme` on the root from the media query and, when given, the
 * window's theme at launch and its theme events. The media query is the first
 * value and the fallback. The latest report from any source wins. Returns the
 * function that stops following.
 */
export function followSystemTheme(
  win: MediaWindow,
  root: ThemeRoot,
  eventWindow?: ThemeEventWindow,
): () => void {
  const query = win.matchMedia(LIGHT_SCHEME_QUERY);
  const show = (theme: Theme) => {
    root.dataset.theme = theme;
  };
  const showMedia = () => show(resolveTheme(query.matches));
  showMedia();
  query.addEventListener("change", showMedia);

  let isStopped = false;
  let stopEvents = () => {};
  eventWindow
    ?.theme()
    .then((theme) => {
      if (theme && !isStopped) show(theme);
    })
    // The media query still reports the setting where the window cannot.
    .catch(() => {});
  eventWindow
    ?.onThemeChanged((event) => show(resolveTheme(event.payload === "light")))
    .then((unlisten) => {
      if (isStopped) unlisten();
      else stopEvents = unlisten;
    })
    // The media query still reports the setting where the event cannot.
    .catch(() => {});

  return () => {
    isStopped = true;
    query.removeEventListener("change", showMedia);
    stopEvents();
  };
}
