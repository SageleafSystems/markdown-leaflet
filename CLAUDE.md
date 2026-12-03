
## Issue Tracking

This repo no longer uses Gitea issues for new work. All 31 open Gitea issues were migrated
to Backlog.md tasks on 2026-12-02 (each closed Gitea issue carries a comment linking its
`TASK-###`). File new work as Backlog tasks, not Gitea issues. A still-open Gitea issue is
legacy work predating the migration — turn it into a Backlog task before working it.

To read a Gitea issue, `tea` needs the repo and login spelled out explicitly, since it can't
infer them from this directory's remotes: `tea issue <n> --repo SageleafSystems/<name> --login
git.sageleafsystems.com`. Without them it fails with `remote repository required: specify id via
--repo or execute from a local git repo`.

## Remotes: gitea vs. origin/github

This repo has two remotes: `gitea` (`git@gitea-sageleaf:...`) and `origin`
(`git@github.com:...`, where PRs are opened). `origin`'s fetch refspec maps to
`refs/remotes/github/*` instead of the usual `refs/remotes/origin/*`, so a branch pushed with
`git push -u origin <branch>` tracks as `github/<branch>`, not `origin/<branch>`. `gh pr create`
resolves the PR remote from that tracking ref's remote *name* and fails with `could not resolve
remote "github": no matching remote found`, since no remote is actually named `github`. Work
around it by passing `--repo SageleafSystems/<name> --head <branch> --base main` explicitly to
`gh pr create` instead of relying on tracking-ref auto-detection.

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
