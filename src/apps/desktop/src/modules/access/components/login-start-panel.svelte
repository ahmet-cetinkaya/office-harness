<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";

  interface Props {
    client: CoreClient;
  }

  let { client }: Props = $props();

  // `null` while the core has not answered yet.
  let isRegistered = $state<boolean | null>(null);
  let isRegistering = $state(false);
  let failure = $state<string | null>(null);
  let statusFailure = $state<string | null>(null);
  let isDismissed = $state(false);
  // True once this window registered the server: the banner then confirms it
  // and offers only Close. A server registered before the window opened gets
  // no banner, as there is nothing to do.
  let isRegisteredHere = $state(false);
  const isShown = $derived(
    !isDismissed &&
      (isRegisteredHere || isRegistered === false || statusFailure !== null),
  );

  const statusText = $derived(
    isRegistered === null
      ? statusFailure === null
        ? "Checking whether the server starts at login."
        : "It is not known whether the server starts at login."
      : isRegistered
        ? "The server starts when you log in."
        : "The server does not start when you log in.",
  );

  async function refreshStatus(): Promise<void> {
    try {
      isRegistered = await client.loginStartStatus();
    } catch (rejection) {
      statusFailure = toCoreRequestError(rejection).message;
    }
  }

  async function register(): Promise<void> {
    isRegistering = true;
    failure = null;
    try {
      await client.registerLoginStart();
      isRegistered = true;
      isRegisteredHere = true;
    } catch (rejection) {
      failure = toCoreRequestError(rejection).message;
    } finally {
      isRegistering = false;
    }
  }

  onMount(() => void refreshStatus());
</script>

<!-- A banner at the top of the middle card, in the main region, so that it
  covers no control; "Not now" hides it until the next start. -->
{#if isShown}
  <section
    aria-labelledby="login-start-heading"
    class="flex flex-col items-start gap-2 border-b border-hair bg-s1 px-3 py-2.5"
  >
    <h2 id="login-start-heading" class="text-[12.5px] font-semibold text-fg">
      Server at login
    </h2>
    <p class="text-xs text-mut">
      Agents run only while the office server runs. Registering the server keeps
      it running without this app, from your next login on.
    </p>
    <p aria-live="polite" class="text-xs text-mut">{statusText}</p>
    {#if statusFailure !== null && isRegistered === null}
      <FailureMessage
        lead="The login start status could not be read."
        message={statusFailure}
      />
    {/if}
    {#if failure !== null}
      <FailureMessage lead="The server was not registered." message={failure} />
    {/if}
    <div class="flex gap-2">
      {#if isRegisteredHere}
        <Button
          size="compact"
          variant="secondary"
          onclick={() => (isDismissed = true)}
        >
          Close
        </Button>
      {:else}
        <Button
          size="compact"
          onclick={() => void register()}
          disabled={isRegistering}
        >
          {isRegistering
            ? "Registering the server"
            : "Start the server at login"}
        </Button>
        <Button
          size="compact"
          variant="secondary"
          onclick={() => (isDismissed = true)}
        >
          Not now
        </Button>
      {/if}
    </div>
  </section>
{/if}
