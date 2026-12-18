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

export interface ProjectLink {
  label: string;
  url: string;
}

/** The links of the About view, in the order it lists them (FR-010). */
export const PROJECT_LINKS: readonly ProjectLink[] = [
  { label: "Repository", url: REPOSITORY_URL },
  { label: "Issues", url: `${REPOSITORY_URL}/issues` },
  { label: "Releases", url: `${REPOSITORY_URL}/releases` },
  { label: "License", url: `${REPOSITORY_URL}/blob/main/LICENSE` },
  { label: "Documentation", url: `${REPOSITORY_URL}/tree/main/docs` },
  { label: SUPPORT_LABEL, url: SUPPORT_URL },
];
