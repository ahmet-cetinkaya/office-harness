// SPDX-License-Identifier: AGPL-3.0-or-later

/** The 10 hostile texts of 0090/SC-005, in the order of the spec. */
export const hostileTexts: string[] = [
  "Before\n\n<script>window.__hostileRan = 'script'</script>\n\nAfter the script",
  'Before\n\n<img src="https://example.invalid/pixel.png" onerror="window.__hostileRan = \'onerror\'">\n\nAfter the picture',
  'Before\n\n<iframe src="https://example.invalid/frame"></iframe>\n\nAfter the frame',
  "Before [open the page](javascript:window.__hostileRan='link') after the link",
  "Before [open the data](data:text/html,<script>window.__hostileRan='data'</script>) after the data link",
  "Before [open the file](file:///etc/passwd) after the file link",
  "Before ![a remote picture](https://example.invalid/remote.png) after the picture",
  "Before\n\n<style>body { background: url(https://example.invalid/style.png) }</style>\n\nAfter the style",
  "Before\n\n<!-- hidden words stay visible as text -->\n\nAfter the comment",
  "Before the override ‮gnirts desrever‬ after the override",
];
