# openstream-extensions

Compiled-in Rust source extensions for [OpenStream](https://github.com/k-karthikn/OpenStream).

OpenStream's core is source-neutral. Everything source-specific — catalogue discovery,
selectors, domains/endpoints, search providers, and resolution flows — lives here in
individual Rust crates. The OpenStream app links the `openstream-extensions-bundle` crate and
registers every extension at startup; extensions cannot be installed or updated at runtime.

This repository is the successor to `eiga-extensions` (Python extensions for `eiga-cli`). The
existing extensions are being ported to Rust; see
[docs/migration-plan.md](docs/migration-plan.md).

## Status

Scaffold + architecture review. Implementation starts after the OpenStream architecture plan
is approved.

## Planned layout

```text
crates/
  openstream-extensions-bundle/   # registers every extension with the OpenStream registry
  openstream-ext-<id>/            # one crate per source extension, with offline tests
```

## Docs

- [docs/migration-plan.md](docs/migration-plan.md) — porting plan from the Python extensions
- [AGENTS.md](AGENTS.md) — repository rules for contributors and coding agents
- [.agents/skills/README.md](.agents/skills/README.md) — project-local AI skills and provenance

## License

MIT — see [LICENSE](LICENSE).
