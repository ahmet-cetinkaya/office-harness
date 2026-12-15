// SPDX-License-Identifier: AGPL-3.0-or-later

import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...classValues: ClassValue[]): string {
  return twMerge(clsx(classValues));
}

/** Component props without the render-delegation snippet `child`. */
export type WithoutChild<T> = T extends { child?: unknown }
  ? Omit<T, "child">
  : T;

/** Component props without the `children` snippet. */
export type WithoutChildren<T> = T extends { children?: unknown }
  ? Omit<T, "children">
  : T;

export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;

const TIMESTAMP_FORMAT = new Intl.DateTimeFormat("en-GB", {
  dateStyle: "medium",
  timeStyle: "medium",
});

/** A Unix time in milliseconds as local date and time text. */
export function formatTimestamp(unixMillis: number): string {
  return TIMESTAMP_FORMAT.format(new Date(unixMillis));
}

/** A text with its first letter upper-cased, for words that start a sentence. */
export function capitalizeFirst(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}
