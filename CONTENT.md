# Content inventory - enderio 0.2.14

Everything the package carries in `assets/` and `data/`, with where it came
from. The carried bytes are upstream's (Unlicense/CC0); the declarations are
this port's.

## Blocks (`data/enderio/horizon/block/`, 4)

| id | shape | source |
|---|---|---|
| `enderio:conduit` | conduit bundle, six boolean connection properties, 0.40625-0.59375 core | port declaration, upstream texture/aim models |
| `enderio:redstone_conduit` | same conduit shape, same block entity type | port declaration, upstream redstone texture |
| `enderio:energy_conduit` | same conduit shape, same block entity type | port declaration, upstream energy texture |
| `enderio:basic_capacitor_bank` | full block, own block entity type with a 500,000 FE buffer | port declaration, upstream bank texture |

## Items (`data/enderio/horizon/item/`, 3 + the block items)

`enderio:conduit_binder`, `enderio:conduit_binder_composite`,
`enderio:conduit_probe` (each a `minecraft:stick` template with carried
texture), plus the four block items. All in the `enderio` creative tab.

## Recipes (`data/enderio/recipe/`, 7)

`item_conduit`, `energy_conduit` (8 x conduit each, shaped), the
`energetic_item_conduit` and `vibrant_item_conduit` tier recipes, and the
binder chain (`conduit_binder_composite` shaped, then smelting and blasting
to `conduit_binder`).

## Loot tables (`data/enderio/loot_table/blocks/`, 4)

One self-drop table per block, so a broken conduit or bank drops itself.

## Tags (`data/c/tags/item/`)

`ingots/conductive_alloy`, `ingots/energetic_alloy`,
`ingots/pulsating_alloy`, `ingots/vibrant_alloy`, `gravels`, `sands` - the
common tags the recipes and the composite chain read.

## Assets (`assets/enderio/`, 34 files)

4 blockstates, 7 item definitions, 7 block models (core + arm per conduit kind,
the bank), 7 item models, 8 textures (the item, redstone and energy conduit
textures - the item one animated with its `.mcmeta` - the bank, the binder,
the composite and the probe), and `lang/en_us.json` (11 keys: 4 blocks,
3 items, 3 conduit tiers, the creative tab).
