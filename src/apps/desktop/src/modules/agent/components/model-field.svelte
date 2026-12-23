<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import * as Command from "$shared/ui/command";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import * as Popover from "$shared/ui/popover";
  import { getContext, tick } from "svelte";
  import {
    modelNotes,
    modelText,
    PROGRAM_DEFAULT,
    type ModelSettings,
  } from "../models/model-field-texts";
  import { modelGroupsOf, nameProblem } from "../models/model-names";
  import { readModelChoice } from "../models/model-options";
  import { MODEL_SOURCE, type ModelSource } from "../models/model-source";
  import FieldNotes from "./field-notes.svelte";

  interface Props {
    label: string;
    settings: ModelSettings;
    /** Gets the picked model, or null for the program default. */
    onpick: (model: string | null) => void;
  }

  let { label, settings, onpick }: Props = $props();

  const CHECK_ICON_PATH = "M4 10.5l4 4 8-9";
  const CHEVRON_ICON_PATH = "M6 8l4 4 4-4";
  // Item values are names in their own spaces, so a model named like an
  // action stays a distinct option.
  const DEFAULT_ITEM = "default";
  const TYPED_ITEM = "typed";
  // The server runs on the computer of the window (0031/A8).
  const isWindows = navigator.userAgent.includes("Windows");
  const source = getContext<ModelSource | undefined>(MODEL_SOURCE);
  const id = $props.id();
  const notesId = `${id}-notes`;
  let isOpen = $state(false);
  let trigger = $state<HTMLButtonElement | null>(null);
  let search = $state("");

  const choice = $derived(
    readModelChoice(settings.program, settings.argumentsText),
  );
  const chosenName = $derived(choice?.model?.value ?? null);
  const groups = $derived(
    isOpen
      ? modelGroupsOf(settings.program, source?.usedCommands() ?? [], isWindows)
      : [],
  );
  const typedName = $derived(search.trim());
  const shownGroups = $derived(
    groups
      .map(({ heading, names }) => ({
        heading,
        names: names.filter((name) =>
          name.toLowerCase().includes(typedName.toLowerCase()),
        ),
      }))
      .filter(({ names }) => names.length > 0),
  );
  const isOffered = $derived(
    groups.some(({ names }) => names.includes(typedName)),
  );
  const typedProblem = $derived(nameProblem(typedName, isWindows));
  // A modal dialog makes the rest of the window inert, so the list opens
  // inside the dialog that holds the field, but outside its form: Enter in
  // the search box must not send the form.
  const listParent = $derived(trigger?.closest("dialog") ?? "body");

  // Escape and a click outside close the list too; each opening starts with
  // an empty search.
  $effect(() => {
    if (!isOpen) search = "";
  });

  async function choose(model: string | null): Promise<void> {
    onpick(model);
    isOpen = false;
    await tick();
    trigger?.focus();
  }
</script>

{#snippet icon(path: string, iconClass: string)}
  <svg
    aria-hidden="true"
    viewBox="0 0 20 20"
    class={`h-4 w-4 shrink-0 fill-none stroke-current stroke-[1.6] ${iconClass}`}
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path d={path} />
  </svg>
{/snippet}

{#snippet option(value: string, text: string, model: string | null)}
  {@const isChosen =
    model === null ? choice?.model === null : model === chosenName}
  <Command.Item {value} onSelect={() => choose(model)}>
    <span class="min-w-0 flex-1 truncate">{text}</span>
    {@render icon(CHECK_ICON_PATH, isChosen ? "opacity-100" : "opacity-0")}
  </Command.Item>
{/snippet}

<div class="flex flex-col gap-1">
  <label for={id} class="text-ui font-semibold text-fg">{label}</label>
  <Popover.Root bind:open={isOpen}>
    <Popover.Trigger
      {id}
      bind:ref={trigger}
      role="combobox"
      aria-expanded={isOpen}
      aria-describedby={notesId}
      disabled={choice === null}
      class={`${FIELD_CLASS} flex items-center justify-between gap-2 text-left disabled:cursor-not-allowed disabled:opacity-50`}
    >
      <span class="min-w-0 truncate">{modelText(choice)}</span>
      {@render icon(CHEVRON_ICON_PATH, "text-mut")}
    </Popover.Trigger>
    <Popover.Content
      aria-label="Choose a model"
      align="start"
      portalProps={{ to: listParent }}
      class="w-(--bits-popover-anchor-width) min-w-60 p-0"
    >
      <Command.Root label="Search models" shouldFilter={false}>
        <Command.Input
          aria-label="Search models"
          placeholder="Search or type a name"
          bind:value={search}
        />
        <!-- A long list scrolls, so the keyboard must reach it too. -->
        <Command.List aria-label="Models" tabindex={0}>
          {#if typedName === ""}
            <Command.Group>
              {@render option(DEFAULT_ITEM, PROGRAM_DEFAULT, null)}
            </Command.Group>
          {/if}
          {#each shownGroups as { heading, names } (heading)}
            <Command.Group {heading}>
              {#each names as name (name)}
                {@render option(`model:${name}`, name, name)}
              {/each}
            </Command.Group>
          {/each}
          {#if typedName !== "" && !isOffered && typedProblem === null}
            <Command.Group>
              {@render option(TYPED_ITEM, `Use "${typedName}"`, typedName)}
            </Command.Group>
          {/if}
        </Command.List>
        <div role="status" class="px-3 pt-1 text-xs text-mut">
          {#if typedName !== "" && typedProblem !== null}
            <p class="pb-2 text-fg">{typedProblem}</p>
          {:else if groups.length === 0}
            <p class="pb-2">
              No model list of {settings.program} is known. Type a name.
            </p>
          {:else if shownGroups.length === 0}
            <p class="pb-2">No model matches.</p>
          {/if}
        </div>
      </Command.Root>
    </Popover.Content>
  </Popover.Root>
  <FieldNotes id={notesId} notes={modelNotes(settings)} />
</div>
