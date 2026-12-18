# Content inventory - enderio 0.2.19

Everything the package carries in `assets/` and `data/`, with where it came
from. The carried bytes are upstream's (Unlicense/CC0); the declarations are
this port's.

## Blocks (`data/enderio/horizon/block/`, 6)

| id | shape | source |
|---|---|---|
| `enderio:conduit` | conduit bundle, six connection + six facade + `waterlogged` boolean properties, 0.40625-0.59375 core | port declaration, upstream texture/aim models |
| `enderio:redstone_conduit` | same conduit shape, same block entity type | port declaration, upstream redstone texture |
| `enderio:energy_conduit` | same conduit shape, same block entity type | port declaration, upstream energy texture |
| `enderio:fluid_conduit` | same conduit shape, same block entity type | port declaration, upstream fluid texture |
| `enderio:basic_capacitor_bank` | full block, own block entity type with a 500,000 FE buffer | port declaration, upstream bank texture |
| `enderio:fluid_tank` | full block, own block entity type with one 16,000 mB tank | port declaration, upstream tank texture (the upstream facing model is simplified to a cube) |

## Items (`data/enderio/horizon/item/`, 5 + the block items)

`enderio:conduit_binder`, `enderio:conduit_binder_composite`,
`enderio:conduit_probe`, `enderio:conduit_facade` and `enderio:yeta_wrench`
(each a `minecraft:stick` template with carried texture; the wrench is
`max_stack_size 1` as upstream's `stacksTo(1)`), plus the six block items. All
in the `enderio` creative tab.

## Recipes (`data/enderio/recipe/`, 10)

`item_conduit`, `energy_conduit`, `fluid_conduit` (8 x the conduit each,
shaped), the `energetic_item_conduit` and `vibrant_item_conduit` tier recipes,
`conduit_facade` (the binder ring, 1 x facade), `fluid_tank` (1 x tank), and
the binder chain (`conduit_binder_composite` shaped, then smelting and
blasting to `conduit_binder`).

## Loot tables (`data/enderio/loot_table/blocks/`, 6)

One self-drop table per block, so a broken conduit, tank or bank drops
itself. Each conduit table also has one `enderio:conduit_facade` pool per
face, conditioned on that face's `facade_<face>` block state, so a facaded
conduit returns its facade item.

## Tags (`data/c/tags/item/`)

`ingots/conductive_alloy`, `ingots/energetic_alloy`,
`ingots/pulsating_alloy`, `ingots/vibrant_alloy`, `ingots/iron`, `gravels`,
`sands`, `glass_blocks`, `glass_blocks/clear` - the common tags the recipes and
the composite chain read.

## Assets (`assets/enderio/`, 49 files)

6 blockstates (each conduit's arms plus its facade plates), 10 item
definitions, 21 block models (core + arm per conduit kind, the facade plate,
the bank, the tank), 10 item models, 11 textures (the item, redstone, energy
and fluid conduit textures - the item one animated with its `.mcmeta` - the
bank, the tank, the binder, the composite, the probe and the facade), and
`lang/en_us.json` (13 keys: 6 blocks, 4 items, 3 conduit tiers, the creative
tab).
