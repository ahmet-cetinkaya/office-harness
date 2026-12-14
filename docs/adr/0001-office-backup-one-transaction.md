---
status: proposed
date: 2026-12-13
---

# 0001. An office import writes through one store per module, in one transaction

- **Context:** An import must create the data of six modules (agent, hierarchy, template, schedule, board, and the tasks of the agent module) so that it either completes or leaves the office as it was (FR-006, SC-006). All modules share one SQLite connection behind one mutex (`SharedConnection`), and each repository takes the lock for one call and opens its own transaction inside it. No unit of work spans modules. Modules meet only through host ports (`scripts/check-boundaries.sh`, rule 3), and each table has one owner (`docs/ARCHITECTURE.md`, "Data Folder and Database"). A transaction on the shared connection covers every statement on it, so a transaction that the host opens and releases between module calls would let another thread write inside it.
- **Decision:** Each module that owns carried data gets a `BackupStore` in its infrastructure crate with two plain functions: `read(&Connection)` and `write(&Transaction, ...)`, over only its own tables and over rows of a plain struct that the module itself owns; no store names a type of the `backup` module, so no infrastructure crate depends on another module. The host maps between the file records of the `backup` module and those rows. The host bridge takes the shared lock once, opens one transaction, calls the stores in the order of `data-model.md`, and commits (import) or reads all stores under the same lock (export, one moment). The `backup` module holds the file model, the checks that need no other module, the services, and the ports; the host bridge implements the ports and runs the office-rule checks by calling the domain types of each module.
- **Alternatives:**
  - One new store in the `backup` module that writes every table: it breaks the one-owner rule and copies the table layout of five modules.
  - Each module's service called in turn, with a compensating delete on failure: a crash between two calls leaves part of the office, which SC-006 forbids.
  - A reentrant lock or a unit of work in `SharedConnection`: a change to every repository for one feature, and a larger blast radius than this change needs.
  - One `SAVEPOINT` per module with the lock held by the caller: the same as the decision, with more states to test; one transaction is enough.
- **Consequences:** The lock is held for the whole import and the whole export read, so other requests wait (bounded by SC-010: 10 s and 5 s). A module that adds carried data must add it to its `BackupStore` and to the coverage check (SC-009), which fails the build when it does not. A store function cannot call a repository, because the repository would take the lock again; it uses the `Transaction` it is given.
