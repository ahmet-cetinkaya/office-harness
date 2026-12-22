// SPDX-License-Identifier: AGPL-3.0-or-later

import { mount } from "svelte";
import App from "./app.svelte";
import { startIconColor } from "./modules/icon-color";
import { startOfficeLight } from "./modules/office-light";
import { showSystemTheme, startThemeChoice } from "./modules/theme-choice";
import {
  currentThemeEventWindow,
  followSystemTheme,
} from "./shell/theme/system-theme";
import "./styles/app.css";

const root = document.getElementById("app");
if (!root) {
  throw new Error("The page has no #app element to mount into.");
}

// The saved theme choice first, so the first frame shows it (0083/FR-006).
startThemeChoice();
// The saved Office light, so the first frame of the Office view shows it (0092/FR-008).
startOfficeLight();
followSystemTheme(window, showSystemTheme, currentThemeEventWindow());
// Before the mount, so the first frame shows the saved accent (0071/FR-004).
startIconColor();
mount(App, { target: root });
