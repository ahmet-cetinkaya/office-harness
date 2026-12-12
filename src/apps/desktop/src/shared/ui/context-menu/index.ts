// SPDX-License-Identifier: AGPL-3.0-or-later

import { ContextMenu as ContextMenuPrimitive } from "bits-ui";
import Item from "../menu/menu-item.svelte";
import Separator from "../menu/menu-separator.svelte";
import Content from "./context-menu-content.svelte";

const Root = ContextMenuPrimitive.Root;
const Trigger = ContextMenuPrimitive.Trigger;
const Group = ContextMenuPrimitive.Group;

export { Root, Trigger, Content, Group, Item, Separator };
