# Ender IO for Horizon

A native Horizon port of **Ender IO 8.2.12-beta** (`Team-EnderIO/EnderIO`,
**CC0** in the jar's `mods.toml`, **Unlicense** text in the repository), a
campaign of slices. Current package: **0.2.39**.

This is one flat SDK package (`api = "0.2"`): the code in `src/` and the carried
content in `assets/` and `data/` travel in the same `.hmod`.

**LOCAL-ONLY** until the maintainer approves publishing (ARCHITECTURE.md §8);
CC0/Unlicense needs no permission to publish, only the campaign's approval. The
content is carried from the exact ATM10 jar - provenance in
`../_shared/carry-work/enderio/SOURCE.md` and `LICENSE-NOTICE.md`.

- Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, for Minecraft
  26.3. The pin is `[native]` in `horizon-mod.toml`.
- Class/tier: `content` / `deep` (per `horizon/docs/modpacks.md`).
- Upstream behaviour, the slice boundary and every recorded deviation:
  [notes.md](notes.md) and [FINDINGS.md](FINDINGS.md).

## What it does today

- **Item conduit** (`enderio:conduit`): joins another conduit or any block with
  an item container on the touching side, keeps a per-side extract/insert
  configuration in its block entity, and moves its tier's jar-data rate from
  each extracting side into the network's inserting sides. Per side: redstone
  control, allow/deny item filter lists, dye channel, priority and self-feed.
  Right-click opens the conduit screen; the Conduit Probe prints the same
  eight-line readout in chat. Tiers ride the `enderio:conduit` component.
- **Redstone conduit** (`enderio:redstone_conduit`, 0.2.13): carries redstone
  power between its connected sides per dye channel - each extract side reads
  its neighbour's signal into its channel (per-channel maximum), each insert
  side outputs its insert channel as weak power and answers redstone queries.
- **Energy conduit** (`enderio:energy_conduit`, 0.2.14): moves FE between the
  energy handlers its connected sides reach. An extract side pulls up to 8,000
  FE per tick from its neighbour and hands it to the insert sides in priority
  order; its `ENERGY` capability forwards a neighbour's push into an extract
  side inside the caller's transaction (upstream's `EnergyConduitStorage`).
- **Basic capacitor bank** (`enderio:basic_capacitor_bank`, 0.2.14): a
  500,000 FE buffer on every side, read and written by `/enderio energy`.
- **Fluid conduit** (`enderio:fluid_conduit`, 0.2.15): moves fluids between the
  fluid handlers its connected sides reach. Every 5 ticks (the type's tick
  rate) each extract side spends up to 1,000 mB (200 mB/tick) filling the
  insert sides in priority order; defaults are upstream's (insert off, extract
  on, `never_active`, green channels).
- **Basic fluid tank** (`enderio:fluid_tank`, 0.2.15): one 16,000 mB tank on
  every side, read and filled by `/enderio fluid`.
- **Facades** (0.2.16): a carried `Conduit Facade` item covers one conduit face
  (right-click that face with it held); the cover is saved per face in the
  block entity, selected by the block's `facade_<face>` state, and returned by
  the block's loot when it is broken. A cover is no capability: the conduit
  keeps moving its items, fluids, FE or redstone under it. The painted
  appearance of the block behind the facade is not rendered yet (a static
  plate stands in; the painted-block renderer and the painting machine are
  later work).
- **Yeta Wrench** (0.2.17): cuts a conduit face's connection (saved per face,
  drawn off, out of the network and every conduit kind's ports) and restores
  it where a neighbour reconnects; while a `hide_facades` item (the wrench or
  the conduit item) is held a broken conduit returns no facade item. The
  per-player plate hiding needs a renderer and is not ported; no recipe yet
  (it needs `enderio:grains_of_infinity`).
- **Waterlogging** (0.2.18): every conduit block is waterloggable as
  upstream's bundle block is - a conduit placed into water reads
  `waterlogged=true`, its state holds the water, and breaking it leaves the
  water back. A dry placement is `waterlogged=false`.
- **The bundle** (0.2.19): one conduit block holds several conduit kinds at
  once (up to four, one per type) - click another conduit kind's item on it to
  add it, one item consumed outside creative. Each kind keeps its own
  per-side configuration and ports; the drawn faces are the union of the
  kinds' connections. The extras save in the block entity's `Conduits` list
  beside the host's legacy keys, so a pre-bundle world reads as one conduit
  (the save migration). A sneak-wrench removes the newest conduit and hands
  its item back. `/enderio config <pos> <kind> ...` addresses one kind and
  `/enderio info` prints a named group per kind.
- **The alloy smelter** (`enderio:alloy_smelter`, 0.2.20): the first machine.
  Three input slots and an output, a 64,000 FE buffer that only takes energy,
  and the `enderio:alloy_smelting` recipe type over the carried data files. It
  crafts while it has FE (20 FE per tick, the recipe's stated total) and holds
  its inputs when it has none. Its menu and screen (0.2.22) open on
  right-click: the four machine slots and the player's inventory, with the
  progress arrow drawn from the menu's data slots (progress and recipe total)
  and the energy bar. The capacitor (0.2.28) rides the menu's fifth machine
  slot and scales the FE per tick (`QuadraticScalable(ENERGY_USE)`). The mode
  widget (0.2.31, the screen's (154, 61) button) cycles upstream's three
  modes - `furnace` (vanilla smelting only), `all` (the default, both) and
  `alloys` (alloy smelting only) - and saves the mode: vanilla smelting
  recipes (1,500 FE each, up to three items per craft) run only while the
  mode allows smelting, the alloy recipes only while it allows alloying. Its
  redstone picker (0.2.32, the screen's (154, 43) button, just above the mode
  widget) cycles the four upstream redstone modes and saves the mode: while
  it blocks action the machine advances no craft (its progress is kept) and
  takes none, exactly upstream's `canAcceptTask` (`hasEnergy()` and not
  redstone-blocked). Its activity indicator (0.2.39) draws the smelter's
  highest-priority machine state as a 16 x 16 icon at (153, 89) - active,
  idle, error (no power / output full) or redstone-disabled - and tooltips
  every state it reports, the same `ActivityWidget` the SAG mill's screen
  carries, fed from the smelter's own menu data slot.
- **The alloy ingots** (0.2.21): `conductive`, `pulsating`, `energetic`,
  `vibrant`, `redstone`, `dark_steel`, `soularium` and `end_steel` ingot items
  carried with their upstream textures, with the smeltable alloy recipes
  (conductive, pulsating, redstone, energetic, vibrant and soularium) in the
  same alloy smelter. The `c:ingots/*_alloy` tags now name these ingots
  instead of the vanilla stand-ins, so the conduit tier recipes spend real
  alloy.
- **The SAG mill** (`enderio:sag_mill`, 0.2.23): the second machine - one
  input slot and four outputs, the same 64,000 FE input-only buffer, and the
  `enderio:sag_milling` recipe type over the carried data files (coal ->
  powdered coal, stone -> cobblestone, both 2,400 FE). Guaranteed outputs always
  drop; each further output rolls its chance from the level's random stream.
  The carried dark steel alloy recipe smelts from the powdered coal it makes
  (`c:dusts/coal`). Its menu and screen (0.2.24) open on right-click: the six
  machine slots and the player's inventory, with the top-down progress bar
  drawn from the menu's data slots (progress and recipe total). The grinding
  ball (0.2.25) rides the menu's sixth machine slot: the eight Ender IO balls
  (plus vanilla flint) scale the mill's FE cost, output passes and chances and
  wear out by the FE they spend, exactly as the jar's data map declares. The
  capacitor (0.2.28) rides the menu's seventh machine slot and scales the FE
  per tick like the smelter's, and the energy bar is drawn. The durability
  widget (0.2.35) draws the loaded ball's remaining wear as a 4 x 16 bar at
  (142, 39) beside its slot, filled top-down, and tooltips the ball and its
  remaining percentage. Its `powered` state (0.2.33) is upstream's shared
  `ProgressMachineBlock` read of `isActive()`: the front switches to the
  active model while the mill has FE and a grind in progress, and goes dark
  when the craft completes or the buffer or input is empty. Its redstone picker
  (0.2.34, the screen's (154, 61) button) cycles the four upstream redstone
  modes and saves the mode: while it blocks action the mill grinds nothing and
  keeps its coal and FE. The activity indicator (0.2.36) draws the mill's
  highest-priority machine state as a 16 x 16 icon at (153, 89) - active,
  idle, error (no power / output full) or redstone-disabled - and tooltips
  every state it reports, i.e. upstream's `ActivityWidget`. The IO config
  overlay (0.2.37) opens from the (154, 43) button: one cell per face cycles
  that side's upstream IO mode (`none`, `push`, `pull`, `both`, `disable`),
  and the mill's item and energy handlers obey it - a `pull` face takes a
  hopper's items and FE, a `push` face refuses both. The same overlay is on the
  alloy smelter's (0.2.38, the (154, 25) button) and the Stirling generator's
  ((154, 24)) screens, each with its own menu data slots and face-gated item and
  energy handlers.
- **The capacitors** (0.2.28): `enderio:basic_capacitor` (level 1),
  `enderio:double_layer_capacitor` (2) and `enderio:octadic_capacitor` (3),
  upstream's `CapacitorData.simple(base)` - every modifier reads the same
  level. A machine's capacitor slot scales its energy capacity and use
  quadratically; the Stirling generator's generation linearly and its fuel
  efficiency in steps. The double-layer and octadic recipes are carried (the
  basic one needs `c:dusts/grains_of_infinity`, not carried).
- **The Stirling generator** (`enderio:stirling_generator`, 0.2.26): the third
  machine - one fuel slot, a 64,000 FE buffer that only gives energy out, and a
  tick that burns any furnace fuel for its furnace burn time scaled to 480 ticks
  per coal (0.375 burn speed x 80 % efficiency), makes 40 FE per burning tick
  and pushes the buffer into every adjacent energy handler, evenly. Its menu
  and screen (0.2.27) open on right-click: the fuel slot and the player's
  inventory, with the bottom-up burn widget drawn from the menu's data slots
  (burn ticks left and the fuel's duration) and the energy bar. Its capacitor
  (0.2.28, menu slot 301) scales the buffer (`64,000 x level^2`), the generation
  (`40 x level`) and the fuel efficiency (`80 + 20 x level`), upstream's three
  scalables. Its `powered` block state (0.2.29) follows the burn - set while a
  fuel burns and cleared when it stops, as upstream's `ProgressMachineBlock`
  does - and the front model switches to the animated active texture while it
  is lit. Its redstone picker (0.2.30, the screen's top-right widget) cycles
  the four upstream modes on a click and saves the mode: it gates the fuel
  intake (a burn already going ignores it, as upstream's own comment says),
  and `powered` is lit only while the mode allows action. Its activity
  indicator (0.2.40) draws the generator's highest-priority machine state as
  a 16 x 16 icon at (154, 64) - active while it burns, idle, error (energy
  full) or redstone-disabled - and tooltips every state it reports.
- **The soul binder and the soul vial** (0.2.41): the fourth machine -
  `enderio:soul_binder` with a 128,000 FE input buffer, a soul slot, one
  ingredient slot, two output slots and a capacitor, running the carried
  `enderio:soul_binding` recipes (the vial's stored entity must match the
  recipe's `entity_type`, the ingredient its input; 60 FE/t until the
  recipe's FE is paid). Its menu and screen open on right-click (slot layout,
  progress arrow and energy bar). The `enderio:soul_vial` stores one mob:
  right-click a living mob to capture it, right-click a block to release it;
  the stored entity is an `enderio:soul` component. The XP-juice requirement
  and the shaped entity-storage crafting recipes are recorded gaps.
- `/enderio info|config|tier|filter|channel|priority|energy|fluid` -
  operator-only diagnostics that read and write the same block-entity
  configuration the screen and probe use.

## Layout

```text
horizon-mod.toml      the only manifest: id/name/version/api/side/capabilities + [native] pin
Cargo.toml            one crate; its only dependency is horizon-mod-api from .horizon/sdk/
src/lib.rs            the one #[mod_api::horizon_mod] impl Hooks
src/support.rs        the glue: block entity parts, the level tick, commands, capability proxies
src/runtime.rs        the pure rules (faces, configuration, cycles, allocation) and their tests
assets/enderio/       the carried blockstates, models, textures, lang
data/enderio/         the carried blocks, items, recipes, loot tables, tags, creative tab
tools/e2e.sh          the in-game scenario (needs a launcher-built game; see notes.md)
enderio.hmod          the deliverable
```

## Using it

- Place conduits between containers/handlers; a conduit joins another conduit
  and whatever its kind can reach (item: inventory, energy: energy handler,
  fluid: fluid handler, redstone: every non-air neighbour).
- The item conduit's defaults are upstream's: extract on every side, insert
  nowhere, redstone control `never_active` - set the source side's control and
  the destination's insert, e.g. `/enderio config <x> <y> <z> west redstone always_active`
  then `/enderio config <x> <y> <z> east insert on`.
- The energy conduit defaults to insert and extract on every side,
  `always_active`, so a placed conduit moves FE both ways until a side is turned
  off: `/enderio config <x> <y> <z> west insert off`.
- The fluid conduit's defaults are upstream's too: extract on every side,
  insert nowhere, `never_active` - same commands, one side at a time.
- `/enderio energy <x> <y> <z>` reads a capacitor bank's stored/capacity FE;
  `set <n>` writes it and `push <side> <n>` calls the `ENERGY` capability on that
  side as a neighbour machine would.
- `/enderio fluid <x> <y> <z>` reads a tank's contents; `set <n>` fills it with
  water and `clear` drains it.

## What it does not do yet

The machines' menus and screens beyond the alloy smelter's and the SAG
mill's, the other machines, the creative power source, the mobs, armour and
items, and the rest of the alloy system (the end steel recipe needs dark steel
and the ender dust chain). Each is a later slice - the full
list is in [notes.md](notes.md).

## Building

The slice pipeline is hosted (GitHub Actions primary) through
`ports/tools/gh-slice.sh` on the author repo's `test/github-actions-enderio`
branch: the workflow runs the ladder (fmt, clippy, tests), builds the package
twice (byte-identical), runs `cargo horizon-mod check`/`fits` and the in-game
e2e (default + inverted SELFTEST), and uploads the delivered `.hmod`;
`gh-slice.sh mirror` deploys it here. No local cargo/build/test/e2e runs on the
dev host (the runtime guard refuses them). `.horizon/sdk/` is fetched per
clone and never packed; `Cargo.lock` must not be packed either (it changes the
artifact).
