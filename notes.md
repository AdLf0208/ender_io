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
   binder, obelisks, …) with its menu and screen - the **alloy smelter** is
   ported since 0.2.20 (crafting tick, container, energy buffer; its menu and
   screen are not ported yet);
6. **mobs, armour and items** (ender armour/weapons, staffs, electromagnet,
   soul vials, enderios, broken spawner, XP vacuum);
7. the **alloy system** and therefore the conduit recipe - the smelter
   (0.2.20) is its first piece; the alloy ingots and the recipe remain;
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

## The alloy smelter (0.2.20, 2026-12-19)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 5's first
family: the **alloy smelter**, the first machine, which also begins the alloy
system (gap 7) the conduit recipes wait on. Package **0.2.20** (was 0.2.19).
Gate log with every verdict: `../_shared/evidence/enderio/alloy-0.2.20/gate.log`.

Merge state measured at gate (2026-12-19): `main` entry head **0.2.17**, no
open enderio PR (94 open PRs, none enderio) - 0.2.20 is unused on main and in
any open PR. No PR action in this slice.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`); the derivation is
`../_shared/evidence/enderio/alloy-0.2.20/upstream-derivation.txt`:

| Fact | Citation |
|---|---|
| 64,000 uI capacity, 20 uI/t usage | `config/machines/common/EnergyConfig.java:62-66` |
| three input slots + one output; energy in only | `content/machines/alloy/AlloySmelterBlockEntity.java:54-55,73,145-152` |
| each tick spends min(stored, remaining, usage) | `foundation/task/PoweredCraftingMachineTask.java:40-43`; `foundation/io/energy/MachineEnergyStorage.java:90-98` |
| sized inputs, item-or-tag; output stack; energy int | `content/machines/alloy/AlloySmeltingRecipe.java:35-41,92-148,206-220` |
| a machine faces the placer's opposite horizontal direction | `foundation/block/MachineBlock.java:37-53` |

### The change

- `src/runtime.rs`: the alloy rules and their six unit tests - `AlloySlot`,
  `AlloyInput`, `AlloyRecipe`, `AlloyTick`, `alloy_matches` (multiset match
  over three slots with `SizedIngredient` counts, any slot order, every unused
  slot blank), `alloy_consume`, `alloy_output_fits`, `alloy_tick` (usage-capped
  FE per tick, done at the recipe's total) and `machine_facing`; the `ALLOY_*`
  constants (3 inputs + 1 output, capacity 64,000, usage 20, the recipe type
  `enderio:alloy_smelting`).
- `src/support.rs`: `enderio:alloy_smelter`, its 4-slot container (3 inputs +
  output, every face reaching all four), its 64,000 FE input-only buffer, the
  placement-facing block part, the ticking block entity part (first matching
  recipe in file order; energy/progress/recipe saved in the block entity's
  compound) and the recipe decoder that reads the carried alloy_smelting files
  from `recipes_of_type`. An entry's item/tag is handed to the host as JSON
  text (`"minecraft:beetroot"`, `"#c:ingots"`): a bare id is invalid JSON and
  the host refuses it (measured in run 50436355619 - the recipe parsed but
  matched nothing).
- `src/lib.rs`: the block entity type, the container/energy/parts
  registrations, and the `enderio:alloy_smelting` recipe type + raw serializer.
- Content: the block declaration (`facing` enum), 4-variant blockstate,
  block/item models on the carried machine textures, item definition, lang,
  self-drop loot table, and the one carried alloy recipe whose items exist in
  this port (`alloy_smelting/red_dye.json`: beetroot 1 + clay 3 + egg 6 -> 12
  red dye, 1,600 FE).
- `tools/e2e.sh`: leg AE - the smelter is fed through `ctl container`, FE is
  pushed through the block's ENERGY capability (`/enderio energy ... push`),
  the craft is asserted to consume exactly 1,600 FE and all inputs while
  producing 12 red dye, a second smelter with no energy keeps its inputs, and
  SELFTEST inverts the craft assertion first.
- `horizon-mod.toml`/`Cargo.toml`: 0.2.20, the alloy smelter in the
  description; `README.md` updated and synced to the author repo's `main`,
  which the hosted package build reads it from (the test branch carries the
  code subset only).

### Recorded deviations

- **The capacitor slot is not ported** (upstream's inventory layout adds one
  after the output): the capacitor item is a later family, so the machine has
  no upgrades.
- **The menu and screen are not ported**: `ctl container` and `/enderio energy`
  are the readout, as the commands were for the conduit before its screen.
- **The progress display is not ported**: upstream's `ProgressMachineBlock`
  adds a `POWERED` boolean for it; this port carries only `facing`.
- **A custom-shaped ingredient entry is not matched**: the host's
  `recipe_ingredient` reads JSON strings/arrays only (an object is None), so
  such a recipe stays carried but inert; the carried recipe uses plain items.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.19 section: **98 passed** at `7ec3f5b`.
RED first, hosted (run **50266396579**, `unit.log` `EXIT:101`): **43 errors** -
`E0422 cannot find struct ... AlloySlot/AlloyInput/AlloyRecipe/AlloyTick`,
`E0425 cannot find function machine_facing / alloy_matches ...` - the six new
runtime tests written against the missing surface
(`../_shared/evidence/github-actions-probes/enderio/run-50266396579/`).

Failed attempts, all kept in the evidence tree: run **50423509647** died at fmt
(an unclosed `use` block); **50424811381** died at fmt (ten formatting diffs,
applied verbatim); **50425285523** ladder green but the modded game crashed at
launch (`AlloySmelterPart is attached to enderio:alloy_smelter twice` - one
part type may fill only one table, so the facing hook is its own part);
**50428096480** did not compile (`BlockEntityPart: BlockPart` supertrait - the
ticking part needs the empty `BlockPart` impl, as the conduit's has);
**50432306515** did not compile (a borrow in a temporary diagnostic);
**50436355619** ladder green and the package built, but the in-game AE leg read
`debug_match: 0` - the tick ran (119 ticks, 4 slots) and the recipe was found
(1), yet the bare item id handed to `recipe_ingredient` is not JSON, so the
input list was empty. Green: run **50441337508** (104 passed, e2e PASS,
SELFTEST `EXIT:1`), and the acceptance run below re-cut the package with the
README the tree carries.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

Acceptance run **50446692907** (push-triggered, GitHub-hosted
`ubuntu-24.04`) `conclusion=success`; the earlier green run **50441337508**
ran the same source. The same slice also ran green on Groundbox
(`ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404`
run 50445608629) before the README sync re-cut the package. Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` carried the exact slice
bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **104 passed**, 0 failed, 0 warnings |
| native-build | `EXIT:0` |
| e2e default | `PASS: ...` + `EXIT:0` |
| SELFTEST inverted | `FAIL: SELFTEST: the alloy smelter made 12 red dye from 1600 FE, so the check is alive (selftest, must fail)` + `EXIT:1` |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **158,565 B**, 111 files, version inside `0.2.20` |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| package sha256 | `b51859650c9197c9aa36e2429e557a8485bd005b4a0d46bc19bf67ee0b63aef1` (both builds and the deployed file) |

### In game (leg AE, run 50446692907)

```
== AE: the alloy smelter crafts from FE and keeps its inputs without energy ==
  alloy smelter state: enderio:alloy_smelter[facing=north]
  fed slots: [{"item":"minecraft:beetroot","count":1},{"item":"minecraft:clay_ball","count":3},{"item":"minecraft:egg","count":6}]
  no energy after 100 ticks: red dye 0, beetroot 1
  pushed 64000 FE, buffer reads 63940
  crafted: red dye 12; energy 0 -> 62400; inputs left beetroot 0 clay 0 egg 0
  no-energy control after 120 ticks: red dye 0, beetroot 1
```

Every reading is parsed: the fed slots are `ctl container` JSON, the buffer is
the `/enderio energy` chat line, and the output is another `ctl container`
count. The 64,000 FE push went through the block's ENERGY capability on its
`up` face; 80 ticks later the smelter had made 12 red dye from the carried
recipe, consumed all three inputs and spent exactly 1,600 FE (64,000 ->
62,400; the buffer already read 63,940 right after the push because crafting
had started). The control smelter with the same inputs and no energy kept
them for 120 ticks. `SELFTEST=1` inverts the craft assertion first and exits 1
naming it.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **alloy smelting recipe match** (sized inputs, any slot order, unused slots blank) | **tested** | unit `an_alloy_recipe_matches_its_items_in_any_slot_order_with_counts`; AE crafts 12 red dye |
| **input consumption** (exact counts, emptied slots cleared) | **tested** | unit `alloy_consumption_takes_exact_counts_and_clears_emptied_slots`; AE inputs 0 after |
| **output fit** (empty or same item with room) | **tested** | unit `the_alloy_output_only_fits_an_empty_or_same_item_slot_with_room` |
| **energy per tick** (usage cap, partial last tick, no energy = no progress) | **tested** | unit `a_craft_tick_spends_the_usage_until_the_recipe_is_done`; AE 64000 -> 62400 |
| **64,000 FE capacity, 20 FE/t, 3 inputs + output** | **tested** | unit `the_alloy_smelter_defaults_are_upstreams`; `/enderio energy` reads 64000/64000 |
| **ENERGY capability insert** (input-only buffer) | **tested** | AE push up 64000 accepted, read back 63940 after the first ticks |
| **machine facing** (the placer's opposite) | **tested** | unit `a_machine_faces_the_opposite_of_its_placer`; AE `facing=north` |
| **no-energy control** (inputs kept) | **tested** | AE control smelter: 120 ticks, no red dye, beetroot kept; SELFTEST inverts it too |
| menu and screen | **not ported** | the deviation above |
| capacitor slot / upgrades | **not ported** | no capacitor item family yet |
| the alloy system's ingots and the conduit recipe | **not ported** | gap 7: the smelter is its first piece |
| SAG mill, Stirling generator, soul binder, obelisks | **not ported** | gap 5 continues |

### Upstream defect check

No upstream defect found in this family: the three-input match, the sized
counts, the 20 FE/t usage and the 64,000 FE capacity are upstream's own values.

### Changelog (0.2.20)

> **0.2.20 - the alloy smelter.** The first Ender IO machine: three input
> slots and an output, a 64,000 FE buffer that only takes energy, and the
> `enderio:alloy_smelting` recipe type over the carried data files. It crafts
> while it has FE and holds its inputs without it. Its menu and screen are not
> ported yet; `ctl container` and `/enderio energy` are the readout.

Visual: screenshots read-open 6 frame(s), sha256 540f924e7af3eadaaec6a21689b3459ed4423b8d221a43ec45610c5e68be44e4 bf2bed4242f4c3fc98b63ab9e837a6db878124aab639b53b983879f44f0e3450 0b5ac45d77395065dbe7491260852643d809f20f89175838c96f3d76acecb969 86b3c092ca05a84ffbea14080012a2e9f6eee6065afc479e33d11f09e93d7715 a2f75e00ab873da0d00c39007322ae3a94ad99b452e38ce1a856ef62cf931db5 37e2c0ddbf11792fbfbaebb16025897a88ba4c0f0d94c37ab934d75baf2763c2, verdict recorded, PNGs deleted
CI: backend=github (push-triggered run 50446692907, runner ubuntu-24.04); single backend: no other backend tried for the accepted run

## Next slice

The **alloy system's ingots**, gap 7's next piece before the conduit recipe:
carry the alloy ingot items (`enderio:conductive_alloy_ingot`,
`pulsating_alloy_ingot`, `energetic_alloy_ingot`, `vibrant_alloy_ingot`,
`redstone_alloy_ingot`, `dark_steel_ingot`, `soularium_ingot`, ...) and their
carried `alloy_smelting` recipes, whose inputs are common tags
(`c:ingots/iron`, `c:ingots/copper`, `c:dusts/redstone`, `c:ender_pearls`) the
world already resolves. Why it fits the tier: items + data recipes through the
machine just proved, no new block entity. In-game assertion: feed one iron and
one copper ingot to the alloy smelter, tick it with FE, and assert
`ctl container` reads 2 `enderio:conductive_alloy_ingot` with both inputs
consumed and exactly 3,200 FE spent; then craft the item conduit recipe with
the alloy it made.

## The alloy ingots (0.2.21, 2026-12-19)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 7's next
piece after the smelter: the **alloy ingots** and their carried
`alloy_smelting` recipes, and the `c:ingots/*_alloy` tags repointed from the
vanilla stand-ins (0.2.11) to the port's own ingots, so the conduit tier
recipes spend real alloy. Package **0.2.21** (was 0.2.20).

Merge state measured at gate (2026-12-19): `main` entry head **0.2.20**, no
open enderio PR - **0.2.21 is unused** on main and in any open PR. No PR action
in this slice. Gate log: `../_shared/evidence/enderio/alloys-0.2.21/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

The jar's own data files are the behaviour (no class was read for this
slice): `data/enderio/recipe/alloy_smelting/*.json` (sized inputs, item or
tag; output stack; `energy` int) and the alloy ingot items' assets.

| recipe file | inputs | out | energy |
|---|---|---|---|
| conductive_alloy_ingot | `c:ingots/iron` 1 + `c:ingots/copper` 1 | 2 | 3,200 |
| pulsating_alloy_ingot | `c:ingots/iron` 1 + `c:ender_pearls` 1 | 2 | 4,800 |
| redstone_alloy_ingot | `c:dusts/redstone` 1 + `c:ingots/copper` 1 | 1 | 3,200 |
| energetic_alloy_ingot | `c:dusts/redstone` 1 + `c:ingots/conductive_alloy` 1 + `c:ingots/gold` 1 | 2 | 4,800 |
| vibrant_alloy_ingot | `c:ingots/energetic_alloy` 1 + `c:ender_pearls` 1 + `c:dusts/glowstone` 1 | 2 | 5,600 |
| soularium_ingot | `neoforge:compound[soul_sand, soul_soil]` 1 + `c:ingots/gold` 1 | 1 | 5,600 |

Not carried: `dark_steel_ingot` and `end_steel_ingot` - `c:dusts/coal`'s only
member is `enderio:powdered_coal`, made by the unported SAG mill, and end steel
needs dark steel. Their items are carried (creative-only); the recipes are a
recorded gap.

### The change

- **Content, no new match rule**: the alloy smelter's match (`AlloyInput`,
  sized multiset over tag-expanded item lists) already expresses these
  recipes; what was missing was the items, the recipes and the tags. Eight
  ingot items (`data/enderio/horizon/item/`, `minecraft:iron_ingot` template,
  upstream model/definition/texture/lang, in the creative tab); six
  `alloy_smelting` files copied verbatim from the jar; nineteen `c:` tags - the
  four alloy tags repointed and `ingots/{copper,gold,dark_steel,
  redstone_alloy,soularium,end_steel}`, `dusts/{redstone,glowstone}` and
  `ender_pearls` added.
- `src/support.rs`: the recipe decoder walks a NeoForge **compound**
  ingredient to its children and reads each one (any child matches, as
  upstream's `CompoundIngredient`): the host's `recipe_ingredient`
  (`native_hooks/base.rs`) reads only the string and list shapes and answers
  `None` for every object, so the soularium recipe's compound input could never
  parse as one object. Recorded limit: other object shapes (intersection,
  difference) are still unread by that host function.
- `tools/craft_tier.py`: a source slot is found by the ingredient's item id in
  the open menu (so an ingredient a machine made, not a `give`, is placed the
  same way) and the V cases now give the alloy ingots the repointed tags read;
  new case `item_conduit_alloy` (only the six binders given).
- `tools/e2e.sh`: leg AF; the SELFTEST inversion moved from AE to AF.

### Upstream defects fixed

None found in upstream content. The stand-in tags were a recorded deviation of
0.2.11, resolved here by the real ingots - a completion, not a defect fix. One
port-side defect was found in game and fixed: the compound ingredient above
(the run is kept below).

### Red -> green (TDD, hosted)

Red first, with the census tests in and the data out (the tags at their 0.2.20
stand-ins, the alloy recipes absent): `every_alloy_tag_names_the_ports_ingot_not_a_stand_in`,
`every_carried_alloy_recipe_has_the_jars_output_and_energy` and
`every_tag_a_carried_alloy_recipe_reads_is_declared_here` failed; **104
passed, 3 failed** (run **50451681072** @ `0743325`, `unit.log` EXIT:101; e2e
skipped by `needs: ladder`). Kept attempt before it: run **50451063356** died
at `fmt` EXIT:1 (formatting applied verbatim from the log).

The first full green attempt, run **50454565208** (Groundbox), had a green
ladder (**107 passed**) and a byte-identical package, but the e2e failed at
the soularium craft: `FAIL: the alloy smelter made 0 enderio:soularium_ingot,
expected 1` (the other five alloy crafts passed with their exact FE:
59,200 / 60,800 / 59,200 / 58,400). Root cause read from the pin, not
guessed: `recipe_ingredient` refuses every object (see above); the decoder now
walks compound children. The e2e-shots and logs of that run are kept.
Final: run **50456204569**, **107 passed**, 0 failed.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404`
(the GitHub-hosted run 50455523286 was queued behind 20+ active runs and was
cancelled by this dispatch). Test branch `test/github-actions-enderio` on
`AdLf0208/ender_io` @ `653643dbf3a0b4a69e6bddcef91d67290be870ec` carried the
exact slice bytes (plus the README, which the package packs).

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **107 passed**, 0 failed, 0 warnings |
| package x2 (hosted) | `BUILD_CMP=identical`, **184,935 B**, 158 files, version inside `0.2.21` |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| package sha256 | `ba8acd795e672c7b405596a85706ced61a43ac1e7f891f615f6605446810b784` (both builds and the deployed file) |
| e2e default | `PASS: ...` + `EXIT:0` (`e2e-human.log`) |
| SELFTEST inverted | `FAIL: SELFTEST: the alloy smelter made 2 conductive alloy from 3200 FE, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game (leg AF, run 50456204569)

```
== AF: the alloy ingots smelt from their carried recipes and feed the conduit recipe ==
  enderio:pulsating_alloy_ingot: made 2 (want 2), left minecraft:iron_ingot=0 minecraft:ender_pearl=0 =0, energy 59200 (want 59200)
  enderio:redstone_alloy_ingot: made 1 (want 1), left minecraft:redstone=0 minecraft:copper_ingot=0, energy 60800 (want 60800)
  enderio:energetic_alloy_ingot: made 2 (want 2), left minecraft:redstone=0 enderio:conductive_alloy_ingot=0 minecraft:gold_ingot=0, energy 59200 (want 59200)
  enderio:vibrant_alloy_ingot: made 2 (want 2), left enderio:energetic_alloy_ingot=0 minecraft:ender_pearl=0 minecraft:glowstone_dust=0, energy 58400 (want 58400)
  enderio:soularium_ingot: made 1 (want 1), left minecraft:soul_sand=0 minecraft:gold_ingot=0 =0, energy 58400 (want 58400)
  conductive alloy: made 2, inputs left iron 0 copper 0, energy 60800
  the conduit moved the made alloy into the chest: 2
  conductive alloy taken from the chest menu into hotbar slot 0: 2
PASS: item_conduit_alloy crafted enderio:conduit x8, ingredients consumed
```

Every reading is parsed: the input/out counts are `ctl container` JSON, the
buffer is the `/enderio energy` chat line, the chest and hotbar moves are the
menu's slot reply. The six crafts spend exactly their recipe's FE (64,000
minus the quoted cost) and consume every input. The chain is the brief's
assertion: the conductive alloy the smelter made (2, from iron + copper, 3,200
FE) travels through an item conduit into a chest, is taken from the chest menu
into the hotbar, and crafts the item conduit recipe x8 with a pulsating ingot
and six binders. The AE leg (red dye) and the no-energy control smelter re-ran
green in the same run; `SELFTEST=1` inverts AF's conductive assertion first and
exits 1.

Visual: screenshots read-open 7 frame(s), sha256 d38d71efb6c7df0b0a5843abd17b2cd6f057bd102310fa1bc3b274b29260c00c c0f6ba9d398e68695953d1f31757f6738fea854b753f84c9e93a65514f7f2f1e dd789fd0adfb8092d0a25618c90f7b28e064d9cbb767e4608e17ca64508be31a 9c05f1f28043ee6a4134c1d297f5fa90da1f9556bc61559ecfe1bc7d88e5f760 757e7c64c4779ff950a965db5b3797b5774a4861297316516593bc8fc1d6f1a3 a68f179604efdff1bdc00439531c4bd6f23138fa2b649cb95ef3e12226edd957 2819a97bc49f6612b2b8d9d8703075104974977ffb916c53bc44e8cc1f3e4996, verdict recorded, PNGs deleted
CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **alloy ingot items** (8: model, definition, texture, lang, tab) | **tested** | AF crafts 6 of them; V's tier recipes craft with them; unit tag census |
| **alloy smelting recipes** (conductive, pulsating, redstone, energetic, vibrant, soularium) | **tested** | AF: exact output id/count, every input consumed, exact FE per craft; unit `every_carried_alloy_recipe_has_the_jars_output_and_energy` pins the jar's counts and energy |
| **compound ingredient** (soularium's soul sand/soil) | **tested** | AF soularium x1; the run before the fix failed on it |
| **alloy tags repointed** | **tested** | unit `every_alloy_tag_names_the_ports_ingot_not_a_stand_in`; V crafts each tier recipe with them |
| **the item conduit recipe spends the made alloy** | **tested** | AF: smelter -> conduit -> chest -> chest menu -> hotbar -> `item_conduit_alloy` x8 |
| dark_steel / end_steel recipes | **not ported** | `c:dusts/coal` needs `enderio:powdered_coal` (SAG mill, unported); end steel needs dark steel |
| alloy storage blocks, nuggets, grinding balls, gear/armour/tools | **not ported** | the rest of the alloy family |
| the smelter's menu and screen | **not ported** | unchanged gap 5 |

### Changelog (0.2.21)

> **0.2.21 - the alloy ingots.** Eight alloy ingots (conductive, pulsating,
> energetic, vibrant, redstone, dark steel, soularium, end steel) are carried
> with six of their alloy-smelting recipes (3,200-5,600 FE each), and the
> `c:ingots/*_alloy` tags now name them instead of the vanilla stand-ins, so
> the conduit tier recipes spend real alloy. The decoder now reads a NeoForge
> compound ingredient child by child (the host reads only strings and lists).
> Proven in game: every carried alloy recipe smelted its exact output for its
> exact FE, and an item conduit carried the conductive alloy the smelter made
> into the item conduit recipe. Dark steel and end steel recipes stay
> uncarried (powdered coal needs the SAG mill).

## Next slice

The alloy smelter's **menu and screen** - gap 5's remainder for the machine
already ported: upstream's `AlloySmelterMenu` (three inputs, output, capacitor)
and its screen with the progress arrow. Why it fits the tier: a menu/screen on
an existing block entity, the same `machines` shape the conduit screen (0.2.10)
and the capacitor bank proved. In-game assertion: right-click the smelter, read
`ctl screen` slots (the 4 machine slots + the player's), `ctl click-slot` an
iron and a copper ingot from the inventory into input slots 0/1, push FE with
`/enderio energy`, wait, and assert the output slot reads 2
`enderio:conductive_alloy_ingot` and a click moves them into the player
inventory; the SELFTEST inverts the output assertion. After it: the SAG mill
(which unblocks powdered coal, dark steel and end steel).

## The alloy smelter's menu and screen (0.2.22, 2026-12-19)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Gap 5's
remainder for the alloy smelter ported at 0.2.20: upstream's
`AlloySmelterMenu` and its screen. Package **0.2.22** (was 0.2.21).

Merge state measured at gate (2026-12-19): `main` entry head **0.2.20**, open
PR **#3001** (`Update enderio 0.2.21`, branch `submit/enderio-0.2.21`) - 0.2.21
is carried by that PR, so **0.2.22 is unused** on main and in any open PR. No
PR action in this slice. Gate log:
`../_shared/evidence/enderio/menu-0.2.22/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`), analysis clone
`../_shared/upstream/enderio` (gitignored, deleted after the notes):

| Fact | Citation |
|---|---|
| 3 inputs at (55,38)/(80,28)/(104,38), output at (80,79), capacitor at (8,89), player inventory at (8,126) | `content/machines/alloy/AlloySmelterMenu.java`, `addSlots` |
| progress is a float sync slot, the mode an enum sync slot | same file, `progressSlot`/`modeSlot` |
| screen 176x208, two bottom-up progress widgets at (56,56) and (104,56), energy widget, mode widget, redstone picker, IO overlay | `client/.../gui/screen/AlloySmelterScreen.java` |
| background textures `alloy_smelter_{auto,alloy,furnace}.png` | same file |

### The change

- **Content**: `data/enderio/horizon/menu/alloy_smelter.json` - the mod menu
  type `enderio:alloy_smelter`, 4 container slots (the three inputs and the
  output), 2 data slots (progress, recipe total) and the output as a take-only
  `result`.
- `src/runtime.rs`: `ALLOY_MENU`, the data-slot constants, the screen size and
  inventory origin, `ALLOY_SCREEN_SLOTS` (upstream's coordinates), the arrow
  box, `alloy_progress_fraction`, `alloy_screen_layout` and
  `alloy_write_data`, with three unit tests and compile-time screen-bounds
  invariants.
- `src/support.rs`: the container names its menu; `AlloySmelterClick` opens
  the block entity's menu on right-click (`ServerPlayer.openMenu`, both the
  empty-hand and held-item paths; sneaking passes); `AlloySmelterScreen`
  answers the `screen` layout (the four machine slots, inventory at 8/126, no
  hidden slot) and draws the progress arrow from the menu data; the smelter
  tick writes the data slots (progress, recipe total) through its tick
  payload, which the open menu's container sync sends.
- `src/lib.rs`: registers the click part on the block and the screen part on
  the block entity type.
- `tools/e2e.sh`: leg AG (menu open, 4 machine + 36 player slots, iron/copper
  clicked from the inventory into inputs 0/1, 64,000 FE pushed, output 2
  conductive alloy after exactly 3,200 FE, a click into the player inventory);
  the SELFTEST inversion moved from AF to AG.

### Recorded deviations

- **The capacitor slot is not ported** (no capacitor item family), so the menu
  has 4 container slots, not 5.
- **The screen is a subset**: the progress arrow is one horizontal `fill` bar
  drawn from the data slots, not upstream's two sprite widgets over a carried
  GUI texture; the mode widget, energy bar, redstone picker and IO overlay are
  not ported. The pin draws the plain panel, the slot frames and the labels
  (`own_background = false`, `own_labels = false`).
- **The arrow is data-driven, not a widget**: `ctl screen` asserts the slots;
  the arrow is read from the mid-craft frame.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.21 section: **107 passed** at `7ec3f5b`.
RED first, with the three new runtime tests and stub bodies: run
**50460763656** (`unit.log` `EXIT:101`) - **107 passed; 3 failed**, exactly
`the_alloy_screen_places_every_machine_slot_and_hides_none`,
`the_alloy_arrow_reads_progress_over_total_and_clamps` and
`the_alloy_menu_data_carries_progress_and_total_capped_to_the_wire`; the e2e
job was skipped by the `needs: ladder` gate. A first red attempt,
**50460390920**, died at `fmt` (two formatting diffs, applied verbatim).

Kept attempts on the way to green (all mirrored under
`../_shared/evidence/github-actions-probes/enderio/`): **50461594401** and
**50464389422** fmt (import-list and arrow-draw-chain diffs, applied verbatim);
**50465861360** one unit failed (the screen-geometry assertion double-counted
the hotbar row - corrected to the real three-row + hotbar geometry and
compile-time invariants); **50466233900** clippy (an unused `DrawContext`
import, and constant assertions moved to `const` items); **50467419231** e2e
(the conduit screen leg's documented aim flake, then AG's interact aborted
under `set -e` with the player teleported past the arena floor's edge - the
position moved onto the floor, the open now retries and quotes its reply, and
the clicks are guarded); **50469489572** e2e (AG interact aborted again, the
same old harness form). Green: **50471859464**.

### Ladder (pin `7ec3f5b`, hosted via the push-triggered `gh-slice.sh` branch)

`ROUTE_DECISION` absent (push-triggered run, GitHub-hosted). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @ `f0257dd1` carried the
exact slice bytes plus the README the package packs. Run **50471859464**
`conclusion=success`, ladder and e2e both success.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **110 passed**, 0 failed, 0 warnings |
| native-build | `EXIT:0` |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **189,388 B**, 159 files, version inside `0.2.22` |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| package sha256 | `6e436b697fcba9946e2c96092a359f11bfae13e6dd2f826ab974d66c4abf0b84` (both builds and the deployed file) |
| e2e default | `PASS: ...` + `EXIT:0` |
| SELFTEST inverted | `FAIL: SELFTEST: the alloy smelter menu read 2 conductive alloy, so the check is alive (selftest, must fail)` + `EXIT:1` |

### In game (leg AG, run 50471859464)

```
== AG: the alloy smelter's menu opens, feeds its slots and shows the craft ==
  screen: {"screen":"container","title":[{"bold":false,"color":null,"italic":false,"text":"Alloy Smelter"}],"machine":[{"slot":300,"item":null,"count":null},{"slot":301,"item":null,"count":null},{"slot":302,"item":null,"count":null},{"slot":303,"item":null,"count":null}],"menu_slots":40}
  menu slots: machine 4, player 36
  inputs: [{"slot":300,"item":"minecraft:iron_ingot","count":1},{"slot":301,"item":"minecraft:copper_ingot","count":1},{"slot":302,"item":null,"count":null}]
  alloy menu screenshot: .../alloy-ag.png
  menu output: conductive alloy 2, energy 60800
  conductive alloy in the player slot 0 after the click: 2
  conductive alloy clicked from the output into the inventory: 2
```

Every reading is parsed: the title and the 40 slots are `ctl screen` JSON, the
input/output slots are the same menu's slots after `ctl click-slot` moves, and
the buffer is the `/enderio energy` chat line. The iron and copper went from
the player's inventory into inputs 0/1 by real menu clicks, the craft made 2
`enderio:conductive_alloy_ingot` for exactly 3,200 FE (64,000 -> 60,800) and
consumed both inputs, and one more click pair moved the output into the
player's inventory (read both on the screen and in `ctl inventory`).
`SELFTEST=1` inverts the output assertion first and exits 1 naming it.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **alloy menu opens on right-click** | **tested** | AG: title `Alloy Smelter`, 4 machine + 36 player slots |
| **machine slots are the block entity's** | **tested** | AG: iron/copper clicked in from the inventory, the craft reads them |
| **output slot is take-only and crafts** | **tested** | AG: 2 conductive alloy after exactly 3,200 FE |
| **output click into the inventory** | **tested** | AG: player slot holds 2, `ctl inventory` counts 2 |
| **progress arrow** | **tested (visual)** | AG's mid-craft frame read-open: partial orange arrow over its track, data slots [progress, 3200] |
| capacitor slot / mode widget / energy bar / redstone picker / IO overlay | **not ported** | deviations above |
| menus of the other machines | **not ported** | gap 5 continues |

### Upstream defect check

No upstream defect found in this family: the slot coordinates, the inventory origin and the progress syncing are upstream's own design; the reduced widget set is a port deviation, not a defect.

### Changelog (0.2.22)

> **0.2.22 - the alloy smelter's menu and screen.** Right-clicking the smelter
> opens its menu: the three input slots and the output plus the player's
> inventory, with the output take-only. The screen places the four machine
> slots where upstream does and draws the progress arrow from the menu's data
> slots (progress and recipe total, written by the smelter's tick). Proven in
> game: an iron and a copper ingot clicked from the inventory into inputs 0/1
> crafted 2 conductive alloy for exactly 3,200 FE, and a click moved them into
> the player's inventory.

Visual: screenshots read-open 8 frame(s), sha256 a8b5441ee12649e219ce1c0bfbdb6c956bddd83f24036b3df9be8b5e8fe75b28 03099491298bd79c36a78e2e2435059a2e5aa72e767c8e5cde848f55c64fc6db 9cb804abc20ec07e1807ba5f21dc5bd35eccb5e81aef2aa3b9e25d08ef78f13d d8150a126b28b73ff01f81ce19f3691af1907f46e0ae6bbb0917a4bb5eef7aa8 c6b49c1da0027a31c6506e5a27138bb39b2258b35177ad22e069b79dd7460aa4 12671a062d1a9acefb9c998c0327ff8bbb96f3974f85d10e991b67b7703c537c f82b13f61679e30371e56ac59625896ea65cc9d9eadffa08867ab1dd306e0e26 bd0dd4b472411f2e9d54dfcc6c9b024a6b6750366420db93456504a52978042f, verdict recorded, PNGs deleted
CI: backend=github (push-triggered run 50471859464, runner ubuntu-24.04); single backend: no other backend tried for the accepted run

## Next slice

The **SAG mill**, gap 5's next machine: place it, feed it an input and FE, and
assert it grinds to its output with the exact FE spent; it unblocks
`enderio:powdered_coal` (and so dark steel and end steel). Why it fits the
tier: a second machine on the same block-entity/energy/container shape the
alloy smelter proved, now with its data-driven grinding recipes. In-game
assertion: place the SAG mill, `ctl container` an ore into its input, push
64,000 FE through the ENERGY capability, wait, and assert the output slot
reads the ground item with the input consumed and exactly the recipe's FE
spent, while a no-energy control keeps its input; then use the powdered coal
in the dark-steel alloy recipe.

## The SAG mill (0.2.23, 2026-12-19)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 5's next family: the **SAG mill**, the
second machine, which also unblocks `enderio:powdered_coal` and so the dark
steel alloy recipe. Package **0.2.23** (was 0.2.22).

Merge state measured at gate (2026-12-19): registry `main` entry head **0.2.20**,
open PR **#3001** (`Update enderio 0.2.22`, branch `submit/enderio-0.2.21`) - so
**0.2.23 is unused** on main and in the open PR. No PR action in this slice.
Gate log: `../_shared/evidence/enderio/sag-0.2.23/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone
`/tmp/opencode/enderio-sag/upstream`, deleted after the notes):

| Fact | Citation |
|---|---|
| 64,000 uI capacity, 20 uI/t usage | `config/machines/common/EnergyConfig.java:102-105` (`sagMill` row) |
| One input, four outputs, a grinding-ball slot and a capacitor; energy in only | `content/machines/sag_mill/SagMillBlockEntity.java` (`createInventoryLayout`, `EnergyIOMode.Input`) |
| The recipe matches one input ingredient; each craft costs `energy x grindingBall.powerUse()` | `SagMillingRecipe.java` (`matches`, `getEnergyCost`) |
| Outputs roll once per task: one pass at `outputCount` 1.0 without a ball, then each present output at `chance x chanceMult`; the outputs are cached and tried against the four output slots before the input is consumed | `SagMillingRecipe.craft`; `foundation/task/CraftingMachineTask.tick` (`placeOutputs` then `consumeInputs`) |
| The carried recipes all cost 2,400 FE; coal -> 1 powdered coal (guaranteed) + 10 % extra + 10 % optional sulfur | the jar's `data/enderio/recipe/sag_milling/*.json` |
| Dark steel: iron 1 + c:dusts/coal 1 + c:obsidians 1 -> 2 ingots, 3,200 FE | the jar's `data/enderio/recipe/alloy_smelting/dark_steel_ingot.json` |
| A machine faces the placer's opposite | `foundation/block/MachineBlock.java:37-53` |

### The change

- `src/runtime.rs`: shared renames as the SAG mill reuses the machine concepts -
  `alloy_tick` -> `machine_tick`, `AlloyTick` -> `MachineTick`, `AlloySlot` ->
  `MachineSlot`, `ALLOY_STACK_LIMIT` -> `MACHINE_STACK_LIMIT` (behaviour
  unchanged; the alloy tests assert the same values). New: `SAG_*` constants
  (input 0, four outputs 1..5, 64,000 FE, 20 FE/t, the `enderio:sag_milling`
  type, the saved keys), `SagOutput`, `SagRecipe` (+ `accepts`), `sag_matches`,
  `sag_craft` (the draw sequence above, from a scripted `draw` so the game's
  random stream stays vanilla's) and `sag_output_slot` (first empty or matching
  slot with room).
- `src/support.rs`: `ingredient_texts` extracted from the alloy decoder (both
  machines read ingredient entries the same way). `enderio:sag_mill`, its 5-slot
  container (input + four outputs, every face reaching all), its 64,000 FE
  input-only buffer, the placement-facing part, the ticking part and
  `sag_mill_tick` (match -> spend -> roll at completion -> place all outputs or
  wait -> consume one input); `sag_recipe_from_json` reads energy, the input
  ingredient and each output's item/tag, count and chance.
- `src/lib.rs`: the block entity type, container, energy, facing part, ticking
  part and the `enderio:sag_milling` recipe type + raw serializer.
- Content: the `enderio:sag_mill` block (stone template, 2.5/8.0, `facing`), its
  blockstate/model/item definition, the carried front texture, lang, self-drop
  loot, creative tab; `enderio:powdered_coal` (gunpowder template, carried
  texture/model), the `c:dusts/coal`, `c:obsidians` and `c:stones` tags, the
  carried `sag_milling/{coal,stone}.json` and `alloy_smelting/dark_steel_ingot.json`.

### Recorded deviations

- **The grinding-ball slot and its bonuses are not ported** (no grinding-ball
  item family): the port rolls the no-ball case (one pass, chance multiplier
  1.0), which is upstream's behaviour with an empty ball slot. The `bonus`
  field is read nowhere for the same reason.
- **The capacitor slot is not ported** (as on the smelter): no upgrades.
- **The menu and screen are not ported**: `ctl container` and `/enderio energy`
  are the readout (upstream `SagMillMenu`/`SagMillScreen` are later work).
- **The `powered` block state is not ported** (as on the smelter): the model is
  the inactive front; the active front texture is not carried.
- **The output roll happens at completion, not at task start**: a craft retried
  because the outputs are full re-rolls, where upstream caches the roll. The
  e2e's rig has empty outputs, so the observable result is the same.
- **The SAG mill's own crafting recipe is not carried**: it needs
  `enderio:void_chassis` and `c:gears/iron`, which this port does not have.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.22 section: **110 passed** at `7ec3f5b`. RED
first with the three new rule tests in and their bodies stubbed (`sag_matches`
false, `sag_craft` empty, `sag_output_slot` None), hosted (run **50480051619**,
`unit.log` `EXIT:101`): **114 passed; 3 failed** - exactly
`a_sag_recipe_matches_only_its_input_items`,
`sag_crafting_consumes_the_gate_draw_and_rolls_each_present_output` and
`a_sag_output_takes_the_first_empty_or_matching_slot_with_room`; the e2e job was
skipped by the `needs: ladder` gate. Two kept attempts precede it: run
**50477541066** died at `fmt` `EXIT:1` (rustfmt diffs applied verbatim), and run
**50479372633** did not compile (`E0599` `HashSet::first` - the ingredient set
is unordered, now sorted before one member is taken).

Green: run **50480520706** - **117 passed**, 0 failed - and the accepted run
**50487814064** on the README-synced branch (same source bytes; the package
packs the author repo's README, so the first accepted package was re-cut after
committing the updated README to the test branch). Run 50487814064's first
attempt was red at a pre-existing AA aim flake (`no face of block [24,100,-6]
is visible from here`), and its failed e2e job was rerun on the same bytes:
attempt 2 is green.

### Ladder (pin `7ec3f5b`, hosted, push-triggered run 50487814064)

`ROUTE_DECISION` absent for the accepted run: the explicit dispatch was
refused at admission (`ROUTE_BACKEND=github kind=full`;
`ROUTE_ADMISSION backend=github allowed=no reason=queue-backlog (running 17/20
queued 34 >= 20)`), so the branch push's own run was watched. One earlier
dispatch had already been refused the same way. Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`e7bc8c1692b312b472da5f89acbf735f5420d767` (the README commit on top of the
exact slice bytes at `9c5286d9`) carried the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **117 passed**, 0 failed, 0 warnings |
| native-build | `EXIT:0` |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **201,026 B**, version inside `0.2.23`, no `Cargo.lock` packed |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| package sha256 | `d004f2974f5bf1561bc1c3aea185f9f405d85ae9fc313e76e1261031be6f4ed5` (both builds and the deployed file) |
| e2e default (control + A-AH + F same run) | `PASS: ...` + `EXIT:0` |
| SELFTEST inverted | `FAIL: SELFTEST: the SAG mill ground 1 powdered coal, so the check is alive (selftest, must fail)` + `EXIT:1` |

### In game at this pin (run 50487814064, leg AH)

```
== AH: the SAG mill grinds from FE and its powdered coal feeds the dark steel recipe ==
  SAG mill state: enderio:sag_mill[facing=north]
  fed slots: [{"item":"minecraft:coal","count":1}]
  ground: powdered coal 2; energy 64000 -> 61600; coal left 0
  powdered coal carried into the smelter: 2
  dark steel 2; smelter energy 60800; iron 0 obsidian 0
  stone ground: cobblestone 1; energy 61600 -> 59200
  no-energy control after 140 ticks: powdered coal 0, coal 1
```

Every reading is parsed: the fed/output counts are `ctl container` JSON and the
buffers are the `/enderio energy` chat line. The coal grind spent exactly
2,400 FE (64,000 -> 61,600) and consumed its coal - the first run read 1
powdered coal, this one 2 (the 10 % bonus output), so the assertion is the
guaranteed `>= 1`; the stone grind made exactly one cobblestone (the stone
recipe has no chance outputs) for exactly 2,400 FE more; the no-energy mill kept
its coal. The ground powdered coal was carried by the item conduit into the
smelter holding iron + obsidian, which then made 2 dark steel ingots for
exactly 3,200 FE with both inputs consumed - so the `c:dusts/coal` tag names the
port's powdered coal and the carried dark steel recipe runs off the SAG mill's
output. The control mill and the no-energy phases would fail if the machine
crafted without FE; `SELFTEST=1` inverts the powdered-coal assertion after
every earlier leg and exits 1 naming it.

Visual: screenshots read-open 9 frame(s), sha256 c9e5afe6..., 555acb21..., 1bb8f0c9..., 4c1890b7..., efae5a08..., 2b2a8b4c..., e3447efe..., 6f040495..., 0f369876..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_BACKEND=github kind=full; dispatch admission refused at queue backlog, so the push-triggered run 50487814064 was accepted - attempt 1 flaked at leg AA's aim and the failed e2e job was rerun on the same bytes); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **SAG mill block/item, one input + four outputs, 64,000 FE input-only buffer** (this slice) | **tested** | AH: placed, fed, 64,000 pushed and read back 61,600 after one craft; unit `the_sag_mill_declaration_is_upstreams` |
| **sag_milling recipe match and craft** (input ingredient, exact FE, guaranteed + chance outputs) | **tested** | AH: coal -> powdered coal for exactly 2,400 FE; unit `a_sag_recipe_matches_only_its_input_items`, `sag_crafting_consumes_the_gate_draw_and_rolls_each_present_output` |
| **output slots** (first empty or matching with room, all four) | **tested** | unit `a_sag_output_takes_the_first_empty_or_matching_slot_with_room` |
| **per-tick FE spend and capacity** | **tested** | unit `the_sag_mill_spends_its_usage_until_the_recipe_is_done`; AH 64,000 -> 61,600 -> 59,200 |
| **no-energy control** | **tested** | AH: 140 ticks, powdered coal 0, coal kept |
| **powdered coal item + c:dusts/coal tag + dark steel recipe** | **tested** | AH: the conduit-carried powdered coal smelted 2 dark steel for 3,200 FE; unit `the_dark_steel_recipe_reads_the_ports_powdered_coal`; support `every_carried_alloy_recipe_has_the_jars_output_and_energy` (7 files) |
| **carried sag recipes** (coal, stone) | **tested** | AH crafts both; support `every_carried_sag_recipe_is_the_jars_and_its_input_resolves` |
| grinding balls, their bonuses and durability | **not ported** | deviation above; the no-ball path is upstream's |
| the SAG mill's menu and screen, capacitor slot, `powered` state | **not ported** | deviations above |
| the SAG mill's own crafting recipe | **not ported** | needs `enderio:void_chassis` + `c:gears/iron` |
| the rest of the sag_milling family (modded ores, dusts, plant matter) | **not carried** | their input/output items are not in this port |

### Upstream defect check

No upstream defect found in this family: the one-input match, the per-tick
usage, the 2,400 FE recipe cost, the chance roll and the place-before-consume
order are upstream's own rules and are ported as written (the roll-at-completion
timing is a recorded deviation, not a defect fix).

### Changelog (0.2.23)

> **0.2.23 - the SAG mill.** The second machine: one input and four output
> slots, a 64,000 FE buffer that only takes energy, and the
> `enderio:sag_milling` recipe type over the carried data files. It grinds for
> exactly a recipe's FE at 20 FE per tick (coal -> powdered coal for 2,400 FE,
> stone -> cobblestone), always dropping guaranteed outputs and rolling each
> further output's chance from the level's own random stream. The carried
> `enderio:powdered_coal` is `c:dusts/coal`'s member, so the carried dark steel
> alloy recipe now smelts (iron + powdered coal + obsidian -> 2 ingots). Not
> ported: grinding balls, the capacitor slot, the menu and screen, the
> `powered` state. Package: **201,026 B**, sha256
> `d004f2974f5bf1561bc1c3aea185f9f405d85ae9fc313e76e1261031be6f4ed5`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The SAG mill's **menu and screen** - gap 5's remainder for the machine just
ported, the same shape the alloy smelter's menu (0.2.22) proved: upstream's
`SagMillMenu` (one input, four outputs, grinding ball, capacitor) and its screen
with the progress arrow and grinding-ball durability widget. Why it fits the
tier: a menu/screen on an existing block entity, `machines` work under the same
`deep` row, and the alloy menu is the pattern. In-game assertion: right-click
the SAG mill, read `ctl screen` slots, click a coal from the inventory into the
input, push FE with `/enderio energy`, wait, and assert the output slot reads
the ground powdered coal while the progress data slot advances; the SELFTEST
inverts the output assertion. After it: the grinding ball, then the Stirling
generator (gap 5 continues).

## The SAG mill's menu and screen (0.2.24, 2026-12-19)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 5's remainder for the SAG mill: its
**menu and screen**, the same shape the alloy smelter's (0.2.22) proved.
Package **0.2.24** (was 0.2.23).

Merge state measured at gate (2026-12-19): registry `main` entry head
**0.2.23**, no open enderio PR - so **0.2.24 is unused**. Gate log:
`../_shared/evidence/enderio-sag-menu-0.2.24/gate.log`. No PR action in this
slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

Upstream `SagMillMenu`/`SagMillScreen` (EnderIO v8.2.12-beta), as the
constants' docs record it:

| Fact | Citation |
|---|---|
| The mill's block opens menu type `enderio:sag_mill` on use (`MachineBlock.useWithoutItem`); the menu has the five machine slots (input 0, outputs 1-4) plus the player's 36 | `SagMillMenu`; `EIOMenus.SAG_MILL`; `SAG_MENU` |
| Slot layout: input (80, 28); outputs (49, 75), (70, 75), (91, 75), (112, 75); grinding ball (122, 39); capacitor (8, 89); player inventory origin (8, 126) | `SagMillMenu.addSlots`; `SAG_SCREEN_SLOTS`, `SAG_SCREEN_INVENTORY_X/Y` |
| The screen is 176 x 208 with a **top-down** progress widget 16 x 24 at (80, 47), fed by the menu's data: consumed FE and the recipe's total FE | `SagMillScreen`; `SAG_ARROW`, `SAG_DATA_PROGRESS/TOTAL` |
| Vanilla menu data crosses as 16-bit values, so the write is capped at `i16::MAX` | `SAG_DATA_SLOTS`; `write_menu_data` |

### The change

- `src/runtime.rs`: `SAG_MENU`, `SAG_DATA_PROGRESS` (0) / `SAG_DATA_TOTAL` (1) /
  `SAG_DATA_SLOTS` (2), `SAG_SCREEN_WIDTH/HEIGHT` (176/208),
  `SAG_SCREEN_INVENTORY_X/Y` (8/126), `SAG_SCREEN_SLOTS` (the five positions
  above), `SAG_ARROW` ([80, 47, 16, 24]); `progress_fraction` shared with the
  alloy arrow, `sag_progress_fraction`, `write_menu_data` (16-bit cap, answers
  whether it changed), `sag_write_data` and `sag_screen_layout` (every machine
  slot placed, none hidden). Three new tests: the arrow fraction and its
  clamps, the data write and its wire cap, and the screen layout.
- `src/support.rs`: `SagMillClick` (`use_item_on` + `use_without_item` ->
  `open_machine_menu`, sneaking passes) and `SagMillScreen` (`screen` returns
  the layout for `enderio:sag_mill`; `screen_draw` fills the top-down bar from
  the data slots). `sag_mill_tick` writes `step.progress` and the recipe's
  energy into `event.entity.data` each tick through `sag_write_data`.
  `the_sag_mill_declaration_is_upstreams` now also asserts the container's
  menu.
- `src/lib.rs`: the click part and the screen part registered on the SAG
  mill's block key (the container already declared `menu: Some(SAG_MENU)`).
- Content: `data/enderio/horizon/menu/sag_mill.json` (5 slots, 2 data slots,
  results 1-4).
- `tools/e2e.sh`: leg AI (below) and the SELFTEST relocation to AI.
- `README.md`: the SAG mill's menu and screen line.

### Recorded deviations

- **The grinding-ball slot and its durability widget are not ported** (no
  grinding-ball item family), and **the capacitor slot and its energy bar are
  not ported** (as on the smelter): the menu shows the five machine slots and
  the player's 36.
- **The progress bar is a plain filled rectangle** in the arrow's box, not
  upstream's GUI texture; the activity indicator, redstone picker and IO
  overlay are not drawn (the same subset as the smelter's screen).
- **`ctl screen` exposes no data slots**, so the mid-craft advance of the
  progress data is checked by the read-open screenshot (the partial bar) and by
  the unit test of the write, not by a parsed data-slot read.

### Red → green (TDD, hosted)

Baseline quoted from the 0.2.23 section: **117 passed** at `7ec3f5b`. RED
first, with the three new rule bodies stubbed, hosted (run **50495048565**,
`unit.log` `EXIT:101`): **117 passed; 3 failed** - exactly
`the_sag_arrow_reads_progress_over_total_and_clamps`,
`the_sag_menu_data_carries_progress_and_total_capped_to_the_wire` and
`the_sag_screen_places_every_machine_slot_and_hides_none`; the e2e job was
skipped by the `needs: ladder` gate. Kept attempts before the green:

- run **50498106011**: red at `fmt` `EXIT:1` (rustfmt diffs applied verbatim).
- run **50499193101**: ladder red at `unit.log` `EXIT:101`, **119 passed; 1
  failed** - the pre-existing `the_sag_mill_declaration_is_upstreams` still
  asserted "the SAG menu is a later family"; it now asserts the declared menu.
- run **50500315124**: ladder green (**120 passed**), package built and
  deployed, e2e **FAIL: the SAG mill menu did not open after 4 attempts** -
  every `ctl interact 56 100 8` answered `block [56, 100, 8] is 11.1 blocks
  away, out of reach (5.0)` and then 39.9: the leg teleported the player to
  z 10.5, outside the arena floor (z -8..8 at y 99), so it fell. Harness fix
  only: the teleport is z 6.5, inside the floor (`tools/` is not packed, so
  the package bytes did not change).

Green: run **50528721822** - **120 passed, 0 failed**; e2e `PASS` + `EXIT:0`;
SELFTEST `EXIT:1` (below).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (GH
active 0/20, GH core 99%); run **50528721822** `conclusion=success`. Test
branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`a676a0fbcf26128bdbe0051e63c8db5a90838468` carried the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **120 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **202,420 B**, version inside `0.2.24`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `5761c4c21ade81e68018b4481765b7d0ed384817009d9b1c241316cec7dbc78d` (both builds and the deployed file) |
| e2e default (control + A-AI + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`) |
| SELFTEST inverted | `FAIL: SELFTEST: the SAG mill menu read 1 powdered coal, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50528721822, leg AI)

```
== AI: the SAG mill's menu opens, feeds its input and shows the grind ==
  screen: {"screen":"container","title":[...,{"text":"SAG Mill"}],"machine":[{"slot":300,...},{"slot":301,...},{"slot":302,...},{"slot":303,...},{"slot":304,...}],"menu_slots":41}
  menu slots: machine 5, player 36
  input: [{"slot":300,"item":"minecraft:coal","count":1}]
  SAG menu screenshot: .../sag-ai.png
  menu output: powdered coal 1, energy 64000 -> 61600, input left 0
  powdered coal in the player slot 0 after the click: 1
  powdered coal clicked from the output into the inventory: 1
```

A right-click opened the 41-slot menu (5 machine slots 300-304 + the player's
36); a real `ctl click-slot` moved a coal from the player inventory into input
0; a pushed 64,000 FE ground it for exactly 2,400 FE (61,600 left), producing
powdered coal and consuming the coal; the output clicked back into the player's
inventory (slot 0) and the inventory count matches. Every reading is parsed
(`ctl screen` JSON and the `/enderio energy` chat line); the mid-craft frame
`sag-ai.png` was read open - title "SAG Mill", coal in the input, four empty
outputs, the top-down bar partially filled - agreeing with the parsed slots,
and the bar's data encoding is unit-tested. `SELFTEST=1` inverts the
powdered-coal assertion after every earlier leg and exits 1 naming it.

Visual: screenshots read-open 10 frame(s), sha256 84dc4572..., 61960192..., a98b0a5e..., f65373f2..., f8ecf79e..., f6ad89e2..., afff651f..., 5036947c..., 0c3bf506..., 8711b481..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **SAG mill menu** (right-click open, 5 machine + 36 player slots, input/output clicks) | **tested** | AI: menu opened with 41 slots, coal clicked into input 0, output clicked into the player's inventory |
| **SAG mill screen** (layout, top-down progress bar from the data slots) | **tested** | `sag-ai.png` read open (partial bar mid-craft); unit `the_sag_arrow_reads_progress_over_total_and_clamps`, `the_sag_menu_data_carries_progress_and_total_capped_to_the_wire`, `the_sag_screen_places_every_machine_slot_and_hides_none`; support `the_sag_mill_declaration_is_upstreams` |
| **the grind itself** (match, exact FE, outputs, consume) | **tested** | AI: 2,400 FE spent, powdered coal out, coal consumed; AH (previous section) |
| grinding-ball slot, its bonuses and durability widget; capacitor slot and energy bar | **not ported** | deviations above (no grinding-ball or capacitor item family) |
| the SAG mill's own crafting recipe | **not ported** | needs `enderio:void_chassis` + `c:gears/iron` |
| the rest of the sag_milling family (modded ores, dusts, plant matter) | **not carried** | their input/output items are not in this port |

### Changelog (0.2.24)

> **0.2.24 - the SAG mill's menu and screen.** Right-clicking the SAG mill
> opens its menu: the input, the four output slots and the player's 36
> (41 slots), under menu type `enderio:sag_mill` with two data slots (FE
> consumed, recipe total). The screen places the five machine slots where
> upstream does and draws a top-down progress bar from the data slots (the
> grinding-ball and capacitor slots are not ported - no such item family).
> Proven in game: a coal clicked from the inventory into input 0 ground to
> powdered coal for exactly 2,400 FE from a pushed 64,000 FE buffer (61,600
> left), and the output clicked back into the player's inventory; the
> inverted SELFTEST fails naming the ground coal. Package: **202,420 B**,
> sha256 `5761c4c21ade81e68018b4481765b7d0ed384817009d9b1c241316cec7dbc78d`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The SAG mill's **grinding ball**: the slot the menu already reserves upstream
and the bonus family it drives. Why it fits the tier: the menu/machine shape
is ported; the ball is one more item family plus its power-use and
chance-multiplier reads in `sag_craft`/`machine_tick` (grinding-ball
durability in the block entity). In-game assertion: give a grinding ball,
click it into the ball slot through the SAG menu, grind one coal, and assert
the FE spent is the recipe cost times the ball's power-use factor and the
guaranteed output plus the ball's chance multiplier, with the ball's
durability decreased by exactly one craft; a no-ball control spends the plain
recipe cost. After it: the Stirling generator (gap 5 continues).

## The SAG mill's grinding ball (0.2.25, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). The SAG mill's **grinding ball**: the ball
slot the menu reserves upstream, the eight carried ball items, their power-use,
output and chance multipliers, their durability, and the screen's ball slot.
Package **0.2.25** (was 0.2.24).

Merge state measured at gate (2026-12-19): registry `main` entry head
**0.2.24** (`kind = "native-mod"`, owners `["AdLf0208"]`), no open enderio PR -
so **0.2.25 is unused**. No PR action in this slice; the orchestrator
publishes. Gate log: `../_shared/evidence/enderio/grindingball-0.2.25/`
(the licence/dispatch gate lines below).

Gate commands (both exit 0, before any edit):

| Command | Line |
|---|---|
| `python3 var/autopilot/licence-gate.py enderio` | `enderio: Unlicense  status=ported -> dispatchable` |
| `python3 var/autopilot/dispatch-gate.py enderio` | `enderio: registry -> OURS on main (status=ported): publish an Update, never an Add` |

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone
`/tmp/opencode/enderio-grinding/upstream`, deleted after the findings), plus
the jar's `data/enderio/data_maps/item/grinding_ball.json`:

| Fact | Citation |
|---|---|
| A grinding ball is item data: `OutputMultiplier`, `BonusMultiplier`, `PowerUse`, `Durability`; the jar declares 8 Ender IO balls plus vanilla flint (e.g. dark steel 1.35 / 2.0 / 0.7 / 125,000; flint 1.2 / 1.25 / 0.85 / 24,000) | `GrindingBallData.java`; the jar's data map file |
| The craft's FE cost is `(int) (energy * powerUse)`, the recipe's own cost (2,400) scaled - always, whatever the bonus type | `SagMillingRecipe.getEnergyCost(GrindingBallData)` |
| The roll runs `outputMultiplier` passes when the bonus multiplies, else one; each present output drops when a draw beats `chance * bonusMultiplier` when the bonus rolls chances, else the plain chance | `SagMillingRecipe.craft` |
| `BonusType`: `none`, `multiply_output` (the codec default), `chance_only`; `useGrindingBall()` is true for the last two (the ball is claimed and worn only then) | `SagMillingRecipe.BonusType` |
| The ball is claimed from its slot at a craft's **end** (`consumeInputs`), when no ball is loaded, resetting its wear; the task's cost was already fixed at its start, so the **first** craft with a ball in the slot pays the plain cost | `SagMillBlockEntity.createTask().consumeInputs`; `PoweredCraftingMachineTask.makeProgress` |
| The loaded ball wears by the FE each tick spent (`grindingBallDamage += energyConsumed`), back to identity at its durability | `SagMillBlockEntity.createTask().makeProgress` |
| The ball slot is the machine slot after the input and four outputs (menu slot at 122, 39); the loaded ball and its wear save as `GrindingBal` / `GrindingBallDamage` | `SagMillMenu.addSlots`; `SagMillBlockEntity.saveAdditional` |

### The change

- `src/runtime.rs`: `GrindingBall` + `GRINDING_BALLS` (the jar's whole data
  map, flint included) + `grinding_ball(id)`; `SagBonus` (`named`,
  `multiplies`, `chances`, `uses_ball`) and `SagRecipe.bonus`;
  `sag_energy_cost(energy, ball)` (the truncated f32 product, upstream's int
  cast); `sag_craft(recipe, ball, draw)` now takes the ball; `BallWear`
  (`remaining_fraction`, `wear`), `claim_ball`, `ball_line`;
  `SAG_GRINDING_BALL_SLOT` (5), `SAG_SLOTS` 6, the ball's screen position
  `[122, 39]`, `SAG_TOTAL_KEY` and the ball's saved keys `SAG_BALL_KEY`
  (`GrindingBal`, upstream's typo kept) / `SAG_BALL_DAMAGE_KEY`.
- `src/support.rs`: the container is 6 machine slots (the four outputs only
  are outputs); `read_ball`/`write_ball` save the loaded ball; the tick keeps
  the craft's effective total (`SAG_TOTAL_KEY`) so a ball can never change a
  running craft's remaining cost, wears the loaded ball by the FE spent (bonus
  types that use it), claims one ball at a craft's end, and rolls with the
  ball the craft started with; `sag_recipe_from_json` reads `bonus`;
  `/enderio info <machine>` now answers a machine (`Machine:`, `Energy:`
  and the ball line) where it used to say `No conduit there.`
- Content: `data/enderio/horizon/menu/sag_mill.json` slots 5 -> 6; the eight
  ball items (declaration, upstream model/texture under the Unlicense, item
  definition, lang, creative tab) and their eight shaped recipes (1.21.1
  `{"tag": …}` keys rewritten to 26.3's `"#tag"` strings - the first run
  proved the old shape crafts nothing); `sag_milling/sugar_canes.json`.
- `tools/craft_tier.py`: the eight `ball_<alloy>` cases. `tools/e2e.sh`: leg
  AJ, the AI menu slot count 5 -> 6, and the SELFTEST comment corrected (AI's
  inversion precedes AJ's).
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.25).

### Recorded deviations

- **The screen's ball slot is drawn but has no durability widget**: the ball
  slot is placed where upstream puts it, and the wear reads through
  `/enderio info` instead of the GUI's `grinding_ball_durability` texture.
- **The capacitor slot and energy bar are not ported** (as on the smelter).
- **The ball's own tooltip lines are not carried** (the data-map tooltips are
  client UI of the filter/tooltip family).
- **A ball's data lives on the item id in a runtime table**, not in an item
  data map: the pin has no data-map API, so the jar's file is transcribed
  into `GRINDING_BALLS` and asserted entry by entry.
- **The output roll happens at completion**, so a craft retried because the
  outputs are full re-rolls (the previous section's deviation, unchanged).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.24 section: **120 passed** at `7ec3f5b`. RED
first, with the eight new rule tests in and their bodies stubbed
(`grinding_ball` None, the cost plain, `wear` false, `claim_ball` a no-op,
`ball_line` empty, and `sag_craft` ignoring the ball), hosted (run
**50543506374**, `unit.log` `EXIT:101`): **120 passed; 8 failed** - exactly
`the_grinding_ball_table_is_the_jars_data_map`,
`the_energy_cost_is_the_recipes_times_the_balls_power_use`,
`a_sag_ball_multiplies_the_output_passes`,
`a_sag_ball_multiplies_each_outputs_chance`,
`a_balls_bonus_type_decides_whether_it_applies`,
`a_ball_wears_by_the_fe_it_spends_and_breaks_at_its_durability`,
`a_craft_claims_one_ball_only_when_none_is_loaded` and
`the_ball_line_names_the_loaded_ball_and_its_wear`; the e2e job was skipped by
the `needs: ladder` gate. Kept attempts before it: run **50541825058** died at
`fmt` `EXIT:1`; run **50542324842** did not compile (`E0063` a test
`SagRecipe` literal missing `bonus`); run **50542802594** was red on five of
the eight because the first red commit already carried the real `sag_craft`
multiplier (the TDD slip: it was stubbed and the red re-run before any
green); run **50544947914** died at `fmt` `EXIT:1` again.
Green: **130 passed, 0 failed** (run **50562659322**).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full run=50562659322
runner_label=ubuntu-24.04` (GH active 18/20, GH core 82%). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`c23f8ceeaccbe0d810f7d9d4c090cfc7c261326a` carried the exact slice bytes
(`run.json` head sha).

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **130 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **228,645 B**, version inside `0.2.25`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `da80f6a3a5bdbf90758b1fbe5c8765f44081b89cfb03c33a14d8c81690b2c452` (both builds and the deployed file) |
| e2e default (control + A-AJ + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 11 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the SAG mill menu read 1 powdered coal, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

Kept e2e attempts before the green: run **50547378928** (ladder green,
package built) failed at `ball_conductive_alloy: ingredients were not
consumed` - the carried 1.21.1 recipe key shape; run **50550416402** failed at
`the balled grind left 61600 FE, expected 62320` - the harness asserted the
ball's discount on the first craft, while upstream claims the ball at a
craft's end (the assertion was corrected to the upstream sequence: first
craft plain, second 1,680); its first attempt also hit the pre-existing
conduit-screen aim flake at leg U, and the failed e2e job was rerun on the
same bytes; run **50561106458** failed at `the sugar crafts left 51520 FE,
expected 49840` - the sugar loop broke early when one craft rolled more than
its baseline (fixed to a +4 delta per craft).

### In game at this pin (run 50562659322, leg AJ)

```
== AJ: a grinding ball scales the cost, the chances and wears by the craft ==
  grinding balls clicked into slot 305: 24
  first grind (ball claimed at its end): powdered coal 2; energy 64000 -> 61600; balls left 23
  second grind with the ball: powdered coal 3; energy 61600 -> 59920
  Machine: enderio:sag_mill
  Grinding ball: enderio:dark_steel_grinding_ball worn 1680/125000 (123320 FE left)
  no-ball control: powdered coal 1; energy 64000 -> 61600
  sugar after craft 1: 4 (was 0, >= 4)
  sugar after craft 2: 12 (was 4, >= 8)
  sugar after craft 3: 16 (was 12, >= 16)
  sugar after craft 4: 20 (was 16, >= 20)
  sugar after craft 5: 24 (was 20, >= 24)
  sugar after craft 6: 28 (was 24, >= 28)
  Grinding ball: enderio:dark_steel_grinding_ball worn 11760/125000 (113240 FE left)
```

The accepted log is
`../_shared/evidence/enderio/grindingball-0.2.25/e2e-hosted-50562659322.log`.

Every reading is parsed: the menu slots and ball counts are `ctl screen`
JSON, the ball counts `ctl container`, the energy the `/enderio energy` chat
line, and the ball line the `/enderio info` chat reply. The first grind spends
the plain 2,400 (the ball is claimed at the craft's end, upstream's order)
and the second exactly 1,680 = 2,400 x 0.7, wearing the ball 1,680 of its
125,000; the no-ball control spends 2,400; the six sugar-cane crafts each
cost 1,680 and yield at least 4 sugar because the 2.0 chance multiplier turns
the two 0.5 outputs into certain drops. `SELFTEST=1` inverts AI's earlier
assertion (which precedes AJ) and exits 1 naming it.

Visual: screenshots read-open 11 frame(s), sha256 550392eb..., ab5b797f..., 5b31a51a..., 44cb1222..., 565c6272..., b530e674..., b5211e48..., 1a9e139b..., 848b5490..., 78438117..., e208bc01..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full run=50562659322 runner_label=ubuntu-24.04); single backend: no other backend tried

The 11 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50562659322/`, read-open against each
leg's parsed assertions, then deleted with the sha256 manifest and verdict
kept): `sag-aj.png` shows the SAG menu with 23 balls in the ball slot, an
output of powdered coal, `Energy: 59920/64000 FE` and the wear line -
agreeing with AJ; `sag-ai.png` the mid-craft menu bar; `sag-ah.png` the mill
front with 59,200 FE; `alloy-ag.png` the smelter menu mid-craft; and the
conduit, bank, tank, facade and screen frames agree with their legs.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **grinding-ball data map** (9 entries, jar values) | **tested** | unit `the_grinding_ball_table_is_the_jars_data_map`; support `every_carried_grinding_ball_recipe_makes_a_declared_ball` |
| **power-use on the craft cost** | **tested** | unit `the_energy_cost_is_the_recipes_times_the_balls_power_use` (1,680 / 840 / 2,712 and 84 ticks); AJ second grind 61,600 -> 59,920 |
| **output-pass and chance multipliers, bonus types** | **tested** | unit `a_sag_ball_multiplies_the_output_passes`, `a_sag_ball_multiplies_each_outputs_chance`, `a_balls_bonus_type_decides_whether_it_applies`; AJ six sugar-cane crafts >= 4 each |
| **durability and wear** | **tested** | unit `a_ball_wears_by_the_fe_it_spends_and_breaks_at_its_durability`; AJ info line `worn 1680/125000 (123320 FE left)` |
| **claim at a craft's end / saved ball** | **tested** | unit `a_craft_claims_one_ball_only_when_none_is_loaded`; AJ first grind claims (24 -> 23), second uses it; support `the_saved_grinding_ball_round_trips_and_a_damaged_id_reads_as_none` |
| **the eight ball recipes** | **tested** | AJ `craft_tier.py ball_<alloy>` x8, 24 balls each with ingredients consumed |
| **menu/screen ball slot** | **tested** | AJ menu slot 305 click; AI `menu slots: machine 6`; frame `sag-aj.png` |
| the durability widget, capacitor slot/energy bar, ball tooltips | **not ported** | deviations above |
| the rest of the sag_milling family (modded ores, dusts, plant matter) | **not carried** | their input/output items are not in this port |

### Upstream defect check

No upstream defect found in this family: the cost scaling, the pass and
chance multipliers, the end-of-craft claim and the wear are upstream's own
rules, ported as written. The 1.21.1 recipe key shape in the carried files is
a version-shape issue (fixed here to 26.3's strings), not an upstream defect.

### Changelog (0.2.25)

> **0.2.25 - the SAG mill's grinding ball.** The ball slot is the mill's sixth
> machine slot, and eight carried grinding-ball items (plus vanilla flint) ride
> the jar's own data map: a loaded ball scales the craft's FE cost by its power
> use, rolls its output passes and each output's chance by its multipliers
> (per the recipe's bonus type), and wears by the FE spent until its durability
> is gone. A ball is claimed at a craft's end, as upstream, so the first craft
> after loading one pays the plain cost. `/enderio info <machine>` now reads a
> machine's energy and ball back. Proven in game: 24 dark steel balls clicked
> through the menu into the ball slot, the first coal grind 2,400 FE and the
> second exactly 1,680, the info line `worn 1680/125000 (123320 FE left)`, a
> no-ball control at 2,400, and six sugar-cane crafts each yielding the 4 sugar
> the 2.0 chance multiplier guarantees.

## Next slice

The **Stirling generator** - gap 5 continues, the next machine family: a
generator that turns a burnable fuel into FE, filling its buffer and pushing to
neighbours. Why it fits the tier: a block entity + energy buffer + tick on the
same `machines` shape the smelter and mill proved. In-game assertion: place the
generator beside the capacitor bank, put a coal in it through `ctl container`,
and assert the bank's `/enderio energy` line rises by exactly the jar's
per-tick generation until the coal is consumed, while a generator with no fuel
generates nothing.

## The Stirling generator (0.2.26, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 5 continues: the **Stirling generator**,
the third machine - a fuel slot, a 64,000 FE output-only buffer, and a tick that
burns furnace fuel into the buffer and pushes it into the energy handlers beside
it. Package **0.2.26** (was 0.2.25).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.25** (`kind = "native-mod"`, owners `["AdLf0208"]`), no open enderio PR -
so **0.2.26 is unused**. No PR action in this slice; the orchestrator publishes.

Gate commands (both exit 0, before any edit):

| Command | Line |
|---|---|
| `python3 var/autopilot/licence-gate.py enderio` | `enderio: Unlicense  status=ported -> dispatchable` |
| `python3 var/autopilot/dispatch-gate.py enderio` | `enderio: registry -> OURS on main (status=ported): publish an Update, never an Add` |

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone
`/tmp/opencode/enderio-stirling/upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| 64,000 uI capacity, 40 uI/t production, burn speed 0.375, fuel efficiency base 80 % | `config/machines/common/EnergyConfig.java` (`stirlingGenerator` rows) |
| One fuel slot (a burnable item without a crafting remainder), a capacitor slot and an output-only buffer | `StirlingGeneratorBlockEntity.createInventoryLayout`; `EnergyIOMode.Output` |
| While burning it spends one burn tick and adds the generation rate; it takes fuel only when idle and not full | `StirlingGeneratorBlockEntity.serverTick` |
| Burn ticks = `floor(furnaceBurnTime * burnSpeed * efficiency)`; coal's 1,600 furnace ticks last 480 | `serverTick`; the `stirling` numbers above |
| Every tick an output machine distributes its whole buffer evenly over adjacent energy receivers | `PoweredMachineBlockEntity.distributeResources`; `TransferUtil.distributeEnergyEvenly` |
| The menu has the fuel slot (80, 34), a capacitor slot (12, 60), the player inventory (8, 84) and a burn-progress sync slot; the screen is 176 x 166 with a bottom-up burn widget at (80, 52) | `StirlingGeneratorMenu.addSlots`; `StirlingGeneratorScreen` |
| The block is a `ProgressMachineBlock`: `strength(2.5f, 8)`, `facing` from the placer's opposite, plus a `powered` state | `EIOBlocks.progressMachine`; `MachineBlock`; `ProgressMachineBlock` |

### The change

- `src/runtime.rs`: the Stirling constants (`STIRLING_FUEL_SLOT`, `STIRLING_SLOTS`,
  `STIRLING_GENERATOR_CAPACITY`, `STIRLING_GENERATION`, `STIRLING_BURN_SPEED`,
  `STIRLING_FUEL_EFFICIENCY`, the three saved keys), `stirling_burn_ticks`,
  `StirlingTick` + `stirling_tick` (generation before intake, the buffer cap,
  the ignite-at-exhaustion order) and `energy_share` (upstream's even split over
  the receivers left). Four new tests: the coal's 480 ticks and 19,200 FE, the
  ignite-only-when-idle rule, the buffer cap and the even split.
- `src/support.rs`: `enderio:stirling_generator`, its 1-slot fuel container, its
  64,000 FE output-only buffer, the placement-facing part, the ticking part and
  `stirling_generator_tick` (burn -> ignite -> push); `push_energy` offers each
  adjacent `ENERGY` handler its even share in a transaction, as the energy
  conduit moves FE.
- `src/lib.rs`: the block entity type, container, energy buffer, facing part and
  ticking part.
- Content: the `enderio:stirling_generator` block (stone template, 2.5/8.0,
  `facing`), its blockstate/model/item definition, the carried front texture,
  lang, self-drop loot, creative tab.
- `tools/e2e.sh`: leg AK (below) and the PASS line.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.26).

### Recorded deviations

- **The capacitor is not ported.** Upstream's `CapacitorSupport.REQUIRED` means
  its Stirling generator is inert with no capacitor (capacity, generation and
  efficiency all scale from the capacitor's modifier, which is 0 without one).
  This port has no capacitor item family, so the machine runs at the config's
  base (capacitor level 1) values: 64,000 FE, 40 FE/t, 80 % efficiency.
- **The menu and screen are not ported** (upstream's fuel/capacitor slots, burn
  progress widget and energy widget): `ctl container` and `/enderio energy` are
  the readout.
- **The `powered` block state is not ported** (as on the smelter and the mill):
  the model is the inactive front; the animated active front is not carried.
- **The fuel slot's predicate is not enforced** (the pin has no per-slot
  `may_place`): the tick reads any item's burn time and ignores a non-fuel; the
  crafting-remainder half of upstream's predicate is not handled.
- **The generator's own crafting recipe is not carried**: it needs
  `enderio:void_chassis` and `c:gears/iron`, which this port does not have.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.25 section: **130 passed** at `7ec3f5b`. RED first
with the four new rule tests in and their bodies stubbed (`stirling_burn_ticks`
0, `stirling_tick` the identity, `energy_share` 0), hosted (run **50566717431**,
`unit.log` `EXIT:101`): **130 passed; 4 failed** - exactly
`a_stirling_coal_burns_for_the_jars_ticks_and_makes_the_jars_energy`,
`the_stirling_generator_ignites_one_fuel_and_only_when_idle`,
`the_stirling_generator_buffer_caps_at_its_capacity` and
`the_stirling_generator_shares_its_buffer_evenly`; the e2e job was skipped by
the `needs: ladder` gate. The red stub generated one `unused variable:
fuel_burn` warning (the green body uses it; green is warning-free).

Kept attempt before the green: run **50568318474** died at `fmt` `EXIT:1` (one
rustfmt diff: the `stored_duration` call wraps its arguments, not after `=`).

Green: run **50569021796** - **135 passed, 0 failed, 0 warnings**.

### Ladder (pin `7ec3f5b`, hosted, push-triggered run 50569021796)

`ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04`
(`ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2
Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH active 18/20, GH core
92%)`; the run was pushed by `prepare`, so no dispatch was needed). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`a81f0acdd11bb6c0c125043b49abff348fc2e47b` carried the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **135 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **235,604 B**, version inside `0.2.26`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `2ae2faac77cbcfef290b48e31fe4613f53804ed4469b724c4e38d8d588828d01` (both builds and the deployed file) |
| e2e default (control + A-AK + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 12 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the SAG mill menu read 1 powdered coal, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50569021796, leg AK)

```
== AK: the Stirling generator burns coal into the bank beside it ==
  Stirling generator state: enderio:stirling_generator[facing=north]
  bank before: 0 FE
  bank after ignition: 0 FE, 100 ticks later: 4160 FE
  bank after one coal: 19200 FE; generator buffer: 0; coal left: 0; no-fuel control bank: 0
  bank 100 ticks after the coal: 19200 FE
  Stirling screenshot: .../stirling-ak.png
```

Every reading is parsed: the bank's and the generator's buffers are the
`/enderio energy` chat line, the coal count is `ctl container`. One coal burned
for exactly 19,200 FE = 480 ticks x 40 (the mid-burn delta 4,160 is a multiple
of 40), the generator's buffer ended empty (the whole buffer is pushed each
tick), the coal was consumed, and the bank did not rise after the burn. The
unfuelled generator's bank stayed 0 over the same time (the differential); the
burn spends the coal at ignition, so the end-state 19,200 is the exact
per-tick-total assertion.

Visual: screenshots read-open 12 frame(s), sha256 29c9fa57..., a1a8eda6..., d2e7648f..., 8fe4f0c1..., cd00868b..., 537641dc..., 602113a4..., 083bd2c3..., 69f98019..., aea9e8b9..., afa27ecf..., d01b7e98..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_BACKEND=github kind=full runner_label=ubuntu-24.04; push-triggered run 50569021796, no dispatch needed); single backend: no other backend tried

The 12 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50569021796/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `stirling-ak.png` shows the generator front and the
bank beside it with the chat lines `Energy at 73,100,8: 19200/500000 FE`,
`Energy at 72,100,8: 0/64000 FE`, `Energy at 77,100,8: 0/500000 FE` and the
repeat `19200/500000` - agreeing with AK; `sag-aj.png` the balled mill menu with
its wear line; `sag-ai.png` the mid-craft bar; `alloy-ag.png` the smelter menu
mid-craft; `alloy-ae/af.png` the smelter energies 62,400 and 60,800;
`bundle-ad.png` the bundle's multi-kind info; `energy-y.png` the conduit's 4,000
FE push and its refusal; `facade-aa.png`, `fluid-z.png`, `screen-t.png` and
`sag-ah.png` agree with their legs.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **Stirling generator block/item, fuel slot, 64,000 FE output-only buffer** (this slice) | **tested** | AK: placed, fed, bank 0 -> 19,200, generator buffer read 0; support `the_stirling_generator_declaration_is_upstreams` |
| **burn rule** (furnace burn time x 0.375 x 0.8, 40 FE per tick, cap 64,000) | **tested** | unit `a_stirling_coal_burns_for_the_jars_ticks_and_makes_the_jars_energy`, `the_stirling_generator_ignites_one_fuel_and_only_when_idle`, `the_stirling_generator_buffer_caps_at_its_capacity`; AK 19,200 total |
| **energy push to neighbours** (whole buffer, even split) | **tested** | unit `the_stirling_generator_shares_its_buffer_evenly`; AK bank 19,200 with the buffer 0 |
| **no-fuel control** | **tested** | AK: the second generator's bank 0 over the same time |
| **stop at exhaustion** | **tested** | AK: no rise in the 100 ticks after the coal |
| capacitor slot, its scaling, the menu/screen, the `powered` state, the fuel predicate's remainder half | **not ported** | deviations above |
| the generator's own crafting recipe | **not ported** | needs `enderio:void_chassis` + `c:gears/iron` |

### Upstream defect check

No upstream defect found in this family: the burn maths, the generation-before-
intake order, the ignite-at-exhaustion order and the even distribution are
upstream's own rules, ported as written (the capacitor deviation is a missing
item family, not a defect fix).

### Changelog (0.2.26)

> **0.2.26 - the Stirling generator.** The third machine: one fuel slot, a
> 64,000 FE buffer that only gives energy out, and a tick that burns any
> furnace fuel for `floor(burnTime x 0.375 x 0.8)` ticks (coal: 480), makes 40
> FE per burning tick and pushes the whole buffer into every adjacent energy
> handler, evenly. Proven in game: a coal beside a capacitor bank filled it to
> exactly 19,200 FE (480 x 40) in multiples of 40 per tick and then stopped,
> while an unfuelled generator left its bank at 0. Not ported: the capacitor
> (upstream requires one), the menu and screen, the `powered` state. Package:
> **235,604 B**, sha256
> `2ae2faac77cbcfef290b48e31fe4613f53804ed4469b724c4e38d8d588828d01`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The Stirling generator's **menu and screen** - the same shape the alloy
smelter's (0.2.22) and SAG mill's (0.2.24) proved: upstream's
`StirlingGeneratorMenu` (the fuel slot at 80, 34, the capacitor slot at 12, 60,
the player inventory at 8, 84, a burn-progress sync slot) and its 176 x 166
screen with the bottom-up burn widget at (80, 52) and the energy widget. Why it
fits the tier: a menu/screen on an existing block entity, `machines` work under
the same `deep` row. In-game assertion: right-click the generator, click a coal
into the fuel slot through `ctl screen`, assert the burn widget's data slot
advances and the machine slots read the fuel, then read the bank's energy rise;
the SELFTEST inverts the burn assertion. After it: the capacitor family (which
would let the generator match upstream's required-capacitor behaviour).

## The Stirling generator's menu and screen (0.2.27, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 5 continues: the **Stirling generator's
menu and screen**, the same shape the alloy smelter's (0.2.22) and the SAG
mill's (0.2.24) proved. Package **0.2.27** (was 0.2.26).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.25** (`kind = "native-mod"`, owners `["AdLf0208"]`) and one open PR,
**#3174 "Update enderio 0.2.26"** (`submit/enderio-0.2.26`, OPEN, not merged) -
so **0.2.26 is carried and 0.2.27 is unused**. Gate log:
`../_shared/evidence/enderio-stirling-menu-0.2.27/gate.log`. No PR action in
this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, shallow clone
`/tmp/opencode/enderio-stirling-menu/upstream`, deleted after the findings):

| Fact | Citation |
|---|---|
| The menu adds the capacitor slot at (12, 60), the fuel slot at (80, 34) and the player inventory at (8, 84) | `StirlingGeneratorMenu.addSlots` |
| One data slot: `FloatSyncSlot.readOnly(blockEntity::getBurnProgress)` | `StirlingGeneratorMenu` |
| `getBurnProgress()` = `burnDuration != 0 ? burnTime / (float) burnDuration : 0` | `StirlingGeneratorBlockEntity.getBurnProgress` |
| The screen is 176 x 166; `ProgressWidget.BottomUp` 14 x 14 at (80, 52), filling the **bottom** `height * progress` | `StirlingGeneratorScreen.init`; `ProgressWidget.BottomUp.renderWidget` |
| The capacitor energy widget (16, 14, 9, 42) renders only when a capacitor is installed; the redstone picker, activity widget and IO overlay are client widgets | `StirlingGeneratorScreen.init` |

### The change

- `src/runtime.rs`: `STIRLING_MENU`, `STIRLING_DATA_BURN`/`_DURATION`/`_SLOTS`,
  `STIRLING_SCREEN_WIDTH/HEIGHT` (176/166), `STIRLING_SCREEN_INVENTORY_X/Y`
  (8/84), `STIRLING_SCREEN_SLOTS` (`[[80, 34]]`), `STIRLING_BURN`
  ([80, 52, 14, 14]), `stirling_burn_fraction` (upstream's `getBurnProgress`,
  clamped), `stirling_write_data` (16-bit wire) and `stirling_screen_layout`.
  Three new tests: the fraction and its clamps, the data write and its wire
  cap, and the screen layout.
- `src/support.rs`: the container names `STIRLING_MENU`; `StirlingGeneratorClick`
  (`use_item_on` + `use_without_item` -> `open_machine_menu`, sneaking passes);
  `StirlingGeneratorScreen` (`screen` returns the layout for
  `enderio:stirling_generator`; `screen_draw` fills the burn widget bottom-up
  from the data slots); `stirling_generator_tick` writes the burn data each
  tick through `stirling_write_data`; `/enderio info` handles the Stirling too
  (`Machine:`, `Energy:` and a `Burn: <left>/<duration> ticks` line read from the
  saved keys the data slots carry), so the data-slot values are parsed in game;
  `the_stirling_generator_declaration_is_upstreams` now asserts the menu.
- `src/lib.rs`: the click part and the screen part registered on the Stirling's
  block key.
- Content: `data/enderio/horizon/menu/stirling_generator.json` (1 slot, 2
  data slots).
- `tools/e2e.sh`: leg AL (below) and the SELFTEST burn inversion.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.27).

### Recorded deviations

- **The capacitor slot, its energy bar and its generation/efficiency scaling
  are not ported** (no capacitor item family): the menu shows the fuel slot and
  the player's 36; the screen draws the burn widget only.
- **The redstone picker, activity indicator and IO overlay are not drawn**
  (the same subset as the smelter's and the mill's screens), and the burn
  widget is a plain filled rectangle, not upstream's GUI texture sprite.
- **Upstream syncs one float; the pin's menu data is int.** The same two
  fields (burn ticks left, the fuel's duration) cross as two ints and the
  client recomputes the exact same fraction.
- **`ctl screen` exposes no data slots**, so the burn data advance is asserted
  by the `/enderio info` `Burn:` line (the same saved values the tick writes to
  the data slots), by the unit test of the write, and by the read-open frame of
  the widget (which draws from the data slots).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.26 section: **135 passed** at `7ec3f5b`. RED
first with the three new rule tests in and their bodies stubbed
(`stirling_burn_fraction` 0.0, `stirling_write_data` false,
`stirling_screen_layout` empty), hosted (run **50573714681**, `unit.log`
`EXIT:101`): **135 passed; 3 failed** - exactly
`the_stirling_burn_fraction_reads_remaining_over_duration_and_clamps`,
`the_stirling_menu_data_carries_burn_and_duration_capped_to_the_wire` and
`the_stirling_screen_places_the_fuel_slot_and_hides_none`; the e2e job was
skipped by the `needs: ladder` gate. The red stub generated five
`unused variable` warnings (the green bodies use them; green is warning-free).

Kept attempts before the green:

- run **50574658966**: red at `fmt` `EXIT:1` (rustfmt import diffs in
  `src/lib.rs` and `src/support.rs`, applied verbatim).
- run **50575334976**: ladder red at `clippy.log` `EXIT:101` - `unused import:
  STIRLING_MENU` (fixed by using the bare name in the container, as `SAG_MENU`)
  and `clippy::assertions_on_constants` on the widget bound (moved to a const
  assert beside the constant). `unit.log` was already 138 passed.
- run **50575717682**: ladder green, e2e red -
  `FAIL: the coal did not ignite ({"ok":true,"ticks":7570}` / `307/480)`: the
  `stirling_burn` helper captured `ctl wait`'s JSON into the burn value, so the
  retry loop never matched and the parse was a two-line string. Harness fix
  only (`ctl wait 2 >/dev/null`); `tools/` is not packed, so the package bytes
  did not change.

Green: run **50577401889** - **138 passed, 0 failed, 0 warnings**; e2e `PASS` +
`EXIT:0`; SELFTEST `EXIT:1` (below).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`
(`ROUTE_RATIONALE=github primary (pipeline order: 1 GitHub Actions, 2
Cloudflare Builds, 3 Sengi, 4 Groundbox, 5 CircleCI; GH active 16/20, GH core
92%)`); run **50577401889** `conclusion=success`. Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`c345261857f8921f436bbbcf0cb14d99546c3744` carried the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **138 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **237,379 B**, version inside `0.2.27`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `ad8cb2486e1e095a92b530b561feae0578466353f5eb2b695d4599b31aab3d43` (both builds and the deployed file) |
| e2e default (control + every leg A-AL + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 13 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the SAG mill menu read 1 powdered coal, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50577401889, leg AL)

```
== AL: the Stirling generator's menu opens, takes coal and its burn data advances ==
  screen: {"screen":"container","title":[{"bold":false,"color":null,"italic":false,"text":"Stirling Generator"}],"machine":[{"slot":300,"item":null,"count":null}],"menu_slots":37}
  menu slots: machine 1, player 36
  burn data right after the click: 478/480
  burn data 200 ticks later: 274/480
  Stirling menu screenshot: .../stirling-al.png
  fuel slot while burning: minecraft:coal 1
  bank after the menu burn: 12920 FE
```

A right-click opened the 37-slot menu (one machine slot 300 + the player's
36); a real `ctl click-slot` moved a coal from the player inventory into the
fuel slot; the burn data read `478/480` right after ignition and `274/480`
200 ticks later (204 burn ticks elapsed), so the burn advances; the fuel slot
read the held coal back while the first burned; and the bank beside it reached
**12,920 FE = 323 x 40**. Every reading is parsed (`/enderio info`'s `Burn:`
line, `ctl screen` JSON and `/enderio energy`'s chat line). The mid-burn frame
`stirling-al.png` was read open - title "Stirling Generator", the coal in the
fuel slot, the bottom-up orange burn widget at ~57 % (274/480), chat
`Burn: 274/480 ticks`, `Energy: 0/64000 FE` - agreeing with the parsed values.
`SELFTEST=1` inverts the burn assertion after every earlier leg; the run stops
at AI's inversion first (as in every prior slice's SELFTEST log) and exits 1.

Visual: screenshots read-open 13 frame(s), sha256 0f8172e1..., 256d38b0..., bdd3458f..., a5e89a5a..., f42a6fc5..., be5ca85b..., 7edaa0a2..., 9acd99f4..., 1bae0ade..., 6fc09856..., e31bb5fa..., 36c77d5f..., 34d61d59..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The 13 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50577401889/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `stirling-al.png` shows the Stirling menu with the
coal in its fuel slot, the ~57 % bottom-up burn bar and `Burn: 274/480 ticks`,
agreeing with AL; `stirling-ak.png` the generator front and the bank
(`19200/500000` beside `0/64000` and the control `0/500000`); `sag-ah.png` the
mill at `59200/64000`; `sag-ai.png` the SAG menu mid-craft with its partial
top-down bar; `sag-aj.png` the balled mill with 23 balls and `worn
1680/125000`; `alloy-ae/af/ag.png` the smelter energies 62,400 and 60,800 and
its mid-craft menu; `bundle-ad.png` the bundle's eight info lines and 2,000 mB;
`energy-y.png` the 4,000 FE push and the refusal; `facade-aa.png`,
`fluid-z.png`, `screen-t.png` agree with their legs.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **Stirling menu** (right-click open, 1 fuel slot + 36 player, coal click, fuel read-back) | **tested** | AL: 37 slots opened, coal clicked in, slot 300 read `minecraft:coal 1` while burning; support `the_stirling_generator_declaration_is_upstreams` |
| **Stirling screen** (layout, bottom-up burn widget from the data slots) | **tested** | `stirling-al.png` read open (partial bottom-up bar at 274/480); unit `the_stirling_burn_fraction_reads_remaining_over_duration_and_clamps`, `the_stirling_screen_places_the_fuel_slot_and_hides_none` |
| **burn data slots** (burn ticks left + duration, 16-bit wire) | **tested** | unit `the_stirling_menu_data_carries_burn_and_duration_capped_to_the_wire`; AL `478/480` -> `274/480` parsed |
| **the burn itself** (480 ticks, 40 FE/t, cap, stop) | **tested** | AK (previous section); AL bank 12,920 = 323 x 40 |
| capacitor slot, its scaling and energy bar; redstone picker; activity indicator; IO overlay | **not ported** | deviations above |
| the generator's own crafting recipe | **not ported** | needs `enderio:void_chassis` + `c:gears/iron` |

### Upstream defect check

No upstream defect found in this family: the slot positions, the 176 x 166
size, the bottom-up widget's semantics (the bottom `height * progress` of the
remaining burn) and `getBurnProgress`'s `burnTime / burnDuration` are
upstream's own rules, ported as written. The one representation difference
(one float sync slot versus two int data slots) is a pin constraint, recorded
as a deviation.

### Changelog (0.2.27)

> **0.2.27 - the Stirling generator's menu and screen.** Right-clicking the
> generator opens its menu: the fuel slot and the player's 36 (37 slots),
> under menu type `enderio:stirling_generator` with two data slots (burn ticks
> left, the fuel's duration). The screen places the fuel slot where upstream
> does and draws upstream's bottom-up burn widget from the data slots (the
> capacitor slot, its energy bar and its scaling are not ported - no capacitor
> item family). Proven in game: a coal clicked from the inventory into the
> fuel slot ignited a 480-tick burn whose data read 478/480 and then 274/480
> 200 ticks later, the fuel slot read the held coal back while burning, and
> the bank beside it reached 12,920 FE (a multiple of the 40 per tick); the
> inverted SELFTEST fails naming the SAG menu. Package: **237,379 B**, sha256
> `ad8cb2486e1e095a92b530b561feae0578466353f5eb2b695d4599b31aab3d43`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **capacitor family** - the gap every machine records ("the capacitor is not
ported", `CapacitorSupport.REQUIRED` upstream): a capacitor item with its
energy modifiers, the capacitor slot in the smelter/mill/generator menus and
their energy bars, and the Stirling's capacity/generation/efficiency scaling.
Why it fits the tier: item family + one menu slot + a modifier read, `machines`
work under the same `deep` row. In-game assertion: give an octadic capacitor,
click it into the Stirling menu's capacitor slot (menu slot 301), burn one coal
and assert the bank's total is the base 19,200 FE times the capacitor's
generation modifier (read from `/enderio info`'s `Energy:` capacity line rising
above 64,000), while the un-capacitored control still makes exactly 19,200; the
energy bar renders in the frame. After it: the `powered` block state and the
active front model.

## The capacitor family (0.2.28, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 6: the **capacitor family** - the
capacitor items with their energy modifiers, the capacitor slot in the alloy
smelter's, SAG mill's and Stirling generator's menus, their energy bars, and the
Stirling's capacity/generation/efficiency scaling. Package **0.2.28**
(was 0.2.27).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.26** (`kind = "native-mod"`, owners `["AdLf0208"]`, entry sha
`47ada1b9…`), no open `submit/enderio-*` PR, and release **enderio-0.2.27
already exists** on `AdLf0208/ender_io` - so 0.2.27 is carried and 0.2.28 is
unused. Gate log: `../_shared/evidence/enderio-capacitor-0.2.28/gate.log`. No
PR action in this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cac`, the clone at `ports/_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| Three fixed capacitors: `basic_capacitor` (data base 1), `double_layer_capacitor` (2), `octadic_capacitor` (3); `loot_capacitor` rolls random modifiers | `init/EIOItems.java`; `content/capacitors/LootCapacitorItem` |
| `CapacitorData.simple(base)`: every modifier (energy capacity, energy use, fuel efficiency, burning energy generation) reads the same base unless specialized | `api/capacitor/CapacitorData.getModifier` |
| Scaling classes: `LinearScalable` (`base * level`), `QuadraticScalable` (`base * level^2`), `SteppedScalable` (`base + step * level`), `FixedScalable` | `api/capacitor/*.java` |
| The Stirling's buffer = `Quadratic(ENERGY_CAPACITY, 64,000)`, its fuel efficiency = `Stepped(FUEL_EFFICIENCY, 80, 20)`, its generation = `Linear(BURNING_ENERGY_GENERATION, 40)`; `CapacitorSupport.REQUIRED` | `content/machines/stirling_generator/StirlingGeneratorBlockEntity.java` |
| The alloy smelter's and SAG mill's buffer and FE use are both `Quadratic`, `REQUIRED` | `AlloySmelterBlockEntity.java`, `SagMillBlockEntity.java` |
| Burn ticks = `floor(burningTime * burnSpeed * efficiency/100)` in f32 | `StirlingGeneratorBlockEntity.serverTick` |
| Capacitor slot positions: Stirling (12, 60), smelter (8, 89), SAG (8, 89) - the first machine slot upstream; the energy widgets: Stirling (16, 14) 9 x 42, smelter/SAG (7, 27) | `StirlingGeneratorMenu.addSlots`, `AlloySmelterMenu.addSlots`, `SagMillMenu.addSlots`; `StirlingGeneratorScreen.init`, `AlloySmelterScreen.init`, `SagMillScreen.init` |
| `EnergyConfig`: Stirling capacity 64,000, production 40, burn speed 0.375, efficiency base 80, step 20 | `config/machines/common/EnergyConfig.java` |

### The change

- `src/runtime.rs`: `CAPACITORS`, `capacitor_level` (item id -> level),
  `capacitor_quadratic`/`_linear`/`_stepped` (upstream's three scalables),
  `energy_permille`/`energy_bar_fraction` (the bar crosses stored/capacity in
  per-mille: the pin's menu data is 16-bit and 576,000 FE does not fit),
  `StirlingStats`, `stirling_stats`, `stirling_burn_ticks_for`,
  `stirling_tick_with`; `STIRLING_CAPACITOR_SLOT`, `ALLOY_CAPACITOR_SLOT`,
  `SAG_CAPACITOR_SLOT` and the slot counts +1; `ALLOY_/SAG_/STIRLING_DATA_ENERGY`
  and the write functions' third value; the three energy bar boxes; the screen
  layouts gain upstream's capacitor position.
- `src/support.rs`: `capacitor_at` (the slot's item id -> level), the three
  containers declare the capacitor slot (not an automation input), the three
  ticks read the capacitor (Stirling: capacity/generation/efficiency; smelter
  and mill: quadratic FE use), `/enderio info` prints the Stirling's own
  `Energy: <held>/<scaled capacity> FE`, `Generating:` and `Efficiency:` lines,
  and each screen draws the bottom-up energy bar from its data slot.
- Content: the three capacitor items (`data/enderio/horizon/item/`), their item
  definitions, models, upstream textures and lang, in the creative tab; the
  double-layer and octadic recipes; the three menu JSONs (5/7/2 slots, 3 data
  slots).
- `tools/e2e.sh`: leg AM and the SELFTEST inversion; the machine-slot counts of
  AG/AI/AL (5/7/2); `tools/craft_tier.py`: the two capacitor craft cases.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` (description), `Cargo.toml`
  (0.2.28).

### Recorded deviations

- **No capacitor keeps the base values** (capacity 64,000, generation 40,
  efficiency 80): upstream's `CapacitorSupport.REQUIRED` machines do nothing
  without one (the Stirling's capacity is 0 and it never ignites). The port's
  AK control (one coal -> exactly 19,200 FE with no capacitor) is the brief's
  required control; a basic capacitor adds nothing upstream either (level 1
  is the base for capacity/generation; only the efficiency rises to 100 %).
- **The capacitor slot is the LAST machine slot** in each container (Stirling:
  menu slot 301 after the fuel; smelter 304; mill 306), so the existing menu
  slot numbers stay. Upstream puts it first. Recorded order deviation.
- **The block ENERGY capability keeps the statically declared 64,000**: the
  pin's `block_energy` declaration takes one buffer at registration and cannot
  scale with an item. The machine's own buffer, its `/enderio info` line and
  its bar use the capacitor-scaled capacity; a neighbour reading the capability
  (`/enderio energy`) sees 64,000. For the smelter and mill (input-only) the
  scaled capacity above 64,000 is therefore unreachable through the capability;
  their FE *use* scales and is proved by unit tests.
- The capacitor is three fixed items read by id, not upstream's
  `enderio:capacitor_data` component; the loot capacitor is not ported.
- **The basic capacitor recipe is not carried**: it needs
  `c:dusts/grains_of_infinity`, which this port does not carry.
- The energy bar is a plain track + fill rectangle, not upstream's GUI texture
  sprite.
- **The PASS recap sentence is stale** for the menu slot counts (it still says
  "four machine slots" and "one fuel slot"): it is prose, not an assertion; the
  legs parsed 5/7/2 (quoted below). Fix it at the next e2e touch.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.27 section: **138 passed** at `7ec3f5b`. RED first
with the six new rule tests in and their bodies stubbed (`capacitor_level` 0,
the three scalables 0, `energy_permille` 0, `stirling_stats` zeros,
`stirling_burn_ticks_for` the base, `stirling_tick_with` the base tick),
hosted (run **50582862819**, `unit.log` `EXIT:101`): **138 passed; 6 failed** -
exactly `the_capacitor_items_carry_upstreams_levels`,
`the_capacitors_scale_energy_capacity_quadratically`,
`the_capacitors_scale_generation_linearly_and_efficiency_in_steps`,
`the_energy_bar_crosses_stored_over_capacity_in_per_mille`,
`the_stirling_generator_with_an_octadic_capacitor_burns_longer_and_makes_more`
and `the_stirling_stats_are_upstreams_three_scalables`; the e2e job was
skipped by the `needs: ladder` gate.

Kept attempts before the green:

- run **50582257005**: red at `fmt` `EXIT:1` (three long assertion lines,
  applied verbatim).
- run **50584486049**: red at `fmt` `EXIT:1` (rustfmt's preferred wrapping of
  the new calls and import list, applied verbatim).
- run **50585439100**: ladder red at `unit.log` `EXIT:101` - two compile
  errors: `E0609 no field items on type BlockEntityRef` (the info command reads
  a handle, fixed with `item_slot`) and `E0308` (`push_energy` got a u32 because
  the capacitor level shadowed the `LevelRef` named `level`; renamed).
- run **50586071475**: ladder green, e2e red - `tools/e2e.sh: line 1999: x:
  unbound variable` (a `local` expanded a variable it assigns on the same
  line; split).
- run **50587971804**: ladder green, e2e red - the burn duration parse compared
  `840 ticks` (the info line's unit included) to `840`.

Green: run **50589616457** - **144 passed, 0 failed, 0 warnings**; e2e `PASS`
+ `EXIT:0`; SELFTEST `EXIT:1` (below).

### Ladder (pin `7ec3f5b`, hosted)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (push-
triggered run, no dispatch); run **50589616457** `conclusion=success`. Test
branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`f1adbb62ff3a011f44ae780ec120feb577deeb5b` carried the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **144 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **248,900 B**, version inside `0.2.28`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `afcd6fc46dad8b231e9d27e0f5eca15a553e2c672fefa480d59905d90cf7c7d1` (both builds and the deployed file) |
| e2e default (control + every leg A-AM + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 14 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the SAG mill menu read 1 powdered coal, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50589616457, leg AM)

```
== AM: the capacitor family scales the Stirling generator ==
  menu machine slots: 2
  capacitor slot 301: enderio:octadic_capacitor 1
  with the octadic: capacity 0/576000 FE, generation 120 FE/t, efficiency 140%
  burn data: 837/840 ticks
  bank after one octadic coal: 100800 FE (the un-capacitored AK control: 19200)
  buffer after the second octadic coal, no bank: 100800/576000 FE
  Stirling capacitor screenshot: .../stirling-am.png
```

A right-click opened the 38-slot menu (two machine slots 300/301 + the
player's 36); a real `ctl click-slot` moved the octadic capacitor from the
inventory into slot 301; `/enderio info` then printed the scaled capacity
(0/576000 FE = 64,000 x 3^2, above the base 64,000), 120 FE/t (40 x 3) and
140 % (80 + 20 x 3). One coal ignited an 840-tick burn (the base 480 x the
140/80 efficiency ratio), and the bank beside it reached exactly
**100,800 FE = 840 x 120**, while the un-capacitored AK control in the same
run made exactly 19,200. With the bank broken, a second coal left
**100,800 FE in the generator's own 576,000 buffer** - the energy bar at
17.5 %. Every reading is parsed from `/enderio info` lines bounded by a chat
marker.

Visual: screenshots read-open 14 frame(s), sha256 374f5035..., d9a2de44..., a83437bd..., da5cf3f6..., f7733576..., ac7150c9..., 398670fc..., 50883b55..., bef1086e..., 95e4ec4c..., 876cbcc5..., db917f0d..., 73f94afc..., 719ab0e7..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

The 14 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50589616457/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `stirling-am.png` shows the Stirling menu with the
octadic capacitor in slot 301 under the bottom-up energy bar whose red fill is
a small slice at its bottom (100,800/576,000 = 17.5 %), and the chat lines
`Energy: 100800/576000 FE`, `Generating: 120 FE/t`, `Efficiency: 140%`,
`Burn: 0/840 ticks`, agreeing with AM; `stirling-al.png` the coal in the fuel
slot with the ~57 % bottom-up burn widget (274/480) and the base `Energy:
0/64000 FE`, `Generating: 40 FE/t`, `Efficiency: 80%`; `stirling-ak.png` the
bank at `19200/500000` beside the generator's `0/64000` and the control
`0/500000`; `alloy-ag.png` the smelter menu mid-craft with a nearly full
energy bar and the empty capacitor slot at (8,89); `sag-ai.png` the mill
mid-craft with its full energy bar and empty capacitor slot; `sag-aj.png` the
dark steel ball loaded, `Energy: 59920/64000 FE` and `worn 1680/125000`;
`sag-ah.png` the final `59200/64000`; `alloy-ae/af.png` the smelter energies
62,400 and 60,800; `bundle-ad.png` the bundle's multi-kind readout and
2,000 mB; `energy-y.png` the 4,000 FE push and its refusal; `facade-aa.png`,
`fluid-z.png` and `screen-t.png` agree with their legs.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **capacitor items** (`basic_capacitor` 1, `double_layer_capacitor` 2, `octadic_capacitor` 3) | **tested** | unit `the_capacitor_items_carry_upstreams_levels`; the octadic given into the Stirling (AM); the double-layer and octadic crafted in V (`craft_tier.py` PASS lines, ingredients consumed) |
| **capacity scaling** (`QuadraticScalable`) | **tested** | unit `the_capacitors_scale_energy_capacity_quadratically`, `the_stirling_stats_are_upstreams_three_scalables`; AM `Energy: 0/576000 FE` |
| **generation scaling** (`LinearScalable`) | **tested** | unit `the_capacitors_scale_generation_linearly_and_efficiency_in_steps`; AM `Generating: 120 FE/t` and the bank 100,800 |
| **efficiency scaling** (`SteppedScalable`) | **tested** | unit `the_stirling_generator_with_an_octadic_capacitor_burns_longer_and_makes_more`; AM `Efficiency: 140%` and `Burn: 837/840` |
| **capacitor slot in the three menus** | **tested** | AM slot 301 clicked and read back; AG/AI machine-slot counts 5/7; support `the_sag_mill_declaration_is_upstreams`, `the_stirling_generator_declaration_is_upstreams` |
| **energy bars** (per-mille data, bottom-up draw) | **tested** | unit `the_energy_bar_crosses_stored_over_capacity_in_per_mille`; the frames `stirling-am`, `alloy-ag`, `sag-ai` read open |
| **smelter/mill FE-use scaling** | **tested (unit)** | `capacitor_quadratic(20, 3) == 180`; no in-game assertion (the capacity side is a recorded deviation) |
| loot capacitor, capacitor data component, basic capacitor recipe | **not ported** | deviations above |
| the `powered` block state and the active front model | **not ported** | the next slice |

### Upstream defect check

No upstream defect found in this family: the three scalables, the stepped
efficiency and the burn-time formula are upstream's own rules, ported as
written. The one representation difference (three fixed items instead of a
data component) is a port simplification, recorded as a deviation.

### Changelog (0.2.28)

> **0.2.28 - the capacitor family.** The basic, double-layer and octadic
> capacitors with upstream's scaling: a machine's energy capacity and FE use
> scale quadratically with the level, the Stirling generator's generation
> linearly and its fuel efficiency in steps (80 + 20 x level). Every machine
> menu gains the capacitor slot, every machine screen draws an energy bar, and
> the Stirling generator's own readout prints its capacitor-scaled capacity,
> generation and efficiency. Proven in game: an octadic capacitor in the
> Stirling's slot 301 read `0/576000 FE`, `120 FE/t` and `140 %`, one coal
> burned 840 ticks into the bank beside it for exactly **100,800 FE** (the
> un-capacitored control 19,200), and a second coal left 100,800 in the
> buffer with the energy bar at 17.5 %. The double-layer and octadic recipes
> crafted with ingredients consumed. Not ported: the loot capacitor, the
> basic capacitor's recipe (needs `c:dusts/grains_of_infinity`), and the
> scaled block ENERGY capability. Package: **248,900 B**, sha256
> `afcd6fc46dad8b231e9d27e0f5eca15a553e2c672fefa480d59905d90cf7c7d1`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The Stirling generator's **`powered` block state and active front model** -
the block property upstream's `ProgressMachineBlock.POWERED` carries (set
while the generator burns, cleared when it stops) and the front model that
shows it. Why it fits the tier: a block state + model on an existing machine,
`machines` work under the same `deep` row. In-game assertion: ignite a coal,
read the block state for `powered=true` (and the front texture change in a
read-open frame), then after the burn read `powered=false`; the SELFTEST
inverts the powered assertion. After it: the smelter's mode widget (three
smelting modes) or the Stirling's redstone picker.

## The Stirling generator's powered state and active front (0.2.29, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). Gap 7:
the Stirling generator's **`powered` block state** - upstream's
`ProgressMachineBlock.POWERED` set while the generator burns and cleared when
it stops - with the **active front model** following it. Package **0.2.29**
(was 0.2.28).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.28** (`kind = "native-mod"`, owners `["AdLf0208"]`, file
`enderio.hmod`, sha256 `afcd6fc4…`), no open `submit/enderio-*` PR
(`gh pr list --state open --search enderio` -> `[]`), so 0.2.29 is unused. The
delivered package at the gate was 248,900 B, sha256
`afcd6fc46dad8b231e9d27e0f5eca15a553e2c672fefa480d59905d90cf7c7d1`, the
manifest 0.2.28. No PR action in this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`, read from the public repository
through the GitHub API (no clone kept):

| Fact | Citation |
|---|---|
| The block is a `ProgressMachineBlock` with `POWERED = BlockStateProperties.POWERED`, default `facing=north, powered=false` | `foundation/block/ProgressMachineBlock.java` |
| Every 5 ticks the machine compares `isActive()` with the state's `powered` and calls `level.setBlockAndUpdate` only when they differ ("reduce visual flicker") | `foundation/block/entity/MachineBlockEntity.serverTick` |
| The Stirling's `isActive()` is `canAct() && isGenerating()`; `isGenerating()` is `burnTime > 0`; `canAct()` is `!isRedstoneBlocked()` (no redstone control in this port, so always true) | `content/machines/stirling_generator/StirlingGeneratorBlockEntity.java`; `MachineBlockEntity.canAct` |
| The blockstate has eight variants: `facing` x `powered`, `powered=true` drawing `stirling_generator_active_combined` (the active front plus the IO overlay) | the jar's `assets/enderio/blockstates/stirling_generator.json`; `stirling_generator_active.json`, `stirling_generator_active_combined.json` |
| The active front is a 2-frame animated 32x32 texture (`frametime` 4, frames `[0,1]`) | the jar's `stirling_generator_front_active.png` + `.png.mcmeta` |

### The change

- `src/runtime.rs`: `stirling_powered` (burn ticks left -> lit, upstream's
  `isActive()` without redstone) and the test
  `the_stirling_generator_is_powered_exactly_while_it_burns` (the idle state,
  the last tick, and the tick cycle: ignition lights it in the same tick, the
  burnt-out tick clears it, a re-ignite on the last tick stays lit).
- `src/support.rs`: `stirling_generator_tick` writes the block's `powered`
  property from `stirling_powered(step.burn_time)` (the pin's
  `set_block_property`, which ignores an unchanged value).
- Content: `powered` boolean added to the `enderio:stirling_generator`
  block's `state_properties`; the blockstate now has all eight
  `facing x powered` variants; a new `stirling_generator_active` model
  (parent the inactive one, `north` = the active texture); the jar's
  `stirling_generator_front_active.png` and its `.png.mcmeta` carried.
- `tools/e2e.sh`: leg AN (placed right after the arena, before leg A, so its
  SELFTEST inversion is the one the inverted run reaches first), two frames,
  the SELFTEST inversion and the PASS recap.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.29).

### Recorded deviations

- **The blockstate is the simplified single model**, not upstream's composite:
  the active model swaps only the front texture; the IO overlay layer
  (`io_overlay`) is not ported.
- **The state is written every tick instead of every 5**: the pin's setter
  ignores an unchanged value, so neighbours and clients are still told only
  on a change - the same observable result without the anti-flicker interval.
- **The alloy smelter and the SAG mill still have no `powered` state** although
  upstream's `ProgressMachineBlock` is shared by all three machines: this
  slice is the Stirling's (the next slices can add theirs with their own
  active fronts).
- The item model stays the inactive front (as upstream's item model does).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.28 section: **144 passed** at `7ec3f5b`. RED
first with the new test in and `stirling_powered` stubbed to `false`, hosted
(run **50596373828**, `unit.log` `EXIT:101`): **144 passed; 1 failed** -
exactly `the_stirling_generator_is_powered_exactly_while_it_burns` (panicked
at "the last burn tick is still lit"); the e2e job was skipped by the
`needs: ladder` gate. `fmt` and `clippy` were green in that run.

Green: run **50597504091** - **145 passed, 0 failed, 0 warnings**; e2e `PASS`
+ `EXIT:0`; SELFTEST `EXIT:1` (below).

### Ladder (pin `7ec3f5b`, hosted)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`
(push-triggered run; a fresh dispatch was admission-refused with the GH queue
at its backlog cap, so the push-triggered twin was watched directly); run
**50597504091** `conclusion=success`. Test branch `test/github-actions-enderio`
on `AdLf0208/ender_io` @ `3789effb667c0fe78a599db3b9d71f80d9630462` carried
the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **145 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **252,552 B**, version inside `0.2.29`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `56b916fcc4c8ac75f524946d5eaf765b990e7da12a03133fe7905b4af1bcf2b5` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 16 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50597504091, leg AN)

```
== AN: the Stirling generator's powered state follows its burn ==
  idle state: enderio:stirling_generator[facing=north,powered=false]
  burning state: enderio:stirling_generator[facing=north,powered=true]
  burning screenshot: .../stirling-an-lit.png
  state 460 ticks after ignition: enderio:stirling_generator[facing=north,powered=false]
  idle screenshot: .../stirling-an-idle.png
```

The generator at (4,100,-4) read `powered=false` idle, `powered=true` right
after a coal ignited (the block state parsed from `ctl block`, not from
`/enderio info`), and `powered=false` again once the 480-tick burn was over;
the inverse SELFTEST failed on the burning read, so the assertion is
fail-capable. The two frames were read open: the lit one shows the active
front (warm window, glowing grille bars), the idle one the plain front.

Visual: screenshots read-open 16 frame(s), sha256 1c134f0d..., 8d126647..., c8bacbcf..., c1b15d28..., 02203319..., e01290b4..., 9bb16446..., ad6bd3fe..., e2b27ca3..., 73d059c1..., eb50526c..., a1a8da84..., 65f0c955..., c0a08fe7..., 642f5fa1..., 10e1cab7..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

(The 16 frames of run 50597504091 are mirrored in
`../_shared/evidence/enderio/shots-50597504091/`, read open against each
leg's parsed assertions and deleted, with `shots-manifest.txt` and
`visual-verdict.txt` kept. `stirling-an-lit.png` shows the active front while
the block read powered=true; `stirling-an-idle.png` the plain front after the
burn; the other 14 agree with their legs (AK's bank 19200, AL's 274/480 menu,
AM's 100800/576000 octadic readout, and the mill/smelter/conduit families).)

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **`powered` block state** (upstream `ProgressMachineBlock.POWERED`) | **tested** | unit `the_stirling_generator_is_powered_exactly_while_it_burns`; AN `powered=false` idle -> `powered=true` burning -> `powered=false` after the burn; SELFTEST inverts the burning read |
| **active front model** (`powered=true` -> the active texture) | **tested (visual)** | the eight blockstate variants; the carried active texture + mcmeta; AN's two frames read open (active front lit vs plain) |
| the smelter's and the mill's `powered` state and active fronts | **not ported** | deviations above |
| the IO overlay layer of upstream's composite model | **not ported** | deviation above |

### Upstream defect check

No upstream defect found: `POWERED` follows `isActive()` in the upstream order
(the 5-tick cadence is a rendering nicety, recorded above), and the state is
cleared when the burn ends. Nothing in the jar's blockstate disagrees with the
code.

### Changelog (0.2.29)

> **0.2.29 - the Stirling generator's powered state.** The generator's
> `powered` block state follows its burn (upstream's
> `ProgressMachineBlock.POWERED` from `isActive()`): set when a coal ignites,
> cleared when the burn ends. The blockstate carries all eight
> `facing x powered` variants and the active front model with the carried
> 2-frame animated front texture. Proven in game: `ctl block` read
> `powered=false` idle, `powered=true` right after ignition and
> `powered=false` after the 480-tick burn; the lit and idle front frames were
> read open; the inverted SELFTEST failed on the burning read. Package:
> **252,552 B**, sha256
> `56b916fcc4c8ac75f524946d5eaf765b990e7da12a03133fe7905b4af1bcf2b5`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The Stirling generator's **redstone picker** (the four `RedstoneControl` modes
on its screen, upstream's `RedstoneControlWidget`): the generator's
`isActive()` is `canAct() && burnTime > 0`, so the mode decides whether a
burning generator shows `powered=true` at all. Why it fits the tier: a screen
widget + a block-entity setting on an existing machine, `machines` work under
the same `deep` row. In-game assertion: with a coal in the fuel slot and the
mode `never_active`, `ctl block` stays `powered=false` and the bank beside it
does not rise over 100 ticks; after switching the mode to `always_active` (a
real screen click), `ctl block` reads `powered=true` and the bank rises. The
SELFTEST inverts the never_active assertion. After it: the alloy smelter's
three-mode widget.

## The Stirling generator's redstone picker (0.2.30, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). Gap 7
follow-up: the Stirling generator's **redstone picker** - the four upstream
`RedstoneControl` modes on its screen, which decide whether the generator
takes fuel and whether a burning one shows `powered=true` at all
(`isActive()` is `canAct() && burnTime > 0`). Package **0.2.30** (was 0.2.29).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.29** (`kind = "native-mod"`, owners `["AdLf0208"]`, file
`enderio.hmod`, sha256 `56b916fc…`), no open `submit/enderio-*` PR
(`gh pr list --state open` on `AdLf0208/ender_io` and a `horizon-mods` search
both `[]`; the GitLab mirror has no open `enderio` MR either), so 0.2.30 is
unused. The delivered package at the gate was 252,552 B, sha256
`56b916fcc4c8ac75f524946d5eaf765b990e7da12a03133fe7905b4af1bcf2b5`, the
manifest 0.2.29. No PR action in this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at `9d35cac`, read from the local upstream clone:

| Fact | Citation |
|---|---|
| A machine's fresh redstone control is `ALWAYS_ACTIVE` (not the conduit's never-active default - a different class) | `foundation/block/entity/MachineBlockEntity.java:86` |
| `isRedstoneBlocked = !redstoneControl.isActive(isRedstonePowered())`, and `canAct()` is `!isRedstoneBlocked()` | `MachineBlockEntity.java:477`, `:164` |
| The four modes are `isActive(hasSignal)` lambdas: always `true`, the signal, its inverse, never | `api/io/RedstoneControl.java` |
| The Stirling's generation block ignores redstone ("We ignore redstone control here"); only the fuel intake is `if (canAct())` | `content/machines/stirling_generator/StirlingGeneratorBlockEntity.java` |
| `isActive()` is `canAct() && isGenerating()` (`burnTime > 0`) | same file |
| The mode saves under `RedstoneControl` as its serialized name and loads in `loadAdditional` | `foundation/MachineNBTKeys.java:13`, `MachineBlockEntity.java:548,605-608` |
| The screen's picker is a 16x16 `RedstoneControlPickerWidget` at `(imageWidth - 6 - 16, 6)`, cycling on press (`selectNext(button != RIGHT)`, `shouldAdvanceOnPress = true`) | `client/.../StirlingGeneratorScreen.java`; `core/.../BaseEnumPickerWidget.java` |

### The change

- `src/runtime.rs`: `STIRLING_REDSTONE_KEY` (`RedstoneControl`),
  `STIRLING_REDSTONE_DEFAULT` (`AlwaysActive`), `stirling_redstone` (saved
  name -> mode, unknown/absent -> default), `stirling_can_act` (upstream
  `canAct()`), `stirling_powered(burn_time, can_act)` (`isActive()`), the
  `can_act` argument of `stirling_tick_with` gating **only** the fuel intake,
  the picker (`STIRLING_REDSTONE_WIDGET` at 154,6, `stirling_redstone_at`,
  `stirling_redstone_next`, `stirling_redstone_fill`, `stirling_redstone_label`),
  the fourth menu data slot (`STIRLING_DATA_REDSTONE`, `STIRLING_DATA_SLOTS = 4`,
  `stirling_write_data(..., control)`) and five new tests.
- `src/support.rs`: `saved_redstone_control` reads the saved name; the tick
  reads the mode and `level.has_neighbor_signal`, computes `can_act`, passes
  it to the tick, writes `powered` from `stirling_powered(burn, can_act)` and
  the mode into the menu data; the screen draws the picker 16x16 at the
  panel's top-right, `screen_click` maps a press to the next mode's button id,
  `screen_tooltip` names the mode, `menu_button` writes the `RedstoneControl`
  tag; `/enderio info` prints `Redstone: <mode>`.
- Content: `data/enderio/horizon/menu/stirling_generator.json` now declares
  **4** data slots.
- `tools/e2e.sh`: leg AO (after AM): a fresh generator (84,8) + bank (85,8),
  the menu opened, one right click sets never_active, a coal in the fuel slot
  neither ignites nor makes FE over 100 ticks (powered=false, bank 0 -> 0,
  coal kept), one left click sets always_active, the coal ignites
  (powered=true) and the bank rose to 2,360 FE; the picker's frame shot in the
  same leg; the SELFTEST inverts the never_active read.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.30),
  `RECEIPT.md`.

### Recorded deviations

- The picker is a **cycle press** with a coloured mode initial, not upstream's
  per-mode icon textures; upstream's expanded selection screen
  (`BaseEnumPickerWidget`'s `SelectionScreen`) is **not ported** - a left
  press advances one mode and a right press retreats one.
- The picker's tooltip is the mode's upstream name, not the localized
  `redstone_control.*` component (the port carries no lang key for it).
- The activity indicator and the IO overlay stay unported, as recorded in 0.2.27.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.29 section: **145 passed** at `7ec3f5b`. (A first
push, run **50603593013**, was red at `fmt` only - hand-written formatting
under the no-local-rustfmt rule - so it carries no test evidence; the red
below is the next run.)

RED with the five new tests in and the new API stubbed (`stirling_powered`
ignoring its gate, the intake ungated, the picker hit/cycle inert, the mode
not written to the data), hosted run **50604387207** (`unit.log`
`EXIT:101`): **145 passed; 5 failed** - exactly
`a_redstone_blocked_stirling_generator_takes_no_fuel_but_finishes_its_burn`,
`the_stirling_generator_is_unpowered_while_its_redstone_control_blocks_it`,
`the_stirling_generator_reads_its_saved_redstone_control_with_the_machines_default`,
`the_stirling_pickers_press_cycles_the_four_modes_and_hits_its_square` and
`the_stirling_menu_data_carries_the_redstone_mode`; the e2e job was skipped by
the `needs: ladder` gate.

Green: run **50606403962** - **150 passed, 0 failed, 0 warnings**; e2e `PASS`
+ `EXIT:0`; SELFTEST `EXIT:1` (below).

### Ladder (pin `7ec3f5b`, hosted)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`
(push-triggered run; `gh-slice.sh route` at the time: GH queued fallback,
Sengi credits-exhausted, Groundbox quota-exhausted, Circle token invalid); run
**50606403962** `conclusion=success`. Test branch `test/github-actions-enderio`
on `AdLf0208/ender_io` @ `50aa8e07f6b5930694f14a4e4dc1675b9d2bec0b` carried
the exact slice bytes.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **150 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **257,298 B**, version inside `0.2.30`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `7d713aff8399fbdb51f946512fa687e76ca14ae5e81164a25112c767ae557d28` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 17 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50606403962, leg AO)

```
== AO: the Stirling generator's redstone picker gates fuel intake ==
  panel origin: 125,37
  mode at open: always_active
  after one right click: never_active
  never_active: state enderio:stirling_generator[facing=north,powered=false], bank 0
  after 100 ticks: state enderio:stirling_generator[facing=north,powered=false], bank 0 FE, coal left 1
  after one left click: always_active
  after always_active: state enderio:stirling_generator[facing=north,powered=true]
  bank after always_active: 2360 FE
  Stirling picker screenshot: .../stirling-ao.png
```

The two clicks are real client presses on the drawn widget (`ctl click-at` at
the panel origin + (162, 14)), and each mode was read back from `/enderio
info`, not from the click's assumption. Under never_active the coal stayed in
the slot and the bank stayed at 0 for 100 ticks - the intake gate; under
always_active the coal ignited on the next tick and the bank rose in 40 FE
steps (2,360 = 59 ticks x 40). The SELFTEST run fails first at AN's inversion,
before AO is reached, and AO carries its own inversion for a run that starts
later in the file.

Visual: screenshots read-open 17 frame(s), sha256 b3b3184e..., 7b4a5b34..., 6b1ca665..., 93aa5272..., 9918ef76..., f19e5c01..., 5368bfc4..., 4c156804..., 8f691642..., 5abb3fd0..., f0a49f0f..., 4a25b983..., 2610fb17..., 1ec3161b..., a9b6a7b0..., b71abc11..., 3ed084bc..., verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

(The 17 frames of run 50606403962 are mirrored in
`../_shared/evidence/enderio/shots-50606403962/`, read open against each
leg's parsed assertions and deleted, with `shots-manifest.txt` and
`visual-verdict.txt` kept. `stirling-ao.png` shows the green "A" picker at the
panel's top-right with its "Redstone: always_active" tooltip, the burning fuel
slot and the bank's 2,360 FE chat line; the other 16 agree with their legs
(AK's bank 19200, AL's 274/480 menu, AM's 100800/576000 octadic readout, AN's
lit vs plain front, and the mill/smelter/conduit families).)

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **redstone picker on the Stirling screen** (upstream `RedstoneControlPickerWidget`) | **tested** | unit `the_stirling_pickers_press_cycles_the_four_modes_and_hits_its_square`; AO: one right click always_active -> never_active, one left click back; the frame read open |
| **fuel intake gated by the mode** (upstream `canAct()`) | **tested** | unit `a_redstone_blocked_stirling_generator_takes_no_fuel_but_finishes_its_burn`; AO: never_active + coal -> powered=false, bank 0 -> 0, coal kept over 100 ticks; then always_active -> powered=true, bank 2,360 |
| **generation ignores the mode** (upstream's own comment) | **tested (unit)** | the same unit test: a burning generator keeps burning and generating under a blocking mode |
| **`powered` is `canAct() && burning`** | **tested** | unit `the_stirling_generator_is_unpowered_while_its_redstone_control_blocks_it`; AN (always active) + AO (never_active hides it, always_active shows it) |
| **the saved mode** (`RedstoneControl` name, machine default) | **tested** | unit `the_stirling_generator_reads_its_saved_redstone_control_with_the_machines_default`; AO reads the mode back through `/enderio info` after each click |
| the picker's menu data slot | **tested** | unit `the_stirling_menu_data_carries_the_redstone_mode`; the frame's picker initial and colour |
| upstream's expanded selection screen | **not ported** | deviation above (cycle press only) |
| upstream's per-mode icon textures | **not ported** | deviation above (drawn initial) |
| activity indicator / IO overlay | **not ported** | as 0.2.27 |

### Upstream defect check

No upstream defect found: the "ignore redstone for generation" asymmetry is
deliberate upstream behaviour with its own comment, and the port reproduces
it rather than "fixing" it. `powered` follows `isActive()` in the upstream
order, and the mode is saved under upstream's own key and name.

### Changelog (0.2.30)

> **0.2.30 - the Stirling generator's redstone picker.** The screen's
> top-right picker cycles the four upstream modes (a left press advances, a
> right one retreats) and saves the mode in the block entity, as upstream's
> `RedstoneControlPickerWidget` does. The mode gates fuel intake
> (`canAct()`); a burn already going keeps burning and generating (upstream's
> own comment), and the `powered` state is lit only while the mode allows it
> (`isActive()`). Proven in game: with never_active and a coal in the slot
> the generator stayed powered=false, made no FE and kept its coal for 100
> ticks; one left click to always_active ignited it (powered=true) and the
> bank rose to 2,360 FE; the picker's frame was read open. Package:
> **257,298 B**, sha256
> `7d713aff8399fbdb51f946512fa687e76ca14ae5e81164a25112c767ae557d28`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The alloy smelter's **three-mode widget** (upstream `AlloySmelterModeWidget`
at `(imageWidth - 6 - 16, 6 + 55)`, the modes `FURNACE`/`ALL`/`ALLOYS` - the
`canSmelt`/`canAlloy` pair decides which recipes the machine accepts). Why it
fits the tier: a screen widget + a block-entity setting on an existing
machine, the same shape as this slice. In-game assertion: with the smelter's
inputs holding a smeltable-only pair (e.g. raw iron) and 64,000 FE pushed, in
`ALLOYS` mode the output stays empty and the inputs stay over 100 ticks; after
a real `ctl click-at` on the mode widget to `FURNACE`, the same input smelts to
exactly 1 iron ingot for the vanilla recipe's FE, and `ctl screen` reads the
output slot's id/count; the SELFTEST inverts the `FURNACE` read.

## The alloy smelter's mode widget (0.2.31, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 5's follow-up for the alloy smelter: its
**three-mode widget** - upstream's `AlloySmelterModeWidget` at
`(imageWidth - 6 - 16, 6 + 55)` with the modes `FURNACE`, `ALL` and `ALLOYS`,
whose `canSmelt`/`canAlloy` pair decides which recipes the machine accepts -
plus vanilla smelting recipes folded into the smelter (upstream's
`RecipeManagerMixin`). Package **0.2.31** (was 0.2.30).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.30** (`kind = "native-mod"`, owners `["AdLf0208"]`, sha `7d713aff…`), no
open `submit/enderio-*` PR (`gh pr list --search enderio --state open` -> `[]`),
so **0.2.31 is unused** on main and in any open PR. No PR action in this slice;
the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| `AlloySmelterMode`: `FURNACE(0,"furnace",canAlloy=false,canSmelt=true)`, `ALL(1,"all",true,true)`, `ALLOYS(2,"alloys",true,false)` | `content/machines/alloy/AlloySmelterMode.java:24-34,49-62` |
| The field default is `ALL`; it saves as the ordinal under `Mode` and an unknown id keeps the default (the load catches `IndexOutOfBoundsException`) | `AlloySmelterBlockEntity.java:66,344,354-357`; `MachineNBTKeys.java:10` |
| `findRecipe` rejects a smelting recipe when `!canSmelt()` and an alloy recipe when `!canAlloy()` | `AlloySmelterBlockEntity.java:329-331` |
| Vanilla `SmeltingRecipe`s are converted into `AlloySmeltingRecipe`s (`isSmelting` true) with `vanillaItemEnergy` (1,500) and appended to the alloy recipe type | `mixin/RecipeManagerMixin.java:37-64`; `EnergyConfig.java` (`ALLOY_SMELTER_VANILLA_ITEM_ENERGY = 1_500`) |
| A smelting craft consumes up to three matching items (last slot first) and multiplies the output by them; an alloy craft consumes each ingredient's count | `AlloySmelterBlockEntity.java:222-291` |
| `acceptSlotInput` also gates what may enter the inputs by the mode (smeltable items must all be the same) | `AlloySmelterBlockEntity.java:157-178` |
| The mode widget is 16 x 16 at `(imageWidth - 6 - 16, 6 + 55)`, cycles on press (`selectNext(button != RIGHT)`) and its tooltip is the mode component | `client/.../AlloySmelterScreen.java:57-58`; `AlloySmelterModeWidget.java`; `BaseEnumPickerWidget` |

### The change

- `src/runtime.rs`: `AlloySmelterMode` (`Furnace`/`All`/`Alloys`, `saved`,
  `from_saved`, `name`, `named`, `can_smelt`, `can_alloy`), `ALLOY_MODE_DEFAULT`
  (`All`), `ALLOY_MODE_KEY` (`Mode`), `alloy_mode_accepts`;
  `ALLOY_SMELTER_VANILLA_ITEM_ENERGY` (1,500); `AlloyRecipe.smelting` and
  `AlloyCraft { output, output_count, consumed }`; `alloy_craft` (the alloy
  multiset match, or the smelting rule: every non-empty slot matches the one
  ingredient, at least one item, up to three consumed from the last slot
  first, output multiplied), `alloy_matches` on it, `alloy_output_fits` on the
  craft, and the smelting branch of `alloy_consume`. The widget:
  `ALLOY_MODE_WIDGET` ([154, 61, 16, 16], with compile-time panel bounds),
  `alloy_mode_at`, `alloy_mode_next`, `alloy_mode_fill`, `alloy_mode_label`;
  `ALLOY_DATA_MODE` (3) and `ALLOY_DATA_SLOTS` (4); `alloy_write_data` takes
  the mode.
- `src/support.rs`: `saved_alloy_mode` reads the `Mode` int (absent, damaged
  or unknown = `ALL`); `VANILLA_SMELTING_TYPE` and `smelting_recipe` convert a
  vanilla smelting recipe to the alloy shape (its typed ingredient, its result
  stack, 1,500 FE, `smelting: true`); the tick searches the alloy files only
  while `can_alloy()` and vanilla's smelting recipes only while `can_smelt()`,
  checks the output fit against the craft's real count and produces it; the
  screen draws the mode widget (edge, mode colour, initial), and implements
  `screen_click` (the next mode's id as the menu button), `screen_tooltip`
  (`Mode: <name>`) and `menu_button` (writes `Mode`); `/enderio info` on the
  smelter prints `Machine:`, `Energy:` and `Mode:`.
- Content: `data/enderio/horizon/menu/alloy_smelter.json` `data_slots` 3 -> 4.
- `tools/e2e.sh`: leg AP and the SELFTEST/PASS text.

### Recorded deviations

- **The input slots are not gated by the mode.** Upstream's `acceptSlotInput`
  refuses a smeltable item while the mode is `ALLOYS`; the pin has no per-slot
  placement predicate (the same gap the Stirling fuel slot records), so the
  item enters and the tick simply refuses the recipe.
- **The widget is a coloured initial, not upstream's mode icon textures** (as
  the redstone picker): `F` orange, `A` green, `Y` purple; upstream's expanded
  selection screen is not ported - a left press advances, a right one retreats.
- **Vanilla smelting recipes are converted at tick time** from the live recipe
  table rather than once at load (`RecipeManagerMixin`); the observable result
  is the same and a data pack change is picked up.
- **Alloy files are searched before vanilla's smelting recipes**; upstream keeps
  them in one type list whose order is not specified. No rig here matches both.
- **An absent `Mode` tag reads `ALL`** (the field default). Upstream's
  `getInt` would read 0 (`FURNACE`) for an absent tag; a world from before the
  widget keeps crafting both kinds here, which is the field's own default.
- **The smelter's redstone picker is still not ported** (`canAcceptTask` checks
  `!isRedstoneBlocked()` upstream); the mode widget is this slice.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.30 section: **150 passed** at `7ec3f5b`. RED
first with the seven new tests in and the new surface absent (the campaign's
compile-red form), hosted (run **50612234031**, `fmt` `EXIT:0`, `unit.log`
`EXIT:101`): **72 errors** - `E0425 cannot find function saved_alloy_mode /
alloy_craft / alloy_mode_at / ...`, `E0433 cannot find type AlloySmelterMode`
and `E0560 no field smelting ... AlloyRecipe` - the e2e job was skipped by the
`needs: ladder` gate.

Kept attempts before the green: run **50614168424** died at `fmt` `EXIT:1`
(four diffs: the import repack, the `screen_click` signature, the `put` call
and the `fits` chain; applied verbatim); run **50614637479** ladder red at
`unit.log` `EXIT:101` - `E0425 ALLOY_DATA_SLOTS` in a support test and
`E0308` (`*slot = None` on the shadowed `&mut MachineSlot` in the smelting
consume loop); both fixed.

Green: run **50618652099** - **157 passed, 0 failed, 0 warnings**; e2e `PASS`
+ `EXIT:0`; SELFTEST `EXIT:1` (below). One harness sequencing defect was found
by the first full e2e (run 50616309229): the raw iron was loaded while the
mode still read `ALL`, so 100 FE of progress was spent before the click to
`ALLOYS` reset it and the craft ended at 62,400 instead of 62,500. The leg now
clicks to `ALLOYS` before loading anything, and the `ALLOYS` phase also
asserts the FE unchanged (64,000).

### Ladder (pin `7ec3f5b`, hosted)

`ROUTE_DECISION` absent: the run is the push-triggered twin of `prepare`'s push
(no dispatch), GitHub-hosted `ubuntu-24.04`. Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`98e2ff89de533575ebc52946c926ae225acaca6f` carried the exact slice bytes; run
**50618652099** `conclusion=success` (created 11:22Z, completed 11:53Z).

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **157 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **262,223 B**, version inside `0.2.31`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `ab73d7e09982c783968a7bf380087dba144c7e51abafde83769462cd44d3505d` (both builds and the deployed file) |
| e2e default (control + every leg A-AP + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 18 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game (leg AP, run 50618652099)

```
== AP: the alloy smelter's mode widget gates smelting and alloying ==
  panel origin: 125,16
  mode at open: all
  after one left click: alloys
  alloys mode after 100 ticks: raw iron 1, iron ingot 0, energy 64000
  after another left click: furnace
  furnace mode: output [{"slot":303,"item":"minecraft:iron_ingot","count":1}], energy 62500, raw iron left 0
```

Every reading is parsed: the mode is `/enderio info`'s `Mode:` line, the input/output counts are `ctl container` sums, the buffer is `/enderio energy`'s chat line, and the output is the `ctl screen` slot JSON. Two real `ctl click-at` presses on the drawn widget moved `all -> alloys -> furnace` (each read back). Under `alloys` the raw iron and the 64,000 FE stayed for 100 ticks (five times the 75-tick craft) with the output empty; under `furnace` the same input smelted to exactly one iron ingot for 1,500 FE (64,000 -> 62,500) and the input was consumed. Each phase would fail if the mode gate, the smelting conversion or the widget's button write were dropped: with no gate `alloys` would smelt the iron, and the 62,500 read proves the vanilla recipe's per-item cost, not the alloy 3,200. `SELFTEST=1` inverts AN's earlier assertion first, so the inverted run exits before AP; AP carries its own inversion for a run starting later in the file.

Visual: screenshots read-open 18 frame(s), sha256 0e875f46..., 20718cfa..., 4de00fda..., 178944f1..., 10ef60f5..., 19950283..., d123c7f7..., bee840fa..., 2747e576..., eae8bf2c..., aba8a68c..., 27bdc811..., 13c3aa34..., af8c4926..., 70c7e9ad..., 1141eeca..., ba995d94..., 1b4b9721..., verdict recorded, PNGs deleted
CI: backend=github (push-triggered run 50618652099, runner ubuntu-24.04); single backend: no other backend tried

The 18 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50618652099/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `alloy-ap.png` shows the Alloy Smelter screen with
the orange `F` mode widget and its `Mode: furnace` tooltip, the iron ingot in
the output slot, the near-full energy bar and the `Mode: furnace` chat line -
agreeing with AP; the other 17 are the earlier legs' frames, each agreeing
with its leg (the smelter energies 62,400/60,800 and its mid-craft menu, the
SAG menu and ball readouts, the Stirling burn/capacitor/picker reads and the
lit/idle fronts, the bundle info, the energy push and refusal, the facade,
fluid, conduit-screen and bank frames).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **mode widget on the alloy screen** (three modes, cycle press, saved) | **tested** | unit `the_mode_widget_press_cycles_the_three_modes_and_hits_its_square`, `the_alloy_modes_keep_upstreams_ids_names_and_pairs`; AP `all -> alloys -> furnace` by real clicks, each read back by `/enderio info`; support `the_alloy_mode_round_trips_through_the_saved_compound`; frame `alloy-ap.png` read open |
| **mode gates the recipe kinds** (`canSmelt`/`canAlloy`) | **tested** | unit `a_mode_accepts_only_the_recipes_it_can_run`; AP: `alloys` kept the raw iron, made no output and spent no FE over 100 ticks, `furnace` then crafted it |
| **vanilla smelting recipes folded in** (1,500 FE, up to three items, multiplied output) | **tested** | unit `a_smelting_recipe_matches_one_ingredient_across_slots_and_scales_its_output`, `smelting_consumption_takes_the_matched_items_from_the_last_slot_first`; AP: 1 iron ingot for exactly 1,500 FE |
| **the menu's mode data slot** | **tested** | unit `the_alloy_menu_data_carries_progress_total_energy_and_mode_to_the_wire`; support `the_alloy_menu_declares_the_modes_data_slot` |
| the capacitor-scaled smelting usage | **unit only** | `capacitor_quadratic(20, level)`; AP runs no capacitor |
| per-slot input acceptance by mode | **not ported** | pin gap (deviation above) |
| the smelter's redstone picker | **not ported** | next slice |
| alloy system's remaining items, other machines | **not ported** | gaps 5-7 remainder, unchanged |

### Upstream defect check

No upstream defect found in this family: the mode pairs, the 1,500 FE per vanilla craft, the up-to-three item consumption with the multiplied output and the widget's cycle are upstream's own rules, ported as written. The absent-tag default difference is a recorded deviation of this port's save format, not a defect fix.

### Changelog (0.2.31)

> **0.2.31 - the alloy smelter's mode widget.** The smelter screen's
> `(154, 61)` widget cycles upstream's three modes (a left press advances, a
> right one retreats) and saves the mode in its block entity: `furnace`
> accepts only vanilla smelting recipes, `all` (the default) both, `alloys`
> only alloy smelting recipes. Vanilla smelting recipes are folded in as
> upstream does: one ingredient, up to three items consumed per craft
> (multiplying the output) for 1,500 FE. Proven in game: clicked to
> `alloys`, a raw iron with 64,000 FE pushed stayed untouched (output empty,
> no FE spent) for 100 ticks; clicked to `furnace`, the same item smelted to
> exactly one iron ingot for 1,500 FE (62,500 left). Recorded deviations: the
> input slots are not gated by the mode (no per-slot predicate at the pin),
> the widget is a coloured initial rather than upstream's icon textures, and
> an absent saved mode reads `all`. Package: **262,223 B**, sha256
> `ab73d7e09982c783968a7bf380087dba144c7e51abafde83769462cd44d3505d`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **alloy smelter's redstone picker** - the remaining widget on its screen,
the same shape the Stirling's (0.2.30) proved: upstream's
`RedstoneControlPickerWidget` at `(imageWidth - 6 - 16, 6 + 55 - (16 + 2))`
gating `canAcceptTask` (`hasEnergy() && !isRedstoneBlocked()`). Why it fits
the tier: a screen widget + a block-entity setting on an existing machine. In
game assertion: with the red dye alloy recipe's inputs and 64,000 FE in the
smelter, set the picker to `never_active` with a real click: nothing crafts
over 100 ticks (output empty, inputs kept, FE unchanged); click it on to
`always_active`: 12 red dye appear and exactly 1,600 FE are spent, while
`/enderio info` reads `Redstone: <mode>` after each click. The SELFTEST
inverts the `always_active` read. After it: the SAG mill's powered state and
active front (upstream's shared `ProgressMachineBlock`), then the remaining
machines.

## The alloy smelter's redstone picker (0.2.32, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The alloy
smelter's remaining screen widget: upstream's `RedstoneControlPickerWidget`,
the four `RedstoneControl` modes gating `canAcceptTask`
(`hasEnergy() && !isRedstoneBlocked()`). Package **0.2.32** (was 0.2.31).

Merge state measured at gate (2026-12-20): registry `main` entry head
**0.2.31** (`kind = "native-mod"`, owners `["AdLf0208"]`, sha `ab73d7e0…`), no
open `submit/enderio-*` PR (`gh pr list --search enderio --state open` -> `[]`;
the 0.2.31 PR #3322 merged), so **0.2.32 is unused** on main and in any open PR.
No PR action in this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| `canAcceptTask()` is `hasEnergy() && !isRedstoneBlocked()` | `content/machines/alloy/AlloySmelterBlockEntity.java:81-82` |
| `serverTick` runs `craftingTaskHost.tick()` only `if (canAct())`, and `canAct()` is `!isRedstoneBlocked()` | `AlloySmelterBlockEntity.java:110`; `MachineBlockEntity.java:159-164` |
| A machine's fresh redstone control is `ALWAYS_ACTIVE`; `checkIsRedstoneBlocked` sets `isRedstoneBlocked = !redstoneControl.isActive(isRedstonePowered())` | `MachineBlockEntity.java:86-87,477-478` |
| The four modes are `isActive(hasSignal)` operators: always `true`, the signal, its inverse, never | `api/io/RedstoneControl.java:23-26` |
| The mode saves under `MachineNBTKeys.REDSTONE_CONTROL` as its serialized name and loads in `loadAdditional` | `MachineNBTKeys.java:13`; `MachineBlockEntity.java:548,605-608` |
| `isActive()` is `canAct() && hasEnergy() && craftingTaskHost.hasTask()` | `AlloySmelterBlockEntity.java:200` |
| The menu syncs the control as its own `EnumSyncSlot` (`MachineMenu`), beside the alloy's progress and mode slots | `MachineMenu.java:38`; `AlloySmelterMenu.java:30-32` |
| The picker is a 16x16 `RedstoneControlPickerWidget` at `(imageWidth - 6 - 16, 6 + 55 - (16 + 2))`, cycling on press (`selectNext(button != RIGHT)`, `shouldAdvanceOnPress = true`) | `AlloySmelterScreen.java:57-58`; `RedstoneControlPickerWidget.java`; `BaseEnumPickerWidget.java` |

### The change

- `src/runtime.rs`: the machine-generic redstone rules (`MACHINE_REDSTONE_KEY`,
  `MACHINE_REDSTONE_DEFAULT`, `machine_redstone`, `machine_can_act`) and picker
  helpers (`redstone_picker_next/fill/label`) factored out of the Stirling's
  0.2.30 code so both machines share one implementation; the smelter's
  `alloy_can_accept_task(energy, control, has_signal)`; `ALLOY_REDSTONE_WIDGET`
  (`[154, 43, 16, 16]`, with compile-time panel bounds), `alloy_redstone_at`,
  `ALLOY_REDSTONE_BUTTON_BASE`/`_LAST` (4..=7, the mode widget keeps 0..=2 on
  the one menu-button channel); `ALLOY_DATA_REDSTONE` (4) and
  `ALLOY_DATA_SLOTS` (5); `alloy_write_data` takes the control.
- `src/support.rs`: `saved_redstone_control` reads the shared key; the smelter
  tick reads the control and the block's neighbour signal, gates its per-tick
  FE usage on `alloy_can_accept_task` (a blocked machine keeps its progress
  but advances none) and writes the control into the menu data; the screen
  draws the picker above the mode widget, maps its press to the next mode's
  button id, tooltips it as `Redstone: <mode>`, and the menu button saves the
  `RedstoneControl` name; `/enderio info` on the smelter prints
  `Redstone: <mode>`.
- Content: `data/enderio/horizon/menu/alloy_smelter.json` `data_slots` 4 -> 5.
- `tools/e2e.sh`: leg AQ and the SELFTEST/PASS text.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.32),
  `RECEIPT.md`.

### Recorded deviations

- The picker is a **cycle press** with a coloured mode initial, not upstream's
  per-mode icon textures; upstream's expanded selection screen
  (`BaseEnumPickerWidget`'s `SelectionScreen`) is not ported - a left press
  advances one mode and a right press retreats one.
- The picker's tooltip is the mode's upstream name, not the localized
  `redstone_control.*` component (the port carries no lang key for it).
- The mode widget and the redstone picker share one menu-button id channel
  with a 4-offset; upstream sends each widget's value through its own
  `EnumSyncSlot`, which the pin's mod menu API does not expose.
- Upstream syncs the control through the menu's own slot every tick; the port
  writes it into a menu data slot from the block entity tick (the same shape
  as the Stirling's 0.2.30 picker).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.31 section: **157 passed** at `7ec3f5b`. RED with
the new tests in and the new API stubbed (`alloy_can_accept_task` ignoring the
control, `alloy_redstone_at` inert, the control not written to the data),
hosted run **50625600412** (`unit.log`
`EXIT:101`): **156 passed; 3 failed** - exactly
`a_redstone_blocked_alloy_smelter_accepts_no_task`,
`the_alloy_menu_data_carries_progress_total_energy_mode_and_redstone_to_the_wire`
and `the_alloy_redstone_picker_press_cycles_the_four_modes_and_hits_its_square`;
the e2e job was skipped by the `needs: ladder` gate. (A first push, run
**50624719212**, was red at `fmt` only - hand-written formatting under the
no-local-rustfmt rule - so it carries no test evidence.)

Green: run **50629174169** - **159 passed, 0 failed, 0 warnings**; e2e `PASS`
+ `EXIT:0`; SELFTEST `EXIT:1` (below). An earlier green run **50626409153**
carried the same package bytes; the final run re-ran after `tools/e2e.sh`'s
PASS summary was extended with the AQ leg (the harness is not packed, so the
package stayed byte-identical across both).

### Ladder (pin `7ec3f5b`, hosted)

`ROUTE_DECISION` absent: the run is the push-triggered twin (no dispatch), and
`gh-slice.sh route enderio --kind full` before it answered
`ROUTE_BACKEND=github`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`, rationale "github
primary (pipeline order: 1 GitHub Actions, ... GH active 16/20, GH core 83%)".
Test branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`ee93f946d41e83c9acbadb15a8ad95b62e88016e` carried the exact slice bytes; run
**50629174169** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **159 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **264,151 B**, version inside `0.2.32`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `9dc71a7036ed03f7cd886675ed650c31d766e4127ab9abeebcb9ee8fe91732de` (both builds, the deployed file, and run 50626409153's identical package) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 19 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game (leg AQ, run 50629174169)

```
== AQ: the alloy smelter's redstone picker gates its crafting ==
  panel origin: 125,16
  redstone at open: always_active
  after one right click: never_active
  never_active after 100 ticks: red dye 0, beetroot 1, energy 64000
  after one left click: always_active
  always_active: red dye 12, energy 62400, beetroot left 0
  alloy redstone-picker screenshot: .../alloy-aq.png
```

The two clicks are real client presses on the drawn widget (`ctl click-at` at
the panel origin + (162, 51)), and each mode was read back from `/enderio
info`'s `Redstone:` line, not from the click's assumption. Under never_active
the red dye recipe's inputs (beetroot 1, clay 3, egg 6) and the pushed 64,000
FE stayed exactly as loaded for 100 ticks - five times the 80-tick craft - with
the output empty; under always_active the same inputs made 12 red dye and the
buffer read 62,400, exactly the recipe's 1,600 FE. Both phases would fail if
the gate were dropped (never_active would craft) or the usage were wrong
(always_active would not spend exactly 1,600). `SELFTEST=1` inverts AN's
earlier assertion first, so the inverted run exits before AQ; AQ carries its
own inversion for a run starting later in the file.

Visual: screenshots read-open 19 frame(s), sha256 565ad834..., d94207f4..., fcc75ec5..., verdict recorded, PNGs deleted
CI: backend=github (route before dispatch: ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH active 16/20 core 83%; run 50629174169 is the push-triggered twin, no dispatch ROUTE_DECISION line); single backend: no other backend tried

The 19 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50629174169/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `alloy-aq.png` shows the Alloy Smelter screen with
the green `A` redstone picker at (154, 43), its `Redstone: always_active`
tooltip, the green `A` mode widget below it, 12 red dye in the output and the
6240x FE chat read - agreeing with AQ; the other 18 are the earlier legs'
frames, each agreeing with its leg (the smelter energies, the SAG menu and
ball reads, the Stirling burn/capacitor/picker reads, the conduit screen, the
bundle info, the energy push and refusal, the facade and fluid frames).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **redstone picker on the alloy screen** (upstream `RedstoneControlPickerWidget`) | **tested** | unit `the_alloy_redstone_picker_press_cycles_the_four_modes_and_hits_its_square`; AQ: one right click always_active -> never_active, one left click back, each read by `/enderio info`; frame `alloy-aq.png` read open |
| **canAcceptTask gating** (`hasEnergy() && !isRedstoneBlocked()`) | **tested** | unit `a_redstone_blocked_alloy_smelter_accepts_no_task`; AQ: never_active kept the inputs, the empty output and the 64,000 FE over 100 ticks, always_active then crafted |
| **the saved control** (`RedstoneControl` name, machine default) | **tested** | the Stirling's `machine_redstone` unit test and support `saved_redstone_control`; AQ reads the mode back after each click |
| **the menu data slot** | **tested** | unit `the_alloy_menu_data_carries_progress_total_energy_mode_and_redstone_to_the_wire`; support `the_alloy_menu_declares_the_mode_and_redstone_data_slots` |
| upstream's expanded selection screen | **not ported** | deviation above (cycle press only) |
| upstream's per-mode icon textures | **not ported** | deviation above (drawn initial) |
| activity indicator / IO overlay | **not ported** | as 0.2.27 |

### Upstream defect check

No upstream defect found in this family: `canAcceptTask` and `canAct` are consistent (the task host checks the first, the tick the second), the picker's cycle order is the enum's own declaration order, and the mode is saved under upstream's key and name. The Stirling's "ignore redstone for generation" asymmetry is deliberate upstream behaviour and stays reproduced.

### Changelog (0.2.32)

> **0.2.32 - the alloy smelter's redstone picker.** The smelter screen's
> `(154, 43)` picker cycles the four upstream redstone modes (a left press
> advances, a right one retreats) and saves the mode in its block entity, as
> upstream's `RedstoneControlPickerWidget` does. The mode gates
> `canAcceptTask` (`hasEnergy()` and not redstone-blocked): a blocked machine
> advances no craft but keeps its progress, and the picker's own value is
> synced through the menu. Proven in game: with the red dye recipe's inputs
> and 64,000 FE pushed, never_active left the output empty, the inputs and the
> buffer untouched for 100 ticks; one left click to always_active made 12 red
> dye for exactly the recipe's 1,600 FE (62,400 left). Package: **264,151 B**,
> sha256 `9dc71a7036ed03f7cd886675ed650c31d766e4127ab9abeebcb9ee8fe91732de`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **SAG mill's powered state and active front** - upstream's shared
`ProgressMachineBlock`: `powered` is `isActive()` (`canAct() && hasEnergy() &&
craftingTaskHost.hasTask()`), and the front model switches to the animated
active texture while it is lit, exactly the shape the Stirling proved in 0.2.29
and the smelter family reuses. Why it fits the tier: a block state + model
variant on the existing machine, no new API. In game assertion: place the SAG
mill with 64,000 FE pushed and a coal in the input, read
`ctl block` -> `enderio:sag_mill[facing=..., powered=true]` mid-grind, then
`powered=false` once the craft completes (and `powered=false` with no energy or
no input); frame the active front in the same leg and invert the powered read in
the SELFTEST.

## SAG mill powered state and active front (0.2.33, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; the manifest was
already at this pin, so no recut). Gap 5's remainder for the SAG mill:
upstream's shared `ProgressMachineBlock` powered state and the active front
model. Package **0.2.33** (was 0.2.32).

Merge state measured at gate (2026-12-20): GitHub mirror `main` head is
`0.2.8` (GitLab `main` head `0.2.2`), and PR **#3355**
(`Update enderio 0.2.32`, branch `submit/enderio-0.2.32`) is **open** - so
**0.2.33 is unused** on main and in the open PR. No PR action in this slice.
Gate log: `../_shared/evidence/enderio/sagpowered-0.2.33/gate.log`.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### Gate verdicts (logged first, before any edit)

| Question | Verdict | Evidence |
|---|---|---|
| Licence | rank 0, dispatchable | `licence-gate.py enderio` exit 0 (`Unlicense status=ported`) |
| Registry route | ours on main, Update never Add | `dispatch-gate.py enderio` exit 0 (`OURS on main (status=ported)`) |
| `powered` state property | expressible | `state_properties` boolean (the Stirling generator's carried declaration) |
| Active front model | expressible | blockstate variant per `powered` value; the jar's `sag_mill_active.json` is a parent override |
| Tick write | expressible | `host.set_block_property(pos, "powered", ...)` (the Stirling's AN leg) |
| Redstone control for the SAG mill | default only | no picker or command is ported for the SAG mill; `saved_redstone_control` reads `always_active` unless the block entity's data carries another |

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, read in place at
`../_shared/upstream/enderio`):

| Fact | Citation |
|---|---|
| `ProgressMachineBlock` registers `POWERED = BlockStateProperties.POWERED`, default false | `foundation/block/ProgressMachineBlock.java` |
| Every 5 ticks the machine sets `POWERED` to `isActive()` when it differs | `foundation/block/entity/MachineBlockEntity.java:129-139` |
| The SAG mill's `isActive()` is `canAct() && hasEnergy() && craftingTaskHost.hasTask()` | `content/machines/sag_mill/SagMillBlockEntity.java:173-175` |
| `canAct()` is `!isRedstoneBlocked()` (the redstone control on the neighbour signal); `serverTick` ticks the task host only under it | `MachineBlockEntity.java:159-165,477-483`; `SagMillBlockEntity.java:99-103` |
| `hasEnergy()` is the buffer `> 0` (and, upstream, a capacitor installed) | `PoweredMachineBlockEntity.java:105-112` |
| The jar's blockstate switches `sag_mill_combined` / `sag_mill_active_combined` on `powered`; the active model overrides the front texture | `assets/enderio/blockstates/sag_mill.json`; `models/block/sag_mill_active.json` |

### The change

- `src/runtime.rs`: `sag_has_task(recipe, total)` (a matched recipe with a
  positive effective FE total) and `sag_powered(can_act, has_energy, has_task)`
  (upstream's `isActive()` triple).
- `src/support.rs`: `sag_mill_tick` binds the in-place level, reads the saved
  redstone control and the neighbour signal into `can_act` (the shared
  `machine_can_act`; a blocked mill's per-tick usage is 0, so it advances no
  craft exactly as upstream only ticks the task host under `canAct()`), and
  writes `powered` from the post-tick state: `step.energy > 0` and
  `sag_has_task(next_recipe, next_total)`. The no-recipe branch clears it.
  The pin's setter ignores an unchanged value, so neighbours and clients hear
  only a change (the Stirling's comment).
- Content: `powered` boolean on the `enderio:sag_mill` block declaration; the
  blockstate's eight `facing x powered` variants; `models/block/sag_mill_active.json`
  (parent `sag_mill`, north = the active front); the jar's
  `sag_mill_front_active.png` (731 B, Unlicense, no `.mcmeta` in the jar).
- `tools/e2e.sh`: AH asserts `powered=false` idle, `powered=true` mid-grind
  (the active front framed in the same leg), `powered=false` after the craft,
  `powered=false` with no input, and `powered=false` on the no-energy control;
  it carries its own SELFTEST inversion (reached only by a run starting later
  in the file - AN's inversion exits first, as the harness header documents).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.32 section: **159 passed** at `7ec3f5b`. RED
first, hosted (run **50635909325**, `unit.log` EXIT:101): **159 passed; 1
failed** - `the_sag_mill_is_powered_only_with_energy_a_task_and_no_redstone_block`,
panic `a grinding mill is lit`; `fmt` EXIT:0, the e2e job skipped by the
`needs: ladder` gate (`../_shared/evidence/github-actions-probes/enderio/run-50635909325/`).

Green: run **50637014832** `conclusion=success` - **160 passed**, 0 failed
(159 baseline + 1 new test).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: the run is the push-triggered twin (no dispatch), and
`gh-slice.sh route enderio --kind full` before it answered
`ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`
(rationale: GitHub queued fallback from an unrelated run's queue-stall circuit,
GH core 87 %, 14 active GitHub-hosted jobs; Cloudflare platform-ineligible,
Sengi credits-exhausted and Groundbox quota-exhausted at that moment, CircleCI
token invalid - so GitHub, the first pipeline, ran it). Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`d3e90fd428fc80f7d47b881f003a4982a1f7ff01` carried the exact slice bytes; run
**50637014832** `conclusion=success`, released launcher 0.2.110 direct.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **160 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **266,359 B**, version inside `0.2.33`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `011cb0375b41ea0393ef55e57d30dc34bef6e4db0ed1e4c67e7a105d3ff53998` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 20 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50637014832, leg AH)

```
== AH: the SAG mill grinds from FE and its powdered coal feeds the dark steel recipe ==
  SAG mill state: enderio:sag_mill[facing=north,powered=false]
  SAG mill idle state: enderio:sag_mill[facing=north,powered=false]
  fed slots: [{"item":"minecraft:coal","count":1}]
  grinding state: enderio:sag_mill[facing=north,powered=true]
  grinding screenshot: .../e2e-shots/sag-ah-active.png
  ground: powdered coal 1; energy 64000 -> 61600; coal left 0
  state after the craft: enderio:sag_mill[facing=north,powered=false]
  stone ground: cobblestone 1; energy 61600 -> 59200
  state with no input: enderio:sag_mill[facing=north,powered=false]
  no-energy control after 140 ticks: powdered coal 0, coal 1
  no-energy control state: enderio:sag_mill[facing=north,powered=false]
```

Every line is a parsed `ctl block` state: idle false, true while the coal was
grinding from the pushed 64,000 FE, false on the tick after the craft completed
(and the buffer still holds 61,600, so the task - not the energy - cleared it),
false with 59,200 FE and no input, and false on the coal-filled no-energy mill.
Each phase would fail if the powered write were dropped or pinned to a constant
(the idle and grinding reads disagree; so do the grinding and completed ones).
The active-front frame is the differential: `sag-ah-active.png` shows the
lighter three-bar active front on the mill's north face while `sag-ah.png` shows
the same face dark after the grinds. `SELFTEST=1` inverts AN's Stirling read
first (the file's documented order) and exits 1; AH's own inversion is the one
a run starting later in the file reaches, exactly as AQ's.

Visual: screenshots read-open 20 frame(s), sha256 b0702c3f..., verdict recorded, PNGs deleted
CI: backend=github (route before the push run: ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH core 87%, 14 active GitHub-hosted jobs; run 50637014832 is the push-triggered twin, no dispatch ROUTE_DECISION line); single backend: no other backend tried

The 20 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50637014832/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `sag-ah-active.png` shows the mill's lighter
three-bar active front with "Energy at 40,100,8: 60800/64000 FE" and the
accepted push, agreeing with the mid-grind `powered=true`; `sag-ah.png` shows
the same face dark at 59200 FE; the other 18 are the earlier legs' frames,
each agreeing with its leg (the SAG menu and ball reads, the alloy smelter
readouts and its mode/redstone screens, the Stirling burn/capacitor/picker
reads and its idle/lit pair, the conduit screen, the bundle info, the energy
push and refusal, the facade and fluid frames).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **SAG `powered` state and active front** (this slice) | **tested** | AH: false idle, true mid-grind with the active front framed, false after the craft, false with no input, false on the no-energy control; unit `the_sag_mill_is_powered_only_with_energy_a_task_and_no_redstone_block`; frame differential `sag-ah-active.png` vs `sag-ah.png` |
| the SAG mill's redstone control (picker/command) | **not ported** | no picker for the SAG mill; `can_act` reads the saved mode (default `always_active`) |
| the capacitor requirement of `hasEnergy()` | **deviation** | this port's capacitor scales FE but is not required to accept energy; `has_energy` is the buffer `> 0` |
| the SAG mill's menu and screen, grinding ball, capacitor | **tested** (earlier slices) | AI, AJ, AM at their pins |

### Upstream defect check

No upstream defect found in this family: the `isActive()` triple, the 5-tick
change-only write and the active-front blockstate are upstream's own rules and
are ported as written. The capacitor-requirement deviation and the absent SAG
redstone picker are recorded deviations, not defect fixes.

### Changelog (0.2.33)

> **0.2.33 - the SAG mill's powered state and active front.** The mill's
> `powered` block state is upstream's shared `ProgressMachineBlock` read of
> `isActive()`: lit while the redstone control allows action, the buffer holds
> FE and a grind is in progress, dark when the craft completes or the buffer or
> input is empty. The front switches to the jar's active model while lit, and a
> blocked mill advances no craft (usage 0). Proven in game: false idle, true
> mid-grind with the active front framed, false after the coal craft, false
> with no input, false on a no-energy control. Package: **266,359 B**, sha256
> `011cb0375b41ea0393ef55e57d30dc34bef6e4db0ed1e4c67e7a105d3ff53998`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **SAG mill's redstone picker** - the screen control that makes this
slice's `can_act` settable, upstream `SagMillScreen.init`'s
`RedstoneControlPickerWidget` at `(leftPos + 176 - 6 - 16, topPos + 6 + 55)` =
(154, 61), the same widget the alloy smelter's AQ leg proved. Why it fits the
tier: a widget on the existing screen plus the already-saved
`RedstoneControl` field the tick now reads - no new capability. In-game
assertion: open the SAG mill's screen, right-click the picker to
`never_active`, push 64,000 FE and a coal, and assert over 100 ticks that
`ctl screen`/`ctl block` read `powered=false`, the output is empty and the FE
is unchanged; left-click back to `always_active` and assert the coal grinds
(powdered coal 1) with `powered=true` mid-grind and exactly 2,400 FE spent, the
picker's frame read-open in the same leg, with an inverted SELFTEST.


## The SAG mill's redstone picker (0.2.34, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
SAG mill's remaining screen widget: upstream `SagMillScreen.init`'s
`RedstoneControlPickerWidget`, the four `RedstoneControl` modes gating the
tick's `canAct` (`!isRedstoneBlocked()`). Package **0.2.34** (was 0.2.33).

Merge state measured at gate (2026-12-20): registry `main` (GitHub mirror)
entry head **0.2.32**, and PR **#3371** (`Update enderio 0.2.33`, branch
`submit/enderio-0.2.33`) is **open** - so **0.2.34 is unused** on main and in
the open PR. No PR action in this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| The SAG screen adds `RedstoneControlPickerWidget` at `(leftPos + imageWidth - 6 - 16, topPos + 6 + 55)` = (154, 61), tied to the menu's `getRedstoneControl`/`setRedstoneControl` | `client/content/machines/gui/screen/SagMillScreen.java` |
| The IO config button sits above it at `(imageWidth - 6 - 16, 6 + 55 - 16 - 2)` = (154, 43); the mode-style widget is not on this screen | `SagMillScreen.java` |
| `serverTick` runs `craftingTaskHost.tick()` only `if (canAct())`, and `canAct()` is `!isRedstoneBlocked()` | `foundation/block/entity/MachineBlockEntity.java:159-165`; `content/machines/sag_mill/SagMillBlockEntity.java` |
| `checkIsRedstoneBlocked` sets `isRedstoneBlocked = !redstoneControl.isActive(isRedstonePowered())`; the fresh control is `ALWAYS_ACTIVE` | `MachineBlockEntity.java:86-87,477-478` |
| The four modes are `isActive(hasSignal)` operators: always `true`, the signal, its inverse, never | `api/io/RedstoneControl.java:23-26` |
| The mode saves under `MachineNBTKeys.REDSTONE_CONTROL` as its serialized name | `MachineNBTKeys.java:13`; `MachineBlockEntity.java:548,605-608` |
| The menu syncs the control as its own `EnumSyncSlot` (`MachineMenu`) | `MachineMenu.java:38` |
| The picker cycles on press (`selectNext(button != RIGHT)`, `shouldAdvanceOnPress = true`) | `RedstoneControlPickerWidget.java`; `BaseEnumPickerWidget.java` |

### The change

- `src/runtime.rs`: `SAG_DATA_REDSTONE` (3) and `SAG_DATA_SLOTS` (4);
  `SAG_REDSTONE_WIDGET` (`[154, 61, 16, 16]`, with compile-time panel bounds)
  and `sag_redstone_at`; `sag_write_data` takes the control and writes its id.
  The picker helpers (`redstone_picker_next/fill/label`) are the shared ones
  the Stirling's 0.2.30 and the smelter's 0.2.32 slices already factored out.
- `src/support.rs`: `SagMillScreen` draws the picker (frame, per-mode colour,
  mode initial), maps a press to the next mode's menu button id (a left press
  advances, a right one retreats), tooltips it as `Redstone: <mode>`, and its
  `menu_button` saves the `RedstoneControl` name under the shared
  `MACHINE_REDSTONE_KEY`. The tick already read the saved control into
  `can_act`; it now carries it into the menu data, and `/enderio info` on the
  mill prints `Redstone: <mode>`.
- Content: `data/enderio/horizon/menu/sag_mill.json` `data_slots` 3 -> 4.
- `tools/e2e.sh`: leg AR and the SELFTEST/PASS text.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.34),
  `RECEIPT.md`.

### Recorded deviations

- The picker is a **cycle press** with a coloured mode initial, not upstream's
  per-mode icon textures; upstream's expanded selection screen
  (`BaseEnumPickerWidget`'s `SelectionScreen`) is not ported - a left press
  advances one mode and a right press retreats one (as the Stirling's and the
  smelter's pickers).
- The picker's tooltip is the mode's upstream name, not the localized
  `redstone_control.*` component (the port carries no lang key for it).
- Upstream syncs the control through the menu's own `EnumSyncSlot` every tick;
  the port writes it into a menu data slot from the block entity tick (the
  same shape as the Stirling's and the smelter's pickers).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.33 section: **160 passed** at `7ec3f5b`. RED
first, with the new API stubbed (`sag_redstone_at` inert, the control not
written to the data), hosted (run **50644431668**, `unit.log` `EXIT:101`):
**159 passed; 2 failed** - exactly
`the_sag_menu_data_carries_progress_total_energy_and_redstone_to_the_wire`
and `the_sag_redstone_picker_press_cycles_the_four_modes_and_hits_its_square`;
`fmt` EXIT:0, the e2e job skipped by the `needs: ladder` gate. (A first push,
run **50642635749**, was red at `fmt` only - hand-written formatting under the
no-local-rustfmt rule - so it carries no test evidence.)

Green: run **50646936380** `conclusion=success` - **162 passed**, 0 failed,
0 warnings (160 baseline + the picker test + the content's data-slot support
test).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: the run is the push-triggered twin (no dispatch), and
`gh-slice.sh route enderio --kind full --dry-run` before it answered
`ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`
(rationale: GitHub primary, GH active 16/20; GH core unknown at that probe).
Test branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`a418c84b285ef01578c98a60b1964ff2a58377f6` carried the exact slice bytes; run
**50646936380** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **162 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **266,298 B**, version inside `0.2.34`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `a0f702b12edbd9903f9b3c8fa6e792b08a415e8149c0aed474e16e5d43af0106` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 21 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50646936380, leg AR)

```
== AR: the SAG mill's redstone picker gates its grinding ==
  panel origin: 125,16
  redstone at open: always_active
  after one right click: never_active
  never_active after 100 ticks: powdered coal 0, coal 1, energy 64000, state enderio:sag_mill[facing=north,powered=false]
  after one left click: always_active
  grinding state: enderio:sag_mill[facing=north,powered=true]
  always_active: powdered coal 1, energy 61600, coal left 0
  SAG redstone-picker screenshot: .../sag-ar.png
```

The two clicks are real client presses on the drawn widget (`ctl click-at` at
the panel origin + (162, 69)), and each mode was read back from `/enderio info`'s
`Redstone:` line, not from the click's assumption. Under never_active the
pushed 64,000 FE and the coal stayed exactly as loaded for 100 ticks, sampled
every 5: the block read `powered=false` at every sample, the output stayed
empty and the buffer unchanged. Under always_active the same coal ground to
powdered coal with `powered=true` mid-grind and the buffer read 61,600 - exactly
the recipe's 2,400 FE. Both phases would fail if the gate were dropped
(never_active would grind) or the cost were wrong (always_active would not
spend exactly 2,400). `SELFTEST=1` inverts AN's earlier assertion first, so the
inverted run exits before AR; AR carries its own inversion for a run starting
later in the file.

Visual: screenshots read-open 21 frame(s), sha256 3cdd7002..., cc8de4f7..., 288cf764..., verdict recorded, PNGs deleted
CI: backend=github (route before the push run: ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH active 16/20, GH core unknown; run 50646936380 is the push-triggered twin, no dispatch ROUTE_DECISION line); single backend: no other backend tried

The 21 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50646936380/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `sag-ar.png` shows the SAG Mill screen with the
green `A` picker at (154, 61), its `Redstone: always_active` tooltip, the
ground powdered coal in the output and the chat `Redstone: always_active` with
the final 61,600 FE read - agreeing with AR; the other 20 are the earlier legs'
frames, each agreeing with its leg (the SAG menu and ball reads, the alloy
menu/readouts and its mode/redstone screens, the Stirling burn/capacitor/picker
reads and its idle/lit pair - the lit front window reads a warm ember tint
against the idle frame's black - the conduit screen, the bundle info, the
energy push and refusal, the facade and fluid frames).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **redstone picker on the SAG screen** (upstream `RedstoneControlPickerWidget` at (154, 61)) | **tested** | unit `the_sag_redstone_picker_press_cycles_the_four_modes_and_hits_its_square`; AR: one right click always_active -> never_active, one left click back, each read by `/enderio info`; frame `sag-ar.png` read open |
| **`canAct` gating of the grind** (`!isRedstoneBlocked()`) | **tested** | AR: never_active kept the coal, the empty output, the 64,000 FE and `powered=false` at every sample over 100 ticks; always_active then ground it for exactly 2,400 FE |
| **the saved control** (`RedstoneControl` name, machine default) | **tested** | the Stirling's `machine_redstone` unit test and support `saved_redstone_control`; AR reads the mode back after each click |
| **the menu data slot** | **tested** | unit `the_sag_menu_data_carries_progress_total_energy_and_redstone_to_the_wire`; support `the_sag_menu_declares_the_redstone_data_slot` |
| upstream's expanded selection screen | **not ported** | deviation above (cycle press only) |
| upstream's per-mode icon textures | **not ported** | deviation above (drawn initial) |
| grinding-ball durability widget / activity indicator / IO overlay | **not ported** | as 0.2.24/0.2.33 |
| the capacitor requirement of `hasEnergy()` | **deviation** | this port's capacitor scales FE but is not required to accept energy; `has_energy` is the buffer `> 0` |

### Upstream defect check

No upstream defect found in this family: `canAct` is the same `!isRedstoneBlocked()`
the task host and the tick both read, the picker's cycle order is the enum's
own declaration order, and the mode is saved under upstream's key and name. The
capacitor-requirement deviation is recorded, not a defect fix.

### Changelog (0.2.34)

> **0.2.34 - the SAG mill's redstone picker.** The mill screen's `(154, 61)`
> picker cycles the four upstream redstone modes (a left press advances, a
> right one retreats) and saves the mode in its block entity, as upstream's
> `RedstoneControlPickerWidget` does. The mode gates the tick's `canAct`: a
> blocked mill grinds nothing and keeps its coal and FE, and the picker's own
> value is synced through the menu. Proven in game: with a coal and 64,000 FE
> pushed, never_active left the output empty, the coal and the buffer untouched
> and `powered=false` at every sample for 100 ticks; one left click to
> always_active ground it to powdered coal with `powered=true` mid-grind for
> exactly the recipe's 2,400 FE (61,600 left). Package: **266,298 B**, sha256
> `a0f702b12edbd9903f9b3c8fa6e792b08a415e8149c0aed474e16e5d43af0106`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **SAG mill's grinding-ball durability widget** - upstream
`SagMillScreen.init`'s `GrindingBallWidget` at `(142 + leftPos, 39 + topPos)`,
4 x 16, drawn from the ball wear this port already saves
(`SAG_BALL_KEY`/`SAG_BALL_DAMAGE_KEY`, the jar's 125,000 durability): a data
slot carries the remaining wear in per-mille, the widget fills the bar from it
top-down (`yOffset = ceil(height * (1 - durability))`) and tooltips the ball's
name and remaining percentage. Why it fits the tier: a widget on the existing
screen over already-saved data - no new capability. In-game assertion: load a
dark steel ball into the mill's ball slot, grind one coal, then open the screen
and assert `/enderio info`'s `Grinding ball: enderio:dark_steel_grinding_ball
worn 1680/125000` against the frame read-open (the 4 x 16 bar at (142, 39)
filled to 98.66 % of its height, the differential being a no-ball frame with an
empty bar), with an inverted SELFTEST.

## The SAG mill's grinding-ball durability widget (0.2.35, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
SAG mill screen's grinding-ball bar: upstream `SagMillScreen.init`'s
`GrindingBallWidget`, drawn from the wear this port already saves
(`SAG_BALL_KEY`/`SAG_BALL_DAMAGE_KEY`, the jar's 125,000 durability for the dark
steel ball). Package **0.2.35** (was 0.2.34).

Merge state measured at gate (2026-12-20): registry `main` (GitHub mirror)
entry head **0.2.32**, and PR **#3371** (`Update enderio 0.2.34`, branch
`submit/enderio-0.2.33`) is **open**, carrying 0.2.33 and 0.2.34 - so **0.2.35
is unused** on main and in the open PR. No PR action in this slice; the
orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| The screen adds `GrindingBallWidget(142 + leftPos, 39 + topPos)`; the widget is 4 x 16 (`U = 186, V = 31`) | `client/content/machines/gui/screen/SagMillScreen.java` |
| `renderWidget`: `durability = menu.getGrindingBallDamage()`, `yOffset = (int) Math.ceil(height * (1.0f - durability))`, then the sprite region `(WIDTH, HEIGHT, 0, yOffset, getX(), getY() + yOffset, WIDTH, HEIGHT - yOffset)` - the bar fills top-down | `SagMillScreen.java` (`GrindingBallWidget.renderWidget`) |
| The tooltip is built only while hovered and `durability > 0`: `grinding_ball.remaining` with `(int)(durability * 100)`, the title, then the main output, bonus output and power use lines | `SagMillScreen.java`; `MachinesLang`; `EIOCommonLang` |
| `getGrindingBallDamage()` is the remaining fraction: 0 for no ball (or a ball with no durability), else `1 - grindingBallDamage / grindingBallData.durability()` | `content/machines/sag_mill/SagMillBlockEntity.java:82-88` |
| The menu syncs the wear as a read-only `FloatSyncSlot` and the ball data as a `GrindingBallDataSyncSlot` (a list payload of three floats and an int) | `SagMillMenu.java:26-27`; `GrindingBallDataSyncSlot.java` |

This port saves the same wear (`GrindingBallDamage` beside `GrindingBal`), so
the widget is a read of already-saved data, as the brief says.

### The change

- `src/runtime.rs`: `SAG_DATA_BALL` (4, the remaining wear in per-mille) and
  `SAG_DATA_BALL_KIND` (5, the ball's data-map index plus one), so
  `SAG_DATA_SLOTS` is 6; `SAG_BALL_WIDGET` (`[142, 39, 4, 16]` with
  compile-time panel bounds) and `sag_ball_at`; `BallWear::remaining_permille`
  (integer, truncated like the energy bar's per-mille); `sag_ball_offset`
  (upstream's `ceil(height * (1 - durability))`); `ball_kind`/`ball_from_kind`
  (a data slot is an int, not an id) and `sag_ball_tooltip` (the remaining
  percentage and the ball's id); `sag_write_data` takes the loaded ball and
  writes both slots.
- `src/support.rs`: `SagMillScreen` draws the bar (a track plus the top-down
  fill at the widget box), tooltips it, and the tick passes the saved ball to
  the menu data on both branches (with a recipe, the post-wear ball; without
  one, the saved ball, so the bar keeps its wear while the mill idles).
- Content: `data/enderio/horizon/menu/sag_mill.json` `data_slots` 4 -> 6.
- `tools/e2e.sh`: leg AJ's ball frame measures the bar: the panel origin from
  `ctl ui`, the mouse parked in the panel's empty corner so no slot tooltip
  covers the bar, a pixel scan of the 4 x 16 box (`bar_rows`, PIL) at the ball
  frame and at a no-ball frame on the 68 mill, and the SELFTEST inversion
  relocated from the ball-slot count to the bar.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.35),
  `RECEIPT.md`, this section.

### Recorded deviations

- The bar is drawn as primitives (a track and a fill) over the slot area, not
  as upstream's `grinding_ball_durability` sprite - this port has carried no
  custom GUI texture since 0.2.24 (the same deviation as the progress and
  energy bars).
- The tooltip has two lines (the remaining percentage and the ball's id), not
  upstream's five (title, main output, bonus output, power use are not shown).
- The ball's identity rides a second data slot: the pin's `ScreenTooltipEvent`
  carries `data` and `at` but no slot contents, so the tooltip cannot read the
  ball slot itself. Upstream syncs the whole `GrindingBallData` as a list
  payload; a 16-bit int slot can carry only an index.
- The wear crosses as per-mille (a 16-bit int), truncated, where upstream syncs
  a float. The offset is the ceiling of the same formula, so 1,680 of 125,000
  still clips exactly one row.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.34 section: **162 passed** at `7ec3f5b`. RED
first, with the new API stubbed (`remaining_permille`, `sag_ball_offset`,
`ball_kind`, `ball_from_kind` and `sag_ball_tooltip` as `todo!()`), hosted
(run **50655587109**, `unit.log` `EXIT:101`): **161 passed; 3 failed** -
exactly `the_sag_ball_widget_reads_the_wear_top_down`,
`the_ball_tooltip_names_the_ball_and_its_remaining_percentage` and
`the_sag_menu_data_carries_progress_total_energy_redstone_and_the_ball_to_the_wire`;
`fmt` EXIT:0, the e2e job skipped by the `needs: ladder` gate. (A first push,
run **50654756184**, was red at `fmt` only - hand formatting under the
no-local-rustfmt rule - so it carries no test evidence.)

Green: run **50662632260** `conclusion=success` - **164 passed**, 0 failed,
0 warnings (162 baseline + the widget test + the tooltip test; the menu-data
test was extended).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: the run is the push-triggered twin (no dispatch), and
`gh-slice.sh route enderio --kind full --dry-run` before it answered
`ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`
(rationale: GitHub primary in the five-pipeline order, GH active 16/20). Test
branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`635888b5ba44ddfd09d3d49cc516cd18950079c6` carried the exact slice bytes; run
**50662632260** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **164 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `native-7ec3f5b-f621aa04ff9e built and selected`, `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **268,730 B**, version inside `0.2.35`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `38d6b9dd1d977aa0b5c825637075f8c0e14520207dfa425aa641f0ec9a459556` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 22 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

An earlier full run **50657130444** passed the ladder and built the same package
but failed the e2e at the new assertion because the pixel helper was called
with the widget's panel-relative box and no panel origin (`rows=0`, the frame
itself shows the bar). The helper call was fixed (origin added) and the frame
kept as evidence; that run's shots were read open and deleted.

### In game at this pin (run 50662632260, leg AJ)

```
  second grind with the ball: powdered coal 6; energy 61600 -> 59920
  Machine: enderio:sag_mill
  Grinding ball: enderio:dark_steel_grinding_ball worn 1680/125000 (123320 FE left)
  panel origin: 125,16
  SAG ball screenshot: .../e2e-shots/sag-aj.png
  ball bar: rows=15 top=1 scale=3
  no-ball control: powdered coal 1; energy 64000 -> 61600
  SAG no-ball screenshot: .../e2e-shots/sag-aj-noball.png
  no-ball bar: rows=0 top=-1 scale=3
```

The ball frame is the same dark steel ball the `/enderio info` line names
(`worn 1680/125000`): its bar fills 15 of 16 rows starting at row 1
(`ceil(16 x 0.01344) = 1`), scanned pixel by pixel in the widget box at GUI
(142, 39) on the 176 x 208 panel. The no-ball frame is the differential: the
same screen on the mill that ground its coal with no ball - the track beside
the empty ball slot and zero fill rows. Both values would fail if the widget
were dropped (0 rows with a ball) or drew regardless of the wear (16 rows
without one). `SELFTEST=1` inverts AN's earlier assertion first, so the
inverted run exits before AJ; AJ carries its own inversion for a run starting
later in the file.

Visual: screenshots read-open 22 frame(s), sha256 8dc1e5dd..., 4659ae2d..., 809efa58..., verdict recorded, PNGs deleted
CI: backend=github (route before the push run: ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04, GH active 16/20; run 50662632260 is the push-triggered twin, no dispatch ROUTE_DECISION line); single backend: no other backend tried

The 22 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50662632260/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `sag-aj.png` shows the SAG Mill screen with the dark
steel ball (count 23) in slot 305, the orange bar beside it filled from row 1,
and the chat `Grinding ball: ... worn 1680/125000 (123320 FE left)` -
agreeing with AJ; `sag-aj-noball.png` shows the same screen on the no-ball mill
with the empty track; the other 20 are the earlier legs' frames, each agreeing
with its leg (the alloy smelter world/menu/mode/picker reads, the bundle read,
the energy push and refusal, the facade and fluid frames, the SAG active/idle
fronts and menu, the redstone picker, the conduit screen, and the Stirling
burn/menu/capacitor/lit-idle/picker frames).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **grinding-ball durability widget** (upstream `GrindingBallWidget` at (142, 39), 4 x 16) | **tested** | unit `the_sag_ball_widget_reads_the_wear_top_down`; AJ: ball bar `rows=15 top=1`, no-ball bar `rows=0 top=-1`, both frames read open |
| **the wear data slot** (per-mille, truncated) and **the ball kind slot** | **tested** | unit `the_sag_menu_data_carries_progress_total_energy_redstone_and_the_ball_to_the_wire`; support `the_sag_menu_declares_every_data_slot`; AJ's `/enderio info` line names the same ball and wear |
| **the widget's tooltip** (remaining % + ball id) | **tested** | unit `the_ball_tooltip_names_the_ball_and_its_remaining_percentage`; not clickable in game (upstream's widget is also not), no tooltip frame claimed |
| upstream's five-line tooltip (title, main/bonus output, power use) | **not ported** | deviation above; the multipliers are on the ball line already |
| the sprite texture of the bar | **not ported** | deviation above (drawn primitives, as every SAG widget since 0.2.24) |
| activity indicator / IO overlay | **not ported** | next slice (below) |
| the capacitor requirement of `hasEnergy()` | **deviation** | this port's capacitor scales FE but is not required to accept energy; `has_energy` is the buffer `> 0` |

### Upstream defect check

No upstream defect found in this family: the widget reads the same
`getGrindingBallDamage()` the block entity saves, the offset is the ceiling of
the same formula, and the tooltip is gated on a positive durability there and
here. The truncated per-mille sync is a deviation of transport (a 16-bit int
slot), not a defect fix.

### Changelog (0.2.35)

> **0.2.35 - the SAG mill's grinding-ball durability widget.** The mill
> screen's `(142, 39)` 4 x 16 bar draws the loaded ball's remaining durability
> top-down from the wear the machine saves (upstream's `GrindingBallWidget`:
> `ceil(height x (1 - durability))` clipped off the top), and hovering it
> tooltips the remaining percentage and the ball's id. The wear and the ball's
> kind cross the menu as two data slots (per-mille and data-map index), since
> the pin's tooltip event carries no slot contents. Proven in game: with a dark
> steel ball at 1,680 of its 125,000 worn, the bar scanned 15 of 16 rows from
> row 1, and a no-ball mill's frame scanned zero rows; both frames read open.
> Package: **268,730 B**, sha256
> `38d6b9dd1d977aa0b5c825637075f8c0e14520207dfa425aa641f0ec9a459556`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **SAG mill's activity indicator** - upstream `SagMillScreen.init`'s
`ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`,
16 x 16: the highest-priority machine state (`MachineStateType` icon) with a
tooltip naming the state(s), idle when none. The port already knows the states
it reports (`powered`, the redstone control, a waiting finished craft), so the
widget is a draw plus a tooltip over existing reads, no new capability. In-game
assertion: push a coal and 64,000 FE into a mill, open the screen and assert the
indicator's fill colour is the active state's while grinding (the frame
read-open, pixel-scanned in its 16 x 16 box at (153, 89)) and the idle colour
100 ticks after the craft when no input remains, with the differential being
the two frames' colour counts, and an inverted SELFTEST.

## The SAG mill's activity indicator (0.2.36, 2026-12-20)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
SAG mill screen's activity indicator: upstream `SagMillScreen.init`'s
`new ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`,
16 x 16, drawn from the machine state set this port already knows. Package
**0.2.36** (was 0.2.35).

Merge state measured at gate (2026-12-20): registry `main` (GitHub mirror)
entry head **0.2.32**, and PR **#3371** (`Update enderio 0.2.35`, branch
`submit/enderio-0.2.33`) is **open**, carrying 0.2.33 through 0.2.35 - so
**0.2.36 is unused** on main and in the open PR. No PR action in this slice;
the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| The screen adds `ActivityWidget(153 + leftPos, 89 + topPos, menu::getMachineStates, true)`, 16 x 16 | `client/content/machines/gui/screen/SagMillScreen.java:52` |
| The widget draws the state with the **highest priority number**, falls back to `MachineState.IDLE` when the set is empty, and blits a per-type sprite | `client/content/machines/gui/widget/ActivityWidget.java` (`renderWidget`) |
| `MachineStateType` priorities: `ACTIVE(0)`, `IDLE(1)`, `ERROR(2)`, `DISABLED(3)` | `foundation/state/MachineStateType.java` |
| The tooltip (hover only) lists every state's line, dropping `ACTIVE` when more than one is set; an empty list shows `STATUS_IDLE` | `ActivityWidget.updateTooltip` |
| The instances and their en_us lines: `ACTIVE` "The machine is active", `EMPTY_INPUT` (IDLE) "There is no item in the input", `NO_POWER` (ERROR) "There is not enough power to use the machine", `FULL_OUTPUT` (ERROR) "There is not enough room for the output", `REDSTONE` (DISABLED) "The machine is blocked by redstone" | `foundation/state/MachineState.java`; `MachinesLang.STATUS_*`; `enderio/src/generated/resources/assets/enderio/lang/en_us.json:593-603` |
| The set is maintained by the machine: `ACTIVE` every 5 ticks from `isActive()` = `canAct && hasEnergy && hasTask`; `REDSTONE` from `!redstoneControl.isActive(signal)`; `NO_POWER` from energy stored <= 0; `NO_CAPACITOR` from a missing capacitor | `foundation/block/entity/MachineBlockEntity.java:132-140,478`; `PoweredMachineBlockEntity.java:128,239` |
| A crafting task sets `EMPTY_INPUT` while its recipe does not match the input, and `FULL_OUTPUT` when a finished craft cannot place its outputs | `foundation/task/CraftingMachineTask.java:72-77,151-166` |

This port already saves and reads all of the inputs those states derive from
(the `powered` read, the redstone control, the waiting craft, the buffer), so
the widget is a draw plus a tooltip over existing reads.

### The change

- `src/runtime.rs`: `MachineStateType` (the four upstream types with their
  priorities and serialized names), `MachineState` (the five instances this
  mill can report, their type, bit and en_us line, `ALL` in tooltip order),
  `machine_state_mask`, `sag_states(can_act, has_energy, has_task,
  input_matches, output_full)`, `activity_state` (highest priority, ties
  keeping the earlier declared state), `activity_type` (IDLE when empty),
  `activity_fill`/`activity_label` (green A active, grey I idle, red ! error,
  dark red R disabled) and `activity_tooltip` (upstream's filter: ACTIVE is
  dropped beside others, IDLE when empty). `SAG_ACTIVITY_WIDGET` is
  `[153, 89, 16, 16]` with compile-time panel bounds and `sag_activity_at`.
  `SAG_DATA_STATES` (6) carries the set as a mask and `SAG_DATA_SLOTS` is 7;
  `sag_write_data` now takes one `SagMenuData` record (the wire values, a
  struct because the clippy argument limit is a real API smell).
- `src/support.rs`: `SagMillScreen` draws the indicator (a framed colour
  square plus the type's initial at the widget box), tooltips every reported
  state, and `sag_mill_tick` writes the mask on both branches: with a recipe,
  from `can_act`, the post-spend buffer, the post-tick task, whether the input
  slot still holds an item and whether a finished craft waits for output
  room; without one, from `can_act`, the saved buffer and no task/input match.
- Content: `data/enderio/horizon/menu/sag_mill.json` `data_slots` 6 -> 7.
- `tools/e2e.sh`: leg AS, the `box_pixels` helper (a GUI-space colour count
  over a widget box), the leg index and the SELFTEST chain comment.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.36),
  `RECEIPT.md`, this section.

### Recorded deviations

- The icon is a framed colour square with the type's initial, not upstream's
  per-type sprite - this port has carried no custom GUI texture since 0.2.24
  (the same deviation as the progress, energy and ball bars).
- The tooltip lines are upstream's en_us English text; the port carries no
  lang key for them (the redstone picker's tooltip deviation is the same).
- Upstream's state set has no defined order; the port's tooltip order is its
  declaration order (deterministic).
- `NO_CAPACITOR` is **not ported**: the port's capacitor is optional (its
  `has_energy` is the buffer, recorded at 0.2.20), so an empty capacitor slot
  is not an error here; porting it would mask ACTIVE on every rig without a
  capacitor. `FULL_OUTPUT` is ported from the waiting craft.
- Upstream refreshes ACTIVE every 5 ticks through a block update; the port
  writes the whole set into the menu data every tick it changes.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.35 section: **164 passed** at `7ec3f5b`. RED
first, with the new rule functions stubbed (`todo!()`), hosted (run
**50670648572**, `unit.log` `EXIT:101`): **165 passed; 5 failed** - exactly
`machine_states_keep_upstreams_types_and_priorities`,
`the_sag_state_set_is_upstreams`,
`the_activity_widget_draws_the_highest_priority_state`,
`the_activity_indicator_is_coloured_and_labelled_per_state_type` and
`the_activity_tooltip_names_the_states_and_drops_active_beside_others`;
`fmt` EXIT:0, the e2e job skipped by the `needs: ladder` gate.

Green: run **50680409311** `conclusion=success` - **170 passed**, 0 failed,
0 warnings. Intermediate red runs on the way, kept honestly: **50672470922**
(fmt only), **50674943276** (one new test's expected set was wrong - a blocked,
input-less mill also reports EMPTY_INPUT, mask 22; the code was right),
**50675543458** (`clippy::too_many_arguments` after the seventh data slot -
fixed by grouping the wire values into `SagMenuData`), **50676572533** (fmt: a
struct literal over `struct_lit_width` stays vertical), **50679549025**
(`E0631`: `BallWear::remaining_permille` takes `&self`, so the option needs
`as_ref()` before `map_or`).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent from the run: it is the push-triggered twin (no
dispatch). The routing decision taken before it (the refused duplicate
dispatch) printed `ROUTE_DECISION backend=github kind=full
runner_label=ubuntu-24.04` with `GH_ACTIVE_JOBS=16`, `GH_CONCURRENT_LIMIT=20`,
`GH_HEALTH=ready core=83%` - GitHub primary in the five-pipeline order. Test
branch `AdLf0208/ender_io` @ `0bb1cca5ebc79a1260e5a36c17747f2ee8442e1a`
carried the exact slice bytes; run **50680409311** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **170 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **273,833 B**, version inside `0.2.36`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `274d3d5c32957d2b976fd86990878699daa2b90f8103329904eafb2180c42255` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 24 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50680409311, leg AS)

```
== AS: the SAG mill's activity indicator shows the active state while grinding and idle after ==
  panel origin: 125,16
  SAG active screenshot: .../e2e-shots/sag-as-active.png
  active indicator: count=1602
  after the craft: powdered coal 1, coal left 0, state enderio:sag_mill[facing=north,powered=false]
  SAG idle screenshot: .../e2e-shots/sag-as-idle.png
  idle indicator: active count=0, idle count=1665
```

The active frame is the same 16 x 16 box upstream puts the widget in
(153, 89) on the 176 x 208 panel, scanned pixel by pixel: 1,602 pixels of the
ACTIVE green while the mill grinds a coal with 64,000 FE pushed. The idle
frame is the differential: 100 ticks after the craft, with the coal consumed
and the block `powered=false`, the ACTIVE colour is gone (0) and 1,665 pixels
of the IDLE grey are drawn. Both counts would fail if the widget were dropped
(0 active while grinding) or drew the wrong state (the active colour after the
craft). `SELFTEST=1` inverts AN's earlier assertion first, so the inverted run
exits before AS; AS carries its own inversion for a run starting later in the
file.

Visual: screenshots read-open 24 frame(s), sha256 cb19b52a sag-as-active, a32caedb sag-as-idle (every frame's full hash in ../_shared/evidence/enderio/shots-50680409311/shots-manifest.txt), verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 from the routing decision; run 50680409311 is the push-triggered twin); single backend: no other backend tried

The 24 frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50680409311/`, read-open against each leg's
parsed assertions, then deleted with `shots-manifest.txt` and
`visual-verdict.txt` kept): `sag-as-active.png` shows the SAG Mill screen with
the green `A` activity indicator at (153, 89) while grinding (and the picker
above it also green `A`); `sag-as-idle.png` shows the same screen after the
craft with the indicator grey `I` and the picker still `A`; the other 22 are
the earlier legs' frames, each agreeing with its leg (the alloy smelter
world/menu/mode/picker reads, the bundle read, the energy push, the facade,
the fluid tank, the SAG mill active/idle fronts and menu and ball frames, the
redstone picker, the conduit screen, and the Stirling burn/menu/capacitor/
lit-idle/picker frames).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **activity indicator** (upstream `ActivityWidget` at (153, 89), 16 x 16) | **tested** | unit `the_sag_activity_widget_is_upstreams_and_hits_its_square`; AS: active `count=1602`, idle `active count=0, idle count=1665`, both frames read open |
| **the state set** (ACTIVE, EMPTY_INPUT, NO_POWER, FULL_OUTPUT, REDSTONE) | **tested** | unit `the_sag_state_set_is_upstreams`, `machine_states_keep_upstreams_types_and_priorities`; AS proves ACTIVE and EMPTY_INPUT in game |
| **highest-priority choice** and the tooltip filter | **tested** | unit `the_activity_widget_draws_the_highest_priority_state`, `the_activity_tooltip_names_the_states_and_drops_active_beside_others` |
| **the state data slot** | **tested** | unit `the_sag_menu_data_carries_progress_total_energy_redstone_and_the_ball_to_the_wire`; support `the_sag_menu_declares_every_data_slot` |
| per-type sprite icons | **not ported** | deviation above (drawn primitives) |
| `NO_CAPACITOR` state | **not ported** | deviation above (the port's capacitor is optional) |
| IO config overlay | **not ported** | as 0.2.24 |

### Upstream defect check

No upstream defect found in this family: the widget draws the maximum of the
same priorities the enum declares, the tooltip filter is the same, and the
states come from the same `isActive`/`matches`/`placeOutputs` predicates the
port already mirrors. The `NO_CAPACITOR` omission is a recorded deviation of
this port's capacitor model, not a defect fix.

### Changelog (0.2.36)

> **0.2.36 - the SAG mill's activity indicator.** The mill screen's
> `(153, 89)` 16 x 16 indicator draws its highest-priority machine state -
> active, idle, error (no power or output full) or redstone-disabled - and
> tooltips every state it reports, as upstream's `ActivityWidget` does. The
> state set crosses the menu as one mask in a seventh data slot. Proven in
> game: while a coal ground with 64,000 FE pushed, the indicator's box scanned
> 1,602 pixels of the ACTIVE fill; 100 ticks after the craft, with the coal
> consumed and `powered=false`, it scanned 0 ACTIVE and 1,665 IDLE pixels.
> Package: **273,833 B**, sha256
> `274d3d5c32957d2b976fd86990878699daa2b90f8103329904eafb2180c42255`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **SAG mill's IO config overlay** - upstream `SagMillScreen.init`'s
`addIOConfigOverlay(1, leftPos + 7, topPos + 125, 162, 76)` plus its
`addIOConfigButton` at `(imageWidth - 6 - 16, 6 + 55 - 16 - 2)`: the screen's
per-face item/energy IO configuration, drawn over the per-side data the port
already saves (`insert`/`extract` masks, the ENERGY faces). Why it fits the
tier: a screen overlay and button over already-saved configuration - no new
capability. In-game assertion: with the overlay opened on a mill, assert a
face's drawn mode changes from the saved readout after a click
(`/enderio info` agreeing), and that a blocked push is refused on a face set
to input, with an inverted SELFTEST.

## The SAG mill's IO config overlay (0.2.37, 2026-12-21)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
SAG mill's IO config overlay and button: upstream `SagMillScreen.init`'s
`addIOConfigOverlay(1, leftPos + 7, topPos + 125, 162, 76)` and
`addIOConfigButton(leftPos + imageWidth - 6 - 16, topPos + 6 + 55 - 16 - 2)`,
drawn over the per-face IO configuration the machine saves. Package
**0.2.37** (was 0.2.36).

Merge state measured at gate (2026-12-21): registry `main` (GitHub mirror)
entry head **0.2.32**, and PR **#3371** (`Update enderio 0.2.36`, branch
`submit/enderio-0.2.33`) is **open**, carrying 0.2.33 through 0.2.36 - so
**0.2.37 is unused** on main and in the open PR. No PR action in this slice;
the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| `IOMode`: `NONE(0)`, `PUSH(1)`, `PULL(2)`, `BOTH(3)`, `DISABLED(4)`; `canInput` = none/pull/both, `canOutput` = none/push/both, `canConnect` = all but disabled | `api/io/IOMode.java` |
| `IOConfig` is one `Map<Direction, IOMode>` per machine, default `empty()` (every side `NONE`), saved as `{Modes:{<side>:"<name>"}}` | `foundation/io/IOConfig.java` |
| A cycle walks the enum's ordinals and skips unsupported modes | `api/io/IOConfigurable.java` (`getNextIOMode`) |
| `MachineInventory.getForSide`: null for `DISABLED`; a `Wrapped` handler refuses inserts when `!canInput()` and extracts when `!canOutput()`, plus the layout gates | `foundation/inventory/MachineInventory.java` |
| The SAG mill's layout: input insert-only, four outputs extract-only, grinding ball insert-only, capacitor neither | `content/machines/sag_mill/SagMillBlockEntity.java:140-151` |
| `MachineEnergyStorage.getForSide` applies the same face modes to the energy buffer | `foundation/io/energy/MachineEnergyStorage.java:148-186` |
| The overlay at `(7, 125, 162, 76)` is a 3D block preview; a right click on the selected face calls `cycleIOMode` (or a packet) | `client/foundation/widgets/ioconfig/IOConfigOverlay.java` |
| The button at `(154, 43)`, 16 x 16, toggles the overlay | `SagMillScreen.java`; `IOConfigButton.java` |

### The change

- `src/runtime.rs`: `MachineIOMode` (the five modes with upstream's flags,
  names, ordinals and cycle), `MachineIOConfig` (six faces, three bits per
  face over two wire slots), the button and overlay geometry
  (`SAG_IO_BUTTON` (154, 43), `SAG_IO_OVERLAY`, six `SAG_IO_CELLS`), the
  button-id codec (`IO_TOGGLE_BUTTON` 8, `IO_MODE_BUTTON_BASE` 16 +
  `face * 5 + mode`), the SAG slot policy (input and ball insert, outputs
  extract), `io_mode_fill`/`FACE_LABELS`, and `SagMenuData.io/io_open` with
  `SAG_DATA_IO_A/B/OPEN` (slots 7..9, ten in all).
- `src/support.rs`: `io_config`/`io_overlay` in the machine's compound
  (face-name strings, int flag); the tick carries both into the menu data;
  `/enderio info` prints `IO:` and `IO overlay:`; the screen draws the IO
  button and, when open, the strip with one cell per face (face label, mode
  colour, mode initial); a press on the button toggles, a press on a cell
  cycles that face (left next, right previous), and the server half writes
  them in `menu_button`. `SagItems`/`SagEnergy` answer the faces whose mode
  is not both-ways, registered `before_game` over the block entity type, so a
  `pull` face takes a hopper's items and FE while `push`/`disable` refuse.
- Content: `data/enderio/horizon/menu/sag_mill.json` `data_slots` 7 -> 10.
- `tools/e2e.sh`: leg AT and the SELFTEST/PASS text.
- `README.md`, `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.37),
  `RECEIPT.md`.

### Recorded deviations

- The overlay is a **2D strip** of six face cells, not upstream's 3D block
  preview with raycast face selection: the pin's screen API draws rectangles
  and text only (`DrawContext` has no 3D item/block preview).
- The strip sits at **y = 105** (the band above the player inventory), not
  upstream's (7, 125, 162, 76): the pin routes a press over a menu slot to
  the slot and never to `screen_click`, so the clickable cells must not cover
  inventory slots. It also covers the vanilla "Inventory" label while open.
- The IO modes are keyed by **world** faces, not machine-local sides rotated
  by the block's facing (upstream's `translateIOSide`): the port's other face
  data is world-keyed, and the rotation is unobservable from automation.
- A cell press cycles with a left press forward and a right press back;
  upstream's overlay cycles on **right** click only.
- The overlay's open flag is saved in the block entity and synced through a
  data slot; upstream keeps it client-side in the widget.
- A `DISABLED` face still answers a handler that refuses everything: the
  pin's capability table cannot remove the game's own provider for a face.
- The NBT key is `io_config` (the port's plain-key convention) holding face
  name strings directly, not upstream's `enderio:io_config` attachment with
  a `Modes` map.
- `PUSH`/`PULL` gate external access only; the machine's own forced push/pull
  (upstream's `distributeResources`) is not ported (no machine-side
  auto-output exists in this port yet).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.36 section: **170 passed** at `7ec3f5b`. RED
first, with the new API stubbed (`can_input`/`can_output` always true, the
packing/line/button/slot helpers inert, the NBT reader empty, the menu at
seven slots), hosted (run **50698605764**, `unit.log` `EXIT:101`):
**171 passed; 7 failed** - the six new runtime tests plus
`the_io_config_round_trips_through_the_machine_compound` (the eighth new
test, the geometry one, asserts constants that were already final, so it
passed at red). `fmt` EXIT:0, the e2e job skipped by the `needs: ladder`
gate. (An earlier push, run **50690381890**, was red at `fmt` only -
hand-written formatting under the no-local-rustfmt rule - so it carries no
test evidence.)

Green: run **50718925908** `conclusion=success` - **178 passed**, 0 failed,
0 warnings (170 baseline + 8 new tests).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: it is the push-triggered twin (no dispatch). The
routing decision taken earlier (`gh-slice.sh route enderio --kind full
--dry-run`) answered `ROUTE_BACKEND=github`, `ROUTE_KIND=full`,
`ROUTE_RUNNER_LABEL=ubuntu-24.04` with `GH_ACTIVE_JOBS=19`,
`GH_CONCURRENT_LIMIT=20` - GitHub primary in the five-pipeline order. Test
branch `AdLf0208/ender_io` @ `030495fbe4bd80775fd4c76c6bed3dbe4b29b5a4`
carried the exact slice bytes; run **50718925908** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **178 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **285,781 B**, version inside `0.2.37`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `387031ce259aa021cd7dfdc794234e3803144d5b5f9e8340a79e9aaf4554b98e` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 28 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50718925908, leg AT)

```
== AT: the SAG mill's IO config overlay cycles a face and gates its automation ==
  panel origin: 125,16
  overlay at open: closed
  after the IO button: open
  overlay panel pixels: before count=0, after count=846
  overlay frame pixels: before count=0, after count=3087
  IO at open: none
  after one press on north: north=push
  after two presses on north: north=pull
  north cell pull colour: count=288
  pull face: coal in the mill 1
  after a right press on north: north=push
  push face: coal in the mill 1, in the hopper 1
  north cell push colour: count=333
  push face energy: 0 FE accepted
  pull face energy: 1000 FE accepted
```

The IO button is a real client press at the panel origin + (162, 51), each
mode read back from `/enderio info`'s `IO:` line, never from the click's
assumption. The overlay's pixels are the differential: the strip's panel fill
and frame are absent before the press (0, 0) and drawn after (846, 3,087).
With the hopper holding one coal beside the mill's north face: under `pull`
the coal entered the mill (1) while under `push` the mill kept exactly its
one coal and the hopper kept its own (1, 1); the energy push on the same face
accepted exactly 1,000 FE under `pull` and 0 under `push`. Every phase would
fail if the face modes were ignored (push would take the coal, pull would
refuse it) or the overlay did not draw (the cell colour counts would be 0).

Visual: screenshots read-open 4 frame(s) (this slice's AT frames), sha256 b3d8ccd2 sag-at-before, 5c2e9e88 sag-at-open, 2277f588 sag-at-pull, 95c9411c sag-at-push (every frame's full hash in ../_shared/evidence/enderio/shots-50718925908/shots-manifest.txt), verdict recorded, PNGs deleted
CI: backend=github (route before the push run: ROUTE_BACKEND=github ROUTE_KIND=full ROUTE_RUNNER_LABEL=ubuntu-24.04; run 50718925908 is the push-triggered twin, no dispatch ROUTE_DECISION line); single backend: no other backend tried

The four AT frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50718925908/`, read-open against the
leg's parsed assertions, then deleted with `shots-manifest.txt` kept):
`sag-at-before.png` shows the mill screen with no strip, the "Inventory"
label and the chat `IO: none` / `IO overlay: closed`; `sag-at-open.png`
shows the strip of six cells, each `N`, with the `IO config` tooltip and
`IO overlay: open`; `sag-at-pull.png` shows the north cell with its green
top edge and `I`, the `IO north: pull` tooltip and `IO: north=pull` in the
chat; `sag-at-push.png` shows the same cell orange with `O`, the
`IO north: push` tooltip and `IO: north=push`. Each agrees with the
assertion it accompanies.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **IO config overlay on the SAG screen** (button at (154, 43), the strip at (7, 105)) | **tested** | unit `the_io_button_and_cells_hit_their_squares_inside_the_overlay`; AT: button press opens (panel 0 -> 846 px, frame 0 -> 3,087 px), frame read open |
| **per-face IO mode cycle** (`none`, `push`, `pull`, `both`, `disable`) | **tested** | unit `the_io_mode_carries_upstreams_flags_and_cycles_its_five_modes`; AT: north none -> push -> pull by two presses and pull -> push by a right one, each read by `/enderio info` |
| **the saved IO config** (`io_config` compound, face names) | **tested** | support `the_io_config_round_trips_through_the_machine_compound`; AT reads it back through `info` after each click |
| **the menu data slots** (two packed values + the flag) | **tested** | unit `the_io_config_packs_six_faces_into_two_wire_slots_and_round_trips`, `the_sag_menu_data_carries_the_io_config_and_the_overlay_flag`; support `the_sag_menu_declares_every_data_slot` |
| **the face-gated item handler** (`SagItems`, before_game) | **tested** | unit `the_sag_slot_policy_is_upstreams_layout_and_a_face_follows_its_mode`; AT: hopper coal in under pull, refused under push |
| **the face-gated energy handler** (`SagEnergy`, before_game) | **tested** | AT: 0 FE under push, exactly 1,000 under pull |
| upstream's 3D preview and raycast face selection | **not ported** | deviation above (2D strip; the pin draws no 3D preview) |
| upstream's client-side overlay state | **deviation** | saved in the block entity and synced by a data slot |
| the machine's own forced push/pull (`distributeResources`) | **not ported** | deviation above; external access is gated |
| the IO overlay on the smelter and Stirling screens | **not ported** | this slice is the SAG mill's (the shared widget is reusable) |

### Upstream defect check

No upstream defect found in this family: `IOMode`'s flags are internally
consistent with the wrappers that read them (`getForSide` refuses exactly
what `canInput`/`canOutput` deny), the cycle is the enum's own order, and the
overlay's button coordinates are the ones the screen's layout has room for.
The 2D strip is a deviation forced by the pin's drawing surface, not a
defect fix.

### Changelog (0.2.37)

> **0.2.37 - the SAG mill's IO config overlay.** The mill screen's (154, 43)
> button opens upstream's per-face IO configuration panel: one cell per face
> cycles its `IOMode` (`none`, `push`, `pull`, `both`, `disable`), saved in
> the machine and shown by `/enderio info` (`IO:` and `IO overlay:`). The
> mill's item and energy handlers obey it: a `pull` face takes a hopper's
> coal and FE, a `push` face refuses both. Proven in game: the strip's panel
> and frame pixels went 0 -> 846 / 0 -> 3,087 on the button press; north
> cycled none -> push -> pull; the hopper's coal entered under pull and was
> refused under push (mill 1, hopper 1); the energy push took exactly 1,000
> FE under pull and 0 under push. Package: **285,781 B**, sha256
> `387031ce259aa021cd7dfdc794234e3803144d5b5f9e8340a79e9aaf4554b98e`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **IO config overlay on the alloy smelter and Stirling generator** - the
same `IOConfigOverlay`/`IOConfigButton` pair upstream's `AlloySmelterScreen`
and `StirlingGeneratorScreen` inherit from `MachineScreen`: the shared strip
(already in `runtime.rs`) drawn from each screen's own IO data slots and
gated by each machine's `SagItems`-style handler. Why it fits the tier: the
same widget and the same already-saved configuration, no new capability.
In-game assertion: on the smelter at (86, 8), open the IO overlay, set its
south face to `pull`, and assert a hopper's coal enters only then (and 0 FE
under `push`), with `/enderio info` agreeing and an inverted SELFTEST.

## The IO config overlay on the alloy smelter and Stirling generator (0.2.38, 2026-12-21)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
shared `IOConfigOverlay`/`IOConfigButton` pair on the alloy smelter's and the
Stirling generator's screens: the SAG mill's widget (0.2.37) generalized, each
screen drawing it from its own IO data slots and each machine's item/energy
handlers obeying it. Package **0.2.38** (was 0.2.37).

Merge state measured at gate (2026-12-21): registry `main` entry head
**0.2.32**, and PR **#3371** (`Update enderio 0.2.36`, branch
`submit/enderio-0.2.33`) **open**, carrying 0.2.33 through 0.2.36 - so
**0.2.38 is unused** on main and in the open PR. No PR action in this slice;
the orchestrator publishes.

Gate commands (both exit 0, before any edit):

| Command | Line |
|---|---|
| `python3 var/autopilot/licence-gate.py enderio` | `enderio: Unlicense  status=ported -> dispatchable` |
| `python3 var/autopilot/dispatch-gate.py enderio` | `enderio: registry -> OURS on main (status=ported): publish an Update, never an Add` |

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta`
(`9d35cace6895f451b4478a8608ff0fa0506530a5`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| The IO button is one per screen: smelter `(imageWidth - 6 - 16, 6 + 55 - (16 + 2) * 2)` = (154, 25), Stirling `(imageWidth - 6 - 16, 24)` = (154, 24), SAG (154, 43) | `AlloySmelterScreen.init`; `StirlingGeneratorScreen.init`; `SagMillScreen.init` |
| The overlays: smelter `addIOConfigOverlay(1, leftPos + 7, topPos + 114, 162, 87)`, Stirling `(7, 83, 162, 76)`, SAG `(7, 125, 162, 76)` | same files |
| Both screens inherit the button/overlay helpers from `MachineScreen` | `MachineScreen.addIOConfigButton/Overlay` |
| The smelter's layout: three input slots, an output, a capacitor | `AlloySmelterBlockEntity.createInventoryLayout` |
| The generator's layout: one burnable fuel slot, a capacitor | `StirlingGeneratorBlockEntity.createInventoryLayout` |
| `MachineInventory.getForSide` wraps the side by its `IOMode` (`canInput`/`canOutput`), `MachineEnergyStorage.getForSide` the same | `foundation/inventory/MachineInventory.java`; `foundation/io/energy/MachineEnergyStorage.java` |

### The change

- `src/runtime.rs`: the IO widget is shared, not SAG-only - `io_button_at(button,
  at)` and `io_cell_at(cells, at)` replace the SAG-bound hit helpers;
  `ALLOY_IO_BUTTON` (154, 25), `ALLOY_IO_OVERLAY` (7, 105, 162, 21),
  `ALLOY_IO_CELLS`, `STIRLING_IO_BUTTON` (154, 24), `STIRLING_IO_OVERLAY`
  (30, 63, 144, 21) and `STIRLING_IO_CELLS` (the Stirling strip starts right of
  the capacitor slot and ends at the inventory row - the same recorded position
  deviation the SAG mill's carries); `io_config_from`/`io_open_from`;
  `ALLOY_DATA_IO_A/B/OPEN` (slots 5-7, `ALLOY_DATA_SLOTS` 8) and
  `STIRLING_DATA_IO_A/B/OPEN` (slots 4-6, `STIRLING_DATA_SLOTS` 7);
  `AlloyMenuData`/`StirlingMenuData` (the wire values grouped as the SAG's
  `SagMenuData` is), their write functions carrying the IO config and the
  overlay flag; `MachineKind` (the three machines' container layouts and energy
  facts) replacing the SAG-only slot policy.
- `src/support.rs`: the SAG's IO draw/press/tooltip/menu-button code extracted
  to `draw_io_widgets`, `io_press`, `io_tooltip`, `io_menu_button` and called by
  all three screens; `MachineItems`/`MachineEnergy` (the per-face wrappers) and
  `machine_item_handler`/`machine_energy_handler` take a `MachineKind`, and
  `lib.rs`'s `register_io_capabilities` registers them for the smelter and the
  generator too (the generator's energy side gates external takes - its buffer
  is output-only); `/enderio info` prints `IO:` and `IO overlay:` for the
  smelter and the Stirling as it does for the mill.
- `src/lib.rs`: the smelter's and the generator's `ITEMS`/`ENERGY`
  `before_game` handlers through `register_io_capabilities`.
- Content: `data/enderio/horizon/menu/alloy_smelter.json` `data_slots` 5 -> 8
  and `stirling_generator.json` 4 -> 7 (the SAG's menu unchanged).
- `tools/e2e.sh`: legs AU (the smelter) and AV (the Stirling), and the PASS
  recap.
- `README.md` (synced to the author repo's main, which the package packs),
  `CONTENT.md`, `horizon-mod.toml` + `Cargo.toml` (0.2.38).

### Recorded deviations

- The overlay is a **2D strip** of six face cells, not upstream's 3D block
  preview with raycast face selection (the pin's screen API draws rectangles and
  text only) - the deviation the SAG mill recorded at 0.2.37.
- The strips sit where no menu slot is (the pin routes a press over a slot to
  the slot, never to `screen_click`): the smelter's at y 105, the Stirling's at
  (30, 63) beside its capacitor slot, not upstream's inventory-covering boxes.
- The IO modes are keyed by **world** faces, not machine-local sides rotated by
  the block's facing (upstream's `translateIOSide`).
- A cell press cycles with a left press forward and a right press back;
  upstream's overlay cycles on **right** click only.
- The overlay's open flag is saved in the block entity and synced through a
  data slot; upstream keeps it client-side in the widget.
- `PUSH`/`PULL` gate external access only; the machine's own forced push/pull
  is not ported (the Stirling's own output push is its tick, not the IO).

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.37 section: **178 passed** at `7ec3f5b`. RED
first, with the new API stubbed (`io_button_at`/`io_cell_at` `todo!()`,
`MachineKind::slot_inserts/extracts` `todo!()`, the IO menu fields written as
zero by the alloy/Stirling write functions), hosted (run **50734164214**,
`fmt` EXIT:0, `unit.log` `EXIT:101`): **177 passed; 5 failed** -
`the_alloy_menu_data_carries_the_io_config_and_the_overlay_flag`,
`the_io_widgets_are_upstreams_on_every_machine_screen`,
`the_machine_slot_policy_is_each_machines_upstream_layout`,
`the_stirling_menu_data_carries_the_io_config_and_the_overlay_flag` and the
pre-existing `the_alloy_menu_declares_the_mode_and_redstone_data_slots` (it
still asserted the old 5-slot count against the new constant; the content and
the test were updated in the green step).

Kept attempts before the green (all mirrored): red **50726877738** (fmt: eight
diffs, applied verbatim), red **50730006559** (compile: two old-signature test
calls and a borrow of `event.entity` inside the Stirling write), green
**50740764791** (fmt: three diffs), green **50742829248** (unit: 182 passed, 1
failed - the geometry test's right-edge assertion, wrong for the Stirling's
contiguous cells; fixed to `assert_ne!`), green **50749439326** (ladder green,
package deployed; e2e failed at AV - the Stirling rig stood at x 92, past the
arena floor's x <= 88, so the player fell and the menu closed; the rig moved to
(46,8)).

Green: run **50759483388** `conclusion=success` - **183 passed**, 0 failed,
0 warnings.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: the accepted run is the push-triggered twin (no
dispatch). The routing probe for the record answered `ROUTE_BACKEND=github`,
`ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04` - GitHub primary in the
five-pipeline order (Cloudflare is platform-ineligible for slice kinds, Sengi
was credits-exhausted, Groundbox quota-exhausted and the CircleCI token
invalid at that moment). Test branch `test/github-actions-enderio` on
`AdLf0208/ender_io` @ `e8e9580aa8a0ccf1735b71b9578f1455edb4c6f9` carried the
exact slice bytes; run **50759483388** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **183 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **289,668 B**, version inside `0.2.38`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `e874002f223aa21d2e0e77741df0df87c6ec3ae8a1d564484535c978ffe2d1ad` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 31 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50759483388, legs AU and AV)

```
== AU: the alloy smelter's IO overlay cycles a face and gates its automation ==
  panel origin: 125,16
  overlay at open: closed
  after the IO button: open
  overlay panel pixels: before count=0, after count=846
  overlay frame pixels: before count=0, after count=3087
  IO at open: none
  after one press on south: south=push
  push face energy: 0 FE accepted
  push face: coal in the smelter 0, in the hopper 1
  after two presses on south: south=pull
  south cell pull colour: count=189
  pull face: coal in the smelter 1
  pull face energy: 1000 FE accepted
== AV: the Stirling generator's IO overlay gates its fuel intake ==
  panel origin: 125,37
  overlay at open: closed
  after the IO button: open
  IO at open: none
  after one press on north: north=push
  push face: bank 0 FE, hopper coal 1
  after two presses on north: north=pull
  pull face: bank 640 FE
```

Every reading is parsed: the overlay flag and IO line are `/enderio info` chat
replies, the panel and frame counts are pixel scans of the strip's box (the cell
colour too), the coal counts are `ctl container`, the energy replies are the
energy command's, and the bank is `/enderio energy`. The strip's panel and
frame are absent before the press (0, 0) and drawn after (846, 3,087); the
smelter's south face cycled `none` -> `push` -> `pull`; under `push` the
hopper's coal was refused (smelter 0, hopper 1) and the energy push took 0 FE,
and under `pull` the coal entered (smelter 1) and exactly 1,000 FE were
accepted. The generator's overlay opened the same way; under `push` the hopper
kept its coal and the bank stayed 0, and under `pull` the coal burnt into the
bank beside it (640 FE). Each phase would fail if the face modes were ignored
or the overlay did not draw.

Visual: screenshots read-open 5 frame(s), sha256 c722c4a2cda7b3ab1e12aa43979477fce4124bb66fcaa219fa5edcdccc619549 f931918d7db1ab83ac5b85f98ecbc85fbc4ba6b9788d4070088a08b0fb8ed43f 4cfa2aa8e73bdc0d72c808edf28263bd2624d1517e51ac7c9884c0363c371e7e 7104d0955c917294680470dab982c25bbe8854fbe2c8e493db57bd01ec2f632e 237b64242c501e4ce0618861ede43e3d5baba56536f2a9ba750c2c1ba6d2f4b3, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 at the routing probe; run 50759483388 is the push-triggered twin, no dispatch line); single backend: no other backend tried

The five frames read open (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50759483388/`, verdicts in
`visual-verdict.txt`, every frame's hash in `shots-manifest.txt`, PNGs deleted):
`alloy-au-before.png` - the smelter screen, IO button drawn, no strip, chat
`IO: none` / `IO overlay: closed`; `alloy-au-open.png` - the strip of six cells
drawn over the band above the inventory with the `IO config` tooltip;
`alloy-au-pull.png` - the south cell `S` in the pull colour with tooltip
`IO south: pull`, chat `IO: south=pull`, a coal in the input; `stirling-al.png` -
the Stirling screen with the new IO button below the picker, `Burn: 273/480`,
`IO overlay: closed`; `sag-at-open.png` - the SAG screen's strip unchanged
after sharing the widget. No AV frame exists (AV asserts parsed lines and the
bank only), so no visual claim is made for the Stirling overlay beyond the
button frame.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **IO overlay on the smelter screen** (button (154, 25), strip (7, 105)) | **tested** | AU: closed -> open by the button press, panel 0 -> 846 px, frame 0 -> 3,087 px |
| **IO overlay on the Stirling screen** (button (154, 24), strip (30, 63)) | **tested** | AV: opened by the button press, north cycled to pull, `/enderio info` agreeing |
| **per-face IO mode cycle** on both | **tested** | AU: south none -> push -> pull; AV: north none -> push -> pull |
| **face-gated item handler** (smelter, Stirling) | **tested** | AU: hopper coal refused under push, taken under pull; AV: the same on the generator's fuel face (the burnt coal shows as bank FE) |
| **face-gated energy handler** (smelter) | **tested** | AU: 0 FE accepted under push, 1,000 under pull |
| **the saved IO config** and its menu data | **tested** | support `the_io_config_round_trips_through_the_machine_compound`, `the_alloy_menu_declares_the_mode_and_redstone_data_slots`, `the_stirling_menu_declares_the_io_data_slots`; unit `the_alloy_menu_data_carries_the_io_config_and_the_overlay_flag`, `the_stirling_menu_data_carries_the_io_config_and_the_overlay_flag` |
| **the shared widget geometry** on all three screens | **tested** | unit `the_io_widgets_are_upstreams_on_every_machine_screen` (button boxes, cells inside their strip, no cell over a machine slot) |
| **the slot policy per machine** | **tested** | unit `the_machine_slot_policy_is_each_machines_upstream_layout` |
| upstream's 3D preview and raycast face selection | **not ported** | deviation above (2D strip; the pin draws no 3D preview) |
| the machine's own forced push/pull (`distributeResources`) | **not ported** | deviation above; external access is gated |

### Upstream defect check

No upstream defect found in this family: `IOMode`'s flags are internally
consistent with the wrappers that read them, the button positions are the
screens' own layout, and the overlay covers the machine's configuration. The
2D strip and the world-faced keys are deviations forced by the pin's surface,
not defect fixes.

### Changelog (0.2.38)

> **0.2.38 - the IO config overlay on the alloy smelter and Stirling generator.**
> Both screens now carry the SAG mill's IO widget (0.2.37): the (154, 25) /
> (154, 24) button opens a strip with one cell per face, each press cycling that
> face's `IOMode` (`none`, `push`, `pull`, `both`, `disable`), saved in the
> machine and printed by `/enderio info` (`IO:` and `IO overlay:`). The
> smelter's and the generator's item and energy handlers obey it - a `pull`
> face takes a hopper's coal and FE, a `push` face refuses both. Proven in
> game: the smelter's strip drew 846 panel / 3,087 frame pixels after the
> button press, south cycled none -> push -> pull, the hopper's coal and 1,000
> FE were refused under push and taken under pull; the generator's overlay
> opened and its fuel face took the hopper's coal under pull only, the burnt
> coal showing as bank FE. Package: **289,668 B**, sha256
> `e874002f223aa21d2e0e77741df0df87c6ec3ae8a1d564484535c978ffe2d1ad`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **alloy smelter's activity indicator** - upstream `AlloySmelterScreen.init`'s
`ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`, the
same 16 x 16 widget the SAG mill's 0.2.36 slice ported (the state set, priorities,
colours and tooltip already live in `runtime.rs`), now drawn on the smelter's
screen from its own menu data slot. Why it fits the tier: a widget plus one data
slot on an existing screen over reads the smelter already has (`powered`,
redstone control, waiting craft, buffer) - no new capability. In-game
assertion: push a beetroot/clay/egg set and 64,000 FE into the smelter, open its
screen and assert the indicator's ACTIVE colour is drawn while it crafts (the
frame read-open, pixel-scanned in its 16 x 16 box at (153, 89)) and the IDLE
colour 100 ticks after the craft with the inputs gone, the differential being
the two frames' colour counts, with an inverted SELFTEST.

## The alloy smelter's activity indicator (0.2.39, 2026-12-21)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
alloy smelter screen's activity indicator: upstream `AlloySmelterScreen.init`'s
`new ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`,
16 x 16, drawn from the smelter's own machine state set carried in its own menu
data slot. Package **0.2.39** (was 0.2.38).

Merge state measured at gate (2026-12-21): registry `main` (GitHub mirror)
entry head **0.2.32**, and PR **#3371** (`Update enderio 0.2.37`, branch
`submit/enderio-0.2.33`) is **open**, carrying 0.2.33 through 0.2.37 - so
**0.2.39 is unused** on main and in the open PR (0.2.38 is delivered but not
carried by the PR). No PR action in this slice; the orchestrator publishes.

Gate commands (both exit 0, before any edit):

| Command | Line |
|---|---|
| `python3 var/autopilot/licence-gate.py enderio` | `enderio: Unlicense  status=ported -> dispatchable` |
| `python3 var/autopilot/dispatch-gate.py enderio` | `enderio: registry -> OURS on main (status=ported): publish an Update, never an Add` |

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| The smelter screen adds `ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`, 16 x 16 | `client/content/machines/gui/screen/AlloySmelterScreen.java` (`init`) |
| The widget draws the state with the **highest priority number**, falls back to `MachineState.IDLE` when the set is empty, and blits a per-type sprite | `client/content/machines/gui/widget/ActivityWidget.java` (`renderWidget`); the SAG mill's 0.2.36 section |
| The menu syncs the block entity's state set through its own data slot (`statesSyncSlot = addSyncSlot(MachineStatesSyncSlot.readOnly(blockEntity::getMachineStates))`) | `foundation/menu/MachineMenu.java:43,80` |
| The set is the same `MachineBlockEntity` maintenance the SAG mill reads: ACTIVE from `isActive()`, REDSTONE from `!redstoneControl.isActive(signal)`, NO_POWER at an empty buffer, and the crafting task's EMPTY_INPUT / FULL_OUTPUT | `foundation/block/entity/MachineBlockEntity.java:132-140,478`; `PoweredMachineBlockEntity.java:128`; `foundation/task/CraftingMachineTask.java:72-77,151-166` |
| The jar carries `AlloySmelterScreen`, `ActivityWidget`, `MachineMenu`, `MachineState` and `MachineStatesSyncSlot` | `unzip -l enderio-8.2.12-beta.jar` |

The port already computes every input those states derive from in its smelter
tick (the matched recipe, the buffer, the redstone control, the output fit),
so the widget is a draw, a tooltip and one more menu data slot.

### The change

- `src/runtime.rs`: `ALLOY_DATA_STATES` (8) and `ALLOY_DATA_SLOTS` 9;
  `AlloyMenuData` carries `states` and `alloy_write_data` writes it;
  `ALLOY_ACTIVITY_WIDGET` is `[153, 89, 16, 16]` with compile-time panel
  bounds and `alloy_activity_at`. `sag_states` is renamed `machine_states`:
  the rule is upstream's shared `MachineBlockEntity::getMachineStates`, now
  read by both machines (the SAG mill's behaviour is unchanged).
- `src/support.rs`: the SAG screen's activity drawing is extracted to
  `draw_activity_widget` (a framed colour square plus the type's initial at
  the widget box) and called by both screens; the smelter's screen tooltips
  every state it reports; `alloy_smelter_tick` builds its candidate recipes
  once (keeping upstream's lookup order: alloy files then folded vanilla
  smelting, both filtered by the mode), picks the first fitting one and
  writes the mask on both branches - with a task from the matched recipe,
  the post-spend buffer, the redstone control and the input match; without
  one from the matched-input state (a matching input whose output has no
  room is FULL_OUTPUT), the saved buffer and the control.
- Content: `data/enderio/horizon/menu/alloy_smelter.json` `data_slots` 8 -> 9.
- `tools/e2e.sh`: leg AW, the `open_machine` title parameter, the leg index,
  the SELFTEST chain comment and the PASS recap.
- `README.md`, `CONTENT.md`, `RECEIPT.md`, `horizon-mod.toml` + `Cargo.toml`
  (0.2.39), this section.

### Recorded deviations

- The icon is a framed colour square with the type's initial, not upstream's
  per-type sprite - the SAG mill's 0.2.36 deviation.
- The tooltip lines are upstream's en_us English text; the port carries no
  lang key for them.
- `NO_CAPACITOR` is **not ported**: the port's capacitor is optional, so an
  empty capacitor slot is not an error here (the SAG mill's deviation).
- Upstream refreshes ACTIVE every 5 ticks through a block update; the port
  writes the whole set into the menu data every tick it changes.
- The set is derived from the tick's own reads, not from a push/pop state
  registry; the observable mask is the same.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.38 section: **183 passed** at `7ec3f5b`. RED
first, with the new API stubbed (`ALLOY_ACTIVITY_WIDGET` at a placeholder box,
the state slot written as 0), hosted: run **50777897530** -
`fmt` `EXIT:0`, `unit.log` `EXIT:101`: **182 passed; 3 failed** - exactly
`the_alloy_activity_indicator_reads_its_own_menu_slot`,
`the_alloy_activity_widget_sits_where_upstream_puts_it` and the pre-existing
`the_alloy_menu_declares_the_mode_and_redstone_data_slots` (it still asserted
the old 8-slot count against the new constant; the content and the test were
updated in the green step). The e2e job was skipped by the `needs: ladder`
gate.

Kept attempts before the green (all mirrored): red **50770669421** (`fmt`
`EXIT:1`, three diffs applied verbatim), green **50780418269** (unit **185
passed**, then `clippy` `EXIT:101` - two `needless_borrow`s at
`support.rs:3185,3188` on the now-borrowed matched recipe; fixed).

Green: run **50786461824** `conclusion=success` - **185 passed**, 0 failed,
0 warnings.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: the accepted run is the push-triggered twin (no
dispatch). The routing probe for the record answered `ROUTE_BACKEND=github`,
`ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`, `GH_ACTIVE_JOBS=15`,
`GH_CONCURRENT_LIMIT=20` - GitHub primary in the five-pipeline order
(Cloudflare is platform-ineligible for slice kinds, Sengi credits-exhausted,
Groundbox quota-exhausted and the CircleCI token invalid at that moment).
Test branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`95eab5a1da2e873cdac46def9c239fd134cb2b8b` carried the exact slice bytes; run
**50786461824** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **185 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-7ec3f5b-480692c88619 built and selected`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **290,861 B**, version inside `0.2.39`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `bbad3b37c87ba919684784a25025cdad329e5c7ac1f8861d5f3c0f2488582c9c` (both builds and the deployed file) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 33 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |

### In game at this pin (run 50786461824, leg AW)

```
== AW: the alloy smelter's activity indicator shows the active state while crafting and idle after ==
  panel origin: 125,16
  alloy active screenshot: .../e2e-shots/alloy-aw-active.png
  active indicator: count=1602
  after the craft: red dye 12, inputs left beetroot 0 clay 0 egg 0
  alloy idle screenshot: .../e2e-shots/alloy-aw-idle.png
  idle indicator: active count=0, idle count=1665
```

The active frame is the same 16 x 16 box upstream puts the widget in
(153, 89) on the 176 x 208 panel, scanned pixel by pixel: 1,602 pixels of the
ACTIVE green while the smelter crafts the red-dye alloy recipe (beetroot 1,
clay 3, egg 6) with 64,000 FE pushed. The idle frame is the differential: 100
ticks after the craft, with the three inputs consumed and 12 red dye in the
output, the ACTIVE colour is gone (0) and 1,665 pixels of the IDLE grey are
drawn. Both counts would fail if the widget were dropped (0 active while
crafting) or drew the wrong state (the active colour after the craft).
`SELFTEST=1` inverts AN's earlier assertion first, so the inverted run exits
before AW; AW carries its own inversion for a run starting later in the file.

Visual: screenshots read-open 2 frame(s), sha256 c2db67c706d13fb13e76f6be260d655e19aa73b26e8af7e01df16149eb108cc4 162e2684d4373b971b757e5dc35a55863bcbcece254ce9a8574152aa825c25b1, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 at the routing probe; run 50786461824 is the push-triggered twin, no dispatch line); single backend: no other backend tried

The two frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50786461824/`, verdicts in
`visual-verdict.txt`, every frame's hash in `shots-manifest.txt`, PNGs
deleted): `alloy-aw-active.png` - the smelter screen with beetroot/clay/egg
fed, the energy bar full and the activity indicator at (153, 89) green `A`;
`alloy-aw-idle.png` - the same screen after the craft, inputs empty, 12 red
dye in the output and the indicator grey `I` (the picker and mode widget above
it still green `A`).

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **activity indicator on the smelter screen** (upstream `ActivityWidget` at (153, 89), 16 x 16) | **tested** | unit `the_alloy_activity_widget_sits_where_upstream_puts_it`; AW: active `count=1602`, idle `active count=0, idle count=1665`, both frames read open |
| **the state set** (ACTIVE, EMPTY_INPUT, NO_POWER, FULL_OUTPUT, REDSTONE), shared with the SAG mill | **tested** | unit `machine_states_keep_upstreams_types_and_priorities`, `the_sag_state_set_is_upstreams`; AW proves ACTIVE and EMPTY_INPUT in game |
| **the state data slot** | **tested** | unit `the_alloy_activity_indicator_reads_its_own_menu_slot`; support `the_alloy_menu_declares_the_mode_and_redstone_data_slots` |
| per-type sprite icons | **not ported** | deviation above (drawn primitives) |
| `NO_CAPACITOR` state | **not ported** | deviation above (the port's capacitor is optional) |

### Upstream defect check

No upstream defect found in this family: the widget draws the maximum of the
same priorities the enum declares, the tooltip filter is the same, and the
states come from the same `isActive`/`matches`/`placeOutputs` predicates the
port already mirrors.

### Changelog (0.2.39)

> **0.2.39 - the alloy smelter's activity indicator.** The smelter screen now
> carries the SAG mill's 16 x 16 activity indicator at (153, 89): it draws the
> machine's highest-priority state - active, idle, error (no power or output
> full) or redstone-disabled - and tooltips every state it reports, fed from
> the smelter's own menu data slot (the ninth). Proven in game: while the
> red-dye alloy recipe crafted from 64,000 FE the indicator's box scanned
> 1,602 ACTIVE pixels; 100 ticks after the craft, inputs consumed, it scanned
> 0 ACTIVE and 1,665 IDLE. Package: **290,861 B**, sha256
> `bbad3b37c87ba919684784a25025cdad329e5c7ac1f8861d5f3c0f2488582c9c`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **Stirling generator's activity indicator** - upstream
`StirlingGeneratorScreen.init`'s
`new ActivityWidget(leftPos + imageWidth - 6 - 16, topPos + 16 * 4, menu::getMachineStates)`,
16 x 16 at (154, 64) with the old icon set (`useNewIcons` false), the same
widget 0.2.39 shared, drawn on the generator's screen from its own menu data
slot. Why it fits the tier: a widget plus one data slot over reads the
generator already has (burn time, bank, redstone control) - no new capability.
In-game assertion: a coal in the generator and its screen open, assert the
indicator's ACTIVE colour is drawn while it burns (frame read-open,
pixel-scanned in its 16 x 16 box at (154, 64)) and the IDLE colour after the
480-tick burn, the differential being the two frames' colour counts, with an
inverted SELFTEST.

## The Stirling generator's activity indicator (0.2.40, 2026-12-21)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
generator screen's activity indicator: upstream `StirlingGeneratorScreen.init`'s
`new ActivityWidget(leftPos + imageWidth - 6 - 16, topPos + 16 * 4,
menu::getMachineStates)`, 16 x 16 at (154, 64), the three-argument constructor
(the old icon set, `useNewIcons` false), drawn from the generator's own machine
state set carried in its own menu data slot. Package **0.2.40** (was 0.2.39).

Merge state measured at gate (2026-12-21): registry `main` (GitHub mirror)
entry head **0.2.32**, and PR **#3371** (`Update enderio 0.2.38`, branch
`submit/enderio-0.2.33`) is **open**, carrying 0.2.33 through 0.2.38; the
port's delivered 0.2.39 is queued by the orchestrator for the same PR - so
**0.2.40 is unused** on main and in the open PR. No PR action in this slice;
the orchestrator publishes.

Gate commands (both exit 0, before any edit):

| Command | Line |
|---|---|
| `python3 var/autopilot/licence-gate.py enderio` | `enderio: Unlicense  status=ported -> dispatchable` |
| `python3 var/autopilot/dispatch-gate.py enderio` | `enderio: registry -> OURS on main (status=ported): publish an Update, never an Add` |

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

`Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cac`, the clone at
`../_shared/upstream/enderio`, read in place):

| Fact | Citation |
|---|---|
| The generator screen adds `ActivityWidget(leftPos + imageWidth - 6 - 16, topPos + 16 * 4, menu::getMachineStates)`, 16 x 16 | `client/content/machines/gui/screen/StirlingGeneratorScreen.java` (`init`) |
| The three-argument constructor delegates with `useNewIcons` false; the widget draws the state with the **highest priority number**, falls back to `MachineState.IDLE` when the set is empty, and its tooltip lists every state except ACTIVE when more than one is set | `client/content/machines/gui/widget/ActivityWidget.java` |
| `MachineStateType`: ACTIVE(0), IDLE(1), ERROR(2), DISABLED(3), each with that priority | `foundation/state/MachineStateType.java` |
| The menu syncs the block entity's state set through its own data slot (`statesSyncSlot`) | `foundation/menu/MachineMenu.java:43,80` |
| ACTIVE is refreshed every 5 ticks from `isActive()` = `canAct() && isGenerating()` (`burnTime > 0`) | `foundation/block/entity/MachineBlockEntity.java:132-140`; `StirlingGeneratorBlockEntity.isActive/isGenerating` |
| EMPTY_INPUT follows the fuel slot; `setChanged` clears it again while the generator is active | `StirlingGeneratorBlockEntity.java:177,199` |
| FULL_POWER is set when the buffer is full **and** a capacitor is installed | `StirlingGeneratorBlockEntity.java:187` |
| NO_POWER is never reported: the Stirling overrides `updatePowerState` to a no-op | `StirlingGeneratorBlockEntity.java:242`; `PoweredMachineBlockEntity.java:128` |
| REDSTONE from `checkIsRedstoneBlocked` (`!redstoneControl.isActive(signal)`) | `PoweredMachineBlockEntity.java:478` |

The port already computes every input those states derive from in its
generator tick (burn ticks, the buffer, the redstone control, the fuel slot),
so the widget is a draw, a tooltip and one more menu data slot.

### The change

- `src/runtime.rs`: `MachineState::FullPower` (upstream `MachineState.FULL_POWER`,
  ERROR type, bit 32, tooltip "The energy storage is full"); `stirling_states`
  (ACTIVE while generating under the control, EMPTY_INPUT while the fuel slot is
  empty and it is not active, FULL_POWER while the buffer is full with a
  capacitor installed, REDSTONE while the control blocks action - and never
  NO_POWER, as upstream's override means); `STIRLING_ACTIVITY_WIDGET`
  `[154, 64, 16, 16]` with compile-time panel bounds and `stirling_activity_at`;
  `STIRLING_DATA_STATES` (7) and `STIRLING_DATA_SLOTS` (8); `StirlingMenuData`
  carries `states` and `stirling_write_data` writes it.
- `src/support.rs`: the Stirling screen draws the indicator with the SAG mill's
  shared `draw_activity_widget` and tooltips every reported state with
  `activity_tooltip`; `stirling_generator_tick` computes the mask from its own
  reads (burn ticks after the tick, the control, the fuel slot after any
  consume, the buffer after the push, the capacitor-scaled capacity, whether a
  capacitor is installed).
- Content: `data/enderio/horizon/menu/stirling_generator.json` `data_slots`
  7 -> 8.
- `tools/e2e.sh`: leg AX, the leg-index comment, the SELFTEST chain comment and
  the PASS recap.
- `README.md`, `CONTENT.md`, `RECEIPT.md`, `horizon-mod.toml` + `Cargo.toml`
  (0.2.40), this section.

### Recorded deviations

- The icon is a framed colour square with the type's initial, not upstream's
  per-type sprite - the SAG mill's 0.2.36 deviation.
- `NO_CAPACITOR` is **not ported**: the port's capacitor is optional, so an
  empty capacitor slot is not an error here (the SAG mill's deviation).
- The set is derived from the tick's own reads, not upstream's push/pop state
  registry; the observable mask is the same (the SAG mill's deviation).
- Upstream refreshes ACTIVE every 5 ticks; the port writes the whole set into
  the menu data every tick it changes.

### Red -> green (TDD, hosted)

Baseline quoted from the 0.2.39 section: **185 passed** at `7ec3f5b`. RED
first, with the widget box at a placeholder and `stirling_states` returning 0,
hosted (push-triggered run **50797368320** @ `7e39a56`, `unit.log` EXIT:101):
`fmt` `EXIT:0`, **185 passed; 3 failed** - exactly
`the_stirling_activity_indicator_reads_its_own_menu_slot`,
`the_stirling_activity_widget_sits_where_upstream_puts_it` and
`the_stirling_state_set_is_upstreams` (`../_shared/evidence/github-actions-probes/enderio/run-50797368320/unit.log`).
The e2e job was skipped by the `needs: ladder` gate. No other test failed and
the tree compiled clean (no errors, only the intended assertions).

Green: run **50809902452** `conclusion=success` - **188 passed**, 0 failed,
0 warnings.

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

`ROUTE_DECISION` absent: the accepted run is the push-triggered twin (no
dispatch), as at 0.2.39. The routing probe for the record answered
`ROUTE_BACKEND=github`, `ROUTE_KIND=full`,
`ROUTE_RUNNER_LABEL=ubuntu-24.04`; its rationale was the GH queue state
(circuit open on a stalled queued run; Cloudflare platform-ineligible for
slice kinds, Sengi credits-exhausted, Groundbox quota-exhausted, CircleCI token
invalid). The RED run waited ~40 minutes in that queue. Test branch
`test/github-actions-enderio` on `AdLf0208/ender_io` @
`cd14223120bf90f16813cc8ce8c53428f84da479` carried the exact slice bytes; run
**50809902452** `conclusion=success`.

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **188 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 35 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **292,904 B**, version inside `0.2.40`, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| package sha256 | `0e5e38a1ee5877bd32e2e5ae11f5f02e5389466e01011878039dc5ca8915ff8f` (both builds and the deployed file) |

### In game at this pin (run 50809902452, leg AX)

```
== AX: the Stirling generator's activity indicator shows the active state while burning and idle after ==
  panel origin: 125,37
  Stirling active screenshot: .../e2e-shots/stirling-ax-active.png
  active indicator: count=1602
  after the burn: coal left 0, state enderio:stirling_generator[facing=north,powered=false]
  idle indicator: active count=0, idle count=1665
```

The active frame is the same 16 x 16 box upstream puts the widget in, (154, 64)
on the 176 x 166 panel, scanned pixel by pixel: 1,602 pixels of the ACTIVE
green while the coal burnt. The idle frame is the differential: after the
480-tick burn, the fuel consumed and `powered=false`, the ACTIVE colour is gone
(0) and 1,665 pixels of the IDLE grey are drawn. Both counts would fail if the
widget were dropped (0 active while burning) or drew the wrong state (the
active colour after the burn). `SELFTEST=1` inverts AN's earlier assertion
first (AN runs first among the modded legs), so the inverted run exits there
with `EXIT:1`; AX carries its own inversion for a run starting later in the
file.

Visual: screenshots read-open 2 frame(s), sha256 608bfc47a200f0321c27f4875c136e0023cc7082dbd7e82faa47939c22e961aa 99b6a89a5bb6410fd5360948a00ec00e68fb7fbae1890678daae1faec90f0747, verdict recorded, PNGs deleted
CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 at the routing probe; run 50809902452 is the push-triggered twin, no dispatch line); single backend: no other backend tried

The two frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50809902452/`, verdicts in
`visual-verdict.txt`, every frame's hash in `shots-manifest.txt`, PNGs
deleted): `stirling-ax-active.png` - the generator screen with the coal in the
fuel slot, the partial orange burn widget and the activity indicator at
(154, 64) green `A` below the IO button (the picker above it also green `A`);
`stirling-ax-idle.png` - the same screen after the burn, fuel slot empty, burn
widget dark, the energy bar carrying the 19,200 FE made, and the indicator grey
`I` while the picker stays green `A`.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **activity indicator on the generator screen** (upstream `ActivityWidget` at (154, 64), 16 x 16, old icon set) | **tested** | unit `the_stirling_activity_widget_sits_where_upstream_puts_it`; AX: active `count=1602`, idle `active count=0, idle count=1665`, both frames read open |
| **the state set** (ACTIVE, EMPTY_INPUT, FULL_POWER, REDSTONE; never NO_POWER) | **tested** | unit `the_stirling_state_set_is_upstreams`; AX proves ACTIVE and EMPTY_INPUT in game |
| **the state data slot** | **tested** | unit `the_stirling_activity_indicator_reads_its_own_menu_slot`; support `the_stirling_menu_declares_every_data_slot` |
| FULL_POWER in game | **unit only** | needs a full buffer with a capacitor installed; AX runs no capacitor |
| NO_POWER | **not upstream** | the Stirling's `updatePowerState` is a no-op; nothing to port |
| `NO_CAPACITOR` state | **not ported** | deviation above (the port's capacitor is optional) |
| per-type sprite icons | **not ported** | deviation above (drawn primitives) |

### Upstream defect check

No upstream defect found in this family: the widget draws the maximum of the
same priorities the enum declares, the tooltip filter is the same, and the
states come from the same `isActive`/fuel/power predicates the port already
mirrors.

### Changelog (0.2.40)

> **0.2.40 - the Stirling generator's activity indicator.** The generator
> screen now carries the SAG mill's 16 x 16 activity indicator at (154, 64),
> the box upstream's `StirlingGeneratorScreen` puts it in: it draws the
> machine's highest-priority state - active while burning, idle, error (energy
> full) or redstone-disabled - and tooltips every state it reports, fed from
> the generator's own menu data slot (the eighth). Proven in game: while its
> coal burnt the indicator's box scanned 1,602 ACTIVE pixels; after the
> 480-tick burn, fuel consumed and `powered=false`, it scanned 0 ACTIVE and
> 1,665 IDLE. Package: **292,904 B**, sha256
> `0e5e38a1ee5877bd32e2e5ae11f5f02e5389466e01011878039dc5ca8915ff8f`;
> `check` exit 0, `fits 7ec3f5b` made for.

## The Stirling generator's FULL_POWER state in game (0.2.40, evidence-only, 2026-12-21)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The 0.2.40
coverage table left two Stirling rows open - "FULL_POWER in game" (`unit only`)
and "`NO_CAPACITOR` state" (`not ported`). This slice closes the first in game
and keeps the second as the recorded deviation, now with an in-game
differential: the same full buffer draws **no** ERROR fill once the capacitor
is gone. (Upstream would also report `NO_CAPACITOR`, an ERROR, without a
capacitor - `MachineState.java:31` - but this port's capacitor is optional by
its recorded deviation, and the brief's own control asserts no ERROR fill.)

**No product bytes changed**: no `src/`, `assets/`, `data/` or manifest edit -
FULL_POWER already ships in 0.2.40 - so the delivered version stays **0.2.40**
and the package is the same **292,904 B**
`0e5e38a1ee5877bd32e2e5ae11f5f02e5389466e01011878039dc5ca8915ff8f`. The
slice's product is harness leg AY in `tools/e2e.sh` (not packed) plus this
evidence.

Gate measured 2026-12-21 (all before any edit):

| Command | Line |
|---|---|
| `python3 var/autopilot/licence-gate.py enderio` | `enderio: Unlicense  status=ported -> dispatchable` |
| `python3 var/autopilot/dispatch-gate.py enderio` | `enderio: registry -> OURS on main (status=ported): publish an Update, never an Add` |
| `python3 ports/tools/precheck-mod.py enderio` | exit 0; `jar licence: CC0 (rank 0) from enderio-8.2.12-beta.jar` |

Registry state at the gate: `origin/main` entry head **0.2.32**, open PR
**#3371** (`Update enderio 0.2.39`, branch `submit/enderio-0.2.33`) carrying
0.2.33 through 0.2.39, with the delivered 0.2.40 queued for the same PR by the
orchestrator. 0.2.40 is used; this slice changes no product bytes, so no new
version is needed. No PR action in this slice; the orchestrator publishes.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream does (already cited in 0.2.40, re-read for this leg)

| Fact | Citation |
|---|---|
| FULL_POWER is `energyStored >= maxEnergyStored && isCapacitorInstalled()` | `StirlingGeneratorBlockEntity.java:187` (energy storage `onContentsChanged`; also `loadAdditional`/`setLevel`) |
| `NO_CAPACITOR` is `supportsCapacitor() && !isCapacitorInstalled()`, an ERROR-type state ("Install a capacitor to be able to use this machine") | `PoweredMachineBlockEntity.java:239`; `MachineState.java:31` |
| The Stirling declares `CapacitorSupport.REQUIRED` | `StirlingGeneratorBlockEntity.java` constructor |
| The activity widget draws the highest-priority state (ERROR outranks ACTIVE) | `ActivityWidget.java`; `MachineStateType.java` |

### The leg (AY, `tools/e2e.sh`)

A fresh generator at (58,8), nothing beside it; a basic capacitor clicked into
menu slot 301 (level 1: capacity 64,000, efficiency 80 + 20 = 100 %, 40 FE/t)
and 8 coal put in the fuel slot. From empty the buffer needs 64,000 / 40 =
1,600 burn ticks, so the third coal is still burning when it reads full. The
leg polls one `/enderio info` readout (marker-bounded: `Energy` and `Burn` from
the same reply) until `Energy: 64000/64000 FE` **and** burn ticks > 0, shoots
the frame, scans the 16 x 16 box at (154, 64) for the ERROR fill (255, 85, 85)
and the ACTIVE green (85, 255, 85), then clicks the capacitor back out to an
empty player slot, re-reads the same full buffer and scans for ERROR again.
A SELFTEST inversion fails on a non-zero ERROR read when `SELFTEST=1`.

### Hosted run (Tier G, `gh-slice.sh`)

Branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`1225cf7f53cb9ba17adc8b439a230ee0af581772` (the exact slice bytes), run
**50822849563** `conclusion=success`, push-triggered (no dispatch, so no
`ROUTE_DECISION` line), runner `ubuntu-24.04`. Logs mirrored to
`../_shared/evidence/github-actions-probes/enderio/run-50822849563/`.

| Step | Result |
|---|---|
| fmt / unit / clippy | `EXIT:0` x3 - **188 passed**, 0 failed, 0 warnings (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| e2e default (control + every leg + F same run) | `PASS: ...` + `EXIT:0` (`e2e-human.log`; 37 frames, `SHOT_GATE=PASS`) |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) - AN's inversion fires first; AY's own inversion is the later safety net |
| package x2 (hosted workflow) | `BUILD_CMP=identical`, **292,904 B**, `0e5e38a1...ff8f` both builds (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| deployed package | `PACKAGE_DEPLOYED path=ports/enderio/enderio.hmod size=292904 sha256=0e5e38a1...ff8f` (`package-deployed.txt`) |

### In game (run 50822849563, leg AY)

```
== AY: the Stirling generator's full buffer draws FULL_POWER only with a capacitor ==
  panel origin: 125,37
  capacitor slot 301: enderio:basic_capacitor 1
  full buffer: energy 64000/64000, burn 200
  full-buffer indicator: error count=1710, active count=0
  capacitor slot after the click out: empty
  control buffer: energy 64000/64000
  control indicator: error count=0
```

The full buffer with the capacitor scanned **1,710** ERROR pixels and 0 ACTIVE
ones while 200 burn ticks remained - ERROR outranks ACTIVE, and both counts
would fail if the widget were dropped or drew the wrong state. After the
capacitor was clicked out, the same `64000/64000 FE` buffer scanned **0** ERROR
pixels, and the frame read-open shows the green ACTIVE `A` instead (the coal
still burnt), so the zero is not a blank widget. The energy came from burning
coal in the leg itself (the `/enderio info` readout is the leg's own).

Visual: screenshots read-open 2 frame(s), sha256 97e7281211f4e1eb60384f50383fd56982242bd34f1f19cd7987182739476381 2f49fafef6ca4804122c6c86ded526d9854610d720eabba6bd7984e29738201d, verdict recorded, PNGs deleted
CI: backend=github (push-triggered run 50822849563 on AdLf0208/ender_io, runner ubuntu-24.04; no dispatch, so no ROUTE_DECISION line); single backend: no other backend tried

The two frames (the run's `e2e-shots` artifact, mirrored to
`../_shared/evidence/enderio/shots-50822849563/`, verdicts in
`visual-verdict.txt`, every frame's hash in `shots-manifest.txt`, PNGs
deleted): `stirling-ay-full.png` - the generator screen with the basic
capacitor in its slot, coal in the fuel slot, the full red energy bar and the
chat lines `Energy: 64000/64000 FE`, `Generating: 40 FE/t`,
`Efficiency: 100%`, `Burn: 200/600 ticks`; the indicator at (154, 64) is the
red ERROR `!` while the picker above it stays green `A`.
`stirling-ay-control.png` - the same screen after the capacitor was clicked
out: the same `64000/64000 FE`, `Efficiency: 80%`, `Burn: 178/600 ticks` and
the indicator now the green ACTIVE `A`, no ERROR.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| **FULL_POWER in game** (ERROR fill at (154, 64) while the buffer is full with a capacitor and a coal burning) | **tested** | AY: `error count=1710, active count=0`; frame read-open |
| FULL_POWER differential (the same full buffer, no capacitor -> no ERROR fill) | **tested** | AY control: `error count=0` with `64000/64000`; frame read-open (ACTIVE drawn) |
| **the state set** (ACTIVE, EMPTY_INPUT, FULL_POWER, REDSTONE; never NO_POWER) | **tested** | unit `the_stirling_state_set_is_upstreams`; AX (ACTIVE, EMPTY_INPUT) and AY (FULL_POWER) in game |
| **the state data slot** | **tested** | unit `the_stirling_activity_indicator_reads_its_own_menu_slot`; support `the_stirling_menu_declares_every_data_slot` |
| NO_POWER | **not upstream** | the Stirling's `updatePowerState` is a no-op; nothing to port |
| `NO_CAPACITOR` state | **not ported** | recorded deviation: the port's capacitor is optional, so no capacitor is not an error; AY's control is its in-game differential (upstream would draw an ERROR there) |
| per-type sprite icons | **not ported** | deviation (drawn primitives) |

### Upstream defect check

None found in this family: the FULL_POWER predicate and the capacitor gate are
what the port mirrors, and the in-game read matches them.

### Changelog

None: no product bytes changed (the delivered 0.2.40 package stands). The
harness leg AY is the slice's change; `hmod-package-50822849563` rebuilt
byte-identical.

## The soul binder and the soul vial (0.2.41, 2026-12-22)

Pin **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** + mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged; no recut). The
fourth machine: `enderio:soul_binder` - a 5-slot container (soul storage,
ingredient, two outputs, capacitor), a 128,000 FE input-only buffer, the
`enderio:soul_binding` recipe type over carried data - and the
`enderio:soul_vial` item, which stores one mob as an `enderio:soul` stack
component (capture on a mob right click, release on a block, tooltips).
Package **0.2.41** (was 0.2.40).

Merge state measured at the gate (2026-12-22): registry `main` (GitHub
mirror) entry head **0.2.32**; PR **#3371** (`Update enderio 0.2.40`, branch
`submit/enderio-0.2.33`) is **open**, carrying 0.2.33 through 0.2.40 - so
**0.2.41 is unused** on main and in the open PR. `licence-gate.py enderio` and
`dispatch-gate.py enderio` exit 0 (`Unlicense status=ported`; `OURS on main`),
and `precheck-mod.py enderio` exits 3 by design for an already-ported
continuation. Gate log: `../_shared/evidence/enderio/soulbinder-0.2.41/gate.log`.

**Respawn state, handled deliberately:** the session that wrote most of this
slice died on a provider limit with `horizon-mod.toml`/`Cargo.toml`, README
and CONTENT already reading 0.2.41 while `notes.md` still ended at 0.2.40 and
the delivered `.hmod` was the 0.2.40 package. The resumed session kept
**0.2.41** (measured unused above), fixed the six compile errors the last
pre-respawn hosted run (50849827793: binder slot import, `SOUL_VIAL` import
route, NBT `Float` bits, `host.living(...).max_health`, `JavaString` from
`&str`, one arm type) and finished red -> green.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

### What upstream actually does (read, not guessed)

Repository `Team-EnderIO/EnderIO` at tag `v8.2.12-beta` (`9d35cace…`, read in
place at `../_shared/upstream/enderio`), plus the exact ATM10 jar for the
inventory (no decompilation).

| Fact | Citation |
|---|---|
| The binder layout: `INPUT_SOUL`, `INPUT_OTHER`, a two-slot `OUTPUT`, capacitor | `SoulBinderBlockEntity.java:66-68,133-144` |
| Capacity 128,000 uI, usage 60 uI/t | `EnergyConfig.java` (`soulBinder` push) |
| A craft spends the recipe's total FE and returns the output plus `EIOItems.SOUL_VIAL.getDefaultInstance()`, shrinking the soul and the ingredient by one | `SoulBindingRecipe.java:46-72`; `SoulBinderBlockEntity.java:253-258` |
| `matches`: a soul-storage item whose soul is present, the ingredient, then `entity_type` / `mob_category` / `soul_data` selectors and the XP level | `SoulBindingRecipe.java:81-125` |
| The XP tank is the recipe's third input (a fluid); the port records it as a gap | `SoulBindingRecipe.java:109,125,138` |
| The vial stores the entity type, the entity's tag and (separately) its max health | `SoulVialItem.java`; `Soul` codec |
| `ShapedEntityStorageRecipe` is a crafting-table wrapper that binds a soul into a crafting result - a different family from the binder's | `foundation/soul/ShapedEntityStorageRecipe.java` |

### The change

- `src/runtime.rs`: `MachineKind::SoulBinder` (5 slots; soul+ingredient insert,
  the two outputs extract; the energy key and 128,000 capacity); the binder
  constants (`BINDER_SLOTS`, slot indices, `SOUL_BINDER_CAPACITY`,
  `SOUL_BINDER_USAGE`, `BINDER_MENU`, data-slot indices); `StoredSoul`;
  `SoulBindingRecipe` and `soul_binding_matches` (selectors judged only where
  the surface exists - a `mob_category` or `soul_data` recipe never matches
  rather than guessing); `binder_output_fits`; `BinderMenuData`,
  `binder_write_data`, `binder_progress_fraction`; the 176 x 166 screen layout
  (`BINDER_SCREEN_SLOTS`, arrow, energy bar) with compile-time bounds.
- `src/support.rs`: the `enderio:soul` component (`SoulTag`) declared before
  content; `SoulVialCatch` / `SoulVialRelease` / `SoulVialTooltip` item parts;
  `soul_binder_container`/`_battery`/`_facing`/`_click`/`_part`/`_screen`; the
  recipe JSON reader and `soul_binder_tick` (first matching recipe in file
  order, FE progress saved per recipe id, consumes the vial + ingredient and
  produces the bound item + an empty vial when the recipe's FE is paid).
- `src/lib.rs`: the binder block entity, container, energy capability, parts,
  recipe type + raw serializer; the vial's three item parts; the soul
  component in `component_types`.
- Content: `enderio:soul_binder` (block/menu/loot/model/blockstate/lang),
  `enderio:soul_vial` (item/model/upstream texture/lang), and one
  soul-binding recipe (provenance below).
- `tools/e2e.sh`: leg AZ (captured silverfish soul + cobblestone -> infested
  cobblestone for exactly 10,000 FE, empty vial returned, no-energy control),
  the binder screenshot; leg F's survival break made diagnostic and retried
  once; `binder_energy` reads only the held/capacity readout line.

### Carried recipe provenance (recorded)

The installed jar ships **no** `soul_binding` recipe files (1,245 recipe
entries, none of that type), although upstream's generated resources at the
same tag carry 22 under `data/enderio/recipe/soulbinding/`. The port carries
one of them, `infested_cobblestone` (semantically byte-identical to
`enderio/src/generated/resources/data/enderio/recipe/soulbinding/infested_cobblestone.json`),
to exercise the family; the other 21 are a gap. This is upstream's own data,
not an invented recipe - but it is not from the jar, so it is named here.

### Red -> green (TDD, hosted)

RED first, with `soul_binding_matches` stubbed `todo!()`: run **50922746934**
@ `e8a75dd`, `fmt` `EXIT:0`, `unit.log` **EXIT:101** - **193 passed; 3
failed**, exactly the three new recipe tests
(`a_soul_recipe_without_a_selector_takes_any_soul`,
`the_mob_category_and_soul_data_forms_are_not_guessed`,
`the_soul_binding_recipe_matches_its_entity_type_and_input`), each panicking
`not yet implemented` at `src/runtime.rs:4256`; the e2e job was skipped by the
`needs: ladder` gate (`../_shared/evidence/github-actions-probes/enderio/run-50922746934/unit.log`).
Green: run **50944361928**, **196 passed**, 0 failed, 0 warnings.

Three green attempts preceded it, each a harness defect with the package
unchanged (309,708 B, `96842b24…`, both builds in every run): **50923598575**
failed in AZ because `binder_energy` leaked `ctl wait`'s JSON reply;
**50928189747** failed at `the binder holds '63760' FE after the push` (the
inputs were clicked in before the buffer read, so four ticks - 240 FE - were
already spent); **50937088750** died at leg F's `ctl break` (the reply was
captured and lost under `set -e`; F now prints it and retries once).

### Ladder (pin `7ec3f5b`, hosted via `gh-slice.sh`)

Test branch `test/github-actions-enderio` on `AdLf0208/ender_io` @
`822b19c830a17308568d7a25bc235f13b6c3fe60` carried the exact slice bytes; run
**50944361928** `conclusion=success`, push-triggered (no dispatch, so no
`ROUTE_DECISION` line; the routing probe read GH core 96% - GitHub primary).

| Step | Result |
|---|---|
| fmt / test / clippy | `EXIT:0` x3 - **196 passed**, 0 failed, **0 warnings** (`fmt.log`, `unit.log`, `clippy.log`) |
| native-build | `EXIT:0` (`native-build.log`) |
| e2e default (control + every leg + F + AZ in one run) | `PASS: …` + `EXIT:0` (`e2e-human.log`; 38 frames, the workflow's screenshot gate: "38 PNG frame(s) captured in the default e2e leg") |
| SELFTEST inverted | `FAIL: SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)` + `EXIT:1` (`e2e-selftest.log`) |
| package x2 | `BUILD_CMP=identical`, **309,708 B**, 258 entries, `96842b24…` both builds, no `Cargo.lock` packed (`package-manifest.txt`) |
| check / fits | `CHECK_EXIT=0` / `FITS_EXIT=0` (`7ec3f5b  made for`) (`package-check.log`, `package-fits.log`) |
| deployed package | `PACKAGE_DEPLOYED path=ports/enderio/enderio.hmod size=309708 sha256=96842b24…` (`package-deployed.txt`) |

### In game at this pin (run 50944361928, leg AZ)

```
== AZ: the soul binder binds a captured soul with cobblestone from FE ==
  captured silverfish 2320: 0 left
  bound: infested cobblestone 1; energy 64000 -> 54000; soul slot 0, cobblestone left 0, empty vial in output 1
  soul binder screenshot: .../e2e-shots/soulbinder-az.png
  captured silverfish 2348: 0 left
  no-energy control after 100 ticks: soul vial 1, cobblestone 1, infested cobblestone 0
```

AZ is the fail-capable core: a real mob right click fills the vial (the
silverfish leaves the level), the vial and the cobblestone are clicked into
their menu slots, and after 64,000 FE are pushed the craft appears with the
buffer read exactly 64,000 -> 54,000 (the recipe's 10,000), the soul slot
empty, the cobblestone consumed and one empty vial in the second output.
The control binder holds the same two inputs and makes nothing over 100
ticks. Every value is a parsed `ctl` read. `SELFTEST=1` exits at AN's earlier
inversion (the first modded leg) before reaching AZ, so AZ's own inversion is
the later safety net, not the one the inverted run proves - stated, not
claimed.

Visual: screenshots read-open 1 frame(s), sha256 0f3acc447ac6b54634319ac5d6ead40ee2583d4dbbb61a43ea59fd3b2eff7a95, verdict recorded, PNGs deleted
CI: backend=github (push-triggered run 50944361928 on AdLf0208/ender_io, runner ubuntu-24.04; routing probe read GH core 96%, no dispatch, so no ROUTE_DECISION line); single backend: no other backend tried

The AZ frame (all 38 frames' hashes in
`../_shared/evidence/enderio/shots-50944361928/shots-manifest.txt`, the verdict
in `visual-verdict.txt` beside it, PNGs deleted) shows the Soul Binder GUI:
both inputs empty, the arrow dark, infested cobblestone in output 0, one empty
soul vial in output 1, and the chat line `Energy at 20,100,8: 54000…` -
agreeing with the parsed assertions.

### Coverage at this pin

| Family | State | Where it is proved |
|---|---|---|
| soul binder block, 5-slot menu, screen, 128,000 FE input buffer | **tested** | AZ craft + menu reads + frame; unit `the_soul_binder_menu_declares_every_data_slot`, layout/menu-data tests |
| `SoulBindingRecipe` matching (`entity_type`, no selector) and FE cost | **tested** | unit recipe tests; AZ 64,000 -> 54,000 |
| `mob_category` / `soul_data` selectors | **blocked(no category table / soul data reload listener)** | unit `the_mob_category_and_soul_data_forms_are_not_guessed` |
| recipe `experience` (XP tank) | **not ported** | recorded gap; the carried recipe needs 0 XP |
| soul vial capture (mob -> component) | **tested** | AZ: silverfish captured, 0 left, vial consumed by the binder |
| soul vial release (summon) | **unit only, not in game** | implemented; not exercised in AZ - next slice |
| `ShapedEntityStorageRecipe` (crafting-table soul binding) | **not ported** | foundation/soul family, named in the brief; next slice |
| the other 21 soulbinding recipes | **not ported** | only infested_cobblestone carried |
| soul vial stack size 1 | **deviation** | upstream's item default; a filled vial never stacks because of its component |
| stirling / alloy / SAG / conduit families | **tested** | A-AY re-ran green in the same run (unchanged) |

### Changelog (0.2.41)

> **0.2.41 - the soul binder and the soul vial.** The fourth machine,
> `enderio:soul_binder`: a 5-slot menu (soul storage, ingredient, two
> outputs, capacitor), a 128,000 FE input-only buffer and the
> `enderio:soul_binding` recipe type - the stored soul's entity must match the
> recipe's `entity_type` (or the recipe names none) and the ingredient its
> input, 60 FE/t until the recipe's FE is paid - with the bound item and an
> empty soul vial as results. The `enderio:soul_vial` stores one mob as an
> `enderio:soul` component: right-click a mob to capture it, a block to
> release it, with tooltips. Proven in game (leg AZ): a captured silverfish
> soul plus cobblestone bound infested cobblestone for exactly 10,000 FE
> (64,000 -> 54,000), the vial and cobblestone consumed and an empty vial
> returned, while a no-energy binder kept both inputs. Recorded gaps: the XP
> tank, `mob_category`/`soul_data` selectors, the shaped entity-storage
> crafting recipes, the other soulbinding data files, and the vial release not
> yet exercised in game. Package: 258 entries, **309,708 B**, sha256
> `96842b24ce9da3b2195d9234fa43c0c1ddeccb23aee02649372e2483dbb12608`;
> `check` exit 0, `fits 7ec3f5b` made for.

## Next slice

The **shaped entity-storage recipes** - `ShapedEntityStorageRecipe`
(`foundation/soul/ShapedEntityStorageRecipe.java`, a `WrappedShapedRecipe`
whose `assemble` binds the soul from the soul-storage ingredient into the
result and whose `matches` requires that storage). Why it fits the tier: a
crafting recipe wrapper over the soul component this slice registered, no new
capability. In-game assertion: craft a soul-storage item with a shaped recipe
in a real crafting table with a filled `enderio:soul_vial` in the grid and
assert the result carries the vial's `enderio:soul` component (the same
entity_type the vial held), while the same recipe without the vial matches
nothing; inverted SELFTEST.
