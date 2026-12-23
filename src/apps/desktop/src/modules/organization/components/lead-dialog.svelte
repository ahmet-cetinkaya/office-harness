<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  Change lead and Make lead (FR-006): the team, the new lead, and whether
  the old lead stays in the team as a member (the default) or leaves it.
  The choices follow the tree, so a refusal shows the current agents.
-->
<script lang="ts" module>
  /** What the person confirmed. */
  export interface LeadAnswer {
    teamId: string;
    newLeadId: string;
    /** Null for a team without a lead, which has no old lead. */
    oldLeadStays: boolean | null;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { PlaceChoice } from "../models/place-choices";
  import RadioChoices from "./radio-choices.svelte";
  import { HIERARCHY_REFUSAL_LEAD } from "../../hierarchy";

  interface Props {
    title: string;
    /** One team for Change lead or a member's Make lead; every team for an
     * agent without a role. */
    teams: readonly PlaceChoice[];
    /** Change lead: the title names the team, so no team choice shows. */
    isTeamFixed: boolean;
    /** The agents that can take the lead of a team. */
    candidatesOf: (teamId: string) => readonly PlaceChoice[];
    /** Make lead: the title names the new lead, so no lead choice shows. */
    isLeadFixed: boolean;
    /** The lead of a team by name, or null while it has none. */
    leadNameOf: (teamId: string) => string | null;
    onconfirm: (answer: LeadAnswer) => Promise<string | null>;
    onclose: () => void;
  }

  let {
    title,
    teams,
    isTeamFixed,
    candidatesOf,
    isLeadFixed,
    leadNameOf,
    onconfirm,
    onclose,
  }: Props = $props();

  const STAYS = "stays";
  const LEAVES = "leaves";

  // svelte-ignore state_referenced_locally
  let teamId = $state(teams[0]?.value ?? "");
  let newLeadId = $state("");
  let oldLead = $state(STAYS);
  let failure = $state<string | null>(null);
  let isBusy = $state(false);

  const candidates = $derived(candidatesOf(teamId));
  // Make lead names its agent, so it has a candidate even without a team.
  const canConfirm = $derived(teams.length > 0 && candidates.length > 0);
  const leadName = $derived(leadNameOf(teamId));
  const oldLeadChoices = $derived([
    { value: STAYS, label: `${leadName} stays in the team as a member` },
    { value: LEAVES, label: `${leadName} leaves the team, without a role` },
  ]);

  // A new team starts on its first candidate. A picked agent that left the
  // tree stays picked, so the office refuses it (US6 scenario 9).
  $effect(() => {
    const chosenTeam = teamId;
    untrack(() => {
      newLeadId = candidatesOf(chosenTeam)[0]?.value ?? "";
    });
  });

  async function confirm(): Promise<void> {
    if (isBusy || !canConfirm) return;
    isBusy = true;
    try {
      failure = await onconfirm({
        teamId,
        newLeadId,
        oldLeadStays: leadName === null ? null : oldLead === STAYS,
      });
    } finally {
      isBusy = false;
    }
  }
</script>

<Dialog {title} {onclose}>
  {#if teams.length === 0}
    <p class="text-mut">No team exists yet.</p>
  {:else}
    {#if !isTeamFixed}
      <RadioChoices legend="Team" choices={teams} bind:value={teamId} />
    {/if}
    {#if candidates.length === 0}
      <p class="text-mut">No agent can take the lead of this team.</p>
    {:else}
      {#if !isLeadFixed}
        <RadioChoices
          legend="New lead"
          choices={candidates}
          bind:value={newLeadId}
        />
      {/if}
      {#if leadName !== null}
        <RadioChoices
          legend="The old lead"
          choices={oldLeadChoices}
          bind:value={oldLead}
        />
      {/if}
    {/if}
  {/if}
  {#if failure !== null}
    <FailureMessage lead={HIERARCHY_REFUSAL_LEAD} message={failure} />
  {/if}
  <DialogFooter>
    {#if canConfirm}
      <Button disabled={isBusy} onclick={() => void confirm()}>
        {leadName === null ? "Make lead" : "Change lead"}
      </Button>
    {/if}
    <Button variant="secondary" onclick={onclose}>Cancel</Button>
  </DialogFooter>
</Dialog>
