// SPDX-License-Identifier: AGPL-3.0-or-later

import { DropdownMenu as DropdownMenuPrimitive } from "bits-ui";
import Item from "../menu/menu-item.svelte";
import Separator from "../menu/menu-separator.svelte";
import Content from "./dropdown-menu-content.svelte";

const Root = DropdownMenuPrimitive.Root;
const Trigger = DropdownMenuPrimitive.Trigger;
const Group = DropdownMenuPrimitive.Group;

export { Root, Trigger, Content, Group, Item, Separator };
