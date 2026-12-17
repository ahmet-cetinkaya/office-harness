// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ReportRequest } from "$shared/ui/report-request.svelte";
import type { Redactions, SystemValues } from "./system-values";

/** The issue text built for one Report window (0072/FR-005, FR-006). */
export interface Issue {
  title: string;
  body: string;
  /** The title, one empty line, and the body: what Copy puts on the clipboard (FR-008). */
  text: string;
  /** The new-issue address of the repository with the title and body in it. */
  address: string;
}

const NEW_ISSUE_ADDRESS =
  "https://github.com/ahmet-cetinkaya/office-harness/issues/new?template=bug_report.md";

const MAX_TEXT_LENGTH = 2000;
const MAX_ADDRESS_LENGTH = 8000;
const MAX_RENDERER_LENGTH = 200;
const MAX_OPERATING_SYSTEM_LENGTH = 100;
const MIN_COMPUTER_NAME_LENGTH = 4;

const UNKNOWN = "unknown";
const NOT_AVAILABLE = "not available";
const NONE = "none";
const REMOVED = "removed";
const KIND_SEPARATOR = ", ";

const SECTION_SEPARATOR = "---";
const CONTEXT_HEADING = "### Context";
const DETAILS_HEADING = "### Details";
const CHECKLIST_HEADING = "### Checklist";
const CHECKLIST_PROMPTS = [
  "- [ ] Steps tried",
  "- [ ] Expected result",
  "- [ ] Actual result",
];

/**
 * A word that is a file or folder path: it starts with a slash, a backslash,
 * a tilde, or a drive letter with a colon and a slash or backslash. It may
 * follow an opening mark such as a bracket or a quote.
 */
const PATH_WORD = String.raw`(?<=^|[\s(\["'<=,;])(?:[\\/~]|[A-Za-z]:[\\/])\S*`;
const WORD_CHARACTER = String.raw`[\p{L}\p{N}_]`;

/** The System values after removal, in the form that the cuts work on. */
interface SystemLines {
  appVersion: string;
  operatingSystem: string;
  architecture: string;
  graphicsRenderer: string;
  displayServer: string;
  /** null when the line does not apply; the list is cut from its end. */
  agentKinds: string[] | null;
}

function escapeForPattern(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\/]/g, "\\$&");
}

/** Cuts by characters, so that a character of two code units is never split. */
function cutTo(text: string, length: number): string {
  return Array.from(text).slice(0, length).join("");
}

function homeFolderVariants(homeFolder: string): string[] {
  const withoutEnd = homeFolder.replace(/[\\/]+$/, "");
  const slashes = withoutEnd.replace(/\\/g, "/");
  const backslashes = withoutEnd.replace(/\//g, "\\");
  return [...new Set([withoutEnd, slashes, backslashes])];
}

/** One pass over a value, so that "removed" is never changed by a later pattern. */
function removalPattern(redactions: Redactions): RegExp {
  // The home folder takes the rest of its path with it, and comes before the
  // path rule, so a folder name with a space cannot leave a part behind.
  const homes = homeFolderVariants(redactions.homeFolder)
    .filter((variant) => variant.length > 0)
    .sort((first, second) => second.length - first.length)
    .map((variant) => String.raw`${escapeForPattern(variant)}(?:[\\/]\S*)?`);
  const account =
    redactions.accountName.length > 0
      ? [escapeForPattern(redactions.accountName)]
      : [];
  const parts = [...homes, PATH_WORD, ...account];
  if (redactions.computerName.length >= MIN_COMPUTER_NAME_LENGTH) {
    const name = escapeForPattern(redactions.computerName);
    parts.push(`(?<!${WORD_CHARACTER})${name}(?!${WORD_CHARACTER})`);
  }
  return new RegExp(parts.join("|"), "giu");
}

function readLines(values: SystemValues, redactions: Redactions): SystemLines {
  const pattern = removalPattern(redactions);
  const remove = (value: string) => value.replace(pattern, REMOVED);
  const text = (value: string | null) =>
    value === null ? UNKNOWN : remove(value);
  return {
    appVersion: text(values.appVersion),
    operatingSystem: text(values.operatingSystem),
    architecture: text(values.architecture),
    graphicsRenderer: values.graphicsAvailable
      ? text(values.graphicsRenderer)
      : NOT_AVAILABLE,
    displayServer: text(values.displayServer),
    agentKinds: values.agentKinds?.map(remove) ?? null,
  };
}

function agentKindsValue(kinds: string[] | null): string {
  if (kinds === null) return NOT_AVAILABLE;
  return kinds.length === 0 ? NONE : kinds.join(KIND_SEPARATOR);
}

function titleOf(request: ReportRequest): string {
  return request.reason ? `${request.name}: ${request.reason}` : request.name;
}

function bodyOf(request: ReportRequest, lines: SystemLines): string {
  const context = [CONTEXT_HEADING, `Error: ${request.name}`];
  if (request.reason) context.push(`Reason: ${request.reason}`);
  const details = [
    DETAILS_HEADING,
    `- App version: ${lines.appVersion}`,
    `- Operating system: ${lines.operatingSystem}`,
    `- Architecture: ${lines.architecture}`,
    `- Graphics renderer: ${lines.graphicsRenderer}`,
    `- Display server: ${lines.displayServer}`,
    `- Agent kinds: ${agentKindsValue(lines.agentKinds)}`,
  ];
  const checklist = [CHECKLIST_HEADING, ...CHECKLIST_PROMPTS];
  return [context, details, checklist]
    .map((section) => section.join("\n"))
    .join(`\n\n${SECTION_SEPARATOR}\n\n`);
}

function assemble(request: ReportRequest, lines: SystemLines): Issue {
  const title = titleOf(request);
  const body = bodyOf(request, lines);
  const address = `${NEW_ISSUE_ADDRESS}&title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`;
  return { title, body, text: `${title}\n\n${body}`, address };
}

function withinLimits(issue: Issue): boolean {
  return (
    issue.text.length <= MAX_TEXT_LENGTH &&
    issue.address.length <= MAX_ADDRESS_LENGTH
  );
}

/**
 * Builds the issue text from the fixed name, the System values, and nothing
 * else; the error message never enters (0072/FR-005).
 */
export function buildIssue(
  request: ReportRequest,
  values: SystemValues,
  redactions: Redactions,
): Issue {
  const lines = readLines(values, redactions);
  lines.graphicsRenderer = cutTo(lines.graphicsRenderer, MAX_RENDERER_LENGTH);

  let issue = assemble(request, lines);
  if (withinLimits(issue)) return issue;

  lines.operatingSystem = cutTo(
    lines.operatingSystem,
    MAX_OPERATING_SYSTEM_LENGTH,
  );
  issue = assemble(request, lines);
  while (!withinLimits(issue) && lines.agentKinds?.length) {
    lines.agentKinds.pop();
    issue = assemble(request, lines);
  }
  return issue;
}
