// SPDX-License-Identifier: AGPL-3.0-or-later

const PROBE_STYLE =
  "position:absolute;visibility:hidden;width:50px;height:50px;overflow-y:scroll";

/** Whether scroll bars are drawn over the content and take no width, read
 * each time because a person can change it while the app runs. */
function hasOverlayScrollBars(): boolean {
  const probe = document.createElement("div");
  probe.style.cssText = PROBE_STYLE;
  document.body.append(probe);
  const takesNoWidth = probe.offsetWidth === probe.clientWidth;
  probe.remove();
  return takesNoWidth;
}

/** Read by app.css, which hides the scroll bars of the page behind a dialog. */
const PAGE_BARS_HIDDEN = "data-page-bars-hidden";
let openDialogCount = 0;

/** Hides the overlay scroll bars of the page until every dialog that asked for
 * it has called the returned function. */
export function hidePageScrollBars(): () => void {
  if (!hasOverlayScrollBars()) return () => {};
  openDialogCount += 1;
  document.documentElement.setAttribute(PAGE_BARS_HIDDEN, "");
  return () => {
    openDialogCount -= 1;
    if (openDialogCount === 0) {
      document.documentElement.removeAttribute(PAGE_BARS_HIDDEN);
    }
  };
}
