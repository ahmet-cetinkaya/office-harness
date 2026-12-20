# Research: markdown editor and renderer for the card body (0090)

Date: 2026-12-20. Scope: a markdown editor for the card body and comments (US4, US9) and a safe renderer for the rendered body (FR-005), in the desktop app (Svelte 5.57.3, Vite 8.3.8, TypeScript 6.0.3, Tauri 2). Nothing was installed. A new dependency must have a release that is at least 14 days old, so the cutoff is a release on or before 2026-12-06. Release dates are from the npm registry `time` map; sizes are from bundlephobia or the project's own figures and are not measured in this repository.

## Needs

- Markdown is the kept text; the editor shows formatting while the person types (A3), with a toolbar and a block list on `/` (US9).
- The rendered text shows raw HTML as text, runs no script, loads nothing, and keeps only `http`, `https`, and `mailto` links (FR-005).
- Keyboard and screen reader use: a labelled multi-line text box that does not trap Tab.
- Offline (no CDN), themed with CSS variables, MIT-compatible license (the app is AGPL-3.0-or-later).
- GFM tables, task lists, strikethrough, and autolinks.
- An untouched body stays byte for byte (FR-004).

## Editors

| Library | License | Version that meets the cutoff | Maintenance | Size (gzip) | Svelte 5 | Accessibility | Raw HTML and XSS | Markdown kept as written |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Milkdown Crepe (`@milkdown/crepe`) | MIT | 7.23.1 (2026-11-28); 7.24.0 (12-06) is on the edge, 7.25.0 and 7.26.0 are too new | release every 1 to 4 weeks; one main maintainer | 460.7 kB full build; smaller with `CrepeBuilder` and only the features in use | no wrapper; mounts as plain code in an action, community Svelte 5 example | contenteditable with `role=textbox`, `aria-multiline`, `ariaLabel` and `ariaLabelledBy` options, `tabIndent: false` to avoid a Tab trap | schema-based (ProseMirror); raw HTML handling not confirmed, test with hostile input | normalizes by default; a `preserveSource` option rewrites only edited blocks, not confirmed in 7.23.1 |
| Tiptap with `@tiptap/markdown` | MIT (some UI templates are paid) | 3.35.1 (2026-11-27) | weekly releases, funded team | 106.3 kB starter kit; tables and task lists extra | plain `@tiptap/core` mount | ProseMirror contenteditable | schema acts as an allowlist | rewritten; the markdown extension is labelled beta |
| Carta-md | MIT | 4.11.5 (2026-10-07); 4.11.6 (12-11) too new | sparse releases, one maintainer | not measured (unified, remark, rehype, Shiki) | native Svelte 5 | plain textarea with highlight overlay | does not sanitize; its viewer uses `{@html}` and needs a sanitizer | exact (plain text) |
| CodeMirror 6 with `@codemirror/lang-markdown` | MIT | lang-markdown 6.5.2 (2026-08-04) | steady, long-lived | about 119 kB plus 175 kB shared | plain mount | strong keyboard and screen reader support | not a renderer | exact; source editor, not what-you-see |
| ProseMirror with `prosemirror-markdown` | MIT | 1.14.1 | steady | about 90 to 110 kB | plain mount | contenteditable | schema allowlist | rewritten; no GFM tables or task lists in the default schema; all UI to build |
| Lexical with `svelte-lexical` | MIT | Lexical 0.53.0 (2026-10-28) | pre-1.0, monthly breaking changes; `svelte-lexical` not published for 4 to 5 months | 70.7 kB core | stale wrapper | contenteditable | not checked | rewritten; no tables in the markdown transformers |

## Renderers

| Library | License | Version that meets the cutoff | Size (gzip) | Raw HTML by default | Notes |
| --- | --- | --- | --- | --- | --- |
| `micromark` with `micromark-extension-gfm` | MIT | micromark 4.0.3; the GFM extension version and date are not checked | 14.8 kB plus the extension | escaped | CommonMark compliant; the same parser family that Milkdown uses through remark, so editor and renderer agree. Its default link filter keeps links with no scheme (relative) and `irc`, `ircs`, and `xmpp` links, and it keeps `img src` for `http` and `https` (`allowDangerousProtocol` in its readme), so its default output does not meet FR-005 alone |
| `markdown-it` | MIT | 15.0.3 (2026-10-16) | about 40 kB | off with `html: false`; refuses `javascript:` | task lists need a plugin |
| `marked` (already a dependency, 18.3.0) | MIT | 18.4.0 (2026-11-30) | about 17 kB | passes raw HTML through | needs a sanitizer such as DOMPurify (about 10.7 kB) or a renderer that escapes HTML tokens; the file preview keeps it in an isolated frame (0039) |
| `@humanspeak/svelte-markdown` | MIT | 2.4.0 (about 2026-12-04) | not measured | renders raw HTML as components | its docs say it is not a complete sanitizer; inline `style` is not cleaned |
| `svelte-exmarkdown` | MIT | 5.0.2 (2025-08-09) | not measured | not checked | no release for 16 months |

## Recommendation

- **Editor: Milkdown Crepe 7.23.1.** It is the only candidate with a toolbar, a block list on `/`, tables, and task lists out of the box, it is markdown-native, and it has accessibility options for the label and the Tab key. Its size is acceptable for a local desktop app, and `CrepeBuilder` drops the parts the body does not use (math, the code-block language packs).
- **Renderer: `micromark` 4.0.3 with `micromark-extension-gfm`, and a filter of its own.** It escapes raw HTML by default, and it is the parser family that Crepe already brings in, so it adds almost nothing. Its default output still breaks FR-005: it keeps relative, `irc`, `ircs`, and `xmpp` links, and it writes `img` elements with `http` and `https` sources. The plan therefore adds one filter, as a micromark HTML extension or as a pass over the syntax tree (mdast or hast) before output:
  - every image becomes text: its alt text and its address, the address a link only under the next rule;
  - an `href` stays only for the schemes `http`, `https`, and `mailto` (compared without case, after the same decoding that the browser does); every other link, relative ones included, becomes text;
  - no other element or attribute that loads a resource is written.
  The filter is tested with the hostile texts of SC-005. The content security policy of the packaged app (`img-src 'self' data:`) blocks a remote load as a second wall, but FR-005 does not rest on it. The page handles link clicks itself and asks the desktop app to open them; the desktop app's own process opens only `http`, `https`, and `mailto` addresses, whatever the page sends (FR-005).
- **Runner-up: Carta-md 4.11.5** with `micromark` as the renderer instead of its own viewer. It is Svelte-native and keeps the markdown exactly as written, but it is a source editor, not what-you-see, so it fits option (b) or (c) of Open question 3.

## Checks for the plan

1. Confirm that `preserveSource` exists in Crepe 7.23.1. Without it, FR-004 still holds for an untouched body (no body change is sent), but an edit may rewrite the marks of lines that the person did not touch; record that as a deviation or pick 7.24.0 when it passes the cutoff.
2. Feed Crepe the 10 hostile bodies of SC-005 and confirm that no HTML node runs or loads anything in the editor itself.
3. Pin `micromark-extension-gfm` to a release on or before the cutoff and record its date.
4. Check paste of HTML and of images into Crepe: HTML must become markdown text or plain text; an image paste goes to the attachment flow (US7), not into the body (A9).
5. Measure the built size with only the features in use, and the time to open a card page with an 8,192-character body.
6. Opening a link with the system browser needs a way that the app has not used yet (the Tauri opener plugin or a command of the desktop core); check its release date against the cutoff. The scheme check (`http`, `https`, `mailto` only) lives in the desktop core, not only in the page, so a page that is tricked into asking for another address gets a refusal.
7. Build the renderer filter above and run SC-005 against the rendered body, a comment, and the editor.
8. Check whether `preserveSource` keeps bidirectional and zero-width characters as they are, and how the editor can show them in visible form without changing the kept text (FR-005).

## Sources

- micromark link and image defaults (`allowDangerousProtocol`, the safe protocol lists): `https://github.com/micromark/micromark/tree/main/packages/micromark#readme`.
- npm registry metadata: `https://registry.npmjs.org/@milkdown/crepe`, `@tiptap/markdown`, `carta-md`, `micromark`, `markdown-it`, `marked`, `@humanspeak/svelte-markdown`, `svelte-exmarkdown`, `@codemirror/lang-markdown`, `prosemirror-markdown`, `lexical`.
- Bundle sizes: `https://bundlephobia.com/package/@milkdown/crepe`, `https://bundlephobia.com/package/@tiptap/starter-kit`.
- Crepe API and builder: `https://github.com/Milkdown/milkdown/blob/main/docs/api/crepe.md`; `preserveSource`: `https://github.com/Milkdown/milkdown/pull/2557`; Svelte 5 example: `https://github.com/orgs/Milkdown/discussions/2247`.
- Tiptap markdown status: `https://tiptap.dev/docs/editor/markdown`.
- Carta viewer source: `https://github.com/BearToCode/carta/blob/master/packages/carta-md/src/lib/Markdown.svelte`.
- svelte-markdown security notes: `https://markdown.svelte.page/docs/advanced/security`.

## Plan checks

Run on 2026-12-20 in a scratch harness (Vite page, Crepe through `CrepeBuilder`, headless Chromium driven by Playwright 1.65.1). The harness and the script are not in the repository; the texts are in `src/apps/desktop/src/modules/board/models/fixtures/hostile-texts.ts` (the 10 texts of SC-005) and `plain-notes.ts` (20 notes for SC-006). The raw numbers are kept in a result file outside the repository.

Features in the harness (D6): cursor, list item, link tooltip, placeholder, table, toolbar, block edit. Not added: image block, math, code-block language packs. The harness added a decoration for bidi and zero-width characters, a paste handler, and the link and image rendering of D6.

### Pinned versions

The install tool refuses a version that is younger than 14 days (`bunfig.toml`), and each date below is from the npm registry `time` map.

| Package | Pinned | Published | Note |
| --- | --- | --- | --- |
| `@milkdown/crepe` | 7.23.1 | 2026-11-28 | 7.24.0 was published on 2026-12-06 at 13:09 UTC; the install tool refused it ("minimum-release-age"), because the install ran on 2026-12-20 before 13:09 UTC, so 7.23.1 is pinned |
| `mdast-util-from-markdown` | 2.1.0 | 2026-10-03 | latest, no newer release |
| `micromark-extension-gfm` | 3.0.0 | 2023-06-26 | latest, no newer release |
| `mdast-util-gfm` | 3.1.0 | 2025-02-10 | latest, no newer release |
| `@milkdown/kit` | 7.23.1 | 2026-11-28 | added as a direct dependency in T9, because the editor imports the preset, core, and utilities and the isolated install resolves only direct dependencies; the same version that Crepe 7.23.1 already brought, so nothing new is installed |

All five are pinned exactly with `bun add --exact` in `src/apps/desktop`. Crepe brings its sibling packages (the Milkdown kit 7.23.1, ProseMirror, a code editor and a math renderer as its own dependencies) through its own dependency list; no other package was added by hand, apart from the kit row above. Fallback candidate: Carta-md 4.11.5 (2026-10-07, 4.11.6 is 2026-12-11) was not needed.

### Result by check

1. **`preserveSource`: not present.** A search of every installed package of the Milkdown kit and of Crepe 7.23.1 (source and types) finds no `preserveSource` option. Deviation 1 is written into SPEC.md. An edit rewrote marks that the person did not touch in 11 of the 30 round-trip texts (see check 9): `-` bullets became `*`, a blank line was added after a `#` heading, `*` in text became `\*`, and a line that follows a list item moved into the item.
2. **Hostile input in the editor: closed.**
   - The 10 texts of SC-005 were loaded as the body. With the D6 rendering in place: 0 of 10 ran a script or opened a dialog (the window flag stayed unset), 0 requests after the initial load, 0 `img` with a `src`, 0 `iframe`, `script`, `style`, `object`, `embed`, or `link` element in the editor DOM, and 0 `a` elements with a scheme other than `http`, `https`, or `mailto`. Raw HTML shows as text (the `html` node of the commonmark preset writes its value as text).
   - Without the D6 rendering (the same editor, the preset as it ships): the `javascript:`, `data:`, and `file:` links became `<a href="">` (3 anchors with an empty `href`; the preset's own filter blanks the address but still writes the anchor, and it lets a relative address through), and the `https` image became a real `<img>` that made a request to the remote address (1 request). So the replacement is needed.
   - `linkSchema.extendSchema` and `imageSchema.extendSchema` exist in 7.23.1 (`$MarkSchema` and `$NodeSchema` from the Milkdown utils package). Using both after the preset replaced the rendering: a link mark writes `<a href>` only when its address, after trimming control and space characters, removing tab and line breaks, and one percent decoding, has the scheme `http`, `https`, or `mailto`, else `<span class="blocked-link">`; an image writes the text `alt (address)`. A further document of 18 links and images (`javascript:` with a character reference, with a percent escape, with a mixed case, and as `<...>`; `data:`, `file:`, `vbscript:`, `blob:`, a relative address, `//host`, three allowed addresses, and 3 images) gave 3 anchors (the 3 allowed), 12 blocked spans, 0 `img`, the 3 images as text, and 0 requests. The kept markdown of the text does not change (the replacement is only `toDOM`).
   - Settings that the product needs: `uploadConfig` must get an uploader that returns nothing (the default uploader turns a dropped or pasted image file into an image node with a `blob:` address), and the editor must handle a drop itself.
   - ProseMirror itself writes an `img.ProseMirror-separator` (no `src`) after a hard break or at the end of some blocks; it loads nothing. T9 tests count `img[src]`, or skip that class.
3. **Parser versions and dates:** see the table above.
4. **Paste: closed with a paste handler of our own.**
   - The default paste of the editor keeps an HTML clipboard as nodes: in a first run, the `img` text 2 became a markdown image with its address (1 of 10 images kept) because the default clipboard and upload plugins run before a plugin added later. The handler of D6 must therefore be set as a direct view option (`editorViewOptionsCtx`, `handlePaste`), which runs first.
   - With that handler (the HTML clipboard is read as its text, parsed as markdown, every `html` node dropped): the 10 hostile texts pasted as `text/html` kept 0 HTML elements in the serialized markdown (10 of 10), 0 images, 0 scripts run, 0 requests, 0 dialogs.
   - An image clipboard (a `File` of type `image/png`): the document did not change (before and after the same text), 0 `img`, and the handler counted 1 blocked paste, which is the place where the page shows "A picture cannot go into the description".
5. **Size and open time.**
   - Built app before (`bun run build`, no editor): JavaScript gzip 150.72 kB (scene) + 0.38 kB + 521.94 kB (main) = 673.04 kB; CSS gzip 9.92 kB.
   - The editor as built by the harness, with only the D6 features and only the theme files of those features (no code-block, image-block, or math styles): JavaScript 736.3 kB, gzip 233.3 kB; CSS 20.9 kB, gzip 3.65 kB. The added size of the built app is therefore about 237 kB gzip (233.3 kB JavaScript and 3.65 kB CSS), measured on the editor chunk, not on the app with the import (no product code is written in T2). The editor can be loaded as its own chunk when the card page opens. Crepe's own dependency list still pulls in the code-editor and math packages through the block edit and the shared imports; tree shaking was not tuned.
   - Time to open an editor with an 8,192-character body (create, then two animation frames; 7 runs on the developer machine, headless Chromium): 116, 77, 75, 65, 62, 60, 69 ms; median 69 ms; the first run is the slowest. Target (under 300 ms): met.
6. **Opener:** no new dependency. `open` is already in `src/apps/desktop/src-tauri/Cargo.toml` (`open.workspace = true`).
7. **Renderer (T4, 2026-12-20): closed.** `toPageNodes` over `mdast-util-from-markdown` 2.1.0 with the GFM extensions: the 9 elements of US4/S2 map to their nodes (9 of 9); the 10 hostile texts give only text nodes and allowed links (10 of 10); the scheme cases `JaVaScRiPt:`, `&#106;avascript:`, `%6Aavascript:`, a leading tab or NUL, `data:`, `file:`, a relative address, `irc:`, and `xmpp:` are all text; the 20 plain notes keep every run of letters in order (20 of 20). One finding: a task list marker `[x]` has the letter `x`, so the view shows the marker as text (`[x]`, `[ ]`), not as a checkbox, to keep 20 of 20 for note 14; the marker keeps its case as written (`[X]` stays `[X]`), and the language of a code fence is shown as a caption above the code block, so its letters stay.
8. **Bidi and zero-width characters: kept, and shown.** A text with 10 such characters (U+202E, U+202D, U+202A, U+2066, U+2069, U+200B, U+200D, U+200F, U+FEFF, U+2060) was loaded: 10 of 10 are in the serialized markdown, which equals the input; a ProseMirror decoration (widgets, no change of the document) showed 10 of 10 as `[U+XXXX]` labels; after a one-word edit, 10 of 10 were still kept and the text outside the edit was equal to the input.
9. **Round trip: 30 of 30 keep every run of letters, in order** (20 plain notes and the 10 hostile texts; one word added at the end of the first paragraph; letter runs compared as a subsequence of the output). So no text was lost and no new deviation is needed. The marks of 11 of the 30 texts were rewritten (19 of 30 are byte for byte equal outside the edit): notes 2, 3, 6, 7, 9, 11, 12, 14, 16, 18, and 20, as listed under check 1; that is Deviation 1.

### Result for the plan

- No check failed, so the fallback of D6 (Carta-md, Deviation 2) is not taken and nothing goes back to the gate on that account.
- Deviation 1 is written into SPEC.md.
- Product notes for T9: set the paste handler and the empty uploader as view options and config, extend the link and image schemas, add the decoration plugin, and count `img[src]` in tests.
