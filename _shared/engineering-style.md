# Engineering and Repository Style Guide

This file is the single source for Git workflow, runtime safety, verification gates, documentation style and end-of-session reporting in `souffleur`.

## 1. Git Workflow and Branching

- **Branch roles**:
  - `main` / `master`: Stable snapshots only. Do not push to or merge into `main` without explicit user authorization.
  - `dev`: Active integration branch for ongoing work and nightly builds.
  - Feature branches: Short-lived branches cut from `dev` for one task or fix. Name them `<type>/<short-description>` (for example, `feat/...`, `fix/...`, `chore/...`, `docs/...` or `assets/...`).
- **Branching rules**:
  - Do not work or commit directly on `main`, `master` or `dev`.
  - Start each session by inspecting the repository, current branch, `git status` and recent commits. Keep any existing uncommitted edits intact.
  - If you are on `main` with a clean tree after pulling, fetch `origin`, switch to `dev` and run `git merge --ff-only origin/dev` before branching.
  - Cut a fresh branch from `dev` for each new task. Do not switch branches over unrelated uncommitted edits.
  - If two or more concurrent sessions share this repository, use separate Git worktrees instead of sharing one working tree and `HEAD`.
- **Multi-session WIP exception**: If a task spans multiple sessions and is not ready for the `dev` merge gate, keep committing to that feature branch across sessions. Push the branch to `origin` only with explicit user authorization for a remote backup. Delete the branch after merging and return to fresh branching from `dev`.
- **Commit discipline**:
  - Make atomic commits. Put one coherent, independently reviewable unit of work in each commit with no unrelated changes.
  - You may pause after completing any coherent unit of work that forms a valid commit bundle and create that commit before continuing to the next unit.
  - Write an imperative subject line and a body that explains what changed and why. Do not make subject-only commits.
  - Commit source files, metadata or sidecar files and directly dependent assets together so each commit stays valid. If two unrelated changes touch one shared asset or config, split the work by concern or isolate the shared change first.
- **Excluded files and pre-commit checks**:
  - Do not commit generated artifacts, build outputs, dependency caches, logs, OS metadata, local IDE or editor configs, or secrets, tokens and credentials. Follow `.gitignore`.
  - Before you commit, inspect the staged diff, confirm no unrelated edits are staged, confirm sidecar or metadata files accompany their assets and check Git LFS status for tracked binary assets.
  - Do not leave unfinished or unexplained edits uncommitted at session end unless the user asks.
- **History safety**:
  - Do not run `git reset --hard`, `git clean -fd`, `git checkout --`, `git branch -D`, `git stash drop`, force-pushes or history rewrites on published commits or on files you did not create in this session without explicit user authorization.
  - You may remove your own unpushed scratch files or stray generated output after confirming they are unrelated to the user's work.
- **Syncing, merging and cleanup**:
  - Sync explicitly with `git fetch origin` and `git merge --ff-only origin/dev` on a clean tree.
  - Resolve structured, serialized or binary asset conflicts inside the appropriate authoring tool instead of by hand. Check for leftover conflict markers with `git grep -nE '^(<<<<<<<|>>>>>>>)' -- .` and confirm the project builds and runs before finishing a merge.
  - Merge a feature branch into `dev` only after all required checks pass. Do not merge a feature branch directly into `main`.
  - Keep only `main` and `dev` on `origin`. Merge working branches into `dev` locally, push `dev` and delete feature branches immediately after merging.

## 2. Runtime Safety: "Write Asserts, Not Tests" and "Crash Early, Crash Often"

- **No unit testing ("test" means real-runtime userspace tests only)**: Do not write unit tests or mock-heavy tests. Any automated "test" (`cargo test`) refers strictly to real-runtime userspace or end-to-end harnesses, never mocked unit tests.
- **Invariants over unit tests**: Use runtime invariant assertions (`debug_assert!` or a project `invariant!` macro) inside real code paths so bugs fail immediately with stack traces at the bad state transition instead of causing silent state corruption.
- **Live-output crash boundary**: Active audience and stage outputs must not crash in release builds. Use `debug_assert!` (or a project `invariant!` macro that panics in debug builds and logs plus runs a verified safe fallback in release builds) inside live paths. Reserve release-mode `assert!` strictly for unrecoverable startup or data-corruption boundaries.
- **Untrusted-input boundary**: Crash early inside internal logic and owned invariants in debug builds, not on external input. Isolate, validate and handle untrusted external inputs gracefully (user files, network packets, malformed configs or data and third-party APIs).
- **Debug vs. release fallbacks**: Run strict assertions in debug builds to catch invalid states immediately. Pair debug assertions with safe, explicit fallbacks in release builds. Exercise those fallback paths during release-mode soak runs or fuzz passes so recovery code stays verified.
- **Long-running and end-to-end verification**: Keep invariant checks active during soak runs and long workloads. Run headless fuzzers to stress-test state transitions, inputs and edge cases. Use real-runtime userspace and end-to-end harnesses to verify live behavior without mock drift.

## 3. Verification, Stage Gates and Context Hygiene

- **Definition of done (before merging into `dev`)**:
  - All type checks and builds pass with zero errors.
  - Required runtime invariant checks, headless fuzzers and real-runtime harnesses pass.
  - Link and path integrity checks (`python -I _tools/links.py`) report zero broken paths.
  - The current work unit's `## Check` passes (in `check.md` or human-verified) and tracking files ([BACKLOG.md](../BACKLOG.md), [work/CONTEXT.md](../work/CONTEXT.md) and `work/_index.md`) are updated with `python -I _tools/index.py work`.
- **Context structure (ICM principles)**:
  - Route explicitly through top-level [AGENTS.md](../AGENTS.md) and [CONTEXT.md](../CONTEXT.md).
  - In `souffleur`, work units live in unnumbered kebab-case folders under `work/` with local `CONTEXT.md` contracts. [work/CONTEXT.md](../work/CONTEXT.md) tracks work order and completeness.
  - Separate factory (`_shared/`, `_templates/`, `_tools/`) from product (`work/`, Rust crates) by directory layout, not by dropping tracking docs from Git. Commit `AGENTS.md`, `CONTEXT.md`, `BACKLOG.md`, `check.md` and tracking docs to Git. Exclude only ephemeral local caches and machine-specific configs in `.gitignore`.
- **Documentation style**: Write all documentation in Plain Language and AP Style (required). Apply ASD-STE100 principles (recommended) for clear, unambiguous instructions and invariants.
- **End-of-session report**: When you finish a milestone or session, report these seven items:
  1. Branch and commits created
  2. Files created or modified
  3. Architectural or design decisions made
  4. Builds, type checks, invariant checks, fuzzers or end-to-end harnesses run and their results
  5. Known limitations or open issues
  6. Manual verification still required
  7. Any local or untracked artifacts left behind
