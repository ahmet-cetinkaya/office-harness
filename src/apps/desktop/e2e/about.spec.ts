// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page, type Route } from "@playwright/test";
import {
  LATEST_RELEASE_API_URL,
  REPOSITORY_URL,
  SUPPORT_LABEL,
  SUPPORT_URL,
} from "../src/modules/about/models/project-links";
import { navigationRow, openView, shownView } from "./support/navigation";
import { openWindow } from "./support/window-fixtures";

const RELEASE_PAGE = `${REPOSITORY_URL}/releases/tag/v0.2.0`;
const BUILD_VERSION = "0.1.0";
const SERIOUS_IMPACTS = ["serious", "critical"];
// The browser in the tests checks the origin, as the app's webview does.
const CROSS_ORIGIN = { "access-control-allow-origin": "*" };
// Layout units are a fraction of a pixel; centered parts may round apart.
const CENTER_TOLERANCE_PX = 2;
const LINK_NAMES = [
  "Repository",
  "Issues",
  "Releases",
  "License",
  "Documentation",
  SUPPORT_LABEL,
];

type ReleaseResponder = (route: Route) => Promise<void>;

function releaseTagged(tag: string): ReleaseResponder {
  return (route) =>
    route.fulfill({
      status: 200,
      headers: CROSS_ORIGIN,
      json: { tag_name: tag, html_url: RELEASE_PAGE, draft: false },
    });
}

const NO_RELEASE: ReleaseResponder = (route) =>
  route.fulfill({
    status: 404,
    headers: CROSS_ORIGIN,
    json: { message: "Not Found" },
  });

const OFFLINE: ReleaseResponder = (route) =>
  route.abort("internetdisconnected");

/** Answers each release request and counts the requests. */
async function answerReleases(
  page: Page,
  responder: ReleaseResponder,
): Promise<{ count: () => number }> {
  let count = 0;
  await page.route(LATEST_RELEASE_API_URL, (route) => {
    count++;
    return responder(route);
  });
  return { count: () => count };
}

async function openAbout(page: Page): Promise<void> {
  await openView(page, "About");
  await expect(shownView(page, "About")).toBeVisible();
}

function updateState(page: Page) {
  return shownView(page, "About").getByTestId("update-state");
}

async function openedLinks(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter((call) => call.command === "open_repository_link")
    .map((call) => String(call.args.url));
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page })
    .include('[aria-labelledby="about-heading"]')
    .analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

test("the About row is the last view row, directly below Settings, and the support link follows it", async ({
  page,
}) => {
  await openWindow(page);
  await answerReleases(page, NO_RELEASE);

  const rows = await page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .allInnerTexts();
  expect(rows.slice(-3).map((row) => row.trim())).toEqual([
    "Settings",
    "About",
    SUPPORT_LABEL,
  ]);
  await navigationRow(page, "About").click();
  await expect(shownView(page, "About")).toBeVisible();
});

test("the About view shows the name, the tagline, and the version the build set", async ({
  page,
}) => {
  await openWindow(page, {}, { appVersion: "0.4.2-rc.1" });
  await answerReleases(page, NO_RELEASE);
  await openAbout(page);

  const view = shownView(page, "About");
  await expect(view.getByText("office-harness", { exact: true })).toBeVisible();
  await expect(
    view.getByText("A self-hosted control room for AI agent CLIs."),
  ).toBeVisible();
  await expect(view.getByTestId("app-version")).toHaveText("0.4.2-rc.1");
});

test("the header centers the icon, the name, the tagline, and the version", async ({
  page,
}) => {
  await openWindow(page, {}, { appVersion: BUILD_VERSION });
  await answerReleases(page, NO_RELEASE);
  await openAbout(page);

  const content = page.locator('[aria-labelledby="about-heading"]');
  const contentBox = await content.boundingBox();
  expect(contentBox).not.toBeNull();
  const contentMiddle = contentBox!.x + contentBox!.width / 2;
  const headerParts = [
    content.locator("header svg").first(),
    content.getByText("office-harness", { exact: true }),
    content.getByText("A self-hosted control room for AI agent CLIs."),
    content.getByText(`Version ${BUILD_VERSION}`),
  ];
  for (const part of headerParts) {
    const box = await part.boundingBox();
    expect(box).not.toBeNull();
    expect(
      Math.abs(box!.x + box!.width / 2 - contentMiddle),
    ).toBeLessThanOrEqual(CENTER_TOLERANCE_PX);
  }
});

test("the links and the release link show as buttons with an icon", async ({
  page,
}) => {
  await openWindow(page, {}, { appVersion: BUILD_VERSION });
  await answerReleases(page, releaseTagged("v0.2.0"));
  await openAbout(page);

  const view = shownView(page, "About");
  const linkButtons = [
    ...LINK_NAMES.map((name) =>
      view
        .getByRole("region", { name: "Links" })
        .getByRole("link", { name, exact: true }),
    ),
    view
      .getByRole("region", { name: "Updates" })
      .getByRole("link", { name: /release page of version 0\.2\.0/ }),
  ];
  for (const link of linkButtons) {
    await expect(link).toHaveCSS("border-top-width", "1px");
    await expect(link.locator('svg[aria-hidden="true"]')).toHaveCount(1);
  }
});

test("a newer release shows its version and opens its page in the browser", async ({
  page,
}) => {
  await openWindow(page, {}, { appVersion: BUILD_VERSION });
  const releases = await answerReleases(page, releaseTagged("v0.2.0"));
  await openAbout(page);

  await expect(updateState(page)).toContainText("Version 0.2.0 is available.");
  expect(releases.count()).toBe(1);
  await updateState(page)
    .getByRole("link", { name: /release page of version 0\.2\.0/ })
    .click();
  await expect.poll(() => openedLinks(page)).toEqual([RELEASE_PAGE]);
  await expectNoSeriousViolations(page);
});

test("the same release, and no release at all, are up to date", async ({
  page,
}) => {
  await openWindow(page, {}, { appVersion: BUILD_VERSION });
  await answerReleases(page, releaseTagged(`v${BUILD_VERSION}`));
  await openAbout(page);
  await expect(updateState(page)).toContainText("Up to date");
  await expectNoSeriousViolations(page);

  await page.unroute(LATEST_RELEASE_API_URL);
  await answerReleases(page, NO_RELEASE);
  await page.getByRole("button", { name: "Check for updates" }).click();
  await expect(updateState(page)).toContainText("Up to date");
});

test("offline, the check fails with the reason and the button tries again", async ({
  page,
}) => {
  await openWindow(page);
  await answerReleases(page, OFFLINE);
  await openAbout(page);

  await expect(updateState(page)).toContainText(
    "Check failed. GitHub could not be reached.",
  );
  await expectNoSeriousViolations(page);

  await page.unroute(LATEST_RELEASE_API_URL);
  await answerReleases(page, releaseTagged("v0.2.0"));
  await page.getByRole("button", { name: "Check for updates" }).click();
  await expect(updateState(page)).toContainText("Version 0.2.0 is available.");
});

test("presses during a check send no second request", async ({ page }) => {
  let releaseAnswer: () => void = () => {};
  const answered = new Promise<void>((resolve) => (releaseAnswer = resolve));
  await openWindow(page);
  const releases = await answerReleases(page, async (route) => {
    await answered;
    await releaseTagged("v0.2.0")(route);
  });
  await openAbout(page);

  const button = page.getByRole("button", { name: "Check for updates" });
  await expect(updateState(page)).toContainText("Checking");
  await expect(button).toBeDisabled();
  await button.click({ force: true });
  releaseAnswer();
  await expect(updateState(page)).toContainText("Version 0.2.0 is available.");
  expect(releases.count()).toBe(1);
});

test("each link asks the core to open its repository page", async ({
  page,
}) => {
  await openWindow(page);
  await answerReleases(page, NO_RELEASE);
  await openAbout(page);

  const links = {
    Repository: REPOSITORY_URL,
    Issues: `${REPOSITORY_URL}/issues`,
    Releases: `${REPOSITORY_URL}/releases`,
    License: `${REPOSITORY_URL}/blob/main/LICENSE`,
    Documentation: `${REPOSITORY_URL}/tree/main/docs`,
    [SUPPORT_LABEL]: SUPPORT_URL,
  };
  for (const name of Object.keys(links)) {
    await shownView(page, "About")
      .getByRole("link", { name, exact: true })
      .click();
  }
  await expect.poll(() => openedLinks(page)).toEqual(Object.values(links));
  await expect(shownView(page, "About")).toBeVisible();
});

test("a middle click opens the link in the system browser, not in a new window", async ({
  page,
}) => {
  await openWindow(page);
  await answerReleases(page, NO_RELEASE);
  await openAbout(page);

  await shownView(page, "About")
    .getByRole("link", { name: "Issues", exact: true })
    .click({ button: "middle" });
  await expect
    .poll(() => openedLinks(page))
    .toEqual([`${REPOSITORY_URL}/issues`]);
  expect(page.context().pages()).toEqual([page]);
  await expect(shownView(page, "About")).toBeVisible();
});

test("a link the core does not open shows the reason", async ({ page }) => {
  await openWindow(
    page,
    {},
    {
      linkOpenFailure: {
        code: "link_open_failed",
        message: "the address was not opened: no browser",
      },
    },
  );
  await answerReleases(page, NO_RELEASE);
  await openAbout(page);

  await shownView(page, "About")
    .getByRole("link", { name: "Issues", exact: true })
    .click();
  await expect(shownView(page, "About")).toContainText(
    "the address was not opened: no browser",
  );
});

test("leaving the view during a check drops it, and opening the view checks again", async ({
  page,
}) => {
  await openWindow(page);
  let releaseFirstAnswer: () => void = () => {};
  const firstAnswered = new Promise<void>(
    (resolve) => (releaseFirstAnswer = resolve),
  );
  const releases = await answerReleases(page, async (route) => {
    if (releases.count() === 1) await firstAnswered;
    await releaseTagged("v0.2.0")(route).catch(() => undefined);
  });
  await openAbout(page);
  await expect(updateState(page)).toContainText("Checking");

  await openView(page, "Settings");
  releaseFirstAnswer();
  await openAbout(page);

  await expect(updateState(page)).toContainText("Version 0.2.0 is available.");
  expect(releases.count()).toBe(2);
});

function supportLink(page: Page) {
  return page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name: SUPPORT_LABEL, exact: true });
}

test("the navigation support link opens the support page in the system browser", async ({
  page,
}) => {
  await openWindow(page);
  await answerReleases(page, NO_RELEASE);

  await expect(supportLink(page)).toHaveAttribute("href", SUPPORT_URL);
  await supportLink(page).focus();
  await page.keyboard.press("Enter");
  await supportLink(page).click({ button: "middle" });
  await expect
    .poll(() => openedLinks(page))
    .toEqual([SUPPORT_URL, SUPPORT_URL]);
  expect(page.context().pages()).toEqual([page]);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("the navigation support link keeps its name when the region shows icons", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1000, height: 700 });
  await openWindow(page);
  await answerReleases(page, NO_RELEASE);

  await expect(supportLink(page)).toBeAttached();
});

test("a support link the core does not open shows the reason in the navigation", async ({
  page,
}) => {
  await openWindow(
    page,
    {},
    {
      linkOpenFailure: {
        code: "link_open_failed",
        message: "the address was not opened: no browser",
      },
    },
  );
  await answerReleases(page, NO_RELEASE);

  await supportLink(page).click();
  await expect(
    page.getByRole("navigation", { name: "Navigation" }).getByRole("alert"),
  ).toContainText("the address was not opened: no browser");
});
