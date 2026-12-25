<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Agent } from "../../agent";
  import {
    NeedsYouList,
    type NeedsYouScreen,
    type ViewEntry,
  } from "../../needs-you";
  import {
    bindingOf,
    lostKeysText,
    shortcutState,
  } from "../../../core/shortcuts";

  interface Props {
    entries: ViewEntry[];
    screen: NeedsYouScreen;
    agents: readonly Agent[];
    character: Snippet<[Agent]>;
    shortWait: (wait: string) => string;
    onshow: (entry: ViewEntry) => void;
  }

  let { entries, screen, agents, character, shortWait, onshow }: Props =
    $props();

  const jumpOffText = $derived.by(() => {
    const jump = bindingOf("jump", $shortcutState.bindings);
    return jump === undefined ? null : lostKeysText(jump);
  });
</script>

<NeedsYouList
  {entries}
  {screen}
  {jumpOffText}
  {agents}
  {character}
  {shortWait}
  {onshow}
/>
