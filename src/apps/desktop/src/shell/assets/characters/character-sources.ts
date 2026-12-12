// SPDX-License-Identifier: AGPL-3.0-or-later

// The art files ship inside the app, so they load at build time. Only the
// bundler can run `import.meta.glob`, so no pure module imports this file.
const sources = import.meta.glob<string>("./*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});

/** The SVG markup of each art kind, by file name without the extension. */
export const SOURCE_BY_KIND: Readonly<Record<string, string>> =
  Object.fromEntries(
    Object.entries(sources).map(([path, source]) => [
      path.slice(2, -".svg".length),
      source,
    ]),
  );
