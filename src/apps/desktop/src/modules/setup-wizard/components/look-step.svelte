<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { IconColorSection } from "../../icon-color";
  import { ThemeChoiceSection } from "../../theme-choice";
  import { SYSTEM_THEME_TEXT } from "../models/setup-texts";

  interface Props {
    onannounce: (text: string) => void;
  }

  let { onannounce }: Props = $props();
</script>

<p class="text-ui text-mut">
  A pick applies at once, and you can change it later in Settings. {SYSTEM_THEME_TEXT}
</p>
<ThemeChoiceSection />
<IconColorSection {onannounce} />
