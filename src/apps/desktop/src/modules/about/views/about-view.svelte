<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import {
    openRepositoryLink,
    readAppVersion,
    toCoreRequestError,
  } from "../../../core/api";
  import { AppIcon } from "../../icon-color";
  import { PROJECT_LINKS } from "../models/project-links";
  import {
    updateStateOf,
    updateStateText,
    type UpdateState,
  } from "../models/update-check";
  import { fetchLatestRelease } from "../services/release-service";

  const HEADING_ID = "about-heading";
  const UPDATES_HEADING_ID = "about-updates-heading";
  const LINKS_HEADING_ID = "about-links-heading";
  const PRODUCT_NAME = "office-harness";
  const ABOUT_ICON_SIZE = 56;
  // The README's first sentence, without the product name.
  const TAGLINE = "A self-hosted control room for AI agent CLIs.";
  const UNKNOWN_VERSION = "unknown";
  const MIDDLE_BUTTON = 1;

  // Read once per opening; an empty text fails a check that finds a release.
  const versionReading: Promise<string> = readAppVersion().catch(() => "");
  let version = $state<string | null>(null);
  let updateState = $state<UpdateState>({ kind: "checking" });
  let announcement = $state<string | null>(null);
  let announcementCount = $state(0);
  // The card of the link that failed shows the reason beside that link.
  type LinkCard = "updates" | "links";
  let linkFailure = $state<{ card: LinkCard; message: string } | null>(null);

  const isChecking = $derived(updateState.kind === "checking");

  // Closing the view cancels the request in flight and drops its answer
  // (0042 edge cases).
  const closing = new AbortController();
  $effect(() => () => closing.abort());

  async function checkForUpdates(): Promise<void> {
    updateState = { kind: "checking" };
    const [runningVersion, answer] = await Promise.all([
      versionReading,
      fetchLatestRelease(closing.signal),
    ]);
    if (closing.signal.aborted) return;
    updateState = updateStateOf(runningVersion, answer);
    announcement = updateStateText(updateState);
    announcementCount++;
  }

  function checkAgain(): void {
    if (isChecking) return;
    void checkForUpdates();
  }

  async function openLink(url: string, card: LinkCard): Promise<void> {
    linkFailure = null;
    try {
      await openRepositoryLink(url);
    } catch (rejection) {
      linkFailure = { card, message: toCoreRequestError(rejection).message };
    }
  }

  function openLinkFrom(event: MouseEvent, url: string, card: LinkCard): void {
    // The webview never leaves the app; the system browser opens the page.
    event.preventDefault();
    void openLink(url, card);
  }

  function openLinkFromAuxClick(
    event: MouseEvent,
    url: string,
    card: LinkCard,
  ): void {
    // A middle click would ask the webview for a new window; it opens the
    // page in the system browser instead. Other buttons keep their default.
    if (event.button !== MIDDLE_BUTTON) return;
    openLinkFrom(event, url, card);
  }

  void versionReading.then((text) => {
    version = text === "" ? UNKNOWN_VERSION : text;
  });
  void checkForUpdates();
</script>

{#snippet externalLink(label: string, url: string, card: LinkCard)}
  <a
    href={url}
    onclick={(event) => openLinkFrom(event, url, card)}
    onauxclick={(event) => openLinkFromAuxClick(event, url, card)}
    class="text-ui text-pri underline hover:no-underline">{label}</a
  >
{/snippet}

{#snippet linkFailureIn(card: LinkCard)}
  {#if linkFailure?.card === card}
    <FailureMessage
      lead="The link did not open."
      message={linkFailure.message}
    />
  {/if}
{/snippet}

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <h1
    id={HEADING_ID}
    tabindex="-1"
    class="flex min-h-10 items-center text-ui font-bold text-fg"
  >
    About
  </h1>
  <div
    class="flex items-center gap-4 rounded-[10px] border border-hair bg-card p-4"
  >
    <AppIcon size={ABOUT_ICON_SIZE} />
    <div class="flex min-w-0 flex-col gap-1">
      <p class="text-base font-semibold text-fg">{PRODUCT_NAME}</p>
      <p class="text-ui text-mut">{TAGLINE}</p>
      <p class="text-xs text-mut">
        Version <span data-testid="app-version">{version ?? "…"}</span>
      </p>
    </div>
  </div>
  <SettingsCard
    title="Updates"
    headingId={UPDATES_HEADING_ID}
    summary="Compares this version with the latest release on GitHub. The app sends nothing else."
  >
    <p class="text-ui text-fg" data-testid="update-state">
      {updateStateText(updateState)}
      {#if updateState.kind === "available"}
        {@render externalLink(
          `Open the release page of version ${updateState.version}`,
          updateState.releaseUrl,
          "updates",
        )}
      {/if}
    </p>
    <div>
      <Button variant="secondary" onclick={checkAgain} disabled={isChecking}>
        Check for updates
      </Button>
    </div>
    {@render linkFailureIn("updates")}
  </SettingsCard>
  <SettingsCard
    title="Links"
    headingId={LINKS_HEADING_ID}
    summary="Each link opens in your browser."
  >
    <ul class="flex flex-wrap gap-x-4 gap-y-2">
      {#each PROJECT_LINKS as link (link.url)}
        <li>{@render externalLink(link.label, link.url, "links")}</li>
      {/each}
    </ul>
    {@render linkFailureIn("links")}
  </SettingsCard>
  <Announcer {announcement} count={announcementCount} />
</section>
