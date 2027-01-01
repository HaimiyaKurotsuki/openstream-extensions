# AGENTS.md — openstream-extensions

Compiled-in Rust extension crates for OpenStream. This repository is the only place where
source-specific logic (site names, selectors, domains, endpoints, catalogue parsing, search
providers, resolution flows) lives. The OpenStream core is source-neutral and never names a
source.

This repository is the successor to `eiga-extensions` (Python extensions for `eiga-cli`).
Existing extensions are being ported from Python to Rust; see `docs/migration-plan.md`.

## Status

Scaffold + architecture review. No workspace exists yet; the layout and API land in Phase 2
of the OpenStream migration plan.

## Planned layout

- `crates/openstream-extensions-bundle/` — depends on every extension crate and registers
  them with the OpenStream registry.
- `crates/openstream-ext-<id>/` — one crate per extension with its own manifest/defaults,
  handlers, and offline tests/fixtures.
- `docs/` — migration plan and source research notes (if still needed).

## Rules

### Boundaries

- Extensions depend on the public `openstream-api` crate only. Never depend on
  `openstream-core` or `openstream-bridge` internals, and never add source logic to the
  OpenStream repository.
- Extensions return typed outcomes: `SearchResult` lists from search providers,
  `MediaRequest` for resolved media, or typed flow/choice outcomes for interactive
  commands. They never prompt inside search and never call download/player internals.
- Keep source-specific defaults (domains, endpoints, channel lists, modes) in the extension
  crate's manifest/defaults so they can be overridden through `extensions.<id>` config.
- Search providers never prompt and must declare capabilities truthfully (`supports`,
  `year_mode`, `aggregate`, `defaults`).
- Use HTTPS URLs. Validate/normalize untrusted upstream data inside the extension.

### Rust

- Workspace, edition 2024. Keep files small and modular: split modules past roughly 300 lines
  or when they mix responsibilities.
- Run `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace`, and `cargo doc --no-deps` before claiming done.
- Explicit error types per extension; no `unwrap`/`expect`/panics in production paths.
  `#![forbid(unsafe_code)]` unless documented otherwise.
- Tests stay offline: fixture HTML/JSON and mocked HTTP only; never hit live sites in default
  tests. Keep live probes behind ignored tests or separate scripts.
- Port behavior from the Python extensions with `rust-port`: port their tests/fixtures first,
  keep observable behavior, and record deliberate differences.
- **Parity gate with `rust-anything`:** for each ported extension unit (search parsing, year
  handling, resolve, link parsing), record the original Python extension's behavior on
  fixtures/cases, replay the same inputs against the Rust port, diff, and pass `gate` before
  marking the unit done. The skill is vendored in `.agents/skills/rust-anything/` and the MCP
  server is wired in `opencode.json`; the CLI is a local prerequisite
  (`cargo install rust-anything`). Recordings are committed — use fixtures/made-up values and
  never real credentials or cookies in recorded inputs. If the full `whole-app` flow does not
  fit a ported command's GUI choices, still use `record`/`diff`/`gate` on the pure units.

### Workflow

- Update docs and tests whenever behavior changes. Update `docs/migration-plan.md` when a
  port decision or risk changes.
- Don't overwrite unrelated uncommitted files.
- Commit immediately after every coherent change with a short descriptive message
  (`feat(ext-<id>): ...`, `test(ext-<id>): ...`). Don't rewrite published tags or force-push.
- Version bumps go through a script once added; the extension API version lives in
  `openstream-api`, not in this repo.
- AI workflow uses project-local skills only: `.agents/skills/` is pinned by `opencode.json`;
  update `PROVENANCE.md` when adding/replacing a skill and never edit global skill copies
  for this repo's work.

## Verify

Planned commands (wired in Phase 2):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

Reference docs: `docs/migration-plan.md` and the OpenStream architecture doc
(`https://github.com/k-karthikn/OpenStream/blob/main/docs/architecture.md`).
