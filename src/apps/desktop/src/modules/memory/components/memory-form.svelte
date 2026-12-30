<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { EntryContent } from "../models/memory-entry";
  import type { EntryKind } from "../models/memory-item";
  import { KIND_OPTIONS } from "../models/memory-text";
  import { isSameContent } from "../models/typed-entry";
  import type { ActionResult } from "../state/memory-tab-controller";

  interface Props {
    heading: string;
    /** What the fields hold at first. */
    initial: EntryContent;
    /** The content that the office keeps now, shown when it changed meanwhile. */
    current: EntryContent | null;
    saveLabel: string;
    save: (content: EntryContent) => Promise<ActionResult>;
    onsaved: () => void;
    oncancel: () => void;
    /** What the person typed before the form showed again. */
    typed?: EntryContent | null;
    /** The fields hold something else than at first, or no longer (null). */
    ontyped?: (content: EntryContent | null) => void;
  }

  let {
    heading,
    initial,
    current,
    saveLabel,
    save,
    onsaved,
    oncancel,
    typed = null,
    ontyped,
  }: Props = $props();

  const uid = $props.id();
  const headingId = `${uid}-heading`;
  const errorId = `${uid}-error`;

  const first = untrack(() => typed ?? initial);
  let title = $state(first.title);
  let text = $state(first.text);
  let kind = $state<string>(first.kind);
  let source = $state(first.source ?? "");
  let isSaving = $state(false);
  let refusal = $state.raw<Extract<ActionResult, { kind: "refused" }> | null>(
    null,
  );

  const content = $derived<EntryContent>({
    title,
    text,
    kind: kind as EntryKind,
    source: source.trim() === "" ? null : source,
  });
  $effect(() => {
    const changed = isSameContent(content, initial) ? null : content;
    untrack(() => ontyped?.(changed));
  });

  const errorIdOf = (field: string) =>
    refusal?.field === field ? errorId : undefined;

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    isSaving = true;
    const result = await save(content);
    isSaving = false;
    if (result.kind === "done") onsaved();
    else refusal = result;
  }
</script>

<form
  aria-labelledby={headingId}
  class="flex max-w-xl flex-col gap-3"
  onsubmit={submit}
>
  <h3 id={headingId} class="text-[13px] font-semibold text-fg">{heading}</h3>
  <TextField
    label="Title"
    hint="At most 120 characters. Agents find the entry by it."
    errorId={errorIdOf("title")}
    bind:value={title}
  />
  <TextField
    label="Text"
    hint="At most 2,000 characters."
    isMultiline
    errorId={errorIdOf("text")}
    bind:value={text}
  />
  <SelectField
    label="Kind"
    options={KIND_OPTIONS}
    errorId={errorIdOf("kind")}
    bind:value={kind}
  />
  <TextField
    label="Source"
    hint="A file in the project folder or a commit. You can leave it empty."
    isMono
    errorId={errorIdOf("source")}
    bind:value={source}
  />
  {#if refusal !== null}
    <FailureMessage
      id={errorId}
      lead="The entry was not saved."
      message={refusal.message}
      isReportable={false}
    />
    {#if refusal.isOutdated && current !== null}
      <section
        aria-label="The entry now"
        class="flex flex-col gap-1 rounded-md border border-line p-3"
      >
        <h4 class="font-semibold text-fg">The entry now</h4>
        <p class="[overflow-wrap:anywhere] font-medium">{current.title}</p>
        <p class="[overflow-wrap:anywhere] whitespace-pre-wrap">
          {current.text}
        </p>
        <p class="text-mut">
          {current.kind}{current.source === null ? "" : `, ${current.source}`}
        </p>
        <p class="text-mut">Your text is kept. Save again to replace this.</p>
      </section>
    {/if}
  {/if}
  <div class="flex flex-wrap gap-2">
    <Button type="submit" size="compact" disabled={isSaving}>{saveLabel}</Button
    >
    <Button variant="secondary" size="compact" onclick={oncancel}>
      Cancel
    </Button>
  </div>
</form>
