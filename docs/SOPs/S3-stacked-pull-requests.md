# S3 — Stack pull requests for large epics

GitHub only (`markdown-leaflet` is the GitHub exception in `GIT_HOSTS.md`). Task tracking
stays in Backlog.md either way.

## When

1. Epic splits into ordered layers (domain → app → UI), each reviewable alone but dependent
   on the one below. Matches the existing per-subtask worktree pattern, e.g. `STORY-018.01`
   through `.07`, one worktree/PR per subtask, each based on the last.
2. Don't stack PRs that don't depend on each other — stacking encodes "based on", not
   "related to".

## Setup, once per machine

1. `gh extension install github/gh-stack`. Needs `gh` 2.90.0+, a recent git — GitHub's own
   docs disagree on the floor (2.20 vs 2.36). Confirm with `gh stack --help`.
2. `gh auth login` if needed.

## New stack

1. `gh stack init <branch>` — first layer, based on `main` (`--base` to change it).
2. Commit. `gh stack add <branch>` for the next layer, on top of current. Repeat per layer.
   `gh stack add -Am "msg"` stages + commits + creates the branch in one step.
3. `gh stack submit` — pushes every branch atomically, opens one PR per layer based on the
   layer below (not `main`), links them as a stack on GitHub. Reviewers see one layer's diff
   each.

## Linking an existing chain

PRs already chained by base (STORY-018's subtask PRs: each one's base is the prior
subtask's branch) need no local tracking:

- `gh stack link <PR#> <PR#> ...` — bottom to top, number or URL. Creates the stack; fixes a
  wrong base; never drops a PR.
- `gh stack link <stack#> <PR#>` — append to the top of a stack that already exists (first
  arg is the stack number, not a PR number).

Registers the stack and corrects bases only — no new commits.

## Keeping it current

1. Trunk moved, or review changed an earlier layer: `gh stack sync` — fetch, rebase what
   needs it, push, re-sync PR state. Stops clean on true divergence or conflict; says to run
   `gh stack rebase`.
2. `gh stack rebase` for a manual cascading rebase. Conflict: resolve, `git add`,
   `gh stack rebase --continue` — or `--abort` to restore every branch.
3. Reorder/split/drop a layer: `gh stack modify` (interactive; clean tree, linear history, no
   PR in the stack already queued to merge). Then `gh stack submit` to push the result.

## Merging

1. `gh stack merge` — bottom PR up through the one you pick, all or nothing. Branch
   protection, required checks, merge queue: still enforced per PR; a stack can't bypass
   them.
2. Failing layer: fix it like any other PR. The stack won't merge past it.

## Caveats

1. Same repo only, no cross-fork stacks.
2. `gh stack modify` can't touch an already-merged PR's branch — leave merged layers out,
   don't try to edit them.
3. `link`, `submit`, `merge` are visible to every reviewer the moment you run them (new PRs,
   retargeted bases, actual merges) — not local git. Get the same go-ahead you'd get for any
   other public PR action.
