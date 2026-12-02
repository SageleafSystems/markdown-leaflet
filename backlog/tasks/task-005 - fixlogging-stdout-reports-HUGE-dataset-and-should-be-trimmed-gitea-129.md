---
id: TASK-005
title: 'fix(logging): stdout reports HUGE dataset and should be trimmed (gitea #129)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:44Z'
updated_date: '2026-12-02T16:57:25Z'
labels: []
dependencies: []
type: bug
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#129.

- there's an 47k+ line object that is printed in the logs... we don't want to show too much data in the logs, just one liners for standard logs
- verbose log mode can include the full output. But standard logs sent to stout should report simply one liners.
- Let's ensure the logging is professional and succinct.

NOTE: DO NOT read the output directly; it's ~47k lines

```bash
...
             0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ],
            width: 1024,
            height: 1024,
        },
    ),
```
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Standard logs print one-liners instead of dumping large (47k+ line) objects
- [ ] #2 Verbose log mode still includes the full output when explicitly enabled
<!-- AC:END -->
