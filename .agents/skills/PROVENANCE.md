# Skill provenance

All skills under `.agents/skills/` are project-local vendored copies of open-source Agent Skills.
The global `~/.agents/skills` directory is intentionally not modified. Licenses are kept inside
each copied skill directory.

Versions below were fetched on 2027-01-01.

| Skill(s) | Source | Commit | License | Notes |
|---|---|---|---|---|
| `rust-skills` | https://github.com/leonardomso/rust-skills | `0e94a9e517cb2539bfd30694f5d785f610c27374` | MIT | `SKILL.md`, `rules/`, `references/`, `LICENSE` |
| `rust-anything` | https://github.com/erkamyaman/rust-anything | `48ca811a623498d378918a48a6a7f8cfd66003b5` | MIT | v6.5.0; `skills/rust-anything` (`SKILL.md`, `whole-app.md`, `new-app.md`, `languages/`) with `LICENSE-MIT`; CLI + MCP server `rust-anything mcp` wired through project configs for OpenCode, Claude Code, Codex, Antigravity, Cursor, and Gemini CLI |
| `rust-best-practices`, `rust-review`, `rust-port` | https://github.com/morganlinton/BeautifulRust | `355776404b0a115df476401f86e3cbe2bc9cd15d` | MIT | Skill folders plus `references/` for best-practices; `LICENSE` added alongside |
| `systematic-debugging`, `test-driven-development`, `writing-plans`, `using-git-worktrees`, `finishing-a-development-branch` | https://github.com/obra/superpowers | `522986dabe61efd8bee711a6ffe30df679cf6195` | MIT | Vendored from the OpenCode-adapted local copies (tool names/paths adapted); upstream `LICENSE` included |
| `code-review` | https://github.com/mattpocock/skills | `558baad362af1352fb24c7998d758ba15ed8d581` | MIT | Vendored from the OpenCode-adapted local copy; upstream `LICENSE` included |

## Updating

1. Re-fetch the upstream repository at a pinned commit.
2. Replace only the changed skill directories and keep the upstream license next to the skill.
3. Update this table with the new commit SHA and date.
4. Re-run the skill frontmatter check before committing.

Third-party skills are reference material for agents. They do not define OpenStream product behavior;
`AGENTS.md` and the docs take precedence when rules differ.
