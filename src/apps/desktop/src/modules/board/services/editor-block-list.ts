// SPDX-License-Identifier: AGPL-3.0-or-later

const MENU = ".milkdown-slash-menu";
const MENU_ITEMS = ".menu-groups";
const MENU_ITEM = "[data-index]";
const ACTIVE_CLASS = "hover";
const LIST_LABEL = "Blocks";

/**
 * The block list on `/` comes from the library as plain list items: this gives
 * it the roles and names of a list box, and reports the active choice, which
 * the keys move while the caret stays in the text (0090/SC-014). Returns the
 * way to stop.
 */
export function describeBlockList(
  root: HTMLElement,
  onActive: (label: string | null) => void,
): () => void {
  let announced: string | null = null;

  function describe(): void {
    const menu = root.querySelector<HTMLElement>(MENU);
    if (menu === null) return;
    const list = menu.querySelector(MENU_ITEMS);
    setAttribute(list, "role", "listbox");
    setAttribute(list, "aria-label", LIST_LABEL);
    for (const group of menu.querySelectorAll(`${MENU_ITEMS} ul`)) {
      setAttribute(group, "role", "presentation");
    }
    // The tabs repeat the headings of the groups, for the pointer only.
    setAttribute(menu.querySelector(".tab-group"), "aria-hidden", "true");
    let active: string | null = null;
    for (const item of menu.querySelectorAll(MENU_ITEM)) {
      const isActive = item.classList.contains(ACTIVE_CLASS);
      setAttribute(item, "role", "option");
      setAttribute(item, "aria-selected", String(isActive));
      if (isActive) active = item.textContent?.trim() ?? null;
    }
    report(menu.dataset.show === "true" ? active : null);
  }

  function report(active: string | null): void {
    if (active === announced) return;
    announced = active;
    onActive(active);
  }

  const observer = new MutationObserver(describe);
  observer.observe(root, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["class", "data-show"],
  });
  describe();
  return () => observer.disconnect();
}

// The observer watches this tree, so a value that is there is not set again.
function setAttribute(
  element: Element | null,
  name: string,
  value: string,
): void {
  if (element !== null && element.getAttribute(name) !== value) {
    element.setAttribute(name, value);
  }
}
