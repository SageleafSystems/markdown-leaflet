# SEO / AEO review — Markdown Leaflet

A pass over how this repo is likely to be *found*: by search engines (SEO) and by
AI answer engines / assistants (AEO) when someone describes the use case rather
than the product name. Scope: public-facing metadata and docs only — no code
changes beyond the README `## Use cases` section added alongside this review.

Status: draft for review. Nothing below has been applied except the README
section; everything else is a recommendation with the exact change proposed.

## Why this matters for this project

Nobody searches for "markdown-leaflet" before they've heard of it. They search
for the problem: *"markdown preview app linux"*, *"obsidian alternative read
only"*, *"view markdown folder without vscode"*. Both Google and AI assistants
(ChatGPT, Claude, Perplexity) increasingly answer those queries by summarizing
a README's framing, not just matching keywords — so the README's own words are
doing double duty as ad copy and as the training/retrieval text an AI quotes
from. That's the main lever here; GitHub topics and the repo description are
smaller but free wins.

## Findings

### 1. GitHub repo description has a typo and undersells it
Current (via `gh repo view`):
> An effecient, native desktop browser for Markdown files and folders.

- "effecient" is misspelled — this is the text shown in search results, GitHub's
  own search, and social link unfurls. A typo here is a bad first impression and
  actively hurts keyword matching ("efficient" never appears correctly).
- "browser" is ambiguous (web browser?) where the README correctly says "viewer."

**Recommended fix** (update via repo Settings → or `gh repo edit --description`):
> A fast, native Markdown viewer for Linux and macOS — browse folders of
> Markdown, search across files, and follow the heading outline without an editor.

This keeps it under ~160 characters (search snippet length), names the platforms
(a real search term), and uses "viewer" consistently with the README.

### 2. No GitHub topics set
`repositoryTopics` is `null`. Topics are one of the few targeted-discovery
surfaces GitHub exposes (browsable, and indexed): `github.com/topics/markdown-viewer`
etc. Zero topics means zero chance of being found by anyone browsing topics, and
is a (small) negative signal for GitHub's own repo search ranking.

**Recommended topics** (`gh repo edit --add-topic <name>`, repeat per topic):
`markdown`, `markdown-viewer`, `markdown-preview`, `desktop-app`, `rust`, `iced`,
`linux`, `macos`, `note-taking`, `obsidian-alternative`

(10 is GitHub's practical display limit before truncation; the last two target
the audience that searches by analogy rather than by format.)

### 3. No homepage URL set
`homepageUrl` is empty. Even without a dedicated landing page, setting this to
the GitHub Pages / releases URL (or leaving it until TASK-029's Product Hunt
landing page ships) gives search engines and link-preview cards a canonical
destination. Low priority until TASK-029 lands; flagging so it isn't forgotten.

### 4. README lacked problem-first framing (now addressed)
Search and AI-answer surfaces both reward content that states the *problem*
before the *product*. The README opened with the product name and a feature
list, but nothing a search engine or an LLM could map onto "I want to read
Markdown without an editor" style queries. The new `## Use cases` section
(added in this change) gives four concrete, intent-shaped scenarios — each one
is close to how a real query or an AI assistant's internal reasoning would
phrase the need ("browse a notes vault," "quick-read a changelog," "edit a
note in place"). This is the single highest-leverage change in
this review: it's the text most likely to be quoted or paraphrased verbatim by
an AI assistant answering "what can I use to read Markdown files without
VS Code."

### 5. No alt text strategy issue, but check it stays accurate
The hero image alt text (`"Markdown Leaflet in Slate, with Paper, Linen,
Harbor, and Nightfall theme previews"`) is good practice — it's specific and
keyword-bearing (theme names a user might search for) rather than generic
("screenshot"). No change needed; noting it so it isn't regressed later.

### 6. No structured "what is this" sentence an AI can quote standalone
AI answer engines favor a single, self-contained sentence that defines the
product without requiring surrounding context (this is effectively how
featured-snippet and AI-overview extraction works too). The README's current
opening line:

> A native desktop viewer for reading Markdown files and browsing folders of
> Markdown. Open a file, follow its heading outline, or search a folder without
> moving into an editor.

is already close to ideal — concrete, no marketing fluff, names the mechanism.
No change recommended here; it's a strength worth preserving as other sections
are edited.

### 7. Nothing instructs crawlers/AI at the repo level (optional, low priority)
There's no `llms.txt` (an emerging convention some sites use to point AI
crawlers at canonical summaries) and no GitHub Pages site to carry one. Given
this is a GitHub-hosted OSS project rather than a marketing site, this is
genuinely optional — the README already serves that role for repos. Only worth
revisiting if/when the Product Hunt landing page (TASK-029) ships, since a
standalone site is where `llms.txt` and OpenGraph/Twitter card meta tags
actually apply.

## Applied in this change

- [x] Added `## Use cases` section to `README.md` (4 intent-shaped scenarios).

## Recommended next steps (not applied — need your decision)

1. Fix the GitHub repo description typo and tighten the wording (#1).
2. Add the 10 suggested GitHub topics (#2).
3. Revisit `homepageUrl` once TASK-029's landing page exists (#3).

None of these require code changes — they're repo-settings edits I can make via
`gh repo edit` if you approve the wording above, or you can apply them directly
in GitHub's Settings page.
