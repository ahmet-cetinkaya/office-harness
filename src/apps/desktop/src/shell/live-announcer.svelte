<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { INITIAL_HOLD, type HoldSnapshot } from "../modules/hold";
  import {
    INITIAL_NEEDS_YOU,
    type NeedsYouSnapshot,
  } from "../modules/needs-you";
  import {
    INITIAL_NOTIFICATIONS,
    NotificationLiveRegion,
    type NotificationSnapshot,
  } from "../modules/notification";
  import type { PanelStore } from "../modules/panel";

  interface Props {
    store: PanelStore;
  }

  let { store }: Props = $props();

  // One live region speaks for the sources, whatever middle view shows; the
  // newest change replaces the text. Each source publishes a new snapshot for
  // reasons that are not a new announcement (a read, a pending flag), and its
  // old announcement stays in it, so a source speaks only when its own
  // announcement changed.
  let holdSnapshot = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (holdSnapshot = next)));
  let notificationSnapshot = $state<NotificationSnapshot>(
    INITIAL_NOTIFICATIONS,
  );
  $effect(() =>
    store.notifications.subscribe((next) => (notificationSnapshot = next)),
  );
  let needsYouSnapshot = $state<NeedsYouSnapshot>(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (needsYouSnapshot = next)));

  let liveAnnouncement = $state<string | null>(null);
  let lastHoldAnnouncement: string | null = null;
  let lastNotificationAnnouncement: string | null = null;
  let lastNeedsYouAnnouncement: string | null = null;
  // The first run sees an announcement that stood before this region mounted
  // (a reconnect), so it only records it.
  let isNeedsYouAnnouncementSeen = false;
  $effect(() => {
    const next = holdSnapshot.announcement;
    if (next === lastHoldAnnouncement) return;
    lastHoldAnnouncement = next;
    if (next !== null) liveAnnouncement = next;
  });
  $effect(() => {
    const next = notificationSnapshot.announcement;
    if (next === lastNotificationAnnouncement) return;
    lastNotificationAnnouncement = next;
    if (next !== null) liveAnnouncement = `Notification: ${next}`;
  });
  $effect(() => {
    const next = needsYouSnapshot.announcement;
    const isFirstRun = !isNeedsYouAnnouncementSeen;
    isNeedsYouAnnouncementSeen = true;
    if (next === lastNeedsYouAnnouncement) return;
    lastNeedsYouAnnouncement = next;
    if (next !== null && !isFirstRun) liveAnnouncement = next;
  });
</script>

<NotificationLiveRegion announcement={liveAnnouncement} />
