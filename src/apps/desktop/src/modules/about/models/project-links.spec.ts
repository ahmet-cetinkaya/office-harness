// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { PROJECT_LINKS, SUPPORT_LABEL, SUPPORT_URL } from "./project-links";

describe("the support link", () => {
  test("points at the donate page over https", () => {
    expect(SUPPORT_URL).toBe("https://ahmetcetinkaya.me/donate/");
  });

  test("is listed once in the About links", () => {
    const supportLinks = PROJECT_LINKS.filter(
      (link) => link.url === SUPPORT_URL,
    );
    expect(supportLinks).toMatchObject([
      { label: SUPPORT_LABEL, url: SUPPORT_URL },
    ]);
  });
});
