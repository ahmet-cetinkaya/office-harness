<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import { isBoundShortcut, isMacPlatform } from "../../../core/shortcuts";
  import type { DiffLineKind } from "../models/file-view";
  import {
    addHunk,
    applyLineKey,
    dragTo,
    isAddReferenceKey,
    keepSelectionInRows,
    pressRow,
    referencesOf,
    selectionText,
    type LineCursorState,
    type LineReference,
  } from "../models/line-selection";
  import type { KeyedLine } from "../models/live-load";

  interface Props {
    rows: KeyedLine[];
    /** The name of the focusable region. */
    label: string;
    /** "diff" shows an old and a new number and a sign; "file" shows one number. */
    layout: "file" | "diff";
    /** Whether the person can select lines; false shows the numbered lines only. */
    isSelectable?: boolean;
    /** The region, for a parent that keeps its scroll position. */
    region?: HTMLDivElement | null;
    /** Called with the references of the selection or of a hunk; the tray takes them. */
    onadd?: (references: LineReference[]) => void;
    /** Told when a selection starts and when it ends. */
    onselectionchange?: (hasSelection: boolean) => void;
  }

  let {
    rows,
    label,
    layout,
    isSelectable = true,
    region = $bindable(null),
    onadd = () => {},
    onselectionchange = () => {},
  }: Props = $props();

  // The sign and the words carry the kind; the tint only helps the eye.
  const LINE_CLASS: Record<DiffLineKind, string> = {
    hunk: "bg-s2 text-mut",
    added: "bg-ok-bg text-ok",
    removed: "bg-bad-bg text-bad",
    context: "",
    note: "text-mut",
  };
  const SIGN: Partial<Record<DiffLineKind, string>> = {
    added: "+",
    removed: "-",
  };
  const SIGN_TEXT: Partial<Record<DiffLineKind, string>> = {
    added: "added",
    removed: "removed",
  };
  const SELECTED_MARK = "▍";
  const ROW_SELECTOR = "[data-row-index]";
  const NUMBER_SELECTOR = "[data-number]";
  const PRIMARY_BUTTON = 0;

  const tableId = $props.id();
  let held = $state.raw<LineCursorState>({ cursor: null, selection: null });
  let isDragging = false;
  let notifiedSelection = false;

  const current = $derived(keepSelectionInRows(rows, held));
  const selection = $derived(current.selection);
  const announcement = $derived(
    selection === null ? "" : selectionText(rows, selection),
  );

  function rowId(index: number): string {
    return `${tableId}-row-${index}`;
  }

  function isRowSelected(index: number): boolean {
    if (selection === null) return false;
    return (
      index >= Math.min(selection.anchor, selection.focus) &&
      index <= Math.max(selection.anchor, selection.focus)
    );
  }

  function rowIndexOf(target: EventTarget | null): number | null {
    if (!(target instanceof Element)) return null;
    const row = target.closest<HTMLElement>(ROW_SELECTOR);
    return row === null ? null : Number(row.dataset.rowIndex);
  }

  function update(next: LineCursorState): void {
    held = next;
    const { cursor } = next;
    if (cursor === null) return;
    void tick().then(() =>
      region
        ?.querySelector(`#${CSS.escape(rowId(cursor))}`)
        ?.scrollIntoView({ block: "nearest" }),
    );
  }

  // A list that is taller than the view would jump to its edge on focus.
  function focusInPlace(): void {
    region?.focus({ preventScroll: true });
  }

  function add(references: LineReference[]): void {
    if (references.length === 0) return;
    onadd(references);
    held = { cursor: current.cursor, selection: null };
    focusInPlace();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (!isSelectable) return;
    const isAdding = isAddReferenceKey(
      event,
      isMacPlatform(),
      isBoundShortcut(event),
    );
    if (isAdding && selection !== null) {
      event.preventDefault();
      add(referencesOf(rows, selection));
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const next = applyLineKey(rows, current, event.key, event.shiftKey);
    if (next === null) return;
    event.preventDefault();
    update(next);
  }

  // A press on a number starts the selection; the default action would start a
  // text selection and move the focus off the region. From the press to the end
  // of the drag nothing scrolls: the pointer is on the row, and a list that
  // moves would put another row under it.
  function onPointerdown(event: PointerEvent): void {
    const isNumber =
      event.target instanceof Element &&
      event.target.closest(NUMBER_SELECTOR) !== null;
    const index = rowIndexOf(event.target);
    if (!isSelectable || !isNumber || index === null) return;
    if (event.button !== PRIMARY_BUTTON) return;
    event.preventDefault();
    focusInPlace();
    isDragging = true;
    held = pressRow(rows, current, index, event.shiftKey);
  }

  function onPointermove(event: PointerEvent): void {
    const index = rowIndexOf(event.target);
    if (!isDragging || index === null || index === current.cursor) return;
    held = dragTo(rows, current, index);
  }

  // The pause of a live read lasts as long as the selection does.
  $effect(() => {
    const hasSelection = selection !== null;
    if (hasSelection === notifiedSelection) return;
    notifiedSelection = hasSelection;
    onselectionchange(hasSelection);
  });

  $effect(() => () => {
    if (notifiedSelection) onselectionchange(false);
  });
</script>

<svelte:window onpointerup={() => (isDragging = false)} />

<div class="flex min-h-0 flex-1 flex-col">
  <p role="status" class="sr-only">{announcement}</p>
  <!-- Focusable, so the keyboard can scroll it and move the line cursor. -->
  <!-- The region role stays, so that the region keeps its name for assistive
       technology and for the tests. A region takes no aria-activedescendant
       (axe: aria-allowed-attr), so the status line above says what the cursor
       selected. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={region}
    role="region"
    aria-label={label}
    tabindex="0"
    class={[
      "min-h-0 flex-1 overflow-auto border border-hair bg-card",
      isSelectable ? "rounded-t-md border-b-0" : "rounded-md",
    ]}
    onkeydown={onKeydown}
    onpointerdown={onPointerdown}
    onpointermove={onPointermove}
  >
    <table class="border-collapse font-mono text-ui text-fg">
      <tbody>
        {#each rows as { key, line }, index (key)}
          <tr
            id={rowId(index)}
            class={[
              LINE_CLASS[line.kind],
              "data-[cursor=true]:outline-2 data-[cursor=true]:-outline-offset-2 data-[cursor=true]:outline-pri data-[selected=true]:*:bg-pri/20",
              // The row that the keys reach stays clear of the bar below.
              isSelectable && "scroll-mb-9",
            ]}
            data-line-key={key}
            data-row-index={index}
            data-cursor={current.cursor === index}
            data-selected={isRowSelected(index)}
          >
            {#if line.kind === "hunk"}
              <td colspan="4" class="px-3 whitespace-pre">
                <span class="flex items-center gap-3">
                  <span>{line.text}</span>
                  {#if isSelectable}
                    <Button
                      size="compact"
                      variant="secondary"
                      onclick={() => add(addHunk(rows, index))}>Add hunk</Button
                    >
                  {/if}
                </span>
              </td>
            {:else if layout === "file"}
              <th
                scope="row"
                data-number
                class="px-3 text-right align-top font-normal text-mut whitespace-nowrap select-none"
              >
                {@render selectedMark(index)}{line.newNumber}
              </th>
              <td class="pr-3 whitespace-pre">{line.text}</td>
            {:else}
              <th
                scope="row"
                data-number
                class="px-2 text-right align-top font-normal text-mut whitespace-nowrap select-none"
              >
                {@render selectedMark(index)}{line.oldNumber ?? ""}
              </th>
              <td
                data-number
                class="px-2 text-right align-top text-mut whitespace-nowrap select-none"
              >
                {line.newNumber ?? ""}
              </td>
              <td class="w-6 text-center align-top">
                {#if SIGN[line.kind]}
                  <span aria-hidden="true">{SIGN[line.kind]}</span>
                  <span class="sr-only">{SIGN_TEXT[line.kind]}</span>
                {/if}
              </td>
              <td class="pr-3 whitespace-pre">{line.text}</td>
            {/if}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  {#if isSelectable}
    <!-- The bar has its place before the first press and stays one line high in a
      narrow column, so that a selection moves no line. It sticks to the edge of
      the view while a long file scrolls behind it. -->
    <div
      class="sticky bottom-0 flex h-9 shrink-0 items-center gap-3 rounded-b-md border border-t-0 border-hair bg-card px-2"
    >
      {#if selection !== null}
        <span class="shrink-0 whitespace-nowrap">
          <Button
            size="compact"
            onclick={() => add(referencesOf(rows, selection))}
            >Add reference</Button
          >
        </span>
        <span aria-hidden="true" class="min-w-0 truncate text-ui text-mut"
          >{announcement}</span
        >
      {/if}
    </div>
  {/if}
</div>

{#snippet selectedMark(index: number)}
  <span aria-hidden="true" class="inline-block w-2 text-pri"
    >{isRowSelected(index) ? SELECTED_MARK : ""}</span
  >
  {#if isRowSelected(index)}<span class="sr-only">selected </span>{/if}
{/snippet}
