<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import type { CoreClient } from "../../../core/api";
  import {
    editorFolderOf,
    OpenInEditorButton,
    type EditorLauncher,
  } from "../../code-editor";
  import { formatLoadedAt, visibleLine } from "../models/file-view";
  import { createFileViewService } from "../services/file-view-service";
  import {
    createFileViewState,
    type FileViewTab,
  } from "../state/file-view.svelte";
  import ChangeList from "./change-list.svelte";
  import FileContent from "./file-content.svelte";
  import FileTree from "./file-tree.svelte";
  import HistoryList from "./history-list.svelte";

  interface Props {
    client: CoreClient;
    agentId: string;
    /** Opens a file of this agent in a tab of the window (0039). */
    onopenfile: (path: string) => void;
    /** The folder of the agent's project, or null for an agent without one. */
    projectFolder: string | null;
    /** Opens a folder in the person's code editor (0043). */
    launchEditor: EditorLauncher;
    /** The agent's own worktree, or null: only then is "Against base" offered (0062). */
    worktree: { base: string; branch: string } | null;
  }

  const TABS: { id: FileViewTab; label: string }[] = [
    { id: "files", label: "Files" },
    { id: "changes", label: "Changes" },
    { id: "history", label: "History" },
  ];

  let {
    client,
    agentId,
    onopenfile,
    projectFolder,
    launchEditor,
    worktree,
  }: Props = $props();

  const uid = $props.id();
  // The browser mounts for one agent, so both are first values.
  // svelte-ignore state_referenced_locally
  const fileView = createFileViewState(
    createFileViewService(client),
    agentId,
    openFile,
    worktree !== null,
  );
  let openedAnnouncement = $state<string | null>(null);
  let openedCount = $state(0);

  // Focus stays on the tree row, so the opening is announced (0039 A5).
  function openFile(path: string): void {
    onopenfile(path);
    openedAnnouncement = `${visibleLine(path)} opened in a tab.`;
    openedCount += 1;
  }
  const view = fileView.view;
  const readAt = $derived(
    view.tab === "changes" && view.choice === "against_base"
      ? view.comparison.readAt
      : view[view.tab].readAt,
  );
  let tabList = $state<HTMLElement | null>(null);

  onMount(() => fileView.showTab("files"));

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
  <Announcer
    announcement={openedAnnouncement}
    role="status"
    count={openedCount}
  />
  <div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-ui text-fg">
    {#if view.root !== null}
      <p class="min-w-0 flex-1 break-all">
        <span class="font-medium">Folder</span>
        {visibleLine(view.root)}
      </p>
    {/if}
    {#if readAt !== null}
      <p class="shrink-0 text-mut">Loaded at {formatLoadedAt(readAt)}</p>
    {/if}
    <Button size="compact" variant="secondary" onclick={fileView.refresh}
      >Refresh</Button
    >
    <OpenInEditorButton
      {client}
      launch={launchEditor}
      folder={editorFolderOf(projectFolder, view.root)}
    />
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

  <div
    role="tabpanel"
    id={`${uid}-panel`}
    aria-labelledby={`${uid}-tab-${view.tab}`}
    class="flex min-h-0 flex-1 flex-col"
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
      <ChangeList {fileView} />
    {:else}
      <HistoryList {fileView} />
    {/if}
  </div>
</section>
