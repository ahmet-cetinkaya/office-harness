<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import { isBoundShortcut, isMacPlatform } from "../core/shortcuts";
  import {
    closeOnMiddleClick,
    suppressMiddlePress,
  } from "./focus/middle-click";
  import { tabIndexAfterKey } from "./focus/tab-keys";
  import { isChangingSlot, slotAtPointer, tabMoveStep } from "./tab-order";
  import { VIEW_ICON_PATHS } from "./view-icons";
  import { VIEW_NAMES } from "./view-names";
  import { FileIcon, fileTypeOfName } from "../modules/files";
  import { fileTabKey, type FileTab, type MiddleView } from "./window-state";

  /** A file tab with its label and the accessible name that holds its agent. */
  export interface FileTabItem {
    tab: FileTab;
    name: string;
    label: string;
    isShown: boolean;
  }

  interface Props {
    openTabs: readonly MiddleView[];
    fileTabs: readonly FileTabItem[];
    /** Null while a file tab shows. */
    shownView: MiddleView | null;
    onshow: (view: MiddleView) => void;
    onclose: (view: MiddleView) => void;
    onshowfile: (tab: FileTab) => void;
    onclosefile: (tab: FileTab) => void;
    /** Moves a view tab into a slot among the view tabs (0082). */
    onmoveview: (view: MiddleView, slot: number) => void;
    /** Moves a file tab into a slot among the file tabs (0082). */
    onmovefile: (tab: FileTab, slot: number) => void;
    onannounce: (text: string) => void;
  }

  /** The view tabs and the file tabs move only among their own group. */
  type TabGroup = "view" | "file";

  /** A press of a tab that becomes a drag once it is held (0082/FR-001). */
  interface Press {
    group: TabGroup;
    key: string;
    pointerId: number;
    startX: number;
    startY: number;
    control: HTMLElement;
    timer: ReturnType<typeof setTimeout>;
  }

  interface Drag {
    group: TabGroup;
    key: string;
    /** The slot the tab lands in on release, or null for none. */
    slot: number | null;
    /** The indicator's place in the strip's box, in pixels. */
    indicatorLeft: number;
  }

  const VIEW_TAB = "[data-view-tab]";
  const HOLD_MS = 300;
  const HOLD_SLOP_PX = 6;
  // Half the gap between two tabs, where the drop indicator sits.
  const HALF_TAB_GAP_PX = 2;
  // The share of the strip's width that one scroll button moves.
  const SCROLL_STEP_SHARE = 0.6;
  // The keyboard move of 0082/FR-006, told to assistive technology.
  const MOVE_KEYS = isMacPlatform()
    ? "Meta+Shift+ArrowLeft Meta+Shift+ArrowRight"
    : "Control+Shift+ArrowLeft Control+Shift+ArrowRight";

  let {
    openTabs,
    fileTabs,
    shownView,
    onshow,
    onclose,
    onshowfile,
    onclosefile,
    onmoveview,
    onmovefile,
    onannounce,
  }: Props = $props();

  let list = $state<HTMLElement | null>(null);
  let strip = $state<HTMLElement | null>(null);
  let press: Press | null = null;
  let drag = $state<Drag | null>(null);
  // The click that follows the release of a drag, a drop or a cancel, must
  // not show the tab; the flag lasts until that click has had its turn.
  let isClickAfterDrag = false;
  let hasOverflow = $state(false);
  let isAtStart = $state(true);
  let isAtEnd = $state(true);

  // The scroll buttons show only while tabs sit past an edge of the strip.
  function measureOverflow(): void {
    if (list === null) return;
    const { scrollLeft, scrollWidth, clientWidth } = list;
    hasOverflow = scrollWidth > clientWidth;
    // Layout rounds to fractions of a pixel, so an edge is reached within 1.
    isAtStart = scrollLeft < 1;
    isAtEnd = scrollLeft + clientWidth >= scrollWidth - 1;
  }

  $effect(() => {
    void openTabs;
    void fileTabs;
    if (list === null) return;
    const observer = new ResizeObserver(measureOverflow);
    observer.observe(list);
    measureOverflow();
    return () => observer.disconnect();
  });

  function scrollTabs(direction: -1 | 1): void {
    if (list === null) return;
    list.scrollBy({ left: direction * list.clientWidth * SCROLL_STEP_SHARE });
    // The scroll event comes a frame later; the buttons must not lag behind.
    measureOverflow();
  }

  // With many tabs open the strip scrolls, so the shown tab is brought in,
  // with its close control. The scroll buttons make the strip narrower when
  // they appear, so it is brought in again then.
  $effect(() => {
    void shownView;
    void fileTabs;
    void hasOverflow;
    list
      ?.querySelector("li[data-shown='true']")
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  });

  function keysOf(group: TabGroup): string[] {
    return group === "view" ? [...openTabs] : fileTabs.map(fileKeyOf);
  }

  function fileKeyOf(item: FileTabItem): string {
    return fileTabKey(item.tab);
  }

  function nameOf(group: TabGroup, index: number): string {
    const view = openTabs[index];
    if (group === "view" && view !== undefined) return VIEW_NAMES[view];
    return fileTabs[index]?.name ?? "";
  }

  function showTab(group: TabGroup, index: number): void {
    const view = openTabs[index];
    const file = fileTabs[index];
    if (group === "view" && view !== undefined) onshow(view);
    if (group === "file" && file !== undefined) onshowfile(file.tab);
  }

  function moveTab(group: TabGroup, index: number, slot: number): void {
    const view = openTabs[index];
    const file = fileTabs[index];
    if (group === "view" && view !== undefined) onmoveview(view, slot);
    if (group === "file" && file !== undefined) onmovefile(file.tab, slot);
  }

  function groupTabs(group: TabGroup): HTMLElement[] {
    return [
      ...(list?.querySelectorAll<HTMLElement>(
        `li[data-tab-group="${group}"]`,
      ) ?? []),
    ];
  }

  function isInStrip(event: PointerEvent): boolean {
    const box = list?.getBoundingClientRect();
    if (box === undefined) return false;
    const { clientX: x, clientY: y } = event;
    return x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;
  }

  /** The drag with its slot and indicator for the pointer (0082/FR-002). */
  function aimDrag(current: Drag, event: PointerEvent): Drag {
    const from = keysOf(current.group).indexOf(current.key);
    const tabs = groupTabs(current.group).map((tab) =>
      tab.getBoundingClientRect(),
    );
    const centers = tabs.map((box) => box.left + box.width / 2);
    const slot = slotAtPointer(centers, event.clientX);
    const lastTab = tabs.at(-1);
    if (!isInStrip(event) || !isChangingSlot(from, slot) || !lastTab) {
      return { ...current, slot: null };
    }
    const edge =
      slot < tabs.length
        ? (tabs[slot]?.left ?? 0) - HALF_TAB_GAP_PX
        : lastTab.right + HALF_TAB_GAP_PX;
    return { ...current, slot, indicatorLeft: placeInStrip(edge) };
  }

  // The edge of a tab scrolled partly out of the strip lies past the strip;
  // the indicator stays at the strip's edge, over no scroll button. The box
  // width, not the rounded clientWidth, keeps it inside a strip whose edges
  // fall between pixels.
  function placeInStrip(edge: number): number {
    if (strip === null) return 0;
    const box = strip.getBoundingClientRect();
    return Math.min(Math.max(edge - box.left, 0), box.width);
  }

  function forgetPress(): void {
    if (press !== null) clearTimeout(press.timer);
    press = null;
  }

  function startDrag(): void {
    if (press === null) return;
    const { group, key, control, pointerId } = press;
    press = null;
    drag = { group, key, slot: null, indicatorLeft: 0 };
    try {
      control.setPointerCapture(pointerId);
    } catch {
      // The pointer went up in the same moment; the release ends the drag.
    }
  }

  function pressTab(event: PointerEvent, group: TabGroup, key: string): void {
    // A second pointer must not start a new drag in place of the one running.
    if (event.button !== 0 || drag !== null) return;
    forgetPress();
    isClickAfterDrag = false;
    press = {
      group,
      key,
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      control: event.currentTarget as HTMLElement,
      timer: setTimeout(startDrag, HOLD_MS),
    };
  }

  function movePointer(event: PointerEvent): void {
    if (press !== null) {
      const distance = Math.hypot(
        event.clientX - press.startX,
        event.clientY - press.startY,
      );
      if (distance > HOLD_SLOP_PX) forgetPress();
      return;
    }
    if (drag !== null) drag = aimDrag(drag, event);
  }

  /** Drops the tab, shows it, or cancels (0082/FR-003 to FR-005). */
  function landDrag(ended: Drag, event: PointerEvent): void {
    const index = keysOf(ended.group).indexOf(ended.key);
    if (index === -1) return;
    if (ended.slot !== null) moveTab(ended.group, index, ended.slot);
    else if (isInStrip(event)) showTab(ended.group, index);
  }

  function releasePointer(event: PointerEvent): void {
    forgetPress();
    const ended = drag;
    if (ended !== null) {
      endDrag();
      landDrag(ended, event);
    }
    // The click of this release comes before the timer.
    if (isClickAfterDrag) setTimeout(() => (isClickAfterDrag = false));
  }

  function endDrag(): void {
    drag = null;
    isClickAfterDrag = true;
  }

  function cancelDrag(): void {
    forgetPress();
    if (drag !== null) endDrag();
  }

  function clickTab(group: TabGroup, index: number): void {
    if (isClickAfterDrag) {
      isClickAfterDrag = false;
      return;
    }
    showTab(group, index);
  }

  // Escape or a window that loses focus cancels a drag (0082/FR-004).
  $effect(() => {
    if (drag === null) return;
    function cancelOnEscape(event: KeyboardEvent): void {
      if (event.key !== "Escape") return;
      event.preventDefault();
      event.stopPropagation();
      cancelDrag();
    }
    window.addEventListener("keydown", cancelOnEscape, true);
    window.addEventListener("blur", cancelDrag);
    return () => {
      window.removeEventListener("keydown", cancelOnEscape, true);
      window.removeEventListener("blur", cancelDrag);
    };
  });

  // A dragged tab that closes ends the drag with no move.
  $effect(() => {
    const current = drag;
    if (current !== null && !keysOf(current.group).includes(current.key)) {
      cancelDrag();
    }
  });

  function closeUnlessDragging(event: MouseEvent, close: () => void): void {
    if (drag === null) closeOnMiddleClick(event, close);
  }

  /** Moves a focused tab one slot and says where it went (0082/FR-006). */
  async function moveByKey(
    group: TabGroup,
    index: number,
    step: -1 | 1,
  ): Promise<void> {
    const count = keysOf(group).length;
    const target = index + step;
    if (target < 0 || target >= count) return;
    const name = nameOf(group, index);
    moveTab(group, index, step < 0 ? target : target + 1);
    onannounce(`${name} moved to position ${target + 1} of ${count}`);
    await tick();
    groupTabs(group)[target]?.querySelector<HTMLElement>(VIEW_TAB)?.focus();
  }

  // Left and Right move focus between the tabs; Enter or Space shows one;
  // Ctrl+Shift with Left or Right moves the tab.
  function onTabKeydown(
    event: KeyboardEvent,
    group: TabGroup,
    index: number,
  ): void {
    isClickAfterDrag = false;
    const step = tabMoveStep(event);
    // A person who bound these keys to an app shortcut gets the shortcut.
    if (step !== null && !isBoundShortcut(event)) {
      event.preventDefault();
      void moveByKey(group, index, step);
      return;
    }
    moveBetweenTabs(event, group === "view" ? index : openTabs.length + index);
  }

  function moveBetweenTabs(event: KeyboardEvent, index: number): void {
    const next = tabIndexAfterKey(
      event.key,
      index,
      openTabs.length + fileTabs.length,
    );
    if (next === null) return;
    event.preventDefault();
    list?.querySelectorAll<HTMLElement>(VIEW_TAB)[next]?.focus();
  }
</script>

<!-- A list and not a tab list: every tab but Office has a close control of
  its own, and a tab list may own only tabs. A middle click on a tab does what
  its close control does; Office has none, so it ignores the click. A held tab
  drags to a new slot among its own group, which the drop indicator marks. -->
<!-- The strip shows no scroll bar: WebKitGTK draws an overlay bar over the
  lower half of the tabs, and the bar takes every press there. WebKit before
  Safari 18.2 knows only the pseudo-element for this. The edge fades
  and the scroll buttons show that more tabs sit past the edge. The close
  control is 24 px wide, the least target size, though its glyph is small. -->
<!-- The strip's padding keeps the 2 px focus ring, set off by 2 px, inside
  the box that clips it. -->
{#snippet scrollButton(direction: -1 | 1, isAtEdge: boolean)}
  <button
    type="button"
    aria-label={direction === -1 ? "Scroll views left" : "Scroll views right"}
    aria-disabled={isAtEdge}
    onclick={() => scrollTabs(direction)}
    class="h-6 w-6 shrink-0 rounded-md border border-line text-[12.5px] text-fg hover:bg-s2 aria-disabled:text-mut aria-disabled:hover:bg-transparent"
  >
    <span aria-hidden="true">{direction === -1 ? "‹" : "›"}</span>
  </button>
{/snippet}

<div class="flex min-w-0 flex-1 items-center gap-1">
  {#if hasOverflow}
    {@render scrollButton(-1, isAtStart)}
  {/if}
  <div bind:this={strip} class="relative min-w-0 flex-1">
    <ul
      bind:this={list}
      aria-label="Open views"
      onscroll={measureOverflow}
      class="flex scroll-px-3 [scrollbar-width:none] gap-1 overflow-x-auto px-1 py-1 [&::-webkit-scrollbar]:hidden"
    >
      {#each openTabs as view, index (view)}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <!-- The middle click is a pointer shortcut; the keyboard has the close
          control. -->
        <li
          class="flex h-[26px] shrink-0 items-center rounded-md data-[dragging=true]:outline-1 data-[dragging=true]:outline-pri data-[dragging=true]:outline-dashed data-[shown=true]:bg-s2"
          data-shown={view === shownView}
          data-tab-group="view"
          data-dragging={drag?.group === "view" && drag.key === view}
          onmousedown={suppressMiddlePress}
          onauxclick={view === "office"
            ? undefined
            : (event) => closeUnlessDragging(event, () => onclose(view))}
        >
          <button
            type="button"
            data-view-tab
            aria-current={view === shownView ? "page" : undefined}
            aria-keyshortcuts={MOVE_KEYS}
            onclick={() => clickTab("view", index)}
            onkeydown={(event) => onTabKeydown(event, "view", index)}
            onpointerdown={(event) => pressTab(event, "view", view)}
            onpointermove={movePointer}
            onpointerleave={forgetPress}
            onpointerup={releasePointer}
            onpointercancel={cancelDrag}
            onlostpointercapture={cancelDrag}
            class="flex h-full items-center gap-1.5 rounded-md pl-2.5 text-[12.5px] text-mut hover:text-fg aria-[current=page]:text-fg in-data-[dragging=true]:cursor-grabbing {view ===
            'office'
              ? 'pr-2.5'
              : 'pr-1'}"
          >
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              class="h-3 w-3 shrink-0 fill-none stroke-current stroke-[1.75]"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d={VIEW_ICON_PATHS[view]} />
            </svg>{VIEW_NAMES[view]}
          </button>
          {#if view !== "office"}
            <button
              type="button"
              aria-label={`Close ${VIEW_NAMES[view]}`}
              onclick={() => onclose(view)}
              class="h-6 w-6 rounded-md text-[12.5px] text-mut hover:text-fg"
            >
              <span aria-hidden="true">×</span>
            </button>
          {/if}
        </li>
      {/each}
      {#each fileTabs as item, index (fileTabKey(item.tab))}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <!-- The middle click is a pointer shortcut; the keyboard has the close
          control. -->
        <li
          class="flex h-[26px] shrink-0 items-center rounded-md data-[dragging=true]:outline-1 data-[dragging=true]:outline-pri data-[dragging=true]:outline-dashed data-[shown=true]:bg-s2"
          data-shown={item.isShown}
          data-tab-group="file"
          data-dragging={drag?.group === "file" && drag.key === fileKeyOf(item)}
          onmousedown={suppressMiddlePress}
          onauxclick={(event) =>
            closeUnlessDragging(event, () => onclosefile(item.tab))}
        >
          <button
            type="button"
            data-view-tab
            data-file-tab={item.tab.kind === "file"
              ? item.tab.path
              : "workspace"}
            aria-label={item.label}
            aria-current={item.isShown ? "page" : undefined}
            aria-keyshortcuts={MOVE_KEYS}
            onclick={() => clickTab("file", index)}
            onkeydown={(event) => onTabKeydown(event, "file", index)}
            onpointerdown={(event) => pressTab(event, "file", fileKeyOf(item))}
            onpointermove={movePointer}
            onpointerleave={forgetPress}
            onpointerup={releasePointer}
            onpointercancel={cancelDrag}
            onlostpointercapture={cancelDrag}
            class="flex h-full max-w-48 items-center gap-1.5 rounded-md pr-1 pl-2.5 text-[12.5px] text-mut hover:text-fg aria-[current=page]:text-fg in-data-[dragging=true]:cursor-grabbing"
          >
            <FileIcon type={fileTypeOfName(item.name)} /><span class="truncate"
              >{item.name}</span
            >
          </button>
          <button
            type="button"
            aria-label={`Close ${item.label}`}
            onclick={() => onclosefile(item.tab)}
            class="h-6 w-6 rounded-md text-[12.5px] text-mut hover:text-fg"
          >
            <span aria-hidden="true">×</span>
          </button>
        </li>
      {/each}
    </ul>
    {#if drag?.slot != null}
      <span
        aria-hidden="true"
        data-drop-indicator
        class="pointer-events-none absolute inset-y-1 z-10 w-0.5 -translate-x-1/2 rounded-full bg-pri"
        style:left="{drag.indicatorLeft}px"
      ></span>
    {/if}
    <span
      aria-hidden="true"
      class="pointer-events-none absolute inset-y-0 left-0 w-3 bg-linear-to-r from-bg to-transparent"
    ></span>
    <span
      aria-hidden="true"
      class="pointer-events-none absolute inset-y-0 right-0 w-3 bg-linear-to-l from-bg to-transparent"
    ></span>
  </div>
  {#if hasOverflow}
    {@render scrollButton(1, isAtEnd)}
  {/if}
</div>
