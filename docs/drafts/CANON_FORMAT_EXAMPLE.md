# Canon format example

The [canon index](../canon/README.md) defines the approved format. This example remains a draft because its additional behavior details have not been approved.

Use one focused page per durable interface rule. Keep each page short enough to review as a contract, not as a design diary. Fields:

1. **Rule** — one sentence describing the user-visible behavior.
2. **Applies when** — the surface and state that trigger it.
3. **Expected result** — observable outcomes, including cancellation or failure.
4. **Exceptions** — only if a real exception exists.

## Worked example: Escape on an active surface

**Rule:** Escape unwinds one visible surface at a time.

**Applies when:** A menu is open above Files, Recent, search, or the document.

**Expected result:** The first Escape closes the menu and restores focus to its owning surface. It does not also close that surface or change the document. A later Escape may unwind the next surface.

**Exceptions:** A confirmation dialog handles Escape as cancel, leaving the dirty document and pending action intact.

This example elaborates the approved [active-surface rule](../canon/INTERACTION.md). Review its added details before promoting it.
