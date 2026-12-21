// SPDX-License-Identifier: AGPL-3.0-or-later

/** The repository on GitHub; the core opens only addresses under it (0042/FR-011). */
export const REPOSITORY_URL =
  "https://github.com/ahmet-cetinkaya/office-harness";

/** The page for supporting the project; the core opens it as the one page outside the repository. */
export const SUPPORT_URL = "https://ahmetcetinkaya.me/donate/";

/** The label of every link to the support page. */
export const SUPPORT_LABEL = "Support the project";

/** The one outside address the app asks (0042/FR-004, FR-012). */
export const LATEST_RELEASE_API_URL =
  "https://api.github.com/repos/ahmet-cetinkaya/office-harness/releases/latest";

/*
 * The outline of each link's icon, on the 20 by 20 grid and stroke of the
 * navigation icons, so a link button reads like the rest of the app.
 */
const CODE_ICON_PATH = "M7 5.5 2.5 10 7 14.5M13 5.5l4.5 4.5-4.5 4.5";
const ISSUE_ICON_PATH =
  "M10 17.5a7.5 7.5 0 1 0 0-15 7.5 7.5 0 0 0 0 15zM10 10h.01";
/** A price tag, for a release; the release link of the Updates card uses it too. */
export const RELEASE_ICON_PATH = "M3 3h6.5l7.5 7.5-6.5 6.5L3 9.5zM6.5 6.5h.01";
const LICENSE_ICON_PATH = "M5 2.5h7l3 3v12H5zM12 2.5v3h3M7.5 10h5M7.5 13h5";
const DOCUMENTATION_ICON_PATH =
  "M10 5.5C8.5 4 6 3.5 3 3.5v12c3 0 5.5.5 7 2 1.5-1.5 4-2 7-2v-12c-3 0-5.5.5-7 2zM10 5.5v12";
// The heart of the navigation support link.
const SUPPORT_ICON_PATH =
  "M10 16.5S3 12.2 3 7.6A3.6 3.6 0 0 1 10 6a3.6 3.6 0 0 1 7 1.6c0 4.6-7 8.9-7 8.9z";

export interface ProjectLink {
  label: string;
  url: string;
  iconPath: string;
}

/** The links of the About view, in the order it lists them (FR-010). */
export const PROJECT_LINKS: readonly ProjectLink[] = [
  { label: "Repository", url: REPOSITORY_URL, iconPath: CODE_ICON_PATH },
  {
    label: "Issues",
    url: `${REPOSITORY_URL}/issues`,
    iconPath: ISSUE_ICON_PATH,
  },
  {
    label: "Releases",
    url: `${REPOSITORY_URL}/releases`,
    iconPath: RELEASE_ICON_PATH,
  },
  {
    label: "License",
    url: `${REPOSITORY_URL}/blob/main/LICENSE`,
    iconPath: LICENSE_ICON_PATH,
  },
  {
    label: "Documentation",
    url: `${REPOSITORY_URL}/tree/main/docs`,
    iconPath: DOCUMENTATION_ICON_PATH,
  },
  { label: SUPPORT_LABEL, url: SUPPORT_URL, iconPath: SUPPORT_ICON_PATH },
];
