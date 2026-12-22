# S1 — Maintain documentation

## Procedure

1. Put only approved, durable product rules in `docs/canon/`. Keep unreviewed designs in `docs/drafts/`, implementation explanations in `docs/arch/`, user guides in `docs/man/`, and procedures in `docs/SOPs/`.
2. Before promoting a draft, compare each behavior claim with the implementation and user guide. Mark unresolved proposals as draft; do not mix them into canon.
3. Write one observable rule per paragraph or short list. Remove duplicated implementation detail and historical rationale unless needed to apply the rule.
4. When moving a document, update code, script, guide, prototype, and backlog references. Search for the old path and check local links.
5. Keep exploratory mockups in `design/prototypes/` and product screenshots in `assets/screenshots/`. Store backlog reviews and their linked tasks in the Backlog repository using the `backlog` CLI.

## Current design audit

- `docs/drafts/DESIGN.md` is too dense for canon and mixes current and planned behavior. Its UX table records the known differences for STORY-058 through STORY-063. Promote rules individually after verification.
- Exact dimensions, keybindings, and theme values drift. Check `src/layout/`, `src/domain/keymap.rs`, and `src/ui/theme.rs`; link to an owning constant when repeating the value adds no design guidance.
- The SEO/AEO review is a historical snapshot. STORY-065 calls for rechecking its claims before publication.
