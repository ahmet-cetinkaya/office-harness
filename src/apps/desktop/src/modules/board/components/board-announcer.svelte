<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";

  interface Props {
    announcement: string | null;
    /** Counts the board's announcements. */
    count: number;
    /** The count after which this region speaks, when it is not the count at
     * mount: for a text that was announced while the last region left. */
    baseline?: number;
  }

  let { announcement, count, baseline }: Props = $props();

  // The board speaks only what it announces after this region is mounted, so
  // an old result does not show again each time a dialog opens or closes.
  // svelte-ignore state_referenced_locally
  const countAtMount = baseline ?? count;

  // The region mounts empty and takes its text after the mount, because a
  // region that is inserted already holding its text is often not reported.
  let isMounted = $state(false);
  onMount(() => {
    isMounted = true;
  });
  const spokenText = $derived(
    isMounted && count > countAtMount ? announcement : null,
  );
</script>

<Announcer role="status" announcement={spokenText} {count} />
