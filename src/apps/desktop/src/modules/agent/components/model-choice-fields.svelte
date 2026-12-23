<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { EnvironmentEntry } from "../models/agent";
  import type { ModelSettings } from "../models/model-field-texts";
  import { withLevel, withModel } from "../models/model-options";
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
    isExistingAgent?: boolean;
  }

  let {
    program,
    argumentsText = $bindable(),
    modelLabel = "Model",
    levelLabel = "Thinking level",
    flags = [],
    environment = [],
    isExistingAgent = false,
  }: Props = $props();

  const settings = $derived<ModelSettings>({
    program,
    argumentsText,
    flags,
    environment,
    isExistingAgent,
  });
</script>

<ModelField
  label={modelLabel}
  {settings}
  onpick={(model) => (argumentsText = withModel(program, argumentsText, model))}
/>
<LevelField
  label={levelLabel}
  {settings}
  onpick={(level) => (argumentsText = withLevel(program, argumentsText, level))}
/>
