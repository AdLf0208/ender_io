# Content inventory - enderio 0.2.41

Everything the package carries in `assets/` and `data/`, with where it came
from. The carried bytes are upstream's (Unlicense/CC0); the declarations are
this port's.

## Blocks (`data/enderio/horizon/block/`, 10)

| id | shape | source |
|---|---|---|
| `enderio:conduit` | conduit bundle, six connection + six facade + `waterlogged` boolean properties, 0.40625-0.59375 core | port declaration, upstream texture/aim models |
| `enderio:redstone_conduit` | same conduit shape, same block entity type | port declaration, upstream redstone texture |
| `enderio:energy_conduit` | same conduit shape, same block entity type | port declaration, upstream energy texture |
| `enderio:fluid_conduit` | same conduit shape, same block entity type | port declaration, upstream fluid texture |
| `enderio:basic_capacitor_bank` | full block, own block entity type with a 500,000 FE buffer | port declaration, upstream bank texture |
| `enderio:fluid_tank` | full block, own block entity type with one 16,000 mB tank | port declaration, upstream tank texture (the upstream facing model is simplified to a cube) |
| `enderio:alloy_smelter` | full block, `facing` enum, own block entity type: a 5-slot container (3 inputs, output, capacitor), a 64,000 FE input-only buffer, the saved mode + redstone control its widgets set (0.2.31/0.2.32), its per-face IO config, drawn and cycled by the IO overlay and obeyed by its item/energy handlers (0.2.38), and its activity indicator drawn from the reported machine states (0.2.39) | port declaration, upstream machine textures |
| `enderio:sag_mill` | full block, `facing` enum + `powered` boolean (upstream `ProgressMachineBlock`), own block entity type: a 7-slot container (input, four outputs, grinding ball, capacitor), a 64,000 FE input-only buffer and the saved redstone control its picker sets (0.2.34), its ball wear drawn by the durability widget (0.2.35), its activity indicator drawn from the reported machine states (0.2.36), its per-face IO config drawn and cycled by the IO overlay and obeyed by its item/energy handlers (0.2.37) | port declaration, upstream machine textures (the active front carried since 0.2.33) |
| `enderio:stirling_generator` | full block, `facing` enum + `powered` boolean (upstream `ProgressMachineBlock`), own block entity type: a 2-slot container (fuel, capacitor), a 64,000 FE output-only buffer, the saved redstone control its picker sets (0.2.30) and its per-face IO config, drawn and cycled by the IO overlay and obeyed by its item/energy handlers (0.2.38), and its activity indicator drawn from the reported machine states (0.2.40) | port declaration, upstream machine textures (the active front carried since 0.2.29) |
| `enderio:soul_binder` | full block, `facing` enum, own block entity type: a 5-slot container (soul storage, ingredient, two outputs, capacitor), a 128,000 FE input-only buffer, the `enderio:soul_binding` recipe family over the carried data (0.2.41) | port declaration, upstream machine front texture |

## Items (`data/enderio/horizon/item/`, 26)

`enderio:conduit_binder`, `enderio:conduit_binder_composite`,
`enderio:conduit_probe`, `enderio:conduit_facade` and `enderio:yeta_wrench`
(each a `minecraft:stick` template with carried texture; the wrench is
`max_stack_size 1` as upstream's `stacksTo(1)`), the eight alloy ingots
(`conductive_alloy`, `pulsating_alloy`, `energetic_alloy`, `vibrant_alloy`,
`redstone_alloy`, `dark_steel`, `soularium`, `end_steel` - each a
`minecraft:iron_ingot` template with the upstream texture), the eight
grinding balls (`conductive_alloy`, `dark_steel`, `end_steel`,
`energetic_alloy`, `pulsating_alloy`, `redstone_alloy`, `soularium`,
`vibrant_alloy` - the same template with the upstream texture),
`enderio:powdered_coal` (a `minecraft:gunpowder` template, upstream
texture), the three capacitors (`basic_capacitor` 1, `double_layer_capacitor`
2, `octadic_capacitor` 3 - a `minecraft:stick` template with the upstream
texture), `enderio:soul_vial` (a `minecraft:stick` template with the upstream
texture and `max_stack_size` 1: one stored soul per vial, in its
`enderio:soul` component), plus the ten block items. All in the `enderio`
creative tab.

## Recipes (`data/enderio/recipe/`, 32)

Conduits and machines: `item_conduit`, `energy_conduit`, `fluid_conduit`
(8 x the conduit each, shaped), the `energetic_item_conduit` and
`vibrant_item_conduit` tier recipes, `conduit_facade` (the binder ring, 1 x
facade), `fluid_tank` (1 x tank), the binder chain
(`conduit_binder_composite` shaped, then smelting and blasting to
`conduit_binder`), and the eight grinding-ball recipes (`" I " / "III" / " I "`
of one alloy's ingots -> 24 balls, carried verbatim from the jar).

Machine recipes: `alloy_smelting/red_dye` (beetroot 1 + clay 3 + egg 6 ->
12 red dye, 1,600 FE) and the alloy-smelting files for the ingots (copied
verbatim from the jar): `conductive_alloy_ingot` (3,200 FE),
`pulsating_alloy_ingot` (4,800), `redstone_alloy_ingot` (3,200),
`energetic_alloy_ingot` (4,800), `vibrant_alloy_ingot` (5,600),
`soularium_ingot` (5,600, a `neoforge:compound` soul-sand/soul-soil input) and
`dark_steel_ingot` (3,200, iron + c:dusts/coal + c:obsidians); and
`sag_milling/{coal,stone,sugar_canes}` (2,400 FE each, verbatim from the jar -
sugar cane's plant-matter output is absent in this port and skipped);
`soulbinding/infested_cobblestone` (silverfish soul + cobblestone ->
infested cobblestone, 10,000 FE, verbatim from upstream's generated resources
at `v8.2.12-beta` - the installed jar ships no soul-binding data - the one
member of the 22-file soul-binding family this slice carries and proves).

## Loot tables (`data/enderio/loot_table/blocks/`, 10)

One self-drop table per block, so a broken conduit, tank, bank, smelter,
mill or generator drops itself. Each conduit table also has one `enderio:conduit_facade`
pool per face, conditioned on that face's `facade_<face>` block state, so a
facaded conduit returns its facade item.

## Menus (`data/enderio/horizon/menu/`, 4)

| id | slots | data slots | source |
|---|---|---|---|
| `enderio:alloy_smelter` | 5 container slots (3 inputs, output, capacitor) + the player's 36 | 8 (progress FE, recipe total FE, energy bar per-mille, mode id, redstone id, IO config x2, overlay flag) | port declaration (upstream `AlloySmelterMenu`), the output a take-only result |
| `enderio:sag_mill` | 7 container slots (input, four outputs, grinding ball, capacitor) + the player's 36 | 7 (progress FE, recipe total FE, energy bar per-mille, redstone control id, ball wear per-mille, ball kind, machine states mask) | port declaration (upstream `SagMillMenu`), the four outputs take-only results |
| `enderio:stirling_generator` | 2 container slots (fuel, capacitor) + the player's 36 | 8 (burn ticks left, fuel duration, energy bar per-mille, redstone id, IO config x2, overlay flag, machine states mask) | port declaration (upstream `StirlingGeneratorMenu`) |
| `enderio:soul_binder` | 5 container slots (soul storage, ingredient, two outputs, capacitor) + the player's 36 | 4 (progress FE, recipe total FE, energy bar per-mille, machine states mask) | port declaration (upstream `SoulBinderMenu`), the two outputs take-only results |

## Tags (`data/c/tags/item/`, 22)

`ingots/{conductive_alloy,energetic_alloy,pulsating_alloy,vibrant_alloy,
redstone_alloy,dark_steel,soularium,end_steel}` (each naming the port's own
ingot - the four older files used vanilla stand-ins until 0.2.21),
`ingots/{iron,copper,gold}`, `dusts/{coal,redstone,glowstone}`, `ender_pearls`,
`gravels`, `sands`, `stones`, `obsidians`, `glass_blocks`, `glass_blocks/clear`,
`tools/wrench` - the common tags the recipes, the alloy smelter, the grinding
balls and the composite chain read.

## Assets (`assets/enderio/`, 144 files)

10 blockstates (each conduit's arms plus its facade plates, the smelter's,
mill's, generator's and binder's facings - the machines all eight `facing x powered`
variants except the binder's four `facing` ones; the mill's since 0.2.33), 36 item definitions, 17 block models (core + arm per
conduit kind, the facade plate, the bank, the tank, the smelter, the mill and its active
front, the generator and its active front, the binder), 36 item models, 44 texture files
(42 PNGs + 2 `.mcmeta`: the item conduit and the Stirling active front animated; the
mill's active front is a still texture - the
redstone, energy and fluid conduit textures, the bank, the tank, the smelter,
mill and binder fronts and their machine sides, the binder, the composite, the
probe, the facade, the eight alloy ingots, the eight grinding balls, the
three capacitors and the soul vial), and `lang/en_us.json` (37 keys: 10 blocks, 23 items, 3
conduit tiers, the creative tab).
