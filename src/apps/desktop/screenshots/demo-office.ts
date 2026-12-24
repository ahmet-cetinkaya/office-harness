// SPDX-License-Identifier: AGPL-3.0-or-later

// The demo office of the README screenshots. Every name, folder, and text is
// made up, and every time counts from one fixed instant, so each run draws
// the same pixels.

import type {
  Agent,
  Project,
  Session,
} from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import type {
  NeedsYouItem,
  NeedsYouKind,
} from "../src/modules/needs-you/models/needs-you";
import type { OfficeSeed } from "../e2e/support/mock-core";

/** The instant the page clock shows: 2026-03-02 09:30 UTC. */
export const DEMO_NOW = Date.UTC(2026, 2, 2, 9, 30);

/** The terminal frames carry the agent id as a UUID, so every id is one. */
const ID = {
  maya: "00000000-0000-4000-8000-000000000001",
  ivy: "00000000-0000-4000-8000-000000000002",
  leo: "00000000-0000-4000-8000-000000000003",
  nora: "00000000-0000-4000-8000-000000000004",
  omar: "00000000-0000-4000-8000-000000000005",
  sam: "00000000-0000-4000-8000-000000000006",
  tara: "00000000-0000-4000-8000-000000000007",
  kai: "00000000-0000-4000-8000-000000000008",
} as const;

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;

const minutesAgo = (minutes: number): number => DEMO_NOW - minutes * MINUTE_MS;

const PROJECTS: Project[] = [
  { id: "project-shop", name: "Storefront", folder: "/home/demo/storefront" },
  { id: "project-api", name: "Payments API", folder: "/home/demo/payments" },
];

function demoAgent(
  id: string,
  name: string,
  status: string,
  extra: Partial<Agent>,
): Agent {
  return {
    id,
    name,
    command: "claude",
    working_folder: "/home/demo/storefront",
    project_id: "project-shop",
    machine_id: "demo-machine",
    status,
    created_at: DEMO_NOW - 30 * 24 * HOUR_MS,
    last_line: null,
    ...extra,
  };
}

function task(text: string, minutes: number): Agent["task"] {
  return { text, set_at: minutesAgo(minutes), source: "directive" };
}

export const TERMINAL_AGENT = { id: ID.ivy, name: "Ivy" } as const;
/** An agent with no Needs you item, as opening one clears its item. */
export const DETAILS_AGENT = "Sam";

const AGENTS: Agent[] = [
  demoAgent(ID.maya, "Maya", "working", {
    project_id: null,
    working_folder: "/home/demo",
    task: task("Plan the spring release", 50),
    last_line: "Reading the release checklist",
  }),
  demoAgent(ID.ivy, TERMINAL_AGENT.name, "working", {
    task: task("Build the new checkout page", 40),
    last_line: "Running the checkout tests",
  }),
  demoAgent(ID.leo, "Leo", "waiting_for_input", {
    task: task("Fix the cart total rounding", 25),
    last_line: "Apply this change to cart.ts?",
  }),
  demoAgent(ID.nora, "Nora", "working", {
    command: "codex",
    task: task("Write tests for the coupon rules", 35),
    last_line: "12 of 18 tests pass",
  }),
  demoAgent(ID.omar, "Omar", "asleep", {
    task: task("Update the product images", 180),
    last_line: "Done. 24 images updated.",
  }),
  demoAgent(ID.sam, "Sam", "working", {
    project_id: "project-api",
    working_folder: "/home/demo/payments",
    task: task("Add refunds to the payments API", 45),
    last_line: "Writing the refund handler",
  }),
  demoAgent(ID.tara, "Tara", "failed", {
    project_id: "project-api",
    working_folder: "/home/demo/payments",
    command: "opencode",
    task: task("Migrate the invoices table", 15),
    last_line: "error: the migration check failed",
  }),
  demoAgent(ID.kai, "Kai", "working", {
    project_id: "project-api",
    working_folder: "/home/demo/payments",
    command: "gemini",
    task: task("Review the webhook retries", 20),
    last_line: "Reading webhook.rs",
  }),
];

/** The exit result of the session of an agent whose CLI has ended. */
const EXIT_RESULT_BY_ENDED_STATUS: Record<string, string> = {
  failed: "1",
  asleep: "0",
};

/** The one session of an agent, which started when its task was given. */
function sessionOf(agent: Agent): Session {
  const startedAt = agent.task?.set_at ?? DEMO_NOW;
  const exitResult = EXIT_RESULT_BY_ENDED_STATUS[agent.status] ?? null;
  return {
    id: `session-${agent.id}`,
    agent_id: agent.id,
    cli_session_id: `cli-${agent.id}`,
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: startedAt,
    ended_at: exitResult === null ? null : DEMO_NOW - MINUTE_MS,
    exit_result: exitResult,
    can_continue: true,
  };
}

const SESSIONS: Record<string, Session[]> = Object.fromEntries(
  AGENTS.map((agent) => [agent.id, [sessionOf(agent)]]),
);

const HIERARCHY: HierarchyTree = {
  ceo: { id: ID.maya, role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: "project-shop",
      created_at: 1,
      lead: { id: ID.ivy, role: "lead" },
      members: [
        { id: ID.leo, role: "member" },
        { id: ID.nora, role: "member" },
        { id: ID.omar, role: "member" },
      ],
    },
    {
      id: "team-payments",
      name: "Payments",
      project_id: "project-api",
      created_at: 2,
      lead: { id: ID.sam, role: "lead" },
      members: [
        { id: ID.tara, role: "member" },
        { id: ID.kai, role: "member" },
      ],
    },
  ],
  unassigned: [],
};

function needsYou(
  agentId: string,
  kind: NeedsYouKind,
  minutes: number,
  detail: string | null = null,
): NeedsYouItem {
  const at = minutesAgo(minutes);
  return {
    agent_id: agentId,
    kind,
    detail,
    first_event_at: at,
    latest_at: at,
    origin_notification_id: null,
    report: null,
  };
}

const NEEDS_YOU: NeedsYouItem[] = [
  needsYou(ID.tara, "failed", 12, "the command ended with exit code 1"),
  needsYou(ID.leo, "permission_asked", 4),
  needsYou(ID.maya, "bell", 2),
];

const TERMINAL_TEXT = [
  "> Build the new checkout page",
  "",
  "  I will split the page into three steps: cart, address, and payment.",
  "",
  "  Edited src/checkout/steps.ts (+64 -12)",
  "  Edited src/checkout/payment-form.svelte (+41 -3)",
  "  Added src/checkout/steps.test.ts (+88)",
  "",
  "  Running the checkout tests",
  "  ✓ shows the cart step first",
  "  ✓ keeps the address when the person goes back",
  "  ✓ sends the payment once",
  "",
  "  3 passed in 1.2s",
  "",
].join("\r\n");

/** The card that the picture of the Tasks view shows open. */
export const OPEN_CARD_TITLE = "Checkout in three steps";

export const DEMO_OFFICE: OfficeSeed = {
  agents: AGENTS,
  projects: PROJECTS,
  hierarchy: HIERARCHY,
  needsYou: NEEDS_YOU,
  sessions: SESSIONS,
  snapshots: { [ID.ivy]: TERMINAL_TEXT },
  board: [
    {
      title: OPEN_CARD_TITLE,
      note: "Split the checkout into **cart**, **address**, and **payment**.\n\n- Show the cart step first\n- Keep the address when the person goes back\n- Show the total on each step",
      status: "doing",
      projectId: "project-shop",
      assigneeId: ID.ivy,
      createdAt: minutesAgo(26 * 60),
      changedAt: minutesAgo(8),
      comments: [
        {
          text: "The payment step sends the order once. The tests pass.",
          authorId: ID.ivy,
          authorName: "Ivy",
          createdAt: minutesAgo(14),
        },
        {
          text: "Good. Show the total on each step too.",
          createdAt: minutesAgo(8),
        },
      ],
      activity: [
        { kind: "created", at: minutesAgo(26 * 60) },
        {
          kind: "status",
          oldValue: "todo",
          newValue: "doing",
          actorName: "Ivy",
          at: minutesAgo(40),
        },
      ],
      attachments: [
        {
          name: "checkout-steps.md",
          text: "# Checkout steps\n\n1. Cart\n2. Address\n3. Payment\n",
          authorName: "Ivy",
          createdAt: minutesAgo(15),
        },
      ],
    },
    {
      title: "Cart total rounding",
      status: "blocked",
      projectId: "project-shop",
      assigneeId: ID.leo,
    },
    {
      title: "Coupon rule tests",
      status: "doing",
      projectId: "project-shop",
      assigneeId: ID.nora,
    },
    {
      title: "Refunds endpoint",
      status: "doing",
      projectId: "project-api",
      assigneeId: ID.sam,
    },
    {
      title: "Invoices table migration",
      status: "todo",
      projectId: "project-api",
      assigneeId: ID.tara,
    },
    {
      title: "Spring release notes",
      status: "todo",
      assigneeId: ID.maya,
    },
    {
      title: "Product images",
      status: "done",
      projectId: "project-shop",
      assigneeId: ID.omar,
    },
  ],
};
