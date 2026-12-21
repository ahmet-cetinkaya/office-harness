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
    type DiffLineKind,
    type DiffTarget,
  } from "../models/file-view";
  import {
    keyedLines,
    nearestKeptKey,
    type KeyedLine,
  } from "../models/live-load";
  import type { ViewedDiff } from "../state/file-view.svelte";

  interface Props {
    viewed: ViewedDiff | null;
    /** What shows while no file is chosen. */
    idleText: string;
    /** What shows for a file whose diff holds no line. */
    noChangeText?: string;
    onreveal: () => void;
  }

  let {
    viewed,
    idleText,
    noChangeText = NO_DIFF_TEXT,
    onreveal,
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
      <!-- Focusable, so the keyboard can scroll it. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div
        bind:this={diffRegion}
        role="region"
        aria-label="Diff"
        tabindex="0"
        class="min-h-0 flex-1 overflow-auto rounded-md border border-hair bg-card"
      >
        <table class="border-collapse font-mono text-ui text-fg">
          <tbody>
            {#each rows as { key, line } (key)}
              <tr class={LINE_CLASS[line.kind]} data-line-key={key}>
                {#if line.kind === "hunk"}
                  <td colspan="4" class="px-3 whitespace-pre">{line.text}</td>
                {:else}
                  <th
                    scope="row"
                    class="px-2 text-right align-top font-normal text-mut select-none"
                  >
                    {line.oldNumber ?? ""}
                  </th>
                  <td class="px-2 text-right align-top text-mut select-none">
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
    {/if}
  {/if}
</div>
