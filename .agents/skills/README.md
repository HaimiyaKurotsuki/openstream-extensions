# Project-local AI skills

This directory holds the skills OpenStream extension developers and agents use in this repository.
They are committed to the repo so every checkout has the same workflow and stack guidance.
Nothing here is installed globally.

## Agent compatibility

The canonical instructions are in [`../../AGENTS.md`](../../AGENTS.md). Skills use the
cross-tool `.agents/skills/` layout:

- OpenCode, Codex, Antigravity (App/CLI/IDE), Cursor, Gemini CLI, and GitHub Copilot read
  `.agents/skills/` directly. OpenCode also lists it explicitly in `opencode.json` so these
  copies take precedence over same-named global skills (especially the Rust and workflow
  skills).
- Claude Code reads `.claude/skills/`, which is a symlink to this directory.
- Copilot in VS Code reads `.github/skills/`, which is also a symlink to this directory.

Add or update skills only here; do not create per-agent copies. `CLAUDE.md` and `GEMINI.md`
import `AGENTS.md`, and `.github/copilot-instructions.md` points to it.

The `rust-anything` skill uses the local `rust-anything` CLI (`cargo install rust-anything`);
its `rust-anything mcp` MCP server is wired for every agent:

| Agent | Config |
|---|---|
| OpenCode | `opencode.json` |
| Claude Code | `.mcp.json` + `.claude/settings.json` |
| Codex | `.codex/config.toml` (project-scoped; loaded when trusted) |
| Antigravity | `.agents/mcp_config.json` |
| Cursor | `.cursor/mcp.json` |
| Gemini CLI | `.gemini/settings.json` |

Keep these files in sync whenever an MCP server is added or changed.

## Groups

- **Rust:** `rust-skills`, `rust-best-practices`, `rust-review`, `rust-port`, `rust-anything`

`rust-anything` is the parity-check harness for the Python → Rust extension ports: record the
original extension's behavior on fixtures, replay the same inputs against Rust, diff, and gate.
Use it as the check behind `rust-port` for each extension unit.
- **Delivery workflow:** `systematic-debugging`, `test-driven-development`, `code-review`,
  `writing-plans`, `using-git-worktrees`, `finishing-a-development-branch`

`rust-port` is included because the existing Python extensions are being ported to Rust.

See [PROVENANCE.md](PROVENANCE.md) for sources, pinned commits, and licenses.

## Adding a skill

- Put it at `.agents/skills/<name>/SKILL.md` with YAML frontmatter `name` and `description`.
- Prefer a skill with a known open-source license; copy its license into the skill directory.
- Update `PROVENANCE.md` in the same change.
- Keep skills specific to this project. Do not copy unrelated skills just to fill the directory.
- Never add project skills to `~/.agents/skills` or edit global skill copies for repo work; the
  project-local symlinks cover agents that expect their own directory.
