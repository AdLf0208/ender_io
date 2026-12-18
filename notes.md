# Ender IO → Horizon

Port of **Ender IO 8.2.12-beta** (`Team-EnderIO/EnderIO`, **CC0** in the jar's
`mods.toml`, **Unlicense** text in the repo), Minecraft 1.21.1 NeoForge, from
the exact ATM10 jar: `enderio-8.2.12-beta.jar`, **6,598,496 B**, SHA-1
`4e1d16a227eb36a6ac16d9f615765480027b8e82` (matches the pack's `modrinthHash`),
SHA-256 `5fe098153dddc2e7ccd9d38b0341dbc61f3072150958c916e5ef63f395e4eab1`,
CurseForge hash `47327023`. Provenance and the carried files:
[`../_shared/carry-work/enderio/SOURCE.md`](../_shared/carry-work/enderio/SOURCE.md).

**Slice 1 scope.** The **item conduit**: the `enderio:conduit` block, its
six-side connection state, its per-side configuration, and item transfer
between the inventories it joins, on the port's own tick. Everything else in
Ender IO is a gap (see the list below).

**Class + tier:** `content` / **`deep`** (`ports/ledger.csv`; provenance
`ports/_shared/source-map/atm10-sources.csv` row `enderio`). Approach per
Horizon's `docs/modpacks.md`: a `deep` mod is a long campaign of agent ports,
so this is slice 1 of it — carried content (block, item, model, texture, lang,
loot, tab) plus a native bundle (block entity + level tick + commands), not a
data-only carry and not a whole-mod port.

> **0.2.0 (2026-11-18):** Horizon retired `.hnmod` (mod-API merge #16941). The
> port is now one flat SDK `.hmod` (`api = "0.2"`); the sections below describe
> the **retired 0.1.0 `.hnmod` tree** and remain the record of how slice 1 was
> built and proved. What moved, the hook table, the 0.2.0 ladder and the new
> traps are in [`## Migration to the SDK format`](#migration-to-the-sdk-format-020-2026-11-18).

**Licence:** Unlicense → **rank 0** (public domain); the jar declares CC0, an
equivalent dedication, and 0.2.1 states one licence for the whole package (see
`## Review fixes (2026-11-18)`). Local-only until
the maintainer approves publishing (ARCHITECTURE.md §8); rank 0 carries no
downstream obligation. **Why now:** the licence-first, core-before-add-ons
queue puts it at rank 8 (`python3 ports/tools/port_queue.py`): rank 0, a core
mechanics mod with no required parent.

**Upstream analysis:** repository <https://github.com/Team-EnderIO/EnderIO>,
commit `8989fcebda3eb9e678fea4138f577c47a22a5e8d` (2026-11-04, shallow clone
in `ports/_shared/upstream/enderio`, deleted after the notes were written). The
files read, the extracted behaviour (connection rules, the per-side defaults,
the 4-items-per-20-tick cycle, round robin, self-feed) and the mapping to this
port are in [`FINDINGS.md`](FINDINGS.md). No Java was copied or translated; the
jar's `-sources` artifact was not downloaded.

## What slice 1 does

- **The block.** `enderio:conduit` (template `minecraft:stone`, hardness 1.5,
  blast resistance 10, no occlusion, a 3 px core outline) with six boolean
  state properties — `down`, `up`, `north`, `south`, `west`, `east` — and a
  `multipart` blockstate that draws the 3 px core plus one 2 px arm per
  connected side. The block carries a self-drop loot table.
- **Connections.** A face connects to another `enderio:conduit` or to a block
  with an item container reachable from the touching side (the pin's
  `native_container_slots`, API 48). The connection state is recomputed after
  every level tick and written only when it changed, so placing or removing a
  chest shows up within a tick.
- **Configuration.** Per side, in the conduit's block entity (saved with the
  chunk), with upstream's `ItemConduitConnectionConfig.DEFAULT`: **extract on
  every connected side, insert off, round robin off, self-feed off**.
  `/enderio info <x> <y> <z>` prints the connections and the configuration;
  `/enderio config <x> <y> <z> <side> <insert|extract|round> <on|off>` sets
  one (the conduit screen is a later slice).
- **Transfer.** Once every **20 ticks** (upstream `ticks_per_cycle`), each
  extracting side moves up to **4 items** (upstream `transfer_rate`) into the
  network's inserting sides, in face order or round-robin, one item at a time
  through `native_move_items` (API 48) so an item the target refuses stays in
  its slot. The cycle phase comes from the lowest conduit's position
  (upstream's per-network `tickOffset`).
- **Networks.** Conduits that touch form one network (breadth-first over the
  same block); the inventories at its edge are its ports.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| Connections drawn by the bundle's block entity | six boolean block-state properties + `multipart` | the pin has no block-entity renderer at this tier; this is `docs/mods.md`'s own pipe example |
| Toggles in the conduit screen | `/enderio config` | the screen is machines-tier work; the saved configuration is the same |
| Round-robin cursor saved per side | derived from the cycle number | stateless across restarts, same rotation |
| Connection recomputed on neighbour change | recomputed after each level tick | simpler, and it also catches containers that appear without a block update |
| The block's outline includes the arms | the 3 px core only | a single shape table cannot vary with six booleans without 64 entries; documented, cosmetic |
| The conduit bundle holds several conduit types | one conduit type per block | slice 1 is the item conduit |
| No recipe | — | the upstream recipe needs `enderio:conduit_binder` and the conductive/pulsating alloy tags, i.e. other Ender IO content; inventing a recipe would be wrong |

## Slice boundary and gaps

Implemented: the conduit block and item, carried texture/models/lang/loot/tab,
the connection state, the per-side configuration, the network cycle, item
transfer, `/enderio info|config`.

Not implemented (planned slices, see `FINDINGS.md`):

1. item **priority** and **self-feed** are ported (0.2.8 and 0.2.9; dye
   channels since 0.2.6 as per-side BE channels set by `/enderio channel`,
   default green; item filters since 0.2.5; speed tiers' *values* since
   0.2.4, and the tier component + recipes since 0.2.11);
2. the **conduit screen** — its boolean toggles (insert/extract/self-feed
   per face, round robin) **are ported** since 0.2.10 (right-click the
   conduit); its multi-state widgets (redstone/tier/channel/priority/
   filters) remain operator commands;
3. the **bundle** (several types in one block), **facades**, the Yeta Wrench,
   waterlogging (the Conduit Probe is ported since 0.2.12);
4. **energy, fluid and redstone conduits**;
5. every **machine** (alloy smelter, sag mill, Stirling generator, soul
   binder, obelisks, …) with its menu and screen;
6. **mobs, armour and items** (ender armour/weapons, staffs, electromagnet,
   soul vials, enderios, broken spawner, XP vacuum);
7. the **alloy system** and therefore the conduit recipe;
8. a **block-entity renderer** for the arms (cosmetic; the model is static).

Known limits of this slice: connection state is refreshed every level tick for
every loaded conduit (fine for a handful, a per-chunk cache is later work); a
conduit is not waterloggable; the item conduit's own animated texture is
carried and animates on the client.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Verification

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6). Every build, test
and e2e ran through `ports/tools/build-slot.sh` (`CARGO_INCREMENTAL=0`, no bare
cargo, no `--target-dir`); the in-game runs used the pin-matched shared
`horizon-ctl` (`ports/_shared/bin/horizon-1d63e0a5/horizon-ctl`) and the
port-built fast game.

### Ladder

| Step | Command (through the slot runner) | Result |
|---|---|---|
| runtime RED | `cargo test --locked --offline` (port) | `exit=101`, **104** `error[E…]` (the API did not exist yet) — `evidence/enderio/runtime-red.log` |
| runtime GREEN | `cargo test --locked --offline` | **10 passed**, 0 failed — `evidence/enderio/runtime-green.log` |
| fmt + clippy | `cargo fmt --all --check`; `cargo clippy --all-targets --locked --offline -- -D warnings` | pass, **0 warnings** |
| stage | `python3 tools/horizon.py stage --horizon …/pins/horizon-1d63e0a` | `status: ok`, **4 injections, 2 modules** |
| check | `python3 tools/horizon.py check …` | `cargo_exit: 0`, **0 warnings** — `evidence/enderio/horizon-check.log` |
| embedded tests | `python3 tools/horizon.py test …` (`--lib game::enderio::tests`) | **10 passed**, 0 failed, 1240 filtered — `evidence/enderio/horizon-test.log` |
| fast build | `python3 tools/horizon.py build …` | `cargo_exit: 0` — `evidence/enderio/build.json` |
| e2e | `build-slot.sh e2e -- … -- tools/e2e.sh` | **PASS**, `EXIT:0` — `evidence/enderio/e2e.log` |
| selftest | `SELFTEST=1 tools/e2e.sh` | **exit 1**, the flipped assertion failed — `evidence/enderio/e2e-selftest.log` |
| content `.hmod` | `tools/package.sh` (`cargo-horizon-mod build` + `check`) | **24,185 B**, SHA-256 `07d1a3c8af0236a88083af00de6d484d3a3478099b5813a8176a25d6531edfd3`, **12 entries**, `enderio 8.2.12-beta (mod, API 0.2, both)`, "no code: content only" |
| native `.hnmod` | `tools/package.sh` (`tools/package.py`) | **10,839 B**, SHA-256 `a9605c4cd53705b7ebd30dfc871a7f06240a05171f0068f38fa8f2790b0c46fa`, **8 entries**; `horizon-native.json` pins `horizon` = `1d63e0a5…`, `mixins` = `5a64af93…`, `game` 26.3 |
| `.hmod` load check | `tools/hmod-load.sh` | `PASS` + `EXIT:0`: the packaged `.hmod` registers `enderio:conduit` (block state and item) |
| `.hmod` negative control | same script, second launch **without** `--dev-mod` | `setblock reply: {"chat":["Unknown block type 'enderio:conduit'",…]}`, control block `minecraft:air`, no item given — the check is not vacuous |

### In-game scenario (quoted from `evidence/enderio/e2e.log`)

```
== A: a conduit moves 5 stone from the west chest to the east chest ==
  source before: 5, target before: 0
  Conduit: links west,east
  conduit state: enderio:conduit[down=false,east=true,north=false,south=false,up=false,west=true]
  source after: 0, target after: 5
== B: two chests with no conduit between move nothing (control) ==
  source: 5, target: 0
== C: a connected conduit with the default config moves nothing (control) ==
  source: 5, target: 0
  conduit state: enderio:conduit[down=false,east=true,north=false,south=false,up=false,west=true]
== D: a full target refuses the items (control) ==
  source: 5, target stone: 0, target dirt: 1728
== E: the rate is a few items per cycle, not the whole stack (control) ==
  after 25 ticks: source 12, moved 8 of 20
PASS: a conduit handed 5 stone from one chest to another only after its east side was set to insert, its state showed both connections, a 20-stone source moved only its first few items per cycle, and chests with no conduit / an unconfigured conduit / a full target moved nothing
EXIT:0
```

What the controls prove: the **same** conduit that moves the stone in A moves
nothing in C until `/enderio config … east insert on` (upstream's default
inserts nowhere), nothing moves across a gap with no conduit (B), a target
whose 27 slots are full takes nothing (D), and a 20-stone source moves 8 items
in 25 ticks — two cycles of the upstream `transfer_rate` of 4, not the whole
stack (E). So A's 5 stone is the conduit's own transfer, at its own rate, and
not a spill or a hopper. The state line shows the connection
properties the `multipart` model selects on (the render itself was not
screenshotted; the block-state tie is the content's). The scenario is **fail-capable**: `SELFTEST=1`
asserts the source is still full and fails —

```
FAIL: SELFTEST: the source chest is empty (5 stone moved), so the check is alive
```

with `EXIT:1` (the run logs `selftest_exit=1`).

`tools/test_template.py` passes (it plans this bundle's `block_entity`
injection against the template). `tools/test_stage.py` is the template's
**one-injection** fixture — it asserts exactly one injection and one module, so
it cannot pass for this bundle's four injections and two modules; the staged
ladder above is the evidence, as the port's `AGENTS.md` allows.

Harness notes for the next slice: `ctl container X Y Z ITEM COUNT` puts the
whole count in **one** empty slot (it does not split a stack), so filling a
chest takes one call per slot; `ctl block` reports the full state in `.state`;
`ctl chat "/enderio …"` is the path that reaches `perform_command`
(`ctl command` bypasses it); the End arena keeps ambient item entities out of
the counts.

## Artifact rebuild at the campaign pin (2026-11-09)

**Mode B** — the pin was already the campaign pin (`1d63e0a5` / mixins
`5a64af93`); the delivered `.hmod` predated the current tree and the port had no
`.hnmod`, so a port with 4 injections had no valid native artifact. Both
packages were rebuilt from the tree in one build-slot lease, the ladder was
re-run, and the e2e was re-run (default + selftest).

| Step | Command (through `ports/tools/build-slot.sh`) | Result |
|---|---|---|
| fmt | `cargo fmt --all -- --check` | exit 0 |
| clippy | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |
| runtime tests | `cargo test --locked --offline` | **10 passed**, 0 failed |
| stage | `python3 tools/horizon.py stage` | exit 0, `stage_changed: true`, revision `1d63e0a5a37a` |
| staged check | `python3 tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** |
| embedded tests | `python3 tools/horizon.py test` | `cargo_exit: 0`, **10 passed / 0 failed / 1240 filtered** (`game::enderio::tests`) |
| package | `tools/package.sh` twice | identical hashes both passes |
| e2e default | `build-slot.sh e2e … -- tools/e2e.sh` | `PASS` + `EXIT:0` |
| e2e selftest | `SELFTEST=1` | `FAIL: SELFTEST: the source chest is empty (5 stone moved), so the check is alive` + `EXIT:1` |

Artifacts (delivered in the port, never `target/`):

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/enderio.hmod` | 24,185 B | `07d1a3c8af0236a88083af00de6d484d3a3478099b5813a8176a25d6531edfd3` | 12 |
| `enderio.hnmod` | 10,839 B | `a9605c4cd53705b7ebd30dfc871a7f06240a05171f0068f38fa8f2790b0c46fa` | 8 |

The e2e (The End, `--dev-mod content`, shared `1d63e0a5` `horizon-ctl`) printed:
the conduit links west/east and moves 5 stone from the west chest only after its
east side is set to insert; two chests with no conduit move nothing; a connected
conduit with the default configuration moves nothing; a full target moves
nothing; a 20-stone source moves 8 in 25 ticks (two upstream cycles of 4).
`SELFTEST=1` asserts the false "source still full" expectation and exits 1.

`python3 ports/tools/check-e2e-logs.py enderio --strict` → both logs `ok`.

## Content embedded in the bundle; re-verified in game (2026-11-10)

**Beat: one file per project.** The registry takes one `file` per version, so a
port that ships a `.hmod` *and* a `.hnmod` cannot be listed faithfully. This port
now follows the AE2 pattern proved on `charginggadgets` (PR #526): the built
content mod travels **inside** the bundle at
`mixins/enderio/data/enderio-content.hmod`, and `mixins/enderio/embedded_content.rs`
compiles it in with `horizon_client::native_data!` and injects it at
`content_root` (`target = "horizon_client::game::mods::content_root"`,
`kind = "HEAD"`, `cancellable = true`). The helper writes the file to
`.horizon-cache/enderio-embedded-content.hmod` once, appends it to the dev-mod list
and returns the merged root; the recursive call stops at its own
`dev.contains(&file)` guard, so the vanilla body runs once. The `.hmod` stays in
`content/` as the build input; `tools/package.py` refuses a stale copy in `data/`.

**Proved with no `--dev-mod`:** the e2e launches the game *without* passing the
content folder, so every content id and every behaviour it asserts comes from the
bundle. `EMBEDDED=1` is the flag; the launch line passes an empty dev-mod list.

| Artifact | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/enderio.hmod` (input) | 24,185 B | `07d1a3c8af0236a88083af00de6d484d3a3478099b5813a8176a25d6531edfd3` | 12 |
| `enderio.hnmod` (deliverable, embeds it) | 35,163 B | `20aaca058ba36cd57204ed0dcfa3440d32914761cb58606b630837e1e98bc51e` | 10 |

E2E (one lease each, `CARGO_INCREMENTAL=0`, shared `1d63e0a5` `horizon-ctl`, the
port's own fast game): default `PASS` + `EXIT:0`; `SELFTEST=1` `FAIL` + `EXIT:1`.

`python3 ports/tools/check-e2e-logs.py enderio --strict` → every log carries its
own `PASS`/`FAIL` + `EXIT:` pair. `python3 ports/tools/upstream_ready.py enderio` →
**READY (exit 0)**.

## Review repairs (PR #566, 2026-11-11)

Review: `ports/_shared/horizon-mods/reviews/pr-566-enderio.md` (CHANGES_REQUESTED, 2 items + supplement).

| Reviewer's item | This job |
|---|---|
| 1. artifact not staged | **orchestrator** (no write access) |
| 2. relative link `(Team-EnderIO/EnderIO)` | already absolute; re-checked |
| supplement: the stale one-injection/one-module fixtures do not establish the build | **open (tooling)**: `tools/test_stage.py` and `tools/test_template.py` still assume a smaller bundle; the ladder uses `horizon.py` directly. Recorded, not half-fixed |
| (prose) "Not yet ported: Implemented: …" | **rewritten** for players |

Artifact: `enderio.hnmod` **36,724 B** `3071165b84973e94d09211eb615ad2e7a7a1b46de71a75a94005f0ae6538b87a`.

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70; PR #17992 cleans up the old files) retired
the `.hnmod` container: one flat `.hmod` carries the code *and* the content, `src/lib.rs` is the
one `impl mod_api::Hooks`, and the launcher compiles it against the pinned game build. **0.2.0**
is the same slice republished in that format — a **first publication** (there is no closed PR to
supersede; the port was never submitted). The reference recipes were
`ports/imfast/notes.md`, `ports/enderstorage/notes.md` and `ports/naturesaura/notes.md`.

Pins: SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18, `package_format` 6,
`content_api` "0.2", toolchain rust 1.99.1), mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, for Minecraft **26.3**. The SDK is cached in-tree
at `../_shared/sdk/0b14f8a/` and copied into `.horizon/sdk/` (gitignored) for offline builds.

### What moved, and where the retired tree is

The retired paths were **moved before the first build** (the builder refuses any path that is not
a package path) into `../_shared/evidence/enderio/retired-hnmod-0.1.0/`: `mixins/`, `content/`
(with its own manifest, built `.hmod` and the old assets/data copies), `tools/{audit,horizon.py,
package.py,package.sh,test_stage.py,test_template.py,notice.py,hmod-load.sh}`, `enderio.hnmod`,
`compatibility.json`, `rust-toolchain.toml`, `Cargo.lock`, the old `Cargo.toml`
(`Cargo.toml.0.1.0`) and the old repo `AGENTS.md`. The retired tree is evidence; nothing was
deleted. `tools/e2e.sh` was kept and updated; `tools/notice.py` and `tools/hmod-load.sh` were
retired with the format (the builder packs root files itself, and a native `.hmod` cannot load on
an unmodded game).

| 0.1.0 path | 0.2.0 path | Notes |
|---|---|---|
| `mixins/enderio/runtime.rs` | `src/runtime.rs` | `cp` + `cmp`, then `sha256` on both and on the packaged entry — **byte-identical**, `869d663b…414d`; `pub mod runtime;` at the crate root |
| `mixins/enderio/support.rs` (module `enderio_state`) | `src/support.rs` (module `support`) | the same glue, rewritten against hosts/events; 9 unit tests of its codecs and readouts |
| `mixins/enderio/{block_entity,level_tick,register,perform,embedded_content}.rs` | gone | one `Hooks` method each, a Part, or nothing to do |
| `mixins/enderio/horizon-mixin.toml` (2 `[[module]]`, 5 `[[injection]]`) | `horizon-mod.toml` (`[native]` + the id) | no plan, no injection schema |
| `mixins/enderio/data/enderio-content.hmod` (the AE2 write-out) | gone | the content is in the same package: `assets/` + `data/` at the root |
| `content/{assets,data}` | `assets/`, `data/` | `cp -a`, then `sha256` diff against the retired copy → **unchanged** (8 + 3 files) |
| `content/horizon-mod.toml` | merged into the root manifest | `api = "0.2"` + `[native]`; `version` is the **port's** 0.2.0, not upstream's 8.2.12-beta |
| `content/enderio.hmod` (24,185 B, content only) | not needed | one package |
| `enderio.hnmod` (36,724 B, embedded content) | `enderio.hmod` (48,460 B, code + content) | |
| `compatibility.json`, `rust-toolchain.toml` | `[native]` pin in `horizon-mod.toml` | the launcher's toolchain builds; no `rust-toolchain.toml` |
| `Cargo.lock` | not kept, `/Cargo.lock` in `.gitignore` | it is packed and changes the artifact (trap 5) |
| `tools/horizon.py`, `package.py`, `package.sh`, `test_stage.py`, `test_template.py`, `audit/` | gone | the SDK ladder is `cargo test` + `cargo horizon-mod build/check/fits` |

**Kept:** `notes.md`, `FINDINGS.md`, `VALIDATION.md`, `LICENSE`, `tools/e2e.sh` (updated for a
launcher-built game and an optional `CONTROL_GAME`). **Added:** `README.md` (rewritten for the SDK
package), `LICENSE-NOTICE.md` (the provenance, packed at the root), `.gitignore`.

### Manifest mapping

- identity: `id = "enderio"` (also the resource namespace), `name = "Ender IO"`,
  `version = "0.2.0"` (the port's version), `authors = [upstream's eleven, AdLf0208]`.
- `api = "0.2"` (exact), `side = "both"` (single player's integrated server belongs to the client
  installation), `capabilities = ["registries"]` (the schema's one value; this package declares a
  block, an item and a block entity type).
- `[native] game = "26.3"`, `horizon = "0b14f8a…"`, `mixins = "e59da90…"` replace
  `[compatibility]` and the bundle's `horizon-native.json` pins.
- `license`, `homepage`, `issues` are **not** `horizon-mod.toml` fields (the builder strips them);
  the licence lives in `Cargo.toml` (`Unlicense`, one licence for code and content) and in
  `LICENSE`/`LICENSE-NOTICE.md`.

### Helper → hook table (every former injection and module)

| 0.1.0 (`horizon-mixin.toml`) | 0.2.0 |
|---|---|
| `[[module]] runtime` → `crate::game::enderio` | `src/runtime.rs`, `pub mod runtime;` — unchanged |
| `[[module]] state` → `crate::game::enderio_state` | `src/support.rs`, `mod support;` — the same functions, host/event types |
| `embedded-content` (`content_root`, HEAD, cancelling) | **gone** — one package carries code and content; there is nothing to write out or append to the dev list |
| `block-entity` (`block_entity` 15, returned `Some((id, Compound::new()))`) | `Hooks::register` → `Registrar::block_entity_type("conduit").blocks(&["enderio:conduit"]).build()`, then `block_entity_part`. No `BlockEntityPart::block_entity` method is needed: a declared type starts with an empty compound, exactly what 0.1.0 returned, and `read_config` answers upstream's defaults for it |
| — (no tick in 0.1.0: the level pass enumerated every conduit) | `BlockEntityPart::block_entity_ticks` (`ticks = true`) + `block_entity_tick` (queues the position, answers `Unchanged`) |
| `level-tick-post` (`level_tick_post` 23) | `Hooks::level_tick_post` → drains the per-level queue and runs `support::on_level_tick_post` |
| `register-commands` (`register_commands` 8) | `Hooks::register_commands` → `support::declare_commands` (`Command::new`, same two usages) |
| `perform-command` (`perform_command` 8, split words) | `Hooks::run_mod_command` → `support::run_command`; typed `CommandArgumentValue::{BlockPos, String}`, `Flow::Cancel` = handled, readout text byte-identical |
| `game.native_block(pos) == CONDUIT` | `LevelRef::block(host, pos) == Some(host.block_key(CONDUIT)?)` (`BlockKey`, resolved once per pass) |
| `game.native_container_slots(dim, pos, side)` | `LevelRef::capability(host, &ITEMS, pos, Some(side))` + `ResourceHandler::size(host) > 0` |
| `game.native_move_items(dim, from, face, to, face, None, budget)` | `mod_api::move_resources(host, &from, &to, |_| true, budget, tx)` inside `host.transaction(…)` |
| `game.native_block_property(pos, name)` | `LevelRef::block_property(host, pos, name)` |
| `game.native_set_block_property_with(pos, name, value, flags::UPDATE_CLIENTS)` | `host.set_block_property_with(pos, name, value, BlockUpdateFlags::CLIENTS.bits())` |
| `game.world.block_entities` (enumerated the whole level) | **not available**: the conduit's tick queues it, the level tick drains the queue (trap 11 of the campaign — `laserio`/`integratedtunnels` shape) |
| `game.world.game_time` | `LevelRef::game_time(host)` |
| `game.world.modified.insert((x>>4, z>>4))` after the config write | `BlockEntityRef::replace_data(host, data)` — the documented transactional load, `setChanged` and client update |
| `game.native_feedback(Text::literal(..))` | `host.commands().feedback(Text::literal(..))` |
| `NativeCommand::new(..)` | `Command::new(..)` |

`uses.json` in the package records 241 surface entries: **5 hooks** (`block_entity`,
`block_entity_tick`, `block_entity_ticks`, `level_tick_post`, `register_commands`, `run_mod_command`
— 6 hook ids plus their fields), 26 methods, 3 Part kinds, both macros, **`registries`** and
**`horizon:items`** capabilities, and `move_resources`.

### The ladder (all in one build slot each, `CARGO_INCREMENTAL=0`, no `--target-dir`)

| Step | Command | Result |
|---|---|---|
| runtime only, before any glue | `cargo test --offline` | **10 passed**, 0 failed — `evidence/enderio/sdk-runtime-tests.log` |
| glue RED | `cargo test --offline` (the tested helpers stubbed with `todo!()`) | **11 passed, 8 failed** (`not yet implemented`) — `sdk-test-red.log` |
| glue GREEN | `cargo test --offline` | **19 passed**, 0 failed (10 `runtime::`, 9 `support::`) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check` (**not** `--all`: that checks the fetched SDK) | clean after one `cargo fmt` on `src/support.rs`; `src/runtime.rs` unchanged — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0b14f8a … in ./.horizon/sdk`, `Built ./target/horizon-mod/enderio.hmod` — `sdk-build.log` |
| same package again | the same command | **48,460 B**, sha256 `322251413fa6…f1c4` both times — `sdk-build-second.log`, `sdk-sha256.txt` |
| registry check | `cargo horizon-mod check enderio.hmod` | `enderio 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)` / `48460 bytes, SHA-256 322251413fa6…f1c4, unsigned`, **exit 0** — `sdk-check.log` |
| fits the pinned build | `cargo horizon-mod fits enderio.hmod --build nightly` | `Ender IO:` / `0b14f8a  made for`, **exit 0** — `sdk-fits.log` |
| `runtime.rs` untouched | `unzip -p enderio.hmod src/runtime.rs \| sha256sum` | `869d663b…414d` = the retired file and `src/runtime.rs` — `sdk-runtime-sha256.txt` |
| content carry unchanged | `sha256sum` of every root `assets/`+`data/` file vs the retired copy | identical, 8 + 3 files — `sdk-content-carry.log` |

The package is **20 entries**: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`,
`README.md`, `assets/enderio/…` (8), `data/enderio/…` (3), `src/lib.rs`, `src/runtime.rs`,
`src/support.rs`, `uses.json` — **no `Cargo.lock`** (`sdk-entries.txt`).

### Traps this migration hit (new to this port)

1. **`build-slot.sh` forwards `test`/`build` to the second machine, whose runner already `cd`s
   into the port** — the brief's `cd ports/enderio` then fails with *"No such file or directory"*
   and the run dies before compiling. Every SDK migration here uses **`BUILD_LOCAL=1`** (the far
   box also has no `.horizon/sdk`); recorded so the next agent does not read it as a broken port.
2. **`event.reply` is `&mut BlockEntityTickReply`.** A `block_entity_tick` that leaves it alone
   answers `Changed` and dirties the chunk every tick; ours writes only block properties, so it
   sets `*event.reply = BlockEntityTickReply::Unchanged`.
3. **A face index is not a `Direction`.** The old `Endpoint::inventory()` returned
   `(Pos, Direction)`; the new `inventory()` helper takes the conduit's `Face` and asks the
   opposite side of the *neighbour*. Mixing them is an `E0308` (`expected usize, found Direction`);
   `side_towards_conduit(face)` is the one conversion, and it is tested.
4. **`cargo test`/`clippy` write a `Cargo.lock`.** Remove it immediately before each
   `cargo horizon-mod build` (trap 5 of the campaign); the package packs root files, so a lock in
   the tree changes the bytes. `unzip -l | grep Cargo.lock` = 0 is the check.
5. **The builder packs every root document.** The first package (before the rewrite) still carried
   the 0.1.0 `README.md` that told readers to open `compatibility.json`; rewriting the README and
   adding `LICENSE-NOTICE.md` first changed 46,707 B → 48,434 B in one step (the final 48,460 B
   adds the two comment fixes and the named default mask below). Rewrite, then build.
6. **`cargo fmt` reformats only this crate; `cargo fmt --check` still has to be run *before*
   `cargo fmt`** to see the diffs — and `--all` reports the fetched SDK's own files.
7. **A block entity tick is not told its level.** `in_place_level(host)` (the level whose
   `in_place` is true) is the one the tick belongs to, the same shape `laserio`/`moderndynamics`
   use; a client's `level_tick_post` returns before touching the queue.
8. **A declared block entity type needs no content marker.** The carried
   `data/enderio/horizon/block/conduit.json` is unchanged (no `block_entity` field): the type is
   associated with the block by `block_entity_type("conduit").blocks(&["enderio:conduit"])`.
   `moderndynamics`' content proves the same shape.
9. **Typed commands change the argument path, not the text.** `argument("pos")` already is a
   `BlockPos`, so the 0.1.0 three-word split is gone; the confirmation and readout lines are
   unchanged byte for byte and pinned by `the_info_readouts_are_the_zero_one_zero_text`.
10. **`move_resources` is the item move, not a per-slot hand-off.** It fills from the source
    slots up to the budget in one call (inside `host.transaction`), where 0.1.0 called
    `native_move_items` per destination; the observable cap (4 per cycle, a refused item stays in
    its slot) is the same and is what the scenario asserts.

### Behaviour that changed with the format (deliberate, and why)

- **The connection refresh follows the queue, not a level scan.** 0.1.0 enumerated
  `game.world.block_entities` every level tick; the SDK cannot enumerate a level's block entities,
  so a conduit's own tick queues it and the level tick refreshes exactly those. The engine ticks
  every loaded block entity of a declared ticking type, so the two sets coincide; a conduit whose
  chunk is unloaded is neither ticked nor refreshed, as before.
- **`/enderio` incomplete commands are refused by the dispatcher.** With typed arguments
  (`<pos:block_pos> <side:word> …`) the game rejects a missing argument before the mod is asked,
  so the 0.1.0 usage lines now only answer a *wrong-valued* argument. The lines themselves are
  unchanged.
- **No `log` crate.** The retired `embedded_content.rs` warned through `log::warn!` when it could
  not write its content out; that injection is gone, so the port has no logging path (and none is
  needed). Recorded rather than replaced.
- **The config write goes through `replace_data`**, so the chunk is marked changed and clients get
  the block update by the game's own path instead of a hand-rolled `world.modified` insert.

### Gaps after the migration

1. **No in-game re-run in this environment.** `tools/e2e.sh` now needs a game the **launcher**
   built from this package (`horizon-launcher native-build ports/enderio --instance <i>
   --trust-native-code`) plus, optionally, a `CONTROL_GAME` without it; `horizon-launcher` is not
   installed here, so no 0.2.0 client exists to run. The 0.1.0 runs in
   `../_shared/evidence/enderio/` (`e2e.log`, `e2e-selftest.log`, `hmod-load.log`) are
   **historical** evidence for the *same* `runtime.rs` (byte-identical) and the same rules; what
   the format changed is the transport of the calls, not the behaviour. **No 0.2.0 behaviour claim
   is made.**
2. **The registered block entity / `ITEMS` path is compile-checked, not run.** `check`/`fits` and
   the tests prove the package and its rules; whether a conduit's block entity is created on
   placement and whether a chest is seen through `LevelRef::capability` at this pin is exactly what
   the launcher-built run would show. This is the first item for the next slice.
3. Every slice-1 content gap is unchanged (filters, speed tiers, priority, dye channels, the
   screen, redstone control, the bundle, facades, wrench/probe, waterlogging, the energy/fluid/
   redstone conduits, the machines, the mobs/armour/items, the alloy system and therefore a
   recipe, the arm renderer).

`## Upstream defects fixed`: none found in this migration; the earlier deviations (state
properties instead of a block-entity renderer, commands instead of the screen, the 3 px outline)
remain deviations, not defects.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

### Changelog (0.2.0) — first publication

> **0.2.0 — first publication, as an SDK `.hmod`.** Ender IO (slice 1, the item conduit) has never
> been submitted, so this version supersedes nothing; it is republished in Horizon's new mod
> format because the mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`. One flat
> `enderio.hmod` now carries the code *and* the content (the conduit block and item, its models,
> texture, lang, loot table and creative tab): `src/lib.rs` is the one `impl mod_api::Hooks`,
> `src/support.rs` the glue, and `src/runtime.rs` is byte-identical to the retired bundle's
> `runtime.rs`, so the connection rules, the defaults, the cycle and the insert order behave
> exactly as before. Built for `api = "0.2"` against SDK nightly
> `0b14f8acfd97fa2c750e42795249dcc981178ca4` and mixins
> `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for Minecraft 26.3. The five old injections are now
> typed hooks and declarations: `Hooks::register` declares the conduit's block entity type, a
> `BlockEntityPart` ticks it (the tick queues the conduit), `Hooks::level_tick_post` refreshes the
> connections and moves the items, and `register_commands`/`run_mod_command` serve
> `/enderio info|config` with the same readout text. The embedded-content injection (the AE2
> pattern) is gone with the format: one package, no second archive. Same feature set and the same
> gaps (filters, speed tiers, priority, dye channels, the conduit screen, facades, the wrench and
> probe, waterlogging, the energy/fluid/redstone conduits, machines, mobs and the alloy system).
> Package: 20 entries, **48,460 B**, sha256
> `322251413fa6d3723d7c8a7a798b033dabf916a1aa18c0415a88ec0d621ff1c4`; `check` and `fits` exit 0.
> No 0.2.0 in-game run: the launcher is not installed in this environment (gap 1).

## Review fixes (2026-11-18)

Source review of PR **#1252** (`var/review/1252-enderio.md`): one authorization finding and one
licence mismatch, both fixed in **0.2.1**. The first in-game run of the 0.2.x package (also done
here) additionally exposed a carried loot table in the 1.21.1 shape, fixed below with the
assertion that proves it.

| # | Finding (`file:line`) | What a player could do | Fix | Test that pins it |
|---|---|---|---|---|
| 1 | `src/support.rs:462` — level-0 `config` on any loaded conduit | a player set another player's conduit's per-side extraction/insertion (and round robin) at coordinates they chose, anywhere in the level, with no distance or access check — the persisted flags at `:564–580` disable or redirect that network's item transfers | `declare_commands` registers **both** usages with `Command::op(…, 2)`: `config` writes and `info` reads the same configuration of another player's conduit. The server refuses them below game-master permission before any listener runs. Upstream's own controls are the conduit screen and the probe, neither of which is ported, so both are operator diagnostics | `support::tests::the_conduit_commands_are_operator_only` — RED on the 0.2.0 registration (`left: 0, right: 2`, `evidence/enderio/review-test-red.log`), GREEN after |
| 2 | `mods/enderio.toml:27` + `Cargo.toml:12` — entry said Unlicense, package declared CC0-1.0 for the Rust half | — (a listing/consistency defect: the same archive told two licences) | **One licence for the whole package: `Unlicense`.** `Cargo.toml` now says `license = "Unlicense"` (was `CC0-1.0`), and `LICENSE-NOTICE.md` states the port and the carried content are released under the Unlicense — the same SPDX id the entry lists and the same text upstream's repository ships (`LICENSE` at the package root is that text). The jar's own `license="CC0"` remains recorded as the original's dedication; CC0 and the Unlicense are equivalent public-domain dedications, and nothing here adds a restriction | package-level: `Cargo.toml:13`, `LICENSE-NOTICE.md` and `LICENSE` now agree; the rebuilt package carries them |

### Carried-data defect the first run exposed (fixed, not reproduced)

The conduit's loot table still had the 1.21.1 plural list
`"conditions": [{"condition": "minecraft:survives_explosion"}]`, which 26.3 parses to **false**, so
a broken conduit dropped nothing (the campaign's documented trap,
`ports/_shared/AGENT_MOD_STRUCTURE.md` §6). It is now the singular typed condition
`"condition": {"type": "minecraft:survives_explosion"}`, like powah's carried tables.

The e2e's new section **F** proves it: a conduit is placed, the player switches to survival (a
creative break drops nothing by design), `ctl break` reports
`"drops": {"enderio:conduit": 1}` and one `enderio:conduit` item entity is on the ground. With the
0.2.0 bytes the same section fails (`"drops": {}`); that run is why F exists. Nothing was removed
from the scenario: A–E are unchanged.

### Verification (0.2.1)

| Step | Command | Result |
|---|---|---|
| unit tests | `cargo test` | **20 passed**, 0 failed (`evidence/enderio/sdk-test.log`) |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, no warning (`evidence/enderio/sdk-clippy.log`) |
| formatting | `cargo fmt --check` | exit 0, empty (`evidence/enderio/sdk-fmt.log`) |
| package, twice | `rm -f Cargo.lock; cargo horizon-mod build` ×2, `cmp` | **byte-identical**, 49,161 B (`evidence/enderio/sdk-build{,-second}.log`) |
| registry check | `cargo horizon-mod check enderio.hmod` | **exit 0**, 49,161 B, SHA-256 `d85004c4…12f3ee` (`evidence/enderio/sdk-check.log`) |
| fits the build | `cargo horizon-mod fits enderio.hmod --build nightly` | `Ender IO: / 0b14f8a  made for`, **exit 0** (`evidence/enderio/sdk-fits.log`) |
| in-game | `ports/tools/launcher-game.sh run enderio` | `PASS: …` + `EXIT:0` (`evidence/enderio-e2e/e2e-launcher.log`) |
| control (same Nightly, no package) | `GAME=$CONTROL_GAME … bash ports/enderio/tools/e2e.sh` | `FAIL: expected 'Conduit: links west,east', got ''` + `EXIT:1` |
| selftest | `SELFTEST=1 …` | `FAIL: SELFTEST: the source chest is empty (5 stone moved), so the check is alive` + `EXIT:1` |
| log gate | `python3 ports/tools/check-e2e-logs.py enderio-e2e --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0`, exit 0 |

Harness-only change: the scenario's scratch and socket paths honour `E2E_TMP`
(`${E2E_TMP:-/tmp/opencode}`); this box's `/tmp` is a full tmpfs and the launcher wrapper exports
`E2E_TMP` under `~/.cache/horizon-e2e`. No assertion changed.

Package: `enderio.hmod`, **49,161 B**, sha256
`d85004c41de5abca2b7e9b7e8a892449c40edf0c6a835328dc95ef165e12f3ee`.

## Slice 3 — per-side redstone control (0.2.2, 2026-11-21)

**The gap line** (§"Slice boundary and gaps" item 2 above): *"the **conduit screen** (menu/slots/toggles),
the **redstone control**"*. The screen is machines-tier UI and stays a gap; the **redstone control** is the
per-side rule the ticker consults, so it is this slice — a block-entity setting and one read of the level,
not a new block, renderer or screen. `FINDINGS.md` ("Next slices" item 2) names it too.

### What upstream actually does (read, not guessed)

Repository `Team-EnderIO/EnderIO` at `befd71596adaa091ce4762b6e446629f211ededd` (2026-11-18, shallow
clone in `/tmp`, deleted after the findings; the jar is 8.2.12-beta, the commit is `main`):

| File | Behaviour |
|---|---|
| `api/io/RedstoneControl.java` | `ALWAYS_ACTIVE(0)`, `ACTIVE_WITH_SIGNAL(1)`, `ACTIVE_WITHOUT_SIGNAL(2)`, `NEVER_ACTIVE(3)`; `isActive(signal)` is `true` / `signal` / `!signal` / `false`; `isRedstoneSensitive()` only for the two signal modes |
| `content/conduits/type/item/ItemConduitConnectionConfig.java` | `DEFAULT = (insert false, extract true, …, extractRedstoneControl NEVER_ACTIVE, …)`; `canExtract` is `isExtract() && (sensitive ? isActive(signal) : control == ALWAYS_ACTIVE)` |
| `content/conduits/bundle/ConduitBundleBlockEntity.java:1045-1050` | the signal is `level.hasNeighborSignal(pos)` (plus a redstone conduit's dye channel, not ported) |
| `content/conduits/network/ConduitNetworkImpl.java:424-435` | `canExtract` decides which sides become extract connections; the ticker then only walks those |
| `gametest/…/conduits/item/ItemConduitTests.java` (`itemConduitBasicTransfer`) | with `NEVER_ACTIVE` the item stays in the source; it moves only after the same side is set to `ALWAYS_ACTIVE` |

**So a fresh conduit extracts nothing** — its extract *toggle* is on, its redstone control is
`never_active`, and `canExtract` answers false. Slice 1 reproduced the toggle and missed the gate, which
made every fresh conduit move items. That is a port error, not an upstream defect: **corrected here** (see
the table below).

### The change

- `src/runtime.rs`: `RedstoneControl` (four modes, upstream ids and names, `is_active`, `is_sensitive`,
  `named` with the four serialized names plus `always`/`with_signal`/`without_signal`/`never`);
  `ConduitConfig` gains `extract_control: [RedstoneControl; 6]` (default `never_active`) and
  `can_extract(face, has_signal)` = the toggle **and** the mode; the saved shape is now `Saved`
  (insert, extract, round robin, six control ids). A damaged id reads as `never_active`.
- `src/support.rs`: the block entity's compound gains `extractControl` (`IntArray` of six ids, face order;
  absent/wrong length/wrong type = all `never_active`, so a 0.2.1 world keeps working); `/enderio info`
  prints a third line naming the sides whose control is not the default; `/enderio config … redstone
  <mode>` sets one. The option and value are parsed **before** the conduit is looked up, so a typo cannot
  leave a half-applied write. `endpoints()` reads `LevelRef::has_neighbor_signal` once per conduit per
  cycle and gates each side's extraction through `ConduitConfig::can_extract`.
- `ConduitConfig`, not `Config`: the generated `uses.json` resolves names against the SDK surface, so the
  local `Config` was recorded as the SDK's `type:Config` (`built_at: src/runtime.rs`) and `fits` refused
  every other build ("the type `Config` can no longer be built with a literal"). The rename is the fix
  `artifacts`/`bhc` recorded on 2026-11-20; `uses.json` was not hand-edited.

### Red → green (TDD)

Tests first, with `todo!()` bodies for the new rule, so the red run names the behaviour that is missing:

```
test runtime::tests::a_fresh_conduit_extracts_nothing_until_its_redstone_control_is_set ... FAILED
test runtime::tests::a_sides_redstone_control_gates_its_extraction ... FAILED
test runtime::tests::config_round_trips_through_its_saved_masks ... FAILED
test runtime::tests::redstone_controls_keep_upstreams_ids_and_names ... FAILED
test runtime::tests::the_extract_toggle_still_wins_over_an_active_redstone_control ... FAILED
test runtime::tests::the_per_side_redstone_controls_round_trip_through_the_saved_config ... FAILED
…
test result: FAILED. 16 passed; 9 failed; …          (`evidence/enderio/sdk-test-red.log`)

thread 'runtime::tests::a_fresh_conduit_extracts_nothing_until_its_redstone_control_is_set' (205817) panicked at src/runtime.rs:195:9:
not yet implemented
```

Then the glue's own red, with the rule already green (the readout and the saved array were missing):

```
thread 'support::tests::the_config_round_trips_through_the_saved_compound' (210485) panicked at src/support.rs:648:9:
assertion `left == right` failed
  left: ConduitConfig { insert: 36, extract: 62, round_robin: true, extract_control: [NeverActive, NeverActive, NeverActive, NeverActive, NeverActive, NeverActive] }
 right: ConduitConfig { insert: 36, extract: 62, round_robin: true, extract_control: [NeverActive, ActiveWithSignal, NeverActive, NeverActive, AlwaysActive, NeverActive] }
thread 'support::tests::the_info_readout_names_the_sides_whose_redstone_control_is_not_the_default' (210486) panicked at src/support.rs:132:5:
not yet implemented
```
`evidence/enderio/sdk-glue-red.log`. Green: **27 passed, 0 failed** (`sdk-test.log`).

### Ladder (pin `0a875da` / mixins `e59da90`, every step through `build-slot.sh`, `CARGO_INCREMENTAL=0`)

| Step | Command | Result |
|---|---|---|
| runtime + glue red | `cargo test --offline` | **16 passed, 9 failed** (`sdk-test-red.log`), then **24 passed, 3 failed** (`sdk-glue-red.log`) |
| tests | `cargo test --offline` | **27 passed**, 0 failed — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package ×2 | `rm -f Cargo.lock; cargo horizon-mod build`, twice, `cmp` | **byte-identical**, **53,656 B**, 20 entries, no `Cargo.lock` — `sdk-build{,-second}.log`, `sdk-entries.txt` |
| check | `cargo horizon-mod check enderio.hmod` | `enderio 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **exit 0** — `sdk-check.log` |
| fits (the pin) | `cargo horizon-mod fits enderio.hmod --build 0a875da` | `0a875da  made for`, exit 0 — `sdk-fits.log` |
| fits (a different build) | `cargo horizon-mod fits enderio.hmod --build 0b14f8a` | `0b14f8a  fits`, exit 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py enderio` | **1/1** |
| in game | `HORIZON_E2E_INSTANCE=enderio-e2e ports/tools/launcher-game.sh build enderio` then `build-slot.sh run --step e2e -- bash ports/enderio/tools/e2e.sh` | `PASS` + `EXIT:0` — `evidence/enderio-e2e/e2e-launcher-0.2.2.log` |
| control (the same Nightly, no package) | `GAME=$CONTROL_GAME …` | `FAIL: expected 'Conduit: links west,east', got ''` + `EXIT:1` — `e2e-launcher-control-0.2.2.log` |
| fail-capability | `SELFTEST=1 …` | `FAIL: SELFTEST: the source chest is empty (5 stone moved), so the check is alive` + `EXIT:1` — `e2e-launcher-selftest-0.2.2.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py enderio-e2e --strict` | `logs=6 ok=6 missing-exit=0 bad-exit=0` |

The in-game legs were run against a game the launcher built **from this package** at `0a875da`
(`native-0a875da-6b1f9c3494ef`), on the instance `enderio-e2e` (the shared `e2e` instance is still on
`native-0b14f8a-…`; repointing a shared instance is not this job's to do). The package's `uses.json`
names `made_for: 0a875da…`.

### In-game scenario (from `evidence/enderio-e2e/e2e-launcher-0.2.2.log`)

```
== A: a conduit moves 5 stone from the west chest to the east chest ==
  source before: 5, target before: 0
  Conduit: links west,east
  Conduit: redstone never_active on every side
  conduit state: enderio:conduit[down=false,east=true,north=false,south=false,up=false,west=true]
  source after: 0, target after: 5
== G: the extract side's redstone control gates extraction (active_with_signal) ==
  bad value reply: Unknown redstone control 'sometimes': always_active, active_with_signal, active_without_signal or never_active.
  unpowered: source 5, target 0
  Conduit: redstone west=active_with_signal
  powered: source 0, target 5
  unpowered again with 5 more: source 5, target 5
== H: active_without_signal is the mirror image (control) ==
  unpowered: source 0, target 5
  powered with 5 more: source 5, target 5
```

What A and G prove that slice 1's run did not: the **same rig** that moves 5 stone with `always_active`
and insertion on moves nothing with the fresh `never_active` control (45 ticks, two cycles); with
`active_with_signal` it moves nothing until a redstone block is placed above the conduit, moves all five in
the first cycle after it, and — with the refilled source — moves nothing again once the block is removed.
H gives the mirror: `active_without_signal` moves unpowered and stops when powered. Every phase is a
fresh count from `ctl container`, and each one would fail if the gate were dropped (with no gate, G's
unpowered phase moves the stone and H's powered phase does too). The control leg fails at A's first
assertion on a game without the package, so no assertion passes vacuously.

### Coverage of the jar's families

| Family | State | Where it is proved |
|---|---|---|
| the conduit block + item (texture, models, lang, tab) | **tested** | A (`setblock`, block state), F (break drops `enderio:conduit`), control leg (the id is unknown without the package) |
| six-side connection state | **tested** | A: `Conduit: links west,east` + the block-state line |
| per-side insert/extract toggles | **tested** | A (insert on/off), C (default off), D/E (movement only when on) |
| **per-side redstone control** (this slice) | **tested** | A (default `never_active` extracts nothing), G (`active_with_signal`, powered/unpowered/again), H (`active_without_signal`), bad-value refusal |
| transfer rate/cycle (4 items per 20 ticks) | **tested** | E (4 of 20 in 25 ticks) |
| `/enderio info|config` | **tested** | A, G: the parsed chat replies (`Conduit: links …`, `Conduit: redstone …`, the refusal) |
| loot table (self-drop) | **tested** | F (`drops: {"enderio:conduit": 1}` + one item entity) |
| item filters (extract/insert filter slots) | **not ported** | needs the filter items and their own configuration surface; gap 1 |
| speed tiers (enhanced/ender item conduit) | **not ported** | needs the bundle/type component; gap 1 — see the measured rate note below |
| priority, dye channels, self-feed | **not ported** | gap 1/2 |
| the conduit screen (menu/slots) | **not ported** | machines-tier UI; gap 2 (the commands stand in) |
| the bundle, facades, Yeta Wrench, Conduit Probe, waterlogging | **not ported** | gap 3 |
| energy / fluid / redstone conduits | **not ported** | gap 4 |
| machines, mobs/armour/items, the alloy system + recipe | **not ported** | gaps 5–7 |
| the arms' block-entity renderer | **not ported** | cosmetic deviation (state properties drive the model); gap 8 |
| the conduit recipe | **not ported** | needs the alloy system (`conduit_binder`, `c:ingots/conductive_alloy`); gap 7 |

### Measured, not fixed: the item conduit's rate

The jar's own conduit data says `data/enderio/enderio/conduit/item.json` → `"transfer_rate": 32` with the
`ticks_per_cycle` codec default 20, and `ItemConduitTicker` uses `transferRatePerCycle()` as its per-cycle
budget; the port still moves `SPEED = 4`, the **codec fallback for pre-8.x data** (`ItemConduit.CODEC`'s
`optionalFieldOf("transfer_rate", 4)`), which the modern jar's data overrides. That is gap 1's business
(the tier values `32`/`64`/`64 @ 10 ticks` all come from the same data), not this slice's, so it is recorded
here with the file/line and left for the tiers slice rather than smuggled in with the redstone change.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.2)

> **0.2.2 — per-side redstone control, and the fresh-conduit default corrected.** Every side's extraction
> now obeys an upstream `RedstoneControl` (`always_active`, `active_with_signal`, `active_without_signal`,
> `never_active`) saved beside the insert/extract toggles and read from the conduit's neighbour signal. A
> fresh conduit no longer moves items: upstream's default control is `never_active`, whose `canExtract`
> answers false — set the source side's control (`/enderio config <x> <y> <z> <side> redstone
> always_active`) and the destination's insert. `/enderio info` prints the sides whose control is not the
> default. Republished at SDK `0a875da…` (mixins `e59da90…`, unchanged) for Minecraft 26.3; `runtime.rs`'s
> tests grew from 10 to 15 and the glue's from 10 to 12 (27 total). Package: 20 entries, **53,656 B**,
> sha256 `50b385b1b648cfd837394b7444ac0e79e33fe1762601ddd4b579f99eaba516c0`; `check` exit 0, `fits
> 0a875da` **made for**, `fits 0b14f8a` **fits**.

## Recut at 11cd443 + conduit tier values (0.2.4, 2026-12-11)

Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). The 0.2.2 package named
retired pin `0a875da…`, whose SDK assets answer 404, so it was unbuildable; every
0.2.2-and-earlier evidence run above is **historical** and no claim below rests on it.

**Repin.** `ports/tools/repin-port.sh enderio --bump patch` (dry-run printed first,
`evidence/enderio/repin-11cd443/repin-dry-run.log`; apply log beside it): manifest
`0a875da… → 11cd443…`, version `0.2.2 → 0.2.3`, `.horizon/sdk` restaged at the pin.
Version arithmetic: **0.2.3** is the repin bump alone; the recorded defect fix below
bumps once more, so the shipped package is **0.2.4** (`horizon-mod.toml` and
`Cargo.toml` together).

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Upstream defects fixed

**The item conduit moved the codec fallback rate, not the shipped rate.** The jar's
own conduit data (`enderio-8.2.12-beta.jar`, read 2026-12-11;
`evidence/enderio/repin-11cd443/` derivation in the slice report) sets the basic
item conduit's budget, and `ItemConduitTicker` uses `transferRatePerCycle()` as its
per-cycle budget — but this port moved `SPEED = 4`, the **codec fallback for
pre-8.x data** (`ItemConduit.CODEC`'s `optionalFieldOf("transfer_rate", 4)`), which
the modern jar's data overrides. Measured, not guessed:

| Jar data file | Tier id | `transfer_rate` | `ticks_per_cycle` |
|---|---|---:|---:|
| `data/enderio/enderio/conduit/item.json` | `enderio:item` | **32** | absent → codec default 20 |
| `data/enderio/enderio/conduit/enhanced_item.json` | `enderio:enhanced_item` | **64** | absent → codec default 20 |
| `data/enderio/enderio/conduit/ender_item.json` | `enderio:ender_item` | **64** | **10** |

The recipes name the same three types (`item_conduit.json` → `enderio:item`,
`energetic_item_conduit.json` → `enderio:enhanced_item`,
`vibrant_item_conduit.json` → `enderio:ender_item`); no other item tier ships.
What a user noticed: a conduit moved 4 items a second instead of 32 — eight times
too slow.

### The fix (this slice, gap 1's tier half)

- `src/runtime.rs`: `ConduitTier { id, transfer_rate, ticks_per_cycle }` and the
  `TIERS` table above (`TIER_ITEM` / `TIER_ENHANCED_ITEM` / `TIER_ENDER_ITEM`),
  derived from the jar data files. `ConduitConfig` gains a `tier` (default
  `TIER_ITEM` — the basic conduit this port places); the ticker's budget is the
  extracting conduit's tier rate and its cycle gate is that tier's own
  `ticks_per_cycle` (`is_cycle_tick(game_time, phase, tier)`).
- **The fallback applies only when data is absent or unknown, stated
  explicitly:** a present-but-unknown tier id reads as `CODEC_FALLBACK_TIER`
  (4 per 20 ticks, upstream's codec fallback) via `ConduitTier::named_or_fallback`;
  a conduit with **no** tier key at all (a pre-tier world) reads as the basic
  item conduit, because that is the only tier this port places as an item.
- `src/support.rs`: the tier id is saved in the block entity (`tier` string,
  face-independent, beside `extractControl`); `/enderio info` prints
  `Conduit: tier enderio:item 32 per 20 ticks`; **`/enderio tier <x> <y> <z> <tier>`**
  (operator level 2, like the other two commands) sets it, refusing an unknown
  tier before the conduit is touched. Upstream's tiers arrive as the placed
  stack's `enderio:conduit` component; this port places one basic item conduit,
  so the operator command stands in for the item/screen surface, recorded here
  as a deviation, not hidden. Deviation also recorded: upstream additionally
  caps each insert path by its own tier pair; this port applies only the
  extracting side's budget (the observable per-cycle total is the extracting
  tier's), and a mixed-tier network gates each source on its own tier.

### Red → green (TDD)

Red first, against the shipped `SPEED = 4` (`evidence/enderio/repin-11cd443/sdk-test-red.log`,
exit 101):

```
test runtime::tests::the_default_item_conduit_moves_the_jar_datas_rate_per_cycle ... FAILED
assertion `left == right` failed: jar-data `transfer_rate` for `enderio:item`
  left: 4
 right: 32
test result: FAILED. 26 passed; 1 failed
```

Then the tier table, its names, the unknown-data fallback, the saved round-trip
and the per-tier cycle lengths; green at **31 passed, 0 failed**
(`sdk-test-green.log`). Baseline at the new pin before the change: 27 passed
(`sdk-test-baseline.log`), so the repin itself broke nothing.

### Ladder (pin `11cd443`, every step through `build-slot.sh`, `CARGO_INCREMENTAL=0`)

Remote-forwarded with `BUILD_LOCAL` unset for test/clippy/fmt/build/check, as this
port's ladder has run since the SDK migration. **Scoped local steps (the only
`BUILD_LOCAL=1` uses): `fits` (and its log)** — the remote forwarder drops the
local `HORIZON_SDK_BASE` channel and answers the sdk-11cd443 signature/404 error
there (exit 2, `sdk-fits.log`); locally with
`HORIZON_SDK_BASE=ports/_shared/sdk/11cd443/channel` it reports the pin
(`sdk-fits-local.log`).

| Step | Command | Result |
|---|---|---|
| baseline tests at the pin | `cargo test --offline` | **27 passed**, 0 failed — `sdk-test-baseline.log` |
| tier red | `cargo test --offline` | **26 passed, 1 failed** (`left: 4, right: 32`), exit 101 — `sdk-test-red.log` |
| tests | `cargo test --offline` | **31 passed**, 0 failed — `sdk-test-green.log` |
| clippy | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-fmt-clippy.log` (`CLIPPY_EXIT:0`) |
| fmt | `cargo fmt --check` | exit 0 after the four shown reformats — `sdk-build.log` (`FMT_EXIT:0`) |
| package ×2 | `rm -f Cargo.lock; cargo horizon-mod build`, twice | **byte-identical**, **57,067 B**, 20 entries, no `Cargo.lock` packed — `sdk-build.log`, `sdk-build-second-check-fits.log`, `sdk-entries.txt` |
| check | `cargo horizon-mod check enderio.hmod` | `enderio 0.2.4 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, 57,067 B, **exit 0** |
| fits | `cargo horizon-mod fits enderio.hmod --build 11cd443` (local slot, channel above) | `11cd443 made for`, exit 0 — `sdk-fits-local.log` |
| package sha256 | `sha256sum enderio.hmod` | `cc37ebc6db10975196ebda6c9f425e74f5edc2267b41d368b7844c86e59cc876` (both builds) |

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, insert/extract toggles | **tested** | e2e legs A–D at this pin (below) |
| per-side redstone control (incl. fresh `never_active` = 0 moved) | **tested** | e2e A (default moves 0), G, H at this pin |
| **tier transfer rates** (this slice) | **tested** | unit table + e2e E (basic first jump exactly 32), I (ender first jump exactly 64, bad tier refused) |
| loot table (self-drop) | **tested** | e2e F at this pin |
| `/enderio info|config|tier` | **tested** | parsed readouts in A, E, G, I; refusal lines in G, I |
| item filters, priority, dye channels, self-feed | **not ported** | gap 1 remainder (next slice) |
| tier items/recipes, bundle, facades, wrench/probe, waterlogging | **not ported** | gap 3; the tier *values* are ported, set by `/enderio tier` |
| conduit screen | **not ported** | gap 2 (commands stand in, as before) |
| energy/fluid/redstone conduits, machines, mobs/armour/items, alloy + conduit recipe | **not ported** | gaps 4–7, unchanged |
| insert-path per-tier cap (upstream adjusts by the destination tier pair) | **not ported** | recorded deviation above; the extracting budget is exact |

### In game at this pin (launcher-built game, `native-11cd443-10189a3d8b4c`, package 0.2.4)

`ports/tools/launcher-game.sh run enderio` (one build-slot lease per leg;
`launcher-build.log`). The 0.2.2 redstone legs A–D, G, H and the F loot leg
were re-run at this pin unchanged, plus the tier legs E and I. No screenshot
was taken: the assertions are parsed counts and chat lines, and the run is
headless by design (no rendered output to look at — stated, not claimed).

```
== control: the same ids are unknown without this package ==
  setblock reply: Unknown block type 'enderio:conduit'
  conduit there: minecraft:air
== A: ...
  Conduit: links west,east
  Conduit: redstone never_active on every side
  conduit state: enderio:conduit[down=false,east=true,north=false,south=false,up=false,west=true]
  source after: 0, target after: 5
== E: the basic conduit moves exactly its jar-data rate (32 per cycle) ==
  Conduit: tier enderio:item 32 per 20 ticks
  first cycle jump: 32 (target was 0, source now 32 of 64)
== G: ... unpowered: source 5, target 0 / powered: source 0, target 5 /
     unpowered again with 5 more: source 5, target 5
== H: ... unpowered: source 0, target 5 / powered with 5 more: source 5, target 5
== I: a higher tier moves its own jar-data rate (ender 64 per 10-tick cycle) ==
  bad tier reply: Unknown conduit tier 'fluid': enderio:item, enderio:enhanced_item or enderio:ender_item.
  Conduit: tier now enderio:ender_item (64 per 10 ticks)
  Conduit: tier enderio:ender_item 64 per 10 ticks
  first cycle jump: 64 (target was 0, source now 64 of 128)
== F: ... break reply: {"block":"minecraft:air","drops":{"enderio:conduit":1},...}
PASS: ... EXIT:0        (evidence/enderio/repin-11cd443/e2e-launcher.log)
```

The first-jump deltas are **parsed inventory counts** (`ctl container` before
and after, polled once per tick until the count first rises): exactly one
cycle's budget lands in a single tick, so 32 proves the basic rate against
both the old fallback (4) and a whole-stack move, and 64 proves the ender
tier's own rate. The fresh conduit in A moved 0 under its default
`never_active` control before any config was set. Fail-capable:
`SELFTEST=1` flips A's assertion — `FAIL: SELFTEST: the source chest is
empty (5 stone moved), so the check is alive` + `EXIT:1`
(`e2e-launcher-selftest.log`), and the unmodded control game in the same
default run refuses `enderio:conduit`.

One harness failure was measured and kept, rename-preserved as
`e2e-launcher-tierword-fail.log`: the first I-leg run typed the tier as
`enderio:fluid`, and the command dispatcher's `word` argument carries no
colon (`Expected whitespace to end one argument, but found trailing data`),
so the harness died before any assertion. The fix is harness-only — short
tier names, which `ConduitTier::named` accepts — and the code is unchanged
between the two runs. **Stale logs:** a `find -size 0` over
`evidence/enderio{,-e2e}` at the start and end of this slice found **0**
zero-byte logs; nothing was regenerated or hand-edited, and the pre-existing
logs are untouched.

### Changelog (0.2.4)

> **0.2.4 — recut at SDK `11cd443…` (mixins `e59da90…`, unchanged) and the conduit
> rates corrected to the jar's own data.** A conduit now moves its tier's shipped
> budget instead of the codec fallback of 4: 32 items per 20 ticks for the basic
> item conduit, 64 per 20 for the enhanced, 64 per 10 for the ender — each
> extracting side on its own tier's cycle. `/enderio info` prints the tier and
> its rate; `/enderio tier <x> <y> <z> <tier>` sets it (operator command, standing
> in for the tier items, which are not ported). The 4-per-20 fallback now applies
> only to a present-but-unknown tier id. Package: 20 entries, **57,067 B**, sha256
> `cc37ebc6db10975196ebda6c9f425e74f5edc2267b41d368b7844c86e59cc876`; `check` exit
> 0, `fits 11cd443` made for.

## Item filters (0.2.5, 2026-12-11)

Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 1's filter half:
per-side allow/deny item-filter lists in the conduit's block entity, set by
`/enderio filter`, honoured by the ticker on both the extract and the insert
side. Package **0.2.5** (was 0.2.4).

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

Repository `Team-EnderIO/EnderIO` at `ff72695a7ab226d301fe76db7bf47195f9c591ef`
(2026-12-11, shallow clone in `/tmp`, deleted after the findings; derivation
dump: `evidence/enderio/filters-0.2.5/jar-derivation.txt`). The ATM10 jar
(`enderio-8.2.12-beta.jar`, SHA-1 `4e1d16a2…`) ships the same classes.

| Fact | Citation |
|---|---|
| One extract + one insert filter **item** per conduit node: slots 0/1 of the node's 2-slot inventory, valid only for filter-capability stacks | `ItemConduit.java:46-47,149-156` |
| The ticker tests the **extract** connection's slot-0 filter first (direction EXTRACT; empty result skips the stack), then each insert path's slot-1 filter (INSERT; empty tries the next path) — both must accept | `ItemConduitTicker.java:67-92,138-148` |
| No filter item in the slot → no capability → no filtering at all | `ItemConduitTicker.java:87` (`if (extractFilter != null)`) |
| Filter data: `matches` list, `isDenyList`, `shouldCompareComponents`, `damageFilterMode`; codec caps the list at 256 ids | `EnderItemFilter.java:21-35` |
| Matching: damage-mode gate, then item identity (`isSameItem`), components only when the advanced flag says so; allow passes listed, deny passes unlisted; no match inverts by mode — so an **empty allow filter item blocks everything** | `EnderItemFilter.java:63-81` |
| Menu capacities by filter-item type: BASIC 9, ADVANCED 18, BIG 36, BIG_ADVANCED 36 slots (rows × 9); components/damage modes only on the advanced types | `EnderItemFilterItem.java:90-93,112-114` |
| No tag matching in the general filter (the mod-id filter is a separate type matching namespaces) | `EnderItemFilter.test` (no tag read); `ModIdItemFilter.java:41-56` |
| No redstone interaction in filters themselves; extraction's redstone gate is the connection config's `canExtract` (ported in 0.2.2) | `ItemConduitConnectionConfig.java:73-83` |

### The change (and the recorded deviation)

- `src/runtime.rs`: `FilterMode { Allow, Deny }`, `ItemFilterList { mode,
  items }` capped at `MAX_FILTER_ITEMS = 36` (the largest menu, BIG), with
  `accepts(item_id)` — empty list accepts everything, allow accepts only
  listed ids, deny accepts everything but listed ids, all by item id.
  `ConduitConfig` gains `extract_filters`/`insert_filters` per face;
  saved/restored through `Saved`/`SavedFilter` like the redstone controls.
- `src/support.rs`: each list saves in the block entity as
  `extractFilter<face>` / `insertFilter<face>` strings
  (`allow:minecraft:stone`, `deny:minecraft:dirt,minecraft:gravel`); absent
  or damaged text reads as the absent filter. `/enderio info` prints
  `Conduit: filters …` (or `filters none`). **`/enderio filter <x> <y> <z>
  <side> <extract|insert> <allow|deny> <item:item>`** (operator level 2)
  appends one item id (typed `item` argument, so namespaced ids survive —
  a `word` cannot carry the colon); the separate `… <extract|insert> clear`
  usage empties a list. Side/direction/mode are parsed and refused
  **before** the conduit is touched, an unknown item is refused by the
  dispatcher's item argument (`Unknown item '…'`) before the handler runs,
  switching a live list's mode without clearing is refused, and a full list
  (36) is refused — no refusal writes anything.
- The ticker maps the source handler's current item kinds to ids once per
  destination and moves only kinds both the source side's extract list and
  the destination side's insert list accept (upstream's EXTRACT-then-INSERT
  test order), through the existing `move_resources` predicate.

**Deviation (recorded, same stand-in class as `/enderio tier`):** upstream's
filters are per-*node* filter items (one extract, one insert per conduit),
not per side; this port holds per-side lists in the block entity because the
conduit screen and the filter items are gap 2/3 work and the brief for this
slice asks for per-side lists. For the single-conduit rigs upstream and this
port coincide; on a multi-conduit network the scopes differ. Also: an empty
list here means *no filter item* (unfiltered), matching the ticker's
null-capability path — upstream's empty allow *item* would block everything,
but there is no filter item to be empty in this port. Matching is by item id
only: `blocked(shouldCompareComponents)` (advanced filters compare stack
components; the command stores ids), `blocked(DamageFilterMode)` (ids 0–10
damage-ratio modes need the stack's damage read), and the other filter types
are `blocked(filter-item-types)` (limited/existing/mod-id filters and the
filter items/recipes themselves, gap 2/3).

### Red → green (TDD)

Red first, with the predicate stubbed to accept everything and saved lists
dropped on restore (`evidence/enderio/filters-0.2.5/sdk-test-red.log`,
exit 101):

```
test runtime::tests::a_deny_filter_rejects_only_listed_items ... FAILED
test runtime::tests::an_allow_filter_accepts_only_listed_items ... FAILED
    a filtered extract side must reject dirt
test runtime::tests::filter_lists_round_trip_through_the_saved_config ... FAILED
test result: FAILED. 33 passed; 3 failed
```

Then implemented; green at **37 passed, 0 failed** (`sdk-test-green.log`) —
the 31 from 0.2.4 plus five runtime filter tests and one support round-trip.

### Ladder (pin `11cd443`, every step through `build-slot.sh`, `CARGO_INCREMENTAL=0`)

`BUILD_LOCAL` unset (remote-forwarded) for test/clippy/fmt/build/check, as
since the SDK migration. **Scoped local step (the only `BUILD_LOCAL=1` use):
`fits`** — the remote forwarder drops the local `HORIZON_SDK_BASE` channel
(exit 2, first attempt in `sdk-fits-local.log`'s history; the green run is
the file's content), locally with the channel it reports the pin. One
harness-code fix during the ladder: `cargo fmt` (formatting only) was run
locally once because the remote fmt step does not sync `src/` back; the
green `fmt --check` evidence is the remote run after it.

| Step | Command | Result |
|---|---|---|
| filter red | `cargo test --offline` | **33 passed, 3 failed**, exit 101 — `sdk-test-red.log` |
| tests | `cargo test --offline` | **37 passed**, 0 failed — `sdk-test-green.log` |
| clippy | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (after two `needless_range_loop` fixes in the new lines) — `sdk-clippy.log` |
| fmt | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package ×2 | `rm -f Cargo.lock; cargo horizon-mod build`, twice | **byte-identical**, **62,971 B**, 20 entries, no `Cargo.lock` packed — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check enderio.hmod` | `enderio 0.2.5 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, 62,971 B, **exit 0** — `sdk-check.log` |
| fits | `cargo horizon-mod fits enderio.hmod --build 11cd443` (local slot, channel set) | `11cd443 made for`, exit 0 — `sdk-fits-local.log` |
| package sha256 | `sha256sum enderio.hmod` | `eabcb41c1c47d58a9927305f907d4331ed8e5b4760c8a411d7d7612d96802733` (both builds) |

### In game at this pin (launcher-built game, `native-11cd443-619c59048134`, package 0.2.5)

`ports/tools/launcher-game.sh build enderio` (`launcher-build.log`), then
one leased `tools/e2e.sh` run per leg set. The 0.2.4 legs (control, A–E, G,
H, I tier, F loot) re-ran green in the same run, plus:

```
== J0: without a filter the first stack moves unfiltered (control) ==
  first arrival: stone 32, dirt 0
  after another cycle: stone 32, dirt 32
== J: an extract allow-filter moves only stone (dirt placed first) ==
  bad side reply: Unknown side 'sideways': down, up, north, south, west or east.
  bad direction reply: Unknown filter direction 'bogus': extract or insert.
  bad mode reply: Unknown filter mode 'sometimes': allow, deny or clear.
  bad item reply: Unknown item 'minecraft:made_up_item_xyz'   (dispatcher; info then reads filters none)
  Conduit: west extract filter allow minecraft:stone
  Conduit: filters west=extract=allow:minecraft:stone
  first arrival: target stone 32, dirt 0; source stone 0, dirt 32
  after another cycle: target stone 32, dirt 0
== K: the mirror rig, filtered to dirt, moves the dirt instead ==
  first arrival: target stone 0, dirt 32; source stone 32, dirt 0
== L: an insert deny-filter holds the dirt back at the destination ==
  Conduit: east insert filter deny minecraft:dirt
  mode switch reply: That side's insert filter is a deny list of 1 item(s): clear it before switching mode.
  first arrival: target stone 32, dirt 0; source stone 0, dirt 32
PASS: … EXIT:0        (evidence/enderio/filters-0.2.5/e2e-launcher.log)
```

J is the fail-capable core: the source's **first** slot holds dirt, so an
unfiltered conduit would land 32 dirt in cycle one (J0 proves exactly that
on its rig); the filtered rig's first arrival — polled tick by tick until
anything lands — is 32 stone / 0 dirt, both parsed `ctl container` counts,
and a further cycle moves no dirt. K mirrors it through dirt. L proves the
insert list is honoured at the destination. `SELFTEST=1` inverts J's dirt
assertion after the tier and redstone legs have passed:
`FAIL: SELFTEST: the filtered target holds no dirt (0), so the check is
alive` + `EXIT:1` (`e2e-launcher-selftest.log`). No screenshot: headless
parsed counts only, stated not claimed.

One harness flake measured and kept (`e2e-launcher-f-flake.log`): the first
run failed only at F's ground-entity count — `drops: {"enderio:conduit": 1}`
with `items_left_on_ground: 0` (the drop had landed in the player's
inventory; the 0.2.4 run read 1/1). The leg now also accepts the conduit in
the player's inventory; the `drops` assertion itself is unchanged and was
green in both runs. **Stale logs:** `find -size 0` over
`evidence/enderio{,-e2e}`: **0** zero-byte logs.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, toggles, redstone control, tier rates, loot | **tested** | e2e control + A–E, G, H, I, F at this pin (above) |
| **per-side extract/insert item filters** (this slice) | **tested** | J0 unfiltered control, J stone-only (32/0, dirt first), K mirror dirt, L insert deny, refusals (side/direction/mode/item/mode-switch) |
| filter items, recipes, screen; component/damage matching; limited/existing/mod-id filter types | **not ported** | `blocked(shouldCompareComponents)`, `blocked(DamageFilterMode)`, `blocked(filter-item-types)`; gaps 2–3 |
| priority, dye channels, self-feed | **not ported** | gap 1 remainder (next slice) |
| bundle, facades, wrench/probe, waterlogging; energy/fluid/redstone conduits; machines/mobs/items; alloy + recipe | **not ported** | gaps 3–7, unchanged |

### Changelog (0.2.5)

> **0.2.5 — per-side item filters.** Each side now carries allow/deny item
> lists (extract and insert) saved in the conduit's block entity and set by
> `/enderio filter <x> <y> <z> <side> <extract|insert> <allow|deny> <item>`
> (or `clear`); `/enderio info` prints them. The ticker moves only kinds
> both the extract and insert lists accept — upstream tests the extract
> filter, then each destination's insert filter. Item-id matching only (no
> component/damage modes, no tag matching — upstream's general filter has
> none either); lists cap at 36 ids, the largest upstream filter menu.
> Deviation recorded: upstream's filters are per-node filter *items*, here
> per-side lists until the conduit screen lands. Package: 20 entries,
> **62,971 B**, sha256
> `eabcb41c1c47d58a9927305f907d4331ed8e5b4760c8a411d7d7612d96802733`;
> `check` exit 0, `fits 11cd443` made for.

## Dye channels (0.2.6, 2026-12-11)

Pin **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 1's dye-channel
half: per-side extract/insert dye channels in the conduit's block entity,
set by `/enderio channel`, honoured by the ticker per channel. Package
**0.2.6** (was 0.2.5).

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

Repository `Team-EnderIO/EnderIO` at `ff72695a7ab226d301fe76db7bf47195f9c591ef`
(2026-12-11, shallow clone in `/tmp/opencode/enderio-upstream`, deleted after
the findings; derivation dump:
`evidence/enderio/dyechannels-0.2.6/jar-derivation.txt`). The ATM10 jar
(`enderio-8.2.12-beta.jar`, SHA-1 `4e1d16a2…`) ships the same classes and
the 16 dye-colour picker icons.

| Fact | Citation |
|---|---|
| Colour set is vanilla `DyeColor` (16 values); save keys `insert_channel` / `extract_channel` via `DyeColor.CODEC` | `ItemConduitConnectionConfig.java:16,30,32` |
| Defaults: `insertChannel = GREEN`, `extractChannel = GREEN` beside insert=false / extract=true / `NEVER_ACTIVE` / `extractRedstoneChannel = RED` | `ItemConduitConnectionConfig.java:20-26` |
| Per-channel ticking: `tickNetwork` loops `network.allChannels()` into `tickChannel`, which walks `extractConnections(channel)` and skips an extract connection with no insert paths | `ItemConduitTicker.java:35-48` |
| Network links insert paths only between matching channels (insert channel vs extracts-by-channel, extract channel vs inserts-by-channel); `allChannels` is the union of both key sets | `ConduitNetworkImpl.java:429-469,535-538` |
| The two directions are independent fields on one side's config: a side extracts on its `extractChannel` and inserts on its `insertChannel` | `ItemConduitConnectionConfig.java:20-22` |
| Channel partitioning precedes filters: per-channel tick first, then the extract filter, then each destination's insert filter | `ItemConduitTicker.java:38-45,87-92,142-148` |
| `extractRedstoneChannel` (default RED) is a *separate* colour selecting which redstone-conduit channel's signal gates `canExtract`; with only a plain neighbour signal it is unobservable | `ItemConduitConnectionConfig.java:21,73-83`; `ConduitBundleBlockEntity.java:1059-1085` |

### The change

- `src/runtime.rs`: `DyeChannel` (16 vanilla colours, ids 0–15 in vanilla
  order, serialized lowercase names, `Green` default) and the pure
  predicate `channels_match(extract, insert)`. `ConduitConfig` gains
  per-face `extract_channels`/`insert_channels` through `Saved`
  (`extract_channels`/`insert_channels` id arrays; a damaged id reads as
  green). `Port` carries both channels so the ticker can pair sides.
- `src/support.rs`: each array saves in the block entity as
  `extractChannel` / `insertChannel` IntArrays (absent/wrong shape = all
  green, so a 0.2.5 world keeps working). **`/enderio channel <x> <y> <z>
  <side> <extract|insert> <color>`** (operator level 2) sets one; side,
  direction and colour are parsed and refused **before** the conduit is
  touched. `/enderio info` prints `Conduit: channels …` (or `channels
  green on every side`). The ticker builds each extract side's insert list
  only from insert sides whose channel matches, then filters/round-robin
  apply inside that channel — upstream's per-channel tick with the channel
  gate outermost, filters still honoured within a matched channel.

Blocked parts: `blocked(extractRedstoneChannel)` — it needs a redstone
conduit's per-channel signal (gap 4); for the plain neighbour signal ported
in 0.2.2 the colour is unobservable, so it is not stored. The dye picker
screen is gap 2 (the command stands in, like `/enderio tier`/`filter`).

### Red → green (TDD)

Red first, with `channels_match` stubbed to always say yes and saved
channels dropped to green (`evidence/enderio/dyechannels-0.2.6/sdk-test-red.log`,
exit 101):

```
test runtime::tests::a_mismatched_channel_moves_nothing ... FAILED
    a mismatched channel must move nothing
test runtime::tests::dye_channels_round_trip_through_the_saved_config ... FAILED
  left: [13, 13, 13, 13, 13, 13]
 right: [15, 13, 13, 13, 14, 13]
test support::tests::the_dye_channels_round_trip_through_the_saved_compound ... FAILED
test result: FAILED. 38 passed; 3 failed
```

Then implemented; green at **41 passed, 0 failed** (`sdk-test-green.log`) —
the 37 from 0.2.5 plus three runtime channel tests and one support
round-trip. One clippy fix in the new command branch (`needless_borrow`).

### Ladder (pin `11cd443`, every step through `build-slot.sh`, `CARGO_INCREMENTAL=0`)

`BUILD_LOCAL` unset (remote-forwarded) for test/clippy/fmt/build/check.
**Scoped local step (the only `BUILD_LOCAL=1` use): `fits`** — the remote
forwarder drops the signed SDK channel; locally with
`HORIZON_SDK_BASE=…/sdk/11cd443/channel` and the package's absolute path it
reports the pin.

| Step | Command | Result |
|---|---|---|
| channel red | `cargo test --offline` | **38 passed, 3 failed**, exit 101 — `sdk-test-red.log` |
| tests | `cargo test --offline` | **41 passed**, 0 failed — `sdk-test-green.log` |
| clippy | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| fmt | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package ×2 | `rm -f Cargo.lock; cargo horizon-mod build`, twice | **byte-identical**, **66,534 B**, 20 entries, no `Cargo.lock` packed — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check enderio.hmod` | `enderio 0.2.6 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, 66,534 B, **exit 0** — `sdk-check.log` |
| fits | `cargo horizon-mod fits …/enderio.hmod --build 11cd443` (local slot, channel set) | `11cd443 made for`, exit 0 — `sdk-fits-local.log` |
| package sha256 | `sha256sum enderio.hmod` | `2556cce6d5fbc8bef09cac156120e3fcd707fa7bc31bb5fd12e34a7a674dd6fc` (both builds) |

### In game at this pin (launcher-built game, `native-11cd443-705ad2cdad9f`, package 0.2.6)

`ports/tools/launcher-game.sh build enderio` (`launcher-build.log`), then
one leased `tools/e2e.sh` run per leg set. The 0.2.5 legs (control, A–E, G,
H, I tier, J/K/L filters, F loot) re-ran green in the same run, plus:

```
== M: a mismatched dye channel moves nothing; matching it moves the 5 stone ==
  bad side reply: Unknown side 'sideways': down, up, north, south, west or east.
  bad direction reply: Unknown channel direction 'bogus': extract or insert.
  bad color reply: Unknown channel color 'puce': white, orange, …
  Conduit: channels green on every side
  Conduit: west extract channel now red
  Conduit: channels west=extract:red
  mismatched (3 cycles): source 5, target 0
  Conduit: east insert channel now red
  matched red/red: source 0, target 5
== N: the green/green control (both defaults) moves its 5 stone ==
  Conduit: channels green on every side
  green/green: source 0, target 5
PASS: … EXIT:0        (evidence/enderio/dyechannels-0.2.6/e2e-launcher.log)
```

M is the fail-capable core: the same rig, redstone/insert/filter settings
all enabling movement, moves **0 of 5 stone in 65 ticks (≥3 cycles)** while
channels differ (parsed `ctl container` counts unchanged), and delivers
all 5 once the insert channel is set red. N (and every A/E/G/H/I/J/K/L leg,
all green/green by default) moves throughout. `SELFTEST=1` now inverts M's
mismatch count in place of J's filter assertion (the relocation is in
`tools/e2e.sh`): after the tier, redstone and filter legs pass it fails at
M — `FAIL: SELFTEST: the mismatched target holds no stone (0), so the check
is alive` + `EXIT:1` (`e2e-launcher-selftest.log`). No screenshot: headless
parsed counts only, stated not claimed. **Stale logs:** `find -size 0` over
`evidence/enderio{,-e2e}`: **0** zero-byte logs.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, toggles, redstone control, tier rates, loot | **tested** | e2e control + A–E, G, H, I, F at this pin |
| per-side item filters | **tested** | J0, J, K, L at this pin |
| **per-side dye channels** (this slice) | **tested** | M mismatch 0-in-3-cycles then red/red delivery, N green/green control, refusals (side/direction/color, pre-write) |
| `extractRedstoneChannel` | **blocked(extractRedstoneChannel)** | needs a redstone conduit's per-channel signal; gap 4 |
| priority, self-feed | **not ported** | gap 1 remainder (next slice) |
| tier items/recipes, filter items/screen, dye picker | **not ported** | gaps 2–3; commands stand in |
| bundle, facades, wrench/probe, waterlogging; energy/fluid/redstone conduits; machines/mobs/items; alloy + recipe | **not ported** | gaps 3–7, unchanged |

### Changelog (0.2.6)

> **0.2.6 — per-side dye channels.** Each side now extracts and inserts on
> its own dye channel (vanilla's sixteen colours, green by default), saved
> in the conduit's block entity and set by
> `/enderio channel <x> <y> <z> <side> <extract|insert> <color>`;
> `/enderio info` prints them. The network ticks per channel as upstream
> does: items move only between an extract side and insert sides sharing
> its channel, with tiers, redstone control and filters still applying
> inside a matched channel. A conduit saved before this version reads as
> green on every side, upstream's default. Package: 20 entries,
> **66,534 B**, sha256
> `2556cce6d5fbc8bef09cac156120e3fcd707fa7bc31bb5fd12e34a7a674dd6fc`;
> `check` exit 0, `fits 11cd443` made for.

## Recut at 7ec3f5b + item priority (0.2.8, 2026-12-15)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). The 0.2.6 package
named retired pin `11cd443…`, so it was recut first: `repin-port.sh enderio
--bump patch --apply` (manifest `0.2.6 → 0.2.7`, `.horizon/sdk` restaged at
`7ec3f5b`; gate log and upstream derivation in
`evidence/enderio/priority-0.2.8/`). Version arithmetic: **0.2.7** is the
repin bump alone; the priority product below bumps once more, so the shipped
package is **0.2.8** (`horizon-mod.toml` and `Cargo.toml` together, both
verified unused against main's head 0.2.6 and the open-PR list).

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed) — and a correction

Repository `Team-EnderIO/EnderIO` at `a37478ee997f22567dd13630b0f5ad98ae084e98`
(2026-12-15, shallow clone in `/tmp/opencode`, deleted after the findings;
derivation dump: `evidence/enderio/priority-0.2.8/upstream-derivation.txt`).

| Fact | Citation |
|---|---|
| One `priority` int per side config; `DEFAULT` priority 0; `withPriority` clamps `Math.min(9999, Math.max(-9999, p))` | `ItemConduitConnectionConfig.java:20-27,39,134-137` |
| The ITEM type registers **no** plain `connectionComparator` (ENERGY does); it registers a `PriorityConnectionPathComparator` keyed on the config priority of `path.end()` | `EIOConduitTypes.java:68-71` (ITEM) vs `:38-47` (ENERGY) |
| That comparator orders higher priority first, then falls back to path length / Manhattan distance | `PriorityConnectionPathComparator.java:34-36`; `DefaultConnectionPathComparator` |
| `ConduitNetworkImpl.sortConnectionLists` sorts the three path lists by it; the plain extract list is only sorted when a basic comparator exists (null for ITEM) | `ConduitNetworkImpl.java:541-557` |
| The ticker walks `network.extractConnections(channel)` (insertion order for ITEM) and, per extract, `network.insertConnectionsFrom(extract)` — paths **ending at the insert side** | `ItemConduitTicker.java:44-47` |
| Upstream's gametest `itemConduitManualPriority`: "prioritise highest priority container first, before closest" — `withPriority(2)` on the **insert** end, item lands there | `ItemConduitTests.java:113-135` |

**Correction to the previous tail's rig sketch:** the tail proposed ordering
*extract* sides. For the item type upstream does not do that — priority
orders the insert destinations a path ends at (the gametest sets it on the
insert end). This slice ports that behaviour; the tail's two-source
extract-order rig is not built because upstream would not pass it. The
clamp, the saved field and the priority-0 control from the tail all stand.

### The change

- `src/runtime.rs`: `PRIORITY_MIN`/`PRIORITY_MAX` (−9999/9999) and
  `clamp_priority`; `ConduitConfig` gains `priorities` (default 0),
  `priority(face)` and `with_priority(face, value)` (clamped, upstream's
  `withPriority`); `Saved.priorities` round-trips it (`from_saved` clamps a
  damaged value); `Port` carries the side's priority; `insert_order`
  stable-sorts insert destinations by priority descending, then applies
  the round-robin rotation to the sorted list (upstream rotates its sorted
  `insertPaths`).
- `src/support.rs`: the array saves in the block entity as `priority`
  (absent/wrong shape = all zero, so a 0.2.6 world reads as default);
  **`/enderio priority <x> <y> <z> <side> <value>`** (operator level 2,
  typed `integer` argument) sets one clamped — an unknown side is refused
  pre-write and the confirmation prints the clamped value saved;
  `/enderio info` prints `Conduit: priorities …` (or `priorities 0 on
  every side`).
- Recorded deviation: upstream's tie fallback is path length then
  Manhattan distance; this port keeps list (conduit/face) order on equal
  priorities. Equal-priority rigs in this port's networks have no
  length/distance spread to observe, and leg P pins the both-zero order.
  The priority screen buttons (gap 2) stay `blocked(screen)` — the command
  is the stand-in, as with tier/filter/channel.

### Red → green (TDD, hosted)

Baseline quoted from the 0.2.6 section: **41 passed** at `11cd443`. RED
first, hosted (`gh-slice` run **49605616726**, ladder `EXIT:101`):
`43 passed; 2 failed` — `insert_order_puts_the_highest_priority_destination_first`
(`left: [0, 1, 2]`, `right: [1, 0, 2]`) and
`round_robin_rotates_the_priority_sorted_order` (`left: [0, 1, 2]`,
`right: [1, 2, 0]`), with `insert_order` still ignoring priority
(`evidence/enderio/priority-0.2.8/sdk-test-red.log`). The first red attempt
(run 49599677295) died at `fmt` EXIT:1 before the tests ran; kept as
`sdk-fmt-firstattempt.log`, formatting fixed locally. One compile fix in
the new command branch (`*value`, run 49608011066 E0308) and one harness
flake (run 49617772647: SELFTEST leg died at the control leg's
`rm -rf` under `set -e` while the game flushed saves — EXIT:1 without
reaching leg O; kept in `run-49617772647-selftest-flake/`, harness cleanup
made `|| true` with a sleep) precede the green run. Green: **46 passed,
0 failed** (run 49619917670).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full run=49619917670` (GH core 97%,
Circle remaining 29631/30000). Test branch `test/github-actions-enderio`
on `AdLf0208/ender_io` @ `1b421ffdb23957d1025a9d4a3c119298a1fc3537` carried
the exact slice bytes (prepare adaptations: CLONE/PORT rewrite, RUN_SELFTEST=true).

| Step | Result |
|---|---|
| fmt / test / clippy (hosted ladder) | `EXIT:0` ×3 — **46 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build (released launcher 0.2.110, direct) | `native-7ec3f5b-7905a693d51d built and selected`, `EXIT:0` — `launcher-build.log` |
| e2e default (hosted, headline legs A–P + F same run) | `PASS: …` + `EXIT:0` — `e2e-hosted-49619917670.log` |
| SELFTEST inverted leg (hosted) | `FAIL: SELFTEST: the high-priority target holds 32 stone, so the check is alive` + `EXIT:1` — `e2e-hosted-selftest-49619917670.log` |
| package ×2 (local bare `cargo horizon-mod build`, slots removed; same source bytes the hosted run built) | **byte-identical** (`cmp` clean), **68,624 B**, 20 entries, no `Cargo.lock` packed, version inside `0.2.8` |
| check | `enderio 0.2.8 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, 68,624 B, **exit 0** |
| fits | `7ec3f5b  made for`, exit 0 (local signed channel) — `sdk-fits-local.log` |
| package sha256 | `bba47b24ebedac6a533fb92ad32ebe7503d99cebc897e173e5fb3b3ced620f80` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49619917670, `native-7ec3f5b-7905a693d51d`)

The 0.2.6 legs (control, A–E, G, H, I, J/K/L, M/N, F) re-ran green in the
same run, plus:

```
== O: a high-priority insert destination takes the first cycle ahead of the face-order destination ==
  bad side reply: Unknown side 'sideways': down, up, north, south, west or east.
  Conduit: south priority now 9999
  Conduit: south priority now 10
  Conduit: priorities south=10
  first arrival: south 32, north 0; source 32 of 64
== P: both priorities 0 keep face order (control) ==
  Conduit: priorities 0 on every side
  first arrival: north 32, south 0; source 32 of 64
PASS: … EXIT:0        (evidence/enderio/priority-0.2.8/e2e-hosted-49619917670.log)
```

O is the fail-capable core, mirroring upstream's `itemConduitManualPriority`
(one source, two insert containers, the later-in-face-order one carrying
the priority): parsed `ctl container` counts show the first cycle's exact
32 landing in the priority-10 south chest and none in the north chest,
while P's both-zero rig lands its first 32 in the face-order north chest.
`SELFTEST=1` (relocated from M to O, as M's relocation preceded it) inverts
O's assertion after every earlier leg passes:
`FAIL: SELFTEST: the high-priority target holds 32 stone, so the check is
alive` + `EXIT:1`. The unmodded control game in the same default run refuses
`enderio:conduit`. No screenshot: the run is headless by design, no frames
were captured and the hosted run exported no `e2e-shots` artifact — stated,
not claimed.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, toggles, redstone control, tier rates, loot | **tested** | e2e control + A–E, G, H, I, F at this pin |
| per-side item filters | **tested** | J0, J, K, L at this pin |
| per-side dye channels | **tested** | M, N at this pin |
| **per-side priority (insert ordering, clamped)** | **tested** | O south=10 (20000→9999 clamp proved) takes 32 ahead of face-order north; P both-0 keeps face order; bad-side refusal; unit clamp/round-trip/rotation tests |
| extract-side priority ordering (previous tail sketch) | **not upstream (corrected)** | ITEM has no connection comparator; ordering is by insert-end priority (gametest above) |
| self-feed | **not ported** | gap 1 remainder (next slice) |
| tier/filter items, conduit screen, dye picker | **not ported** | gaps 2–3; commands stand in |
| bundle, facades, wrench/probe, waterlogging; energy/fluid/redstone conduits; machines, mobs/armour/items, alloy + recipe | **not ported** | gaps 3–7, unchanged |

### Changelog (0.2.8)

> **0.2.8 — recut at SDK `7ec3f5b…` (mixins `e59da90…`, unchanged) and
> per-side item priority.** Each side now carries a priority (default 0,
> clamped −9999..9999 as upstream's `withPriority`), saved in the conduit's
> block entity and set by `/enderio priority <x> <y> <z> <side> <value>`;
> `/enderio info` prints it. Insert destinations are tried highest-priority
> first, as upstream's path comparator orders them (its gametest puts the
> priority on the insert container), with the round-robin rotation applied
> after the sort and equal priorities keeping face order. A conduit saved
> before this version reads as priority 0 on every side. Package: 20
> entries, **68,624 B**, sha256
> `bba47b24ebedac6a533fb92ad32ebe7503d99cebc897e173e5fb3b3ced620f80`;
> `check` exit 0, `fits 7ec3f5b` made for.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Resume verification (provider-death resume, 2026-12-15)

The session that produced the run above died on a provider rate limit after
dispatching run **49608011066**, which completed as `conclusion=failure`
(`gh run view`: completed, head `a8453d723…`; `unit.log` `error[E0308]` at
line 82 — the `*value` compile fix noted in the red→green section). That run
was superseded in the same campaign by the flake run 49617772647 (kept
attempt, above) and the final green run **49619917670**; the resume session
did **not** redispatch. Fresh checks on the resumed session:
`gh-slice.sh await enderio 49608011066` → `conclusion=failure`;
`gh-slice.sh await enderio 49619917670` → `conclusion=success`;
`gh-slice.sh mirror enderio 49619917670` re-mirrored (verdict: `PASS: …` +
`EXIT:0`, `FAIL: SELFTEST: the high-priority target holds 32 stone…` +
`EXIT:1`; "no e2e-shots artifact — harness captured no frames", headless by
design, stated not claimed). Merge state re-checked sparse:
`gh pr list --search enderio` → `[]`; upstream `main` head is still 0.2.6
(`kind=native-mod`, owners `["AdLf0208"]`) — 0.2.8 unused, Update route for
the orchestrator, no PR action taken here. Gates re-run on the final bytes:
`licence-gate.py`/`dispatch-gate.py` exit 0; `check-skills.py --notes
ports/enderio --strict` PASS; `verify-sdk-package.py enderio` **1/1**
(package 68,624 B, sha256 `bba47b24…620f80`, matches tree);
`check-e2e-logs.py enderio --strict` → `logs=13 ok=13 missing-exit=0
bad-exit=0` exit 0 — reaching that required renaming the kept flake attempt
`e2e-selftest.log` → `selftest-attempt-49617772647.log` (content
byte-identical, sha256 `e3b2f96c…474dad`, rename recorded in that
directory's `verdict.txt`): it is an `EXIT:1` harness death with no `FAIL`
verdict, not a final leg. Package duty re-proved locally:
`sdk-build-resume.log`/`sdk-build-second-resume.log` (×2, `cmp` identical,
68,624 B, sha256 `bba47b24…620f80` == deployed root file, version inside
0.2.8, no `Cargo.lock` packed), `sdk-check-resume.log` exit 0,
`sdk-fits-resume.log` `7ec3f5b made for` exit 0. Cleanup: no local
`~/.cache/horizon-e2e/7ec3f5b/enderio` export cache, no `native-7ec3f5b-*`
local version dir and no `target/*.per-port` existed (hosted-only slice;
`gh run list` on `test/github-actions-enderio` shows all runs completed);
deleted this session's `/tmp/opencode` build copy and
`ports/enderio/target/horizon-mod` (68K). Delivered `.hmod`, evidence logs
and the current-pin SDK channel were not touched.

## Self-feed (0.2.9, 2026-12-15)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 1's
remainder: upstream's per-side `isSelfFeed`, beside the priorities.
Package **0.2.9** (was 0.2.8). Merge state at gate time, measured not
assumed: PR **#2386** (`Update enderio 0.2.8`) is **open**, not merged,
and `main`'s head is still 0.2.6 — so the brief's "0.2.8 landed" premise
did not hold; **0.2.9 appears on neither `main` nor the open PR branch
and is unused either way** (gate log:
`evidence/enderio/selffeed-0.2.9/gate.log`). No PR action in this slice;
the orchestrator appends 0.2.9 to #2386's branch.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Upstream semantics | `isSelfFeed` (default false) is read from the **extract** connection's config; the ticker skips an insert path ending at that same node+side unless on | `ItemConduitTicker.java:65,122-127`; `ItemConduitConnectionConfig.java:20-26,38,129-132` (clone `a37478ee…`, `upstream-derivation.txt`) |
| Per-side flag persistence | expressible: one BE int mask beside `priority`, absent = 0 (off) | `support.rs` `read_config`/`write_config` priority shape |
| Conduit tick read route | expressible: `tick_network`'s source endpoint carries the flag (`Port.self_feed` from `ports()`), the destination filter already identifies the self endpoint | `support.rs` tick filter (was hardcoded off) |
| Slot-count readback | expressible: `ctl container` `slots[N]` parsed per slot in the e2e | `tools/e2e.sh` `slot_of` |
| Move order (the crux) | pin `move_resources` extracts **first** (`resource.rs:651,656`), so same-handler self-feed would merge straight back and net zero — **unobservable**. Upstream inserts before the real extract (`ItemConduitTicker.java:76,150-155`): a full source slot's returned items spill to the next slot. Expressible with an insert-first self-move (`insert_any` + `extract` in one transaction) for the self endpoint only | pin `horizon-mod-vocab/src/content/resource.rs:538-571,591-668` |
| Upstream gametest | none for self-feed (4 item-conduit gametests, none names it) | `ItemConduitTests.java:42,83,114,145` |

So the slice is **not** `blocked(self-feed-observable)`: the rig below
shows the slot difference, with the insert-first order doing the work.

### The change

- `src/runtime.rs`: `ConduitConfig.self_feed` mask (default 0),
  `self_feed(face)`/`with_self_feed(face, on)`; `Saved.self_feed`
  round-trips it (a damaged mask reads all-off); `Port.self_feed`
  carries it per face; pure predicate `may_self_feed(extract_flag,
  same_endpoint)` (off skips only the self path).
- `src/support.rs`: the mask saves in the BE as `selfFeed` (absent = 0,
  so a 0.2.8 world reads off everywhere); `/enderio config <x> <y> <z>
  <side> selffeed <on|off>` (also `self_feed`, operator level 2, parsed
  pre-write like redstone) sets one face; `/enderio info` prints
  `Conduit: self-feed …`. `tick_network`'s destination filter takes the
  self endpoint iff the **source** port's flag is on, and the self move
  runs insert-first in one transaction (`move_self_feed`): insert into
  the still-full handler, then extract the same amount from the source
  slot, rolling back whole if the extract cannot answer.
- Recorded deviation: for a path ending at the **same inventory via a
  different endpoint** (upstream also inserts simulatively there), this
  port keeps the generic extract-first `move_resources`, which nets
  zero in one handler. Only the upstream-defined self path (same node
  equivalent: same conduit+face) gets the insert-first move. No
  upstream gametest covers that shape either.

### Red → green (TDD, hosted)

Baseline quoted from the 0.2.8 section: **46 passed** at `7ec3f5b`.
RED first, hosted (`gh-slice` run **49648493540**, `unit.log` EXIT:101):
**47 passed; 3 failed** — `may_self_feed_gates_only_the_self_path`
("on may take the self path"), `self_feed_is_per_face_and_carried_by_ports`,
and support `the_config_round_trips_through_the_saved_compound`
(`self_feed: 0` read back vs `16` written)
(`evidence/enderio/selffeed-0.2.9/sdk-test-red.log`). One test bug of
mine was exposed and fixed in the green step (the out-of-range assert
read a face already set). CircleCI ladder dispatch answered HTTP 403
twice (with and without parameters, after a circle-backend prepare), so
the ladder ran on the GitHub backend instead
(`ROUTE_DECISION backend=github kind=ladder override=--backend`);
the full route is GitHub in any case. Green: see ladder below.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full run=49651753758` (route said
github; GH core 87%, Circle remaining 29631/30000 — the ladder-kind
route said circle but CircleCI dispatch answered HTTP 403 twice, so
the RED ladder ran on GitHub, and the full run below is GitHub by
route). Test branch `test/github-actions-enderio` on
`AdLf0208/ender_io` @ `b15ce76137f0785d8c456f032157330c877018ce`
carried the exact slice bytes; run **49651753758** was the
push-triggered run for that sha (created 21:28Z on prepare's push,
completed `conclusion=success` 21:40Z), resolved by the dispatch
after a GitHub secondary-rate-limit backoff (dispatch attempts at
21:28-21:43Z answered 403 "API rate limit exceeded" while the branch
existed — `git ls-remote` showed `b15ce76…` throughout; sparse single
checks only, no polling).

| Step | Result |
|---|---|
| fmt / test / clippy (hosted ladder) | `EXIT:0` ×3 — **50 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build (released launcher 0.2.110, direct) | `EXIT:0` — `launcher-build.log` |
| e2e default (hosted, headline legs A–P + Q/R/S + F same run) | `PASS: …` + `EXIT:0` — `e2e-hosted-49651753758.log` |
| SELFTEST inverted leg (hosted) | `FAIL: SELFTEST: the self-fed chest's slots are slot0=32 slot1=32, so the check is alive` + `EXIT:1` — `e2e-hosted-selftest-49651753758.log` |
| package ×2 (local bare `cargo horizon-mod build`, same source bytes the hosted run built) | **byte-identical** (`cmp` clean), **70,696 B**, 20 entries, no `Cargo.lock` packed, version inside `0.2.9` |
| check | `enderio 0.2.9 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, 70,696 B, **exit 0** |
| fits | `7ec3f5b  made for`, exit 0 (local signed channel) — `sdk-fits-local.log` |
| package sha256 | `e6dc2af97c121d6a9fe67f61057639ac35fb63b39621ea4d1c18499de61809d7` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49651753758, released launcher 0.2.110)

```
== Q: self-feed off: the only insert path is the extract side itself, slots frozen ==
  Conduit: self-feed off on every side
  slots after 2+ cycles (self-feed off): slot0 64, slot1 0, total 64
== R: self-feed on: the returned 32 land in slot 1, slot 0 keeps 32 ==
  Conduit: west selffeed now on
  Conduit: self-feed on west
  slots (self-feed on): slot0 32, slot1 32, total 64
  slots (self-feed off again): slot0 32, slot1 32, total 64
== S: self-feed is per-face: the east side feeds itself under its own flag ==
  Conduit: east selffeed now on
  Conduit: self-feed on east
  slots (east self-feed on): slot0 32, slot1 32, total 64
PASS: … EXIT:0
```

R is the fail-capable core: parsed `ctl container` slot counts show a
full source slot's returned 32 in slot 1 (upstream's insert-before-
extract order), where Q's identical-but-off rig stays frozen and the
same rig switched back off freezes at [32, 32]. `SELFTEST=1` is
relocated from O to R and fails naming the observed slots. The 0.2.8
legs (control, A–E, G, H, I, J/K/L, M/N, O/P, F) re-ran in the same
hosted run. Screenshots: the run is headless by design; no frames were
captured and no `e2e-shots` artifact was exported — stated, not
claimed (pixel/text assertions are the parsed counts above).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, toggles, redstone control, tier rates, loot | **tested** | e2e control + A–E, G, H, I, F at this pin |
| per-side item filters | **tested** | J0, J, K, L at this pin |
| per-side dye channels | **tested** | M, N at this pin |
| per-side priority (insert ordering, clamped) | **tested** | O, P at this pin |
| **per-side self-feed (extract-side flag, insert-first)** | **tested** | Q west off frozen [64,0]; R west on [32,32] then off frozen; S east on [32,32]; unit mask/round-trip/predicate/per-face tests |
| same-inventory-via-other-endpoint insert order | **not ported** (recorded deviation above) | generic move nets zero there; no upstream gametest |
| tier/filter items, conduit screen, dye picker, self-feed screen toggle | **not ported** | gaps 2–3; commands stand in |
| bundle, facades, wrench/probe, waterlogging; energy/fluid/redstone conduits; machines, mobs/armour/items, alloy + recipe | **not ported** | gaps 3–7, unchanged |

### Changelog (0.2.9)

> **0.2.9 — per-side self-feed.** Each side now carries a self-feed flag
> (default off, as upstream's `isSelfFeed`), saved in the conduit's
> block entity and set by `/enderio config <x> <y> <z> <side> selffeed
> <on|off>`; `/enderio info` prints it. An extracting side whose flag is
> on may hand items to the insert side that is itself, inserted before
> the real extract exactly as upstream's ticker does — so a full source
> slot's returned items land in the next slot (slot0 64 becomes
> [32, 32]) instead of merging straight back. A conduit saved before
> this version reads as off on every side. Package: 20 entries,
> **70,696 B**, sha256
> `e6dc2af97c121d6a9fe67f61057639ac35fb63b39621ea4d1c18499de61809d7`;
> `check` exit 0, `fits 7ec3f5b` made for.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Conduit screen, boolean subset (0.2.10, 2026-12-16)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; manifest was
already at this pin at 0.2.9, so no recut — gate log in
`evidence/enderio/screen-0.2.10/gate.log`). Gap 2's screen half:
right-clicking a conduit opens its screen — a 3-row chest menu titled
`Ender IO Conduit` whose slots flip the boolean toggles in the same BE
compound the operator commands write. Package **0.2.10** (was 0.2.9;
unused on main, whose head is 0.2.9 under PR #2401 merged, and on no
open PR — Update route for the orchestrator, no PR action here).

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Menu surface at `7ec3f5b` | expressible | `host.menus open_menu` (`menus.rs:20`), `menu_set_items:43`, `menu_clicked` hook (`hooks/menu_clicked.rs:19`), `BlockPart::use_item_on`/`use_without_item`; proven pattern in `ports/elevatorid` (click part + binding map + `menu_set_items` redraw) |
| BE write route | expressible | this port's `conduit_at`/`read_config`/`write_config`/`replace_data` (the command write path) |
| Boolean toggles | **landed** | insert/extract/self-feed per face + round robin (slots 0–18 below) |
| Multi-state screen values | **not in subset** | redstone (4-state), tier (3-state), channels (16-state), priority (int), filter lists stay operator commands — deferred screen widgets, recorded below, not pin-blocked |

### The change

- `src/runtime.rs`: `SCREEN_ROWS`/`SCREEN_SLOTS` (3/27), `ScreenToggle`
  (`Insert(face)` slots 0–5, `Extract` 6–11, `SelfFeed` 12–17,
  `RoundRobin` 18; 19+ empty), `screen_toggle_at`, `screen_toggle_is_on`,
  `screen_toggle_flip`, `screen_item` (lime dye on, gray dye off).
- `src/support.rs`: `ConduitClick` block part (`use_item_on` +
  `use_without_item`; sneaking passes through so placing against a
  conduit works) opens the screen over the conduit's saved config and
  binds `(window, pos, dimension)` per player; `on_menu_clicked` flips
  the clicked toggle via the command write path and redraws with
  `menu_set_items`; `on_menu_closed` forgets the binding. Deviation:
  chest-menu slots carry dye items, not upstream's labelled widgets —
  slot position encodes face+kind (layout above), and the parsed
  `ctl screen` slots are the assertion surface.
- `src/lib.rs`: registers the click part on `enderio:conduit` and the
  `menu_clicked`/`menu_closed` hooks.
- `tools/e2e.sh`: launch is now `--offscreen` (`ctl click-slot` needs a
  renderer), `SHOT_DIR` honoured, legs T/U added, SELFTEST relocated
  from R to T.

### Red → green (TDD, hosted)

Baseline quoted from the 0.2.9 section: **50 passed** at `7ec3f5b`.
RED first, hosted (`gh-slice` run **49690994345**, `unit.log` EXIT:101):
**50 passed; 3 failed** — the three new screen tests (stubs returned
`None`/off/unchanged) (`evidence/enderio/screen-0.2.10/sdk-test-red.log`).
Two kept attempts precede it: run **49688832170** died at `fmt` EXIT:1
(`sdk-fmt-firstattempt.log`, formatting fixed), and run **49695886448**
died at fmt + `E0382` borrow-after-move in `screen_toggle_flip`
(`native-build-green1-e0382.log`; fixed by reading the bit before the
consuming `with_*`). Run **49697016432** then passed unit (53) and the
full e2e but failed clippy EXIT:101 (`sdk-clippy-green1.log`: a range
loop in `screen_items` and a `bool_assert_comparison` in the new test;
both fixed at the named lines). CircleCI dispatch answered HTTP 403
twice on the first attempt (route said circle, budget 29574/30000), so
every dispatch used `--backend github` on the same prepared branch
(`ROUTE_DECISION backend=github kind=full override=--backend`).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full override=--backend (route said circle)`.
Test branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`da5b8fc4f0b209da8768ba1b45fed203298e9e9e` carried the exact slice
bytes; final run **49698905282** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy (hosted ladder) | `EXIT:0` ×3 — **53 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build (released launcher 0.2.110, direct) | `EXIT:0` — `launcher-build.log` |
| e2e default (hosted, headline legs A–U + F same run) | `PASS: …` + `EXIT:0` — `e2e-hosted-49698905282.log` |
| SELFTEST inverted leg (hosted) | `FAIL: SELFTEST: the east insert slot after the click is minecraft:lime_dye, so the check is alive` + `EXIT:1` — `e2e-hosted-selftest-49698905282.log` |
| package ×2 (local bare `cargo horizon-mod build`, slots removed; same source bytes the hosted run built) | **byte-identical** (`cmp` clean), **75,745 B**, 20 entries, no `Cargo.lock` packed, version inside `0.2.10` (`sdk-build.log`, `sdk-build-second.log`) |
| check | `enderio 0.2.10 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, 75,745 B, **exit 0** — `sdk-check.log` |
| fits | `7ec3f5b  made for`, exit 0 (local signed channel) — `sdk-fits-local.log` |
| package sha256 | `74d8367d272c52e168261071fc406d87266b3f44b21b3ce12fb0bc95e5b5e2b6` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49698905282, released launcher 0.2.110)

```
== T: the conduit screen flips east insert and the stone moves ==
  screen: ... "Ender IO Conduit" ...
  slots before click: slot5(east insert)=minecraft:gray_dye slot10(west extract)=minecraft:lime_dye
  screen-t screenshot: .../screen-t.png
  east insert slot after click: minecraft:lime_dye
  Conduit: config extract down,up,north,south,west,east; insert east; round robin off
  target after screen insert: 5, source: 0
== U: the screen's east self-feed slot flips self-feed on ==
  east self-feed slot (17) before click: minecraft:gray_dye
  east self-feed slot after click: minecraft:lime_dye
  Conduit: self-feed on east
  slots (east self-feed via screen): slot0 32, slot1 32, total 64
PASS: … EXIT:0        (evidence/enderio/screen-0.2.10/e2e-hosted-49698905282.log)
```

T is the fail-capable core: a fresh conduit (insert nowhere) whose
east insert is flipped by a real `ctl click-slot` — parsed screen slot
gray→lime, `/enderio info` then reads `insert east`, and exactly the 5
stone moves. U proves the per-face self-feed slot the same way (the
[32, 32] shuffle). `SELFTEST=1` (relocated from R to T) inverts T's
slot assertion after every earlier leg passes. The 0.2.9 legs
(control, A–E, G, H, I, J/K/L, M/N, O/P, Q/R/S, F) re-ran in the same
hosted run. **Screenshots:** the run exported `e2e-shots` (final
`2e6ae6f27acc4b25bc09cdbc1ddbf99419a91456285f1d556ace75d7bc538b16`,
intermediate `091d8157f0e7d5bf6605f5c8fea42536f0f857a99e807e966650147b959f7cd9`);
read-opened both — `Ender IO Conduit` title, gray insert row, lime
extract row, gray self-feed/round-robin slots, agreeing with the
parsed assertions — verdicts recorded in `gate.log`, PNGs deleted
locally per protocol (never committed upstream).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, toggles, redstone control, tier rates, loot | **tested** | e2e control + A–E, G, H, I, F at this pin |
| per-side item filters, dye channels, priority, self-feed (commands) | **tested** | J/K/L, M/N, O/P, Q/R/S at this pin |
| **conduit screen boolean toggles** (this slice) | **tested** | T east insert gray→lime + info `insert east` + 5 stone moved; U east self-feed slot 17 gray→lime + info + [32, 32]; screenshot read-opened |
| screen widgets for redstone/tier/channels/priority/filters | **not ported** (deferred subset) | commands stand in; gap 2 remainder |
| tier items/recipes, filter items, dye picker | **not ported** | gap 3; commands stand in |
| bundle, facades, wrench/probe, waterlogging; energy/fluid/redstone conduits; machines, mobs/armour/items, alloy + recipe | **not ported** | gaps 3–7, unchanged |

### Changelog (0.2.10)

> **0.2.10 — the conduit screen (boolean subset).** Right-clicking a
> conduit now opens its screen: a chest menu (`Ender IO Conduit`) whose
> lime/gray dye slots flip insert, extract and self-feed per face
> (slots 0–17 in face order) and the round-robin toggle (slot 18),
> writing the same saved configuration the `/enderio` commands set —
> a screen click on east insert is read back by `/enderio info` and
> gates the next cycle's move. Redstone control, tier, channels,
> priority and filters stay operator commands in this subset. The e2e
> runs `--offscreen` now (menu clicks need a renderer) and proves the
> screen in legs T/U. Package: 20 entries, **75,745 B**, sha256
> `74d8367d272c52e168261071fc406d87266b3f44b21b3ce12fb0bc95e5b5e2b6`;
> `check` exit 0, `fits 7ec3f5b` made for.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Tier items and recipes (0.2.11, 2026-12-16)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 3's
tier half: upstream has **one** conduit item for all tiers — the tier
rides its `enderio:conduit` component (`enderio:item` /
`enderio:enhanced_item` / `enderio:ender_item`), stamped by the
recipes. This slice registers that component, carries the binder
chain and the three tier recipes, and saves the placed stack's tier
into the conduit's BE. Package **0.2.11** (was 0.2.10; unused on main,
whose head is 0.2.9, and not on open PR #2466 which carries 0.2.10 —
Update route for the orchestrator, no PR action here). Gate log:
`evidence/enderio/tieritems-0.2.11/gate.log` (brief line 334's
`ports/laserbridges` is template residue; ownership is enderio).

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Register `enderio:conduit` component | present | `Hooks::component_types` (sdk `hooks/component_types.rs`); `enderstorage` FrequencyTag pattern |
| Read it at placement | present | `ItemPart::on_block_placed_by` (stack pre-shrink, BE data applied); `stack.get(&TierTag)` |
| Save tier to BE | present | existing `conduit_at`/`read_config`/`with_tier`/`write_config`/`replace_data` path |
| Recipe result components | present | `compactmachines` recipes carry result `components` |
| Alloy ingredients | **stand-in deviation** | alloy system (gap 7) unported: the four `c:ingots/*_alloy` tags carry vanilla stand-ins (iron/emerald/gold/diamond); repoint when alloys land |
| Upgrade recipes | **not ported** | component-typed ingredient (`type: enderio:conduit`) unverified at pin |

### The change

- `src/runtime.rs`: `tier_from_component(Option<&str>)` — absent = basic,
  present id = its tier, unknown = codec fallback (the saved-tier split).
- `src/support.rs`: `TIER_COMPONENT`/`TierTag` (string-only decode),
  `declare_tier_component`, `stack_tier`, `PlacedTier` ItemPart writing
  the stack's tier into the placed conduit's BE; absent component writes
  nothing (fresh default is basic).
- `src/lib.rs`: `component_types` hook + `item_part` for the conduit item.
- Content: `conduit_binder`/`conduit_binder_composite` items (stick
  template declarations, jar models/textures carried under the
  Unlicense, lang, creative tab); six recipes in 26.3 shape (composite
  shaped, binder smelting+blasting, basic/energetic/vibrant shaped with
  result components); `c:gravels`/`c:sands` vanilla tags and the four
  alloy stand-in tags.
- `tools/e2e.sh` + new `tools/craft_tier.py`: leg V crafts all four
  shaped recipes in a real crafting table, smelts/blasts binder in
  furnaces, places the crafted enhanced stack; SELFTEST relocated T→V.

### Red → green (TDD, hosted)

Baseline quoted from the 0.2.10 section: **53 passed** at `7ec3f5b`.
RED first, hosted (push-triggered run **49702473768** @`4c424ee`,
`unit.log` EXIT:101): **53 passed; 1 failed** —
`the_placed_tier_comes_from_the_stack_component`
(`evidence/enderio/tieritems-0.2.11/sdk-test-red.log`). Dispatch during
that window answered GitHub secondary-limit 403 (observation delay;
resolved by sparse checks, run completed server-side). Green attempt 1
(run **49703927099**) passed the whole e2e including leg V but died at
`fmt` EXIT:1 (three diffs, applied verbatim, kept as
`sdk-fmt-green1.log`). Green: **55 passed** (53 + component test + tier
test), final run below.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full override=--backend (route said github)`.
Test branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`4393a132b5d8a309bd23687636d5a7fc6551c01d`; final run
**49705408853** `conclusion=success`, released launcher 0.2.110 direct.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` ×3 — **55 passed** (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build | `EXIT:0` — `launcher-build.log` |
| e2e default (A–V + F same run) | `PASS: …` + `EXIT:0` — `e2e-hosted-49705408853.log` |
| SELFTEST inverted | `FAIL: SELFTEST: the placed conduit's tier line is 'Conduit: tier enderio:enhanced_item 64 per 20 ticks', so the check is alive` + `EXIT:1` |
| package ×2 (local bare build, same bytes hosted built) | **byte-identical**, **85,595 B**, version inside `0.2.11` (`sdk-build.log`, `sdk-build-second.log`) |
| check / fits | exit 0 / `7ec3f5b made for` — `sdk-check.log`, `sdk-fits-local.log` |
| package sha256 | `43658bc8d98e71ae48ccf3223dce14968ad6293d381472f40d16a5889292197a` (deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49705408853)

```
composite: inventory -> {"enderio:conduit_binder_composite": 8, gravel/clay/sand: 0}
  smelting: composite -> [{"item":"enderio:conduit_binder","count":2}]
  blasting: composite -> [{"item":"enderio:conduit_binder","count":2}]
PASS: basic crafted enderio:conduit x8, ingredients consumed
PASS: vibrant crafted enderio:conduit x8, ingredients consumed
PASS: enhanced crafted enderio:conduit x8, ingredients consumed
  Conduit: tier enderio:enhanced_item 64 per 20 ticks
  enhanced first cycle jump: 64 (target was 0, source now 64 of 128)
PASS: … EXIT:0
```

Every carried shaped recipe was crafted in a crafting table asserting
output id/count and consumed ingredients; both binder cooking recipes
ran in furnace/blast-furnace asserting output and consumption. The
crafted enhanced stack (hotbar-parked by the helper) placed via
`ctl place` saved `enderio:enhanced_item` on the BE — read back by
`/enderio info` verbatim — and jumped exactly 64, against leg E's
basic 32. The 0.2.10 legs (control, A–U, F) re-ran green in the same
run. **Screenshots:** the run exported `e2e-shots` (final
`625eae7e078259c22533b3d2e193df38c79808551660780bcab2e2f15be5f63d`, plus
two intermediate attempts recorded in `shots-sha256.txt`); read-opened
all — `Ender IO Conduit` title, gray insert / lime extract rows agreeing
with parsed slots — PNGs deleted locally per protocol.

### Upstream defects fixed

None in upstream content. One port deviation recorded (not a defect):
the alloy stand-in tags above — a player crafting an energetic conduit
today spends gold+emerald where upstream spends energetic+pulsating
alloy ingots, until the alloy system (gap 7) lands and the tags are
repointed at the real ingots; the recipe shapes, results and component
values are upstream-exact.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| conduit block/item, connections, toggles, redstone, tier rates (command-set), loot, filters, channels, priority, self-feed, screen booleans | **tested** | e2e control + A–U + F at this pin |
| **tier component → placed BE** (this slice) | **tested** | V: crafted enhanced stack placed, info tier line exact, first jump exactly 64 vs basic 32; unit `tier_from_component` absent/present/unknown |
| **binder chain + 3 tier recipes** | **tested** | V: composite shaped x8, smelt+blast binder x2, basic/enhanced/vibrant shaped x8 — output id/count + ingredients consumed each |
| alloy tag members | **stand-in deviation** | vanilla iron/emerald/gold/diamond in `c:ingots/*_alloy`; gap 7 repoints |
| upgrade recipes (component ingredient) | **not ported** | custom ingredient type unverified at pin |
| bundle, facades, wrench/probe, waterlogging; energy/fluid/redstone conduits; machines, mobs/armour/items, alloy system | **not ported** | gaps 3–7 remainder, unchanged |

### Changelog (0.2.11)

> **0.2.11 — tier items: the conduit component and the tier recipes.**
> A conduit item's tier now rides its stack as upstream's
> `enderio:conduit` component (`enderio:item` / `enhanced_item` /
> `ender_item`), registered before content loads; placing a conduit
> saves its stack's tier into its block entity (absent component =
> basic). Carried in 26.3 shape: the binder composite shaped recipe,
> binder smelting and blasting, and the basic/energetic/vibrant shaped
> recipes with result components — each proven crafted in game with
> ingredients consumed (leg V), the crafted enhanced stack placing to
> a BE that reads `tier enderio:enhanced_item 64 per 20 ticks` and
> jumps exactly 64. Deviation recorded: the `c:ingots/*_alloy` tags
> carry vanilla stand-in members until the alloy system lands.
> Package: **85,595 B**, sha256
> `43658bc8d98e71ae48ccf3223dce14968ad6293d381472f40d16a5889292197a`;
> `check` exit 0, `fits 7ec3f5b` made for.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Conduit probe (0.2.12, 2026-12-16)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 3's
probe: the hand item that reads a conduit back, until now only the
operator `/enderio info` at coordinates could. Package **0.2.12** (was
0.2.11). Merge state measured at gate: no open PR, `main` head 0.2.11
(#2466 merged), so **0.2.12 is unused**. Gate log with every verdict:
`evidence/enderio/probe-0.2.12/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at the installed version's tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`),
`content/conduits/probe/ConduitProbeItem.java`: `onItemUseFirst` on a
conduit switches on the probe's saved state. `PROBE` (the default)
prints *"This feature isn't implemented yet."* in red; `COPY_PASTE`
copies (secondary use) or pastes the clicked face's `ConnectionConfig`
and dumps each field to chat on copy. A client scroll listener and a
`ServerboundSyncProbeStatePacket` switch the state. The jar's lang file
maps `tooltip.enderio.conduit.probe.copy_paste` to "Probe" and
`tooltip.enderio.conduit.probe.probe` to "Copy/Paste" (the keys are
swapped). The probe's recipe uses upstream's custom `enderio:conduit`
ingredient type.

### The change

- `src/support.rs`: `probe_lines(config, connected)` is the one readout -
  the eight lines `/enderio info` prints, in order - and `show_info`
  prints it for a conduit at a position, saying whether one was there.
  `/enderio info` now uses it (same text as before), and the new
  `ConduitProbe` `ItemPart`'s `on_item_use_first` (upstream
  `IItemExtension.onItemUseFirst`, dispatched before the block) resolves
  the clicked position's level, prints the same eight lines and consumes
  the click with `SuccessServer`; on any other block it returns `None`
  so the click passes through.
- `main_hand_holds_probe` guard in `open_conduit_screen`: the probe's
  answer is server-only and the client still predicts the empty
  off-hand click, which opened the conduit screen under the readback
  (measured, run 3541a75f). With the probe held the screen stays closed;
  leg T keeps proving it opens with an empty hand.
- `src/lib.rs`: the probe item part registered on `enderio:conduit_probe`.
- Content: the `enderio:conduit_probe` item (stick template, stack 1),
  its item definition/model, the jar's probe texture (Unlicense), lang,
  creative tab.

### Red → green (TDD, hosted)

Baseline quoted from the 0.2.11 section: **55 passed** at `7ec3f5b`.
RED first, hosted (CircleCI run **f3496759**,
`ROUTE_DECISION backend=circle kind=full`, `unit.log` EXIT:101):
**55 passed; 1 failed** - `the_probe_reads_back_the_same_eight_lines_as_info`
(stub readout: `left: ["", "", ...]` against the eight lines)
(`evidence/enderio/probe-0.2.12/sdk-test-red.log`). Every failed green
attempt is kept: **4a1c2af6** failed the same unit test on my wrong
expected literal (the default extract mask includes west) and the e2e
capture; **6a9ef4fa** failed the e2e readout capture (`ctl messages` is
newest-first, so the marker bound nothing); **3541a75f** failed the e2e
screen assertion (the off-hand prediction opened the screen under the
probe) and showed `tier` refuses `enderio:enhanced_item` (the short name
is the argument); **cfcf5ca1** failed to compile (`inventory_slot` is
not a `PlayerRef` method; `inventory_slots` is). Final green below.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=circle kind=full` (spend-Circle-first, remaining
16475 > 25 % of 30000; the full line is in the run's
`route-decision.txt`). Test branch `test/github-actions-enderio` on
`AdLf0208/ender_io` @ `2a25ae6aaa7da912d885288397b98b40c6e9eebd`
carried the exact slice bytes; final CircleCI run **ebde0a51**
`conclusion=success`, released launcher 0.2.110 direct.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` ×3 - **56 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build | `EXIT:0` - `native-build.log` |
| e2e default (A-W + F same run) | `PASS: …` + `EXIT:0` - `e2e-hosted-ebde0a51.log` |
| SELFTEST inverted | `FAIL: SELFTEST: the probe's tier line is 'Conduit: tier enderio:enhanced_item 64 per 20 ticks', so the check is alive` + `EXIT:1` - `e2e-hosted-selftest-ebde0a51.log` |
| package ×2 (bare `cargo horizon-mod build`) | **byte-identical**, **87,963 B**, 44 files, version inside `0.2.12` (`sdk-build.log`, `sdk-build-second.log`) |
| check / fits | exit 0 / `7ec3f5b  made for` (local signed channel, `--build 7ec3f5b46c…`) - `sdk-check.log`, `sdk-fits-local.log` |
| package sha256 | `6f78d52eb1ae40dfa501b04cc0a8a908c4f95c7ca7dde215780d1361f52e5d70` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run ebde0a51)

```
  info command:
    Conduit: links west,east
Conduit: config extract down,up,north,south,west,east; insert east; round robin off
Conduit: redstone west=always_active
Conduit: tier enderio:enhanced_item 64 per 20 ticks
Conduit: filters west=extract=allow:minecraft:stone
Conduit: channels west=extract:red
Conduit: priorities west=7
Conduit: self-feed on west
  probe click:
    Conduit: links west,east
Conduit: config extract down,up,north,south,west,east; insert east; round robin off
Conduit: redstone west=always_active
Conduit: tier enderio:enhanced_item 64 per 20 ticks
Conduit: filters west=extract=allow:minecraft:stone
Conduit: channels west=extract:red
Conduit: priorities west=7
Conduit: self-feed on west
  fresh conduit info:  Conduit: links none ... Conduit: tier enderio:item 32 per 20 ticks
  fresh conduit probe: Conduit: links none ... Conduit: tier enderio:item 32 per 20 ticks
  stone block: no conduit readback
```

The probe's chat is asserted equal to `/enderio info`'s eight lines on a
configured conduit (tier line included), equal again on a fresh
conduit's defaults, absent on a stone block, and the conduit screen does
not open under it. The 0.2.11 legs (control, A-V, F) re-ran green in the
same run. **Screenshots:** this run exported one `e2e-shots` frame
(`screen-t.png`, sha256 `80b82384…93c0a9`); read-opened: a 1280x720
Minecraft container-GUI frame of the conduit screen, not a blank or
missing screen, no contradiction with leg T's parsed slot assertions
(the title text was read at full detail in 0.2.10's evidence; it is not
legible at this frame's scale, so only the screen shape is claimed).
Verdict in `probe-0.2.12/shots-sha256.txt`; PNG deleted locally per
protocol. Leg W itself asserts parsed chat text only, no visual claim.

### Upstream defects fixed

None carried. One deviation recorded (not a defect fix): upstream's
`PROBE` mode is a stub and its state switch is client input; the port
implements the readback (the mode's named purpose) and does not port
`COPY_PASTE`.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **conduit probe readback** (this slice) | **tested** | W: configured conduit == `/enderio info` (8 lines), fresh conduit == info, stone block no lines, no screen under the probe; unit `probe_lines` exact eight lines |
| probe copy/paste state | **not ported** | needs the probe-state component and the scroll/packet input; upstream's probe mode is a stub at v8.2.12-beta |
| probe recipe | **not ported** | the jar's recipe names a custom `enderio:conduit` ingredient type (the same gap as the upgrade recipes) |
| bundle, facades, Yeta Wrench, waterlogging; energy/fluid/redstone conduits; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Changelog (0.2.12)

> **0.2.12 - the conduit probe.** A carried `Conduit Probe` item (jar
> texture, stack 1) reads a conduit back in chat on right-click: the
> same eight lines `/enderio info` prints (links, config, redstone,
> tier, filters, channels, priorities, self-feed), through the
> item's own `onItemUseFirst` so the click never reaches the conduit's
> screen - and the empty off-hand prediction no longer opens that
> screen while the probe is held. Proven in game: the probe's lines
> equal `/enderio info`'s on a configured conduit, equal again on a
> fresh conduit's defaults, and absent on a stone block. Recorded
> deviation: upstream v8.2.12-beta's probe mode is a stub and its
> copy/paste state is not ported. Package: **87,963 B**, sha256
> `6f78d52eb1ae40dfa501b04cc0a8a908c4f95c7ca7dde215780d1361f52e5d70`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Redstone conduit (0.2.13, 2026-12-16)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 4's first family: the **redstone
conduit**, the conduit type that carries redstone power between its
connected sides, per dye channel. Package **0.2.13** (was 0.2.12).
Merge state measured at gate: `main` head 0.2.11, PR **#2626**
(`Update enderio 0.2.12`) **open**, so **0.2.13 is unused** on main and in
the open PR. No PR action in this slice. Gate log:
`evidence/enderio/redstone-0.2.13/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Signal reads at `7ec3f5b` | expressible | `LevelRef::{signal,direct_signal,direct_signal_to,best_neighbor_signal,has_neighbor_signal}` (`world/types.rs:1772-1793`); `update_neighbors` (`generated/mod_api_generated_host.rs`) |
| Signal providing | expressible | `block_signal` (`BlockSignalEvent {dimension,pos,state,face,direct,signal}`), `is_signal_source` (`IsSignalSourceEvent`), `should_redstone_wire_connect_to` (`ShouldRedstoneWireConnectToEvent`) - BlockPart hooks in `generated/mod_api_generated.rs:9565,9570,10479` |
| Second block on the same block entity type | expressible | `BlockEntityTypeBuilder::blocks(&[&str])` takes a list (`block_entity_type.rs:133-140`) |
| Connection query (`canRedstoneConnectTo` / the REDSTONE_CONNECTABLE tag) | **absent** | no SDK symbol; the connection rule is every non-air neighbour (recorded deviation) |
| Strong output (`isStrongOutputSignal`) | **not ported** | needs a new per-side saved field and a command option; weak output lights lamps and wire (coverage row) |

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cace…`, clone in
`ports/_shared/upstream/enderio`, deleted after the findings):

| Fact | Citation |
|---|---|
| Per-side config: `isInsert`, `insertChannel` (GREEN), `isExtract`, `extractChannel` (**RED**), `isStrongOutputSignal`; `DEFAULT = (false, GREEN, true, RED, false)` | `RedstoneConduitConnectionConfig.java:14-18` |
| A network carries one signal per channel: each extract side's `level.getSignal(connectedPos, connectionSide)` raises its channel to the maximum | `RedstoneConduitTicker.java:29-55`; `RedstoneConduitNetworkContext.java:46-77` |
| An insert side answers its `insertChannel`'s signal as weak power; the direct query only when `isStrongOutputSignal` | `ConduitBundleBlock.java:525-586` (`getNetworkSignal`) |
| Neighbours are woken when any channel changed, and the strong ones at the target too | `RedstoneConduitTicker.java:57-67` |
| Connections reach blocks in `EIOTags.Blocks.REDSTONE_CONNECTABLE` or that `canRedstoneConnectTo` | `RedstoneConduit.java:63-69` |

### The change

- `src/runtime.rs`: `Neighbour::Block` (a plain non-air neighbour);
  `ConduitKind { Item, Redstone }` with `connects` (items reach conduits and
  containers; redstone every non-air neighbour) and `default_extract_channel`
  (green for items, upstream's red for redstone); `connection_bits_for`;
  `CHANNEL_COUNT`, `RedstonePort`, `redstone_channels` (per-channel maximum)
  and `redstone_outputs` (insert sides only, on their insert channel, the
  strong array only where the flag is - never, not ported).
- `src/support.rs`: the second block `enderio:redstone_conduit` on the same
  `enderio:conduit` block entity type; `neighbour` reports a plain non-air
  block as `Neighbour::Block` (items ignore it, redstone connects);
  `redstone_network_tick` reads every extract side's neighbour signal into its
  channel, publishes each conduit's per-face weak/strong output and wakes
  neighbours when it changed (`update_neighbors`); a tick-published mirror
  (`SIGNALS`, keyed by dimension id + position) backs the `block_signal`
  Part because the pin hook must not read the world - the `actuallyadditions`
  redstoneface pattern; `RedstoneSignalPart` also answers `is_signal_source`
  and `should_redstone_wire_connect_to` for this block. Commands, probe and
  screen resolve either conduit block at a position.
- `src/support.rs` defaults: a redstone conduit whose saved compound has no
  `extractChannel` reads upstream's red extract default
  (`read_config_for`).
- Content: `enderio:redstone_conduit` (the same conduit declaration shape,
  multipart on the carried upstream redstone texture, item model and
  definition, lang, self-drop loot, creative tab).

### The direction rule (measured, after two red runs)

The first full run **49866924069** was red at the first lit assertion
(`FAIL: the lamp stayed unlit although the conduit's insert channel matched:
minecraft:redstone_lamp[lit=false]`) with the ladder green (62 passed).
Root cause read from the pin source, not guessed:
`native_level_signals.rs:19-29` - *"The output side passed to Parts is
opposite SignalGetter's input direction"*, `adjust_signal` fires the Part
with `direction.opposite()` - so `block_signal`'s `event.face` is the
conduit's own side; the `actuallyadditions` `face ^ 1` flip applies only to
its query-direction-indexed array, not to a side-indexed one. And
`has_neighbor_signal` calls `signal(rel(pos, direction), direction)`, so in
`signal(pos, direction)` the direction points from the receiver to `pos`:
the extract read passes the face direction itself, not the opposite.
Cross-checked against the pin's `diode_input_signal`
(`self.signal(rel(pos, facing), facing)`). A second red run **49869608649**
then failed only at the wire leg, whose side was north of the conduit while
the harness configured south (harness bug, fixed; the lamp leg had passed).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.12 section: **56 passed** at `7ec3f5b`.
RED first, hosted (run **49855955769**, `unit.log` EXIT:101): **56 passed;
6 failed** - `a_redstone_conduit_connects_to_any_block_but_an_item_conduit_does_not`,
`a_redstone_network_carries_the_strongest_input_per_channel`,
`only_insert_sides_output_and_on_their_insert_channel`,
`the_block_signal_face_flips_the_vanilla_pair`,
`the_strong_flag_answers_the_direct_signal_only`,
`the_redstone_conduit_defaults_to_red_extract_and_green_insert`, all
`not yet implemented` on their stubs (`sdk-test-red.log`). One own-test
correction in the green step: the expected connection literal was `0b01_1011`
(27) while the array gives `0b01_0111` (23) - fixed the test, not the code.
(The `the_block_signal_face_flips_the_vanilla_pair` test was then removed with
`signal_index`: the measured rule above says no flip.)

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full` (GH core 90%, Circle ledger then
below its 25 % threshold; a stale ledger was later updated to the owner's
400,000-credit plan by another session). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`1cc447a77b5cd641f4a1f743abc24cf276a0432b` carried the exact slice bytes;
final run **49874588899** `conclusion=success`, released launcher 0.2.110
direct.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **61 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build | `EXIT:0` - `launcher-build.log` |
| e2e default (A-X + F same run) | `PASS: ...` + `EXIT:0` - `e2e-hosted-49874588899.log` |
| SELFTEST inverted | `FAIL: SELFTEST: the redstone lamp is lit (minecraft:redstone_lamp[lit=true]), so the check is alive` + `EXIT:1` - `e2e-hosted-selftest-49874588899.log` |
| package x2 (local bare build, same bytes hosted built) | **byte-identical**, **98,187 B**, version inside `0.2.13`, no `Cargo.lock` packed |
| check / fits | exit 0 / `7ec3f5b  made for` |
| package sha256 | `efefb50695296542464db7d2dd44f45482dc477c469a8492d934189763369906` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49874588899)

```
== X: the redstone conduit carries power from an extract side to an insert side ==
  no conduit (air) between source and lamp: lamp minecraft:redstone_lamp[lit=false]
  fresh conduit (insert off): lamp minecraft:redstone_lamp[lit=false]
  insert on, red extract / green insert: lamp minecraft:redstone_lamp[lit=false]
  after the insert channel is red: lamp minecraft:redstone_lamp[lit=true]
  <info channel line names west=extract:red>
  wire beside the output side: minecraft:redstone_wire[east=none,north=side,power=15,south=side,west=none]
  source removed: lamp minecraft:redstone_lamp[lit=false], wire minecraft:redstone_wire[east=none,north=side,power=0,south=side,west=none]
PASS: ... EXIT:0
```

The four lamp readings are parsed `ctl block` states: the same rig with air
instead of the conduit stays dark, the fresh conduit inserts nowhere, insert
on still carries nothing while the insert channel (green) differs from the
extract default (red, upstream's), the matching red channel lights the lamp,
the wire beside an output-only side reads exactly `power=15`, and removing
the source drains both. Each would fail if the signal pass, the channel
default or the face indexing were dropped. `SELFTEST=1` inverts the lit
assertion after every earlier leg. The 0.2.12 legs (control, A-W, F) re-ran
green in the same run.

Visual: screenshots read-open 1 frame(s), sha256 eed28afdb70b1acb1dd09024aba7f1afc5c3b8b36564acd68f44d79269816f86, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **redstone conduit block/item, per-channel signal pass, insert-side output** (this slice) | **tested** | X: air control unlit; insert off unlit; channel mismatch unlit; matching channel lit; wire power 15; source removed drains both; unit channel-max/output/strong/face tests |
| redstone conduit default extract channel (red, upstream) | **tested** | X: mismatch phase is the default red extract vs green insert; info line `west=extract:red` |
| strong output (`isStrongOutputSignal`) | **not ported** | needs a per-side saved field + command option; weak output proved |
| connection query (`canRedstoneConnectTo` / REDSTONE_CONNECTABLE tag) | **deviation** | every non-air neighbour connects (no pin query) |
| extract/insert filter items for the redstone conduit, redstone-conduit screen widgets | **not ported** | gaps 2-3 remainder; commands stand in |
| energy / fluid conduits, bundle, facades, wrench, waterlogging; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Changelog (0.2.13)

> **0.2.13 - the redstone conduit.** A second conduit block,
> `enderio:redstone_conduit`, on the same conduit block entity: it carries
> redstone power between its connected sides per dye channel. Each extract
> side reads its neighbour's signal into its channel (upstream's per-channel
> maximum); each insert side outputs its insert channel's signal as weak
> power and answers redstone queries as a signal source, so lamps light and
> wire connects and powers beside it. A fresh conduit extracts on upstream's
> red channel and inserts on green; the same `/enderio` commands, probe and
> screen address it. Proven in game: a redstone block - conduit - lamp rig
> lights only once the insert channel matches, a wire beside an output side
> reads power 15, and removing the source drains both. Recorded deviations:
> every non-air neighbour connects (no `canRedstoneConnectTo` query at the
> pin) and strong output is not ported. Package: **98,187 B**, 20 entries,
> sha256 `efefb50695296542464db7d2dd44f45482dc477c469a8492d934189763369906`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Energy conduit (0.2.14, 2026-12-16)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 4's second family: the **energy
conduit** - a capability-carrying conduit moving FE between the energy
handlers its connected sides reach - plus the **basic capacitor bank** as its
energy endpoint. Package **0.2.14** (was 0.2.13).

Merge state measured at gate (2026-12-16 21:00Z) and re-checked before
recording (23:40 local): `main` head 0.2.12, PR **#2655**
(`Update enderio 0.2.13`) **open** (`mergedAt` null), so **0.2.14 is unused**
on main and in the open PR. No PR action in this slice. Gate log:
`evidence/enderio/energy-0.2.14/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Licence | rank 0, dispatchable | `licence-gate.py enderio` exit 0 (`Unlicense status=ported`) |
| Registry route | ours on main, Update never Add | `dispatch-gate.py enderio` exit 0 (`OURS on main (status=ported)`) |
| Energy capability hooks at `7ec3f5b` | expressible | `block_entity_energy` (`Capabilities.Energy.BLOCK`), `item_energy_buffer`, `move_energy`, `EnergyHandler`, `ModEnergyBuffer` in the pin's `mod_api` |
| FE source / consumer rigs | expressible | the basic capacitor bank is a `ModEnergyBuffer` block entity (`/enderio energy` reads and writes it); the brief's example `enderio:creative_power` is a machine not ported here (deviation below) |

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cace…`, clone deleted after
the findings):

| Fact | Citation |
|---|---|
| Per-side config: `isInsert` (**true**), `isExtract` (**true**), ALWAYS_ACTIVE, `extractRedstoneChannel` **RED**, priority 0 | `EnergyConduitConnectionConfig.java:14-18` |
| Transfer rate 8000 FE/tick | `data/enderio/enderio/conduit/energy.json` (`transfer_rate: 8000`) |
| A neighbour's push into an extract side is distributed, up to the transfer rate, to the network's insert connections; self-feed skipped (GH-1384) | `EnergyConduitStorage.java` |
| Connections reach blocks with an energy capability | `EnergyConduit.java` (`canConnectToBlock`) |
| Basic capacitor bank capacity 500,000 FE | `EnergyConfig.java` (`basic`), `CapacitorBankBlockEntity.java` |
| Creative power block is an infinite FE source | `CreativePowerBlockEntity.java` |

### The change

- `src/runtime.rs`: `Neighbour::Energy` and `ConduitKind::Energy` (connects to
  conduits and energy handlers, both extract and insert on by default with
  `always_active`, red channels and priority 0 - upstream's
  `EnergyConduitConnectionConfig.DEFAULT`); `ENERGY_TRANSFER_RATE` (8000),
  `BASIC_CAPACITOR_BANK_CAPACITY` (500,000), `energy_move_limit`,
  `EnergyPort` + `energy_ports` (connected sides with their flags) and
  `energy_allocation` (rate, source-capped, split over destination rooms in
  order).
- `src/support.rs`: `enderio:energy_conduit` on the same `enderio:conduit`
  block entity type; `neighbour` reports a side reaching an energy handler as
  `Neighbour::Energy`; `energy_endpoints` (every connected face whose
  neighbour answers `ENERGY`, extraction gated by the redstone control),
  `energy_destinations` (insert sides, highest priority first, self path
  skipped) and `energy_network_tick` (each extract side pulls up to 8000 FE
  from its neighbour and hands it to the insert destinations through
  `move_energy`); `ConduitEnergy`, the `ENERGY` capability of the conduit
  (upstream's `EnergyConduitStorage` proxy: a push into an extract side
  forwards inside the caller's transaction); the basic capacitor bank block
  entity and its `block_energy` buffer; the `/enderio energy <pos> [set <n> |
  push <side> <n>]` command; commands, probe and screen resolve the energy
  conduit too.
- Content: `enderio:energy_conduit` (block declaration, multipart blockstate,
  core/arm/item models on the carried upstream energy texture, item
  definition, lang, self-drop loot, recipe) and `enderio:basic_capacitor_bank`
  (block declaration, block/item models on the carried upstream bank texture,
  lang, self-drop loot), both in the creative tab.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.13 section: **61 passed** at `7ec3f5b`. The
energy tests were written red-first by the session that started this slice,
but that session died in the provider outage and **its hosted red log was
not preserved**, so no red unit run is claimed here. The first preserved
hosted run, **49889866796**, was already green on the ladder (**68 passed**,
`unit.log` EXIT:0) and red only in the e2e: `FAIL: the consumer bank held
'{"ok":true,"ticks":2262}'` - the harness parsed a `ctl` reply instead of the
`Energy at` chat line (a `tools/e2e.sh` defect, fixed at 22:41; a rerun was
dispatched). The final run below is green, and the SELFTEST inversion proves
the headline e2e assertion can fail.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full run=49902467003`
(`ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2
Cloudflare Builds, 3 CircleCI; GH core 92%)`; no other backend tried). Test
branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`0dff7af390d1b04491c170e827b1155222f2b455` carried the exact slice bytes;
run **49902467003** `conclusion=success`, released launcher 0.2.110 direct.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **68 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build | `EXIT:0` - `launcher-build.log` |
| e2e default (control + A-Y + F same run) | `PASS: ...` + `EXIT:0` - `e2e-hosted-49902467003.log` |
| SELFTEST inverted | `FAIL: SELFTEST: the consumer bank holds 8000 FE, so the check is alive` + `EXIT:1` - `e2e-hosted-selftest-49902467003.log` |
| package x2 (`cargo horizon-mod build` twice) | **byte-identical**, **112,045 B**, 68 entries, no `Cargo.lock` packed, version inside `0.2.14` |
| check / fits | exit 0 / `7ec3f5b  made for` |
| package sha256 | `7b23b307b07d5490626fa22ee79abc175aa7e39feb502db7b375cd3736629c11` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49902467003, leg Y)

```
== Y: the energy conduit moves FE from an extract side to an insert side ==
  energy conduit state: enderio:energy_conduit[down=false,east=true,north=false,south=false,up=false,west=true]
  consumer before: 0, after: 8000; source after: 0
  no conduit: consumer 0, source 8000
  push west 4000: consumer 4000
  push west with extract off: consumer 0
```

Every reading is a parsed `/enderio energy` chat line (`Energy at X,Y,Z:
stored/capacity FE`): the consumer bank read 0 before and 8000 after, the
source bank 8000 -> 0, so one move carried exactly the conduit's 8000 FE
per-tick rate; with the conduit replaced by air nothing moved and the source
kept its 8000 (the differential); a neighbour's 4000 FE push into the west
side reached the consumer through the conduit's `ENERGY` proxy, and the same
push delivered 0 once west stopped extracting. Each would fail if the
network move, the capability proxy or the per-side extract gate were
dropped. `SELFTEST=1` inverts the consumer assertion (it held 8000) and the
run exits 1; the 0.2.13 redstone legs and every earlier leg re-ran green in
the same run.

Visual: screenshots read-open 2 frame(s), sha256 0974e605cf80b47938eedef560b63a8a81c3f13de9d8640f8d5d114a5dd3f273, 8fd0fe5170b4e5ef2c3759b7a5f90538990205dac8410203248befee476d22bb, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **energy conduit block/item, FE move extract -> insert, 8000/tick rate cap, handler buffer before/after** (this slice) | **tested** | Y: consumer 0 -> 8000, source 8000 -> 0; unit `the_energy_conduit_rate_is_the_jars_energy_data`, `an_energy_move_fills_destinations_in_order_up_to_the_rate` |
| no-conduit differential | **tested** | Y: with air nothing moved, the source kept 8000 |
| `ENERGY` capability proxy (a neighbour's push forwards to insert sides) | **tested** | Y: push west 4000 -> consumer 4000; push with extract off -> 0 |
| **basic capacitor bank block/item, 500,000 FE buffer, `/enderio energy` set/read** | **tested** | Y: both banks placed and read (`0/500000`, `8000/500000`), `set 8000` written; unit `the_energy_conduit_defaults_and_capacitor_bank_buffer_are_upstreams` |
| energy conduit per-side defaults (insert/extract on, always_active, red channels, priority 0) | **tested** | unit `the_energy_conduit_defaults_insert_and_extract_with_always_active`, `an_energy_config_round_trips_through_its_saved_masks` |
| redstone control gating energy extraction | **unit only** | `can_extract` on the same path the item legs G/H prove in game; not re-exercised in game for this kind (Y runs always_active) |
| creative power source block | **not ported** | machine block; the second capacitor bank is the FE source in Y (deviation from the brief's example, same capability) |
| bundle, facades, wrench, waterlogging, fluid conduit; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Upstream defect check

No upstream defect found in this family: the 8000 FE rate, the both-ways
default and the self-feed skip (GH-1384) are upstream's own rules and are
ported as written. The one deviation is the harness rig (two capacitor banks
instead of a creative power block), not a behaviour change.

### Changelog (0.2.14)

> **0.2.14 - the energy conduit.** A third conduit block,
> `enderio:energy_conduit`, on the same conduit block entity: it moves FE
> between the energy handlers its connected sides reach. An extract side
> pulls up to the conduit's 8,000 FE per tick from its neighbour and hands
> it to the insert sides in priority order (upstream's
> `EnergyConduitStorage`), and the conduit's `ENERGY` capability forwards
> what a neighbour pushes into an extract side inside the caller's
> transaction. The basic capacitor bank joins as the energy endpoint: a
> 500,000 FE buffer on every side, read and written by `/enderio energy`.
> Proven in game: a bank - conduit - bank rig moved its 8,000 FE one way,
> nothing with the conduit removed, a 4,000 FE proxy push arrived, and the
> same push was refused with extraction off. Package: **112,045 B**, 68
> entries, sha256
> `7b23b307b07d5490626fa22ee79abc175aa7e39feb502db7b375cd3736629c11`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

Gap 4's next family: the **fluid conduit** - the conduit type that moves
fluids between the fluid handlers its connected sides reach, the same
capability shape as this slice's energy conduit (the pin ships fluid tanks
and the fluid capability hooks). Why it fits the tier: a capability-carrying
conduit on the same block entity and connection state, a machines-tier
capability job under the same `deep` row. In-game assertion: a tank holding
water beside a fluid conduit feeding a second tank, asserting the receiving
tank's fluid amount before and after with `/enderio fluid` (the energy
command's shape) and 0 with the conduit removed (differential), with an
inverted SELFTEST. After it: facades, the Yeta Wrench and the bundle. The
redstone conduit and the energy conduit are done.

## Fluid conduit (0.2.15, 2026-12-17)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 4's third family: the **fluid conduit** -
the conduit type moving fluids between the fluid handlers its connected sides
reach - plus the **basic fluid tank** as its fluid endpoint. Package **0.2.15**
(was 0.2.14).

Merge state measured at gate (2026-12-17 ~01:15Z with `gh`): registry `main`
head **0.2.12**, PR **#2655** (`Update enderio 0.2.13`) **open**
(`mergedAt` null) - so **0.2.15 is unused** on main and in the open PR (0.2.14 is
this port's own delivered bytes). No PR action in this slice. Gate log:
`evidence/enderio/fluid-0.2.15/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Licence | rank 0, dispatchable | `licence-gate.py enderio` exit 0 (`Unlicense status=ported`) |
| Registry route | ours on main, Update never Add | `dispatch-gate.py enderio` exit 0 (`OURS on main (status=ported)`) |
| Fluid capability at `7ec3f5b` | expressible | `FLUIDS` (`CapabilityKey<dyn ResourceHandler<FluidResource>>`, `fluid_capability.rs:236`), `move_resources<R>` generic (`resource.rs:591`), `host.fluid_key` |
| Mod block tanks | expressible | `Registrar::block_fluids(&block, ModFluidTanks)`, contents in the BE compound under `fluids` (`hooks/notes.rs:1611`) |
| Source / destination rigs | expressible | the basic fluid tank is a declared 16-bucket tank; `/enderio fluid` reads and fills it through the real `FLUIDS` path |
| Fluid conduit capability proxy | **not upstream** | `EIOConduitTypes.FLUID` exposes no fluid capability (`exposeCapability` is on ENERGY only), so this port adds none either - the ticker pulls from extract handlers |

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cace…`, shallow clone
`/tmp/opencode/enderio-upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| Per-side config: `isInsert` **false**, `insertChannel` GREEN, `isExtract` **true**, `extractChannel` GREEN, `NEVER_ACTIVE`, `extractRedstoneChannel` RED, `insertPriority` 0 | `FluidConduitConnectionConfig.java:24-25` |
| `canInsert` is the toggle; `canExtract` is the toggle and the redstone control on the side's signal | same file, the two overrides below the codec |
| Transfer rate 200 mB/tick | `data/enderio/enderio/conduit/fluid.json` (`transfer_rate: 200`) |
| The type ticks every 5 ticks; one tick drains each extract tank up to `200 x 5 = 1000` mB and fills insert paths in order, each capped by the path's min conduit rate | `EIOConduitTypes.java:56-63`; `FluidConduitTicker.java:44-52,69-124`; `FluidConduit.java:82` |
| Connections reach blocks with a fluid handler | `FluidConduit.java:91-94` |
| Basic fluid tank capacity 16 buckets (pressurized 32) | `FluidTankBlockEntity.java:49,62` |
| Upstream gametests: water tank -> conduit -> tank transfer, distance priority, manual insert priority | `FluidConduitTests.java:43-79,86-142` |

### The change

- `src/runtime.rs`: `Neighbour::Fluid` and `ConduitKind::Fluid` with upstream's
  fluid defaults (insert off, extract on, `never_active`, green channels,
  priority 0); `FLUID_TRANSFER_RATE` (200), `FLUID_TICKS_PER_CYCLE` (5),
  `FLUID_TRANSFER_PER_CYCLE` (1000), `FLUID_TANK_CAPACITY` (16,000); `is_cycle`
  (the generic cycle predicate `is_cycle_tick` now delegates to). The capability
  helpers the fluid move shares were renamed to one concept one name:
  `EnergyPort` -> `TransferPort`, `energy_ports` -> `transfer_ports`,
  `energy_allocation` -> `transfer_allocation`, `energy_move_limit` ->
  `move_limit` (behaviour unchanged; the energy tests assert the same values).
- `src/support.rs`: `enderio:fluid_conduit` on the same `enderio:conduit`
  block entity type; `fluid_handler` (the `FLUIDS` capability of a neighbour);
  `Neighbour::Fluid` for a side reaching one; `fluid_endpoints` (extraction
  gated by the redstone control), `fluid_destinations` (insert sides, priority
  first, self path skipped), `fluid_network_tick` (every 5 ticks each extract
  side spends one 1000 mB budget through `move_resources` over the insert
  destinations); `basic_fluid_tank_tanks()` (one 16,000 mB tank, every face,
  fill and drain); `/enderio fluid <pos> [set <amount> | clear]`; commands,
  probe and screen resolve the fluid conduit too.
- `src/lib.rs`: the fluid conduit's block part and the tank's block entity type
  + `block_fluids`.
- Content: `enderio:fluid_conduit` (block declaration, multipart blockstate,
  core/arm/item models on the carried upstream fluid texture, item definition,
  lang, self-drop loot, recipe) and `enderio:fluid_tank` (block declaration,
  block/item models on the carried upstream tank texture, lang, self-drop loot,
  recipe), the `c:glass_blocks`, `c:glass_blocks/clear` and `c:ingots/iron`
  stand-in tags, both in the creative tab. Recorded deviations: the tank is a
  cube with no `facing` (upstream's facing model is a 20 KB fluid-rendering
  body), and the recipes use the same stand-in tags as the tier recipes.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.14 section: **68 passed** at `7ec3f5b`. RED first:
the six fluid runtime tests were written against the missing surface and pushed
(`bf6132a`). The first run **49949241240** failed at `fmt` EXIT:1 before the
unit step (one over-long assert line; kept attempt). Formatted, re-pushed, run
**49952654892** is the red unit log (`sdk-test-red.log`):
**36 errors, `EXIT:101`** - `E0425 cannot find value FLUID_TRANSFER_RATE /
FLUID_TICKS_PER_CYCLE / FLUID_TRANSFER_PER_CYCLE / FLUID_TANK_CAPACITY /
move_limit / is_cycle` and `E0599 no variant named Fluid for Neighbour /
ConduitKind`.

Green attempts, all kept:
- **49960912482**: unit green (76 passed) and the e2e failed at leg T's screen open
  (a flake: the rerun passed T); the rerun then failed at V - the new craft
  cases' `clear @s` wiped the enhanced conduit parked in hotbar slot 0. Fixed by
  running `enhanced` last (`tools/e2e.sh`, comment in place).
- **49963550618**: ladder 76 passed, e2e `PASS` + `EXIT:0`, but the inverted
  SELFTEST leg was rejected by the workflow's marker gate: each of three
  attempts failed as required (`FAIL: SELFTEST: the consumer tank holds 1000 mB,
  so the check is alive` + `EXIT:1`) without the `(selftest, must fail)` marker
  text the gate greps for. The marker was added to the Z and X inversions.
- **49978333222** (final): ladder **76 passed**, e2e `PASS` + `EXIT:0`, inverted
  SELFTEST `FAIL: SELFTEST: the consumer tank holds 1000 mB, so the check is
  alive (selftest, must fail)` + `EXIT:1`.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full` (route rationale: "github primary
(pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core
93%)"; no other backend tried). Test branch `test/github-actions-enderio` on
`AdLf0208/ender_io` carried the exact slice bytes; final run **49978333222**
`conclusion=success`, released launcher 0.2.110 direct.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **76 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build | `EXIT:0` - `launcher-build.log` |
| e2e default (control + A-Z + F same run) | `PASS: ...` + `EXIT:0` - `e2e-hosted-49978333222.log` |
| SELFTEST inverted | `FAIL: SELFTEST: the consumer tank holds 1000 mB, so the check is alive (selftest, must fail)` + `EXIT:1` - `e2e-hosted-selftest-49978333222.log` |
| package x2 (`cargo horizon-mod build` twice) | **byte-identical** (`cmp` clean), **123,091 B**, 88 entries, no `Cargo.lock` packed, version inside `0.2.15` |
| check / fits | exit 0 / `7ec3f5b  made for` (local signed channel) |
| package sha256 | `0832e10faa0583bf0e730e45b2a124bab14693c8d33be267cbf89749dc3a35e5` (both builds; deployed at `ports/enderio/enderio.hmod`) |

### In game at this pin (run 49978333222, leg Z)

```
== Z: the fluid conduit moves fluid from an extract side to an insert side ==
  fluid conduit state: enderio:fluid_conduit[down=false,east=true,north=false,south=false,up=false,west=true]
  consumer before: 0 mB; source read 0 mB
  first cycle jump: 1000 (source now 0)
  consumer after: 2000, source after: 0
  no conduit: consumer 0, source 2000
PASS: ... and the fluid conduit's first cycle moved exactly its 1000 mB budget (200 mB/tick x the type's 5-tick rate) from a 2000 mB source tank into a second tank, delivered the remaining 1000, and moved nothing with the conduit removed, and the fluid conduit and fluid tank recipes each crafted with ingredients consumed
```

Every reading is a parsed `/enderio fluid` chat line (`Fluid at X,Y,Z: n/16000
mB in 1 tank(s)`): the consumer read 0 before, the first observed cycle landed
exactly 1000 mB (the 200 mB/tick rate times the type's 5-tick cycle - the poll
is shorter than a cycle, so the first non-zero reading is one cycle), the
remaining 1000 followed, and with the conduit replaced by air nothing moved and
the source kept its 2000 (the differential). Each would fail if the cycle
budget, the tank capability or the per-side extract/insert pairing were
dropped. `SELFTEST=1` inverts the first-jump assertion after every earlier leg
and the run exits 1. The 0.2.14 legs (control, A-Y, F) re-ran green in the same
run.

Visual: screenshots read-open 3 frame(s), sha256 a99d88d7..., deddee36..., 99e98bae..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **fluid conduit block/item, mB move extract -> insert, 1000 mB per 5-tick cycle, tank readouts before/after** (this slice) | **tested** | Z: consumer 0 -> 2000, source 2000 -> 0, first cycle exactly 1000; unit `the_fluid_conduit_rate_is_the_jars_fluid_data`, `a_fluid_move_fills_destinations_in_order_up_to_the_rate` |
| no-conduit differential | **tested** | Z: with air nothing moved, the source kept 2000 |
| **basic fluid tank block/item, 16,000 mB tank, `/enderio fluid` set/clear/read** | **tested** | Z: both tanks placed and read (`0/16000 mB in 1 tank(s)`), set and clear drives the transfer |
| fluid conduit per-side defaults (insert off, extract on, never_active, green channels, priority 0) | **tested** | unit `the_fluid_conduit_defaults_match_upstreams_fluid_config`, `the_fluid_conduit_defaults_and_tank_declaration_are_upstreams` |
| redstone control gating fluid extraction | **unit only** | `can_extract` on the same path the item legs G/H prove in game; Z runs always_active |
| fluid conduit filters (extract/insert filter items) | **not ported** | needs the filter items (gap 2/3); the item conduit's per-side command lists stand in only for items |
| tank facing model / fluid renderer | **not ported** | the tank is a cube (deviation above); upstream's model is a fluid-rendering body |
| bundle, facades, Yeta Wrench, waterlogging; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Upstream defect check

No upstream defect found in this family: the 200 mB rate, the 5-tick type rate,
the one-way defaults and the priority path ordering are upstream's own rules and
are ported as written. The tank's cube model and the tag stand-ins are recorded
deviations, not defect fixes.

### Changelog (0.2.15)

> **0.2.15 - the fluid conduit.** A fourth conduit block,
> `enderio:fluid_conduit`, on the same conduit block entity: it moves fluids
> between the fluid handlers its connected sides reach. Every five ticks (the
> type's rate) an extract side spends up to 1,000 mB (200 mB/tick) filling the
> insert sides in priority order, and a fresh conduit extracts on every side
> under upstream's `never_active` control until you set it. The basic fluid tank
> joins as the fluid endpoint: one 16,000 mB tank on every side, read and
> filled by `/enderio fluid <pos> [set <n> | clear]`. Proven in game: a tank -
> conduit - tank rig moved exactly its first cycle's 1,000 mB budget from a
> 2,000 mB source, delivered the rest, and moved nothing with the conduit
> removed; both new recipes crafted with ingredients consumed. Package:
> **123,091 B**, 88 entries, sha256
> `0832e10faa0583bf0e730e45b2a124bab14693c8d33be267cbf89749dc3a35e5`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

Gap 3's next family: **facades** - the block-shaped cover that hides a conduit
behind another block's appearance. The exact gap line: "3. the bundle (several
types in one block), facades, the Yeta Wrench, waterlogging (the Conduit Probe
is ported since 0.2.12)". Why it fits the tier: a facade is a per-face cover on
the existing conduit block entity - a saved face value plus a block-state/model
selection, content and block-state work with no new capability, so it is the
cheapest next family in the same `deep` row. In-game assertion: place a conduit,
apply a facade item to one face, and assert `ctl block` shows the facade's own
block state on that face while the conduit still links and moves (the `ctl
container` counts before/after), then break it and assert `ctl break` returns
the facade item - with a no-facade control that shows the bare conduit. After
it: the Yeta Wrench and the bundle.

## Facades (0.2.16, 2026-12-17)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 3's next family: **facades** - the
block-shaped cover that hides a conduit behind another block's appearance.
This slice is the per-face cover on the existing conduit block entity: a
carried `Conduit Facade` item covers one face, the saved item lives in the
block entity, the block's `facade_<face>` property selects the plate model,
and the block's loot returns the facade. Package **0.2.16** (was 0.2.15).
Gate log with every verdict: `../_shared/evidence/enderio/facades-0.2.16/gate.log`.

Merge state measured at gate (2026-12-17): `main` entry head **0.2.12**, PR
**#2655** (`Update enderio 0.2.15`, branch `submit/enderio-0.2.13`) **open**
(`mergedAt` null) - so **0.2.16 is unused** on main and in the open PR. No PR
action in this slice.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone in
`/tmp/opencode/enderio-upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| The facade is an item (`ConduitFacadeItem`, a BlockItem of the bundle block) valid only with a paint component; four types (basic/hardened/transparent/transparent_hardened) ride `enderio:facade_type`, the paint rides `enderio:block_paint` | `ConduitFacadeItem.java`; `FacadeType.java`; `ComponentBackedConduitFacadeProvider.java`; `EIODataComponents.java` |
| It is applied by right-clicking a conduit (`addFacade`): refused while one exists, shrunk unless creative, the stack saved in the block entity (`FACADE_PROVIDER_KEY`) | `ConduitBundleBlock.java` (`addFacade`, `setPlacedBy`) |
| **One facade per bundle**, not per face; it covers the whole block | `ConduitBundleBlockEntity.java:104,1094-1140,1410-1491` |
| On break with facades visible (the held item not in the `hide_facades` tag = yeta wrench + conduit) the facade item drops and the conduit stays; otherwise the conduit drops | `ConduitBundleBlock.java` (`onDestroyedByPlayer`); `FacadeUtil.java`; the jar's `hide_facades` tag |
| Its appearance is a client renderer: the painted block's whole model is drawn over the bundle | `ConduitFacadeRendering.java` |
| The paint comes from the painting machine (`enderio:painting` recipes) | the jar's `data/enderio/recipe/painting/*.json` |

### The change

- `src/runtime.rs`: `FACADE_ITEM` (the carried basic facade),
  `facade_property(face)` (`facade_down`..`facade_east`, the model selector),
  `face_towards(normal)` (a click's hit normal to a face), and
  `ConduitConfig::facade(face)`/`with_facade(face, Option<String>)` saved
  through `Saved.facades` (an empty saved id reads as no facade).
- `src/support.rs`: the facade keys `facade0`..`facade5` in the block entity
  compound (absent/empty = bare, so a pre-facade world is unchanged);
  `ConduitClick::use_item_on` applies a held facade to the clicked face first
  (`apply_facade`: saves the item id, writes the `facade_<face>` property,
  consumes one item outside creative, passes the click on when the face is
  covered or the hand holds no facade); `show_facades` reconciles the six
  properties from the saved data every level tick, so a restored world heals;
  `main_hand_holds` (generalized from the probe's guard) keeps the predicted
  empty off-hand click from opening the conduit screen under the facade.
- Content: the `enderio:conduit_facade` item (carried texture, item model and
  definition, lang, creative tab) and the `conduit_facade` shaped recipe (the
  binder ring); six `facade_<face>` boolean properties on all four conduit
  blocks; a plate multipart entry per face (the carried facade texture,
  rotated as the arms are) and the arm hidden on a facaded face; one facade
  loot pool per face on each conduit's loot table.
- `tools/craft_tier.py` + `tools/e2e.sh`: a `facade` craft case (leg V), leg
  AA (below), and the `open_screen` bounded retry (the screen-open flake,
  already recorded at 0.2.15, cost two runs here; each miss is now quoted).

### Recorded deviations

- **Per face, not per bundle.** Upstream keeps one facade provider for the
  whole bundle and renders the painted block over all of it; this port saves
  one facade per face because the block state (not a renderer) selects the
  cover. On the single-conduit rigs of this port the two coincide for one
  face; a bundle with several facades is a superset upstream does not have.
- **The plate, not the painted block.** Upstream draws the painted block's
  model through a client renderer (`ConduitFacadeRendering`); this port draws
  a static plate with the facade texture. The painted appearance needs
  `block_entity_submit` (present at the pin) and the painting machine
  (gap 5, `enderio:painting`), so it is later work: the paint value is not
  carried and the facade item is not painted.
- **No staged break.** Upstream's break drops the facade and keeps the
  conduit (then a second break drops it); this port's loot table drops both in
  one break. A facaded conduit also returns its facade from an explosion,
  where upstream destroys it (the facade pools carry no `survives_explosion`).
- **Hardened/transparent facades, the hide_facades wrench behaviour, and the
  painting recipes** are not ported (the Yeta Wrench is the next family; the
  other three facade items need the painting machine).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.15 section: **76 passed** at `7ec3f5b`. RED
first, hosted (run **49993824226**, `unit.log` EXIT:101): **77 passed; 4
failed** - `a_facade_round_trips_through_the_saved_config`,
`a_facade_does_not_change_a_sides_transfer_settings`,
`the_facade_state_property_names_follow_the_face_names` (`not yet
implemented: the per-face facade write` / `the facade state property name`)
and support `the_facades_round_trip_through_the_saved_compound`
(`../_shared/evidence/enderio/facades-0.2.16/sdk-test-red.log`). The first
red push (run 49985647674) did not compile (`[None; FACE_COUNT]` needs
`Copy`); fixed to `std::array::from_fn` in the red tree.

Green attempts, all kept in their run dirs: run **49996775038** did not
compile (`E0599` `JavaString::is_empty`, `E0308` `usize` vs `u32` slot);
run **50003029732** died in leg AA (the chest beside the conduit took the
click's ray); run **50012796191** died at leg U's screen open (the known
screen flake, before AA); run **50023752918** reached AA and failed on a
harness double count (`.. | objects` counts each stack twice; the reply's
`counts` map is now read); run **50025766728** passed AA's cover, transfer
and state but the conduit screen had opened from the predicted off-hand
click, so the break was refused; run **50035565378** passed everything but
the facade craft (the jar's 1.21.1 recipe shape `{"item": ...}` does not
load at 26.3 - the string ingredient form does). Final run below.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404`
(GitHub Actions on a Sengi managed runner: the dispatch-time queue saw the
GitHub-hosted concurrency cap reached, and Sengi is the queue's third pipeline
after Cloudflare, which is platform-ineligible for slice kinds; no other
backend tried). Test branch `test/github-actions-enderio` on
`AdLf0208/ender_io` carried the exact slice bytes; final acceptance run
**50057677942** `conclusion=success` (an earlier full run, 50039848264, was
the same code bytes green on GitHub-hosted runners: ladder 81 passed, e2e
PASS + `EXIT:0`, SELFTEST `EXIT:1`).

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **81 passed**, 0 failed (`sdk-fmt.log`, `sdk-test-green.log`, `sdk-clippy.log`) |
| native-build | `EXIT:0` - `launcher-build.log` |
| e2e default (control + A-AA + Y/Z/X/V/F same run) | `PASS: ...` + `EXIT:0` - `e2e-hosted-50039848264.log` |
| SELFTEST inverted | `FAIL: SELFTEST: the east face shows its facade (facade_east=true), so the check is alive (selftest, must fail)` + `EXIT:1` - `e2e-hosted-selftest-50039848264.log` |
| package x2 (hosted workflow: `cargo horizon-mod build` twice, `cmp`, check, fits; artifact `hmod-package-50057677942` deployed by `gh-slice.sh mirror`) | **byte-identical** (`BUILD_CMP=identical`), **128,945 B**, version inside `0.2.16`, no `Cargo.lock` packed - `package-manifest.txt`, `package-deployed.txt` |
| check / fits | `CHECK_EXIT=0` / `7ec3f5b  made for` - `sdk-check.log`, `sdk-fits-local.log` |
| package sha256 | `875d5462d048a31c55d5d7f08c013a7958833179391d6252cea09171ff1a559b` (both builds and the deployed file; identical to the earlier local build too) - `package-manifest.txt` |

### In game at this pin (run 50039848264, leg AA)

```
== AA: a facade covers one conduit face; the conduit still moves; breaking returns it ==
  no facade: enderio:conduit[down=false,east=false,facade_down=false,facade_east=false,facade_north=false,facade_south=false,facade_up=false,facade_west=false,north=false,south=false,up=false,west=false]
  facade click reply: {"block":{... "state":"enderio:conduit[...facade_east=true...]"},"block_before":"...facade_east=false...","changed":true,"inventory_change":{"enderio:conduit_facade":-1},"ok":true,"screen":"playing"}
  facade items 2 -> 1; state: enderio:conduit[down=false,east=false,facade_down=false,facade_east=true,facade_north=false,facade_south=false,facade_up=false,facade_west=false,north=false,south=false,up=false,west=false]
  screen after the facade click: {"buttons":[],"screen":"playing"}
  first move under the facade: target 5 stone, source 0
  second move under the facade: target 10 stone, source 0
  break reply: {"block":"minecraft:air","drops":{"enderio:conduit":1,"enderio:conduit_facade":1},"items_left_on_ground":0}
  bare break reply: {"block":"minecraft:air","drops":{"enderio:conduit":1}}
PASS: ... EXIT:0        (../_shared/evidence/enderio/facades-0.2.16/e2e-hosted-50039848264.log)
```

The state line is the parsed `ctl block` state: exactly `facade_east=true`,
the other five false, written by the click (whose reply shows the state
before and after and the one consumed item), and the screen stays `playing`.
The two 5-stone moves are parsed `ctl container` counts, so the conduit still
transfers under the cover. The break reply is the parsed loot: both the
conduit and the facade return; the bare conduit's break returns no facade
(the no-facade control). `SELFTEST=1` inverts the facade-state assertion
after every earlier leg and exits 1 naming it.

Visual: screenshots read-open 5 frame(s), sha256 fd4213ea..., e3ed58d5..., 8535cced..., d4906b86..., 81d9d989..., verdict recorded, PNGs deleted
CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **facade applied to one face, saved, selected in the block state, one item consumed** (this slice) | **tested** | AA: `interact 20 100 -6 east` with the facade held; `ctl block` shows `facade_east=true` and the other five false; item count 2 -> 1; screen stays playing |
| **the conduit keeps moving under the cover** | **tested** | AA: 5 stone then another 5 while the facade is on (target 10) |
| **breaking a facaded conduit returns the facade item and the conduit** | **tested** | AA: survival `ctl break` reply `drops` has `enderio:conduit_facade` 1 and `enderio:conduit` 1 |
| no-facade control | **tested** | AA: fresh conduit `facade_<face>=false` on all six faces; a bare conduit's break drops no facade |
| the facade recipe | **tested** | V: binder ring crafted x1 with ingredients consumed |
| unit rules | **tested** | `a_facade_round_trips_through_the_saved_config`, `a_facade_does_not_change_a_sides_transfer_settings`, `the_facade_state_property_names_follow_the_face_names`, `a_hit_normal_names_the_face_it_points_at`, `the_facades_round_trip_through_the_saved_compound` |
| painted appearance (the block behind the facade) | **not ported** | needs the client facade renderer + the painting machine (deviation above) |
| hardened/transparent facades, painting recipes, wrench removal | **not ported** | items need the painting machine; removal is the Yeta Wrench slice |
| bundle, Yeta Wrench, waterlogging; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Upstream defect check

No upstream defect found in this family: the one-facade rule, the creative
no-shrink and the visible-facade break rule are upstream's own behaviour and
are ported (the per-face storage and the one-break loot are recorded
deviations, not defect fixes).

### Changelog (0.2.16)

> **0.2.16 - facades.** A carried `Conduit Facade` item covers one conduit
> face: right-clicking that face with it held saves the facade in the
> conduit's block entity, sets the block's `facade_<face>` state (which swaps
> the face's arm for a facade plate) and consumes one item outside creative.
> The cover is no capability - the conduit keeps moving items, fluids, FE or
> redstone under it - and breaking the block returns the facade item and the
> conduit. Deviation recorded: upstream keeps one facade per bundle and
> renders the painted block through a client renderer; this port covers per
> face with a static plate, and the painting machine's painted appearance is
> later work. Package: **128,945 B**, sha256
> `875d5462d048a31c55d5d7f08c013a7958833179391d6252cea09171ff1a559b`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

Gap 3's next family: the **Yeta Wrench** - the tool that cycles a conduit
side's configuration and hides facades while held. The exact gap line: "3.
the bundle (several types in one block), facades, the Yeta Wrench,
waterlogging (the Conduit Probe is ported since 0.2.12)". Why it fits the
tier: an item with one `on_item_use_first` (upstream `YetaWrenchItem` cycles a
side config), a carried recipe and a loot condition - content and item-part
work on the existing block entity, no new capability. In-game assertion:
select the wrench, break a facaded conduit and assert `ctl break` returns the
conduit (with the wrench in hand, upstream's `hide_facades` tag shows the
facades as hidden) while the same break without it returns the facade too,
and right-click a conduit face and assert `/enderio info` reads the cycled
per-side configuration. The plate-hiding while held is per-player and needs a
renderer (`block_entity_submit`), so it stays a recorded gap unless the
block-state route can express it. After it: the bundle and waterlogging.

## Yeta Wrench (0.2.17, 2026-12-17)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 3's next family: the **Yeta Wrench** -
the tool that acts on a conduit face's connection and hides facades while
held. This slice carries the wrench item, saves a per-face "cut" mask the
wrench toggles (the drawn state, the network and the four conduit kinds'
ports all obey it), and stops a hidden facade item from dropping when the
block is broken with a `hide_facades` item held. Package **0.2.17** (was
0.2.16). Gate log with every verdict:
`../_shared/evidence/enderio/wrench-0.2.17/gate.log`.

Merge state measured at gate (2026-12-17): `main` entry head **0.2.12**, PR
**#2655** (`Update enderio 0.2.16`, branch `submit/enderio-0.2.13`) **open**
(`mergedAt` null) - so **0.2.17 is unused** on main and in the open PR. No PR
action in this slice.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone in
`/tmp/opencode/enderio-upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| The wrench is an item with one `onItemUseFirst`: it cycles the side config of a block exposing the `SIDE_CONFIG` capability on the clicked face (machines), `stacksTo(1)` | `YetaWrenchItem.java` |
| On a conduit bundle the wrench is a `Wrenchable`: sneak removes the hit conduit; a hit connection is set to `ConnectionStatus.DISABLED` (both bundles); an unconnected face is force-connected; otherwise the click passes | `ConduitBundleBlockEntity.onWrenched`; `WrenchableBlockHandler`; `ConnectionStatus` ("should not automatically reconnect without Yeta Wrench") |
| `DISABLED` is not connected: the face leaves the network and its ports until the wrench forces it back (`tryConnectTo(..., true)`, only where there is something to connect) | `ConduitBundleBlockEntity.tryConnectTo`, `isConnected`, `getConnectionStatus` |
| Facades are hidden while either hand holds a `#enderio:hide_facades` item - the tag holds the Yeta Wrench and the conduit bundle item | `FacadeUtil.areFacadesVisible`; the jar's `hide_facades` tag |
| A break with facades visible drops the facade and keeps the conduit; with them hidden the hit conduit is removed instead | `ConduitBundleBlock.onDestroyedByPlayer` |

### The change

- `src/runtime.rs`: `YETA_WRENCH`, `CONDUIT_ITEM`, `hides_facades(item_id)`,
  `drop_hidden(item_id, hide_facades)`, `WrenchAction` (`Disable`/`Enable`/
  `Pass`), `wrench_action(config, face, connected)`, `visible_connections(bits,
  disabled)`, and `ConduitConfig::{connection_disabled, with_connection_disabled,
  disabled_connections}` saved through `Saved.disabled` (a bit mask, absent = 0).
- `src/support.rs`: the `disabled` key in the block entity compound; every drawn
  bit (the tick's `show_connections`, the item/redstone/energy/fluid endpoint
  ports) and the network walk apply the mask; `ConduitClick::use_item_on`
  runs `apply_wrench` first (a connected face is cut, a cut face is restored
  only where a neighbour would reconnect, anything else passes), the conduit
  screen does not open while the wrench is held; `filter_hidden_facade_drops`
  (the `loot_drops` hook) removes the facade item from a conduit break's drops
  while a `hide_facades` item is held; `/enderio info` appends
  `; disabled <faces>` when any face is cut.
- Content: the `enderio:yeta_wrench` item (the jar's texture and model,
  definition `max_stack_size 1`, lang, creative tab) and the
  `c:tools/wrench` item tag. No recipe this slice (see deviations).

### Recorded deviations

- **One conduit per block.** Upstream's wrench removes one conduit from a
  bundle and leaves a facade-only bundle standing; here the block *is* the
  conduit, so the sneak-remove action is not ported and a hidden facade is
  lost with the block instead of staying in it. The bundle is the later family.
- **A cut is one-sided.** Upstream writes `DISABLED` on both bundles of a
  conduit-to-conduit link; this port cuts only the clicked conduit's face (the
  mask is its block entity's).
- **No recipe.** The jar's `yeta_wrench` recipe needs
  `c:dusts/grains_of_infinity` (`enderio:grains_of_infinity`), an item this
  port does not carry; carrying it would be dead data (the parity rule), so
  the wrench is given by the harness until that item is ported.
- **The plate hiding itself is a renderer concern.** The per-player "facades
  invisible while held" look needs `block_entity_submit` and a facade
  renderer; this slice proves the break rule it also drives
  (`hide_facades`). The `hide_facades` tag itself is not carried: the rule is
  `hides_facades` in the runtime, tested.
- The wrench's machine side-config cycle (`SIDE_CONFIG` capability) has no
  machine to act on yet (gap 5).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.16 section: **81 passed** at `7ec3f5b`. RED
first, hosted (run **50083303872**, `unit.log` EXIT:101): **80 passed; 7
failed** - `the_wrench_cycles_a_faces_connection`,
`a_disabled_face_is_not_drawn_as_connected`,
`the_disabled_faces_round_trip_through_the_saved_config`,
`the_wrench_and_the_conduit_hide_facades`, `a_hidden_facade_is_not_dropped`
and support `the_disabled_faces_round_trip_through_the_saved_compound`
(`not yet implemented: ...`) plus the probe readout test, whose lines now go
through the disabled read (`the_probe_reads_back_the_same_eight_lines_as_info`).
The first red push (run 50081473103) did not compile: `LevelRef` has no
`state_block` (fixed to `host.block_state_string`) and a moved `config` in a
test (fixed with `clone`).

Green: run **50084770378** had **86 passed; 1 failed** - the slice's own
damaged-mask assertion was wrong (`u8::try_from(-1)` fails, so the mask reads
0, the same default `self_feed` uses); the test was corrected to assert 0 and
a past-six mask 0b11_1111. Three full greens followed: run **50087399161**
(package 0.2.16 inside, before the manifest bump), run **50092443486** (the
bumped manifest, but the package packed the author repo's stale README, which
`verify-sdk-package` refused - the docs were synced to `AdLf0208/ender_io`
main and the pipeline re-ran), and the final acceptance run **50095616135**
`conclusion=success`: ladder **87 passed, 0 failed** (`unit.log` `EXIT:0`),
`fmt`/`clippy` `EXIT:0`, package x2 + check/fits, e2e `PASS: ...` + `EXIT:0`,
inverted SELFTEST `EXIT:1`.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`
(GitHub Actions primary, under the 20-job cap at dispatch; as the queue
filled, the intermediate green routed `ROUTE_DECISION backend=groundbox
kind=full runner_label=groundbox-4vcpu-ubuntu-2404` and the final run
`ROUTE_DECISION backend=sengi kind=full
runner_label=sengi-basic-4-ubuntu-2404`). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` carried the exact slice
bytes. Final run **50095616135** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **87 passed**, 0 failed |
| native-build | `EXIT:0` |
| e2e default (control + A-AB + Y/Z/X/V/F same run) | `PASS: ...` + `EXIT:0` |
| SELFTEST inverted | `FAIL: SELFTEST: the east face shows its facade (facade_east=true), so the check is alive (selftest, must fail)` + `EXIT:1` |
| package x2 (hosted workflow) | **byte-identical** (`BUILD_CMP=identical`), **134,451 B**, version inside `0.2.17` |
| check / fits | `CHECK_EXIT=0` / `7ec3f5b  made for` |
| package sha256 | `555cf6b02386167027a53b612eee9a9f08c45d1b608aac86c05fc20ebec7258d` (both builds and the deployed file) |

### In game at this pin (leg AB, quoted from run 50087399161's mirrored e2e;
the final run 50095616135 ran the same harness green, `EXIT:0`, and its
regenerated frames are recorded by hash in the shots verdicts file)

```
== AB: the Yeta Wrench cuts a connection, re-enables it, and hides a facade from the break ==
  before the wrench: target 5 stone
  wrench click reply: {"changed":true,"state":"enderio:conduit[...east=false...west=true]"}
  state after the wrench: enderio:conduit[down=false,east=false,...,west=true]
  Conduit: links west; disabled east
  screen after the wrench click: {"buttons":[],"screen":"playing"}
  with east cut: target 5 stone (want 5), source 5
  after the second wrench: target 10 stone (want 10)
  control break reply (facade held): {"block":"minecraft:air","drops":{"enderio:conduit":1,"enderio:conduit_facade":1}}
  wrench break reply (facade hidden): {"block":"minecraft:air","drops":{"enderio:conduit":1},"items_left_on_ground":1}
PASS: ... EXIT:0
```

The click reply is the parsed `ctl interact` JSON: the east face goes `false`
(the chest beside it is untouched, `west=true` stays), and `/enderio info`
reads `Conduit: links west; disabled east`. With the face cut, a second 5 stone
stays in the source (parsed `ctl container` counts: target 5, source 5), and
the second click reconnects it: target 10. The control break (facade item
held, not in `hide_facades`) returns the facade and the conduit; the wrench
break returns the conduit only. `SELFTEST=1` inverts AA's facade assertion
first and exits 1.

Visual: screenshots read-open 4 frame(s), sha256 2eb0ffeb..., 05cbd0c6..., e3f7f09a..., 3fba3871..., verdict recorded, PNGs deleted
CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **wrench cuts a connected face, saved, drawn, out of the network** (this slice) | **tested** | AB: `interact 31 100 -6 east` from on top of the chest; state `east=false`; info `; disabled east`; a second 5 stone did not move |
| **second wrench click restores it** | **tested** | AB: state `east=true` after, target 5 -> 10 |
| **the screen does not open under the wrench** | **tested** | AB: `screen: playing` after the click |
| **a hidden facade item is not returned by the break** | **tested** | AB: wrench held -> drops `{conduit:1}`; control (facade held) -> `{conduit:1, facade:1}` |
| unit rules | **tested** | `the_wrench_cycles_a_faces_connection`, `a_disabled_face_is_not_drawn_as_connected`, `the_disabled_faces_round_trip_through_the_saved_config`, `the_wrench_and_the_conduit_hide_facades`, `a_hidden_facade_is_not_dropped`, support `the_disabled_faces_round_trip_through_the_saved_compound` |
| sneak-remove a conduit / keep a facade-only bundle | **not ported** | one conduit per block (deviation); the bundle is a later family |
| the per-player plate hiding | **not ported** | needs a facade renderer (`block_entity_submit`) |
| the wrench recipe | **not ported** | needs `enderio:grains_of_infinity`, not carried |
| wrench on machines (side-config cycle) | **not ported** | no machine yet (gap 5) |
| bundle, waterlogging; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Upstream defect check

No upstream defect found in this family: the disable/force cycle, the
one-sided write to both bundles and the hide_facades break rule are upstream's
own behaviour; the one-sided cut and the lost hidden facade are recorded
deviations of this port's shape, not defect fixes.

### Changelog (0.2.17)

> **0.2.17 - the Yeta Wrench.** The carried wrench cuts a conduit face's
> connection (saved in the block entity, drawn off, out of the network and
> every conduit kind's ports) and a second click restores it where a neighbour
> reconnects. While a `hide_facades` item (the wrench or the conduit item) is
> held, a broken conduit no longer returns its facade item - upstream hides
> the facade then. `/enderio info` names the cut faces. No recipe yet (needs
> `enderio:grains_of_infinity`); the per-player plate hiding needs a renderer
> and stays a gap. Package: **134,214 B**, sha256
> `555cf6b02386167027a53b612eee9a9f08c45d1b608aac86c05fc20ebec7258d`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

Gap 3's next family: the **bundle** (several conduit types in one block) is
the largest remaining shape, but the **waterlogging** item on the same gap
line is the cheapest expressible one - the conduit block is not waterloggable
(recorded since slice 1). The exact gap line: "3. the bundle (several types in
one block), facades, the Yeta Wrench, waterlogging (the Conduit Probe is ported
since 0.2.12)". Why it fits the tier: one `waterlogged` block-state property
plus the fluid state plumbing the pin already exposes (`state_fluid_state`,
`fluid_state`), content and block-state work with no new capability. In-game
assertion: place a conduit into water and assert `ctl block` shows
`waterlogged=true` (and the pin's `state_fluid_state` is water), then break it
and assert the water returns; a dry placement is the control (`waterlogged=false`).
After it: the bundle.

## Waterlogging (0.2.18, 2026-12-17)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 3's next family: **waterlogging** - the
conduit block has not been waterloggable since slice 1. This slice makes the
four conduit blocks waterloggable: a placement into water starts waterlogged,
the state carries the water, and a removal leaves the water back. Package
**0.2.18** (was 0.2.17). Gate log with every verdict:
`../_shared/evidence/enderio/waterlogging-0.2.18/gate.log`.

Merge state measured at gate (2026-12-17): registry `main` entry head
**0.2.12**, PR **#2655** (`Update enderio 0.2.17`, branch
`submit/enderio-0.2.13` in `AdLf0208/horizon-mods`) **open** (`mergedAt`
null) - so **0.2.18 is unused** on main and in the open PR. No PR action in
this slice.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone in
`/tmp/opencode/enderio-upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| The conduit bundle block is a `SimpleWaterloggedBlock` with one `WATERLOGGED` boolean property, default false | `ConduitBundleBlock.java:72,74,78` |
| Placement sets it from the position's fluid: `getFluidState(clickedPos).getType() == Fluids.WATER` (the water source; flowing water does not match) | same file, `:203-205` |
| The property is declared in the state definition; `getFluidState` answers the water source when true | same file, `:209-210,228-229` |
| A shape update on a waterlogged state schedules the water tick, so the water behaves as water | same file, `:214-224` |
| On break, `onDestroyedByPlayer(..., FluidState fluid)` hands vanilla's removal the fluid, which writes `fluid.createLegacyBlock()`: the water returns | same file, `:272,306` |
| The jar has no waterlogging gametest (grep: none); the contract is vanilla's | - |

### The change

- `src/runtime.rs`: `WATERLOGGED` (the property name), `PlacementFluid`
  (`WaterSource` / `FlowingWater` / `Other`) with `of(is_water, source)` and
  `waterlogs()` (upstream reads `Fluids.WATER`, the source), `waterlogged_value`
  and `holds_water(Option<&str>)` (the removed state's property).
- `src/support.rs`: the `Waterlogged` `BlockPart`: `state_for_placement` reads
  the water identity from the vanilla water block's fluid and answers the
  conduit state with `waterlogged` true only for a water source; `remove_block`
  answers `minecraft:water` when the removed state is waterlogged (vanilla's
  `Level.removeBlock` would otherwise leave the template-derived empty fluid).
- `src/lib.rs`: the part attached to the four conduit blocks.
- Content: `waterlogged` boolean property on `enderio:conduit`,
  `enderio:redstone_conduit`, `enderio:energy_conduit` and
  `enderio:fluid_conduit`; no model change (multipart ignores it).
- `tools/e2e.sh`: leg AC (dry control, setblock probe, real placement into
  water, the two breaks) and its SELFTEST inversion, which now runs first.

### Recorded deviations

- **A content-declared `waterlogged` property is not in the engine's per-state
  fluid facts.** Measured in run 50129131608: `setblock
  enderio:conduit[waterlogged=true]` reads back true and stays true, but its
  break left **air** and `state_fluid_state` answered the empty fluid, because
  the engine's state facts come from the block template's exported fluid row
  (`horizon-world/src/level/data.rs`), while the declared-property handling is
  only the shape/skylight `has_fluid` (`horizon-client/src/mod_content.rs`).
  The port therefore answers the water itself in the `remove_block` hook and
  reads the placement fluid's identity from the vanilla water block. Issue
  shape: "a content-declared waterlogged property should reach
  `BlockState.getFluidState`".
- **`SimpleWaterloggedBlock`'s interface is not derivable from a content
  declaration**: a bucket cannot pick the conduit's water up and
  `canPlaceLiquid` is not implemented for it. Not ported.
- The waterlogged look/attenuation comes from the engine's declared-property
  handling (`has_fluid`), not from extra port code.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.17 section: **87 passed** at `7ec3f5b`. RED
first, hosted (run **50121117504**, `unit.log` EXIT:101): **11 errors** -
`E0425 cannot find value WATERLOGGED / waterlogged_value` and `E0433 cannot
find type PlacementFluid` - the two waterlogging tests written against the
missing surface. A second RED for the removal rule (run **50134000060**,
EXIT:101, `cannot find function holds_water`; its e2e job was skipped by
`needs: ladder`).

Green attempts, all kept in their run dirs: run **50114585603** failed at `fmt`
(two import wrap lines; formatted by hand to rustfmt's own output); run
**50122793925** ladder green but the e2e failed at AC (`waterlogged=false`
after a real placement - the state-for-placement hook could not name water
from a waterlogged state); run **50129131608** ladder green (package
136,780 B sha `d8543961…`) and its diagnostic AC proved the property persists
and the break still left air, which located the facts gap above. Final
acceptance run **50135396482** `conclusion=success`: ladder **90 passed, 0
failed**, package `BUILD_CMP=identical`, e2e `PASS` + `EXIT:0`, inverted
SELFTEST `EXIT:1`.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=groundbox kind=full
runner_label=groundbox-2vcpu-ubuntu-2404` (pipeline order 1 GitHub Actions,
2 Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 BuildPulse, 6 CircleCI; GitHub at
its 20-job cap, Cloudflare ineligible for slice kinds, Sengi at capacity, so
Groundbox fourth; no other backend tried by this agent). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` carried the exact slice
bytes. Final run **50135396482** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **90 passed**, 0 failed |
| native-build | `EXIT:0` |
| e2e default (control + A-AC + Y/Z/X/V/F same run) | `PASS: ...` + `EXIT:0` |
| SELFTEST inverted | `FAIL: SELFTEST: the conduit placed into water is waterlogged, so the check is alive (selftest, must fail)` + `EXIT:1` |
| package x2 (hosted workflow) | **`BUILD_CMP=identical`**, **137,540 B**, 99 entries, version inside `0.2.18`, no `Cargo.lock` packed |
| check / fits | `CHECK_EXIT=0` / `7ec3f5b  made for` (`FITS_EXIT=0`) |
| package sha256 | `0121da682657cc0cfca756c5e3f1f561acbe34241f321dbe16e70db90c7cc5a0` (both builds and the deployed file) |

### In game at this pin (run 50135396482, leg AC)

```
== AC: a conduit placed into water is waterlogged; breaking it gives the water back ==
  dry placement: enderio:conduit[...waterlogged=false...]
  broken dry conduit leaves: minecraft:air
  water before the probes: minecraft:water[level=0]
  setblock waterlogged state: enderio:conduit[...waterlogged=true...]
  setblock state after 4 ticks: enderio:conduit[...waterlogged=true...]
  broken setblock waterlogged conduit leaves: minecraft:water
  place reply: {"block":{"block":"enderio:conduit",...,"state":"...waterlogged=false..."},"block_before":"minecraft:water[level=0]","changed":true,"inventory_change":{"enderio:conduit":-1},"ok":true,"screen":"playing"}
  state right after placement: enderio:conduit[...waterlogged=true...]
  placement into water: enderio:conduit[...waterlogged=true...]
  broken waterlogged conduit leaves: minecraft:water
```

Every reading is parsed `ctl block`: the dry control shows `waterlogged=false`
and leaves air; a real placement into the water source reads
`waterlogged=true` and its break leaves `minecraft:water` (the state's fluid is
the water the pin derives from the property - proved by the removal, which
writes the fluid's block). The `place` reply's nested state is the client's
prediction (the hook is server-only), so the authoritative state is the
`ctl block` line after it. `SELFTEST=1` inverts the waterlogged assertion first
and the run exits 1 naming it.

Visual: screenshots read-open 4 frame(s), sha256 a6b61b55..., 68df0e01..., 3b62596e..., 18017883..., verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **waterlogged property on the four conduit blocks, dry control** (this slice) | **tested** | AC: dry placement `waterlogged=false`, break leaves air |
| **placement into water sets waterlogged=true** (this slice) | **tested** | AC: `ctl place` into a water source reads `waterlogged=true` |
| **removal of a waterlogged conduit leaves the water** (this slice) | **tested** | AC: setblock probe and the placed conduit both leave `minecraft:water` on break |
| unit rules | **tested** | `a_water_source_waterlogs_a_placed_conduit_and_flowing_water_does_not`, `the_waterlogged_property_value_follows_the_placement_fluid`, `a_waterlogged_state_holds_water_until_it_is_removed` |
| bucket pickup / bucket place into the conduit's water | **not ported** | the `SimpleWaterloggedBlock` interface is not derivable from a content declaration (deviation) |
| waterlogged attenuation / look | **tested by the engine** | declared-property handling (no port code) |
| bundle; machines, mobs/armour/items, alloy system | **not ported** | gaps 3-7 remainder, unchanged |

### Upstream defect check

No upstream defect found in this family: the source-only placement rule, the
water tick on shape updates and the water left by a removal are upstream's own
`SimpleWaterloggedBlock` contract, ported as written. The facts gap is the
engine's, recorded as a deviation above, not an upstream defect fix.

### Changelog (0.2.18)

> **0.2.18 - waterlogging.** Every conduit block is waterloggable, as
> upstream's bundle block is: a conduit placed into water reads
> `waterlogged=true`, the state carries the water, and breaking it leaves the
> water back. A dry placement is the control (`waterlogged=false`). Measured
> platform gap: a content-declared waterlogged property is not in the engine's
> per-state fluid facts, so the port answers the water in the removal hook and
> reads the placement fluid from the vanilla water block; a bucket cannot pick
> the conduit's water up (the `SimpleWaterloggedBlock` interface is not
> declarable). Package: **137,540 B**, 99 entries, sha256
> `0121da682657cc0cfca756c5e3f1f561acbe34241f321dbe16e70db90c7cc5a0`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

Gap 3's remaining family is the **bundle** (several conduit types in one
block): the largest remaining shape, and the last item of the gap line "3. the
bundle (several types in one block), facades, the Yeta Wrench, waterlogging (the
Conduit Probe is ported since 0.2.12)" - facades (0.2.16), the Yeta Wrench
(0.2.17) and waterlogging (0.2.18) are done. Why it fits the tier: the block
entity already holds per-kind state; a bundle needs several conduit entries per
block entity, per-type ports and the shared click/screen, a `machines`-tier
block-entity reshape under the same `deep` row. In-game assertion: one block
holding an item conduit and a fluid conduit moves items between two chests and
fluid between two tanks at the same time, with `ctl block` showing both kinds'
faces and `/enderio info` reading both entries; breaking it with the wrench
removes one kind and leaves the other standing (upstream's bundle break), with
an inverted SELFTEST. It needs a new block entity data shape (a list of
conduits per position) and a careful save migration from the single-conduit
compound - the pin's block entity has no such surface today, so the first task
is the upstream gate on `ConduitBundleBlockEntity`'s conduit list and the
`addConduit`/`removeConduit` paths.

## The bundle (0.2.19, 2026-12-18)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 3's last family: the **bundle** - several
conduit kinds in one block, each with its own per-side configuration and ports,
on a save format that migrates a pre-bundle world. Package **0.2.19** (was
0.2.18). Gate log with every verdict:
`../_shared/evidence/enderio/bundle-0.2.19/gate.log`.

Merge state measured at gate (2026-12-17): `main` entry head **0.2.17**, **no
open enderio PR** (`gh pr list --search enderio --state open` -> `[]`) - so
**0.2.19 is unused** on main and in any open PR (0.2.18 is this port's own
delivered bytes). No PR action in this slice.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone in
`/tmp/opencode/enderio-upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| One saved conduit list: `private List<Holder<Conduit<?, ?>>> conduits` | `ConduitBundleBlockEntity.java:105` |
| At most 9 conduits per bundle | `:96` (`MAX_CONDUITS = 9`) |
| Saved under `Conduits` (ListTag) beside a `Connections` list; loaded in order | `:130`, `:1365`, `:1416-1435` |
| A conduit item clicked on a bundle adds it: blocked when full, already present or incompatible; inserted sorted by `ConduitSorter` | `ConduitBundleBlock.java:373-388,391-424`; `addConduit:541-620` |
| `removeConduit` drops the removed conduit's item and removes it from the list | `:656-700` |
| Sneak-wrench removes the **hit** conduit (per-conduit collision shape); an emptied bundle becomes the fluid's legacy block | `onWrenched:324-349` |
| Per-conduit connection configs saved per conduit index | `:1370-1400` (`Connections`), `:1437-1460` |

### The change

- `src/runtime.rs`: `ConduitKind::name`/`named` (short or `enderio:`-prefixed
  ids); `ConduitEntry { kind, config }`; `MAX_BUNDLE_CONDUITS` (4 - one per type
  here, upstream's cap is 9 conduits); `bundle_kinds` (host first, each kind
  once), `bundle_holds`, `entry_config`, `with_entry` (replace or append),
  `without_entry`, `wrench_removal` (the newest conduit, never the last),
  `bundle_connections` (the union drawn state: every face any conduit connects,
  minus that conduit's own disabled faces). `ConduitKind` derives `Ord` for the
  per-kind dedupe sets.
- `src/support.rs`: the block entity's `Conduits` list
  (`BUNDLE_KEY`, upstream's key name) of compounds, each with its `kind` and the
  same per-side keys the host saves at the top level; `read_bundle_for` /
  `write_bundle` (the save migration: no list = the one host conduit, and the
  host's legacy keys are rewritten on every save so older readers still find it);
  `bundle_at`, `config_in_bundle`, `holds_kind`,
  `update_bundle_config`; every port path is per kind - `neighbour` continues a
  network only through bundles holding the same kind, `network_of`,
  `endpoints`, `tick_network`, `redstone_network_tick`,
  `energy_endpoints`/`energy_network_tick`,
  `fluid_endpoints`/`fluid_network_tick` and the `ENERGY` proxy
  (`ConduitEnergy::insert`) read `config_in_bundle(pos, kind)`; the level tick
  dedupes networks by `(kind, pos)` and writes the union drawn state
  (`refresh_drawn`); the conduit item clicked on another conduit kind adds it
  (`apply_conduit_add`, one item consumed outside creative); the sneak-wrench
  removal is the wrench **item's** own `on_item_use_first`
  (`YetaWrenchPart` - the block part's `use_item_on` does not run for a sneak
  click, measured in run 50202938070/50207648228), handing the removed item
  back to a survival player; the bundle-wide face cut writes every entry's mask.
- Commands: `/enderio config <x> <y> <z> <kind> <side> <option> <value>` (a
  second usage; the kind-less form still addresses the host), `/enderio info`
  names each kind's group (`Conduit item:`/`Conduit fluid:` + its eight lines)
  when a bundle holds more than one, and a single conduit's output stays
  byte-identical.

### Recorded deviations

- **Newest-first removal, not the hit conduit.** Upstream selects the conduit
  by its per-conduit collision shape; the pin has one shape per block. The
  sneak-wrench removes the newest added conduit, and the host block never goes
  (an emptied bundle is impossible here).
- **The item goes to the inventory, not the ground.** Upstream `dropItem`s the
  removed conduit; this port calls `give_stack` (a survival removal hands it
  back, proved by the AD leg's count), because the pin's drop path is not what
  the e2e can read deterministically.
- **A cut is bundle-wide.** One drawn state serves every conduit, so the wrench
  writes the disabled face into every entry's mask (upstream cuts the hit
  conduit only).
- **One facade store.** Facades stay on the host entry (upstream keeps one
  facade for the whole bundle anyway).
- **Adding a kind keeps the block.** Upstream keeps one bundle block; this port
  has one block per type, so the first-placed block is the host and the added
  kinds live in its block entity. The block's own model/texture stays the
  host's; the union arms draw through it.
- **Redstone signal parts are per block.** `RedstoneSignalPart` is attached to
  `enderio:redstone_conduit`; a redstone conduit added to a bundle hosted by
  another block does not answer redstone queries (recorded gap; the AD proof is
  item + fluid).
- **A bundle break returns the host's conduit item only.** The extras are lost
  with the block (upstream drops each conduit); not fixed in this slice.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.18 section: **90 passed** at `7ec3f5b`. RED
first, hosted (run **50161925362**, `unit.log` `EXIT:101`): **48 errors** -
`E0422 cannot find struct, variant or union type ConduitEntry`, `E0425 cannot
find value BUNDLE_KEY / function with_entry / bundle_kinds / entry_config /
bundle_holds / without_entry / wrench_removal / bundle_connections`, `E0599 no
variant ... named` / `no method named name ... ConduitKind` - the eight new
runtime/support tests written against the missing surface
(`../_shared/evidence/enderio/bundle-0.2.19/sdk-test-red.log`).

Failed attempts, all kept: run **50165621447** died at `fmt` (six diffs, applied
verbatim); run **50170753299** did not compile (`E0599` `player_give_stack` ->
the `PlayerRef::give_stack` extension, `E0277` `ConduitKind: Ord` -> derived,
`BTreeSet extend`); run **50205374908** died at `fmt` (one diff); run
**50207022704** did not compile (`E0603` `YETA_WRENCH` is private -> imported
from `runtime` in `lib.rs`); run **50192173567** was ladder-green but its e2e
failed at the first AD click (a tank stood in the click's ray - the rig is now
built after the click); run **50207648228** was ladder-green and its AD leg
proved the add, both moves, the union state and the removal, but its info
absence check read the stale chat buffer and failed. Green: run **50208733135**
(98 passed, e2e PASS, SELFTEST EXIT:1), and the final acceptance run
**50213919271** below after the author-repo README was synced (the packaged
README comes from the author repo's main, not this tree).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=groundbox kind=full run=50213919271
runner_label=groundbox-2vcpu-ubuntu-2404` (queue rationale:
`ROUTE_RATIONALE=groundbox fourth (pipeline order: 1 GitHub Actions, 2
Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; ...)`). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` carried the exact slice
bytes; the final acceptance run **50213919271** `conclusion=success` (the
earlier same-code run 50208733135 was also green).

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **98 passed**, 0 failed |
| native-build (released launcher 0.2.110, direct) | `EXIT:0` |
| e2e default (control + W, AD, AC, AA, AB, Y, Z, X, V, F same run) | `PASS: ...` + `EXIT:0` |
| SELFTEST inverted | `FAIL: SELFTEST: the bundle moved 5 items and 2000 mB, so the check is alive (selftest, must fail)` + `EXIT:1` |
| package x2 (hosted workflow) | **byte-identical** (`BUILD_CMP=identical`), **143,641 B**, 99 files, version inside `0.2.19`, no `Cargo.lock` packed |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| package sha256 | `3ef7e86d3ec5d2f4cd72ce26e1186bcff4d7a5881e29e66e6c3accef04e9a533` (both builds and the deployed file) |

### In game at this pin (run 50213919271, leg AD; the same leg was green in 50208733135)

```
== AD: a bundle holds an item and a fluid conduit; each moves its own resource ==
  before the add: enderio:conduit[down=false,east=false,...,waterlogged=false,west=false]
  add click reply: {... "inventory_change":{"enderio:fluid_conduit":-1},"ok":true,"screen":"playing"}
  fluid conduit items 1 -> 0
Conduit item:
Conduit fluid:
  item target: 5 stone, fluid target: 2000 mB
  bundle state: enderio:conduit[down=false,east=true,...,north=true,south=true,...,west=true]
  sneak-wrench reply: {... "inventory_change":{"enderio:fluid_conduit":1},"ok":true,...}
  fluid conduit items handed back: 0 -> 1
  after the wrench: item target 10 stone, fluid target 0 mB
```

Every reading is parsed: the click replies are `ctl interact` JSON, the target
counts are `ctl container` sums, the tank amount is the `/enderio fluid` chat
line, and the state is `ctl block`. The add click consumed exactly one fluid
conduit item and the bundle then moved **5 stone and 2000 mB in the same run**,
with all four faces drawn (item west/east, fluid north/south - the union). The
sneak-wrench removed the fluid entry (its item came back: 0 -> 1), the item
conduit moved another 5 stone (target 10) and the fluid tank stayed at 0 (the
removed conduit no longer moves). `SELFTEST=1` inverts the bundle assertion
first and exits 1 naming it. Each would fail if the bundle storage, the per-kind
config, the per-kind ports or the removal were dropped.

Visual: screenshots read-open 5 frame(s), sha256 c67dece3ccf1dfe5a2c281f6b56e161cdff5b00cc7f97a9ae2608949e6d0df60 bffb3d5f1b2b90c6f526f374635b23cc24b343452458617e0ec083a4e401b7c5 65d28cb3fb8c436d8e46321803a5e300d2914c296ea072ea39fc7a1fbcc6a05d d2c8bbdf4f4fe9746ccdf1b4212dd8f000ede9e0f64c3d07b192ae7f63efd676 7b59fed23d5b9e951973454fd7f56778a191f9405b2bee24ab71fb2c1d52279b, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **bundle storage: several conduit kinds in one block entity, host first** (this slice) | **tested** | AD: add click consumed one item; info read both groups; unit `a_bundle_keeps_its_host_first_and_each_kind_once`, support `the_bundle_list_round_trips_two_kinds` |
| **save migration: a pre-bundle compound reads as the one host conduit** | **tested** | support `a_legacy_compound_reads_as_the_one_host_conduit`; every earlier leg (A-AC) re-ran green in the same run on migrated compounds |
| **per-kind config and ports: item and fluid move in one block at the same time** | **tested** | AD: item target 5 stone, fluid target 2000 mB in the same run; `/enderio config <pos> <kind> ...` read back by info |
| **union drawn state (both kinds' faces)** | **tested** | AD: `ctl block` shows east, north, south and west true |
| **sneak-wrench removes one kind, the other stands** | **tested** | AD: fluid entry gone from info, item conduit moved another 5, fluid stayed 0, the item handed back 0 -> 1; unit `the_wrench_removes_the_newest_conduit_and_never_the_last`, `removing_a_conduit_keeps_the_others_in_order` |
| **drawn union rule** | **tested** | unit `the_drawn_state_is_the_union_of_the_bundles_conduits` |
| a saved entry with an unknown or repeated kind | **tested** | support `a_saved_bundle_entry_with_an_unknown_or_repeated_kind_is_skipped` |
| per-conduit hit selection / per-conduit collision shapes | **not ported** | the pin has one block shape; newest-first removal is the deviation |
| a bundle with a redstone kind hosted by another block (signal parts per block) | **blocked(redstone_part_per_block)** | recorded gap above |
| a bundle break returning every conduit item | **not ported** | only the host's item drops; recorded deviation |
| bundle screen widgets (per-kind tabs) | **not ported** | the screen shows the host entry; commands stand in |
| machines, mobs/armour/items, alloy system | **not ported** | gaps 5-7, unchanged |

### Upstream defect check

No upstream defect found in this family: the conduit list, the add rules, the
per-conduit configs and the sneak-removal are upstream's own behaviour and are
ported as written where the pin can express them (the per-conduit hit, the
ground drop and the redstone part are recorded deviations of the one-block-shape
port, not defect fixes).

### Changelog (0.2.19)

> **0.2.19 - the bundle.** One conduit block now holds several conduit kinds at
> once (up to four, one per type): clicking another kind's conduit item on it
> adds that kind, one item consumed outside creative. Every kind keeps its own
> per-side configuration and ports, and the block's drawn faces are the union
> of the kinds' connections. The extra kinds save in the block entity's
> `Conduits` list beside the host's legacy keys, so a world saved before this
> version reads as one conduit and keeps working (the save migration).
> `/enderio config <pos> <kind> ...` addresses one kind, `/enderio info` prints
> a named group per kind, and a sneak-wrench removes the newest conduit and
> hands its item back (a recorded deviation: upstream removes the conduit whose
> collision shape was hit). Proven in game: one block moved 5 stone and 2,000 mB
> in the same run with all four faces drawn, then kept moving items after the
> fluid conduit was wrenched out. Package: **143,641 B**, 99 files, sha256
> `3ef7e86d3ec5d2f4cd72ce26e1186bcff4d7a5881e29e66e6c3accef04e9a533`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

Gap 5's first family: the **alloy smelter** - the first Ender IO machine, which
also begins the alloy system (gap 7) the conduit recipes wait on. The exact gap
line: "5. every **machine** (alloy smelter, sag mill, Stirling generator, soul
binder, obelisks, …) with its menu and screen". Why it fits the tier: a machine
block entity with an input/output inventory, an energy buffer and a recipe
type is exactly the `machines` shape under this `deep` row, and the pin ships
the block-entity container, menu and energy surfaces the capacitor bank and the
conduit already use here. In-game assertion: place the alloy smelter, put two
inputs in it through `ctl container`, give it FE with `/enderio energy`, tick it
to completion, and assert `ctl container` reads the alloy output id and count
while the inputs were consumed; a second run with no energy keeps the inputs,
with an inverted SELFTEST. After it: the alloy system's ingots and the conduit
recipe, then the SAG mill.
