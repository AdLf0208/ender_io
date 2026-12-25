#!/usr/bin/env python3
"""Craft one carried enderio recipe in a real crafting table.

Called by `tools/e2e.sh` with an open game's control socket (the leg launches
`--offscreen`, because `click-slot` needs a renderer):

    craft_tier.py SOCK CTL X Y Z CASE

Cases (patterns/results from the jar's recipes, 26.3 shapes in
`data/enderio/recipe/`):

* `composite` - shaped GCG/SGS/GCG (gravel/clay/sand) -> conduit_binder_composite x8;
* `basic` - BBB/CIC/BBB (binder, conductive alloy, pulsating alloy) ->
  conduit x8 carrying `enderio:conduit=enderio:item`;
* `enhanced` - BBB/IAI/BBB (binder, energetic alloy, pulsating alloy) ->
  conduit x8 carrying `enderio:enhanced_item`; the result stack is parked in
  hotbar slot 0 for the placement leg;
* `vibrant` - BBB/IAI/BBB (binder, vibrant alloy, pulsating alloy) ->
  conduit x8 carrying `enderio:ender_item`;
* `fluid_conduit` - BBB/CGC/BBB (binder, conductive alloy, glass) ->
  enderio:fluid_conduit x8;
* `fluid_tank` - IBI/BGB/IBI (iron ingot, iron bars, glass) ->
  enderio:fluid_tank x1;
* `facade` - BBB/B B/BBB (binder ring) -> enderio:conduit_facade x1;
* `item_conduit_alloy` - BBB/CIC/BBB where the conductive and pulsating alloy
  were NOT given by this script but are already in the inventory (the alloy
  slice hands them over from the alloy smelter's own output), and only the six
  binders are given;
* `ball_<alloy>` - the grinding-ball pattern (ingot ring: one shaped recipe per
  alloy, 5 ingots -> 24 balls), one case per ball the port declares.

Each case gives the declared ingredients (hotbar slots in give order after
`clear @s`), places them the way the recipe declares, takes the result, and
asserts the output id/count and that the ingredients were consumed. A source
slot is found by the ingredient's item id in the open menu, so an ingredient
already in the inventory (from a machine, not a `give`) is placed the same
way. Menu slots (the harness's numbering): player inventory 0-36 (hotbar
0-8), crafting grid 100-108 row-major, result 200. Exits 1 with the observed
inventory on the first mismatch.
"""
import json
import subprocess
import sys

RESULT = 200
BINDER_ROW = [100, 101, 102, 106, 107, 108]

CONDUCTIVE = "enderio:conductive_alloy_ingot"
PULSATING = "enderio:pulsating_alloy_ingot"
ENERGETIC = "enderio:energetic_alloy_ingot"
VIBRANT = "enderio:vibrant_alloy_ingot"
DARK_STEEL = "enderio:dark_steel_ingot"
END_STEEL = "enderio:end_steel_ingot"
REDSTONE_ALLOY = "enderio:redstone_alloy_ingot"
SOULARIUM = "enderio:soularium_ingot"

# The grinding balls: five ingots in the jar's `" I " / "III" / " I "` pattern
# make 24 balls. One case per ball, named `ball_<alloy>`.
BALL_INGOTS = {
    "conductive_alloy": CONDUCTIVE,
    "end_steel": END_STEEL,
    "energetic_alloy": ENERGETIC,
    "pulsating_alloy": PULSATING,
    "redstone_alloy": REDSTONE_ALLOY,
    "soularium": SOULARIUM,
    "vibrant_alloy": VIBRANT,
    # Last: its 24 crafted balls stay in the inventory for the mill leg.
    "dark_steel": DARK_STEEL,
}

CASES = {
    # label: (gives, placements, want_item, want_count, inputs, park_on_hotbar)
    "composite": (
        [("minecraft:gravel", 5), ("minecraft:clay_ball", 2), ("minecraft:sand", 2)],
        [
            ("minecraft:gravel", "right", [100, 102, 104, 106, 108]),
            ("minecraft:clay_ball", "right", [101, 107]),
            ("minecraft:sand", "right", [103, 105]),
        ],
        "enderio:conduit_binder_composite",
        8,
        ["minecraft:gravel", "minecraft:clay_ball", "minecraft:sand"],
        False,
    ),
    "basic": (
        [("enderio:conduit_binder", 6), (CONDUCTIVE, 2), (PULSATING, 1)],
        [
            ("enderio:conduit_binder", "right", BINDER_ROW),
            (CONDUCTIVE, "right", [103, 105]),
            (PULSATING, "left", [104]),
        ],
        "enderio:conduit",
        8,
        ["enderio:conduit_binder", CONDUCTIVE, PULSATING],
        False,
    ),
    "enhanced": (
        [("enderio:conduit_binder", 6), (ENERGETIC, 2), (PULSATING, 1)],
        [
            ("enderio:conduit_binder", "right", BINDER_ROW),
            (ENERGETIC, "right", [103, 105]),
            (PULSATING, "left", [104]),
        ],
        "enderio:conduit",
        8,
        ["enderio:conduit_binder", ENERGETIC, PULSATING],
        True,
    ),
    "vibrant": (
        [("enderio:conduit_binder", 6), (VIBRANT, 2), (PULSATING, 1)],
        [
            ("enderio:conduit_binder", "right", BINDER_ROW),
            (VIBRANT, "right", [103, 105]),
            (PULSATING, "left", [104]),
        ],
        "enderio:conduit",
        8,
        ["enderio:conduit_binder", VIBRANT, PULSATING],
        False,
    ),
    "fluid_conduit": (
        [("enderio:conduit_binder", 6), (CONDUCTIVE, 2), ("minecraft:glass", 1)],
        [
            ("enderio:conduit_binder", "right", BINDER_ROW),
            (CONDUCTIVE, "right", [103, 105]),
            ("minecraft:glass", "left", [104]),
        ],
        "enderio:fluid_conduit",
        8,
        ["enderio:conduit_binder", CONDUCTIVE, "minecraft:glass"],
        False,
    ),
    "fluid_tank": (
        [("minecraft:iron_ingot", 4), ("minecraft:iron_bars", 4), ("minecraft:glass", 1)],
        [
            ("minecraft:iron_ingot", "right", [100, 102, 106, 108]),
            ("minecraft:iron_bars", "right", [101, 103, 105, 107]),
            ("minecraft:glass", "left", [104]),
        ],
        "enderio:fluid_tank",
        1,
        ["minecraft:iron_ingot", "minecraft:iron_bars", "minecraft:glass"],
        False,
    ),
    "facade": (
        [("enderio:conduit_binder", 8)],
        [
            ("enderio:conduit_binder", "right", [100, 101, 102, 106, 107, 108]),
            ("enderio:conduit_binder", "right", [103, 105]),
        ],
        "enderio:conduit_facade",
        1,
        ["enderio:conduit_binder"],
        False,
    ),
    "item_conduit_alloy": (
        [("enderio:conduit_binder", 6)],
        [
            ("enderio:conduit_binder", "right", BINDER_ROW),
            (CONDUCTIVE, "right", [103, 105]),
            (PULSATING, "left", [104]),
        ],
        "enderio:conduit",
        8,
        ["enderio:conduit_binder"],
        False,
    ),
    # The capacitor chain: the base capacitor is given (its own recipe needs
    # c:dusts/grains_of_infinity, which this port does not carry), and each
    # crafted tier is the next recipe's input.
    "double_layer_capacitor": (
        [
            ("enderio:basic_capacitor", 2),
            ("enderio:powdered_coal", 1),
            (ENERGETIC, 2),
        ],
        [
            (ENERGETIC, "right", [101, 107]),
            ("enderio:basic_capacitor", "right", [103, 105]),
            ("enderio:powdered_coal", "left", [104]),
        ],
        "enderio:double_layer_capacitor",
        1,
        ["enderio:basic_capacitor", "enderio:powdered_coal", ENERGETIC],
        False,
    ),
    "octadic_capacitor": (
        [
            ("enderio:double_layer_capacitor", 2),
            ("minecraft:glowstone", 1),
            (VIBRANT, 2),
        ],
        [
            (VIBRANT, "right", [101, 107]),
            ("enderio:double_layer_capacitor", "right", [103, 105]),
            ("minecraft:glowstone", "left", [104]),
        ],
        "enderio:octadic_capacitor",
        1,
        ["enderio:double_layer_capacitor", "minecraft:glowstone", VIBRANT],
        False,
    ),
}

# `ball_<alloy>`: five ingots in the jar's `" I " / "III" / " I "` pattern -> 24 balls.
CASES.update({
    f"ball_{name}": (
        [(ingot, 5)],
        [(ingot, "right", [101, 103, 104, 105, 107])],
        f"enderio:{name}_grinding_ball",
        24,
        [ingot],
        False,
    )
    for name, ingot in BALL_INGOTS.items()
})


def main():
    if len(sys.argv) != 7:
        raise SystemExit("usage: craft_tier.py SOCK CTL X Y Z CASE")
    sock, ctl = sys.argv[1], sys.argv[2]
    x, y, z = int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
    case = sys.argv[6]
    if case not in CASES:
        raise SystemExit(f"unknown case {case!r}: {sorted(CASES)}")
    gives, placements, want_item, want_count, inputs, park = CASES[case]

    def run(*args):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True, capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def counts():
        return run("inventory").get("counts", {})

    def slot_of(item):
        """The open menu's first player-inventory slot holding `item`."""
        for entry in run("menu").get("slots", []):
            slot = entry.get("slot", -1)
            stack = entry.get("stack") or {}
            if 0 <= slot < 100 and stack.get("item") == item:
                return slot
        raise SystemExit(f"{case}: no {item} in the inventory: {run('menu').get('slots')}")

    # Fresh table per case: its block entity holds the grid.
    run("close")
    wait(3)
    run("setblock", str(x), str(y), str(z), "minecraft:air")
    run("setblock", str(x), str(y), str(z), "minecraft:crafting_table")
    wait(2)
    run("command", f"execute in minecraft:the_end run tp @s {x - 0.5} {y} {z + 0.5}")
    wait(3)
    if case != "item_conduit_alloy":
        run("command", "clear @s")
    for item, count in gives:
        run("give", item, str(count))
    wait(3)
    # `interact` can miss the table's face on one aim (the same flake e2e.sh's
    # open_screen retries). Re-aim and retry before calling it a product failure.
    opened = False
    for attempt in range(1, 6):
        run("look-at", "block", str(x), str(y), str(z))
        wait(2)
        reply = run("interact", str(x), str(y), str(z))
        if reply.get("screen") in ("crafting_table", "inventory", "unknown"):
            opened = True
            break
        print(f"  {case}: crafting table interact attempt {attempt} missed: {reply}")
        wait(6)
    if not opened:
        raise SystemExit(f"the crafting table did not open after 5 attempts: {reply}")
    wait(5)

    def place(item, mode, targets):
        source = slot_of(item)
        run("click-slot", str(source))
        wait(1)
        for target in targets:
            if mode == "right":
                run("click-slot", str(target), "right")
            else:
                run("click-slot", str(target))
            wait(1)
        run("click-slot", str(source))
        wait(2)

    for item, mode, targets in placements:
        place(item, mode, targets)

    if park:
        # Left-click the result onto the cursor, then park it in hotbar slot 0
        # (the placement leg selects it from the hotbar).
        run("click-slot", str(RESULT))
        wait(2)
        run("click-slot", "0")
        wait(2)
    else:
        run("click-slot", str(RESULT) + " shift")
        wait(2)
    run("close")
    wait(3)
    tally = counts()
    left = {item: tally.get(item, 0) for item in inputs}
    got = tally.get(want_item, 0)
    print(f"{case}: inventory -> {json.dumps({want_item: got, **left})}")
    if any(left.values()):
        print(f"FAIL: {case}: ingredients were not consumed: {left}", file=sys.stderr)
        raise SystemExit(1)
    if got < want_count:
        print(f"FAIL: {case}: {want_item}={got} in the inventory, want {want_count}", file=sys.stderr)
        raise SystemExit(1)
    print(f"PASS: {case} crafted {want_item} x{got}, ingredients consumed")


if __name__ == "__main__":
    main()
