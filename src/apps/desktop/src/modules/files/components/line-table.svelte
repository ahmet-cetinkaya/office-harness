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
  const cursorRowId = $derived(
    current.cursor === null ? undefined : rowId(current.cursor),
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

  function add(references: LineReference[]): void {
    if (references.length === 0) return;
    onadd(references);
    held = { cursor: current.cursor, selection: null };
    region?.focus();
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
  // text selection and move the focus off the region.
  function onPointerdown(event: PointerEvent): void {
    const isNumber =
      event.target instanceof Element &&
      event.target.closest(NUMBER_SELECTOR) !== null;
    const index = rowIndexOf(event.target);
    if (!isSelectable || !isNumber || index === null) return;
    if (event.button !== PRIMARY_BUTTON) return;
    event.preventDefault();
    region?.focus();
    isDragging = true;
    update(pressRow(rows, current, index, event.shiftKey));
  }

  function onPointermove(event: PointerEvent): void {
    const index = rowIndexOf(event.target);
    if (!isDragging || index === null) return;
    update(dragTo(rows, current, index));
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

<div class="flex min-h-0 flex-1 flex-col gap-2">
  {#if selection !== null}
    <div class="flex items-center gap-3">
      <Button size="compact" onclick={() => add(referencesOf(rows, selection))}
        >Add reference</Button
      >
      <span aria-hidden="true" class="text-ui text-mut">{announcement}</span>
    </div>
  {/if}
  <p role="status" class="sr-only">{announcement}</p>
  <!-- Focusable, so the keyboard can scroll it and move the line cursor. -->
  <!-- The region role stays, so that the region keeps its name for assistive
       technology and for the tests; the cursor row is the active descendant. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_role_supports_aria_props -->
  <div
    bind:this={region}
    role="region"
    aria-label={label}
    aria-activedescendant={cursorRowId}
    tabindex="0"
    class="min-h-0 flex-1 overflow-auto rounded-md border border-hair bg-card"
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
                class="px-3 text-right align-top font-normal text-mut select-none"
              >
                {@render selectedMark(index)}{line.newNumber}
              </th>
              <td class="pr-3 whitespace-pre">{line.text}</td>
            {:else}
              <th
                scope="row"
                data-number
                class="px-2 text-right align-top font-normal text-mut select-none"
              >
                {@render selectedMark(index)}{line.oldNumber ?? ""}
              </th>
              <td
                data-number
                class="px-2 text-right align-top text-mut select-none"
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
</div>

{#snippet selectedMark(index: number)}
  <span aria-hidden="true" class="inline-block w-2 text-pri"
    >{isRowSelected(index) ? SELECTED_MARK : ""}</span
  >
  {#if isRowSelected(index)}<span class="sr-only">selected </span>{/if}
{/snippet}
