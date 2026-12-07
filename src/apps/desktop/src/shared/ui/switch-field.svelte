<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    label: string;
    checked: boolean;
    /** The ids of the texts that explain the switch, for assistive tech. */
    describedby?: string;
  }

  let { label, checked = $bindable(), describedby }: Props = $props();

  // The track is the input itself, so the window's focus mark lands on it. The
  // line token against the card is above the 3:1 that a control needs; the
  // row is 2.75rem tall, so the whole label is a target above 44px.
  const trackClass =
    "relative h-6 w-11 shrink-0 appearance-none rounded-full border border-line bg-s2 before:absolute before:left-0.5 before:top-0.5 before:size-4 before:rounded-full before:bg-fg before:transition-transform checked:border-pri checked:bg-pri checked:before:translate-x-5 checked:before:bg-pri-ink motion-reduce:before:transition-none";
</script>

<label class="flex min-h-11 items-center justify-between gap-4 text-sm text-fg">
  {label}
  <input
    type="checkbox"
    role="switch"
    aria-describedby={describedby}
    class={trackClass}
    bind:checked
  />
</label>
