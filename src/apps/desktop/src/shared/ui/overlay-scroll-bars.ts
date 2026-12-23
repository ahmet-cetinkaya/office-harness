// SPDX-License-Identifier: AGPL-3.0-or-later

const PROBE_STYLE =
  "position:absolute;visibility:hidden;width:50px;height:50px;overflow-y:scroll";

/** Whether scroll bars are drawn over the content and take no width, read
 * each time because a person can change it while the app runs. */
export function hasOverlayScrollBars(): boolean {
  const probe = document.createElement("div");
  probe.style.cssText = PROBE_STYLE;
  document.body.append(probe);
  const takesNoWidth = probe.offsetWidth === probe.clientWidth;
  probe.remove();
  return takesNoWidth;
}
