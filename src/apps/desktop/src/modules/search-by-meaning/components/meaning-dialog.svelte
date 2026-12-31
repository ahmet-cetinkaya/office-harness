<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Picks the model that the agents search by meaning with (0120/FR-008 to
  FR-010). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import ReadMore from "$shared/ui/read-more.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { ConfirmDialog } from "../../agent";
  import {
    isSamePick,
    onlyModelOf,
    placeOf,
    programOf,
    type MeaningOverview,
    type ModelPlace,
    type ModelProgram,
    type PickedModel,
  } from "../models/meaning";
  import {
    GAIN_TEXT,
    HOW_IT_WORKS_TEXT,
    modelGoneText,
    NO_PROGRAM_TEXT,
    OTHER_PROGRAMS_TEXT,
    privateNetworkTexts,
    PROGRAM_STEPS,
    textsNotice,
    unreachableText,
  } from "../models/meaning-text";
  import type {
    ChangeResult,
    MeaningController,
    MeaningResult,
  } from "../state/meaning-controller";
  import ChoiceRow from "./choice-row.svelte";
  import ModelList from "./model-list.svelte";

  interface Props {
    controller: MeaningController;
    current: MeaningOverview;
    onclose: () => void;
  }

  let { controller, current, onclose }: Props = $props();

  /** The fixed name of the failure of each request (0072/FR-005). */
  const FAILURE_LEADS = {
    look: "The office could not look for model programs.",
    address: "The address shows no models.",
    switchOn: "The setting was not changed.",
    switchOff: "Search by meaning was not switched off.",
    unanswered: "The office did not answer in time.",
  };
  const UNANSWERED_REFUSAL = {
    kind: "refused",
    field: null,
    message: "The setting can still change. The card shows what is set.",
    reach: null,
  } as const;
  /** What the person waits for; the look has its own text. */
  const RUNNING_TEXTS = {
    address: "The office asks the model program.",
    switchOn:
      "The office asks the model program. This can take up to about half a minute.",
    switchOff: "The office switches the search by meaning off.",
  };
  const PLACES: { value: ModelPlace; label: string }[] = [
    { value: "here", label: "This computer" },
    { value: "elsewhere", label: "Another computer" },
  ];
  type RunningRequest = keyof typeof RUNNING_TEXTS;
  type RequestName = keyof typeof FAILURE_LEADS;
  type Refusal = Extract<MeaningResult<never>, { kind: "refused" }> & {
    request: RequestName;
  };

  const uid = $props.id();
  const errorId = `${uid}-error`;
  const noticeId = `${uid}-notice`;
  const placeQuestionId = `${uid}-place`;
  const modelQuestionId = `${uid}-model`;

  const first = untrack(() => current);
  let running = $state<RunningRequest | null>(null);
  const isBusy = $derived(running !== null);
  const isChanging = $derived(
    running === "switchOn" || running === "switchOff",
  );
  let isCancelling = $state(false);
  /** What Cancel, Close, and Escape do; undefined while nothing closes the
   * dialog, because the answer of the office is on its way. */
  const close = $derived.by(() => {
    if (running === "switchOff" || isCancelling) return undefined;
    return running === "switchOn" ? cancelSwitchOn : onclose;
  });
  /** The model that the setting holds, also while it is off. */
  const saved: PickedModel | null =
    first.address === null || first.model === null
      ? null
      : { address: first.address, model: first.model };
  const savedPlace = saved === null ? "here" : placeOf(saved.address);
  let place = $state<ModelPlace>(savedPlace);
  let placeGroup = $state<HTMLElement | null>(null);
  /** The place that is chosen when the dialog opens. */
  const firstFocus = $derived(
    placeGroup?.querySelector<HTMLElement>("input:checked") ?? null,
  );
  /** The programs of this computer; null while the office looks for them. */
  let found = $state.raw<ModelProgram[] | null>(null);
  /** The programs at the address that the person entered. */
  let entered = $state.raw<ModelProgram[]>([]);
  let address = $state(savedPlace === "here" ? "" : (saved?.address ?? ""));
  let lastPick = $state.raw<PickedModel | null>(saved);
  let refusal = $state.raw<Refusal | null>(null);
  const failureLead = $derived(
    refusal === null ? "" : FAILURE_LEADS[refusal.request],
  );
  let isAsking = $state(false);

  /** The programs of the place that shows. */
  const programs = $derived(place === "here" ? (found ?? []) : entered);
  /** A model of the other place does not count. A single model needs no pick,
   * unless it would take the place of the saved one. */
  const picked = $derived.by(() => {
    if (programOf(programs, lastPick) !== null) return lastPick;
    return saved === null ? onlyModelOf(programs) : null;
  });
  const program = $derived(programOf(programs, picked));
  const notice = $derived.by(() => {
    const receiver =
      program ?? programs.find(({ models }) => models.length > 0);
    return receiver === undefined ? null : textsNotice(receiver);
  });
  /** Why the saved model is not among the models that show, or null. */
  const savedGap = $derived.by(() => {
    if (saved === null || programOf(programs, saved) !== null) return null;
    if (programs.some((shown) => shown.address === saved.address))
      return modelGoneText(saved.model);
    const isMissingHere =
      place === "here" && savedPlace === "here" && found !== null;
    return isMissingHere ? unreachableText(saved.address) : null;
  });
  /** The refusal is about the address in the field, not about a found program. */
  const isFieldRefused = $derived(
    place === "elsewhere" && refusal?.field === "address",
  );
  const isPickedNow = $derived(
    current.enabled &&
      current.address !== null &&
      current.model !== null &&
      current.state !== "unavailable" &&
      isSamePick(picked, { address: current.address, model: current.model }),
  );

  function show<Answer>(
    result: MeaningResult<Answer>,
    request: RequestName,
  ): Answer | null {
    refusal = result.kind === "refused" ? { ...result, request } : null;
    return result.kind === "done" ? result.answer : null;
  }

  async function look(): Promise<void> {
    found = null;
    const result = await controller.findPrograms();
    // The refusal of another request may have come while this one ran.
    const isRefusalOfLook = refusal === null || refusal.request === "look";
    if (result.kind === "refused" || isRefusalOfLook) show(result, "look");
    found = result.kind === "done" ? result.answer : [];
  }
  /** The button stays enabled while the office looks, so it keeps the focus. */
  function lookAgain(): void {
    if (found !== null) void look();
  }
  onMount(() => {
    void look();
    if (savedPlace === "elsewhere") void showModels();
  });

  async function showModels(): Promise<void> {
    const asked = address.trim();
    running = "address";
    entered = [];
    const result = await controller.programsAt(asked);
    // The person can have pressed "Switch off" while this request ran.
    const isStillAsking = running === "address";
    if (isStillAsking) running = null;
    if (address.trim() !== asked) return;
    if (isStillAsking && place === "elsewhere") show(result, "address");
    entered = result.kind === "done" ? result.answer : [];
  }

  /** The office says that the address leads somewhere else than shown. */
  function correctReach({ reach }: Refusal, refusedAddress: string): void {
    if (reach === null) return;
    const corrected = (known: ModelProgram) =>
      known.address === refusedAddress ? { ...known, reach } : known;
    found = found?.map(corrected) ?? null;
    entered = entered.map(corrected);
  }

  /** Holds the dialog open until the office has answered. */
  async function change(
    request: Promise<ChangeResult>,
    name: "switchOn" | "switchOff",
  ): Promise<MeaningOverview | null> {
    running = name;
    const result = await request;
    running = null;
    const isGivenUp = isCancelling && result.kind === "refused";
    isCancelling = false;
    if (isGivenUp) {
      onclose();
      return null;
    }
    const kept =
      result.kind === "unanswered"
        ? show<MeaningOverview>(UNANSWERED_REFUSAL, "unanswered")
        : show(result, name);
    if (kept !== null) onclose();
    return kept;
  }

  async function switchOn(): Promise<void> {
    if (picked === null || program === null) return;
    // The pick stays when another answer changes the list.
    lastPick = picked;
    const { address: chosenAddress } = picked;
    const chosenPlace = place;
    isAsking = false;
    const kept = await change(
      controller.switchOn(picked, program.reach),
      "switchOn",
    );
    if (kept !== null) return;
    // The person can have gone to the other place while the request ran.
    place = chosenPlace;
    if (refusal !== null) correctReach(refusal, chosenAddress);
  }

  /** The answer to the switch on closes the dialog. It comes at once, or as
   * late as without the cancel when the office does not know this request. */
  function cancelSwitchOn(): void {
    isCancelling = true;
    void controller.cancelSwitchOn();
  }

  const switchOff = () => change(controller.switchOff(), "switchOff");

  function askOrSwitchOn(): void {
    if (program?.reach === "private_network") isAsking = true;
    else void switchOn();
  }

  function pick(next: PickedModel): void {
    lastPick = next;
    refusal = null;
  }

  function goTo(next: ModelPlace): void {
    place = next;
    refusal = null;
  }
</script>

{#snippet refusalText()}
  {#if refusal !== null}
    <FailureMessage
      id={errorId}
      lead={failureLead}
      message={refusal.message}
      isReportable={refusal.field === null}
    />
  {/if}
{/snippet}

{#snippet modelQuestion()}
  <h3 id={modelQuestionId} class="font-semibold">Which model?</h3>
{/snippet}

{#snippet modelsHere()}
  <div class="flex items-center justify-between gap-3">
    {@render modelQuestion()}
    <Button
      variant="secondary"
      size="compact"
      disabled={isBusy}
      onclick={lookAgain}
    >
      Look again
    </Button>
  </div>
  {#if found === null}
    <p role="status" class="text-mut">Looking for model programs</p>
  {:else if found.length === 0}
    <p>{NO_PROGRAM_TEXT}</p>
    <ol class="flex list-decimal flex-col gap-1 pl-5">
      {#each PROGRAM_STEPS as step (step)}
        <li>{step}</li>
      {/each}
    </ol>
    <p class="text-xs text-mut">{OTHER_PROGRAMS_TEXT}</p>
  {/if}
{/snippet}

{#snippet addressForm()}
  <form
    class="mt-1 flex flex-col gap-2"
    onsubmit={(event) => {
      event.preventDefault();
      if (address.trim() !== "" && !isBusy) void showModels();
    }}
  >
    <TextField
      label="Address of its model program"
      hint="In your private network, such as http://192.168.1.20:11434."
      errorId={isFieldRefused ? errorId : undefined}
      describedby={notice === null ? undefined : noticeId}
      isMono
      bind:value={address}
      oninput={() => {
        entered = [];
        refusal = null;
      }}
    >
      {#snippet trailing()}
        <Button
          type="submit"
          variant="secondary"
          disabled={isBusy || address.trim() === ""}
        >
          Show models
        </Button>
      {/snippet}
    </TextField>
    {#if isFieldRefused}{@render refusalText()}{/if}
  </form>
{/snippet}

<Dialog title="Search by meaning" initialFocus={firstFocus} onclose={close}>
  <div class="flex flex-col gap-1 text-ui text-fg">
    <p>{GAIN_TEXT}</p>
    <ReadMore about="search by meaning"><p>{HOW_IT_WORKS_TEXT}</p></ReadMore>
  </div>

  <section class="flex flex-col gap-2 text-ui text-fg">
    <h3 id={placeQuestionId} class="font-semibold">
      Where does the model run?
    </h3>
    <div
      bind:this={placeGroup}
      role="radiogroup"
      aria-labelledby={placeQuestionId}
      class="grid grid-cols-[repeat(auto-fit,minmax(10.5rem,1fr))] gap-2"
    >
      {#each PLACES as { value, label } (value)}
        <ChoiceRow
          groupName={placeQuestionId}
          checked={place === value}
          onpick={() => goTo(value)}
        >
          {label}
        </ChoiceRow>
      {/each}
    </div>
    {#if place === "elsewhere"}{@render addressForm()}{/if}
  </section>

  {#if place === "here" || entered.length > 0}
    <section class="flex min-w-0 flex-col gap-2 text-ui text-fg">
      {#if place === "here"}
        {@render modelsHere()}
      {:else}
        {@render modelQuestion()}
      {/if}
      {#if savedGap !== null}<p>{savedGap}</p>{/if}
      <ModelList
        {programs}
        {picked}
        labelledby={modelQuestionId}
        onpick={pick}
      />
    </section>
  {/if}

  {#if notice !== null}
    <section
      class="flex flex-col gap-1 rounded-md border border-line p-3 text-ui [overflow-wrap:anywhere] text-fg"
    >
      <h3 class="font-semibold">What happens with your texts</h3>
      <p id={noticeId}>{notice.short}</p>
      <ReadMore about="your texts">
        {#each notice.details as detail (detail)}
          <p>{detail}</p>
        {/each}
      </ReadMore>
    </section>
  {/if}

  {#if !isFieldRefused}{@render refusalText()}{/if}
  <p role="status" class="text-ui text-mut">
    {running === null ? "" : RUNNING_TEXTS[running]}
  </p>
  <DialogFooter>
    <Button
      disabled={program === null || isPickedNow || isBusy}
      onclick={askOrSwitchOn}
    >
      {current.enabled ? "Save" : "Switch on"}
    </Button>
    {#if current.enabled}
      <Button
        variant="secondary"
        disabled={isChanging}
        onclick={() => void switchOff()}
      >
        Switch off
      </Button>
    {/if}
    <Button variant="secondary" disabled={close === undefined} onclick={close}>
      Cancel
    </Button>
  </DialogFooter>
</Dialog>

{#if isAsking && program !== null}
  <ConfirmDialog
    text={{
      title: "Send the texts to another computer?",
      body: privateNetworkTexts(program.address).join(" "),
      confirmLabel: current.enabled ? "Save" : "Switch on",
      isDestructive: false,
    }}
    onconfirm={() => void switchOn()}
    oncancel={() => (isAsking = false)}
  />
{/if}
