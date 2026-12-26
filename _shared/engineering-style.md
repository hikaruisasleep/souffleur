# Engineering & Repository Style Guide

One home for Git workflow, runtime safety philosophy, verification gates, documentation style, and end-of-session reporting across `souffleur`.

## 1. Git Workflow & Branching

- **Branch roles**:
  - `main` / `master`: Stable snapshots only. Never push to or merge into `main` without explicit user authorization.
  - `dev`: Active integration branch for ongoing work and nightly builds.
  - Feature branches: Short-lived branches cut from `dev` for a single task or fix, named `<type>/<short-description>` (for example, `feat/...`, `fix/...`, `chore/...`, `docs/...`, `assets/...`).
- **Branching rules**:
  - Never work or commit directly on `main`, `master`, or `dev`.
  - Start every session by inspecting the repo, current branch, `git status`, and recent commits. Keep any existing uncommitted edits intact.
  - If on `main` with a clean tree after pulling, fetch `origin`, switch to `dev`, and fast-forward (`git merge --ff-only origin/dev`) before branching.
  - Cut a fresh branch from `dev` for each new task. Do not switch branches over unrelated uncommitted edits.
  - If multiple concurrent sessions share this repo, use separate Git worktrees instead of sharing a single working tree and `HEAD`.
- **Multi-session WIP exception**: If a task spans multiple sessions and is not yet ready to pass the `dev` merge gate, keep committing to that same feature branch across sessions. Push it to `origin` only with explicit user authorization for a remote backup. Delete the branch and return to fresh branching from `dev` once merged.
- **Commit discipline**:
  - Make atomic commits: one coherent, independently reviewable unit of work per commit, with no unrelated changes batched together.
  - You may pause after completing any coherent unit of work that forms a valid commit bundle and create that commit before continuing to the next unit.
  - Every commit must have an imperative subject line plus a body explaining what changed and why (no subject-only commits).
  - Commit source files, metadata/sidecar files, and directly dependent assets together so each commit stays valid. If a shared asset or config is touched by two unrelated changes, split by concern or isolate the shared change first.
- **Excluded files & pre-commit**:
  - Never commit generated artifacts, build outputs, dependency caches, logs, OS metadata, local IDE/editor configs, or secrets/tokens/credentials (respect `.gitignore`).
  - Before committing, inspect the staged diff, confirm no unrelated edits are staged, verify sidecar/metadata files accompany their assets, and check LFS status for tracked binary assets.
  - Do not leave unfinished or unexplained edits uncommitted at session end unless asked.
- **History safety**:
  - Never run `git reset --hard`, `git clean -fd`, `git checkout --`, `git branch -D`, `git stash drop`, force-pushes, or history rewrites on published commits or any files/edits you did not create in this session without explicit user authorization.
  - You may clean up your own unpushed scratch files or stray generated output once confirmed unrelated to the user's work.
- **Syncing, merging & cleanup**:
  - Sync explicitly with `git fetch origin` and `git merge --ff-only origin/dev` on a clean tree.
  - Resolve structured, serialized, or binary asset conflicts inside the appropriate authoring tool rather than by hand, check for leftover conflict markers (`git grep -nE '^(<<<<<<<|>>>>>>>)' -- .`), and verify the project builds and runs before finishing merges.
  - Merge a feature branch into `dev` only after all required checks pass; never merge a feature branch directly into `main`.
  - Keep only `main` and `dev` on `origin`: merge working branches into `dev` locally, push `dev`, and delete feature branches immediately after merging.

## 2. Runtime Safety: "Write Asserts, Not Tests" & "Crash Early, Crash Often"

- **No unit testing ("test" = real-runtime userspace tests only)**: Do not write unit tests or mock-heavy tests. Any automated "test" (`cargo test`) refers strictly to real-runtime userspace / end-to-end harnesses, never mocked unit tests.
- **Invariants over unit tests**: Prefer runtime invariant assertions (`debug_assert!` or a project `invariant!` macro) and immediate stack traces inside real code paths so bugs fail fast at the exact bad state transition instead of turning into silent state rot.
- **Live-output crash boundary**: Active audience and stage outputs must never crash in release/production builds. Use `debug_assert!` (or a project `invariant!` macro that panics in dev/debug builds and logs + triggers a verified safe fallback in release builds) inside live paths; reserve release-mode `assert!` strictly for unrecoverable startup or data-corruption boundaries.
- **Untrusted-input boundary**: Crash early inside internal logic and owned invariants (in dev/debug), not on external input. Isolate, validate, and gracefully handle untrusted external inputs (user files, network packets, malformed configs/data, third-party APIs).
- **Dev vs. shipping fallbacks**: Run aggressive assertions in dev/debug builds to catch invalid states immediately. Pair dev assertions with safe, explicit fallbacks in release/production builds—and exercise those fallback paths explicitly during release-mode soak runs or fuzz passes so recovery code is never left unverified.
- **Long-running & end-to-end verification**: Keep continuous invariant checks active during soak runs and long-running workloads. Use headless fuzzers to stress-test state transitions, inputs, and edge-case combinations, and use real-runtime userspace/end-to-end harnesses to verify live behavior without mock drift.

## 3. Verification, Stage Gates & Context Hygiene

- **Definition of done (before merging into `dev`)**:
  - All type checks and builds pass with zero failures.
  - Required runtime invariant checks, headless fuzzers, and any end-to-end harnesses pass.
  - Link/path integrity checks (`python -I _tools/links.py`) report zero broken paths.
  - The current work unit's `## Check` passes (in `check.md` or human-verified) and tracking docs ([BACKLOG.md](../BACKLOG.md), [work/CONTEXT.md](../work/CONTEXT.md), `work/_index.md`) are updated via `python -I _tools/index.py work`.
- **Context structure (ICM principles)**:
  - Route explicitly via top-level [AGENTS.md](../AGENTS.md) and [CONTEXT.md](../CONTEXT.md).
  - In `souffleur`, work units live as unnumbered kebab-case folders under `work/` with local `CONTEXT.md` contracts, and [work/CONTEXT.md](../work/CONTEXT.md) tracks work order and completeness.
  - Separate factory (`_shared/`, `_templates/`, `_tools/`) from product (`work/`, Rust crates) by directory layout—not by dropping tracking docs from Git. Version `AGENTS.md`, `CONTEXT.md`, `check.md`, and tracking docs in Git; exclude only ephemeral local caches and machine-specific configs via `.gitignore`.
- **Documentation style**: Use Plain Language and AP Style (required) and apply ASD-STE100 principles (recommended) for unambiguous instructions and invariants.
- **End-of-session report**: When finishing a milestone or session, report:
  1. Branch and commits created
  2. Files created or modified
  3. Architectural or design decisions made
  4. Builds, type checks, invariant checks, fuzzers, or end-to-end harnesses actually run (and their results)
  5. Known limitations or open issues
  6. Manual verification still required
  7. Any local or untracked artifacts left behind
