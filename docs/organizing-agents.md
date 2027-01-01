# Organizing agents

## The agent hierarchy

office-harness can organize the agents of an office as a company. The office has one CEO at the top. Under the CEO are teams. A team has at most one team lead, with its members under the lead. While a team has no lead, its members are under the CEO, or under you when the office has no CEO. An agent without a role stays outside the hierarchy and keeps the behavior described so far.

The "Organization" view shows the office as one tree: the CEO, each project with its teams, each team with its lead (or the text "no lead") and its members, and the agents without a role in the No team group of their project. Each agent row shows the agent's name, its place, its project, and its status as text. Above the tree, search for an agent by name and filter by status: All, Running, or Needs you. Move in the tree with the arrow keys, open the menu of a row with `Shift+F10`, the Menu key, or a secondary click, and press `F2` to rename. When the tree cannot load, the view says so and offers to try again.

A click or `Enter` on an agent row opens the agent on the right. `Space` or a click on a project or team row shows its detail there: the name, the folder or the lead, the counts, and the actions. `Enter` on a project or team row expands or collapses it.

Create a project, a CEO, a team, or an agent with the buttons above the tree, or from the menu of a row: "New team" in a project's menu fills in the project, and "Add lead" and "Add member" in a team's menu fill in the team. Each dialog asks only for the thing itself: a project has a name and a folder, and a team has a name and a project. You then add its lead and its members, in any order, each in the "New agent" dialog, which shows the place and the project of the team as text. "Add lead" shows only while the team has no lead. When a team gets a lead, its members move under the lead and keep running. From the menu of a row you also rename a project, a team, or an agent, move a member or a team ("Move to"), and change the lead of a team ("Change lead", "Make lead"). The agents keep running through each of these changes, with the same CLI process and session. "Stop" and "Archive" ask for confirmation and show how many agents the action affects. The server applies the same rules: it refuses a second CEO and names the existing one, it refuses a name that another project, team, or agent already has (ignoring case), it refuses a role that a place does not allow, naming the roles that are allowed there, and it refuses a change to a place that another window changed first, with the reason.

Stopping or archiving an agent that has agents under it affects them too. A confirmed archive archives the agent and every agent under it that is not a temp, and ends the temps under it. A stop can stop the agent alone, or the agent together with the agents under it in one action. The server counts the agents again and refuses the archive when they have changed since your confirmation.

**Change the folder of a project.** Press "Change folder" in the detail of the project, pick the new folder, and press "Save folder". The dialog names each agent that starts in this folder. A running agent keeps the old folder until its next start, and that start is a new session, because a session from the old folder cannot be continued. An asleep agent also starts a new session at its next wake. An agent with a working folder or a worktree of its own does not change, and the office moves no file. The new folder must be an absolute path to a folder that exists. When the folder of a project is gone from this machine, the detail says so.

**Archive, restore, and delete permanently.** Archive replaces the delete of an agent that is not a temp. The agent and the agents under it stop and leave the tree, the counts, and every other view, but the office keeps their sessions, files, action record, secret grants, holds, and worktrees. A team lead takes its team with it. Archived agents show in the Archived group at the end of the Organization tree. The group starts collapsed with its number as text, a search that matches an archived name opens it, and the Running and Needs you filters hide it. Open an archived agent to read its action record, its sessions, and the last output of its terminal; it takes no input and no Start, Wake, Stop, or Continue. Schedules that target it are switched off. A restore brings the agent back to its last place, stopped, after a question that names what comes back. A member whose lead is gone comes back into its team, under the lead that the team has then, or under the CEO, or you, while the team has none. An agent whose team is gone comes back without a role in the No team group of its project, and the window says why. The server refuses a restore of a CEO while another CEO is active. "Delete permanently" shows only on an archived agent, asks the questions that a delete asked before, and cannot be undone. The names of archived agents and teams stay taken until then.

Deleting a team removes the team only. Its lead and members keep running and show without a role in the No team group of their project. The app refuses to delete a project that agents use, and names them.

A client reaches the hierarchy over the protocol: the `team.create`, `team.delete`, `hierarchy.tree`, and `hierarchy.descendants` requests, and `agent.stop` and `agent.delete` extended with an `include_descendants` field; deleting an agent that has agents under it also carries `descendant_count`, the number that a confirmation showed. The shapes are in [the hierarchy protocol](../specs/changes/archive/0002-agent-hierarchy/contracts/hierarchy-protocol.md). The `agent.archive` and `agent.restore` requests carry the agents and the team that the question named, and `agent.list_archived` lists the archived agents; `agent.delete` takes only an archived agent or a temp. Their shapes and events are in [the archive protocol](../specs/changes/archive/0044-agent-archive/contracts/archive-protocol.md). The `project.set_folder` request changes the folder of a project and carries the folder that the dialog showed, so a change that another window made first is refused. The rename, move, and lead change requests (`project.rename`, `team.rename`, `team.move`, `team.change_lead`, `agent.move`) and their events are in [the organization protocol](../specs/changes/archive/0040-organization-screen/contracts/organization-protocol.md).

## Templates

A template is a saved definition that you reuse. An agent template holds a name pattern, a CLI command, an optional working folder, the office additions (flags, environment variables, startup prompt), an optional role, and the [own worktree](#git-worktree-isolation) choice, which is off by default. A team template holds one lead entry and one or more member entries. Each member entry has a count, and a team can have at most 50 agents. Templates are copies. Editing or deleting a template changes no agent or team that was made from it, and a team template keeps its own copy of each entry. The server keeps the templates in the office, so they survive a restart. Only you use templates: agents cannot.

Open the "Templates" view to see them. The view says "No template exists yet." when there is none. It has the buttons "New template", "Import templates", and "Export templates". Every part of the flow works from the keyboard.

**Name patterns.** A pattern is the text that the office makes an agent name from. `{team}` becomes the name of the team, and `{n}` becomes the lowest number that makes the name unique. A pattern without `{n}` gets `-<number>` added only when the name is taken. An agent that you save as a template gets the pattern `<agent name>-{n}`. In a team template, the lead entry creates a team lead and each member entry creates members, whatever role the entry holds. A pattern with `{team}` needs a team: used for a direct creation without one, it is refused and names the pattern.

**Save an agent as a template.** Open the agent's Details tab in the agent region and choose "Save as template". The dialog copies the command, working folder, office additions, and role of the agent. Give the template a name and a pattern, then save. The agent does not change. You can also build an agent template from nothing with "New template" in the templates view.

**Own worktree in a template.** The agent editor and each entry of a team template have an "own worktree" checkbox, off by default. A template file without the field imports with the choice off. "Save as template" copies the choice from an agent that has its own worktree, and writes the repository folder (with its subfolder) as the working folder, not the worktree folder. A template never stores the base or a branch name: each creation reads the base from the working folder and takes the next free branch name (`office-harness/<agent name>`, then `-2`, `-3`). Each agent that is made from an entry with the choice on gets its own branch and worktree. If the folder of such an entry is not inside a git repository, the office refuses the whole creation with "own worktree needs a git repository" beside the other reasons and creates nothing. If a late step fails, the office removes every agent, worktree, and branch that the creation made, without asking. The create dialog and the import preview show the choice as "Own worktree: yes" or "no".

**Build a team template.** In the templates view, choose "New template" and pick the team kind. Fill in the lead entry and each member entry with its count. The office refuses a team template that would create more than 50 agents and names the limit.

**Create from a template.** Choose "From template" above the tree of the "Organization" view, then pick a template.

- For an agent template, pick the place (a team, when the template has a role) and an optional project. The office creates one agent and does not start it. When the template has no working folder, the agent has none of its own and starts in the folder of the project.
- For a team template, type the team name and pick an optional project. The office creates the team, its lead under the CEO, and each member under the lead in one action. A CEO and two teams of one lead and six members take three create actions.

Creation is all-or-nothing. If the team or any agent cannot be created, the office creates none of them and names each reason, for example a taken name, a role that the place does not allow, or a folder that does not exist. When a working folder is missing and no project gives one, the office says that a working folder is needed. Each created agent is recorded in the action record with you as the actor.

**Export.** Choose "Export templates". The app first says that the file leaves out every environment value, and that flags and startup prompts are written as they are, so you must remove a secret from them first. Then choose "Choose a file and export" and pick the file in the system file dialog. The file is plain text with a format version. Each environment variable keeps its name and has no value. The text of the file is the `text` that the server returns for the `template.export` request, and the app writes exactly that text to the path you picked. If the file cannot be written, the app says that it was not written, and no template changes.

**Import.** Choose "Import templates" and pick a file. The app shows an import preview with every template: its name in the file, the name it will be saved under, its kind, CLI commands, working folders, flags, environment variable names, and startup prompts. Control characters in the text show as visible symbols and are never applied. The preview saves nothing. Choose "Save this template" (or "Save these <n> templates") and the office saves the templates. It creates no agent. Cancel (or press Escape) and the office saves nothing. An imported template never replaces one: a name that exists gets ` (2)`, ` (3)`, and so on. The office refuses the whole file, names the template and the reason, and saves nothing when the format version is unknown, the text cannot be read as a template file, the file is larger than 256 KiB, a team template holds more than 50 agents, or a template breaks a save rule (for example an empty command or a count below 1). Treat a file from another person like a program: the preview shows every command that the office could run later.

**Environment variables without a value.** The values of an imported file are never saved: every imported environment variable is saved with no value. The template and the create dialog show it as `NAME: no value`. The details of an agent list it as `NAME: no value`. In the editor of the additions it is a bare `NAME` line, and a line `NAME=` is an empty value. The office does not pass a variable without a value to the CLI, so the value from your login environment stays in effect. A variable with an empty value is different: the office passes it as empty. Inside the office, templates keep the values that you type, as agents do. Only export and import leave them out.

A template holds only definitions of office-harness. The office never writes the configuration of a CLI because of a template, and an export writes only the file that you pick. The shapes of the requests are in [the template protocol](../specs/changes/archive/0009-agent-templates/contracts/template-protocol.md). The behavior is in [the templates spec](../specs/changes/archive/0009-agent-templates/SPEC.md), and the QA status is in [the QA report](../specs/changes/archive/0009-agent-templates/qa-report.md).

## Holding the office and limiting agents

An agent can create agents, start and stop them, start new tasks, and send directives without you. If one agent loops, it can flood a terminal or churn agents faster than you can read. A hold stops these agent-made actions. The limits slow an agent that acts too fast.

**Hold the office.** Open the "Safety" group of the "Settings" view and choose "Hold office". The group then says "Office on hold" as text and offers "Release office". The shortcut is `Ctrl+Shift+H` (`Cmd+Shift+H` on macOS) while the keyboard focus is anywhere in the window. It also works inside a focused terminal: every key of the shortcut table leaves a terminal and is not sent to the CLI.

**Hold one agent.** Select the agent and choose "Hold" in the header of the agent region. The agent and every agent under it are held. The agent's row says "on hold" as text. Choose "Release" in the same place to end it. Releasing the office does not release agent holds.

**What a hold refuses.** While the office is on hold, the office refuses every agent-made `directive.send`, `agent.create`, `agent.start`, `agent.stop`, `agent.new_task`, `agent.sleep`, and `agent.wake`. While one agent is on hold, the office refuses these actions when the held agent or an agent under it asks for them, and when the held agent or an agent under it is the target. The parent and the CEO of a held agent are refused too when they act on it. Each refusal reaches the asking agent as the answer to its request, and the action record keeps it.

**Agents changing the office structure.** A CEO or team lead agent can read the office structure, continue an interrupted descendant, and ask you to confirm the archive, the restore, or the delete of an agent, a grant of a secret, and a change of its own command or folder. Only a CEO can create and rename projects and teams, move teams and agents, and change the lead of a team, all in its own subtree, and ask you to confirm the delete of a team or a project and a change of the folder of a project. The requests to confirm come to Needs you as items with Accept and Decline. Turn the "Agents may change the office structure" switch of the "Safety" group in the "Settings" view off, or set `agents_change_structure` to `off`, to refuse all of this; it is on by default. A hold refuses these requests like any agent-made action. See [Running the office structure](agent-api.md#running-the-office-structure).

**What a hold never refuses.** Your own actions in the app (create, start, stop, delete, new task) work as without a hold. Your typing reaches the terminals. The terminals and the CLIs keep running. To stop a CLI, use the stop action.

**Holds survive restarts.** A hold stays until you release it, also after a server or machine restart. It never ends on a timer. One case ends without "Release": when you start, continue, or wake a CEO that the office put on hold, or give it a new task, your start ends that hold. A hold that you set yourself stays.

**Limits.** An agent that acts too fast is refused. The office counts each limit over a rolling 60 seconds:

| Limit                                                    | Default |
| -------------------------------------------------------- | ------- |
| Directives sent by one agent                             | 10      |
| Directives sent to one target agent                      | 3       |
| Agents created by one agent                              | 5       |
| Starts, stops, new tasks, sleeps, and wakes by one agent | 10      |
| Reports sent by one agent                                | 5       |
| Reads of secrets by one agent                            | 20      |
| Board changes by one agent                               | 20      |
| Schedule changes by one agent                            | 10      |
| Structure changes by one agent                           | 20      |
| Memory writes by one agent                               | 20      |

A limit is a whole number from 1 to 1000, except structure changes and memory writes by one agent, from 1 to 100. The "Limits" section of the "Safety" group in the "Settings" view shows each limit with its default and lets you change it. A client can also change a limit with `settings.set` and the keys `limit_directives_per_agent`, `limit_directives_per_target`, `limit_creates_per_agent`, `limit_lifecycle_per_agent`, `limit_reports_per_agent`, `limit_secret_reads_per_agent`, `limit_board_changes_per_agent`, `limit_schedule_changes_per_agent`, `limit_structure_changes_per_agent`, and `limit_memory_writes_per_agent`. A new value applies to the next agent-made action. The office does not queue or retry a refused action. Rate counts start again at 0 after a server restart.

**Automatic hold.** When an agent is refused by a limit 3 times within 60 seconds, the office puts that agent on hold and sends you one notification. The notification names the agent and the limit. Refusals that come from a hold do not count. You release an automatic hold the same way as any other hold; your start of a CEO ends one too.

**Office record.** The "Office record" list in the "Safety" group of the "Settings" view, beside the office hold control, shows the entries that have no agent: each office hold and release. A hold or release of one agent shows in that agent's details. The user is the actor of a hold or release that you take. The office is the actor of an automatic hold.

The holds and the limits are a brake against mistakes and loops. They are not a security boundary: an agent CLI runs as your OS user and can act outside the office. The shapes of the requests are in [the hold protocol](../specs/changes/archive/0007-hold-and-limits/contracts/hold-protocol.md).

## Git worktree isolation

Two agents that work in one git repository folder change the same files. To keep them apart, turn on "Git worktree isolation" (the agent works on its own worktree of the project) when you create an agent whose working folder is inside a git repository. The office then creates a new branch and a git worktree of it for that agent, and the agent's CLI starts there. Your own repository folder does not change; the repository only gets the new branch and the worktree record.

**At create.**

- "Git worktree isolation" shows right under the project, only when the folder is inside a git repository, and it is off by default. The folder is the working folder, or the project folder when the working folder is empty. It needs git 2.22 or newer on the login `PATH`.
- When that folder is not inside a git repository, the form shows "Git worktree isolation needs a git repository: the working folder, or the project folder when the working folder is empty." instead of the checkbox.
- The base is the branch checked out in that folder (or its commit, when no branch is checked out). You can pick another local branch.
- The branch is named `office-harness/<agent name>`, in lower case with every other character replaced by `-`. When that name is taken, the office adds `-2`, `-3`, and so on. The form shows the name before you create the agent.
- The worktree is in the `worktrees/` folder of the [data folder](operations.md#data-folder), never inside your repository. When you chose a subfolder of the repository, the agent starts in the same subfolder of its worktree.
- Untracked files, such as local environment files, are not copied into the worktree.
- If the branch or the worktree cannot be made, no agent is created and no branch or folder is left.
- The office runs git without hooks and without asking for credentials, and it writes no git configuration. Checkout filters that your repository configures, such as Git LFS, still run during the checkout, as in your own checkout, and can download files. Later reads, such as the change count before a delete, run no filter; a file that only a filter changes, such as a Git LFS file, can then count as changed.
- Only you can turn the choice on for an agent. An agent that another agent creates gets no own worktree, except a temp (an agent for one job), which gets one by default when its folder is in a git repository.

**In the details.** The agent's Details tab shows its branch, its base, and the worktree folder. If the worktree folder is gone or no longer linked to its repository (for example after you moved the repository), the agent does not start and says why.

**At permanent delete.** Deleting an archived agent with an own worktree asks once, for the agent and every descendant that the delete covers, whether to keep or remove the worktrees. Keep is the default.

- **Keep:** the folder and the branch stay, and the office shows where they are. From then on they are yours; the office does not manage them.
- **Remove:** the office stops the agent, counts the changes in the worktree again, and removes it only if nothing changed since the question. A worktree with uncommitted changes (changed, added, deleted, or untracked files) is removed only after a second confirmation that names the number of changed files. Files that git ignores are not counted and are removed with the worktree.
- The branch is deleted only when it has no commits that its base lacks and the base still exists. Otherwise it stays, and the office names it. A branch checked out in another folder also stays.
- A worktree whose repository cannot be read is kept, and the agent is still deleted.

The office never commits, merges, pushes, or rebases. Worktrees share the repository's history, so their branches and commits show in your repository too. To remove a kept worktree yourself, run `git worktree remove <folder>` in the repository and `git branch -D <branch>` if you no longer need the branch.

The shapes of the requests are in [the worktree protocol](../specs/changes/archive/0010-agent-worktree/contracts/worktree-protocol.md).

**Installed Node.js packages.** A new worktree has no `node_modules`, because git does not check out the files that it ignores. So that the agent can build and test without an install, the office shares the packages that you installed in your checkout:

- At create, each `node_modules` folder of your checkout, at the top and beside each tracked `package.json`, gets a real `node_modules` folder at the same place in the worktree. That folder holds one link per package entry: every name that does not start with a dot, plus `.bin`, `.pnpm`, `.modules.yaml`, `.package-lock.json`, `.yarn-state.yml`, and `.bun`. Tool caches such as `.vite` and `.cache` are not linked, so each worktree keeps its own.
- A place gets links only when git ignores its `node_modules` folder in your checkout and in the new worktree, and the worktree has nothing there yet. The links never count as changes: `git status` and the delete question do not show them, and the office writes no ignore entry.
- A link that would lead outside your checkout, or to nothing, is not made. A link that cannot be made is skipped. In both cases the agent is still created, and the server log names the place.
- Before the office removes a worktree, it removes its links without following them, so your checkout's packages never change. A kept worktree keeps its links.
- The packages are shared, not copied. An install, update, or removal of packages in the worktree changes your checkout's packages too. Packages that you install later in your checkout can be missing in older worktrees, and workspace packages resolve to your checkout's copy.
- Only Node.js packages are shared. Other languages keep their dependencies in a per-user cache or in a folder that does not work from another place, so the office leaves them alone.
- On Windows the office makes no links, because a link to a folder needs Developer Mode or administrator rights there.
- To turn this off, open "Worktree dependencies" in the "Settings" view and switch it off. A change applies to the next creates; existing worktrees keep their links. The create form says whether the packages are shared.

## Temporary agents

A temporary agent, a "temp", does one job. You, the CEO, or a team lead create it with an objective. The office starts it at once and types the objective into its terminal when the CLI waits for input, with the same checks as a directive. When the temp reports `done`, the office ends it and keeps the results.

To create a temp, check **Temporary agent (one job)** in the create form and write the objective on one line, up to 8,192 characters. When the folder is in a git repository, the temp gets its own branch and worktree by default; you can turn that off. An agent creates a temp with `agent.create` and `"temp": true` plus an `objective` (see [Calling the office from an agent](agent-api.md#calling-the-office-from-an-agent)). An agent that a temp creates is always a temp.

The office ends a temp when:

- it sends a `done` report that the office accepts;
- it produced no output for the idle limit (30 minutes by default) while no hold covers it, none of its children runs, and it has no item in Needs you;
- its CLI exits or fails by itself;
- you or an agent stop it, alone or with an ancestor, or you end it in the **Temps** view;
- you archive or delete one of its ancestors, you delete it, or its parent temp ends.

A new task or a continued session on a temp does not end it. A temp that is `interrupted` after a restart is not ended; resume it, end it, or delete it.

To end a temp, the office ends its child temps first, stops its CLI, and removes the agent. Its worktree and branch stay when the worktree has uncommitted changes or the branch has commits that its base lacks; otherwise the office removes both. Files that git ignores are not uncommitted changes, so they are removed with a removed worktree. A delete that you start still asks whether to keep or remove worktrees. The office never merges or pushes anything.

Open the **Temps** view to see every temp with its creator, parent, objective, status, run time, and quiet time, and every finished temp with its end reason, its `done` report, and the worktree folder and branch that stayed. **End** asks once and then ends the temp. **Dismiss** removes a finished entry only, never a folder or a branch. Finished entries stay across restarts until you dismiss them.

At most 8 temps exist at once by default. A create over the cap is refused with the cap in the reason; the refusal counts toward no rate limit and no automatic hold. Set the **Temp cap** (1 to 100) and the **Temp idle limit** in minutes (5 to 1440) in the **Limits** section of the **Safety** group in the **Settings** view. When the office ends a temp for the idle limit, or because its CLI exited or failed, its running parent gets one line `[temp ended: <name> (<agent id>): <reason>]`; when no parent hears of an idle end, you get one notification.

The shapes of the requests are in [the temp protocol](../specs/changes/archive/0020-temporary-agents/contracts/temp-protocol.md).

## Schedules

A schedule sends a text to an agent later or on a repeat, or makes a new temp on a repeat. Open the "Schedules" view to see every schedule with its name, target, repeat in words, switch, next due time, last run result, last missed time, and off reason. Every action works from the keyboard.

- **Make or edit.** Choose "New schedule". Give it a name (at most 100 characters, unique without regard to case), the text (at most 8,192 characters, with the rules of a directive), a target, and a repeat. The target is an "Existing agent", or a "New temp" with its parent (a team lead), CLI command, working folder, and the own worktree choice (on by default). A new temp is made under the parent's team with the text as its objective, and a name made from the schedule's name and a number. A run makes no new temp while the last one it made still runs.
- **Repeat.** Once, every day, on chosen weekdays, or every N hours (1 to 168). Times of day are in the time zone of the machine.
- **Runs.** A run starts within 60 seconds after its due time. The text enters the queue of the target as a directive that the schedule sends. It follows the same checks as any directive, and an asleep target wakes first. A run that the office can start only more than 2 minutes late, or that falls while the server is stopped, is not made: the history and the action record show it as missed, and a once schedule switches off. The history keeps the last 20 results. A hold refuses a run. A run is skipped while the previous run still waits.
- **Actions.** "Run now" makes one run and changes neither the next due time nor the switch. You can switch a schedule off and on, and open its history. A delete asks first. A schedule with an off reason, or a once schedule whose time has passed, switches on only after you edit it.
- **Limits.** The office keeps at most 50 schedules by default. Change the schedule cap (1 to 200) with the setting `schedule_cap`. A failed run notifies you once, until a run of that schedule works again.

The schedule requests are `schedule.list`, `schedule.save`, `schedule.switch`, `schedule.delete`, `schedule.run_now`, and `schedule.history`. The behavior is in [the schedules spec](../specs/living/scheduled-directives/SPEC.md).
