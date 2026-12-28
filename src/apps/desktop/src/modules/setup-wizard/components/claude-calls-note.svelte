<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Said for a CEO that runs `claude`, which asks for each new command (0113/FR-004). -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { openRepositoryLink, toCoreRequestError } from "../../../core/api";
  import { CLAUDE_CALLS_TEXT, CLAUDE_CALLS_URL } from "../models/setup-texts";

  let failure = $state<string | null>(null);

  async function openDocument(): Promise<void> {
    failure = null;
    try {
      await openRepositoryLink(CLAUDE_CALLS_URL);
    } catch (rejection) {
      failure = toCoreRequestError(rejection).message;
    }
  }
</script>

<div class="flex flex-wrap items-center gap-2">
  <p class="text-ui text-mut">{CLAUDE_CALLS_TEXT}</p>
  <Button
    variant="secondary"
    size="compact"
    onclick={() => void openDocument()}
  >
    Read what it allows
  </Button>
</div>
{#if failure !== null}
  <FailureMessage lead="The page did not open." message={failure} />
{/if}
