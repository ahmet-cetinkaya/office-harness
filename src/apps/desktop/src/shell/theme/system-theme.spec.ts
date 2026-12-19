// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  followSystemTheme,
  LIGHT_SCHEME_QUERY,
  resolveTheme,
  type Theme,
  type ThemeEventWindow,
} from "./system-theme";

function fakeMedia(isLight: boolean) {
  const listeners = new Set<() => void>();
  const query = {
    matches: isLight,
    addEventListener: (_type: string, listener: () => void) =>
      listeners.add(listener),
    removeEventListener: (_type: string, listener: () => void) =>
      listeners.delete(listener),
  };
  return {
    win: {
      matchMedia: (text: string) => {
        expect(text).toBe(LIGHT_SCHEME_QUERY);
        return query;
      },
    } as unknown as Window,
    listeners,
    change(next: boolean) {
      query.matches = next;
      listeners.forEach((listener) => listener());
    },
  };
}

function fakeEventWindow(
  launchTheme: () => Promise<Theme | null> = async () => null,
) {
  let handler: ((event: { payload: Theme }) => void) | undefined;
  const state = { unlistened: 0 };
  const eventWindow: ThemeEventWindow = {
    theme: launchTheme,
    onThemeChanged: async (next) => {
      handler = next;
      return () => {
        state.unlistened += 1;
      };
    },
  };
  return {
    eventWindow,
    state,
    emit: (payload: Theme) => handler?.({ payload }),
  };
}

const rootOf = () => ({ dataset: {} as DOMStringMap });
/** Shows each reported theme on the root, as the theme choice does under "Match system". */
const showOn =
  (root: { dataset: DOMStringMap }) =>
  (theme: Theme): void => {
    root.dataset.theme = theme;
  };
const settle = () => new Promise((done) => setTimeout(done, 0));

describe("system theme", () => {
  test("resolveTheme is dark without the light setting", () => {
    expect(resolveTheme(false)).toBe("dark");
    expect(resolveTheme(true)).toBe("light");
  });

  test("starts from the media query", () => {
    for (const [isLight, theme] of [
      [true, "light"],
      [false, "dark"],
    ] as const) {
      const root = rootOf();
      followSystemTheme(fakeMedia(isLight).win, showOn(root));
      expect(root.dataset.theme).toBe(theme);
    }
  });

  test("a media change flips the theme", () => {
    const media = fakeMedia(false);
    const root = rootOf();
    followSystemTheme(media.win, showOn(root));
    media.change(true);
    expect(root.dataset.theme).toBe("light");
  });

  test("the window theme event flips the theme while the media stays silent", async () => {
    const media = fakeMedia(false);
    const events = fakeEventWindow();
    const root = rootOf();
    followSystemTheme(media.win, showOn(root), events.eventWindow);
    await settle();
    events.emit("light");
    expect(root.dataset.theme).toBe("light");
    events.emit("dark");
    expect(root.dataset.theme).toBe("dark");
  });

  test("the latest report wins, whichever source it comes from", async () => {
    const media = fakeMedia(false);
    const events = fakeEventWindow();
    const root = rootOf();
    followSystemTheme(media.win, showOn(root), events.eventWindow);
    await settle();
    events.emit("light");
    media.change(false);
    expect(root.dataset.theme).toBe("dark");
    events.emit("light");
    expect(root.dataset.theme).toBe("light");
  });

  test("the window theme at launch overrides the media query", async () => {
    const root = rootOf();
    const events = fakeEventWindow(async () => "light");
    followSystemTheme(fakeMedia(false).win, showOn(root), events.eventWindow);
    expect(root.dataset.theme).toBe("dark");
    await settle();
    expect(root.dataset.theme).toBe("light");
  });

  test("a window without a theme keeps the media query", async () => {
    const root = rootOf();
    const events = fakeEventWindow(async () => null);
    followSystemTheme(fakeMedia(true).win, showOn(root), events.eventWindow);
    await settle();
    expect(root.dataset.theme).toBe("light");
  });

  test("a failing window theme keeps the media query", async () => {
    const root = rootOf();
    const events = fakeEventWindow(() => Promise.reject(new Error("denied")));
    followSystemTheme(fakeMedia(true).win, showOn(root), events.eventWindow);
    await settle();
    expect(root.dataset.theme).toBe("light");
  });

  test("an event after the launch theme wins", async () => {
    const root = rootOf();
    const events = fakeEventWindow(async () => "light");
    followSystemTheme(fakeMedia(false).win, showOn(root), events.eventWindow);
    await settle();
    events.emit("dark");
    expect(root.dataset.theme).toBe("dark");
  });

  test("without a window the media query alone decides", () => {
    const media = fakeMedia(true);
    const root = rootOf();
    followSystemTheme(media.win, showOn(root), undefined);
    media.change(false);
    expect(root.dataset.theme).toBe("dark");
  });

  test("a window that cannot listen leaves the media query working", async () => {
    const media = fakeMedia(false);
    const root = rootOf();
    followSystemTheme(media.win, showOn(root), {
      theme: async () => null,
      onThemeChanged: () => Promise.reject(new Error("not allowed")),
    });
    await settle();
    media.change(true);
    expect(root.dataset.theme).toBe("light");
  });

  test("stopping removes both listeners", async () => {
    const media = fakeMedia(false);
    const events = fakeEventWindow();
    const stop = followSystemTheme(
      media.win,
      showOn(rootOf()),
      events.eventWindow,
    );
    await settle();
    stop();
    expect(media.listeners.size).toBe(0);
    expect(events.state.unlistened).toBe(1);
  });

  test("stopping before the window answers still removes its listener", async () => {
    const events = fakeEventWindow();
    const stop = followSystemTheme(
      fakeMedia(false).win,
      showOn(rootOf()),
      events.eventWindow,
    );
    stop();
    await settle();
    expect(events.state.unlistened).toBe(1);
  });
});
