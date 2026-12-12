<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import { formatTimestamp } from "$shared/utils";
  import type { Session } from "../models/agent";
  import {
    CANNOT_BE_REOPENED,
    offersContinue,
    sessionAccessibleName,
    sessionLabel,
    sessionStates,
    sessionTimesText,
  } from "../models/session-line";

  interface Props {
    sessions: Session[];
    isBusy: boolean;
    oncontinue: (sessionId: string) => void;
  }

  let { sessions, isBusy, oncontinue }: Props = $props();

  const NO_REASON = "The CLI cannot continue this session.";
</script>

<section aria-labelledby="sessions-heading" class="flex flex-col gap-2">
  <h3 id="sessions-heading" class="text-[13px] font-semibold text-fg">
    Sessions
  </h3>
  {#if sessions.length === 0}
    <p class="text-ui text-mut">This agent has not run yet.</p>
  {:else}
    <ul class="flex flex-col gap-3">
      {#each sessions as session (session.id)}
        {@const label = sessionLabel(session)}
        {@const states = sessionStates(session)}
        <li
          class="flex flex-wrap items-center gap-3 text-ui text-fg"
          aria-label={sessionAccessibleName(session)}
        >
          {#if label !== null}
            <span class="break-words font-semibold">{label}</span>
          {/if}
          <span>{sessionTimesText(session)}</span>
          {#each states as state (state)}
            <span class="text-mut">{state}</span>
          {/each}
          {#if offersContinue(session)}
            <Button
              size="compact"
              variant="secondary"
              disabled={isBusy}
              onclick={() => oncontinue(session.id)}
            >
              Continue session from {formatTimestamp(session.started_at)}
            </Button>
          {:else if !states.includes(CANNOT_BE_REOPENED)}
            <span class="text-mut">
              Cannot continue: {session.reason ?? NO_REASON}
            </span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>
