<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    holdsText,
    settingName,
    targetText,
    type OfficePreview,
  } from "../models/office-preview";

  interface Props {
    preview: OfficePreview;
    /** The reason the confirm was refused, or null. */
    failure: string | null;
    isBusy: boolean;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { preview, failure, isBusy, onconfirm, oncancel }: Props = $props();

  // The explanation takes the opening focus, so one Enter cannot import a
  // file that the person has not read.
  let explanation = $state<HTMLElement | null>(null);
  const counts = $derived(preview.counts);
</script>

<Dialog title="Import preview" onclose={oncancel} initialFocus={explanation}>
  <p bind:this={explanation} tabindex="-1" class="text-mut">
    Nothing is imported yet. No agent starts, every schedule comes in off, and
    no secret comes with the file. Control characters are shown as symbols.
    Press Escape to cancel.
  </p>
  <!-- Focusable, so the keyboard can scroll the list on WebKitGTK. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <ul
    aria-label="What the file holds"
    tabindex="0"
    class="flex max-h-[50dvh] flex-col gap-4 overflow-y-auto text-ui text-fg"
  >
    {#if preview.settings.length > 0}
      <li class="flex flex-col gap-1">
        <h3 class="font-semibold">Settings that change</h3>
        <ul class="list-disc pl-5">
          {#each preview.settings as setting (setting.key)}
            <li>{settingName(setting.key)}: {setting.value}</li>
          {/each}
        </ul>
      </li>
    {/if}
    {#if preview.warnings.length > 0}
      <li class="flex flex-col gap-1">
        <h3 class="font-semibold">Warnings</h3>
        <ul class="list-disc pl-5">
          {#each preview.warnings as warning, index (index)}
            <li class="break-all">{warning}</li>
          {/each}
        </ul>
      </li>
    {/if}
    <li class="flex flex-col gap-1">
      <h3 class="font-semibold">Agents ({preview.agents.length})</h3>
      <ul class="flex flex-col gap-2">
        {#each preview.agents as agent, index (index)}
          <li class="rounded-[10px] border border-hair p-3">
            <h4 class="font-medium">{agent.name}</h4>
            <dl class="grid grid-cols-[max-content_1fr] gap-x-4">
              <dt>Command</dt>
              <dd class="break-all">{agent.command}</dd>
              <dt>Folder</dt>
              <dd class="break-all">{agent.working_folder ?? "none"}</dd>
              <dt>Flags</dt>
              <dd class="break-all">
                {agent.flags.length > 0 ? agent.flags.join(" ") : "none"}
              </dd>
              <dt>Environment</dt>
              <dd class="break-all">
                {agent.env_names.length > 0
                  ? `${agent.env_names.join(", ")} (no values)`
                  : "none"}
              </dd>
              <dt>Startup prompt</dt>
              <dd class="break-all whitespace-pre-line">
                {agent.startup_prompt ?? "none"}
              </dd>
              <dt>Worktree branch</dt>
              <dd class="break-all">{agent.worktree_branch ?? "none"}</dd>
              <dt>Holds</dt>
              <dd>{holdsText(agent.holds)}</dd>
            </dl>
          </li>
        {/each}
      </ul>
    </li>
    <li class="flex flex-col gap-1">
      <h3 class="font-semibold">Projects ({preview.projects.length})</h3>
      <ul class="list-disc pl-5">
        {#each preview.projects as project, index (index)}
          <li class="break-all">{project.name}: {project.folder}</li>
        {/each}
      </ul>
    </li>
    <li class="flex flex-col gap-1">
      <h3 class="font-semibold">Schedules ({preview.schedules.length})</h3>
      <ul class="list-disc pl-5">
        {#each preview.schedules as schedule, index (index)}
          <li class="break-all">
            {schedule.name}, for {targetText(schedule.target)}: {schedule.text}
          </li>
        {/each}
      </ul>
    </li>
    <li class="flex flex-col gap-1">
      <h3 class="font-semibold">Templates ({preview.templates.length})</h3>
      <ul class="list-disc pl-5">
        {#each preview.templates as template, index (index)}
          <li class="break-all whitespace-pre-line">
            {template.name} ({template.kind}): {template.body}
          </li>
        {/each}
      </ul>
    </li>
    {#if preview.pinned_memory_titles.length > 0}
      <li class="flex flex-col gap-1">
        <h3 class="font-semibold">
          Pinned memory entries ({preview.pinned_memory_titles.length})
        </h3>
        <p>Agents get these titles in their briefing.</p>
        <ul class="list-disc pl-5">
          {#each preview.pinned_memory_titles as title, index (index)}
            <li class="break-all">{title}</li>
          {/each}
        </ul>
      </li>
    {/if}
    <li>
      Also: {counts.teams} teams, {counts.cards} cards, {counts.tasks} tasks, {counts.task_sessions}
      task sessions, {counts.memory_entries} memory entries.
    </li>
  </ul>
  {#if failure !== null}
    <FailureMessage lead="The office was not imported." message={failure} />
  {/if}
  <DialogFooter>
    <Button disabled={isBusy} onclick={onconfirm}>Import this office</Button>
    <Button variant="secondary" disabled={isBusy} onclick={oncancel}
      >Cancel</Button
    >
  </DialogFooter>
</Dialog>
