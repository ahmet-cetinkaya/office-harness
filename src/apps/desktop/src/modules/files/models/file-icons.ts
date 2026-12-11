// SPDX-License-Identifier: AGPL-3.0-or-later

import type { FileType } from "./file-view";

/** A page with a folded corner, the base of every file icon. */
const PAGE = "M5 2.5h6.5l3.5 3.5v11.5H5zM11.5 2.5V6H15";

/**
 * The outline of each file type's icon, drawn on a 20 by 20 grid in the
 * stroke style of the view icons, so one `<path>` draws each icon.
 */
export const FILE_ICON_PATHS: Record<FileType, string> = {
  folder:
    "M2.5 5.5a1 1 0 0 1 1-1h4l1.5 2h7.5a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1z",
  markdown: `${PAGE}M7 14.5v-4l1.5 2 1.5-2v4M12.5 10.5v4M11.25 13.25l1.25 1.25 1.25-1.25`,
  html: `${PAGE}M10 9.25a2.75 2.75 0 1 0 0 5.5 2.75 2.75 0 0 0 0-5.5zM7.25 12h5.5M10 9.25c-1 1.5-1 4 0 5.5M10 9.25c1 1.5 1 4 0 5.5`,
  code: `${PAGE}M8.5 10.5 7 12l1.5 1.5M11.5 10.5 13 12l-1.5 1.5`,
  image: `${PAGE}M7 15l2-2.5 1.5 1.5 1-1L13.5 15zM8 9.5h.5`,
  text: `${PAGE}M7.5 9.5h5M7.5 12h5M7.5 14.5h3`,
  unknown: `${PAGE}M8.75 10a1.25 1.25 0 1 1 1.75 1.15c-.35.15-.5.45-.5.85v.5M10 14.75h.01`,
};
