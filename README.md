# openstream-extensions

Recipe manifests and compiled built-in extensions for
[OpenStream](https://github.com/k-karthikn/OpenStream).

OpenStream's core is source-neutral. Everything source-specific — catalogue discovery,
selectors, domains/endpoints, search steps, resolution flows — lives here:

- **`recipes/<id>/manifest.json`** — declarative recipe extensions (the primary format).
  OpenStream fetches them from HTTPS URLs (add/update/remove in the sidebar) and the
  extensions bundle embeds the default set so a fresh install works offline.
- **`crates/openstream-ext-<id>/`** — compiled Rust built-ins only for sources a recipe cannot
  express cleanly (for example external-engine or complex playlist sources). They use the same
  extension API and update with app releases.
- **`crates/openstream-extensions-bundle/`** — embeds the default recipes and registers every
  compiled built-in with the OpenStream registry.

This repository is the successor to `eiga-extensions` (Python extensions for `eiga-cli`). The
existing extensions are being migrated to recipes (and built-ins where needed); see
[docs/migration-plan.md](docs/migration-plan.md).

## Status

Scaffold + architecture review. Implementation starts after the OpenStream architecture plan
and recipe schema v1 are approved.

## Planned layout

```text
recipes/
  catalog.json                    # index of default recipes
  <id>/manifest.json              # declarative recipe + tests/fixtures
crates/
  openstream-extensions-bundle/   # embeds default recipes + registers compiled built-ins
  openstream-ext-<id>/            # compiled built-in only where a recipe cannot express it
```

## Docs

- [docs/migration-plan.md](docs/migration-plan.md) — migration plan from the Python extensions
- [AGENTS.md](AGENTS.md) — repository rules for contributors and coding agents
- [.agents/skills/README.md](.agents/skills/README.md) — project-local AI skills and provenance

## License

MIT — see [LICENSE](LICENSE).
