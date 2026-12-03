
## Issue Tracking

This repo no longer uses Gitea issues for new work. All 31 open Gitea issues were migrated
to Backlog.md tasks on 2026-12-02 (each closed Gitea issue carries a comment linking its
`TASK-###`). File new work as Backlog tasks, not Gitea issues. A still-open Gitea issue is
legacy work — turn it into a Backlog task before working it.

Read a Gitea issue with `tea issue <n> --repo SageleafSystems/<name> --login
git.sageleafsystems.com`.

## Remotes: gitea vs. origin/github

Two remotes: `gitea` (legacy issue tracker) and `origin` (GitHub, where PRs are opened). `gh pr
create` can't auto-resolve the remote here; pass `--repo SageleafSystems/<name> --head <branch>
--base main` explicitly.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
