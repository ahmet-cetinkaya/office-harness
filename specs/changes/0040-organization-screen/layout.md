# 0040 layout sketch

A sketch of the regions only, not a design. Sizes, colors, and icons are left to the plan. The window keeps the regions of 0031: navigation, middle, agent region (called the detail region while it shows a project or a team), and status bar.

## Agent selected

```
+------------+---------------------------------------+------------------------------------+
| Office     | Organization          [All projects v]| web-1 working       [Hold] [Stop]  |
|>Organizatn | [Search by name....]                  |------------------------------------|
| Needs you  | (All 14) (Running 9) (Needs you 2)    | Terminal | Details | Settings | ...|
| Tasks      | [New project] [New team] [New agent]  |                                    |
| Templates  | [Resume interrupted (1)]              |  live terminal of web-1            |
| Temps      |---------------------------------------|                                    |
| Schedules  | v CEO  chief  waiting for input  !    |                                    |
|            | v Project shop     6 agents, 4 run, 1!|                                    |
| Needs you  |   v Team web       4 agents, 3 run    |                                    |
|  web-2 3 m |     > web-1 lead  working        [..] |                                    |
|            |         task: fix the cart (5 min)    |                                    |
|            |       web-2 member  failed  !    [..] |                                    |
|            |       tmp-1 temp    working      [..] |                                    |
|            |   > Team api       2 agents           |                                    |
|            |   v No team        1 agent            |                                    |
|            |       ops-1 stopped              [..] |                                    |
|            | > Project docs     3 agents           |                                    |
|            | > No project       1 agent            |                                    |
+------------+---------------------------------------+------------------------------------+
| machine  server ok  14 agents  2 need you  not on hold   Alt+0 leave terminal ...      |
+------------------------------------------------------------------------------------------+
```

`!` marks an agent that needs the person, as text in the accessible name. `[..]` is a menu sign for the pointer only: it adds no tab stop and is not a control inside the row for assistive technology. The row action menu also opens with a secondary click on the row and with Shift+F10 or the Menu key (FR-007, FR-008). It holds: Open, Start or Wake, Stop or End temp, Rename, Move to, Delete, New member (team rows), and the add actions (project rows).

## Team selected

```
+------------+---------------------------------------+------------------------------------+
| ...        | v Project shop                        | Team web                           |
|            |   v Team web  (selected)              |------------------------------------|
|            |     ...                               | Name     [web            ] Rename  |
|            |                                       | Project  shop             Move to  |
|            |                                       | Lead     web-1 (working)             |
|            |                                       | Agents   4, running 3, needs you 0 |
|            |                                       | [New member] [From template]       |
|            |                                       | [Delete team]                      |
+------------+---------------------------------------+------------------------------------+
```

A project selection shows the same shape: name with Rename, folder, counts, its teams, New team, New agent, From template, and Delete project.

## One-region layout (narrow window)

```
+---------------------------------+        +---------------------------------+
| = Organization                  |  Enter | < Back  web-1 working   [Stop] |
| (All) (Running) (Needs you)     | -----> | Terminal | Details | ...      |
| v Project shop                  |        |                                 |
|   v Team web                    |        |  live terminal                  |
|     > web-1lead  working        |        |                                 |
+---------------------------------+        +---------------------------------+
```
