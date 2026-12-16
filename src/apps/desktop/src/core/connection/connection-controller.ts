// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  CORE_UNAVAILABLE,
  CoreRequestError,
  NOT_CONNECTED,
  toCoreRequestError,
  type ConnectionState,
  type CoreClient,
} from "../api";

export const RESTART_SERVER_REQUEST = "server.restart";

/** What the user asked the app to do about the server, and how it went. */
export type ActionProgress =
  | { phase: "idle" }
  | { phase: "running" }
  | { phase: "failed"; message: string };

export interface ConnectionSnapshot {
  state: ConnectionState;
  action: ActionProgress;
  /** Set when the core cannot be reached at all, for example in a browser. */
  coreError: string | null;
}

const IDLE: ActionProgress = { phase: "idle" };

/** How long a restart waits for the old server to go away before it gives up. */
const SERVER_STOP_WAIT_MS = 30_000;
const SERVER_DID_NOT_STOP =
  "The server did not stop. Stop the server program yourself, then reopen the app.";

export function createConnectionController(
  client: CoreClient,
  onChange: (snapshot: ConnectionSnapshot) => void,
  serverStopWaitMs: number = SERVER_STOP_WAIT_MS,
) {
  let snapshot: ConnectionSnapshot = {
    state: { status: "loading" },
    action: IDLE,
    coreError: null,
  };
  /** Set while a restart waits for the old server to go away. */
  let notifyServerGone: (() => void) | null = null;

  function update(changes: Partial<ConnectionSnapshot>): void {
    snapshot = { ...snapshot, ...changes };
    onChange(snapshot);
  }

  /**
   * An action's outcome belongs to the view it was started from. A restart
   * goes on in the next view, so its progress stays when the server is gone.
   */
  function showState(state: ConnectionState): void {
    if (state.status === "not_reachable" && notifyServerGone !== null) {
      notifyServerGone();
      update({ state });
      return;
    }
    update(
      state.status === snapshot.state.status
        ? { state }
        : { state, action: IDLE },
    );
  }

  async function runAction(
    work: () => Promise<void>,
    describeFailure: (code: string, message: string) => string | null,
  ): Promise<void> {
    update({ action: { phase: "running" } });
    try {
      await work();
      update({ action: IDLE });
    } catch (rejection) {
      const { code, message } = toCoreRequestError(rejection);
      const failure = describeFailure(code, message);
      update({
        action: failure === null ? IDLE : { phase: "failed", message: failure },
      });
    }
  }

  /**
   * Resolves once the server is not reachable. A new server cannot start while
   * the old one still holds the office, so the restart waits for it.
   */
  function waitForServerToStop(): Promise<void> {
    if (snapshot.state.status === "not_reachable") return Promise.resolve();
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        notifyServerGone = null;
        reject(new CoreRequestError("restart_timeout", SERVER_DID_NOT_STOP));
      }, serverStopWaitMs);
      notifyServerGone = () => {
        clearTimeout(timer);
        notifyServerGone = null;
        resolve();
      };
    });
  }

  /**
   * The server closes the connection as it restarts, so "not connected"
   * after the request went out means that the restart began.
   */
  async function askServerToStop(): Promise<void> {
    try {
      await client.sendRequest(RESTART_SERVER_REQUEST);
    } catch (rejection) {
      if (toCoreRequestError(rejection).code !== NOT_CONNECTED) throw rejection;
    }
  }

  return {
    async start(): Promise<void> {
      try {
        await client.watchConnection(showState);
      } catch (rejection) {
        update({ coreError: toCoreRequestError(rejection).message });
      }
    },

    startServer: () =>
      runAction(
        () => client.startServer(),
        (_code, message) => message,
      ),

    /** A restart is a stop and then a start (0048). */
    restartServer: () =>
      runAction(
        async () => {
          await askServerToStop();
          await waitForServerToStop();
          await client.startServer();
        },
        (_code, message) => message,
      ),

    async retry(): Promise<void> {
      try {
        await client.retryConnection();
      } catch (rejection) {
        const { code, message } = toCoreRequestError(rejection);
        if (code === CORE_UNAVAILABLE) update({ coreError: message });
      }
    },
  };
}

export type ConnectionController = ReturnType<
  typeof createConnectionController
>;
