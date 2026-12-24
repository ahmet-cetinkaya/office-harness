<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    BRIEFING_LOADING_TEXT,
    BRIEFING_UNREADABLE_LEAD,
    briefingSectionText,
  } from "../models/briefing";
  import type { BriefingRead } from "../state/office-controller";

  interface Props {
    briefing: BriefingRead;
    onretry: () => void;
  }

  let { briefing, onretry }: Props = $props();

  const COPIED_TEXT = "Copied";
  const NOT_COPIED_TEXT = "Not copied. Select the text to copy it.";
  const TEXT_CLASS =
    "max-h-96 overflow-auto rounded-md border border-hair bg-s1 p-3 font-mono text-ui break-words whitespace-pre-wrap text-fg";

  const shown = $derived(
    briefing.view === null ? null : briefingSectionText(briefing.view),
  );
  let copyResult = $state("");

  async function copy(text: string): Promise<void> {
    try {
      await writeText(text);
      copyResult = COPIED_TEXT;
    } catch {
      copyResult = NOT_COPIED_TEXT;
    }
  }
</script>

<section aria-labelledby="briefing-heading" class="flex flex-col gap-2">
  <h3 id="briefing-heading" class="text-[13px] font-semibold text-fg">
    Briefing
  </h3>
  {#if briefing.phase === "loading"}
    <p role="status" class="text-ui text-mut">{BRIEFING_LOADING_TEXT}</p>
  {:else if briefing.phase === "failed"}
    <FailureMessage
      lead={BRIEFING_UNREADABLE_LEAD}
      message={briefing.failure ?? ""}
    />
    <div>
      <Button size="compact" variant="secondary" onclick={onretry}>Retry</Button
      >
    </div>
  {:else if shown !== null}
    {#if shown.statement !== null}
      <p class="text-ui font-semibold text-fg">{shown.statement}</p>
    {/if}
    {#if shown.givenLine !== null}
      <p class="text-ui text-fg">{shown.givenLine}</p>
    {/if}
    {#if shown.changedLine !== null}
      <p class="text-ui font-semibold text-fg">{shown.changedLine}</p>
    {/if}
    {#if shown.shortenedLine !== null}
      <p class="text-ui text-fg">{shown.shortenedLine}</p>
    {/if}
    {#if shown.reasonLine !== null}
      <p class="text-ui text-fg">{shown.reasonLine}</p>
    {/if}
    {#if shown.text !== null}
      <div
        role="textbox"
        aria-label="Briefing text"
        aria-readonly="true"
        aria-multiline="true"
        tabindex="0"
        class={TEXT_CLASS}
      >
        {shown.text}
      </div>
      <div class="flex flex-wrap items-center gap-3">
        <Button
          size="compact"
          variant="secondary"
          onclick={() => void copy(shown.text ?? "")}
        >
          Copy briefing
        </Button>
        <p role="status" class="text-xs text-mut">{copyResult}</p>
      </div>
    {/if}
    {#if shown.note !== null}
      <h4 class="text-ui font-semibold text-fg">{shown.note.line}</h4>
      <div
        role="textbox"
        aria-label="Last change note"
        aria-readonly="true"
        aria-multiline="true"
        tabindex="0"
        class={TEXT_CLASS}
      >
        {shown.note.text}
      </div>
      <div>
        <Button
          size="compact"
          variant="secondary"
          onclick={() => void copy(shown.note?.text ?? "")}
        >
          Copy change note
        </Button>
      </div>
    {/if}
    {#if shown.currentText !== null}
      <p class="text-ui font-semibold text-fg">The briefing it gets next</p>
      <div
        role="textbox"
        aria-label="Briefing the agent gets next"
        aria-readonly="true"
        aria-multiline="true"
        tabindex="0"
        class={TEXT_CLASS}
      >
        {shown.currentText}
      </div>
    {/if}
  {/if}
</section>
