<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import {
    DEFAULT_PALETTE,
    ICON_PALETTES,
    type IconPalette,
  } from "../models/icon-palettes";
  import { iconColor, pickIconColor } from "../services/icon-color-service";
  import AppIcon from "./app-icon.svelte";

  interface Props {
    /** Speaks a text through the window's one live region. */
    onannounce: (text: string) => void;
  }

  let { onannounce }: Props = $props();

  // At least 24 CSS px wide (0071/FR-001).
  const PREVIEW_SIZE = 28;
  const HEADING_ID = "icon-color-heading";
  const SUMMARY =
    "The color of the app icon and of buttons, switches, and selections.";
  const INSTALLED_ICON_TEXT =
    "The installed app keeps the teal icon in your launcher, file manager, pinned shortcuts, and installer.";
  const SAVE_FAILED_TEXT =
    "Could not save the icon color. It applies until you close the app.";
  const RESET_TEXT = "App icon color reset to Teal and navy.";
  const NEXT_KEYS = new Set(["ArrowRight", "ArrowDown"]);
  const PREVIOUS_KEYS = new Set(["ArrowLeft", "ArrowUp"]);

  let options: HTMLButtonElement[] = $state([]);

  /** Applies a palette; the first failed save in a row is spoken once. */
  function pick(palette: IconPalette): void {
    const wasSaveFailed = $iconColor.isSaveFailed;
    const outcome = pickIconColor(palette);
    if (outcome === "not-saved" && !wasSaveFailed) onannounce(SAVE_FAILED_TEXT);
  }

  /** Always says the reset (0071/FR-006), and the first failed save in a row too (0071/FR-009). */
  function reset(): void {
    const wasSaveFailed = $iconColor.isSaveFailed;
    const outcome = pickIconColor(DEFAULT_PALETTE);
    const isFirstFailure = outcome === "not-saved" && !wasSaveFailed;
    onannounce(
      isFirstFailure ? `${RESET_TEXT} ${SAVE_FAILED_TEXT}` : RESET_TEXT,
    );
  }

  /** Arrows move focus and the choice together, in table order, wrapping (0071/FR-003). */
  function moveChoice(event: KeyboardEvent, index: number): void {
    const step = NEXT_KEYS.has(event.key)
      ? 1
      : PREVIOUS_KEYS.has(event.key)
        ? -1
        : 0;
    if (step === 0) return;
    event.preventDefault();
    const next = (index + step + ICON_PALETTES.length) % ICON_PALETTES.length;
    pick(ICON_PALETTES[next]);
    options[next]?.focus();
  }
</script>

<SettingsCard title="App icon color" headingId={HEADING_ID} summary={SUMMARY}>
  {#snippet details()}
    <p>
      The window shows the color while the app runs, and so does the Dock on
      macOS. Some desktops show the installed teal icon for the open window.
      Signs that something needs you keep their own color.
    </p>
  {/snippet}
  <p class="text-ui text-fg">{INSTALLED_ICON_TEXT}</p>
  <div
    role="radiogroup"
    aria-labelledby={HEADING_ID}
    class="grid grid-cols-[repeat(auto-fill,minmax(12rem,1fr))] gap-2"
  >
    {#each ICON_PALETTES as palette, index (palette.id)}
      {@const isSelected = palette.id === $iconColor.palette.id}
      <button
        bind:this={options[index]}
        type="button"
        role="radio"
        aria-checked={isSelected}
        aria-posinset={index + 1}
        aria-setsize={ICON_PALETTES.length}
        tabindex={isSelected ? 0 : -1}
        data-palette={palette.id}
        class="flex min-h-10 items-center gap-2 rounded-md border px-2 text-left text-ui text-fg {isSelected
          ? 'border-pri bg-pri/15'
          : 'border-hair bg-card hover:bg-s2'}"
        onclick={() => pick(palette)}
        onkeydown={(event) => moveChoice(event, index)}
      >
        <!-- A filled dot marks the choice, so it is not color alone. -->
        <span
          aria-hidden="true"
          class="flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded-full border border-line"
        >
          {#if isSelected}<span class="h-2 w-2 rounded-full bg-fg"></span>{/if}
        </span>
        <AppIcon {palette} size={PREVIEW_SIZE} />
        <span>{palette.name}</span>
      </button>
    {/each}
  </div>
  {#if $iconColor.isSaveFailed}
    <p class="text-ui text-bad">{SAVE_FAILED_TEXT}</p>
  {/if}
  <div>
    <Button variant="secondary" onclick={reset}>Reset to default</Button>
  </div>
</SettingsCard>
