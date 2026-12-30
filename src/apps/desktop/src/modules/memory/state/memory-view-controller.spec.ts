// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { CoreRequestError } from "../../../core/api";
import { graphEntry } from "../models/memory-fixture";
import type { GraphEntry } from "../models/memory-graph";
import type { MemoryService } from "../services/memory-service";
import {
  createMemoryViewController,
  type MemoryViewSnapshot,
} from "./memory-view-controller";

const AGENT = { kind: "agent", id: "a1", name: "Lena" } as const;
const PERSON = { kind: "person", id: null, name: "you" } as const;

/** An office whose answers the test changes while the view is open. */
function openView(entries: GraphEntry[]) {
  const office = {
    revision: "r1",
    entries,
    found: [] as string[],
    failure: null as Error | null,
  };
  const calls: string[] = [];
  const answer = async <Answer>(name: string, value: () => Answer) => {
    calls.push(name);
    if (office.failure !== null) throw office.failure;
    return value();
  };
  const service = {
    graph: () =>
      answer("graph", () => ({
        revision: office.revision,
        entries: office.entries,
      })),
    searchGraph: (query: string) =>
      answer(`search ${query}`, () => ({
        revision: office.revision,
        entry_ids: office.found,
      })),
    entry: (entryId: string) =>
      answer(`entry ${entryId}`, () => ({ entry_id: entryId })),
  } as unknown as MemoryService;
  const view = createMemoryViewController(service);
  let shown!: MemoryViewSnapshot;
  view.subscribe((next) => (shown = next));
  const matches = () => shown.matches.map((entry) => entry.entry_id);
  return { view, office, calls, matches, shown: () => shown };
}

const settle = () => new Promise((resolve) => setTimeout(resolve));

describe("the Memory view", () => {
  test("shows the whole office and asks nothing else of it", async () => {
    const { view, calls, matches, shown } = openView([graphEntry("a")]);
    expect(shown().phase).toBe("loading");
    await view.load();
    expect(shown().phase).toBe("ready");
    expect(matches()).toEqual(["a"]);
    expect(calls).toEqual(["graph"]);
  });

  test("names the entries of agents that came, not those of the person", async () => {
    const { view, office, shown } = openView([graphEntry("a")]);
    await view.load();
    expect(shown().arrival.entryIds).toEqual([]);
    office.entries = [
      ...office.entries,
      graphEntry("b", { author: AGENT }),
      graphEntry("c", { author: PERSON }),
    ];
    view.handleEvent({ type: "memory.changed" });
    await settle();
    expect(shown().arrival.entryIds).toEqual(["b"]);
  });

  test("keeps the last picture when a later reading fails", async () => {
    const { view, office, matches, shown } = openView([graphEntry("a")]);
    await view.load();
    office.failure = new CoreRequestError("internal", "no answer");
    await view.load();
    expect(shown()).toMatchObject({ phase: "ready", failure: "no answer" });
    expect(matches()).toEqual(["a"]);
  });

  test("says so when the first reading fails", async () => {
    const { view, office, shown } = openView([]);
    office.failure = new CoreRequestError("internal", "no answer");
    await view.load();
    expect(shown()).toMatchObject({ phase: "failed", failure: "no answer" });
  });

  test("shows what the office finds, and all of it after the clear", async () => {
    const { view, office, calls, matches } = openView([
      graphEntry("a", { changed_at: 1 }),
      graphEntry("b", { changed_at: 2 }),
    ]);
    await view.load();
    office.found = ["a"];
    await view.look({ query: "cent" });
    expect(matches()).toEqual(["a"]);
    await view.clearLook();
    expect(matches()).toEqual(["b", "a"]);
    expect(calls).toEqual(["graph", "search cent"]);
  });

  test("the last search wins, also when an earlier one answers later", async () => {
    const { view, office, matches } = openView([
      graphEntry("a"),
      graphEntry("b"),
    ]);
    await view.load();
    office.found = ["a"];
    const first = view.look({ query: "one" });
    office.found = ["b"];
    await Promise.all([first, view.look({ query: "two" })]);
    expect(matches()).toEqual(["b"]);
  });

  test("a failed search keeps the matches before it", async () => {
    const { view, office, matches, shown } = openView([
      graphEntry("a"),
      graphEntry("b"),
    ]);
    await view.load();
    office.found = ["a"];
    await view.look({ query: "one" });
    office.failure = new CoreRequestError("internal", "no answer");
    await view.look({ query: "one more" });
    expect(shown().searchFailure).toBe("no answer");
    expect(matches()).toEqual(["a"]);
  });

  test("reads the office again when a search knows a newer one", async () => {
    const { view, office, calls, matches } = openView([graphEntry("a")]);
    await view.load();
    office.revision = "r2";
    office.entries = [graphEntry("a"), graphEntry("b")];
    office.found = ["b"];
    await view.look({ query: "new" });
    await settle();
    expect(matches()).toEqual(["b"]);
    expect(calls).toEqual(["graph", "search new", "graph", "search new"]);
  });

  test("keeps the open entry through a search and a change", async () => {
    const { view, calls, shown } = openView([graphEntry("a")]);
    await view.load();
    await view.openEntry("a");
    await view.look({ query: "x" });
    view.handleEvent({ type: "memory.changed" });
    await settle();
    expect(shown().open).toMatchObject({ entryId: "a", phase: "ready" });
    expect(calls.filter((call) => call === "entry a")).toHaveLength(2);
    view.closeEntry();
    expect(shown().open).toBeNull();
  });

  test("asks before typed text goes, and runs what was asked for after a yes", async () => {
    const { view, shown } = openView([graphEntry("a"), graphEntry("b")]);
    await view.load();
    await view.openEntry("a");
    const content = {
      title: "a, typed",
      text: "",
      kind: "fact",
      source: null,
    } as const;
    const goOn = () => view.leaveForm(() => void view.openEntry("b"));

    view.keepTyped({ content, edit: null });
    goOn();
    expect(shown().isAskingToDiscard).toBe(true);
    view.keepWriting();
    expect(shown()).toMatchObject({
      isAskingToDiscard: false,
      open: { entryId: "a" },
    });
    expect(view.typedText()?.content).toEqual(content);

    goOn();
    view.discardAndLeave();
    await settle();
    expect(shown()).toMatchObject({
      isAskingToDiscard: false,
      open: { entryId: "b" },
    });
    expect(view.typedText()).toBeNull();
  });

  test("leaves a form without typed text at once", async () => {
    const { view, shown } = openView([graphEntry("a")]);
    await view.load();
    view.startAdding();
    view.leaveForm(() => void view.openEntry("a"));
    await settle();
    expect(shown()).toMatchObject({
      isAskingToDiscard: false,
      isAdding: false,
      open: { entryId: "a" },
    });
  });

  test("goes back to the whole office when the chosen memory is gone, and keeps the open entry", async () => {
    const { view, shown } = openView([graphEntry("a")]);
    const web = { kind: "team", id: "web" } as const;
    const shop = { kind: "project", id: "shop" } as const;
    await view.load();
    view.choose(web);
    await view.openEntry("a");

    view.keepChoiceAmong([shop, web]);
    expect(shown().look.scope).toEqual(web);
    view.keepChoiceAmong([shop]);
    expect(shown().look.scope).toBeNull();
    expect(shown().open).toMatchObject({ entryId: "a" });
  });
});
