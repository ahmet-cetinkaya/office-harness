<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    changerText,
    COLUMNS,
    initialsOf,
    timeLook,
    type Card,
    type CardEdit,
    type CardStatus,
  } from "../models/board";
  import { NO_LINK } from "../models/page-draft";
  import CardPropertySelect from "./card-property-select.svelte";

  interface Named {
    id: string;
    name: string;
  }

  interface Props {
    card: Card;
    projects: Named[];
    agents: Named[];
    /** The current names of the card's project and assignee, as text. */
    projectName: string | null;
    assigneeName: string | null;
    /** Sends one changed field; answers whether the office kept it. */
    onchange: (version: number, edit: CardEdit) => Promise<boolean>;
    /** The id of the message that refuses a field, when one does. */
    errorId: (field: string) => string | undefined;
  }

  let {
    card,
    projects,
    agents,
    projectName,
    assigneeName,
    onchange,
    errorId,
  }: Props = $props();

  const NOT_KNOWN_TEXT = "Not known";
  const ICONS = {
    Status: "M10 3.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13Z",
    Assignee:
      "M10 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM4 17c.8-3 3-4.5 6-4.5s5.2 1.5 6 4.5",
    Project: "M3 6h5l2 2h7v8H3Z",
    "Last changed": "M10 6v4l3 2M10 3.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13Z",
    Created: "M4 5h12v11H4ZM4 9h12M7 3v4M13 3v4",
  };

  const STATUS_DOT: Record<CardStatus, string> = {
    todo: "border-mut",
    doing: "border-pri bg-pri",
    blocked: "border-acc bg-acc",
    done: "border-ok bg-ok",
  };

  const statusOptions = COLUMNS.map((column) => ({
    value: column.status,
    label: column.label,
  }));
  const projectOptions = $derived([
    { value: NO_LINK, label: "No project" },
    ...projects.map((item) => ({ value: item.id, label: item.name })),
  ]);
  const assigneeOptions = $derived([
    { value: NO_LINK, label: "No assignee" },
    ...agents.map((item) => ({ value: item.id, label: item.name })),
  ]);
  type Option = { value: string; label: string };
  // A link to an archived agent, or to one that left the list, is still shown
  // by the name that the card has for it.
  const withCurrent = (
    options: Option[],
    id: string | null,
    name: string | null,
  ): Option[] =>
    id === null || name === null || options.some((item) => item.value === id)
      ? options
      : [...options, { value: id, label: name }];
  const linkValue = (id: string | null, name: string | null): string =>
    id === null || name === null ? NO_LINK : id;
  const linkOf = (value: string): string | null =>
    value === NO_LINK ? null : value;

  const changed = $derived(timeLook(card.changedAt, Date.now()));
  const created = $derived(timeLook(card.createdAt, Date.now()));
</script>

{#snippet name(label: keyof typeof ICONS)}
  <dt class="flex items-center gap-2 text-mut">
    <svg
      aria-hidden="true"
      viewBox="0 0 20 20"
      class="size-4 shrink-0 fill-none stroke-current stroke-[1.5]"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d={ICONS[label]} />
    </svg>
    {label}
  </dt>
{/snippet}

<dl
  class="grid grid-cols-[128px_minmax(0,1fr)] items-center gap-y-0.5 text-ui max-[500px]:grid-cols-[112px_minmax(0,1fr)]"
>
  {@render name("Status")}
  <dd class="text-fg">
    <div class="flex items-center gap-1">
      <span
        aria-hidden="true"
        class="ml-2 size-2 shrink-0 rounded-full border-2 {STATUS_DOT[
          card.status
        ]}"
      ></span>
      <CardPropertySelect
        label="Status"
        value={card.status}
        options={statusOptions}
        onchoose={(status) =>
          onchange(card.version, { status: status as CardStatus })}
      />
    </div>
  </dd>
  {@render name("Assignee")}
  <dd class="text-fg">
    <div class="flex items-center gap-1">
      {#if assigneeName !== null}
        <span
          aria-hidden="true"
          class="ml-1 grid size-5 shrink-0 place-items-center rounded-full bg-pri text-[9px] font-bold text-pri-ink"
          >{initialsOf(assigneeName)}</span
        >
      {/if}
      <CardPropertySelect
        label="Assignee"
        errorId={errorId("assignee_id")}
        value={linkValue(card.assigneeId, assigneeName)}
        options={withCurrent(assigneeOptions, card.assigneeId, assigneeName)}
        onchoose={(id) => onchange(card.version, { assigneeId: linkOf(id) })}
      />
    </div>
  </dd>
  {@render name("Project")}
  <dd class="text-fg">
    <CardPropertySelect
      label="Project"
      errorId={errorId("project_id")}
      value={linkValue(card.projectId, projectName)}
      options={withCurrent(projectOptions, card.projectId, projectName)}
      onchoose={(id) => onchange(card.version, { projectId: linkOf(id) })}
    />
  </dd>
  {@render name("Last changed")}
  <dd class="min-h-7 px-2 py-1 [overflow-wrap:anywhere] text-fg">
    {changerText(card.changer)}{#if changed !== null}, <time
        datetime={changed.iso}
        title={changed.full}>{changed.relative}</time
      >{/if}
  </dd>
  {@render name("Created")}
  <dd class="min-h-7 px-2 py-1 text-fg">
    {#if created === null}
      {NOT_KNOWN_TEXT}
    {:else}
      <time datetime={created.iso} title={created.full}>{created.relative}</time
      >
    {/if}
  </dd>
</dl>
