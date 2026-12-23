// SPDX-License-Identifier: AGPL-3.0-or-later

import { toCoreRequestError } from "../../../core/api";
import {
  DEFAULT_CHANGES_CHOICE,
  type BranchComparison,
  type ChangesChoice,
} from "../models/branch-compare";
import {
  decodeContent,
  hasInvalidName,
  hasStartedPart,
  isFolderEntry,
  LINK_BROKEN_TEXT,
  LINK_OUTSIDE_TEXT,
  NAME_NOT_UTF8_TEXT,
  NOT_A_FILE_TEXT,
  parseDiff,
  ROOT_PATH,
  type ChangedFile,
  type Commit,
  type CommitDetail,
  type DiffLine,
  type DiffTarget,
  type FileDiff,
  type FileEntry,
} from "../models/file-view";
import {
  createLiveLoop,
  isSameDiff,
  mergeChangedFiles,
  mergeComparison,
  MIN_LIVE_DELAY_MS,
} from "../models/live-load";
import type { FileViewService } from "../services/file-view-service";

const REQUEST_FAILED = "The office did not answer.";

export type FileViewTab = "files" | "changes" | "history";
export type Phase = "loading" | "ready" | "empty" | "failed";

export interface FolderState {
  phase: Phase;
  entries: FileEntry[];
  more: number;
  failure: string | null;
}

/** An entry that the view never asks the office for, with the notice it shows. */
export interface ViewedFile {
  path: string;
  message: string;
}

/** The diff on show, in the Changes part or in an opened commit. */
export interface ViewedDiff {
  target: DiffTarget;
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  diff: FileDiff | null;
  lines: DiffLine[];
  revealed: boolean;
}

export interface OpenedCommit {
  id: string;
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  detail: CommitDetail | null;
  selectedPath: string | null;
}

interface FilesPart {
  folders: Record<string, FolderState>;
  expanded: Record<string, boolean>;
  selectedPath: string | null;
  viewed: ViewedFile | null;
  readAt: number | null;
}

interface ChangesPart {
  phase: Phase;
  failure: string | null;
  repository: boolean;
  files: ChangedFile[];
  more: number;
  /** The full id of the last commit, which the old side of the open diff counts in. */
  head: string | null;
  selectedPath: string | null;
  viewedDiff: ViewedDiff | null;
  readAt: number | null;
}

/** The "Against base" half of the Changes part (0062). */
interface ComparisonPart {
  phase: "loading" | "ready" | "failed";
  failure: string | null;
  answer: BranchComparison | null;
  selectedPath: string | null;
  viewedDiff: ViewedDiff | null;
  readAt: number | null;
}

interface HistoryPart {
  phase: Phase;
  failure: string | null;
  repository: boolean;
  commits: Commit[];
  hasMore: boolean;
  isLoadingMore: boolean;
  moreFailure: string | null;
  opened: OpenedCommit | null;
  viewedDiff: ViewedDiff | null;
  readAt: number | null;
}

function describe(rejection: unknown): string {
  return toCoreRequestError(rejection).message || REQUEST_FAILED;
}

function loadingFolder(): FolderState {
  return { phase: "loading", entries: [], more: 0, failure: null };
}

function emptyFilesPart(): FilesPart {
  return {
    folders: {},
    expanded: {},
    selectedPath: null,
    viewed: null,
    readAt: null,
  };
}

function emptyChangesPart(): ChangesPart {
  return {
    phase: "loading",
    failure: null,
    repository: true,
    files: [],
    more: 0,
    head: null,
    selectedPath: null,
    viewedDiff: null,
    readAt: null,
  };
}

function emptyComparisonPart(): ComparisonPart {
  return {
    phase: "loading",
    failure: null,
    answer: null,
    selectedPath: null,
    viewedDiff: null,
    readAt: null,
  };
}

function emptyHistoryPart(): HistoryPart {
  return {
    phase: "loading",
    failure: null,
    repository: true,
    commits: [],
    hasMore: false,
    isLoadingMore: false,
    moreFailure: null,
    opened: null,
    viewedDiff: null,
    readAt: null,
  };
}

/** What the office is not asked for: a link that leaves the folder, or a special file. */
function noticeFor(entry: FileEntry): string | null {
  if (hasInvalidName(entry.name)) return NAME_NOT_UTF8_TEXT;
  if (entry.kind === "other") return NOT_A_FILE_TEXT;
  if (entry.kind !== "link") return null;
  if (entry.target === "outside") return LINK_OUTSIDE_TEXT;
  if (entry.target === "broken") return LINK_BROKEN_TEXT;
  return entry.target === "other" ? NOT_A_FILE_TEXT : null;
}

/**
 * What the file view of one agent shows and loads (D10). Every part loads when
 * it is first shown. A file opens in a tab of the window through `onopenfile`
 * (0039). A reveal of a diff lives in the viewed diff only, so every open, tab
 * switch, and refresh drops it (0016/FR-004). An answer that comes after the
 * view moved on is dropped by the counters below.
 */
export function createFileViewState(
  service: FileViewService,
  agentId: string,
  onopenfile: (path: string) => void,
  hasOwnWorktree: boolean,
) {
  const view = $state({
    tab: "files" as FileViewTab,
    root: null as string | null,
    files: emptyFilesPart(),
    choice: DEFAULT_CHANGES_CHOICE as ChangesChoice,
    changes: emptyChangesPart(),
    comparison: emptyComparisonPart(),
    history: emptyHistoryPart(),
    /** The wait before the next live load, and whether a line selection holds the loads. */
    liveDelayMs: MIN_LIVE_DELAY_MS,
    isLivePaused: false,
  });
  let loadGeneration = 0;
  let diffRequest = 0;
  let changesRequest = 0;
  let comparisonRequest = 0;
  let commitRequest = 0;
  const startedTabs: Record<FileViewTab, boolean> = {
    files: false,
    changes: false,
    history: false,
  };

  async function loadFolder(path: string): Promise<void> {
    const generation = loadGeneration;
    view.files.folders[path] = loadingFolder();
    try {
      const list = await service.list(agentId, path);
      if (generation !== loadGeneration) return;
      view.files.folders[path] = {
        phase: list.entries.length === 0 ? "empty" : "ready",
        entries: list.entries,
        more: list.more,
        failure: null,
      };
      if (path === ROOT_PATH) {
        view.root = list.root;
        view.files.readAt = list.read_at;
      }
    } catch (rejection) {
      if (generation !== loadGeneration) return;
      view.files.folders[path] = {
        phase: "failed",
        entries: [],
        more: 0,
        failure: describe(rejection),
      };
    }
  }

  async function loadChanges(): Promise<void> {
    const request = ++changesRequest;
    const startedAt = Date.now();
    view.changes = emptyChangesPart();
    try {
      const set = await service.changes(agentId);
      if (request !== changesRequest) return;
      view.changes = {
        ...emptyChangesPart(),
        phase: set.files.length === 0 ? "empty" : "ready",
        repository: set.repository,
        files: set.files,
        more: set.more,
        head: set.head,
        readAt: set.read_at,
      };
    } catch (rejection) {
      if (request !== changesRequest) return;
      view.changes.phase = "failed";
      view.changes.failure = describe(rejection);
    }
    live.noteLoadEnded(Date.now() - startedAt);
  }

  async function loadComparison(): Promise<void> {
    const request = ++comparisonRequest;
    const startedAt = Date.now();
    view.comparison = emptyComparisonPart();
    try {
      const answer = await service.compare(agentId);
      if (request !== comparisonRequest) return;
      view.comparison = {
        ...emptyComparisonPart(),
        phase: "ready",
        answer,
        readAt: answer.read_at,
      };
    } catch (rejection) {
      if (request !== comparisonRequest) return;
      view.comparison.phase = "failed";
      view.comparison.failure = describe(rejection);
    }
    live.noteLoadEnded(Date.now() - startedAt);
  }

  async function loadHistory(): Promise<void> {
    const generation = loadGeneration;
    view.history = emptyHistoryPart();
    try {
      const page = await service.history(agentId, 0);
      if (generation !== loadGeneration) return;
      view.history = {
        ...emptyHistoryPart(),
        phase: page.commits.length === 0 ? "empty" : "ready",
        repository: page.repository,
        commits: page.commits,
        hasMore: page.more,
        readAt: Date.now(),
      };
    } catch (rejection) {
      if (generation !== loadGeneration) return;
      view.history.phase = "failed";
      view.history.failure = describe(rejection);
    }
  }

  async function showMoreCommits(): Promise<void> {
    if (view.history.isLoadingMore) return;
    const generation = loadGeneration;
    view.history.isLoadingMore = true;
    view.history.moreFailure = null;
    try {
      const page = await service.history(agentId, view.history.commits.length);
      if (generation !== loadGeneration) return;
      view.history.commits.push(...page.commits);
      view.history.hasMore = page.more;
    } catch (rejection) {
      if (generation !== loadGeneration) return;
      view.history.moreFailure = describe(rejection);
    } finally {
      if (generation === loadGeneration) view.history.isLoadingMore = false;
    }
  }

  function startTab(tab: FileViewTab): void {
    if (startedTabs[tab]) return;
    startedTabs[tab] = true;
    if (tab === "files") void loadFolder(ROOT_PATH);
    else if (tab === "changes") void loadChangesChoice();
    else void loadHistory();
  }

  function loadChangesChoice(): Promise<void> {
    return view.choice === "against_base" ? loadComparison() : loadChanges();
  }

  /** The Changes part opens on "Since last commit" each time (0062/FR-001). */
  function resetChoice(): void {
    if (view.choice === DEFAULT_CHANGES_CHOICE) return;
    view.choice = DEFAULT_CHANGES_CHOICE;
    if (startedTabs.changes) void loadChanges();
  }

  /** Drops what the user was reading, and with it every reveal. */
  function clearViewed(): void {
    diffRequest += 1;
    view.files.selectedPath = null;
    view.files.viewed = null;
    view.changes.selectedPath = null;
    view.changes.viewedDiff = null;
    view.comparison.selectedPath = null;
    view.comparison.viewedDiff = null;
    view.history.viewedDiff = null;
    if (view.history.opened !== null) view.history.opened.selectedPath = null;
  }

  /** Only a move from another tab drops what was shown; the open tab keeps it. */
  function showTab(tab: FileViewTab): void {
    if (tab !== view.tab) {
      clearViewed();
      if (tab === "changes") resetChoice();
    }
    view.tab = tab;
    startTab(tab);
  }

  /** A browser that mounts again finds its parts as they were (0091/D3). */
  function startFirstPart(): void {
    if (!hasStartedPart(startedTabs)) showTab("files");
  }

  /**
   * Loads again when the office reads another folder for the agent now, such
   * as after a start in the new folder of its project (0097/FR-002). A read
   * that fails loads again too, so the view shows the reason.
   */
  async function refreshIfMoved(): Promise<void> {
    if (view.root === null) return;
    const list = await service.list(agentId, ROOT_PATH).catch(() => null);
    if (list?.root !== view.root) refresh();
  }

  function refresh(): void {
    const expanded = Object.keys(view.files.expanded).filter(
      (path) => view.files.expanded[path],
    );
    loadGeneration += 1;
    commitRequest += 1;
    changesRequest += 1;
    comparisonRequest += 1;
    clearViewed();
    for (const tab of Object.keys(startedTabs) as FileViewTab[]) {
      startedTabs[tab] = false;
    }
    view.files = emptyFilesPart();
    view.changes = emptyChangesPart();
    view.comparison = emptyComparisonPart();
    view.history = emptyHistoryPart();
    startTab(view.tab);
    if (isLiveWanted) live.start();
    if (view.tab !== "files") return;
    for (const path of expanded) {
      view.files.expanded[path] = true;
      void loadFolder(path);
    }
  }

  function toggleFolder(path: string): void {
    setExpanded(path, !view.files.expanded[path]);
  }

  function setExpanded(path: string, isExpanded: boolean): void {
    view.files.expanded[path] = isExpanded;
    if (isExpanded && view.files.folders[path] === undefined) {
      void loadFolder(path);
    }
  }

  /** Opens a tree entry: a folder shows its entries, anything else shows as a file. */
  function openEntry(path: string, entry: FileEntry): void {
    view.files.selectedPath = path;
    view.files.viewed = null;
    if (isFolderEntry(entry)) {
      toggleFolder(path);
      return;
    }
    const notice = noticeFor(entry);
    if (notice !== null) view.files.viewed = { path, message: notice };
    else onopenfile(path);
  }

  function isAgainstBase(): boolean {
    return view.tab === "changes" && view.choice === "against_base";
  }

  /** The part that shows diffs now: History, Against base, or Since last commit. */
  function diffPart(): HistoryPart | ComparisonPart | ChangesPart {
    if (view.tab === "history") return view.history;
    return isAgainstBase() ? view.comparison : view.changes;
  }

  function readDiff(
    target: DiffTarget,
    reveal: boolean,
    isComparison: boolean,
  ): Promise<FileDiff> {
    return isComparison
      ? service.compareDiff(agentId, target.path, reveal)
      : service.diff(agentId, target, reveal);
  }

  function readyDiff(
    target: DiffTarget,
    diff: FileDiff,
    revealed: boolean,
  ): ViewedDiff {
    return {
      target,
      phase: "ready",
      failure: null,
      diff,
      lines:
        diff.content_base64 === null
          ? []
          : parseDiff(decodeContent(diff.content_base64)),
      revealed,
    };
  }

  async function requestDiff(
    target: DiffTarget,
    reveal: boolean,
  ): Promise<void> {
    const request = ++diffRequest;
    const part = diffPart();
    const isComparison = isAgainstBase();
    part.viewedDiff = {
      target,
      phase: "loading",
      failure: null,
      diff: null,
      lines: [],
      revealed: reveal,
    };
    try {
      const diff = await readDiff(target, reveal, isComparison);
      if (request !== diffRequest) return;
      part.viewedDiff = readyDiff(target, diff, reveal);
    } catch (rejection) {
      if (request !== diffRequest) return;
      part.viewedDiff = {
        target,
        phase: "failed",
        failure: describe(rejection),
        diff: null,
        lines: [],
        revealed: reveal,
      };
    }
  }

  function openChange(file: ChangedFile): void {
    view.changes.selectedPath = file.path;
    void requestDiff(
      { path: file.path, oldPath: file.old_path, commit: null },
      false,
    );
  }

  function openComparisonFile(file: ChangedFile): void {
    view.comparison.selectedPath = file.path;
    void requestDiff(
      { path: file.path, oldPath: file.old_path, commit: null },
      false,
    );
  }

  /** Picks a value of the choice and reads it again, hiding every reveal (0062/FR-004). */
  function chooseChanges(choice: ChangesChoice): void {
    if (choice === "against_base" && !hasOwnWorktree) return;
    clearViewed();
    comparisonRequest += 1;
    view.choice = choice;
    void loadChangesChoice();
  }

  async function openCommit(id: string): Promise<void> {
    const request = ++commitRequest;
    diffRequest += 1;
    view.history.viewedDiff = null;
    view.history.opened = {
      id,
      phase: "loading",
      failure: null,
      detail: null,
      selectedPath: null,
    };
    try {
      const detail = await service.commit(agentId, id);
      if (request !== commitRequest) return;
      view.history.opened = {
        id,
        phase: "ready",
        failure: null,
        detail,
        selectedPath: null,
      };
    } catch (rejection) {
      if (request !== commitRequest) return;
      view.history.opened = {
        id,
        phase: "failed",
        failure: describe(rejection),
        detail: null,
        selectedPath: null,
      };
    }
  }

  function openCommitFile(file: ChangedFile): void {
    const opened = view.history.opened;
    if (opened === null) return;
    opened.selectedPath = file.path;
    void requestDiff(
      { path: file.path, oldPath: file.old_path, commit: opened.id },
      false,
    );
  }

  /** Asks again for the one file or diff on show, with the user's reveal. */
  function revealDiff(): void {
    const part = diffPart();
    if (part.viewedDiff !== null)
      void requestDiff(part.viewedDiff.target, true);
  }

  /** Reads the open diff again with its own reveal; only a changed diff replaces the shown one (0091/A9). */
  async function reloadOpenDiff(
    part: ChangesPart | ComparisonPart,
    isComparison: boolean,
  ): Promise<void> {
    const shown = part.viewedDiff;
    if (shown === null || shown.phase !== "ready") return;
    const request = diffRequest;
    const diff = await readDiff(shown.target, shown.revealed, isComparison);
    if (request !== diffRequest || part.viewedDiff !== shown) return;
    if (isSameDiff(shown.diff, diff)) return;
    part.viewedDiff = readyDiff(shown.target, diff, shown.revealed);
  }

  async function reloadChangedList(): Promise<void> {
    const request = changesRequest;
    const set = await service.changes(agentId);
    if (request !== changesRequest) return;
    const part = view.changes;
    part.files = mergeChangedFiles(part.files, set.files);
    part.phase = set.files.length === 0 ? "empty" : "ready";
    part.failure = null;
    part.repository = set.repository;
    part.more = set.more;
    part.head = set.head;
    part.readAt = set.read_at;
    await reloadOpenDiff(part, false);
  }

  /** Resolves false for a stopped comparison, which waits for Refresh. */
  async function reloadComparison(): Promise<boolean> {
    const request = comparisonRequest;
    const answer = await service.compare(agentId);
    if (request !== comparisonRequest) return true;
    const part = view.comparison;
    part.answer = mergeComparison(part.answer, answer);
    part.phase = "ready";
    part.failure = null;
    part.readAt = answer.read_at;
    await reloadOpenDiff(part, true);
    return answer.state !== "base_missing";
  }

  /**
   * One live load of the Changes part: the list and the open diff, replacing
   * only what differs and dropping no reveal. Resolves false to stop the live
   * loads. A failed live load keeps what shows and says nothing; the next one
   * tries again.
   */
  async function reloadChanges(): Promise<boolean> {
    const part = isAgainstBase() ? view.comparison : view.changes;
    if (view.tab !== "changes" || part.phase === "loading") return true;
    try {
      if (isAgainstBase()) return await reloadComparison();
      await reloadChangedList();
    } catch {
      // The shown list stays; see above.
    }
    return true;
  }

  const live = createLiveLoop({
    load: reloadChanges,
    isPaused: () => view.isLivePaused,
    onDelay: (delayMs) => {
      view.liveDelayMs = delayMs;
    },
  });
  let isLiveWanted = false;

  function startLive(): void {
    isLiveWanted = true;
    live.start();
  }

  function stopLive(): void {
    isLiveWanted = false;
    live.stop();
  }

  /** Held by the line selection of an open diff; its end runs one load at once. */
  function setLivePaused(isPaused: boolean): void {
    view.isLivePaused = isPaused;
    if (!isPaused) live.resume();
  }

  return {
    view,
    canCompare: hasOwnWorktree,
    startLive,
    stopLive,
    setLivePaused,
    reloadChanges,
    showTab,
    startFirstPart,
    refresh,
    refreshIfMoved,
    toggleFolder,
    setExpanded,
    openEntry,
    openChange,
    openComparisonFile,
    chooseChanges,
    openCommit,
    openCommitFile,
    showMoreCommits,
    revealDiff,
  };
}

export type FileViewState = ReturnType<typeof createFileViewState>;
