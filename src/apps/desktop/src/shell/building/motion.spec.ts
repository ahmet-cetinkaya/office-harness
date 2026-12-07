// SPDX-License-Identifier: AGPL-3.0-or-later

import { afterEach, describe, expect, test } from "bun:test";
import {
  followMotionSettings,
  IN_VIEW_ATTRIBUTE,
  isMotionOff,
  MOTION_OFF_CLASS,
  motionTimingOf,
  trackInView,
  type MotionDocument,
  type MotionWindow,
  type ReducedMotionQuery,
} from "./motion";

class FakeQuery implements ReducedMotionQuery {
  listeners = new Set<() => void>();
  constructor(public matches: boolean) {}
  addEventListener(_type: "change", listener: () => void): void {
    this.listeners.add(listener);
  }
  removeEventListener(_type: "change", listener: () => void): void {
    this.listeners.delete(listener);
  }
  change(matches: boolean): void {
    this.matches = matches;
    this.listeners.forEach((listener) => listener());
  }
}

/** A window whose query can turn off with no change event, as in some web views. */
class FakeWindow implements MotionWindow {
  query: FakeQuery;
  asked = 0;
  listeners = new Set<() => void>();
  constructor(matches: boolean) {
    this.query = new FakeQuery(matches);
  }
  matchMedia(): ReducedMotionQuery {
    return this.query;
  }
  addEventListener(_type: "focus", listener: () => void): void {
    this.listeners.add(listener);
  }
  removeEventListener(_type: "focus", listener: () => void): void {
    this.listeners.delete(listener);
  }
  focus(): void {
    this.listeners.forEach((listener) => listener());
  }
}

class FakeDocument implements MotionDocument {
  classes = new Set<string>();
  listeners = new Set<() => void>();
  body = {
    classList: {
      toggle: (name: string, force: boolean) => {
        if (force) this.classes.add(name);
        else this.classes.delete(name);
        return force;
      },
    },
  };
  constructor(public hidden: boolean) {}
  addEventListener(_type: "visibilitychange", listener: () => void): void {
    this.listeners.add(listener);
  }
  removeEventListener(_type: "visibilitychange", listener: () => void): void {
    this.listeners.delete(listener);
  }
  setHidden(hidden: boolean): void {
    this.hidden = hidden;
    this.listeners.forEach((listener) => listener());
  }
}

describe("isMotionOff", () => {
  test("motion is on while nothing asks to stop it", () => {
    expect(isMotionOff({ prefersReducedMotion: false, isHidden: false })).toBe(
      false,
    );
  });

  test("reduced motion turns motion off", () => {
    expect(isMotionOff({ prefersReducedMotion: true, isHidden: false })).toBe(
      true,
    );
  });

  test("a hidden window turns motion off", () => {
    expect(isMotionOff({ prefersReducedMotion: false, isHidden: true })).toBe(
      true,
    );
  });
});

describe("followMotionSettings", () => {
  test("sets the class at once from the system setting", () => {
    const doc = new FakeDocument(false);
    followMotionSettings(new FakeWindow(true), doc);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
  });

  test("leaves the class off while motion is allowed and the window shows", () => {
    const doc = new FakeDocument(false);
    followMotionSettings(new FakeWindow(false), doc);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(false);
  });

  test("follows a change of the system setting both ways", () => {
    const win = new FakeWindow(false);
    const query = win.query;
    const doc = new FakeDocument(false);
    followMotionSettings(win, doc);
    query.change(true);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
    query.change(false);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(false);
  });

  test("follows the window hidden and shown", () => {
    const doc = new FakeDocument(false);
    followMotionSettings(new FakeWindow(false), doc);
    doc.setHidden(true);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
    doc.setHidden(false);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(false);
  });

  test("keeps the class while one of the two reasons stands", () => {
    const doc = new FakeDocument(false);
    followMotionSettings(new FakeWindow(true), doc);
    doc.setHidden(true);
    doc.setHidden(false);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
  });

  test("stops following after the returned function runs", () => {
    const win = new FakeWindow(false);
    const doc = new FakeDocument(false);
    followMotionSettings(win, doc)();
    expect(win.query.listeners.size).toBe(0);
    expect(win.listeners.size).toBe(0);
    expect(doc.listeners.size).toBe(0);
  });

  test("follows a setting that turned off with no change event, once the window gets focus", () => {
    const win = new FakeWindow(true);
    const doc = new FakeDocument(false);
    followMotionSettings(win, doc);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
    win.query.matches = false;
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
    win.focus();
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(false);
  });

  test("asks the media query again at each check instead of reading the one it first got", () => {
    const stale = new FakeQuery(true);
    const win = new FakeWindow(true);
    // The first two asks are the subscription and the first check.
    win.matchMedia = () => (win.asked++ < 2 ? stale : new FakeQuery(false));
    const doc = new FakeDocument(false);
    followMotionSettings(win, doc);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(true);
    win.focus();
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(false);
  });

  test("follows it when the window shows again", () => {
    const win = new FakeWindow(true);
    const doc = new FakeDocument(true);
    followMotionSettings(win, doc);
    win.query.matches = false;
    doc.setHidden(false);
    expect(doc.classes.has(MOTION_OFF_CLASS)).toBe(false);
  });
});

describe("motionTimingOf", () => {
  test("gives the same timing to the same agent", () => {
    expect(motionTimingOf("agent-ada")).toEqual(motionTimingOf("agent-ada"));
  });

  test("keeps the bob period between 2 and 4 seconds for 30 agents", () => {
    for (let index = 0; index < 30; index += 1) {
      const { bobSeconds } = motionTimingOf(`agent-${index}`);
      expect(bobSeconds).toBeGreaterThanOrEqual(2);
      expect(bobSeconds).toBeLessThanOrEqual(4);
    }
  });

  test("starts 30 agents at more than one point of the cycle", () => {
    const delays = new Set(
      Array.from(
        { length: 30 },
        (_, index) => motionTimingOf(`agent-${index}`).delaySeconds,
      ),
    );
    expect(delays.size).toBeGreaterThan(10);
  });
});

describe("trackInView", () => {
  const originalObserver = globalThis.IntersectionObserver;
  afterEach(() => {
    globalThis.IntersectionObserver = originalObserver;
  });

  class FakeObserver {
    static instance: FakeObserver;
    isDisconnected = false;
    constructor(
      public callback: (entries: { isIntersecting: boolean }[]) => void,
    ) {
      FakeObserver.instance = this;
    }
    observe(): void {}
    disconnect(): void {
      this.isDisconnected = true;
    }
  }

  function fakeNode() {
    const attributes = new Map<string, string>();
    return {
      attributes,
      node: {
        setAttribute: (name: string, value: string) =>
          attributes.set(name, value),
        closest: () => null,
      } as unknown as HTMLElement,
    };
  }

  test("a floor starts out of view and follows the observer", () => {
    globalThis.IntersectionObserver =
      FakeObserver as unknown as typeof IntersectionObserver;
    const { attributes, node } = fakeNode();
    trackInView(node);
    expect(attributes.get(IN_VIEW_ATTRIBUTE)).toBe("false");
    FakeObserver.instance.callback([{ isIntersecting: true }]);
    expect(attributes.get(IN_VIEW_ATTRIBUTE)).toBe("true");
    FakeObserver.instance.callback([{ isIntersecting: false }]);
    expect(attributes.get(IN_VIEW_ATTRIBUTE)).toBe("false");
  });

  test("destroying the action stops the observer", () => {
    globalThis.IntersectionObserver =
      FakeObserver as unknown as typeof IntersectionObserver;
    trackInView(fakeNode().node).destroy();
    expect(FakeObserver.instance.isDisconnected).toBe(true);
  });
});
