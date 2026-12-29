<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import type { CoreClient } from "../../../core/api";
  import {
    editorFolderOf,
    OpenInEditorButton,
    type EditorLauncher,
  } from "../../code-editor";
  import { formatLoadedAt, visibleLine } from "../models/file-view";
  import type { FileViewState, FileViewTab } from "../state/file-view.svelte";
  import { liveStatusText } from "../models/live-load";
  import type { ReferenceDraft } from "../models/reference-draft";
  import ChangeList from "./change-list.svelte";
  import FileContent from "./file-content.svelte";
  import FileTree from "./file-tree.svelte";
  import HistoryList from "./history-list.svelte";

  interface Props {
    client: CoreClient;
    /** The state of this agent's file view; its owner keeps it while the browser is hidden (0091/D3). */
    fileView: FileViewState;
    /** The folder of the agent's project for the code editor, or null to open the folder that this view shows. */
    projectFolder: string | null;
    /** Opens a folder in the person's code editor (0043). */
    launchEditor: EditorLauncher;
    /** Takes the references that a selection or a hunk of a diff offers; the tray wires it. */
    onaddreferences: (drafts: ReferenceDraft[]) => void;
  }

  const TABS: { id: FileViewTab; label: string }[] = [
    { id: "files", label: "Files" },
    { id: "changes", label: "Changes" },
    { id: "history", label: "History" },
  ];

  let {
    client,
    fileView,
    projectFolder,
    launchEditor,
    onaddreferences,
  }: Props = $props();

  const uid = $props.id();
  // svelte-ignore state_referenced_locally
  const view = fileView.view;
  const readAt = $derived(
    view.tab === "changes" && view.choice === "against_base"
      ? view.comparison.readAt
      : view[view.tab].readAt,
  );
  let tabList = $state<HTMLElement | null>(null);

  const isChanges = $derived(view.tab === "changes");
  const liveStatus = $derived(
    isChanges ? liveStatusText(view.isLivePaused, view.liveDelayMs) : null,
  );

  onMount(() => fileView.startFirstPart());

  // Loads by itself only while the Changes part shows; leaving the part or the
  // browser stops it (0091/D5).
  $effect(() => {
    if (!isChanges) return;
    fileView.startLive();
    return () => fileView.stopLive();
  });

  function moveTab(event: KeyboardEvent, index: number): void {
    const last = TABS.length - 1;
    const targets: Record<string, number> = {
      ArrowRight: index === last ? 0 : index + 1,
      ArrowLeft: index === 0 ? last : index - 1,
      Home: 0,
      End: last,
    };
    const target = targets[event.key];
    if (target === undefined) return;
    event.preventDefault();
    fileView.showTab(TABS[target].id);
    tabList?.querySelectorAll<HTMLElement>('[role="tab"]')[target]?.focus();
  }
</script>

<section aria-label="Files" class="flex min-h-0 flex-1 flex-col gap-3">
  <div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-ui text-fg">
    {#if view.root !== null}
      <p class="min-w-0 flex-1 break-all">
        <span class="font-medium">Folder</span>
        {visibleLine(view.root)}
      </p>
    {/if}
    {#if readAt !== null}
      <p class="shrink-0 text-mut">
        {isChanges ? "Updated" : "Loaded at"}
        {formatLoadedAt(readAt)}
      </p>
    {/if}
    <Button size="compact" variant="secondary" onclick={fileView.refresh}
      >Refresh</Button
    >
    <OpenInEditorButton
      {client}
      launch={launchEditor}
      folder={editorFolderOf(projectFolder, view.root)}
    />
    <!-- The line has its place without a text too: a press in the diff pauses
      the updates, and the text of the pause must not move the lines. It stays in
      every part, so that the names of the parts below keep their place. -->
    <p class="min-h-lh w-full text-mut">{liveStatus}</p>
  </div>

  <div
    bind:this={tabList}
    role="tablist"
    aria-label="File view parts"
    class="flex gap-1 border-b border-hair"
  >
    {#each TABS as tab, index (tab.id)}
      <button
        type="button"
        role="tab"
        id={`${uid}-tab-${tab.id}`}
        aria-selected={view.tab === tab.id}
        aria-controls={`${uid}-panel`}
        tabindex={view.tab === tab.id ? 0 : -1}
        class="min-h-[26px] rounded-t-md px-3 text-ui font-medium text-fg hover:bg-s2 aria-selected:border-b-2 aria-selected:border-pri aria-selected:text-pri"
        onclick={() => fileView.showTab(tab.id)}
        onkeydown={(event) => moveTab(event, index)}
      >
        {tab.label}
      </button>
    {/each}
  </div>

  <!-- A list and its detail stand side by side by the width of this panel: the
    agent region takes a part of the window. In a low window the view scrolls. -->
  <div
    role="tabpanel"
    id={`${uid}-panel`}
    aria-labelledby={`${uid}-tab-${view.tab}`}
    class="@container flex min-h-112 flex-1 flex-col"
  >
    {#if view.tab === "files"}
      <!-- Stacked at every width: the 500 px agent card has no room for two columns. -->
      <div
        class="grid min-h-0 flex-1 grid-rows-[minmax(6rem,60%)_minmax(0,1fr)] gap-3"
      >
        <FileTree {fileView} />
        <FileContent {fileView} />
      </div>
    {:else if view.tab === "changes"}
      <ChangeList {fileView} {onaddreferences} />
    {:else}
      <HistoryList {fileView} />
    {/if}
  </div>
</section>
