// SPDX-License-Identifier: AGPL-3.0-or-later

import { mount } from "svelte";
import App from "./app.svelte";
import { startIconColor } from "./modules/icon-color";
import {
  currentThemeEventWindow,
  followSystemTheme,
} from "./shell/theme/system-theme";
import "./styles/app.css";

const root = document.getElementById("app");
if (!root) {
  throw new Error("The page has no #app element to mount into.");
}

followSystemTheme(window, document.documentElement, currentThemeEventWindow());
// Before the mount, so the first frame shows the saved accent (0071/FR-004).
startIconColor();
mount(App, { target: root });
