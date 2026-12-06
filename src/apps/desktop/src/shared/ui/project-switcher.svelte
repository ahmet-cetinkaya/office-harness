<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { COMPACT_FIELD_CLASS } from "./field-class";

  interface Props {
    projects: { id: string; name: string }[];
    /** The chosen project id, or null for "All projects". */
    value: string | null;
    onchange: (choice: string | null) => void;
  }

  let { projects, value, onchange }: Props = $props();

  const ALL_VALUE = "";
  const options = $derived([
    { value: ALL_VALUE, label: "All projects" },
    ...projects.map((project) => ({
      value: project.id,
      label: project.name,
    })),
  ]);

  const id = $props.id();

  function choose(event: Event & { currentTarget: HTMLSelectElement }): void {
    const next = event.currentTarget.value;
    onchange(next === ALL_VALUE ? null : next);
  }
</script>

<div>
  <label for={id} class="sr-only">Project</label>
  <select
    {id}
    value={value ?? ALL_VALUE}
    class="{COMPACT_FIELD_CLASS} pr-8"
    onchange={choose}
  >
    {#each options as option (option.value)}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
</div>
