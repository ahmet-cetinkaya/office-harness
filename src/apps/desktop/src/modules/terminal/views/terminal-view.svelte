<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { readText, writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { FitAddon } from "@xterm/addon-fit";
  import { WebglAddon } from "@xterm/addon-webgl";
  import { Terminal } from "@xterm/xterm";
  import "@xterm/xterm/css/xterm.css";
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    bindingOf,
    isMacPlatform,
    loadShortcuts,
    pressedAppShortcut,
    pressesKind,
    shortcutState,
    terminalKeyAction,
    type SelectionMove,
    type TerminalKeyAction,
  } from "../../../core/shortcuts";
  import { ASLEEP_STATUS, WakePanel, type SleepController } from "../../sleep";
  import { createInputQueue } from "../services/input-queue";
  import {
    binaryBytes,
    filterEmittedData,
    textBytes,
    type TerminalFrame,
  } from "../services/terminal";
  import {
    MINIMUM_CONTRAST_RATIO,
    terminalThemeFor,
  } from "../models/terminal-theme";
  import { terminalFeedFor } from "../services/terminal-feed";
  import {
    loadAppearance,
    terminalAppearance,
  } from "../services/appearance-store";
  import {
    movedPosition,
    selectionRange,
    type SelectionGrid,
  } from "../services/keyboard-selection";

  interface Props {
    client: CoreClient;
    agentId: string;
    agentName: string;
    /** A stopped agent shows the output of its last session and takes no input. */
    isRunning: boolean;
    /** The agent status; "asleep" adds the wake panel and the Enter key (0018). */
    status?: string;
    /** Wakes an asleep agent; without it the view has no wake. */
    sleep?: SleepController;
    /** False keeps the keyboard focus where it is when the terminal attaches. */
    shouldFocus?: boolean;
    /** Why the last start failed, for an agent that has no terminal yet. */
    failedStartReason?: string | null;
    /** Starts the agent; without it an agent that never ran has no Start here. */
    onstart?: () => void;
    /** True while the office works on another request; Start waits then. */
    isBusy?: boolean;
  }

  let {
    client,
    agentId,
    agentName,
    isRunning,
    status,
    sleep,
    shouldFocus = true,
    failedStartReason = null,
    onstart,
    isBusy = false,
  }: Props = $props();

  const RESIZE_DEBOUNCE_MS = 100;
  const SCROLLBACK_LINES = 10_000;
  // The shell sets this on the root from the system theme.
  const LIGHT_THEME = "light";
  const HELP_ID = "terminal-help";
  /** The answer to an attach when a stopped agent has no saved output. */
  const NOT_FOUND = "not_found";
  const FUNCTION_KEY = /^F\d{1,2}$/;
  const ALTERNATE_BUFFER = "alternate";
  const CLIPBOARD_PROBLEM =
    "The clipboard could not be used. The system refused it or has none.";

  let host: HTMLDivElement;
  let hasShortcuts = $state(false);
  const focusLabel = $derived(
    bindingOf("focus", $shortcutState.bindings)?.label ?? "",
  );
  let hasDroppedOutput = $state(false);
  let problem = $state<string | null>(null);
  /** True when the agent is stopped and has no session to show yet. */
  let hasNeverRun = $state(false);
  const isAsleep = $derived(status === ASLEEP_STATUS && sleep !== undefined);
  let terminalInput = $state<HTMLTextAreaElement | null>(null);

  $effect(() => {
    terminalInput?.setAttribute("aria-label", `Terminal of ${agentName}`);
    terminalInput?.setAttribute("aria-describedby", HELP_ID);
  });

  onMount(() => {
    const root = document.documentElement;
    const isLightTheme = () => root.dataset.theme === LIGHT_THEME;
    // xterm cannot read a CSS variable, so it gets the resolved stack.
    const monoFont = getComputedStyle(root).getPropertyValue("--font-mono");
    const isMac = isMacPlatform();
    const terminal = new Terminal({
      theme: terminalThemeFor(isLightTheme()),
      minimumContrastRatio: MINIMUM_CONTRAST_RATIO,
      scrollback: SCROLLBACK_LINES,
      // Puts the screen text in the page for screen readers.
      screenReaderMode: true,
      disableStdin: !isRunning,
    });
    // A wake turns the same view from stopped to running.
    $effect(() => {
      terminal.options.disableStdin = !isRunning;
    });
    // A saved appearance applies to the open terminal at once (0038/FR-003);
    // the fit sends the new rows and columns to the agent.
    $effect(() => {
      const { fontFamily, fontSize, lineHeight, cursorStyle } =
        $terminalAppearance;
      terminal.options.fontFamily =
        fontFamily === "" ? monoFont : `${fontFamily}, ${monoFont}`;
      terminal.options.fontSize = fontSize;
      terminal.options.lineHeight = lineHeight;
      terminal.options.cursorStyle = cursorStyle;
      scheduleFit();
    });
    const showScheme = () => {
      terminal.options.theme = terminalThemeFor(isLightTheme());
    };
    const themeObserver = new MutationObserver(showScheme);
    themeObserver.observe(root, {
      attributes: true,
      attributeFilter: ["data-theme"],
    });
    const fit = new FitAddon();
    let isDisposed = false;
    let isTypingKey = false;
    // The server refuses a resize before the attach, which sends the size.
    let isAttached = false;
    // Output that comes before the snapshot belongs to the screen it replaces.
    let hasSnapshot = false;
    let stopListening = () => {};
    let resizeTimer: ReturnType<typeof setTimeout> | undefined;
    /** The fixed and the moving end of the keyboard selection (0038/FR-005). */
    let keyboardSelection: { anchor: number; focus: number } | null = null;
    let isSelectingByKeyboard = false;

    function report(request: Promise<unknown>): void {
      request.catch((failure: unknown) => {
        problem = toCoreRequestError(failure).message;
      });
    }

    function showAttachFailure(failure: unknown): void {
      const error = toCoreRequestError(failure);
      // A stopped agent that never ran has no output to show; that is a
      // state, not a fault of the terminal.
      if (!isRunning && error.code === NOT_FOUND) {
        hasNeverRun = true;
        return;
      }
      problem = error.message;
    }

    const input = createInputQueue(
      (encoded) =>
        client.sendRequest("terminal.input", {
          agent_id: agentId,
          data: encoded,
        }),
      (failure) => {
        problem = toCoreRequestError(failure).message;
      },
    );

    function isEditable(element: Element | null): boolean {
      return (
        element instanceof HTMLElement &&
        (element.matches("input, textarea, select") ||
          element.isContentEditable)
      );
    }

    function requestResize(cols: number, rows: number): void {
      // The server has no terminal to resize for an agent that is not running.
      if (!isRunning) return;
      report(
        client.sendRequest("terminal.resize", {
          agent_id: agentId,
          cols,
          rows,
        }),
      );
    }

    function showFrame(frame: TerminalFrame): void {
      if (frame.kind === "dropped") {
        hasDroppedOutput = true;
        return;
      }
      if (frame.kind === "snapshot") {
        terminal.reset();
        hasSnapshot = true;
      } else if (!hasSnapshot) {
        return;
      }
      terminal.write(frame.payload);
    }

    function selectionGrid(): SelectionGrid {
      const buffer = terminal.buffer.active;
      return {
        columns: terminal.cols,
        rowCount: buffer.length,
        lineText: (row) => buffer.getLine(row)?.translateToString() ?? "",
      };
    }

    function moveSelection(move: SelectionMove): void {
      const buffer = terminal.buffer.active;
      const cursor = (buffer.baseY + buffer.cursorY) * terminal.cols;
      const start = keyboardSelection ?? {
        anchor: cursor + buffer.cursorX,
        focus: cursor + buffer.cursorX,
      };
      const focus = movedPosition(start.focus, move, selectionGrid());
      const range = selectionRange(start.anchor, focus, terminal.cols);
      isSelectingByKeyboard = true;
      if (range === null) {
        terminal.clearSelection();
      } else {
        terminal.select(range.column, range.row, range.length);
      }
      isSelectingByKeyboard = false;
      keyboardSelection = { anchor: start.anchor, focus };
    }

    function copySelection(): void {
      if (!terminal.hasSelection()) return;
      writeText(terminal.getSelection()).catch(
        () => (problem = CLIPBOARD_PROBLEM),
      );
    }

    function pasteClipboard(): void {
      readText().then(
        (text) => {
          // paste() emits the text at once; it is typed, not a reply.
          isTypingKey = true;
          try {
            terminal.paste(text);
          } finally {
            isTypingKey = false;
          }
        },
        () => (problem = CLIPBOARD_PROBLEM),
      );
    }

    /** False for a key that goes to the program as xterm.js sends it. */
    function takesEditKey(action: TerminalKeyAction): boolean {
      // A full-screen program reads Shift with the arrows itself (0038/FR-007).
      if (action.kind !== "select") return true;
      return terminal.buffer.active.type !== ALTERNATE_BUFFER;
    }

    function runEditKey(action: TerminalKeyAction): void {
      switch (action.kind) {
        case "send":
          if (isRunning) input.push(textBytes(action.sequence));
          return;
        case "select":
          moveSelection(action.move);
          return;
        case "copy":
          copySelection();
          return;
        case "paste":
          if (isRunning) pasteClipboard();
          return;
        case "select_all":
          terminal.selectAll();
          return;
      }
    }

    // The keys that do not reach the agent (0003, 0001/FR-017 modified):
    // the focus shortcut, and the app shortcut table the panel listens on.
    function handleKey(event: KeyboardEvent): boolean {
      if (pressesKind(event, "focus")) {
        if (event.type === "keydown") {
          // The webview would otherwise run its own action for the key,
          // such as the developer tools on F12. The window moves the focus.
          event.preventDefault();
        }
        return false;
      }
      if (pressedAppShortcut(event) !== null) {
        if (event.type === "keydown") {
          // The webview would otherwise run its own action for an F-key,
          // and xterm.js would send the key's sequence to the CLI.
          event.preventDefault();
        }
        // Returning false keeps the sequence out of the terminal and lets
        // the keydown bubble to the panel's app-level handler.
        return false;
      }
      // Enter is the one key of an asleep agent that does something: it
      // wakes the agent. Every other key stays in the app, and no CLI runs.
      if (isAsleep && event.key === "Enter") {
        if (event.type === "keydown") {
          event.preventDefault();
          void sleep?.wake(agentId);
        }
        return false;
      }
      // The text-edit keys of 0038: a line-editor sequence or a view action.
      const editAction = terminalKeyAction(event, isMac);
      if (editAction !== null && takesEditKey(editAction)) {
        if (event.type === "keydown") {
          // The webview would otherwise run its own copy, paste, or select all.
          event.preventDefault();
          runEditKey(editAction);
        }
        return false;
      }
      // A stopped terminal takes no input, so Tab must reach the browser and
      // move focus on. xterm.js would otherwise cancel it.
      if (!isRunning && event.key === "Tab") return false;
      // The webview would otherwise move focus on Tab and open its own
      // function-key actions. xterm.js still sends the key's sequence.
      if (
        isRunning &&
        event.type === "keydown" &&
        (event.key === "Tab" || FUNCTION_KEY.test(event.key))
      ) {
        event.preventDefault();
      }
      // xterm.js emits a keystroke's data inside this call. Only data that
      // comes later is an automatic reply, which dropQueryReplies removes.
      isTypingKey = true;
      queueMicrotask(() => (isTypingKey = false));
      return true;
    }

    function loadRenderer(): void {
      // Headless automation gets xterm's DOM renderer, which draws text that
      // tests and screenshots can see; WebGL draws an empty canvas there.
      if (navigator.webdriver) return;
      try {
        const webgl = new WebglAddon();
        webgl.onContextLoss(() => webgl.dispose());
        terminal.loadAddon(webgl);
      } catch {
        // Without WebGL the default renderer stays, which is fine.
      }
    }

    function scheduleFit(): void {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(() => fit.fit(), RESIZE_DEBOUNCE_MS);
    }

    async function attach(): Promise<void> {
      await Promise.all([loadShortcuts(client), loadAppearance(client)]);
      hasShortcuts = true;
      const release = await terminalFeedFor(client).subscribe(
        agentId,
        showFrame,
      );
      if (isDisposed) {
        release();
        return;
      }
      stopListening = release;
      fit.fit();
      const { cols, rows } = terminal;
      await client.sendRequest("terminal.attach", {
        agent_id: agentId,
        cols,
        rows,
      });
      isAttached = true;
      // A resize during the attach had nowhere to go, so send the final size.
      if (terminal.cols !== cols || terminal.rows !== rows) {
        requestResize(terminal.cols, terminal.rows);
      }
      if (shouldFocus && isRunning && !isEditable(document.activeElement)) {
        terminal.focus();
      }
    }

    terminal.loadAddon(fit);
    terminal.open(host);
    terminalInput = terminal.textarea ?? null;
    loadRenderer();
    terminal.attachCustomKeyEventHandler(handleKey);
    terminal.onData((text) => {
      const forwarded = filterEmittedData(text, isTypingKey);
      if (forwarded !== "") input.push(textBytes(forwarded));
    });
    terminal.onBinary((text) => input.push(binaryBytes(text)));
    // A mouse selection, or xterm.js clearing the selection, ends the
    // keyboard selection; the next selection key starts at the cursor.
    terminal.onSelectionChange(() => {
      if (!isSelectingByKeyboard) keyboardSelection = null;
    });
    terminal.onResize(({ cols, rows }) => {
      if (isAttached) requestResize(cols, rows);
    });
    const observer = new ResizeObserver(scheduleFit);
    observer.observe(host);
    attach().catch(showAttachFailure);

    return () => {
      isDisposed = true;
      terminalInput = null;
      themeObserver.disconnect();
      clearTimeout(resizeTimer);
      observer.disconnect();
      stopListening();
      // The server detaches a client that is gone, so a failure here is moot.
      client
        .sendRequest("terminal.detach", { agent_id: agentId })
        .catch(() => {});
      terminal.dispose();
    };
  });
</script>

<section aria-label="Terminal" class="flex min-h-0 flex-1 flex-col">
  <h3 class="sr-only">Terminal</h3>
  {#if sleep !== undefined}
    <WakePanel controller={sleep} {agentId} {isAsleep} />
  {/if}
  {#if hasDroppedOutput}
    <p
      role="status"
      class="rounded-md border border-line bg-s1 p-3 text-sm text-fg"
    >
      <strong>Some output was dropped.</strong>
      The terminal fell behind, so older output is missing from the screen.
    </p>
  {/if}
  {#if problem !== null}
    <FailureMessage lead="The terminal has a problem." message={problem} />
  {/if}
  <div
    role="group"
    aria-label={`Live terminal of ${agentName}`}
    class="relative min-h-96 flex-1 overflow-hidden bg-term"
  >
    <!-- The fit counts the rows from the height of the host, padding included.
      So the host fills the box out of the flow, where its rows cannot hold the
      box at an old height, and keeps no padding above or below them. -->
    <div bind:this={host} class="absolute inset-x-0 inset-y-2.5 px-3"></div>
  </div>
  <!-- One muted line under the terminal, so the terminal gets the height. -->
  <p
    id={HELP_ID}
    class="border-t border-hair px-3 py-1.5 text-xs wrap-break-word text-mut"
  >
    {#if isAsleep}
      The agent is asleep. The terminal shows the output of its last session.
    {:else if !isRunning && hasNeverRun}
      {failedStartReason === null
        ? "The agent has not run yet. Start it to see its terminal."
        : `The last start failed: ${failedStartReason}`}
      {#if onstart !== undefined}
        <Button size="compact" disabled={isBusy} onclick={onstart}
          >Start agent</Button
        >
      {/if}
    {:else if !isRunning}
      The agent is stopped. The terminal shows the output of its last session.
    {:else if hasShortcuts}
      Typing goes to <strong class="text-fg">{agentName}</strong>. Every key
      goes to the agent except the app shortcuts;
      <kbd
        class="rounded-[3px] border border-line px-1 font-mono font-medium text-fg"
        >{focusLabel}</kbd
      > returns to the app.
    {:else}
      Opening the terminal.
    {/if}
  </p>
</section>
