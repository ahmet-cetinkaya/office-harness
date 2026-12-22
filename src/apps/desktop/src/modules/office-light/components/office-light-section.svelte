<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import { OFFICE_LIGHT_CHOICES } from "../models/office-light";
  import {
    officeLight,
    pickOfficeLight,
  } from "../services/office-light-service";

  const HEADING_ID = "office-light-heading";
  const SUMMARY =
    "The light of the office: by the time of day, or always day or night.";
  const SAVE_FAILED_TEXT =
    "Could not save the office light. It applies until you close the app.";
  const GROUP_NAME = "office-light";
</script>

<SettingsCard title="Office light" headingId={HEADING_ID} summary={SUMMARY}>
  <!-- Native radios: one Tab stop, and the arrow keys move the choice (0092/FR-007). -->
  <div
    role="radiogroup"
    aria-labelledby={HEADING_ID}
    class="flex flex-wrap gap-x-6 gap-y-2"
  >
    {#each OFFICE_LIGHT_CHOICES as option (option.value)}
      <label class="flex min-h-6 items-center gap-2 text-ui text-fg">
        <input
          type="radio"
          name={GROUP_NAME}
          value={option.value}
          checked={$officeLight.choice === option.value}
          onchange={() => pickOfficeLight(option.value)}
        />
        {option.label}
      </label>
    {/each}
  </div>
  {#if $officeLight.isSaveFailed}
    <p class="text-ui text-bad">{SAVE_FAILED_TEXT}</p>
  {/if}
</SettingsCard>
