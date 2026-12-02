---
id: TASK-014
title: >-
  feat(ui): add git status and contextual git controls to the sidebar footer
  (gitea #77)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:51Z'
updated_date: '2026-12-02T16:57:26Z'
labels: []
dependencies: []
type: feature
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#77.

Feature Spec: Git Workspace Status & Controls
feat(ui): add git status and contextual git controls to the sidebar footer

The Markdown Preview app remains a document viewer first, with Git awareness built into its workspace navigation.

The goal is to answer four questions without leaving the viewer:
1. Which workspace am I viewing?
2. Which branch is checked out?
3. Are there local changes, staged changes, or untracked files?
4. Is my branch ahead of or behind its upstream?
A single Git button opens a contextual menu with a small set of useful operations.
Proposed interaction
The Git section lives at the very bottom of the left gutter, below the document tree and external documents.
SIDEBAR FOOTER
markdown-preview-rust

main ↑2 ↓1 ● 3 + 2

Recommended default: a compact two-row footer. Workspace on top, Git status below. The Git menu opens upward when anchored to the bottom of the sidebar.
Git menu scope
Action	V1
View branch and upstream	Yes
View changed files	Yes
Refresh Git status	Yes
Copy branch name	Yes
Open repository in terminal	Yes
Stage / unstage files	Later
Commit changes	Later
Fetch / pull / push	Later
Switch branches	Later

The first release should be primarily read-only. This keeps Git operations from unexpectedly changing the documents being viewed.
Implementation specification
1. Repository detection
- Detect Git repository from the opened workspace directory, walking upward to the repository root.
- Support nested workspace folders and Git worktrees.
- Handle detached HEAD, unborn branches, and repositories without an upstream.
- Show a neutral workspace footer when Git is unavailable.
- Never treat an external document's repository as the active workspace repository.
2. Status model
Suggested Rust data structures:

struct GitWorkspaceStatus {
    repo_root: PathBuf,
    workspace_path: PathBuf,
    branch: GitHead,
    upstream: Option<String>,
    ahead: Option<usize>,
    behind: Option<usize>,
    staged: usize,
    unstaged: usize,
    untracked: usize,
    conflicted: usize,
}

enum GitHead {
    Branch(String),
    Detached(String),
    Unborn(String),
}

Important: Counts should be file counts, not changed-line counts. A file with both staged and unstaged modifications appears in both categories.
3. Footer layout
The sidebar footer should be pinned to the bottom, independent of document-tree scrolling.
- Workspace row: Folder icon, workspace name, truncated path tooltip.
- Branch row: Git branch icon, current branch, upstream ahead/behind indicators.
- Changes row: Staged, unstaged, untracked, and conflict counts. Hide zero counts where practical.
- Menu trigger: Ellipsis button. Opens upward by default, repositions to remain visible.
Use text and icons together. Do not communicate Git state through color alone.
4. Git actions
For V1, implement Refresh Status, Copy Branch Name, View Changed Files, and Open in Terminal.

For a later phase, consider Fetch, Pull, Push, Stage, Unstage, and Commit. These require operation feedback, error handling, and safeguards for modified documents.

Recommendation: Keep branch switching and repository mutation out of the initial ticket. They introduce substantial state-management complexity for a document viewer.
5. Refresh behavior
- Refresh when a workspace opens or changes.
- Refresh when the application regains focus.
- Watch relevant Git metadata and working-tree changes, with debouncing.
- Provide manual refresh.
- Run Git operations asynchronously so the UI never blocks.
- Display the last known status during refresh, with an appropriate loading indicator.
6. Acceptance criteria
- [ ] Git footer appears for a workspace inside a repository.
- [ ] Correct branch and upstream divergence are displayed.
- [ ] Staged, unstaged, untracked, and conflicted counts are accurate.
- [ ] Git menu opens upward and supports keyboard navigation and Escape.
- [ ] External documents do not alter active repository status.
- [ ] Detached HEAD, missing upstream, and Git errors are handled.
- [ ] Works with Git worktrees and nested folders.
- [ ] Status updates without blocking Markdown rendering.
- [ ] Manual tests added to docs/MANUAL_TEST.md.
Design decision worth settling
I would make the Git footer repository-aware rather than document-aware. That means its status represents the opened workspace, not whichever Markdown file happens to be active.

This gives the viewer a stable workspace identity and avoids confusing status changes when navigating external files.

The visual above is a static concept demo. The feature specification is suitable as a starting point for an implementation agent, with V1 intentionally scoped to read-only Git operations.

![image](/attachments/51115666-653e-4c41-b0b8-d76930ae0809)
![image](/attachments/aeeafbbf-80c3-4ad2-b998-96d58d34f10f)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: read the full Gitea issue body for the detailed feature spec before starting
<!-- AC:END -->
