<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import { formatTimestamp } from "$shared/utils";
  import type { Session } from "../models/agent";
  import {
    CANNOT_BE_REOPENED,
    cannotContinueText,
    currentSession,
    offersContinue,
    sessionAccessibleName,
    sessionLabel,
    sessionStates,
    sessionTimesText,
  } from "../models/session-line";
  import type { FailureText } from "../state/office-controller";
  import SessionNameField from "./session-name-field.svelte";

  interface Props {
    sessions: Session[];
    isBusy: boolean;
    /** Continues a session; left out, the list is read only and says
     * `readOnlyNote` (the sessions of an archived agent, 0044/FR-005). */
    oncontinue?: (sessionId: string) => void;
    readOnlyNote?: string;
    /** Renames the current session; left out, no line offers it (0102). */
    onrename?: (name: string | null) => Promise<FailureText>;
  }

  let { sessions, isBusy, oncontinue, readOnlyNote, onrename }: Props =
    $props();

  const currentId = $derived(currentSession(sessions)?.id);

  let list = $state<HTMLUListElement | null>(null);
  let continuedKey: string | null = null;
  let wasBusy = false;

  // A reopen makes a new newest run, so a task session's line keeps its key
  // by the task, not by the run id.
  function lineKey(session: Session): string {
    return session.task_id ?? session.id;
  }

  function continueSession(session: Session): void {
    continuedKey = lineKey(session);
    oncontinue?.(session.id);
  }

  // The button is disabled while the request runs, which drops its focus.
  // When the list is ready again, the focus returns to the line that the
  // person acted on, or to the list when that line is gone.
  $effect(() => {
    const finishedBusy = wasBusy && !isBusy;
    wasBusy = isBusy;
    if (!finishedBusy || continuedKey === null || list === null) return;
    const line = list.querySelector<HTMLElement>(
      `[data-line-key="${continuedKey}"]`,
    );
    continuedKey = null;
    if (document.activeElement !== document.body) return;
    (line?.querySelector("button") ?? line ?? list).focus();
  });
</script>

<section aria-labelledby="sessions-heading" class="flex flex-col gap-2">
  <h3 id="sessions-heading" class="text-[13px] font-semibold text-fg">
    Sessions
  </h3>
  {#if oncontinue === undefined && readOnlyNote !== undefined}
    <p class="text-ui text-mut">{readOnlyNote}</p>
  {/if}
  {#if sessions.length === 0}
    <p class="text-ui text-mut">This agent has not run yet.</p>
  {:else}
    <ul bind:this={list} tabindex="-1" class="flex flex-col gap-3">
      {#each sessions as session (session.id)}
        {@const label = sessionLabel(session)}
        {@const states = sessionStates(session)}
        <li
          class="flex flex-wrap items-center gap-3 text-ui text-fg"
          aria-label={sessionAccessibleName(session)}
          data-line-key={lineKey(session)}
          tabindex="-1"
        >
          {#if label !== null}
            <span class="break-words font-semibold">{label}</span>
          {/if}
          <span>{sessionTimesText(session)}</span>
          {#each states as state (state)}
            <span class="text-mut">{state}</span>
          {/each}
          {#if oncontinue !== undefined && offersContinue(session)}
            <Button
              size="compact"
              variant="secondary"
              disabled={isBusy}
              onclick={() => continueSession(session)}
            >
              Continue session from {formatTimestamp(
                session.started_at,
              )}{#if label !== null}<span class="sr-only">, {label}</span>{/if}
            </Button>
          {:else if oncontinue !== undefined && !states.includes(CANNOT_BE_REOPENED)}
            <span class="text-mut">
              {cannotContinueText(session)}
            </span>
          {/if}
          {#if onrename !== undefined && session.id === currentId}
            <SessionNameField
              name={session.session_name ?? ""}
              onsave={onrename}
            />
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>
