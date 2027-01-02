# Migration plan: eiga-extensions → openstream-extensions

## 0. Progress

Update this checklist after each coherent commit.

All four declarative recipes (`yts`, `moviesda`, `isaidub`, `dubbed`) are ported,
offline-tested, listed in `recipes/catalog.json`, and embedded in the bundle crate.
`anime` is deferred from v0.1 (see Step 5 below).

- [x] Step 1 — `yts` recipe vertical slice (unblocked: `openstream-api` recipe schema v1 exists)
- [x] Step 2 — `moviesda` recipe
- [x] Step 3 — `isaidub` recipe
- [x] Step 4 — `dubbed` aggregate recipe
- [x] Step 5 — `anime` deferred from v0.1 (requires `yt-dlp`; keep out of default bundle)

**Next task:** All v0.1 default recipes are complete and bundled. Future work: revisit
`anime` as a native Rust/HTTP compiled built-in (without `yt-dlp`), and add `rust-anything`
recordings/gates if pure Rust parity units are added.

Status: active implementation plan (docs approved 2027-01-01).

## 1. Scope

Migrate the five Python source extensions from `eiga-extensions` into OpenStream's hybrid
extension model. The old `eiga-extensions` repository stays untouched as reference. There is
no Python runtime in OpenStream.

- **Recipe manifests (primary format):** catalogue-crawler sources become declarative JSON
  manifests under `recipes/<id>/manifest.json`, executed by OpenStream's generic Rust recipe
  engine. Recipes are fetched/updated by URL at runtime and shipped as embedded defaults by
  the bundle crate. Recipes are data only: no executable code, with explicit host allowlists
  and schema-validated steps.
- **Compiled built-ins (escape hatch):** only sources that the recipe schema cannot express
  cleanly become Rust crates (e.g. sources needing an external playlist/download engine).
  They depend only on the public `openstream-api` crate and update with app releases.
- **Distribution:** `recipes/catalog.json` indexes default recipes; each recipe declares a
  canonical `updateUrl`; `crates/openstream-extensions-bundle/` embeds default recipes and
  registers compiled built-ins for OpenStream's pinned-rev dependency.

Rules kept from the old repo: extensions own all source-specific logic; return
`MediaRequest`/`SearchResult` (or declarative equivalents) and never call player/download
internals; search providers never prompt; defaults/settings live in extension metadata; tests
stay offline; keep files small and modular; commit per coherent change.

**Parity checking:** every migrated unit is verified with `rust-anything` (CLI + MCP server,
skill vendored in `.agents/skills/rust-anything/` and wired for each agent per
`.agents/skills/README.md`): record the Python extension's behavior on
fixtures/cases, replay the same inputs against the recipe (through the engine) or Rust
built-in, diff, and pass `gate` before marking it done. Recordings are committed; use fixture
values only (no real credentials or cookies).

## 2. Source inventory (old `eiga-extensions`)

| Extension | Id / alias | Responsibilities (from Python code) | Target format | Settings / notes |
|---|---|---|---|---|
| moviesda | `moviesda` / `tamil` | URL path templates (by letter/year/dubbed), catalogue crawl with entry/pagination selectors, junk-title filtering, smart matching, `resolve_chain` with download/entry/watch selectors | **Recipe** | domains/endpoints defaults in recipe settings; validation rules (first letter/year) |
| isaidub | `isaidub` / `english` | Same crawl model; `mode` switch dubbed (`atoz_dubbed`/`by_letter_dubbed`/`by_year_dubbed`/`dubbed_movies`) vs `english`; query validation | **Recipe** | `mode` default `dubbed`; `extensions.isaidub.mode=english` |
| dubbed | `dubbed` | Aggregate: combines moviesda + isaidub dubbed catalogues, tolerating per-source errors | **Aggregate recipe** (`requires` moviesda + isaidub) | skipped during global fan-out (`aggregate`) |
| yts | `yts` | Simple search selector; resolve parses embedded Alpine `JSON.parse('…')` / `srvMixin` data, groups/sorts releases by quality/seeds, chooses torrent vs web-stream fallback, handles series seasons | **Recipe** (exercises the richest ops) | domains/search path defaults; `year_mode=text`; port first as the schema stress test |
| anime | `anime` / `ani` | Channel playlist enumeration through external `yt-dlp` subprocess, episode listing with `live_status`, local title ranking, cookies-from-browser, timeouts | **Compiled built-in** (or deferred) | requires external engine; see Step 5 risk |

Also in the old repo: `tests/` (offline Python tests + regression fixtures), `lab/` (live
channel verification scripts + captured files), `notes/` (yt-dlp research), `logs/`.

## 3. Target workspace

```text
openstream-extensions/
├── Cargo.toml                          # workspace for compiled built-ins
├── recipes/
│   ├── catalog.json                    # index of default recipes
│   ├── yts/
│   │   ├── manifest.json               # declarative recipe (data only)
│   │   └── tests/                      # fixtures + cases.json + expected outputs
│   ├── moviesda/{manifest.json,tests/}
│   ├── isaidub/{manifest.json,tests/}
│   └── dubbed/{manifest.json,tests/}
├── crates/
│   ├── openstream-extensions-bundle/   # embeds recipes + registers compiled built-ins
│   └── openstream-ext-anime/           # compiled built-in if Step 5 chooses built-in path
├── docs/
│   ├── migration-plan.md
│   └── notes/                          # keep channel/research notes if still useful
└── .agents/skills/
```

- Recipe manifests live only under `recipes/`; they are not Rust crates. Users add them by
  URL (canonical `updateUrl`) and the bundle embeds them with `include_str!`/assets so a fresh
  OpenStream install seeds them offline.
- Compiled built-in crates expose an `Extension` implementation + manifest/defaults and tests
  with fixtures; the bundle crate registers them in `register(&mut Registry)`.
- Built-in crates depend on `openstream-api` via pinned git tag/rev (path override for local
  co-development alongside `../OpenStream`); never depend on `openstream-core` or
  `openstream-bridge`.
- Ids and aliases stay the same as today so user-facing behavior and config keys remain
  recognizable.

## 4. Mapping (Python extension concepts → recipe ops / built-in API)

| Old Python concept | New equivalent |
|---|---|
| `eiga-extension.json` (`id`, `name`, `version`, `api`, `description`, `requires`, `defaults`) | Recipe header (`schemaVersion`, `apiVersion`, `minAppVersion`, `id`, `name`, `version`, `description`, `updateUrl`, `requires`, `permissions.hosts`, settings schema/defaults) |
| Search provider fields (`supports`, `year_mode`, `aggregate`, defaults) | Recipe `capabilities` with the same semantics; aggregate via `requires` |
| `ctx.http`, `ctx.scraper`, `ctx.cache`, `ctx.settings`, dirs | Core execution context for recipes (with per-recipe host allowlist and limits); `ExtensionContext` helpers for built-ins |
| `ENTRY_SELECTOR`, `PAGINATION_SELECTOR`, `CrawlSpec`, `collect_catalogue`, junk lists, smart matching | `crawl` recipe op (start URL, entry/pagination selectors, junk titles, match mode, max pages/items) |
| `validate_search` rules (non-empty, 4-digit year, alpha first letter) | Recipe input validation rules mapped to typed per-source errors |
| Endpoint path templates (`by_letter`, `by_year`, `dubbed_movies`, modes) | URL template + settings-driven `mode`/endpoint selection in search steps |
| `resolve_chain` + `ChoiceSelectors` (downloads/entries/generic/watch pattern) | Resolve link-chain recipe ops producing `MediaRequest` choices/links |
| Regex parsing, embedded `JSON.parse(...)` / `srvMixin` extraction (yts) | Extraction ops: regex capture → embedded JSON parse → JSON path; CSS selectors |
| Release grouping/sorting (quality, seeds), stream fallback (yts) | Transform ops (group/sort/limit/format) + fallback resolve steps |
| Interactive prompts (`choose_link`, `choose_release`, episode choice) | Resolve `choices` ops rendered by Flutter's resolve sheet; built-ins use typed flow/choice outcomes |
| `ctx.extensions.get(id)` (`dubbed` aggregate) | Aggregate recipe `requires` resolved through OpenStream's unified registry |
| `ctx.prompts`, terminal output | Gone; built-ins return typed outcomes; recipes emit structured results |
| `yt-dlp` subprocess (anime) | Compiled built-in engine capability (if kept); not expressible as a recipe |

Config keys to preserve where possible: `extensions.<id>.*` and manifest/recipe defaults
(domains, endpoints, modes, channel settings). `data_dir`/`cache_dir` map to app dirs supplied
by core.

## 5. Port order and per-source notes

### Step 1 — `yts` recipe (vertical slice and schema stress test)

- Most demanding recipe: query/year validation (`year_mode=text`), search selector
  (`div.card.group` → `a.block[href][title]`), detail-page embedded JSON extraction
  (`JSON.parse` / `srvMixin`), release grouping/sorting by quality/seeds, torrent vs web
  stream fallback, series seasons.
- Port existing offline tests + fixtures first (per `rust-port`), including search parsing,
  year handling, and resolve choices.
- Validates the recipe op vocabulary (embedded JSON extraction, transforms, choices,
  fallback steps, media/stream kinds) before touching larger crawlers. If an op is missing,
  add a generic op to the OpenStream schema rather than a yts-specific rule.

### Step 2 — `moviesda` recipe

- Catalogue crawl recipe: by-letter/by-year/dubbed endpoints, entry/pagination selectors,
  junk-title filtering, smart matching; validation rules; link-chain resolve with
  download/entry/generic/watch selectors.
- Port regression fixtures (`tests/test_moviesda_*`); defaults in recipe settings; no
  source logic in OpenStream.

### Step 3 — `isaidub` recipe

- Same crawl recipe pattern with `mode` setting (`dubbed` default, `english` alternative) and
  mode-specific endpoints/validations; port regression fixtures (`tests/test_isaidub_*`).
- **Deliberate difference:** Python's English-mode year filter regex uses lookaround
  `(?<!\d){year}(?!\d)`, which Rust's `regex` crate does not support. The recipe uses the
  equivalent non-lookaround pattern `(?:^|[^0-9]){year}(?:[^0-9]|$)` (validated via
  OpenStream's templated regex filter support).
- **Deliberate difference:** `english` mode validates `ascii_first_letter` when `year` is
  omitted, matching `dubbed` mode and Python `validate_search`.

### Step 4 — `dubbed` aggregate recipe

- Aggregate recipe declares `requires: ["moviesda", "isaidub"]` and `capabilities.aggregate:
  true`, with empty `permissions.hosts`, `search: []`, and `resolve: []`.
- **Deliberate differences (runtime-owned aggregate behavior):** OpenStream's
  `Runtime::search_plan` and `Runtime::search_extension` expand non-aggregate dependency
  providers and skip aggregate provider search steps during fan-out. `search.rs` overwrites
  `result.source` with `<extension_id>/<provider_id>` and tolerates per-source failures via
  `Coverage` entries instead of Python's `[Moviesda]` / `[Isaidub]` title prefixes and console
  warnings. Resolve is performed by the dependency provider matching `result.source`.

### Step 5 — `anime` compiled built-in (deferred from v0.1)

- **Decision (2027-01-02): defer from v0.1.** Keep `anime` out of `recipes/catalog.json` and
  `DEFAULT_RECIPES`. The Python implementation shells out to `yt-dlp` for channel/playlist
  listing and stream resolution, which mobile apps cannot ship as a sidecar and OpenStream
  does not require on desktop. Revisit later only if a native Rust/HTTP compiled built-in
  without `yt-dlp` is viable.

- Behavior: channel catalogue search, playlist = series, video = episode, local ranking
  (trailers/PVs ranked below series), skip private/deleted slots and scheduled premieres, bare
  language queries (`tamil`, `hindi`, `english` incl. `EN Sub` titles).
- Settings: channel list, `playlist_scan`, timeouts, `cookies_from_browser` equivalents under
  `extensions.anime`.
- **Blocking risk:** old implementation shells out to `yt-dlp` for channel/playlist listing
  and stream URL resolution. Mobile apps cannot ship/run that sidecar. Decide before porting:
  1. native Rust/HTTP implementation of channel/playlist listing and resolution as a compiled
     built-in (with typed choice flow outcomes for episode selection), preferred if feasible
     without brittle private/API assumptions, or
  2. defer this source from v0.1 (possibly a desktop-only external-tool adapter later, but
     PC desktop targets should also work without requiring `yt-dlp`).
- Recipes are not viable for this source because it needs playlist enumeration/engine logic
  outside the declared HTTP/parse/transform op vocabulary.
- Keep `notes/` research and `lab/` captured data as fixture/reference material if useful;
  live probes become ignored/opt-in tooling.

## 6. Per-source definition of done

- **Recipe sources:** `manifest.json` validates against OpenStream recipe schema v1; header,
  capabilities, settings schema/defaults, `permissions.hosts`, and canonical `updateUrl` are
  present; `recipes/catalog.json` updated; `tests/` fixtures + expected outputs pass through
  the recipe harness offline.
- **Built-in sources:** crate compiles in the workspace and registers via the bundle crate;
  manifest id/version/description/defaults match or deliberately update old behavior;
  settings keys preserved; typed choice flows replace prompts; offline fixture tests green;
  no `openstream-core` changes required.
- Both: `rust-anything` record/diff/gate passes for the ported units; deliberate behavior
  differences are recorded in the fixture/crate docs or `docs/migration-plan.md`.

## 7. Testing, fixtures, and distribution

- **Recipes:** each `recipes/<id>/tests/` holds captured HTML/JSON fixtures and `cases.json`
  (inputs: query, year, settings; expected search results, validation/error codes, resolve
  choices, `MediaRequest`, fallback behavior). A shared fixture harness (provided by
  OpenStream core/dev tooling) executes them offline.
- **Built-ins:** unit/integration tests with fixture data + mocked HTTP in each crate; shared
  contract tests verify manifest validity, unique ids, capability flags, and no prompts.
- **Parity:** `rust-anything` recordings map old Python fixtures → expected outputs; replay
  through the new recipe/built-in and diff; commit recordings (fixture/made-up values only).
- **Live/manual verification** stays opt-in (ignored tests or scripts under `lab/`), never in
  default CI.
- **Publishing:** `recipes/catalog.json` lists `id`, `version`, and manifest URL; every default
  recipe has a canonical `updateUrl` (layout finalized with OpenStream architecture item 5).
  The bundle crate embeds the default recipes + catalog; update URLs point at the published
  manifests in this repository.
- Commands once wired: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets
  --all-features -- -D warnings`, `cargo test --workspace`, recipe schema validation, recipe
  fixture harness.

## 8. Open questions

1. Anime/`yt-dlp` strategy: native Rust/HTTP compiled built-in vs. defer from v0.1. Needed
   before Step 5.
2. Recipe schema v1 final op vocabulary (OpenStream Phase 1): embedded JSON extraction,
   transform/grouping ops, fallback steps, choice labels/ordering — validated against the
   `yts` vertical slice first.
3. Canonical `updateUrl` layout: raw manifest on a pinned branch vs. tag vs. release asset;
   and how `catalog.json` is served.
4. Whether embedded default recipes seeded from the bundle behave as removable/updatable
   recipes (proposed yes in OpenStream architecture).
5. Versioning cadence/tags for the bundle crate pinned by OpenStream.
