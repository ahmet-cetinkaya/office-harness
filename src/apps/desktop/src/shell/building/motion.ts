// SPDX-License-Identifier: AGPL-3.0-or-later

/** The body class under which no character moves (0032/FR-005). */
export const MOTION_OFF_CLASS = "motion-off";
/** The attribute that says whether a floor is in the visible area. */
export const IN_VIEW_ATTRIBUTE = "data-in-view";
export const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

const DELAY_STEPS = 50;
const DELAY_STEP_SECONDS = 0.1;
const BOB_PERIOD_MIN_SECONDS = 2;
const BOB_PERIOD_SPREAD = 3;
const HASH_MULTIPLIER = 31;

export interface MotionSettings {
  prefersReducedMotion: boolean;
  isHidden: boolean;
}

/** Motion stops while the user asks to reduce it and while the window is hidden. */
export function isMotionOff(settings: MotionSettings): boolean {
  return settings.prefersReducedMotion || settings.isHidden;
}

/** The part of a media query list that the motion rule reads. */
export interface ReducedMotionQuery {
  matches: boolean;
  addEventListener(type: "change", listener: () => void): void;
  removeEventListener(type: "change", listener: () => void): void;
}

/**
 * The part of the window that the motion rule reads. The query is asked
 * again at each check, because some web views send no change event when the
 * system setting turns off again (0032/FR-005).
 */
export interface MotionWindow {
  matchMedia(query: string): ReducedMotionQuery;
  addEventListener(type: "focus", listener: () => void): void;
  removeEventListener(type: "focus", listener: () => void): void;
}

/** The part of the document that the motion rule reads and sets. */
export interface MotionDocument {
  hidden: boolean;
  body: { classList: { toggle(name: string, force: boolean): boolean } };
  addEventListener(type: "visibilitychange", listener: () => void): void;
  removeEventListener(type: "visibilitychange", listener: () => void): void;
}

/**
 * Keeps the `motion-off` class of the body in step with the system setting and
 * the visibility of the window, now, on a change of the setting, when the
 * window shows again, and when it gets focus. Returns the function that stops
 * following.
 */
export function followMotionSettings(
  win: MotionWindow,
  doc: MotionDocument,
): () => void {
  const query = win.matchMedia(REDUCED_MOTION_QUERY);
  const apply = () =>
    doc.body.classList.toggle(
      MOTION_OFF_CLASS,
      isMotionOff({
        prefersReducedMotion: win.matchMedia(REDUCED_MOTION_QUERY).matches,
        isHidden: doc.hidden,
      }),
    );
  apply();
  query.addEventListener("change", apply);
  doc.addEventListener("visibilitychange", apply);
  win.addEventListener("focus", apply);
  return () => {
    query.removeEventListener("change", apply);
    doc.removeEventListener("visibilitychange", apply);
    win.removeEventListener("focus", apply);
  };
}

export interface MotionTiming {
  /** How far into its cycle the desk starts, so that desks do not move together. */
  delaySeconds: number;
  /** The period of the bob; 2 to 4 seconds (0032/A11). */
  bobSeconds: number;
}

function hashOf(text: string): number {
  let hash = 0;
  for (const character of text) {
    hash = (hash * HASH_MULTIPLIER + character.charCodeAt(0)) >>> 0;
  }
  return hash;
}

/** One agent's own timing, the same on each run. */
export function motionTimingOf(agentId: string): MotionTiming {
  const hash = hashOf(agentId);
  return {
    delaySeconds: (hash % DELAY_STEPS) * DELAY_STEP_SECONDS,
    bobSeconds: BOB_PERIOD_MIN_SECONDS + (hash % BOB_PERIOD_SPREAD),
  };
}

const SCROLL_AREA_SELECTOR = "[data-scroll-area]";

/**
 * A Svelte action that sets `data-in-view` on a floor while it is visible.
 * The sticky card header covers the top `topInset` px of the scroll area, so
 * a floor that only reaches under it is out of view.
 */
export function trackInView(
  node: HTMLElement,
  topInset = 0,
): { update: (topInset: number) => void; destroy: () => void } {
  node.setAttribute(IN_VIEW_ATTRIBUTE, "false");
  let observer: IntersectionObserver;
  const observe = (inset: number) => {
    observer?.disconnect();
    observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          node.setAttribute(IN_VIEW_ATTRIBUTE, String(entry.isIntersecting));
        }
      },
      {
        root: node.closest(SCROLL_AREA_SELECTOR),
        rootMargin: `-${inset}px 0px 0px 0px`,
      },
    );
    observer.observe(node);
  };
  observe(topInset);
  return { update: observe, destroy: () => observer.disconnect() };
}
