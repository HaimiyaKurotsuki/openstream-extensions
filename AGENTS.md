# AGENTS.md — openstream-extensions

Extension content for OpenStream: declarative recipe manifests (primary) and compiled-in Rust
built-in crates (escape hatch). This repository is the only place where source-specific logic
(site names, selectors, domains, endpoints, catalogue crawling, search/resolve steps) lives.
The OpenStream core is source-neutral and never names a source.

This repository is the successor to `eiga-extensions` (Python extensions for `eiga-cli`).
Existing extensions are being migrated from Python; see `docs/migration-plan.md`.

## Status

Docs approved, implementation active. No workspace or recipes exist yet; the layout and
recipe schema v1 land with Phase 1/2 of the OpenStream migration plan. The progress checklist
at the top of `docs/migration-plan.md` says what is next.

## Starting work

- When the user says to start, continue, or follow the migration plan, don't ask which task
  to do. Read `docs/migration-plan.md`, take the first unchecked progress item (or its
  "Next task" line), and implement it.
- For non-blocking open questions, pick the proposed/default option, record the decision in
  the plan, and keep going. Stop only for a genuinely blocking choice (missing credentials,
  destructive action, or conflicting user instructions).
- Recipe manifests are declarative data (JSON only, no executable code); validating them and
  writing offline fixture tests is normal engineering work, so do not defer it.

## Planned layout

- `recipes/catalog.json` — index of default recipes (`id`, `version`, manifest URL).
- `recipes/<id>/manifest.json` — one declarative recipe per source extension, with
  `tests/` fixtures and expected outputs.
- `crates/openstream-extensions-bundle/` — embeds the default recipes and registers every
  compiled built-in with the OpenStream registry.
- `crates/openstream-ext-<id>/` — compiled built-in crate only when the recipe schema cannot
  express a source, with its own manifest/defaults, handlers, and offline tests/fixtures.
- `docs/` — migration plan and source research notes (if still needed).

## Rules

### Boundaries

- Extensions own all source-specific logic. Never add source logic, selectors, domains, or
  source names to the OpenStream repository.
- **Recipes are data, not code.** JSON only — no scripts, no executable content, no ad-hoc
  fields outside the OpenStream recipe schema. Declare `permissions.hosts` explicitly and
  keep every request inside that allowlist. Domains/endpoints/modes/defaults live in the
  recipe settings schema so users can override them through `extensions.<id>`.
- **Compiled built-ins are the exception**, used only when a recipe cannot express the source
  cleanly. They depend on the public `openstream-api` crate only; never depend on
  `openstream-core` or `openstream-bridge` internals. They return typed outcomes
  (`SearchResult` lists, `MediaRequest`, or typed flow/choice outcomes), never prompt inside
  search, and never call download/player internals.
- Search providers/recipes never prompt and must declare capabilities truthfully (`supports`,
  `year_mode`, `aggregate`, defaults).
- Use HTTPS URLs. Validate/normalize untrusted upstream data inside the extension/recipe.
- If a recipe needs behavior the schema lacks, propose a generic op in OpenStream's recipe
  schema; do not add source-specific branches or hacks to the core.

### Recipes and fixtures

- Every recipe ships `tests/` with captured fixture HTML/JSON and a `cases.json` of expected
  outputs (search results, per-source validation errors, resolve choices, `MediaRequest`).
  Default tests stay offline with fixture data only; live probes stay behind ignored
  tests/scripts or separate tooling.
- Every manifest must validate against the OpenStream recipe schema (CI check) and declare a
  canonical `updateUrl` pointing at its published manifest.
- `recipes/catalog.json` lists all default recipes and versions; update it when adding or
  version-bumping a recipe.

### Rust (compiled built-ins)

- Workspace, edition 2024. Keep files small and modular: split modules past roughly 300 lines
  or when they mix responsibilities.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace`, and `cargo doc --no-deps` before claiming done.
- Explicit error types per extension; no `unwrap`/`expect`/panics in production paths.
  `#![forbid(unsafe_code)]` unless documented otherwise.
- Port behavior from the Python extensions with `rust-port`: port their tests/fixtures first,
  keep observable behavior, and record deliberate differences.
- **Parity gate with `rust-anything`:** for each ported unit (recipe or built-in: search
  parsing/filtering, year handling, resolve choices, link parsing), record the original
  Python extension's behavior on fixtures/cases, replay the same inputs against the new recipe
  or built-in, diff, and pass `gate` before marking the unit done. The skill is vendored in
  `.agents/skills/rust-anything/` and the MCP server is wired for every agent (see
  `.agents/skills/README.md`); the CLI is a local prerequisite (`cargo install rust-anything`).
  Recordings are committed — use fixtures/made-up values and never real credentials or cookies
  in recorded inputs. If the full `whole-app` flow does not fit a source's GUI choices, still
  use `record`/`diff`/`gate` on the pure units.

### Workflow

- Update docs and tests whenever behavior changes. Update `docs/migration-plan.md` when a
  migration decision or risk changes.
- Don't overwrite unrelated uncommitted files.
- Commit immediately after every coherent change with a short descriptive message
  (`feat(recipe-<id>): ...`, `feat(ext-<id>): ...`, `test(...): ...`). Don't rewrite
  published tags or force-push.
- Version bumps go through a script once added; the extension API version lives in
  `openstream-api`, not in this repo.
- AI workflow uses project-local skills only. Canonical instructions are in `AGENTS.md`
  (`CLAUDE.md` and `GEMINI.md` import it; `.github/copilot-instructions.md` points to it).
  Skills live in `.agents/skills/` (read by OpenCode, Codex, Antigravity, Cursor, Gemini CLI,
  and Copilot; `.claude/skills` and `.github/skills` symlink to it). Keep MCP server entries in
  `opencode.json`, `.mcp.json`, `.codex/config.toml`, `.agents/mcp_config.json`,
  `.cursor/mcp.json`, and `.gemini/settings.json` in sync. Update `PROVENANCE.md` when
  adding/replacing a skill and never edit global skill copies for this repo's work.

## Verify

Planned commands (wired in Phase 2):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
# plus recipe schema validation + fixture harness once wired
```

Reference docs: `docs/migration-plan.md` and the OpenStream architecture doc
(`https://github.com/k-karthikn/OpenStream/blob/main/docs/architecture.md`).
