<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Announcer from "$shared/ui/announcer.svelte";

  interface Props {
    announcement: string | null;
    /** Counts the board's announcements. */
    count: number;
  }

  let { announcement, count }: Props = $props();

  // The board speaks only what it announces after this region is mounted, so
  // an old result does not show again each time a dialog opens or closes.
  // svelte-ignore state_referenced_locally
  const countAtMount = count;
</script>

<Announcer
  role="status"
  announcement={count > countAtMount ? announcement : null}
  {count}
/>
