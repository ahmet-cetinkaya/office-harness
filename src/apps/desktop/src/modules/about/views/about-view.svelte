<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import {
    openRepositoryLink,
    readAppVersion,
    toCoreRequestError,
  } from "../../../core/api";
  import { AppIcon } from "../../icon-color";
  import { PROJECT_LINKS, RELEASE_ICON_PATH } from "../models/project-links";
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
  // Larger than the navigation icon, so the header leads the view (0087/FR-001).
  const ABOUT_ICON_SIZE = 96;
  // The README's first sentence, without the product name.
  const TAGLINE = "A self-hosted control room for AI agent CLIs.";
  const UNKNOWN_VERSION = "unknown";
  const MIDDLE_BUTTON = 1;
  // A circling arrow, on the grid of the link icons.
  const REFRESH_ICON_PATH = "M16.5 10a6.5 6.5 0 1 1-1.9-4.6M16.5 3v3.5H13";
  // A link that opens a page looks like the shared button but stays a link
  // (0087/A1), so it takes the button's shape and colors here.
  const LINK_BUTTON_CLASS =
    "inline-flex min-h-[30px] items-center gap-2 rounded-md border px-3 text-ui font-medium";
  const LINK_LOOKS = {
    primary: "border-pri bg-pri text-pri-ink hover:bg-pri/85",
    secondary: "border-line bg-card text-fg hover:bg-s2",
  };
  type LinkLook = keyof typeof LINK_LOOKS;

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

{#snippet icon(path: string, className = "")}
  <svg
    aria-hidden="true"
    viewBox="0 0 20 20"
    class="h-4 w-4 shrink-0 fill-none stroke-current stroke-[1.6] {className}"
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path d={path} />
  </svg>
{/snippet}

{#snippet externalLink(
  label: string,
  url: string,
  card: LinkCard,
  iconPath: string,
  look: LinkLook,
)}
  <a
    href={url}
    onclick={(event) => openLinkFrom(event, url, card)}
    onauxclick={(event) => openLinkFromAuxClick(event, url, card)}
    class="{LINK_BUTTON_CLASS} {LINK_LOOKS[look]}"
  >
    {@render icon(iconPath)}
    <span class="min-w-0">{label}</span>
  </a>
{/snippet}

{#snippet linkFailureIn(card: LinkCard)}
  {#if linkFailure?.card === card}
    <FailureMessage
      lead="The link did not open."
      message={linkFailure.message}
    />
  {/if}
{/snippet}

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  <ViewHeader headingId={HEADING_ID} title="About" />
  <div class="mx-auto flex w-full max-w-2xl flex-col gap-6 px-3 py-6">
    <header class="flex flex-col items-center gap-3 text-center">
      <AppIcon size={ABOUT_ICON_SIZE} />
      <div class="flex flex-col items-center gap-1">
        <p class="text-2xl font-bold text-fg">{PRODUCT_NAME}</p>
        <p class="text-ui text-mut">{TAGLINE}</p>
      </div>
      <p
        class="max-w-full rounded-full border border-hair bg-s1 px-3 py-0.5 text-xs break-all text-mut"
      >
        Version <span data-testid="app-version">{version ?? "…"}</span>
      </p>
    </header>
    <SettingsCard
      title="Updates"
      headingId={UPDATES_HEADING_ID}
      summary="Compares this version with the latest release on GitHub. The app sends nothing else."
    >
      <div class="flex flex-col gap-3" data-testid="update-state">
        <p class="text-ui text-fg">{updateStateText(updateState)}</p>
        <div class="flex flex-wrap gap-2">
          {#if updateState.kind === "available"}
            {@render externalLink(
              `Open the release page of version ${updateState.version}`,
              updateState.releaseUrl,
              "updates",
              RELEASE_ICON_PATH,
              "primary",
            )}
          {/if}
          <Button
            variant="secondary"
            onclick={checkAgain}
            disabled={isChecking}
          >
            <span class="inline-flex items-center gap-2">
              {@render icon(
                REFRESH_ICON_PATH,
                isChecking ? "motion-safe:animate-spin" : "",
              )}
              Check for updates
            </span>
          </Button>
        </div>
      </div>
      {@render linkFailureIn("updates")}
    </SettingsCard>
    <SettingsCard
      title="Links"
      headingId={LINKS_HEADING_ID}
      summary="Each link opens in your browser."
    >
      <ul class="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-2">
        {#each PROJECT_LINKS as link (link.url)}
          <li class="grid">
            {@render externalLink(
              link.label,
              link.url,
              "links",
              link.iconPath,
              "secondary",
            )}
          </li>
        {/each}
      </ul>
      {@render linkFailureIn("links")}
    </SettingsCard>
    <Announcer {announcement} count={announcementCount} />
  </div>
</section>
