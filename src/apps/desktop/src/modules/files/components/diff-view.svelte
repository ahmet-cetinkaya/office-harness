<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    BINARY_FILE_TEXT,
    NO_DIFF_TEXT,
    SECRET_DIFF_TEXT,
    tooLargeText,
    visibleLine,
    type DiffTarget,
  } from "../models/file-view";
  import type { LineReference } from "../models/line-selection";
  import {
    diffDrafts,
    type ReferenceDraft,
    type ReferenceSource,
  } from "../models/reference-draft";
  import {
    keyedLines,
    nearestKeptKey,
    type KeyedLine,
  } from "../models/live-load";
  import type { ViewedDiff } from "../state/file-view.svelte";
  import LineTable from "./line-table.svelte";

  interface Props {
    viewed: ViewedDiff | null;
    /** What shows while no file is chosen. */
    idleText: string;
    /** What shows for a file whose diff holds no line. */
    noChangeText?: string;
    onreveal: () => void;
    /** Whether lines can be selected; the diff of a commit offers none. */
    canSelectLines?: boolean;
    /** Which diff this is, for the references it offers. */
    source?: ReferenceSource;
    /** The full id of the commit that the old side counts in, or null. */
    commit?: string | null;
    /** Takes the references of a selection or a hunk; the tray wires it. */
    onaddreferences?: (drafts: ReferenceDraft[]) => void;
    /** Told when a line selection starts and ends, to pause the live reload. */
    onselectionchange?: (hasSelection: boolean) => void;
  }

  let {
    viewed,
    idleText,
    noChangeText = NO_DIFF_TEXT,
    onreveal,
    canSelectLines = false,
    source = "since_last_commit",
    commit = null,
    onaddreferences = () => {},
    onselectionchange = () => {},
  }: Props = $props();

  let diffRegion = $state<HTMLDivElement | null>(null);
  // The row at the top of the region before a live read replaced the lines
  // (0091/D6): its key, its distance from the top edge, and the rows it sat in.
  interface TopAnchor {
    key: string;
    offset: number;
    diffId: string;
    rows: KeyedLine[];
  }
  let topAnchor: TopAnchor | null = null;
  let shownRows: KeyedLine[] = [];
  const rows = $derived(keyedLines(viewed?.lines ?? []));

  function addReferences(references: LineReference[]): void {
    if (viewed === null) return;
    const origin = {
      path: viewed.target.path,
      source,
      commit,
      isSecret: viewed.revealed,
    };
    onaddreferences(diffDrafts(origin, viewed.lines, references));
  }

  function diffIdOf(diff: ViewedDiff | null): string {
    return diff === null
      ? ""
      : `${diff.target.commit ?? ""}\0${diff.target.path}`;
  }

  function rowElements(): HTMLElement[] {
    return [
      ...(diffRegion?.querySelectorAll<HTMLElement>("[data-line-key]") ?? []),
    ];
  }

  function readTopAnchor(): TopAnchor | null {
    if (diffRegion === null || diffRegion.scrollTop === 0) return null;
    const regionTop = diffRegion.getBoundingClientRect().top;
    const top = rowElements().find(
      (row) => row.getBoundingClientRect().bottom > regionTop,
    );
    if (top === undefined) return null;
    return {
      key: top.dataset.lineKey ?? "",
      offset: top.getBoundingClientRect().top - regionTop,
      diffId: diffIdOf(viewed),
      rows: shownRows,
    };
  }

  function restoreTopAnchor(anchor: TopAnchor): void {
    const key = nearestKeptKey(anchor.rows, anchor.key, rows);
    const row = rowElements().find(
      (element) => element.dataset.lineKey === key,
    );
    if (diffRegion === null || row === undefined) return;
    const regionTop = diffRegion.getBoundingClientRect().top;
    diffRegion.scrollTop +=
      row.getBoundingClientRect().top - regionTop - anchor.offset;
  }

  // Before the lines change the DOM still shows the old rows, so the top row is
  // read there; after the update it goes back to the same place.
  $effect.pre(() => {
    void rows;
    untrack(() => {
      topAnchor = readTopAnchor();
    });
  });

  $effect(() => {
    const next = rows;
    untrack(() => {
      const anchor = topAnchor;
      topAnchor = null;
      shownRows = next;
      if (anchor !== null && anchor.diffId === diffIdOf(viewed)) {
        restoreTopAnchor(anchor);
      }
    });
  });

  // The diff that Reveal asked for; a reveal re-reads the same target, so a
  // different target is another file, and its diff keeps the focus where it is.
  let revealedTarget = $state.raw<DiffTarget | null>(null);

  function reveal(): void {
    revealedTarget = viewed?.target ?? null;
    onreveal();
  }

  // The Reveal button leaves the page when the diff replaces it, so focus
  // moves to the diff once the request ends instead of dropping to the body.
  $effect(() => {
    if (revealedTarget === null) return;
    if (viewed?.target !== revealedTarget) {
      revealedTarget = null;
      return;
    }
    if (viewed.phase === "loading") return;
    revealedTarget = null;
    diffRegion?.focus();
  });
</script>

<div class="flex min-h-0 min-w-0 flex-col gap-3">
  {#if viewed === null}
    <p class="text-mut">{idleText}</p>
  {:else}
    <h3 class="font-mono text-ui break-all text-fg">
      {visibleLine(viewed.target.path)}
    </h3>
    {#if viewed.phase === "loading"}
      <p role="status" class="text-mut">Loading the diff.</p>
    {:else if viewed.phase === "failed"}
      <FailureMessage
        lead="The diff did not load."
        message={viewed.failure ?? ""}
      />
    {:else if viewed.diff?.state === "secret"}
      <p role="status" class="text-fg">{SECRET_DIFF_TEXT}</p>
      <div><Button onclick={reveal}>Reveal</Button></div>
    {:else if viewed.diff?.state === "too_large"}
      <p role="status" class="text-fg">
        {tooLargeText("This change", viewed.diff.size)}
      </p>
    {:else if viewed.diff?.state === "binary"}
      <p role="status" class="text-fg">{BINARY_FILE_TEXT}</p>
    {:else if viewed.diff?.state === "none" || viewed.lines.length === 0}
      <p role="status" class="text-mut">{noChangeText}</p>
    {:else}
      <!-- A selection belongs to one diff, so another file starts without one. -->
      {#key diffIdOf(viewed)}
        <LineTable
          {rows}
          label="Diff"
          layout="diff"
          isSelectable={canSelectLines}
          bind:region={diffRegion}
          onadd={addReferences}
          {onselectionchange}
        />
      {/key}
    {/if}
  {/if}
</div>
