# Migration plan: eiga-extensions → openstream-extensions

Status: **proposal for review**. Date: 2027-01-01.

## 1. Scope

Port the five Python source extensions from `eiga-extensions` into Rust crates compiled into
OpenStream. The old `eiga-extensions` repository stays untouched as reference. There is no
Python runtime in OpenStream; each extension becomes a Rust crate depending only on the
public `openstream-api` crate from the OpenStream repository.

Rules kept from the old repo: extensions own all source-specific logic; extensions return
`MediaRequest` / `SearchResult` and never call player/download internals; search providers
never prompt; defaults/settings live in extension metadata; tests stay offline; keep files
small and modular; commit per coherent change.

**Parity checking:** every ported extension unit is verified with `rust-anything` (CLI + MCP
server, skill vendored in `.agents/skills/rust-anything/`): record the Python extension's
behavior on fixtures/cases, replay the same inputs against the Rust port, diff, and pass `gate`
before marking it done. Recordings are committed; use fixture values only (no real credentials
or cookies).

## 2. Source inventory (old `eiga-extensions`)

| Extension | Id / alias | Responsibilities | Global search provider | Settings / notes |
|---|---|---|---|---|
| moviesda | `moviesda` / `tamil` | Catalogue search and latest releases | `supports=(query, year)`, `year_mode=catalogue` | domains/endpoints defaults in manifest |
| isaidub | `isaidub` / `english` | Dubbed/English catalogues | `supports=(query, year)`, `year_mode=catalogue`, `defaults={"mode":"dubbed"}` | mode switch (`dubbed` default, `english` via `extensions.isaidub.mode`) |
| dubbed | `dubbed` | Combined dubbed search across moviesda + isaidub; depends on both | `aggregate=True` (skipped during global fan-out) | standalone command unchanged |
| yts | `yts` | Search and magnet/web-stream resolution | `supports=(query, year)`, `year_mode=text`, custom `resolve` | domains/endpoints defaults (site/search path) |
| anime | `anime` / `ani` | Channel-based anime search; playlist = series, video = episode | `supports=(query, year)`, `year_mode=text` | channel list, `playlist_scan`, timeouts, `cookies_from_browser`; requires `yt-dlp` |

Also in the old repo: `tests/` (offline Python tests + regression fixtures), `lab/` (live
channel verification scripts + captured files), `notes/` (`yt-dlp` research), `logs/`.

## 3. Target workspace

```text
openstream-extensions/
├── Cargo.toml                          # workspace, edition 2024
├── crates/
│   ├── openstream-extensions-bundle/   # depends on all ext crates; registers them
│   ├── openstream-ext-yts/             # port order step 1 (vertical slice)
│   ├── openstream-ext-moviesda/
│   ├── openstream-ext-isaidub/
│   ├── openstream-ext-dubbed/          # depends on moviesda + isaidub crates
│   └── openstream-ext-anime/           # depends on native resolver decision (see risks)
├── docs/
│   ├── migration-plan.md
│   └── notes/                          # keep channel/research notes if still useful
└── .agents/skills/
```

- Each extension crate exposes an `Extension` implementation + manifest/defaults and tests
  with fixtures; the bundle crate lists them in a `register(&mut Registry)` function.
- Depend on `openstream-api` via pinned git tag/rev (path override for local co-development
  alongside `../OpenStream`); never depend on `openstream-core` or `openstream-bridge`.
- Extension crate names use `openstream-ext-<id>`; extension ids and aliases stay the same
  as today so user-facing behavior and config keys remain recognizable.

## 4. API mapping (eiga API 1.1 → openstream-api)

| Old Python concept | Rust replacement |
|---|---|
| `Link`, `SearchResult`, `Page`, `MediaRequest`, `RequestOptions` | Same shapes in `openstream-api` (Rust structs/enums; `MediaRequest.kind ∈ media/stream/magnet`) |
| `ctx.http`, `ctx.scraper`, `ctx.cache`, `ctx.settings`, dirs, log | `ExtensionContext` helpers |
| `ctx.prompts` (terminal prompts) | Typed flow/choice outcomes rendered by Flutter (design in OpenStream Phase 1) |
| `ctx.extensions.get(id)` | Typed registry lookup for dependent extensions (used by `dubbed`) |
| `resolve_chain`, `resolve_all` | Shared `openstream-api`/core helpers |
| `fetch_remote_json(ctx, url, validator, ...)` | Remote JSON helper with validation + cache |
| Manifest fields (`id`, `name`, `version`, `api`, `description`, `requires`, `defaults`) | Rust manifest struct + API range check; `requires` resolved by bundle registration order/dependency |
| Search provider fields (`supports`, `year_mode`, `aggregate`, `resolve`, `defaults`) | Same semantics in Rust registration; search never prompts |
| `MediaRequest` handoff | Returned to core; extension does not download/play |

Config keys to preserve where possible: `extensions.<id>.*` and manifest defaults (domains,
endpoints, modes, channel settings). `ctx.data_dir`/`cache_dir` map to app dirs supplied by
core.

## 5. Port order and per-extension notes

### Step 1 — `yts` (vertical slice)

- Smallest complete slice: query/year provider (`year_mode=text`), custom `resolve`, magnet and
  web-stream `MediaRequest` kinds, domain/endpoint defaults and settings.
- Port existing offline tests + regression fixtures first (per `rust-port`), including search
  parsing, year handling, and resolve behavior.
- Validates the extension API for external search, custom resolve, and external handoff
  before touching larger crawlers.

### Step 2 — `moviesda`

- Commands: search + latest; global provider with `year_mode=catalogue`.
- Port catalogue crawling/concurrency, smart matching filters, link choice flows, and
  regression fixtures (`tests/test_moviesda_*`).
- Keep domains/endpoints in defaults/settings; no hardcoded site logic in core.

### Step 3 — `isaidub`

- Commands: dubbed/English modes; default mode `dubbed`; `extensions.isaidub.mode=english`
  switches catalogue.
- Global provider `year_mode=catalogue`, `defaults={"mode":"dubbed"}`; port regression
  fixtures (`tests/test_isaidub_*`).

### Step 4 — `dubbed`

- Combined search over moviesda + isaidub; depends on both crates via registry.
- Provider is `aggregate=True` (skipped in global fan-out) but standalone command still works.
- Port combined-search and regression tests (`tests/test_dubbed_*`).

### Step 5 — `anime`

- Provider `supports=(query, year)`, `year_mode=text`; channel catalogue search, playlist =
  series, video = episode; local ranking (titles; trailers/PVs ranked below series); skip
  private/deleted slots and scheduled premieres; bare language queries (`tamil`, `hindi`,
  `english` incl. `EN Sub` titles).
- Settings: channel list, `playlist_scan`, timeouts, `cookies_from_browser` equivalents under
  `extensions.anime`.
- **Blocking risk:** old implementation shells out to `yt-dlp` for channel/playlist listing
  and stream URL resolution. Mobile apps cannot ship/run that sidecar. Decide before porting:
  1. native Rust/HTTP implementation of channel/playlist listing and resolution (preferred if
     feasible without brittle private/API assumptions), or
  2. defer this extension from v0.1 (possibly desktop-only external-tool adapter later, but
     note PC desktop targets also need to work without requiring `yt-dlp`).
- Keep `notes/` research and `lab/` captured data as fixture/reference material if useful;
  live probes become ignored/opt-in tooling.

## 6. Per-extension definition of done

- Crate compiles in the workspace and registers via the bundle crate.
- Manifest id/version/description/defaults match or deliberately update the old behavior;
  settings keys preserved.
- Commands/options and search-provider semantics ported; interactive prompts converted to
  typed choice flows; search providers never prompt.
- Ported offline tests + regression fixtures green (`cargo test --workspace`), no live network.
- `rust-anything` record/diff/gate passes for the ported units; any deliberate behavior
  difference is recorded (known-diff/README/`docs/migration-plan.md`).
- Behavior differences recorded in the crate README or `docs/migration-plan.md`.
- No changes required in `openstream-core`; if the API is missing something, fix
  `openstream-api` in OpenStream and bump its version deliberately.

## 7. Testing and fixtures

- Port Python tests fixture-by-fixture: captured HTML/JSON into `tests/fixtures/` inside each
  crate; use a mocked HTTP transport (no network).
- Shared contract tests in the bundle/core test harness verify manifest validity, unique ids,
  provider capability flags, and that search never prompts.
- Live/manual verification stays opt-in (ignored tests or scripts under `lab/`), never in
  default CI.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D
  warnings`, `cargo test --workspace`.

## 8. Open questions

1. Anime/`yt-dlp` strategy (native Rust replacement vs defer). Needed before Step 5.
2. Exact typed choice-flow API from OpenStream (needed before porting command selection flows
   in Steps 2–5).
3. Whether `dubbed` should keep depending on `moviesda`/`isaidub` crates directly or call them
   through the registry only (proposed: registry lookup like the old `ctx.extensions.get`).
4. Versioning cadence/tags for the bundle crate pinned by OpenStream.
