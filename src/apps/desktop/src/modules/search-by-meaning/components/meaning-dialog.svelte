<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Picks the model that the agents search by meaning with (0120/FR-008 to
  FR-010). -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { ConfirmDialog } from "../../agent";
  import {
    isSamePick,
    programOf,
    type MeaningOverview,
    type ModelProgram,
    type PickedModel,
  } from "../models/meaning";
  import {
    NO_PROGRAM_TEXT,
    privateNetworkTexts,
    THIS_COMPUTER_TEXTS,
  } from "../models/meaning-text";
  import type {
    ChangeResult,
    MeaningController,
    MeaningResult,
  } from "../state/meaning-controller";
  import ProgramModels from "./program-models.svelte";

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
  type RunningRequest = keyof typeof RUNNING_TEXTS;
  type RequestName = keyof typeof FAILURE_LEADS;
  type Refusal = Extract<MeaningResult<never>, { kind: "refused" }> & {
    request: RequestName;
  };

  const uid = $props.id();
  const errorId = `${uid}-error`;
  const warningId = `${uid}-warning`;

  const first = untrack(() => current);
  let running = $state<RunningRequest | null>(null);
  const isBusy = $derived(running !== null);
  /** The office takes up a new setting. It cannot be called back, so nothing
   * closes the dialog until the answer is here. */
  const isChanging = $derived(
    running === "switchOn" || running === "switchOff",
  );
  /** The programs of this computer; null while the office looks for them. */
  let found = $state.raw<ModelProgram[] | null>(null);
  /** The programs at the address that the person entered. */
  let entered = $state.raw<ModelProgram[]>([]);
  let address = $state("");
  let picked = $state.raw<PickedModel | null>(
    first.address === null || first.model === null
      ? null
      : { address: first.address, model: first.model },
  );
  let refusal = $state.raw<Refusal | null>(null);
  const failureLead = $derived(
    refusal === null ? "" : FAILURE_LEADS[refusal.request],
  );
  let isAsking = $state(false);

  const enteredElsewhere = $derived(
    entered.filter(
      (program) => !found?.some((other) => other.address === program.address),
    ),
  );
  const programs = $derived([...(found ?? []), ...enteredElsewhere]);
  const program = $derived(programOf(programs, picked));
  const farAddress = $derived(
    [program, ...enteredElsewhere].find(
      (shown) => shown?.reach === "private_network",
    )?.address ?? null,
  );
  /** The refusal is about the address in the field, not about a found program. */
  const isFieldRefused = $derived(
    refusal?.field === "address" &&
      (refusal.request === "address" ||
        enteredElsewhere.some(({ address }) => address === picked?.address)),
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

  async function lookAgain(): Promise<void> {
    found = null;
    const result = await controller.findPrograms();
    // The refusal of another request may have come while this one ran.
    const isRefusalOfLook = refusal === null || refusal.request === "look";
    if (result.kind === "refused" || isRefusalOfLook) show(result, "look");
    found = result.kind === "done" ? result.answer : [];
  }
  onMount(async () => {
    await lookAgain();
    // An address that is none of the two default ones is offered again.
    const isFound = found?.some((shown) => shown.address === first.address);
    if (address === "" && isFound !== true) address = first.address ?? "";
  });

  async function showModels(): Promise<void> {
    const asked = address.trim();
    running = "address";
    entered = [];
    const result = await controller.programsAt(asked);
    running = null;
    if (address.trim() === asked) entered = show(result, "address") ?? [];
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
    const kept =
      result.kind === "unanswered"
        ? show<MeaningOverview>(UNANSWERED_REFUSAL, "unanswered")
        : show(result, name);
    if (kept !== null) onclose();
    return kept;
  }

  async function switchOn(): Promise<void> {
    if (picked === null || program === null) return;
    const { address: chosenAddress } = picked;
    isAsking = false;
    const kept = await change(
      controller.switchOn(picked, program.reach),
      "switchOn",
    );
    if (kept === null && refusal !== null) correctReach(refusal, chosenAddress);
  }

  const switchOff = () => change(controller.switchOff(), "switchOff");

  function askOrSwitchOn(): void {
    if (program?.reach === "private_network") isAsking = true;
    else void switchOn();
  }

  function pick(next: PickedModel): void {
    picked = next;
    refusal = null;
  }
</script>

<Dialog title="Search by meaning" onclose={isChanging ? undefined : onclose}>
  <p class="text-ui text-fg">
    A model program that you run turns the entries and the searches of your
    agents into numbers, so that an agent also finds an entry that says it in
    other words.
  </p>
  {#if found === null}
    <p role="status" class="text-ui text-mut">Looking for model programs</p>
  {:else}
    {#if found.length === 0}
      <p class="text-ui text-fg">{NO_PROGRAM_TEXT}</p>
    {/if}
    {#each found as shown (shown.address)}
      <ProgramModels
        program={shown}
        {picked}
        groupName="{uid}-model"
        onpick={pick}
      />
    {/each}
    <div>
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void lookAgain()}
      >
        Look again
      </Button>
    </div>
  {/if}

  <form
    class="flex flex-col gap-2 border-t border-hair pt-3"
    onsubmit={(event) => {
      event.preventDefault();
      if (address.trim() !== "" && !isBusy) void showModels();
    }}
  >
    <TextField
      label="Another address"
      hint="On this computer or in your private network, such as http://192.168.1.20:11434."
      errorId={isFieldRefused ? errorId : undefined}
      describedby={farAddress === null ? undefined : warningId}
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
    {#if farAddress !== null}
      <div
        id={warningId}
        class="flex flex-col gap-1 rounded-md border border-line p-3 text-ui [overflow-wrap:anywhere] text-fg"
      >
        {#each privateNetworkTexts(farAddress) as text (text)}
          <p>{text}</p>
        {/each}
      </div>
    {/if}
    {#each enteredElsewhere as shown (shown.address)}
      <ProgramModels
        program={shown}
        {picked}
        groupName="{uid}-model"
        onpick={pick}
      />
    {/each}
  </form>

  {#if program?.reach === "this_computer"}
    <div class="flex flex-col gap-1 text-ui text-fg">
      {#each THIS_COMPUTER_TEXTS as text (text)}
        <p>{text}</p>
      {/each}
    </div>
  {/if}
  {#if refusal !== null}
    <FailureMessage
      id={errorId}
      lead={failureLead}
      message={refusal.message}
      isReportable={refusal.field === null}
    />
  {/if}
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
        disabled={isBusy}
        onclick={() => void switchOff()}
      >
        Switch off
      </Button>
    {/if}
    <Button variant="secondary" disabled={isChanging} onclick={onclose}>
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
