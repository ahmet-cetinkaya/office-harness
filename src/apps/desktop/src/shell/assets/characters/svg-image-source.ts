// SPDX-License-Identifier: AGPL-3.0-or-later

const SVG_DATA_URL_PREFIX = "data:image/svg+xml;charset=utf-8,";

/**
 * The image source of an SVG text. The app's content security policy lets
 * images come only from the app and from `data:` URLs, so a `blob:` URL
 * would not load in the packaged app.
 */
export function svgImageSource(svg: string): string {
  return SVG_DATA_URL_PREFIX + encodeURIComponent(svg);
}
