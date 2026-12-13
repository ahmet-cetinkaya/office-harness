<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The Details tab of an archived agent (0044/FR-005): read only. It shows the
  archive, the action record, and the sessions without Continue, and offers
  Restore and Delete permanently, and nothing else.
-->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { formatTimestamp } from "$shared/utils";
  import {
    SessionList,
    type AgentDetailsState,
    type ArchivedAgent,
  } from "../../modules/agent";
  import { ActionRecord } from "../../modules/audit";
  import {
    archiveActorText,
    archiveSetText,
    ARCHIVED_SESSIONS_NOTE,
    CEO_PLACE_TEXT,
  } from "./archived-agent-text";

  interface Props {
    agent: ArchivedAgent;
    details: AgentDetailsState;
    /** The last place and own project as text, or null for a CEO. */
    placeText: string | null;
    /** How many agents of the same archive set are still archived. */
    setCount: number;
    onrestore: () => void;
    ondelete: () => void;
    onretry: () => void;
  }

  let {
    agent,
    details,
    placeText,
    setCount,
    onrestore,
    ondelete,
    onretry,
  }: Props = $props();

  const { archive } = $derived(agent);
</script>

<section aria-labelledby="details-heading" class="flex flex-col gap-4">
  <h3 id="details-heading" class="text-[13px] font-semibold text-fg">
    Details
  </h3>
  <section aria-labelledby="archive-heading" class="flex flex-col gap-2">
    <h4 id="archive-heading" class="text-[13px] font-semibold text-fg">
      Archive
    </h4>
    <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-2 text-ui text-fg">
      <dt class="font-semibold">Archived</dt>
      <dd>
        <time datetime={new Date(archive.at).toISOString()}>
          {formatTimestamp(archive.at)}
        </time>
        by {archiveActorText(archive.by)}
      </dd>
      <dt class="font-semibold">Last place</dt>
      <dd>{placeText ?? CEO_PLACE_TEXT}</dd>
      <dt class="font-semibold">Set</dt>
      <dd>{archiveSetText(setCount)}</dd>
      {#if agent.worktree}
        <dt class="font-semibold">Branch</dt>
        <dd class="break-all">{agent.worktree.branch}</dd>
        <dt class="font-semibold">Worktree folder</dt>
        <dd class="break-all">{agent.worktree.folder}</dd>
      {/if}
      {#if agent.task != null}
        <dt class="font-semibold">Task</dt>
        <dd class="break-words">{agent.task.text}</dd>
      {/if}
    </dl>
  </section>

  {#if details.phase === "loading"}
    <p role="status" class="text-ui text-mut">Loading the agent's details.</p>
  {:else if details.phase === "failed"}
    <FailureMessage
      lead="The details did not load."
      message={details.failure ?? ""}
    />
    <div>
      <Button size="compact" variant="secondary" onclick={onretry}
        >Try again</Button
      >
    </div>
  {:else}
    <ActionRecord entries={details.actions} />
    <SessionList
      sessions={details.sessions}
      isBusy={false}
      readOnlyNote={ARCHIVED_SESSIONS_NOTE}
    />
  {/if}

  <div class="flex flex-wrap gap-2">
    <Button size="compact" variant="secondary" onclick={onrestore}>
      Restore
    </Button>
    <Button size="compact" variant="outline-danger" onclick={ondelete}>
      Delete permanently
    </Button>
  </div>
</section>
