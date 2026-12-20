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
