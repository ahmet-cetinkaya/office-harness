<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { getContext } from "svelte";
  import type { EnvironmentEntry } from "../models/agent";
  import type { ModelSettings } from "../models/model-field-texts";
  import { listingText } from "../models/model-list";
  import { withLevel, withModel } from "../models/model-options";
  import { MODEL_SOURCE, type ModelSource } from "../models/model-source";
  import { createModelListing } from "../state/model-listing.svelte";
  import LevelField from "./level-field.svelte";
  import ModelField from "./model-field.svelte";

  interface Props {
    /** The program of the chosen preset. */
    program: string;
    /** The command without its program. A pick writes the option into it. */
    argumentsText: string;
    modelLabel?: string;
    levelLabel?: string;
    /** The flags and the variables of the office additions, where there are. */
    flags?: readonly string[];
    environment?: readonly EnvironmentEntry[];
    /** The agent of the form, when it exists already. */
    agentId?: string;
  }

  let {
    program,
    argumentsText = $bindable(),
    modelLabel = "Model",
    levelLabel = "Thinking level",
    flags = [],
    environment = [],
    agentId,
  }: Props = $props();

  const source = getContext<ModelSource | undefined>(MODEL_SOURCE);
  const listing = createModelListing(source, () => ({ program, agentId }));
  const settings = $derived<ModelSettings>({
    program,
    argumentsText,
    flags,
    environment,
    isExistingAgent: agentId !== undefined,
    listing: listing.current,
  });
</script>

<ModelField
  label={modelLabel}
  {settings}
  {source}
  onopen={listing.open}
  onrefresh={listing.refresh}
  onpick={(model) => (argumentsText = withModel(program, argumentsText, model))}
/>
<LevelField
  label={levelLabel}
  {settings}
  onopen={listing.open}
  onpick={(level) => (argumentsText = withLevel(program, argumentsText, level))}
/>
<!-- Says the end of an ask and its result without a move of the focus. -->
<p role="status" class="sr-only">{listingText(program, listing.current)}</p>
