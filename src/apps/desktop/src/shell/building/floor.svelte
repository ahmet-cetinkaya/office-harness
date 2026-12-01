<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Desk as DeskModel, Floor, FloorNote } from "./building";
  import Desk from "./desk.svelte";
  import type { DeskFacts } from "./desk-text";

  interface Props {
    floor: Floor;
    factsOf: (desk: DeskModel, floorLabel: string) => DeskFacts;
    selectedAgentId: string | null;
    tabStopAgentId: string | null;
    onkey: (event: KeyboardEvent, desk: DeskModel) => void;
    onopen: (agentId: string, control: HTMLElement) => void;
    onfocusdesk: (agentId: string) => void;
  }

  const NOTE_TEXT: Record<FloorNote, string> = {
    "no-agents": "The office has no agents yet.",
    "no-ceo": "The office has no CEO.",
    "ceo-outside-choice":
      "The CEO is outside the project choice or the search.",
    "no-members": "This team has no members.",
  };
  const OFFICE_NAME: Record<string, string> = {
    ceo: "CEO office",
    team: "Lead office",
  };

  let {
    floor,
    factsOf,
    selectedAgentId,
    tabStopAgentId,
    onkey,
    onopen,
    onfocusdesk,
  }: Props = $props();

  const headingId = $derived(`floor-${floor.id}`);
  const officeName = $derived(OFFICE_NAME[floor.kind] ?? null);
</script>

{#snippet deskOf(desk: DeskModel)}
  <Desk
    {desk}
    facts={factsOf(desk, floor.label)}
    isSelected={desk.agentId === selectedAgentId}
    isTabStop={desk.agentId === tabStopAgentId}
    {onkey}
    {onopen}
    {onfocusdesk}
  />
{/snippet}

<div
  role="group"
  aria-label="Floor {floor.label}"
  data-floor={floor.id}
  class="flex flex-col gap-3 rounded-md border border-hair bg-floor p-4"
>
  <h2
    id={headingId}
    tabindex="-1"
    class="text-lg font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
  >
    {floor.label}
    {#if floor.needsYouCount > 0}
      <span class="font-normal text-acc" data-floor-needs-you>
        ({floor.needsYouCount} need you)
      </span>
    {/if}
  </h2>
  {#if floor.note !== null}
    <p class="text-mut">{NOTE_TEXT[floor.note]}</p>
  {/if}
  <div class="flex flex-wrap items-start gap-4">
    {#if officeName !== null}
      <div
        class="flex flex-col gap-1 rounded-md border border-wall-line bg-wall p-2"
      >
        <span class="text-sm text-mut">{officeName}</span>
        {#if floor.lead !== null}
          {@render deskOf(floor.lead)}
        {/if}
      </div>
    {/if}
    {#if floor.others.length > 0}
      <ul class="flex flex-1 flex-wrap gap-3">
        {#each floor.others as desk (desk.agentId)}
          <li>{@render deskOf(desk)}</li>
        {/each}
      </ul>
    {/if}
  </div>
</div>
