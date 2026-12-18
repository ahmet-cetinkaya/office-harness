// SPDX-License-Identifier: AGPL-3.0-or-later

import { svgImageSource } from "./svg-image-source";

// The art files ship inside the app, so they load at build time. Only the
// bundler can run `import.meta.glob`, so no pure module imports this file.
const sources = import.meta.glob<string>(["./*.svg", "./mascots/*.svg"], {
  query: "?raw",
  import: "default",
  eager: true,
});

/** The SVG markup of each art file, by its path without `./` and the extension. */
export const SOURCE_BY_NAME: Readonly<Record<string, string>> =
  Object.fromEntries(
    Object.entries(sources).map(([path, source]) => [
      path.slice("./".length, -".svg".length),
      source,
    ]),
  );

/**
 * The image source of each mascot picture, made once here, so every icon on
 * the page shares one URL per picture and no picture adds nodes to the page
 * (0076/D5). Each image is its own document, so gradient ids never meet.
 */
export const IMAGE_SOURCE_BY_NAME: Readonly<Record<string, string>> =
  Object.fromEntries(
    Object.entries(SOURCE_BY_NAME).map(([name, source]) => [
      name,
      svgImageSource(source),
    ]),
  );
