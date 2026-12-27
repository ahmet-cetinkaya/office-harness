<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import { formatTimestamp } from "$shared/utils";
  import type { EntryVersion } from "../models/memory-entry";
  import { authorText } from "../models/memory-text";
  import MemoryContent from "./memory-content.svelte";

  interface Props {
    versions: readonly EntryVersion[];
  }

  let { versions }: Props = $props();

  const uid = $props.id();
  let shownNumber = $state<number | null>(null);

  const toggle = (number: number) =>
    (shownNumber = shownNumber === number ? null : number);
</script>

<section aria-labelledby="{uid}-heading" class="flex flex-col gap-2">
  <h4 id="{uid}-heading" class="font-semibold text-fg">History</h4>
  <ul class="flex flex-col gap-1">
    {#each versions as version (version.number)}
      {@const isShown = shownNumber === version.number}
      <li class="flex flex-col gap-1">
        <div class="flex flex-wrap items-center gap-2">
          <span id="{uid}-{version.number}">
            Version {version.number}, {authorText(version.author)}, {formatTimestamp(
              version.written_at,
            )}
          </span>
          <Button
            variant="secondary"
            size="compact"
            describedby="{uid}-{version.number}"
            onclick={() => toggle(version.number)}
          >
            {isShown ? "Hide" : "Show"}
          </Button>
        </div>
        {#if isShown}
          <div class="rounded-md border border-hair p-2">
            <MemoryContent content={version} />
          </div>
        {/if}
      </li>
    {/each}
  </ul>
</section>
