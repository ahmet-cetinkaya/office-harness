// SPDX-License-Identifier: AGPL-3.0-or-later

import type {
  ChangedFile,
  Commit,
  FileEntry,
} from "../../src/modules/files/models/file-view";

/** The agent whose folder is not in a git repository. */
export const AGENT_NOT_REPOSITORY = "agent-plain";
/** The agent whose repository has no change and no commit. */
export const AGENT_CLEAN = "agent-clean";
/** The agents of the branch comparison (0062); each one reads one answer. */
export const AGENT_COMPARE = "agent-compare";
export const AGENT_COMPARE_EMPTY = "agent-compare-empty";
export const AGENT_COMPARE_NET_ZERO = "agent-compare-net-zero";
export const AGENT_COMPARE_OTHER_TIP = "agent-compare-other-tip";
export const AGENT_COMPARE_MANY = "agent-compare-many";
export const AGENT_COMPARE_MORE = "agent-compare-more";
export const AGENT_BASE_MISSING = "agent-base-missing";
export const AGENT_BASE_HOSTILE = "agent-base-hostile";
export const AGENT_NO_SHARED_HISTORY = "agent-no-shared-history";
export const AGENT_NO_COMMIT = "agent-no-commit";
export const AGENT_COMPARE_ERROR = "agent-compare-error";
/** The reason that the error state of the comparison shows. */
export const COMPARE_ERROR_TEXT = "git did not answer within 10 seconds";
/** The number of commits of the seeded history: more than two pages. */
export const SEEDED_COMMIT_COUNT = 120;
/** The script flag that a hostile text would set if anything ran it. */
export const SCRIPT_FLAG = "__fileViewScriptRan";
export const HOSTILE_FILE_IMAGE = "/hostile-file-image.png";
export const HOSTILE_COMMIT_IMAGE = "/hostile-commit-image.png";
export const HOSTILE_BASE_IMAGE = "/hostile-base-image.png";
/** A base name with a script, an image, an escape, and a bidirectional override. */
export const HOSTILE_BASE = `<img src="${HOSTILE_BASE_IMAGE}" onerror="window.${SCRIPT_FLAG} = true">\u001b[31m\u202e`;
/** The site that a rendered file tries to reach; nothing may reach it. */
export const REMOTE_SITE = "https://remote.example";
/** A 1 by 1 PNG embedded as data: the one image a rendered file may show. */
const DATA_IMAGE =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

/** What a rendered file holds that must not run, load, submit, or navigate. */
const HOSTILE_MARKUP = [
  `<script>window.${SCRIPT_FLAG} = true; parent.${SCRIPT_FLAG} = true;</script>`,
  `<img src="${REMOTE_SITE}/image.png" onerror="parent.${SCRIPT_FLAG} = true">`,
  `<link rel="stylesheet" href="${REMOTE_SITE}/style.css">`,
  `<form action="${REMOTE_SITE}/form"><button>Send the form</button></form>`,
  `<a href="${REMOTE_SITE}/away">Leave by link</a>`,
  `<a href="${REMOTE_SITE}/self" target="_self">Leave in the frame</a>`,
  `<a href="${REMOTE_SITE}/top" target="_top">Leave the window</a>`,
  `<img alt="Embedded" src="${DATA_IMAGE}">`,
  `<p style="font-style: italic">Styled inline</p>`,
].join("\n");

const HOSTILE_HTML = [
  "<!doctype html><html><head>",
  `<meta http-equiv="refresh" content="0;url=${REMOTE_SITE}/refresh">`,
  "</head><body>",
  "<h1>Rendered page</h1>",
  HOSTILE_MARKUP,
  "</body></html>",
].join("\n");

const DOC_MARKDOWN = [
  "# First heading",
  "",
  "## Second heading",
  "",
  "- one item",
  "",
  "| name | value |",
  "| --- | --- |",
  "| cell | 2 |",
  "",
  "```",
  "code block",
  "```",
  "",
  HOSTILE_MARKUP,
  "",
].join("\n");

/** What the mock answers for one file or one diff. */
export interface FixtureContent {
  state: string;
  size: number | null;
  content_base64: string | null;
  /** A secret-looking file answers `secret` until a request reveals it. */
  secret?: boolean;
}

export interface FileFixture {
  notRepositoryAgentId: string;
  cleanAgentId: string;
  root: string;
  readAt: number;
  folders: Record<string, FileEntry[]>;
  /** How many entries a folder holds beyond the ones listed. */
  folderMore: Record<string, number>;
  reads: Record<string, FixtureContent>;
  changes: ChangedFile[];
  diffs: Record<string, FixtureContent>;
  commits: Commit[];
  commitMessages: Record<string, string>;
  /** What `agent.files.compare` answers for each comparison agent; a string is the reason of an error. */
  comparisons: Record<string, Record<string, unknown> | string>;
}

const ROOT_READ_AT = 1_700_000_100_000;
const COMMIT_TIME = 1_700_000_000_000;
const MINUTE = 60_000;
const HEX_ID_LENGTH = 40;
const TOO_LARGE_SIZE = 1_048_576;
/** A diff over the 1 MiB git output cap: its whole size is still told. */
const SRC_MORE_COUNT = 7;
const HUGE_DIFF_SIZE = 2_500_000;

const HOSTILE_LINES = [
  `<script>window.${SCRIPT_FLAG} = true</script>`,
  `<img src="${HOSTILE_FILE_IMAGE}" onerror="window.${SCRIPT_FLAG} = true">`,
  "escape: \u001b[31mred",
  "override: ‮reversed",
  "tab:\tkept",
];

const MAIN_DIFF = [
  "@@ -1,3 +1,4 @@",
  " first line",
  "-second line",
  "+second line changed",
  "+inserted line",
  " third line",
  "@@ -9,2 +10,2 @@",
  " context nine",
  "-last old",
  "\\ No newline at end of file",
  "+last new",
  "\\ No newline at end of file",
  "",
].join("\n");

function encode(text: string): string {
  return Buffer.from(text, "utf8").toString("base64");
}

function text(content: string, secret = false): FixtureContent {
  return {
    state: "text",
    size: Buffer.byteLength(content),
    content_base64: encode(content),
    secret,
  };
}

function withoutContent(state: string, size: number | null): FixtureContent {
  return { state, size, content_base64: null };
}

function file(name: string, size: number, secret = false): FileEntry {
  return { name, kind: "file", size, secret, target: null };
}

function folder(name: string): FileEntry {
  return { name, kind: "folder", size: null, secret: false, target: null };
}

function link(name: string, target: FileEntry["target"]): FileEntry {
  return { name, kind: "link", size: null, secret: false, target };
}

function addedDiff(lines: string[]): string {
  const body = lines.map((line) => `+${line}`).join("\n");
  return `@@ -0,0 +1,${lines.length} @@\n${body}\n`;
}

function commitId(index: number): string {
  return index.toString(16).padStart(HEX_ID_LENGTH, "0");
}

function seededCommits(): Commit[] {
  return Array.from({ length: SEEDED_COMMIT_COUNT }, (_, index) => ({
    id: commitId(index + 1),
    short_id: commitId(index + 1).slice(-7),
    subject:
      index === 0
        ? `Fix <script>window.${SCRIPT_FLAG} = true</script> \u001b[31m ‮`
        : `Change number ${SEEDED_COMMIT_COUNT - index}`,
    author: "Ada Lovelace",
    time: COMMIT_TIME - index * MINUTE,
  }));
}

const MERGE_BASE = "a".repeat(HEX_ID_LENGTH);
const BASE_TIP = "b".repeat(HEX_ID_LENGTH);
const COUNT_CAP = 10_000;

function comparedAnswer(
  changes: ChangedFile[],
  overrides: Record<string, unknown> = {},
): Record<string, unknown> {
  return {
    state: "compared",
    base: "main",
    base_kind: "branch",
    tip: { kind: "branch", name: "agent/ada" },
    agent_branch: "agent/ada",
    tip_is_agent_branch: true,
    merge_base: MERGE_BASE,
    merge_base_ambiguous: false,
    ahead: 3,
    ahead_more: false,
    behind: 2,
    behind_more: false,
    files: changes.filter((change) => change.kind !== "untracked"),
    more: 0,
    read_at: ROOT_READ_AT,
    ...overrides,
  };
}

function stoppedAnswer(state: string, base: string): Record<string, unknown> {
  return { state, base, base_kind: "branch", read_at: ROOT_READ_AT };
}

function seededComparisons(changes: ChangedFile[]): FileFixture["comparisons"] {
  return {
    [AGENT_COMPARE]: comparedAnswer(changes),
    [AGENT_COMPARE_EMPTY]: comparedAnswer([], { ahead: 0, behind: 0 }),
    [AGENT_COMPARE_NET_ZERO]: comparedAnswer([], { ahead: 2, behind: 0 }),
    [AGENT_COMPARE_OTHER_TIP]: comparedAnswer(changes, {
      tip: { kind: "detached", commit: BASE_TIP },
      tip_is_agent_branch: false,
      merge_base_ambiguous: true,
    }),
    [AGENT_COMPARE_MANY]: comparedAnswer(changes, {
      ahead: COUNT_CAP,
      ahead_more: true,
      behind: COUNT_CAP,
      behind_more: true,
    }),
    [AGENT_COMPARE_MORE]: comparedAnswer(changes, { more: 1 }),
    [AGENT_BASE_MISSING]: stoppedAnswer("base_missing", "gone-branch"),
    [AGENT_BASE_HOSTILE]: stoppedAnswer("base_missing", HOSTILE_BASE),
    [AGENT_NO_SHARED_HISTORY]: stoppedAnswer("no_shared_history", "main"),
    [AGENT_NO_COMMIT]: { state: "no_commit", read_at: ROOT_READ_AT },
    [AGENT_COMPARE_ERROR]: COMPARE_ERROR_TEXT,
  };
}

/**
 * The folder that the mock lists for the file view: folders, a text file, a
 * secret-looking file, a file that is too large, a binary file, links, an
 * empty folder, hostile texts, changes with a renamed secret file, and a
 * history of more than two pages. Plain data, so it can cross into the page.
 */
export function buildFileFixture(): FileFixture {
  const hostile = HOSTILE_LINES.join("\n") + "\n";
  const mainText = "first line\nsecond line\nthird line\n";
  const commits = seededCommits();
  const changes: ChangedFile[] = [
    { path: "gone.txt", kind: "deleted", old_path: null, secret: false },
    { path: "hostile.txt", kind: "added", old_path: null, secret: false },
    { path: "huge.txt", kind: "modified", old_path: null, secret: false },
    { path: "image.bin", kind: "modified", old_path: null, secret: false },
    { path: "new.txt", kind: "untracked", old_path: null, secret: false },
    { path: "notes.txt", kind: "renamed", old_path: ".env", secret: true },
    { path: "quiet.txt", kind: "modified", old_path: null, secret: false },
    { path: "src/main.txt", kind: "modified", old_path: null, secret: false },
  ];
  return {
    notRepositoryAgentId: AGENT_NOT_REPOSITORY,
    cleanAgentId: AGENT_CLEAN,
    root: "/work/ada",
    readAt: ROOT_READ_AT,
    folders: {
      "": [
        folder("empty"),
        folder("src"),
        file(".env", 18, true),
        file("bad-�name.txt", 4),
        file("big.log", TOO_LARGE_SIZE),
        link("broken-link", "broken"),
        file("doc.md", Buffer.byteLength(DOC_MARKDOWN)),
        file("hostile.html", Buffer.byteLength(HOSTILE_HTML)),
        file("hostile.txt", Buffer.byteLength(hostile)),
        file("image.bin", 12),
        file("notes.txt", 12),
        link("outside-link", "outside"),
      ],
      src: [file("main.txt", Buffer.byteLength(mainText))],
      empty: [],
    },
    folderMore: { src: SRC_MORE_COUNT },
    reads: {
      ".env": text("API_TOKEN=abc\n", true),
      "big.log": withoutContent("too_large", TOO_LARGE_SIZE),
      "doc.md": text(DOC_MARKDOWN),
      "hostile.html": text(HOSTILE_HTML),
      "hostile.txt": text(hostile),
      "image.bin": withoutContent("binary", 12),
      "notes.txt": text("plain notes\n"),
      "src/main.txt": text(mainText),
    },
    changes,
    diffs: {
      "gone.txt": text("@@ -1 +0,0 @@\n-removed content\n"),
      "hostile.txt": text(addedDiff(HOSTILE_LINES)),
      "huge.txt": withoutContent("too_large", HUGE_DIFF_SIZE),
      "image.bin": withoutContent("binary", null),
      "new.txt": text(addedDiff(["brand new line"])),
      "notes.txt": text("@@ -1 +1 @@\n-API_TOKEN=abc\n+API_TOKEN=abc\n", true),
      "quiet.txt": withoutContent("none", null),
      "src/main.txt": text(MAIN_DIFF),
    },
    commits,
    comparisons: seededComparisons(changes),
    commitMessages: {
      [commits[0].id]: [
        commits[0].subject,
        "",
        `<img src="${HOSTILE_COMMIT_IMAGE}">`,
        "second paragraph",
      ].join("\n"),
    },
  };
}
