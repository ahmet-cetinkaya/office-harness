<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { INITIAL_BOARD, type BoardSnapshot } from "../modules/board";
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
  import {
    answerChangeTexts,
    answersOf,
    type KnownAnswers,
  } from "./answer-announcements";
  import {
    statusChangeTexts,
    statusesOf,
    type KnownStatuses,
  } from "./status-announcements";

  interface Props {
    store: PanelStore;
    /** A text from a middle view, spoken when it changes. */
    announcement?: string | null;
    /** Changes with each text of the middle view, so the same text repeats. */
    announcementCount?: number;
  }

  let { store, announcement = null, announcementCount = 0 }: Props = $props();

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

  let boardSnapshot = $state<BoardSnapshot>(INITIAL_BOARD);
  $effect(() => store.board.subscribe((next) => (boardSnapshot = next)));

  let liveAnnouncement = $state<string | null>(null);
  let liveCount = $state(0);

  // The count makes the same text twice in a row a new announcement.
  function speak(text: string): void {
    liveAnnouncement = text;
    liveCount += 1;
  }

  // Each change of an agent's status is announced once, here, whatever views
  // have a tab (0005/FR-008). The office's agents are compared with the last
  // ones seen, so a change is found however it arrives. Each text takes its
  // own turn, so that a snapshot with two changes speaks both.
  let knownStatuses: KnownStatuses = new Map();
  async function speakEach(texts: string[]): Promise<void> {
    for (const text of texts) {
      speak(text);
      await tick();
    }
  }
  $effect(() => {
    const { agents, stoppingAgentIds } = store.office.snapshot;
    const texts = statusChangeTexts(knownStatuses, agents, stoppingAgentIds);
    knownStatuses = statusesOf(agents);
    void speakEach(texts);
  });
  // The same for the answer state of an item: each change is said once,
  // without a move of the focus (0055 D12).
  let knownAnswers: KnownAnswers = new Map();
  $effect(() => {
    const { items } = needsYouSnapshot;
    const { agents } = store.office.snapshot;
    const texts = answerChangeTexts(knownAnswers, items, agents);
    knownAnswers = answersOf(items);
    void speakEach(texts);
  });
  $effect(() => {
    void announcementCount;
    if (announcement !== null) untrack(() => speak(announcement));
  });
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
    if (next !== null) speak(next);
  });
  $effect(() => {
    const next = notificationSnapshot.announcement;
    if (next === lastNotificationAnnouncement) return;
    lastNotificationAnnouncement = next;
    if (next !== null) speak(`Notification: ${next}`);
  });
  // The board view, or the board's own region after the view closed with a
  // result to come, speaks the board. Otherwise this region speaks it: an
  // agent's delete is announced in every open window (0030/FR-006).
  let lastBoardCount: number | null = null;
  $effect(() => {
    const { announcement, announcementCount } = boardSnapshot;
    const isFirstRun = lastBoardCount === null;
    if (announcementCount === lastBoardCount) return;
    lastBoardCount = announcementCount;
    const isBoardSpeaking =
      boardSnapshot.isViewOpen ||
      boardSnapshot.hasChangesInFlight ||
      boardSnapshot.notice !== null;
    if (isFirstRun || isBoardSpeaking || announcement === null) return;
    speak(announcement);
  });
  $effect(() => {
    const next = needsYouSnapshot.announcement;
    const isFirstRun = !isNeedsYouAnnouncementSeen;
    isNeedsYouAnnouncementSeen = true;
    if (next === lastNeedsYouAnnouncement) return;
    lastNeedsYouAnnouncement = next;
    if (next !== null && !isFirstRun) speak(next);
  });
</script>

<NotificationLiveRegion announcement={liveAnnouncement} count={liveCount} />
