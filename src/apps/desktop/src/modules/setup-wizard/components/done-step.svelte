<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    agentName,
    ceoOf,
    madeProject,
    madeTeam,
  } from "../models/made-things";
  import { emptySetup } from "../models/setup-state";
  import { guideText } from "../models/setup-texts";
  import type { SetupSnapshot } from "../state/setup-controller";
  import StructureLine from "./structure-line.svelte";

  interface Props {
    snapshot: SetupSnapshot;
  }

  let { snapshot }: Props = $props();

  const office = $derived(snapshot.office);
  const made = $derived((snapshot.state ?? emptySetup()).made);
  const ceo = $derived(office === null ? null : ceoOf(office));
  const project = $derived(office === null ? null : madeProject(office, made));
  const team = $derived(office === null ? null : madeTeam(office, made));
</script>

<p class="text-ui text-fg">Your office is ready. It has:</p>
<ul
  class="flex list-disc flex-col gap-1 pl-5 text-ui text-fg [overflow-wrap:anywhere]"
>
  {#if ceo !== null}<li>CEO: <strong>{ceo.name}</strong></li>{/if}
  {#if project !== null}
    <li>Project: <strong>{project.name}</strong></li>
  {/if}
  {#if team !== null && office !== null}
    <li>
      Team: <strong>{team.name}</strong>, led by
      <strong>{agentName(office, team.lead.id)}</strong>
    </li>
  {/if}
</ul>
{#if snapshot.guideSource !== null}
  <p class="text-ui text-mut">{guideText(snapshot.guideSource)}</p>
{/if}
<StructureLine canChangeStructure={snapshot.canChangeStructure} />
