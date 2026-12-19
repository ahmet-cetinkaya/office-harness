<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import { THEME_CHOICES } from "../models/theme-choice";
  import {
    pickThemeChoice,
    themeChoice,
  } from "../services/theme-choice-service";

  const HEADING_ID = "theme-choice-heading";
  const SUMMARY = "Light or dark, or the same as your system.";
  const SAVE_FAILED_TEXT =
    "Could not save the theme. It applies until you close the app.";
  const GROUP_NAME = "theme-choice";
</script>

<SettingsCard title="Theme" headingId={HEADING_ID} summary={SUMMARY}>
  <!-- Native radios: one Tab stop, and the arrow keys move the choice (0083/FR-005). -->
  <div
    role="radiogroup"
    aria-labelledby={HEADING_ID}
    class="flex flex-wrap gap-x-6 gap-y-2"
  >
    {#each THEME_CHOICES as option (option.value)}
      <label class="flex min-h-6 items-center gap-2 text-ui text-fg">
        <input
          type="radio"
          name={GROUP_NAME}
          value={option.value}
          checked={$themeChoice.choice === option.value}
          onchange={() => pickThemeChoice(option.value)}
        />
        {option.label}
      </label>
    {/each}
  </div>
  {#if $themeChoice.isSaveFailed}
    <p class="text-ui text-bad">{SAVE_FAILED_TEXT}</p>
  {/if}
</SettingsCard>
