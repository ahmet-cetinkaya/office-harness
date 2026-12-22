<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { AppIcon } from "../../icon-color";
  import { WELCOME_TEXT } from "../models/setup-texts";

  const ICON_SIZE = 56;
</script>

<div class="flex items-start gap-4 py-2">
  <AppIcon size={ICON_SIZE} />
  <p class="min-w-0 flex-1 text-ui text-fg">{WELCOME_TEXT}</p>
</div>
