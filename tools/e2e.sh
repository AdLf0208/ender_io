#!/usr/bin/env bash
# In-game check for Ender IO slice 1: the item conduit.
#
# The End arena (stone floor at y=99, everything at y=100): an empty level keeps
# ambient item entities out of the container counts.
#
#  A  chest (0) - conduit (1) - chest (2): the extract side must be set to
#     `always_active` and the insert side to insert — 5 stone leave the source
#     chest and arrive in the target chest, and the conduit's state shows
#     east/west connected;
#  B  chest (8) .. chest (10) with no conduit between them: nothing moves
#     (control: the conduit is what moves items);
#  C  chest (16) - conduit (17) - chest (18) with the default configuration
#     (insert off and, as upstream's ItemConduitConnectionConfig.DEFAULT, the
#     redstone control `never_active`): nothing moves although the conduit is
#     connected (control: insertion and extraction are configured, not
#     automatic);
#  D  chest (24) - conduit (25) - chest (26, full of dirt), extract
#     `always_active`, insert enabled: nothing moves because the target has no
#     room (control: a refused item stays in its slot);
#  G  chest (40) - conduit (41) - chest (42) with the extract side on
#     `active_with_signal`: nothing moves unpowered, the items move once a
#     redstone block sits above the conduit, and the refilled source stops
#     moving again when the block is taken away;
#  H  chest (48) - conduit (49) - chest (50) with `active_without_signal`: the
#     mirror image (moves unpowered, stops powered);
#  E  chest (32) - conduit (33) - chest (34): the basic item conduit moves
#     exactly its jar-data rate — the first observed jump in the target is
#     exactly 32 items, one 20-tick cycle's budget (`item.json` transfer_rate);
#  I  chest (56) - conduit (57) - chest (58) set to the ender tier
#     (`/enderio tier`): the first jump is exactly 64, that tier's own rate
#     (`ender_item.json` 64 per 10 ticks), and a bad tier name is refused;
#  J0 chest (60) - conduit (61) - chest (62), no filter: the first stack
#     (stone, placed first) moves unfiltered in one cycle, the dirt in the
#     next (control: the filter, not the slot order, holds dirt back in J);
#  J  chest (64) - conduit (65) - chest (66), extract allow-filter stone,
#     dirt placed FIRST: the first cycle lands exactly 32 stone / 0 dirt and
#     later cycles move no dirt; bad side/mode/item refused before any write;
#  K  the mirror rig (68/69/70), extract allow-filter dirt: 32 dirt / 0 stone;
#  L  chest (72) - conduit (73) - chest (74), insert deny-filter dirt: the
#     stone moves and the dirt stays; a mode switch without clear is refused;
#  M  chest (76) - conduit (77) - chest (78), extract channel red vs insert
#     channel green (the default): 0 stone moves in 3 cycles (parsed counts
#     unchanged); bad side/direction/color refused pre-write; setting the
#     insert channel red delivers the same source's 5 stone;
#  N  chest (82) - conduit (83) - chest (84), green/green control (both
#     defaults): the 5 stone moves.
#  O  source chest (39,3) - conduits (40..42,3) - insert chests north
#     (42,2) and south (42,4): the south insert side's priority 10 (set
#     through 20000, clamped 9999 first) takes the first cycle's exact 32
#     ahead of the face-order-first north destination (upstream orders
#     insert paths by the destination's priority — its gametest
#     itemConduitManualPriority);
#  P  the same rig at z=6 with both priorities 0 (control): face order
#     stands, the north destination takes the first cycle's 32.
#  Q  one chest (86) - conduit (87) at z=0, west side extracts and inserts
#     on the same chest with self-feed OFF (the default): the only insert
#     path is the extract side itself, so the chest's slots stay frozen
#     [64, 0] over two cycles;
#  R  the same rig at z=2 with west self-feed ON: upstream inserts the
#     simulated extract before removing it, so the returned 32 cannot
#     merge back into the still-full slot 0 and lands in slot 1 —
#     slots exactly [32, 32], total unchanged; switching self-feed off
#     freezes [32, 32] again;
#  S  conduit (85) - chest (86) at z=4 on its EAST face with east
#     self-feed on: the same [32, 32] shape on a different face (the
#     flag is per-side storage, not a conduit/global toggle).
#
#  T  chest (86,6) - conduit (87,6) - chest (88,6): the conduit screen
#     (right-click, 0.2.10) shows east insert OFF (gray) and west extract
#     ON (lime); a real `ctl click-slot` on the east-insert slot flips it
#     on, `/enderio info` reads insert east, and the 5 stone moves — the
#     screen writes the same BE config the commands write;
#  U  conduit (87,4) - chest (88,4) on its east face: the screen's east
#     self-feed slot flips on, and the chest shuffles to [32, 32] as in S.
#  V  tier items (0.2.11): the binder composite is crafted (shaped), smelted
#     and blasted to binder; the basic, energetic and vibrant conduit
#     recipes each craft x8 with ingredients consumed. The crafted
#     energetic stack (its `enderio:conduit` component = enhanced_item)
#     is placed at (87,-2) between two chests: `/enderio info` reads
#     exactly `tier enderio:enhanced_item 64 per 20 ticks` and the first
#     cycle jumps exactly 64 (leg E's basic conduit jumped 32).
#
#  W  the conduit probe (0.2.12): right-clicking a configured conduit with it
#     prints the same eight lines `/enderio info` prints (and does not open the
#     screen); a fresh conduit reads its defaults back the same way; a stone
#     block gets no readback at all.
#  AA facades (0.2.16): chest (19,-6) - conduit (20,-6) - chest (21,-6) moves
#     its 5 stone first; a fresh conduit shows facade_<face>=false on every
#     face; right-clicking the EAST face with a carried Conduit Facade held
#     consumes exactly one item and shows facade_east=true (only there); the
#     conduit still moves a second 5 stone under the cover; a survival break
#     returns both the conduit and the facade item, and a bare conduit's
#     break returns no facade (control).
#  AB the Yeta Wrench (0.2.17): chest (30,-6) - conduit (31,-6) - chest
#     (32,-6) moves its 5 stone; wrenching the conduit's east face (clicked
#     from on top of the east chest) cuts it - the state reads east=false,
#     `/enderio info` reads `; disabled east`, the screen does not open, and a
#     second 5 stone does not move; the second wrench click reconnects it and
#     the stone moves. A facaded conduit broken while holding the wrench
#     returns the conduit and not the facade, while the same shape broken
#     holding the facade item returns it (control).
#  AC waterlogging (0.2.18): a conduit placed on dry floor reads
#     waterlogged=false and its break leaves air (control); a conduit placed
#     into a water-filled basin at (72,100,-8) reads waterlogged=true and its
#     break leaves the water back (the differential - the state's fluid is the
#     water the pin derives from the property).
#  X  the redstone conduit (0.2.13): a redstone block - redstone conduit -
#     redstone lamp rig stays unlit with air between source and lamp, with the
#     fresh conduit's insert toggle off, and with insert on while the insert
#     channel (green) differs from the extract default (red); the lamp lights
#     once the insert channel is red, a redstone wire beside an output side
#     reads power=15, and removing the source drains both. `/enderio info`
#     reads the redstone conduit's own red extract default.
#
#  Y  the energy conduit (0.2.14): capacitor bank (10) - energy conduit (11) -
#     capacitor bank (12) at z=-8. `/enderio energy <pos> set <n>` writes the
#     bank's saved buffer, a plain read reports stored/capacity FE, and
#     `push <side> <n>` calls the ENERGY capability on that side as a
#     neighbour machine does. With west extracting and east inserting only,
#     8000 FE leave the source bank and arrive in the consumer;
#     with the conduit removed (air) nothing moves; a push into the west side
#     reaches the consumer through the conduit's proxy, and the same push is
#     refused once west stops extracting.
#
#  Z  the fluid conduit (0.2.15): fluid tank (10) - fluid conduit (11) -
#     fluid tank (12) at z=-10. `/enderio fluid <pos> set <n>` fills the tank
#     through the pin's FLUIDS capability, `clear` drains it, and a plain read
#     reports tank 0. With west extracting and east inserting only, the first
#     observed cycle moves exactly the conduit's 1000 mB budget (200 mB/tick
#     x the type's 5-tick rate) from a 2000 mB source, and the rest follows;
#     with the conduit removed nothing moves. Both new recipes are crafted in
#     leg V.
#  AD the bundle (0.2.19): chest (44,-2) - bundle (45,-2) - chest (46,-2) on x
#     and tank (45,-3) - bundle - tank (45,-1) on z. The bundle starts as the
#     item conduit and a fluid conduit is added to it with a right-click of the
#     fluid conduit item (one item consumed in survival, upstream's addConduit).
#     Both entries then move in the same run - 5 stone west -> east and 2000 mB
#     north -> south - and the drawn state is their union (all four faces). The
#     per-kind `/enderio config <pos> <kind> ...` addresses one entry. The
#     sneak-wrench removes the newest conduit (the fluid one; a deviation - the
#     pin has one block shape, upstream picks the hit conduit), after which the
#     item conduit still moves while the fluid one does not.
#  AF the alloy ingots (0.2.21): one smelter per carried alloy_smelting recipe
#     (pulsating, redstone alloy, energetic, vibrant, soularium at x 60..68 z=4)
#     is fed through `ctl container` and powered through the ENERGY capability;
#     each asserts its exact output id/count, every input consumed and exactly
#     its recipe's FE spent. The chain rig (smelter 74 - conduit 75 - chest 76 at
#     z=4) then proves the conduit recipe's ingredients: the smelter makes 2
#     conductive alloy, the item conduit carries them into the chest, the chest
#     menu puts them in the hotbar, and the item_conduit recipe crafts x8 with
#     them (plus a given pulsating ingot and six binders).
#  AG the alloy smelter's menu and screen (0.2.22): the smelter at (80,8) opened
#     by a right click shows its five machine slots (menu slots 300..304: the
#     three inputs, the output and the capacitor) and the player's 36; an iron and a copper
#     ingot are clicked in from the inventory into inputs 0/1, 64,000 FE is
#     pushed, the output slot reads 2 conductive alloy after exactly 3,200 FE,
#     the mid-craft frame shows the data-slot arrow, and a click moves the
#     output into the player's inventory.
#  AH the SAG mill (0.2.23): the mill at (40,8) is fed a coal through `ctl
#     container` and 64,000 FE through the ENERGY capability; it grinds to its
#     guaranteed powdered coal, consuming the coal and leaving exactly 61,600
#     FE (the carried sag_milling/coal recipe costs 2,400). Its `powered`
#     state (0.2.33) reads false idle, true mid-grind (the active front is
#     framed then) and false again once the craft completes, and a no-energy
#     mill stays unpowered. A stone then makes
#     exactly one cobblestone (sag_milling/stone: no chance outputs) and leaves
#     59,200. The ground powdered coal is carried by the item conduit at (41,8)
#     into the alloy smelter at (42,8) holding iron + obsidian, which smelts the
#     dark steel recipe to 2 ingots for exactly 3,200 FE with both inputs
#     consumed (the c:dusts/coal tag names the port's powdered coal). The mill
#     at (44,8) with the same coal and no energy keeps it (control).
#  AI the SAG mill's menu and screen (0.2.24): the mill at (56,8) opened by a
#     right click shows its seven machine slots (menu slots 300..306: the input,
#     the four outputs, the grinding ball and the capacitor) and the player's 36; a coal is clicked in from the
#     inventory into the input, 64,000 FE is pushed, the output slot reads the
#     ground powdered coal after exactly 2,400 FE, the mid-craft frame shows
#     the data-slot progress bar, and a click moves the output into the
#     player's inventory.
#  AJ the grinding ball (0.2.25): the eight carried ball recipes are crafted in
#     a crafting table (24 balls each, ingredients consumed); a dark steel ball
#     is clicked into the SAG mill's sixth machine slot (menu slot 305). Upstream
#     claims a ball at a craft's END, so the first coal grind spends the plain
#     2,400 FE (64,000 -> 61,600) and loads it, and the second spends exactly
#     2,400 x 0.7 = 1,680 (-> 59,920) and wears it by 1,680 of its 125,000
#     durability (/enderio info reads the exact wear). A second mill with no
#     ball spends the plain 2,400. Six sugar canes prove the ball's 2.0 chance
#     multiplier: sugar's two 0.5-chance outputs read 0.5 x 2.0 = 1.0, so every
#     craft yields at least the 4 guaranteed sugar, for exactly 1,680 FE each.
#  AK the Stirling generator (0.2.26): the generator at (72,8) burns a coal
#     (1,600 furnace ticks x 0.375 burn speed x 0.8 efficiency = 480 ticks) at
#     40 FE/t into the capacitor bank beside it, so the bank's `/enderio energy`
#     line ends at exactly 19,200 FE and stops there; a second generator with no
#     fuel leaves its bank at 0 (control).
#  AL the Stirling generator's menu and screen (0.2.27): the generator at
#     (80,8) opened by a right click shows its two machine slots (menu slot 300
#     fuel, 301 capacitor)
#     and the player's 36; a coal is clicked in from the inventory, the burn
#     data slots (/enderio info) advance from a coal's 480 over 200 ticks,
#     the mid-burn frame shows the bottom-up widget, a second coal stays in
#     the fuel slot while the first burns, and the bank beside it fills in
#     multiples of 40.
#  AM the capacitor family (0.2.28): an octadic capacitor clicked into the
#     Stirling generator's menu slot 301 scales it to 576,000 FE capacity,
#     120 FE/t and 140 % (/enderio info), so one coal burns 840 ticks and makes
#     100,800 FE into the bank beside it (the un-capacitored AK control: 19,200);
#     with the bank removed a second coal fills the generator's buffer and the
#     energy bar renders in the frame. The double-layer and octadic capacitor
#     recipes are crafted in V.
#  AN the Stirling generator's `powered` state (0.2.29): the generator at
#     (4,-4) reads powered=false idle, powered=true right after a coal ignites
#     (with the active front framed from in front of its north face) and
#     powered=false again after the 480-tick burn. AN runs first among the
#     modded legs, so its SELFTEST inversion is the one the inverted run
#     reaches first.
#  AO the Stirling generator's redstone picker (0.2.30): the generator at
#     (84,8) opens its menu, one right click on the picker widget sets
#     never_active, a coal in the fuel slot neither ignites nor makes FE over
#     100 ticks (state powered=false, bank unchanged, coal still there), one
#     left click sets always_active, and the coal then ignites (powered=true)
#     and fills the bank. The picker's frame is shot on the open screen.
#  AP the alloy smelter's mode widget (0.2.31): the smelter at (88,8) clicked
#     to ALLOYS on the widget at (154, 61); a raw iron in input 0 and 64,000
#     FE pushed then stay (no output, no FE spent, the input kept) over 100
#     ticks. One more click sets FURNACE: the same input smelts to exactly 1
#     iron ingot for the vanilla recipe's 1,500 FE (62,500 left) and the
#     output slot reads it; the widget's frame is shot on the open screen.
#  AQ the alloy smelter's redstone picker (0.2.32): the smelter at (86,8)
#     clicked on the picker at (154, 43) to never_active; the red dye alloy
#     recipe's inputs (beetroot 1, clay 3, egg 6) and 64,000 FE pushed then
#     stay (no output, inputs kept, FE unchanged) over 100 ticks. One left
#     click sets always_active: the same inputs make 12 red dye and spend
#     exactly the recipe's 1,600 FE. `/enderio info` reads the mode after
#     each click; the picker's frame is shot on the open screen.
#  AR the SAG mill's redstone picker (0.2.34): the mill at (52,8) clicked on
#     the picker at (154, 61) to never_active; a coal and 64,000 FE pushed then
#     stay (no output, coal kept, FE unchanged, powered=false at every sample)
#     over 100 ticks. One left click sets always_active: the coal grinds with
#     powered=true mid-craft and spends exactly the recipe's 2,400 FE.
#     `/enderio info` reads the mode after each click.
#  AS the SAG mill's activity indicator (0.2.36): the mill at (76,8) with
#     64,000 FE pushed and its screen open takes a coal: while it grinds the
#     16 x 16 indicator box at (153, 89) carries the ACTIVE fill; 100 ticks
#     after the craft, the coal consumed, it carries the IDLE fill and none
#     of the ACTIVE one (both frames read open, pixel-scanned).
#  AT the SAG mill's IO config overlay (0.2.37): the mill at (64,8) opened, the
#     IO button at (154, 43) opens the overlay (the 162-wide cell strip,
#     pixel-scanned open), and the north face's cell cycles none -> push ->
#     pull; /enderio info reads each mode back. A hopper north of the mill
#     pushes a coal in through the pull face and is refused under push (the
#     mill keeps its one coal, the hopper keeps its), and the energy push on
#     the same face accepts 1000 FE under pull and 0 under push.
#  AW the alloy smelter's activity indicator (0.2.39): the smelter at (50,8)
#     with 64,000 FE pushed and its screen open takes the red-dye alloy
#     recipe's inputs (beetroot 1, clay 3, egg 6): while it crafts the 16 x 16
#     indicator box at (153, 89) carries the ACTIVE fill; 100 ticks after the
#     craft, the inputs consumed, it carries the IDLE fill and none of the
#     ACTIVE one (both frames read open, pixel-scanned).
#  AX the Stirling generator's activity indicator (0.2.40): the generator at
#     (54,8) with its screen open takes a coal: while it burns the 16 x 16
#     indicator box at (154, 64) carries the ACTIVE fill; after the coal's 480
#     burn ticks, the fuel consumed, it carries the IDLE fill and none of the
#     ACTIVE one (both frames read open, pixel-scanned).
#  AY the Stirling generator's FULL_POWER state: the fresh generator at (58,8)
#     takes a basic capacitor (menu slot 301: capacity 64,000, efficiency
#     100 %) and a coal stack; its buffer fills to exactly 64,000 FE while a
#     coal still burns and the 16 x 16 indicator box at (154, 64) carries the
#     ERROR fill (255, 85, 85) and none of the ACTIVE green. The capacitor is
#     then clicked back out: the same full buffer draws no ERROR fill
#     (upstream gates FULL_POWER on `isCapacitorInstalled()`).
#  AZ the soul binder: a silverfish is captured into a soul vial by a real
#     `interact-entity` right click (the mob disappears), the vial and a
#     cobblestone are clicked into the binder's soul and ingredient slots at
#     (20,8), and 64,000 FE pushed through its ENERGY capability binds the
#     carried infested_cobblestone recipe for exactly 10,000 FE: the bound item
#     appears in output 0, an empty vial in output 1, and both inputs are
#     consumed. The binder at (22,8) with a second captured soul and no energy
#     keeps both inputs over 100 ticks.
#
# SELFTEST=1 inverts AN's powered assertion (AN runs first among the modded
# legs) so the scenario must FAIL; that proves the checks can fail. When AN
# passes, AI's SAG-menu inversion follows (AI precedes AJ in the file; AJ's
# ball-bar inversion when AI passes, AL's burn inversion after that, AM's
# capacitor after that, AO's picker after that, AP's furnace read after that,
# AQ's red dye read after that, AR's SAG grind after that, AS's activity
# indicator after that, AT's IO face gate after that, AW's smelter activity
# after that, AX's generator activity after that, AY's FULL_POWER read after
# that, AZ's soul-binder energy spend after that).
# (The run is --offscreen, not
# --headless: `ctl click-slot`/`click-at` and the Y/Z/AD/AE/AF/AG/AH/AI/AJ/AM/AO/AS
# screenshots need a renderer.)
#
# FORMAT (2026-11-18): the port is one flat SDK package, so the code and the
# content travel together — there is no `--dev-mod` folder, no embedded content
# and no second archive to compare. `GAME` must be a game the **launcher** built
# from this package (`horizon-launcher native-build ports/enderio --instance <i>
# --trust-native-code`, the mod installed in that instance); an SDK `.hmod` with
# native code cannot load on an unmodded game. `CONTROL_GAME=` (optional) is a
# launcher-built game **without** this package: the same ids must be unknown
# there, so the run cannot pass vacuously. The 0.1.0 `.hnmod` runs in
# `ports/_shared/evidence/enderio/` are historical evidence for the same rules.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the native `run_mod_command` hook.
set -euo pipefail
export LC_ALL=C

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-${E2E_TMP:-/tmp/opencode}/enderio-e2e.sock}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
WORLD=EnderIOE2E

[ -n "$GAME" ] || {
    echo "missing GAME: a launcher-built horizon-client carrying this package" >&2
    exit 1
}

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}/enderio-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"
SHOTDIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOTDIR"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

# open_screen X Y Z: right-click a conduit until its screen opens, bounded.
# The conduit's outline is a 3 px core, so the aim can miss on one attempt
# (the pre-existing screen flake); every miss is quoted with the interact
# reply and the screen read so a real failure is diagnosable.
open_screen() {
    local attempt reply screen_now
    for attempt in 1 2 3 4; do
        reply=$(ctl interact "$1" "$2" "$3" 2>&1) || true
        ctl wait 10
        screen_now=$(ctl screen 2>/dev/null) || screen_now=""
        case "$screen_now" in
            *"Ender IO Conduit"*) return 0 ;;
        esac
        echo "  screen open attempt $attempt missed: interact=${reply:-no reply} screen=${screen_now:-none}"
        ctl wait 10
    done
    return 1
}

# The full state of a block in the End (`enderio:conduit[east=true,...]`).
state() { ctl block "$1" "$2" "$3" | jq -r '.state // .block // "unknown"'; }
# open_machine X Y Z [TITLE_ERE]: right-click a machine until its menu opens,
# bounded. The default title is the SAG mill's; the alloy smelter passes its
# own so the same bounded loop serves both.
open_machine() {
    local attempt reply screen_now want="${4:-SAG Mill|sag_mill}"
    for attempt in 1 2 3 4; do
        reply=$(ctl interact "$1" "$2" "$3" 2>&1) || true
        ctl wait 10
        screen_now=$(ctl screen 2>/dev/null) || screen_now=""
        if printf '%s' "$screen_now" | grep -qE "$want"; then return 0; fi
        echo "  menu open attempt $attempt missed: interact=${reply:-no reply} screen=${screen_now:-none}"
        ctl wait 10
    done
    return 1
}
# count X Y Z ITEM: how many of ITEM the container at X,Y,Z holds.
count() {
    ctl container "$1" "$2" "$3" \
        | jq -r --arg i "$4" '[.slots[] | select(.item == $i) | .count] | add // 0'
}
# bar_rows PNG GUI_W GUI_H X Y W H: the rows of the GUI-space rectangle
# X Y W H that carry the SAG mill's ball-bar fill colour (0xFFFFA540, +- 10 per
# channel), and the first such row. The frame is read with PIL (the e2e image
# carries it); the GUI scale is the PNG width over the GUI width. Prints
# "rows=<n> top=<i> scale=<s>" (top -1 when empty).
bar_rows() {
    python3 - "$@" <<'PY'
import sys
from PIL import Image
path = sys.argv[1]
gw, gh, x, y, w, h = map(int, sys.argv[2:8])
image = Image.open(path).convert("RGB")
scale = round(image.width / gw)
want = (255, 165, 64)
rows = []
for row in range(h):
    hit = False
    for col in range(w):
        for dy in range(scale):
            for dx in range(scale):
                px = image.getpixel(((x + col) * scale + dx, (y + row) * scale + dy))
                if all(abs(a - b) <= 10 for a, b in zip(px, want)):
                    hit = True
                    break
            if hit:
                break
        if hit:
            break
    if hit:
        rows.append(row)
print(f"rows={len(rows)} top={rows[0] if rows else -1} scale={scale}")
PY
}
# box_pixels PNG GUI_W GUI_H X Y W H R G B: how many of the GUI-space
# rectangle X Y W H's pixels match RGB (within 10 per channel), the PNG scaled
# by its width over the GUI width. The frame is read with PIL (the e2e image
# carries it).
box_pixels() {
    python3 - "$@" <<'PY'
import sys
from PIL import Image
path = sys.argv[1]
gw, gh, x, y, w, h, r, g, b = map(int, sys.argv[2:11])
image = Image.open(path).convert("RGB")
scale = round(image.width / gw)
want = (r, g, b)
hits = 0
for row in range(h):
    for col in range(w):
        for dy in range(scale):
            for dx in range(scale):
                px = image.getpixel(((x + col) * scale + dx, (y + row) * scale + dy))
                if all(abs(a - c) <= 10 for a, c in zip(px, want)):
                    hits += 1
print(f"count={hits}")
PY
}
# slot_of X Y Z SLOT ITEM: how many of ITEM slot SLOT of the container at
# X,Y,Z holds (0 for an empty or other-item slot). Self-feed is observable
# only at slot level: its insert-before-extract order spills a full
# source slot's returned items into the next slot.
slot_of() {
    ctl container "$1" "$2" "$3" \
        | jq -r --argjson s "$4" --arg i "$5" \
            '(.slots[$s] // null) | if . != null and .item == $i then .count else 0 end'
}
# first_jump X Y Z ITEM BASELINE: poll once per tick until the container's
# count of ITEM first rises above BASELINE; print the rise (one cycle's
# transfer, which lands in a single tick) or 0 if none arrives within 80 polls.
first_jump() {
    local now=0 i
    for i in $(seq 1 80); do
        ctl wait 1 >/dev/null
        now=$(count "$1" "$2" "$3" "$4")
        if [ "$now" -gt "$5" ]; then
            echo $((now - $5))
            return 0
        fi
    done
    echo 0
}
tank_fluid() { # X Y Z -> tank 0 in mB
    say "enderio fluid $1 $2 $3"
    ctl wait 1 >/dev/null
    ctl messages 30 | jq -r '.chat[]' | grep -m1 '^Fluid at' \
        | sed -nE 's/.*: ([0-9]+)\/[0-9]+ mB in.*/\1/p'
}
tank_set() { say "enderio fluid $1 $2 $3 set $4"; ctl wait 1 >/dev/null; }
tank_clear() { say "enderio fluid $1 $2 $3 clear"; ctl wait 1 >/dev/null; }
cleanup() {
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
}
finish() { local rc=$?; cleanup; echo "EXIT:$rc"; return $rc; }
trap finish EXIT

launch() {
    local game=$1 out log
    rm -f "$SOCK"
    cd "$SCRATCH"
    # The launch's reply is kept: a game that dies before its socket is up answers
    # UNREACHABLE (exit 3) and the reply is the only trace left once the scratch
    # directory is cleaned, so print it and the newest game log before failing.
    if ! out=$("$CTL" --socket "$SOCK" launch \
        --game "$game" --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
        --resources "$RES" 2>&1); then
        echo "  launch failed: $out"
        log=$(find "$SCRATCH" -name 'latest.log' -printf '%T@ %p\n' 2>/dev/null \
            | sort -n | tail -1 | cut -d' ' -f2-)
        if [ -n "$log" ]; then
            echo "  newest game log: $log"
            tail -n 150 "$log"
        else
            echo "  no game log under $SCRATCH"
        fi
        return 1
    fi
    ctl wait-ready 120
    ctl wait 40
}

# A stone floor at y=99 in the End with clear air above, the player on it. The
# fill reaches x=88 so the redstone sections' chunks (x 40..50), the tier
# rig (x 56..58), the dye-channel rigs (x 76..84) and the priority rigs
# (x 39..42 at z=3 and z=6) are loaded.
arena() {
    ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5"
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5
        if [ "$(ctl block 0 99 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill -8 99 -8 88 99 8 minecraft:stone"
    ctl command "execute in minecraft:the_end run fill -8 100 -8 88 108 8 minecraft:air"
    ctl command "execute in minecraft:the_end run kill @e[type=!player]"
    ctl wait 20
}

block_at() { # block_at X Z BLOCK
    ctl command "execute in minecraft:the_end run setblock $1 100 $2 $3"
}

# The control leg: a launcher-built game without this package must not know the
# ids. It runs first, in its own world, so the modded legs below start from a
# clean scratch home.
if [ -n "$CONTROL_GAME" ]; then
    [ -x "$CONTROL_GAME" ] || { echo "missing control horizon-client: $CONTROL_GAME" >&2; exit 1; }
    echo "== control: the same ids are unknown without this package =="
    launch "$CONTROL_GAME"
    ctl command "execute in minecraft:the_end run setblock 0 100 0 enderio:conduit" >/dev/null
    ctl wait 4
    control_block=$(ctl block 0 100 0 | jq -r '.name // .state // .block // "unknown"')
    control_reply=$(ctl messages 10 | jq -r '.chat[]' | grep -m1 'Unknown block type' || true)
    echo "  setblock reply: $control_reply"
    echo "  conduit there: $control_block"
    case "$control_reply" in
        "Unknown block type 'enderio:conduit'"*) ;;
        *) fail "the control game accepted enderio:conduit: the ids are not this package's" ;;
    esac
    case "$control_block" in
        *enderio:conduit*) fail "the control game has a conduit at 0,100,0: the ids are not this package's" ;;
    esac
    ctl quit >/dev/null 2>&1 || true
    # The quitting game may still be flushing saves into the scratch home;
    # the clean-up must never kill the run (measured hosted SELFTEST flake:
    # rm failed "Directory not empty" under set -e before any modded leg).
    sleep 1
    rm -rf "$SCRATCH" 2>/dev/null || true
    mkdir -p "$HORIZON_HOME" "$HORIZON_LAUNCHER_HOME" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME"
fi

echo "== launch (The End arena, one SDK package: code + content) =="
launch "$GAME"
arena

echo "== AN: the Stirling generator's powered state follows its burn =="
# The generator at (4,-4) is upstream's ProgressMachineBlock: its `powered`
# state is isActive() = burnTime > 0 (the port has no redstone control on it).
# Idle it reads powered=false; a coal ignites it to powered=true with the
# active front (framed below from in front of the north face); after the
# 480-tick burn it reads powered=false again. This leg runs first among the
# modded legs so the SELFTEST inversion at its end is the one the inverted
# run reaches first.
block_at 4 -4 enderio:stirling_generator
ctl wait 5
an_idle=$(state 4 100 -4)
echo "  idle state: $an_idle"
case "$an_idle" in
    enderio:stirling_generator*facing=*powered=false*) ;;
    *) fail "the Stirling generator at 4 100 -4 is '$an_idle', expected facing and powered=false" ;;
esac
ctl container 4 100 -4 minecraft:coal 1 >/dev/null
an_lit=""
for _ in $(seq 1 40); do
    ctl wait 1
    an_now=$(state 4 100 -4)
    case "$an_now" in
        *powered=true*) an_lit=$an_now; break ;;
    esac
done
echo "  burning state: ${an_lit:-unread}"
[ -n "$an_lit" ] || fail "the generator never read powered=true after the coal"
# The active front, in the same leg: the front face is the north one.
ctl command "execute in minecraft:the_end run tp @s 4.5 100 -6.5" >/dev/null
ctl wait 3
ctl look-at block 4 100 -4 >/dev/null
ctl wait 2
ctl screenshot "$SHOTDIR/stirling-an-lit.png" >/dev/null
echo "  burning screenshot: $SHOTDIR/stirling-an-lit.png"
an_after=$(state 4 100 -4)
an_wait=0
while [ "$an_wait" -lt 560 ]; do
    case "$an_after" in
        *powered=true*) ;;
        *) break ;;
    esac
    ctl wait 20
    an_wait=$((an_wait + 20))
    an_after=$(state 4 100 -4)
done
echo "  state $an_wait ticks after ignition: $an_after"
case "$an_after" in
    *powered=false*) ;;
    *) fail "the powered state is '$an_after' $an_wait ticks after ignition, expected powered=false after the 480-tick burn" ;;
esac
ctl screenshot "$SHOTDIR/stirling-an-idle.png" >/dev/null
echo "  idle screenshot: $SHOTDIR/stirling-an-idle.png"
if [ "$SELFTEST" = 1 ]; then
    [ -n "$an_lit" ] && fail "SELFTEST: the Stirling generator read powered=true while burning, so the check is alive (selftest, must fail)"
fi
ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5" >/dev/null

echo "== A: a conduit moves 5 stone from the west chest to the east chest =="
block_at 0 0 minecraft:chest
block_at 1 0 enderio:conduit
block_at 2 0 minecraft:chest
ctl wait 4
ctl container 0 100 0 minecraft:stone 5 >/dev/null
ctl wait 4
echo "  source before: $(count 0 100 0 minecraft:stone), target before: $(count 2 100 0 minecraft:stone)"
[ "$(count 0 100 0 minecraft:stone)" = 5 ] || fail "the source chest did not take 5 stone"
say "enderio info 1 100 0"
ctl wait 4
link_line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: links' || true)
echo "  $link_line"
case "$link_line" in
    "Conduit: links west,east") ;;
    *) fail "expected 'Conduit: links west,east', got '$link_line'" ;;
esac
info_redstone=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: redstone' || true)
echo "  $info_redstone"
case "$info_redstone" in
    "Conduit: redstone never_active on every side") ;;
    *) fail "expected the fresh redstone line, got '$info_redstone'" ;;
esac
conduit_state=$(state 1 100 0)
echo "  conduit state: $conduit_state"
case "$conduit_state" in
    *"east=true"*"west=true"*) ;;
    *) fail "the conduit's state does not show its west and east connections: $conduit_state" ;;
esac
# The fresh conduit extracts nothing (upstream's default redstone control is
# `never_active`) and inserts nowhere (the default insert toggle is off): 45
# ticks, more than two cycles, move nothing.
ctl wait 45
[ "$(count 2 100 0 minecraft:stone)" = 0 ] \
    || fail "the conduit inserted before insertion was enabled"
[ "$(count 0 100 0 minecraft:stone)" = 5 ] \
    || fail "the fresh conduit extracted with its redstone control never_active"
# Extraction on, insertion still off: still nothing.
say "enderio config 1 100 0 west redstone always_active"
ctl wait 45
[ "$(count 0 100 0 minecraft:stone)" = 5 ] \
    || fail "the conduit extracted before insertion was enabled"
say "enderio config 1 100 0 east insert on"
ctl wait 45
echo "  source after: $(count 0 100 0 minecraft:stone), target after: $(count 2 100 0 minecraft:stone)"
[ "$(count 0 100 0 minecraft:stone)" = 0 ] \
    || fail "the source chest still holds $(count 0 100 0 minecraft:stone) stone"
[ "$(count 2 100 0 minecraft:stone)" = 5 ] \
    || fail "the target chest holds $(count 2 100 0 minecraft:stone) stone, not 5"

echo "== B: two chests with no conduit between move nothing (control) =="
block_at 8 0 minecraft:chest
block_at 10 0 minecraft:chest
ctl wait 4
ctl container 8 100 0 minecraft:stone 5 >/dev/null
ctl wait 45
echo "  source: $(count 8 100 0 minecraft:stone), target: $(count 10 100 0 minecraft:stone)"
[ "$(count 8 100 0 minecraft:stone)" = 5 ] || fail "B's source lost stone without a conduit"
[ "$(count 10 100 0 minecraft:stone)" = 0 ] || fail "B's target gained stone without a conduit"

echo "== C: a connected conduit with the default config moves nothing (control) =="
block_at 16 0 minecraft:chest
block_at 17 0 enderio:conduit
block_at 18 0 minecraft:chest
ctl wait 4
ctl container 16 100 0 minecraft:stone 5 >/dev/null
ctl wait 45
echo "  source: $(count 16 100 0 minecraft:stone), target: $(count 18 100 0 minecraft:stone)"
echo "  conduit state: $(state 17 100 0)"
[ "$(count 16 100 0 minecraft:stone)" = 5 ] || fail "C moved stone with insertion off"
[ "$(count 18 100 0 minecraft:stone)" = 0 ] || fail "C's target gained stone with insertion off"

echo "== D: a full target refuses the items (control) =="
block_at 24 0 minecraft:chest
block_at 25 0 enderio:conduit
block_at 26 0 minecraft:chest
ctl wait 4
ctl container 24 100 0 minecraft:stone 5 >/dev/null
# `ctl container` fills one empty slot a call, so 27 calls fill all of a
# single chest (27 x 64 dirt) and leave the target with no room at all.
for _ in $(seq 1 27); do ctl container 26 100 0 minecraft:dirt 64 >/dev/null; done
[ "$(ctl container 26 100 0 | jq '[.slots[] | select(. == null)] | length')" = 0 ] \
    || fail "D's target chest is not full"
say "enderio config 25 100 0 west redstone always_active"
say "enderio config 25 100 0 east insert on"
ctl wait 45
echo "  source: $(count 24 100 0 minecraft:stone), target stone: $(count 26 100 0 minecraft:stone), target dirt: $(count 26 100 0 minecraft:dirt)"
[ "$(count 24 100 0 minecraft:stone)" = 5 ] || fail "D's source lost stone into a full chest"
[ "$(count 26 100 0 minecraft:stone)" = 0 ] || fail "D's full target took stone"

echo "== E: the basic conduit moves exactly its jar-data rate (32 per cycle) =="
block_at 32 0 minecraft:chest
block_at 33 0 enderio:conduit
block_at 34 0 minecraft:chest
ctl wait 4
ctl container 32 100 0 minecraft:stone 64 >/dev/null
say "enderio info 33 100 0"
ctl wait 4
e_tier_line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: tier' || true)
echo "  $e_tier_line"
case "$e_tier_line" in
    "Conduit: tier enderio:item 32 per 20 ticks") ;;
    *) fail "expected the basic tier readout, got '$e_tier_line'" ;;
esac
e_before=$(count 34 100 0 minecraft:stone)
say "enderio config 33 100 0 west redstone always_active"
say "enderio config 33 100 0 east insert on"
first=$(first_jump 34 100 0 minecraft:stone "$e_before")
echo "  first cycle jump: $first (target was $e_before, source now $(count 32 100 0 minecraft:stone) of 64)"
[ "$first" = 32 ] \
    || fail "E's first cycle moved $first items, not the jar-data rate 32 (item.json transfer_rate)"
[ "$(count 32 100 0 minecraft:stone)" = 32 ] \
    || fail "E's source holds $(count 32 100 0 minecraft:stone) stone, not 32 after one 32-item cycle"

echo "== G: the extract side's redstone control gates extraction (active_with_signal) =="
block_at 40 0 minecraft:chest
block_at 41 0 enderio:conduit
block_at 42 0 minecraft:chest
ctl wait 4
# A value that is no mode is refused with its own line, before the conduit is touched.
say "enderio config 41 100 0 west redstone sometimes"
ctl wait 4
bad_reply=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown redstone control' || true)
echo "  bad value reply: $bad_reply"
case "$bad_reply" in
    "Unknown redstone control 'sometimes': always_active, active_with_signal, active_without_signal or never_active.") ;;
    *) fail "expected the redstone refusal, got '$bad_reply'" ;;
esac
ctl container 40 100 0 minecraft:stone 5 >/dev/null
say "enderio config 41 100 0 west redstone active_with_signal"
say "enderio config 41 100 0 east insert on"
ctl wait 45
echo "  unpowered: source $(count 40 100 0 minecraft:stone), target $(count 42 100 0 minecraft:stone)"
[ "$(count 40 100 0 minecraft:stone)" = 5 ] \
    || fail "G extracted without the signal its active_with_signal control wants"
[ "$(count 42 100 0 minecraft:stone)" = 0 ] \
    || fail "G's target gained stone without the signal"
say "enderio info 41 100 0"
ctl wait 4
g_redstone=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: redstone' || true)
echo "  $g_redstone"
case "$g_redstone" in
    "Conduit: redstone west=active_with_signal") ;;
    *) fail "expected the info line for G's mode, got '$g_redstone'" ;;
esac
# A redstone block above the conduit is a neighbour signal (upstream's
# `level.hasNeighborSignal`): the same rig moves the same stone now.
ctl command "execute in minecraft:the_end run setblock 41 101 0 minecraft:redstone_block" >/dev/null
ctl wait 45
echo "  powered: source $(count 40 100 0 minecraft:stone), target $(count 42 100 0 minecraft:stone)"
[ "$(count 40 100 0 minecraft:stone)" = 0 ] \
    || fail "G did not extract with the signal its control wants"
[ "$(count 42 100 0 minecraft:stone)" = 5 ] \
    || fail "G's target did not receive the 5 stone its signal allowed"
# Take the signal away first, then refill: the refilled source must stay full.
ctl command "execute in minecraft:the_end run setblock 41 101 0 minecraft:air" >/dev/null
ctl wait 45
ctl container 40 100 0 minecraft:stone 5 >/dev/null
ctl wait 45
echo "  unpowered again with 5 more: source $(count 40 100 0 minecraft:stone), target $(count 42 100 0 minecraft:stone)"
[ "$(count 40 100 0 minecraft:stone)" = 5 ] \
    || fail "G kept extracting after its signal was removed"
[ "$(count 42 100 0 minecraft:stone)" = 5 ] \
    || fail "G's target changed after its signal was removed"

echo "== H: active_without_signal is the mirror image (control) =="
block_at 48 0 minecraft:chest
block_at 49 0 enderio:conduit
block_at 50 0 minecraft:chest
ctl wait 4
ctl container 48 100 0 minecraft:stone 5 >/dev/null
say "enderio config 49 100 0 west redstone active_without_signal"
say "enderio config 49 100 0 east insert on"
ctl wait 45
echo "  unpowered: source $(count 48 100 0 minecraft:stone), target $(count 50 100 0 minecraft:stone)"
[ "$(count 48 100 0 minecraft:stone)" = 0 ] \
    || fail "H did not extract although its control wants no signal"
[ "$(count 50 100 0 minecraft:stone)" = 5 ] \
    || fail "H's target did not receive the 5 stone"
# Power it first, then refill: the powered source must stay full.
ctl command "execute in minecraft:the_end run setblock 49 101 0 minecraft:redstone_block" >/dev/null
ctl wait 45
ctl container 48 100 0 minecraft:stone 5 >/dev/null
ctl wait 45
echo "  powered with 5 more: source $(count 48 100 0 minecraft:stone), target $(count 50 100 0 minecraft:stone)"
[ "$(count 48 100 0 minecraft:stone)" = 5 ] \
    || fail "H extracted although a signal is exactly what its control refuses"
[ "$(count 50 100 0 minecraft:stone)" = 5 ] \
    || fail "H's target changed while it was powered"

echo "== I: a higher tier moves its own jar-data rate (ender 64 per 10-tick cycle) =="
block_at 56 0 minecraft:chest
block_at 57 0 enderio:conduit
block_at 58 0 minecraft:chest
ctl wait 4
# A tier name the jar does not ship is refused before the conduit is touched.
# (Short names: a `word` argument carries no colon, and `named` accepts them.)
say "enderio tier 57 100 0 fluid"
ctl wait 4
bad_tier=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown conduit tier' || true)
echo "  bad tier reply: $bad_tier"
case "$bad_tier" in
    "Unknown conduit tier 'fluid': enderio:item, enderio:enhanced_item or enderio:ender_item.") ;;
    *) fail "expected the tier refusal, got '$bad_tier'" ;;
esac
say "enderio tier 57 100 0 ender_item"
ctl wait 4
tier_reply=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: tier now' || true)
echo "  $tier_reply"
case "$tier_reply" in
    "Conduit: tier now enderio:ender_item (64 per 10 ticks)") ;;
    *) fail "expected the tier confirmation, got '$tier_reply'" ;;
esac
say "enderio info 57 100 0"
ctl wait 4
i_tier_line=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: tier' || true)
echo "  $i_tier_line"
case "$i_tier_line" in
    "Conduit: tier enderio:ender_item 64 per 10 ticks") ;;
    *) fail "expected the ender tier readout, got '$i_tier_line'" ;;
esac
# Two full slots of stone: one ender cycle (64) must leave exactly one slot.
ctl container 56 100 0 minecraft:stone 64 >/dev/null
ctl container 56 100 0 minecraft:stone 64 >/dev/null
i_before=$(count 58 100 0 minecraft:stone)
say "enderio config 57 100 0 west redstone always_active"
say "enderio config 57 100 0 east insert on"
first=$(first_jump 58 100 0 minecraft:stone "$i_before")
echo "  first cycle jump: $first (target was $i_before, source now $(count 56 100 0 minecraft:stone) of 128)"
[ "$first" = 64 ] \
    || fail "I's first ender cycle moved $first items, not the jar-data rate 64 (ender_item.json transfer_rate)"
[ "$(count 56 100 0 minecraft:stone)" = 64 ] \
    || fail "I's source holds $(count 56 100 0 minecraft:stone) stone, not 64 after one 64-item cycle"

echo "== J0: without a filter the first stack moves unfiltered (control) =="
block_at 60 0 minecraft:chest
block_at 61 0 enderio:conduit
block_at 62 0 minecraft:chest
ctl wait 4
ctl container 60 100 0 minecraft:stone 32 >/dev/null
ctl container 60 100 0 minecraft:dirt 32 >/dev/null
say "enderio config 61 100 0 west redstone always_active"
say "enderio config 61 100 0 east insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ $(( $(count 62 100 0 minecraft:stone) + $(count 62 100 0 minecraft:dirt) )) -gt 0 ] && break
done
echo "  first arrival: stone $(count 62 100 0 minecraft:stone), dirt $(count 62 100 0 minecraft:dirt)"
[ "$(count 62 100 0 minecraft:stone)" = 32 ] \
    || fail "J0's first cycle did not move the first (stone) stack unfiltered"
[ "$(count 62 100 0 minecraft:dirt)" = 0 ] \
    || fail "J0's first cycle moved dirt before stone"
ctl wait 45
echo "  after another cycle: stone $(count 62 100 0 minecraft:stone), dirt $(count 62 100 0 minecraft:dirt)"
[ "$(count 62 100 0 minecraft:dirt)" = 32 ] \
    || fail "J0's dirt never moved without a filter"

echo "== J: an extract allow-filter moves only stone (dirt placed first) =="
block_at 64 0 minecraft:chest
block_at 65 0 enderio:conduit
block_at 66 0 minecraft:chest
ctl wait 4
ctl container 64 100 0 minecraft:dirt 32 >/dev/null
ctl container 64 100 0 minecraft:stone 32 >/dev/null
# Bad filter commands are refused before anything is written.
say "enderio filter 65 100 0 sideways extract allow minecraft:stone"
ctl wait 4
bad_side=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown side' || true)
echo "  bad side reply: $bad_side"
case "$bad_side" in
    "Unknown side 'sideways': down, up, north, south, west or east.") ;;
    *) fail "expected the side refusal, got '$bad_side'" ;;
esac
say "enderio filter 65 100 0 west bogus allow minecraft:stone"
ctl wait 4
bad_dir=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown filter direction' || true)
echo "  bad direction reply: $bad_dir"
case "$bad_dir" in
    "Unknown filter direction 'bogus': extract or insert.") ;;
    *) fail "expected the direction refusal, got '$bad_dir'" ;;
esac
say "enderio filter 65 100 0 west extract sometimes minecraft:stone"
ctl wait 4
bad_mode=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown filter mode' || true)
echo "  bad mode reply: $bad_mode"
case "$bad_mode" in
    "Unknown filter mode 'sometimes': allow, deny or clear.") ;;
    *) fail "expected the mode refusal, got '$bad_mode'" ;;
esac
say "enderio filter 65 100 0 west extract allow minecraft:made_up_item_xyz"
ctl wait 4
bad_item=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 -i 'made_up_item_xyz\|unknown item\|invalid.*item' || true)
echo "  bad item reply: $bad_item"
say "enderio info 65 100 0"
ctl wait 4
j_filters=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: filters' || true)
echo "  $j_filters"
case "$j_filters" in
    "Conduit: filters none") ;;
    *) fail "a refused filter command wrote something: '$j_filters'" ;;
esac
say "enderio filter 65 100 0 west extract allow minecraft:stone"
ctl wait 4
j_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'extract filter allow' || true)
echo "  $j_confirm"
case "$j_confirm" in
    "Conduit: west extract filter allow minecraft:stone") ;;
    *) fail "expected the filter confirmation, got '$j_confirm'" ;;
esac
say "enderio info 65 100 0"
ctl wait 4
j_filters=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: filters' || true)
echo "  $j_filters"
case "$j_filters" in
    "Conduit: filters west=extract=allow:minecraft:stone") ;;
    *) fail "expected the info filter line, got '$j_filters'" ;;
esac
say "enderio config 65 100 0 west redstone always_active"
say "enderio config 65 100 0 east insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ $(( $(count 66 100 0 minecraft:stone) + $(count 66 100 0 minecraft:dirt) )) -gt 0 ] && break
done
echo "  first arrival: target stone $(count 66 100 0 minecraft:stone), dirt $(count 66 100 0 minecraft:dirt); source stone $(count 64 100 0 minecraft:stone), dirt $(count 64 100 0 minecraft:dirt)"
[ "$(count 66 100 0 minecraft:stone)" = 32 ] \
    || fail "J's first cycle did not land exactly 32 stone"
[ "$(count 66 100 0 minecraft:dirt)" = 0 ] \
    || fail "J's filtered cycle moved dirt"
[ "$(count 64 100 0 minecraft:stone)" = 0 ] \
    || fail "J's source still holds stone"
[ "$(count 64 100 0 minecraft:dirt)" = 32 ] \
    || fail "J's source lost its filtered-out dirt"
ctl wait 45
echo "  after another cycle: target stone $(count 66 100 0 minecraft:stone), dirt $(count 66 100 0 minecraft:dirt)"
[ "$(count 66 100 0 minecraft:dirt)" = 0 ] \
    || fail "J's filter leaked dirt on a later cycle"

echo "== K: the mirror rig, filtered to dirt, moves the dirt instead =="
block_at 68 0 minecraft:chest
block_at 69 0 enderio:conduit
block_at 70 0 minecraft:chest
ctl wait 4
ctl container 68 100 0 minecraft:dirt 32 >/dev/null
ctl container 68 100 0 minecraft:stone 32 >/dev/null
say "enderio filter 69 100 0 west extract allow minecraft:dirt"
ctl wait 4
k_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'extract filter allow' || true)
echo "  $k_confirm"
case "$k_confirm" in
    "Conduit: west extract filter allow minecraft:dirt") ;;
    *) fail "expected K's filter confirmation, got '$k_confirm'" ;;
esac
say "enderio config 69 100 0 west redstone always_active"
say "enderio config 69 100 0 east insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ $(( $(count 70 100 0 minecraft:stone) + $(count 70 100 0 minecraft:dirt) )) -gt 0 ] && break
done
echo "  first arrival: target stone $(count 70 100 0 minecraft:stone), dirt $(count 70 100 0 minecraft:dirt); source stone $(count 68 100 0 minecraft:stone), dirt $(count 68 100 0 minecraft:dirt)"
[ "$(count 70 100 0 minecraft:dirt)" = 32 ] \
    || fail "K's first cycle did not land exactly 32 dirt"
[ "$(count 70 100 0 minecraft:stone)" = 0 ] \
    || fail "K's dirt filter moved stone"
[ "$(count 68 100 0 minecraft:stone)" = 32 ] \
    || fail "K's source lost its filtered-out stone"

echo "== L: an insert deny-filter holds the dirt back at the destination =="
block_at 72 0 minecraft:chest
block_at 73 0 enderio:conduit
block_at 74 0 minecraft:chest
ctl wait 4
ctl container 72 100 0 minecraft:dirt 32 >/dev/null
ctl container 72 100 0 minecraft:stone 32 >/dev/null
say "enderio filter 73 100 0 east insert deny minecraft:dirt"
ctl wait 4
l_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'insert filter deny' || true)
echo "  $l_confirm"
case "$l_confirm" in
    "Conduit: east insert filter deny minecraft:dirt") ;;
    *) fail "expected L's filter confirmation, got '$l_confirm'" ;;
esac
# Switching mode on a live list without clearing is refused.
say "enderio filter 73 100 0 east insert allow minecraft:stone"
ctl wait 4
l_mode=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'clear it before switching mode' || true)
echo "  mode switch reply: $l_mode"
case "$l_mode" in
    *"clear it before switching mode"*) ;;
    *) fail "expected the mode-switch refusal, got '$l_mode'" ;;
esac
say "enderio config 73 100 0 west redstone always_active"
say "enderio config 73 100 0 east insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ $(( $(count 74 100 0 minecraft:stone) + $(count 74 100 0 minecraft:dirt) )) -gt 0 ] && break
done
echo "  first arrival: target stone $(count 74 100 0 minecraft:stone), dirt $(count 74 100 0 minecraft:dirt); source stone $(count 72 100 0 minecraft:stone), dirt $(count 72 100 0 minecraft:dirt)"
[ "$(count 74 100 0 minecraft:stone)" = 32 ] \
    || fail "L's first cycle did not land exactly 32 stone past the insert filter"
[ "$(count 74 100 0 minecraft:dirt)" = 0 ] \
    || fail "L's insert filter let dirt through"
[ "$(count 72 100 0 minecraft:dirt)" = 32 ] \
    || fail "L's source lost its insert-filtered dirt"

echo "== M: a mismatched dye channel moves nothing; matching it moves the 5 stone =="
block_at 76 0 minecraft:chest
block_at 77 0 enderio:conduit
block_at 78 0 minecraft:chest
ctl wait 4
ctl container 76 100 0 minecraft:stone 5 >/dev/null
# Bad channel commands are refused before anything is written.
say "enderio channel 77 100 0 sideways extract red"
ctl wait 4
bad_side=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown side' || true)
echo "  bad side reply: $bad_side"
case "$bad_side" in
    "Unknown side 'sideways': down, up, north, south, west or east.") ;;
    *) fail "expected the side refusal, got '$bad_side'" ;;
esac
say "enderio channel 77 100 0 west bogus red"
ctl wait 4
bad_dir=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown channel direction' || true)
echo "  bad direction reply: $bad_dir"
case "$bad_dir" in
    "Unknown channel direction 'bogus': extract or insert.") ;;
    *) fail "expected the direction refusal, got '$bad_dir'" ;;
esac
say "enderio channel 77 100 0 west extract puce"
ctl wait 4
bad_color=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown channel color' || true)
echo "  bad color reply: $bad_color"
case "$bad_color" in
    "Unknown channel color 'puce': white, orange, magenta, light_blue, yellow, lime, pink, gray, light_gray, cyan, purple, blue, brown, green, red or black.") ;;
    *) fail "expected the color refusal, got '$bad_color'" ;;
esac
say "enderio info 77 100 0"
ctl wait 4
m_channels=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: channels' || true)
echo "  $m_channels"
case "$m_channels" in
    "Conduit: channels green on every side") ;;
    *) fail "a refused channel command wrote something: '$m_channels'" ;;
esac
say "enderio config 77 100 0 west redstone always_active"
say "enderio config 77 100 0 east insert on"
say "enderio channel 77 100 0 west extract red"
ctl wait 4
m_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'extract channel now' || true)
echo "  $m_confirm"
case "$m_confirm" in
    "Conduit: west extract channel now red") ;;
    *) fail "expected the channel confirmation, got '$m_confirm'" ;;
esac
say "enderio info 77 100 0"
ctl wait 4
m_channels=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: channels' || true)
echo "  $m_channels"
case "$m_channels" in
    "Conduit: channels west=extract:red") ;;
    *) fail "expected the info channel line, got '$m_channels'" ;;
esac
# Extract red vs insert green (the default): three cycles (65 ticks is at
# least three 20-tick cycles at any phase) move nothing.
ctl wait 65
echo "  mismatched (3 cycles): source $(count 76 100 0 minecraft:stone), target $(count 78 100 0 minecraft:stone)"
[ "$(count 76 100 0 minecraft:stone)" = 5 ] \
    || fail "M's mismatched channel moved stone out of the source"
[ "$(count 78 100 0 minecraft:stone)" = 0 ] \
    || fail "M's mismatched channel delivered stone to the target"
say "enderio channel 77 100 0 east insert red"
ctl wait 4
m_confirm2=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'insert channel now' || true)
echo "  $m_confirm2"
case "$m_confirm2" in
    "Conduit: east insert channel now red") ;;
    *) fail "expected the insert-channel confirmation, got '$m_confirm2'" ;;
esac
ctl wait 45
echo "  matched red/red: source $(count 76 100 0 minecraft:stone), target $(count 78 100 0 minecraft:stone)"
[ "$(count 76 100 0 minecraft:stone)" = 0 ] \
    || fail "M's source still holds stone after the channels matched"
[ "$(count 78 100 0 minecraft:stone)" = 5 ] \
    || fail "M's matched red/red channel did not deliver the 5 stone"

echo "== N: the green/green control (both defaults) moves its 5 stone =="
block_at 82 0 minecraft:chest
block_at 83 0 enderio:conduit
block_at 84 0 minecraft:chest
ctl wait 4
ctl container 82 100 0 minecraft:stone 5 >/dev/null
say "enderio info 83 100 0"
ctl wait 4
n_channels=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: channels' || true)
echo "  $n_channels"
case "$n_channels" in
    "Conduit: channels green on every side") ;;
    *) fail "expected the default channels line, got '$n_channels'" ;;
esac
say "enderio config 83 100 0 west redstone always_active"
say "enderio config 83 100 0 east insert on"
ctl wait 45
echo "  green/green: source $(count 82 100 0 minecraft:stone), target $(count 84 100 0 minecraft:stone)"
[ "$(count 82 100 0 minecraft:stone)" = 0 ] \
    || fail "N's green/green source still holds stone"
[ "$(count 84 100 0 minecraft:stone)" = 5 ] \
    || fail "N's green/green control did not deliver the 5 stone"

echo "== O: a high-priority insert destination takes the first cycle ahead of the face-order destination =="
block_at 39 3 minecraft:chest
block_at 40 3 enderio:conduit
block_at 41 3 enderio:conduit
block_at 42 3 enderio:conduit
block_at 42 2 minecraft:chest
block_at 42 4 minecraft:chest
ctl wait 4
ctl container 39 100 3 minecraft:stone 64 >/dev/null
# A bad side is refused before anything is written.
say "enderio priority 42 100 3 sideways 10"
ctl wait 4
bad_side=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Unknown side' || true)
echo "  bad side reply: $bad_side"
case "$bad_side" in
    "Unknown side 'sideways': down, up, north, south, west or east.") ;;
    *) fail "expected the side refusal, got '$bad_side'" ;;
esac
# Upstream withPriority clamps to -9999..=9999: 20000 is saved (and read
# back) as 9999, then set to the rig's 10.
say "enderio priority 42 100 3 south 20000"
ctl wait 4
o_clamp=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'priority now' || true)
echo "  $o_clamp"
case "$o_clamp" in
    "Conduit: south priority now 9999") ;;
    *) fail "expected the clamped priority confirmation, got '$o_clamp'" ;;
esac
say "enderio priority 42 100 3 south 10"
ctl wait 4
o_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'priority now' || true)
echo "  $o_confirm"
case "$o_confirm" in
    "Conduit: south priority now 10") ;;
    *) fail "expected the priority confirmation, got '$o_confirm'" ;;
esac
say "enderio info 42 100 3"
ctl wait 4
o_priorities=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: priorities' || true)
echo "  $o_priorities"
case "$o_priorities" in
    "Conduit: priorities south=10") ;;
    *) fail "expected the info priority line, got '$o_priorities'" ;;
esac
say "enderio config 40 100 3 west redstone always_active"
say "enderio config 42 100 3 north insert on"
say "enderio config 42 100 3 south insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ $(( $(count 42 100 2 minecraft:stone) + $(count 42 100 4 minecraft:stone) )) -gt 0 ] && break
done
echo "  first arrival: south $(count 42 100 4 minecraft:stone), north $(count 42 100 2 minecraft:stone); source $(count 39 100 3 minecraft:stone) of 64"
[ "$(count 42 100 4 minecraft:stone)" = 32 ] \
    || fail "O's high-priority destination did not take the first cycle's exact 32"
[ "$(count 42 100 2 minecraft:stone)" = 0 ] \
    || fail "O's face-order destination took items ahead of the priority destination"
[ "$(count 39 100 3 minecraft:stone)" = 32 ] \
    || fail "O's source holds $(count 39 100 3 minecraft:stone) stone, not 32 after one 32-item cycle"
echo "== P: both priorities 0 keep face order (control) =="
block_at 39 6 minecraft:chest
block_at 40 6 enderio:conduit
block_at 41 6 enderio:conduit
block_at 42 6 enderio:conduit
block_at 42 5 minecraft:chest
block_at 42 7 minecraft:chest
ctl wait 4
ctl container 39 100 6 minecraft:stone 64 >/dev/null
say "enderio info 42 100 6"
ctl wait 4
p_priorities=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: priorities' || true)
echo "  $p_priorities"
case "$p_priorities" in
    "Conduit: priorities 0 on every side") ;;
    *) fail "expected the default priorities line, got '$p_priorities'" ;;
esac
say "enderio config 40 100 6 west redstone always_active"
say "enderio config 42 100 6 north insert on"
say "enderio config 42 100 6 south insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ $(( $(count 42 100 5 minecraft:stone) + $(count 42 100 7 minecraft:stone) )) -gt 0 ] && break
done
echo "  first arrival: north $(count 42 100 5 minecraft:stone), south $(count 42 100 7 minecraft:stone); source $(count 39 100 6 minecraft:stone) of 64"
[ "$(count 42 100 5 minecraft:stone)" = 32 ] \
    || fail "P's face-order destination did not take the first cycle's exact 32"
[ "$(count 42 100 7 minecraft:stone)" = 0 ] \
    || fail "P's second destination took items with both priorities 0"
[ "$(count 39 100 6 minecraft:stone)" = 32 ] \
    || fail "P's source holds $(count 39 100 6 minecraft:stone) stone, not 32 after one 32-item cycle"

echo "== Q: self-feed off: the only insert path is the extract side itself, slots frozen =="
block_at 86 0 minecraft:chest
block_at 87 0 enderio:conduit
ctl wait 4
ctl container 86 100 0 minecraft:stone 64 >/dev/null
say "enderio info 87 100 0"
ctl wait 4
q_self=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: self-feed' || true)
echo "  $q_self"
case "$q_self" in
    "Conduit: self-feed off on every side") ;;
    *) fail "expected the default self-feed line, got '$q_self'" ;;
esac
say "enderio config 87 100 0 west redstone always_active"
say "enderio config 87 100 0 west insert on"
ctl wait 45
echo "  slots after 2+ cycles (self-feed off): slot0 $(slot_of 86 100 0 0 minecraft:stone), slot1 $(slot_of 86 100 0 1 minecraft:stone), total $(count 86 100 0 minecraft:stone)"
[ "$(slot_of 86 100 0 0 minecraft:stone)" = 64 ] \
    || fail "Q's slot 0 changed with self-feed off: $(slot_of 86 100 0 0 minecraft:stone)"
[ "$(slot_of 86 100 0 1 minecraft:stone)" = 0 ] \
    || fail "Q's slot 1 gained stone with self-feed off: $(slot_of 86 100 0 1 minecraft:stone)"
[ "$(count 86 100 0 minecraft:stone)" = 64 ] \
    || fail "Q's chest total changed with self-feed off: $(count 86 100 0 minecraft:stone)"

echo "== R: self-feed on: the returned 32 land in slot 1, slot 0 keeps 32 =="
block_at 86 2 minecraft:chest
block_at 87 2 enderio:conduit
ctl wait 4
ctl container 86 100 2 minecraft:stone 64 >/dev/null
say "enderio config 87 100 2 west selffeed on"
ctl wait 4
r_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'selffeed now' || true)
echo "  $r_confirm"
case "$r_confirm" in
    "Conduit: west selffeed now on") ;;
    *) fail "expected the selffeed confirmation, got '$r_confirm'" ;;
esac
say "enderio info 87 100 2"
ctl wait 4
r_self=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: self-feed' || true)
echo "  $r_self"
case "$r_self" in
    "Conduit: self-feed on west") ;;
    *) fail "expected the info self-feed line, got '$r_self'" ;;
esac
say "enderio config 87 100 2 west redstone always_active"
say "enderio config 87 100 2 west insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ "$(slot_of 86 100 2 1 minecraft:stone)" -gt 0 ] && break
done
echo "  slots (self-feed on): slot0 $(slot_of 86 100 2 0 minecraft:stone), slot1 $(slot_of 86 100 2 1 minecraft:stone), total $(count 86 100 2 minecraft:stone)"
[ "$(slot_of 86 100 2 0 minecraft:stone)" = 32 ] \
    || fail "R's slot 0 holds $(slot_of 86 100 2 0 minecraft:stone) stone, not 32 after one self-fed cycle"
[ "$(slot_of 86 100 2 1 minecraft:stone)" = 32 ] \
    || fail "R's slot 1 holds $(slot_of 86 100 2 1 minecraft:stone) stone, not the returned 32"
[ "$(count 86 100 2 minecraft:stone)" = 64 ] \
    || fail "R's chest total changed under self-feed: $(count 86 100 2 minecraft:stone)"
# Off again on the same side: the shuffled chest freezes where it is.
say "enderio config 87 100 2 west selffeed off"
ctl wait 4
r_off=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'selffeed now' || true)
echo "  $r_off"
ctl wait 45
echo "  slots (self-feed off again): slot0 $(slot_of 86 100 2 0 minecraft:stone), slot1 $(slot_of 86 100 2 1 minecraft:stone), total $(count 86 100 2 minecraft:stone)"
[ "$(slot_of 86 100 2 0 minecraft:stone)" = 32 ] \
    || fail "R's slot 0 changed after self-feed was switched off: $(slot_of 86 100 2 0 minecraft:stone)"
[ "$(slot_of 86 100 2 1 minecraft:stone)" = 32 ] \
    || fail "R's slot 1 changed after self-feed was switched off: $(slot_of 86 100 2 1 minecraft:stone)"

echo "== S: self-feed is per-face: the east side feeds itself under its own flag =="
block_at 85 4 enderio:conduit
block_at 86 4 minecraft:chest
ctl wait 4
ctl container 86 100 4 minecraft:stone 64 >/dev/null
say "enderio config 85 100 4 east selffeed on"
ctl wait 4
s_confirm=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'selffeed now' || true)
echo "  $s_confirm"
case "$s_confirm" in
    "Conduit: east selffeed now on") ;;
    *) fail "expected the east selffeed confirmation, got '$s_confirm'" ;;
esac
say "enderio info 85 100 4"
ctl wait 4
s_self=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: self-feed' || true)
echo "  $s_self"
case "$s_self" in
    "Conduit: self-feed on east") ;;
    *) fail "expected the info self-feed line for east, got '$s_self'" ;;
esac
say "enderio config 85 100 4 east redstone always_active"
say "enderio config 85 100 4 east insert on"
for _ in $(seq 1 80); do
    ctl wait 1
    [ "$(slot_of 86 100 4 1 minecraft:stone)" -gt 0 ] && break
done
echo "  slots (east self-feed on): slot0 $(slot_of 86 100 4 0 minecraft:stone), slot1 $(slot_of 86 100 4 1 minecraft:stone), total $(count 86 100 4 minecraft:stone)"
[ "$(slot_of 86 100 4 0 minecraft:stone)" = 32 ] \
    || fail "S's slot 0 holds $(slot_of 86 100 4 0 minecraft:stone) stone, not 32"
[ "$(slot_of 86 100 4 1 minecraft:stone)" = 32 ] \
    || fail "S's slot 1 holds $(slot_of 86 100 4 1 minecraft:stone) stone, not 32"
[ "$(count 86 100 4 minecraft:stone)" = 64 ] \
    || fail "S's chest total changed under east self-feed: $(count 86 100 4 minecraft:stone)"

echo "== T: the conduit screen flips east insert and the stone moves =="
block_at 86 6 minecraft:chest
block_at 87 6 enderio:conduit
block_at 88 6 minecraft:chest
ctl wait 4
ctl container 86 100 6 minecraft:stone 5 >/dev/null
say "enderio config 87 100 6 west redstone always_active"
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 87.5 100 4.5" >/dev/null
ctl wait 5
ctl look-at block 87 100 6 >/dev/null
ctl wait 5
open_screen 87 100 6 || fail "the conduit screen did not open after 4 attempts"
screen_json=$(ctl screen)
echo "  screen: $screen_json"
case "$screen_json" in *"Ender IO Conduit"*) ;; *) fail "the conduit screen did not open with its title (screen: $screen_json)" ;; esac
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
echo "  slots before click: slot5(east insert)=$(slot_item 5) slot10(west extract)=$(slot_item 10)"
[ "$(slot_item 5)" = "minecraft:gray_dye" ] \
    || fail "east insert slot before the click is $(slot_item 5), expected minecraft:gray_dye (off)"
[ "$(slot_item 10)" = "minecraft:lime_dye" ] \
    || fail "west extract slot before the click is $(slot_item 10), expected minecraft:lime_dye (on)"
ctl screenshot "$SHOTDIR/screen-t.png" >/dev/null
echo "  screen-t screenshot: $SHOTDIR/screen-t.png"
east_insert_slot_id=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[5].slot // -1')
[ "$east_insert_slot_id" != "-1" ] || fail "no east-insert slot to click in the conduit screen"
ctl click-slot "$east_insert_slot_id" >/dev/null
ctl wait 15
echo "  east insert slot after click: $(slot_item 5)"
[ "$(slot_item 5)" = "minecraft:lime_dye" ] \
    || fail "the screen click did not flip east insert on: $(slot_item 5)"
ctl close >/dev/null
ctl wait 5
say "enderio info 87 100 6"
ctl wait 4
t_insert=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: config' || true)
echo "  $t_insert"
case "$t_insert" in
    *"insert east"*) ;;
    *) fail "expected insert east after the screen click, got '$t_insert'" ;;
esac
for _ in $(seq 1 80); do
    ctl wait 1
    [ "$(count 88 100 6 minecraft:stone)" -gt 0 ] && break
done
echo "  target after screen insert: $(count 88 100 6 minecraft:stone), source: $(count 86 100 6 minecraft:stone)"
[ "$(count 88 100 6 minecraft:stone)" = 5 ] \
    || fail "T's target holds $(count 88 100 6 minecraft:stone) stone, not the 5 the screen-enabled insert should move"
[ "$(count 86 100 6 minecraft:stone)" = 0 ] \
    || fail "T's source still holds $(count 86 100 6 minecraft:stone) stone"

echo "== U: the screen's east self-feed slot flips self-feed on =="
block_at 87 4 enderio:conduit
block_at 88 4 minecraft:chest
ctl wait 4
ctl container 88 100 4 minecraft:stone 64 >/dev/null
say "enderio config 87 100 4 east redstone always_active"
say "enderio config 87 100 4 east insert on"
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 87.5 100 2.5" >/dev/null
ctl wait 5
ctl look-at block 87 100 4 >/dev/null
ctl wait 5
open_screen 87 100 4 || fail "the conduit screen did not reopen after 4 attempts"
screen_json=$(ctl screen)
echo "  screen: $screen_json"
case "$screen_json" in *"Ender IO Conduit"*) ;; *) fail "the conduit screen did not reopen with its title (screen: $screen_json)" ;; esac
echo "  east self-feed slot (17) before click: $(slot_item 17)"
[ "$(slot_item 17)" = "minecraft:gray_dye" ] \
    || fail "east self-feed slot before the click is $(slot_item 17), expected minecraft:gray_dye (off)"
east_self_slot_id=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[17].slot // -1')
[ "$east_self_slot_id" != "-1" ] || fail "no east self-feed slot to click in the conduit screen"
ctl click-slot "$east_self_slot_id" >/dev/null
ctl wait 15
echo "  east self-feed slot after click: $(slot_item 17)"
[ "$(slot_item 17)" = "minecraft:lime_dye" ] \
    || fail "the screen click did not flip east self-feed on: $(slot_item 17)"
ctl close >/dev/null
ctl wait 5
say "enderio info 87 100 4"
ctl wait 4
u_self=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: self-feed' || true)
echo "  $u_self"
case "$u_self" in
    "Conduit: self-feed on east") ;;
    *) fail "expected self-feed on east after the screen click, got '$u_self'" ;;
esac
for _ in $(seq 1 80); do
    ctl wait 1
    [ "$(slot_of 88 100 4 1 minecraft:stone)" -gt 0 ] && break
done
echo "  slots (east self-feed via screen): slot0 $(slot_of 88 100 4 0 minecraft:stone), slot1 $(slot_of 88 100 4 1 minecraft:stone), total $(count 88 100 4 minecraft:stone)"
[ "$(slot_of 88 100 4 0 minecraft:stone)" = 32 ] \
    || fail "U's slot 0 holds $(slot_of 88 100 4 0 minecraft:stone) stone, not 32"
[ "$(slot_of 88 100 4 1 minecraft:stone)" = 32 ] \
    || fail "U's slot 1 holds $(slot_of 88 100 4 1 minecraft:stone) stone, not the returned 32"
[ "$(count 88 100 4 minecraft:stone)" = 64 ] \
    || fail "U's chest total changed under east self-feed: $(count 88 100 4 minecraft:stone)"

echo "== AE: the alloy smelter crafts from FE and keeps its inputs without energy =="
# The rig at z=2: alloy smelter (60) crafts the carried red-dye alloy recipe
# (beetroot 1 + clay 3 + egg 6 -> 12 red dye, 1600 FE); alloy smelter (62) is
# the no-energy control. `ctl container` feeds the input slots, `/enderio
# energy` reads and pushes FE through the block's ENERGY capability, and
# every reading is parsed.
alloy_energy() { # X Y Z -> stored FE (the newest `Energy at` line)
    say "enderio energy $1 $2 $3"
    ctl wait 2 >/dev/null
    ctl messages 30 | jq -r '.chat[]' | grep -m1 '^Energy at' \
        | sed -nE 's/.*: ([0-9]+)\/[0-9]+ FE.*/\1/p'
}

block_at 60 2 enderio:alloy_smelter
block_at 62 2 enderio:alloy_smelter
ctl wait 5
case "$(state 60 100 2)" in
    enderio:alloy_smelter*facing=*) echo "  alloy smelter state: $(state 60 100 2)" ;;
    *) fail "the alloy smelter did not place at 60 100 2 ($(state 60 100 2))" ;;
esac
ctl container 60 100 2 minecraft:beetroot 1 >/dev/null
ctl container 60 100 2 minecraft:clay_ball 3 >/dev/null
ctl container 60 100 2 minecraft:egg 6 >/dev/null
ctl wait 2
ae_fed=$(ctl container 60 100 2 | jq -c '[.slots[] | select(. != null) | {item, count}]')
echo "  fed slots: $ae_fed"
# No energy: 100 ticks change nothing (the craft needs FE).
ctl wait 100
ae_idle_out=$(count 60 100 2 minecraft:red_dye)
ae_idle_in=$(count 60 100 2 minecraft:beetroot)
echo "  no energy after 100 ticks: red dye $ae_idle_out, beetroot $ae_idle_in"
[ "$ae_idle_out" = 0 ] || fail "the unpowered smelter crafted $ae_idle_out red dye"
[ "$ae_idle_in" = 1 ] || fail "the unpowered smelter consumed its beetroot ($ae_idle_in left)"
ae_before=$(alloy_energy 60 100 2)
[ "$ae_before" = 0 ] || fail "the smelter held '${ae_before:-unread}' FE before the push"
# Give it FE through the ENERGY capability of its up side, as a neighbour.
say "enderio energy 60 100 2 push up 64000"
ctl wait 2
ae_pushed=$(alloy_energy 60 100 2)
echo "  pushed 64000 FE, buffer reads $ae_pushed"
[ "${ae_pushed:-0}" -gt 60000 ] || fail "the push did not fill the smelter's buffer (read '$ae_pushed')"
# Tick to completion: the recipe's 1600 FE at 20 FE per tick = 80 ticks.
ae_out=0
for _ in $(seq 1 100); do
    ctl wait 5
    ae_out=$(count 60 100 2 minecraft:red_dye)
    if [ "$ae_out" -ge 12 ]; then break; fi
done
ae_after=$(alloy_energy 60 100 2)
ae_in_left=$(count 60 100 2 minecraft:beetroot)
ae_clay=$(count 60 100 2 minecraft:clay_ball)
ae_egg=$(count 60 100 2 minecraft:egg)
echo "  crafted: red dye $ae_out; energy $ae_before -> $ae_after; inputs left beetroot $ae_in_left clay $ae_clay egg $ae_egg"
[ "$ae_out" = 12 ] || fail "the smelter made $ae_out red dye, expected 12"
[ "$ae_in_left" = 0 ] && [ "$ae_clay" = 0 ] && [ "$ae_egg" = 0 ] \
    || fail "the smelter kept inputs: beetroot $ae_in_left clay $ae_clay egg $ae_egg"
[ "$ae_after" = 62400 ] || fail "the craft left $ae_after FE, expected 62400 (64000 minus the recipe's 1600)"
# Control: the same inputs in a second smelter with no energy stay there.
ctl container 62 100 2 minecraft:beetroot 1 >/dev/null
ctl container 62 100 2 minecraft:clay_ball 3 >/dev/null
ctl container 62 100 2 minecraft:egg 6 >/dev/null
ctl wait 120
ae_control_out=$(count 62 100 2 minecraft:red_dye)
ae_control_in=$(count 62 100 2 minecraft:beetroot)
echo "  no-energy control after 120 ticks: red dye $ae_control_out, beetroot $ae_control_in"
[ "$ae_control_out" = 0 ] || fail "the unpowered control smelter crafted $ae_control_out red dye"
[ "$ae_control_in" = 1 ] || fail "the unpowered control smelter consumed its inputs (beetroot $ae_control_in)"
# The rig's frame in the same e2e leg (read-open, then deleted).
ctl command "execute in minecraft:the_end run tp @s 61.5 100 4.5" >/dev/null
ctl wait 3
ctl look-at block 60 100 2 >/dev/null
ctl wait 2
ctl screenshot "$SHOTDIR/alloy-ae.png" >/dev/null
echo "  alloy screenshot: $SHOTDIR/alloy-ae.png"

echo "== AF: the alloy ingots smelt from their carried recipes and feed the conduit recipe =="
# Every carried alloy_smelting recipe that produces an ingot, one smelter each:
# the inputs go in through `ctl container`, 64,000 FE through the ENERGY
# capability, and the output, the consumed inputs and the exact FE spend are
# parsed back. The last rig proves the conduit recipe's ingredients end to end:
# the conductive alloy the smelter made is carried by an item conduit into a
# chest, taken from the chest menu, and crafted into an item conduit.
alloy_smelt() { # X Z IN1 N1 IN2 N2 IN3 N3 OUT WANT ENERGY
    local x=$1 z=$2 i1=$3 n1=$4 i2=$5 n2=$6 i3=$7 n3=$8 out=$9 want=${10} spend=${11}
    block_at "$x" "$z" enderio:alloy_smelter
    ctl wait 4
    ctl container "$x" 100 "$z" "$i1" "$n1" >/dev/null
    if [ -n "$i2" ]; then ctl container "$x" 100 "$z" "$i2" "$n2" >/dev/null; fi
    if [ -n "$i3" ]; then ctl container "$x" 100 "$z" "$i3" "$n3" >/dev/null; fi
    ctl wait 2
    say "enderio energy $x 100 $z push up 64000"
    ctl wait 2
    local made=0
    for _ in $(seq 1 160); do
        ctl wait 5
        made=$(count "$x" 100 "$z" "$out")
        if [ "$made" -ge "$want" ]; then break; fi
    done
    local l1 l2=0 l3=0 stored
    l1=$(count "$x" 100 "$z" "$i1")
    if [ -n "$i2" ]; then l2=$(count "$x" 100 "$z" "$i2"); fi
    if [ -n "$i3" ]; then l3=$(count "$x" 100 "$z" "$i3"); fi
    stored=$(alloy_energy "$x" 100 "$z")
    echo "  $out: made $made (want $want), left $i1=$l1 $i2=$l2 $i3=$l3, energy $stored (want $((64000 - spend)))"
    [ "$made" = "$want" ] || fail "the alloy smelter made $made $out, expected $want"
    [ "$l1" = 0 ] && [ "$l2" = 0 ] && [ "$l3" = 0 ] || fail "$out kept inputs ($l1/$l2/$l3)"
    [ "$stored" = "$((64000 - spend))" ] \
        || fail "$out spent $((64000 - stored)) FE, expected exactly $spend"
}
alloy_smelt 60 4 minecraft:iron_ingot 1 minecraft:ender_pearl 1 "" 0 \
    enderio:pulsating_alloy_ingot 2 4800
alloy_smelt 62 4 minecraft:redstone 1 minecraft:copper_ingot 1 "" 0 \
    enderio:redstone_alloy_ingot 1 3200
alloy_smelt 64 4 minecraft:redstone 1 enderio:conductive_alloy_ingot 1 minecraft:gold_ingot 1 \
    enderio:energetic_alloy_ingot 2 4800
alloy_smelt 66 4 enderio:energetic_alloy_ingot 1 minecraft:ender_pearl 1 minecraft:glowstone_dust 1 \
    enderio:vibrant_alloy_ingot 2 5600
alloy_smelt 68 4 minecraft:soul_sand 1 minecraft:gold_ingot 1 "" 0 \
    enderio:soularium_ingot 1 5600
# The chain rig: smelter (74) - conduit (75) - chest (76).
block_at 74 4 enderio:alloy_smelter
block_at 75 4 enderio:conduit
block_at 76 4 minecraft:chest
ctl wait 5
ctl container 74 100 4 minecraft:iron_ingot 1 >/dev/null
ctl container 74 100 4 minecraft:copper_ingot 1 >/dev/null
ctl wait 2
say "enderio energy 74 100 4 push up 64000"
ctl wait 2
af_made=0
for _ in $(seq 1 160); do
    ctl wait 5
    af_made=$(count 74 100 4 enderio:conductive_alloy_ingot)
    if [ "$af_made" -ge 2 ]; then break; fi
done
af_energy=$(alloy_energy 74 100 4)
af_iron=$(count 74 100 4 minecraft:iron_ingot)
af_copper=$(count 74 100 4 minecraft:copper_ingot)
echo "  conductive alloy: made $af_made, inputs left iron $af_iron copper $af_copper, energy $af_energy"
[ "$af_made" = 2 ] || fail "the smelter made $af_made conductive alloy, expected 2"
[ "$af_iron" = 0 ] && [ "$af_copper" = 0 ] \
    || fail "the conductive craft kept inputs (iron $af_iron, copper $af_copper)"
[ "$af_energy" = 60800 ] || fail "the conductive craft left $af_energy FE, expected 60800 (64000 minus 3200)"
# The conduit carries the smelter's output into the chest: extract on the
# smelter side, insert on the chest side.
say "enderio config 75 100 4 west redstone always_active"
say "enderio config 75 100 4 east insert on"
af_chest=0
for _ in $(seq 1 40); do
    ctl wait 5
    af_chest=$(count 76 100 4 enderio:conductive_alloy_ingot)
    if [ "$af_chest" -ge 2 ]; then break; fi
done
say "enderio config 75 100 4 east insert off"
echo "  the conduit moved the made alloy into the chest: $af_chest"
[ "$af_chest" = 2 ] || fail "the conduit moved $af_chest conductive alloy into the chest, expected 2"
# From the chest menu into the hotbar: the real player path, no give.
ctl command "execute in minecraft:the_end run tp @s 76.5 100 5.5" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
ctl interact 76 100 4 >/dev/null
ctl wait 5
af_slot=$(ctl menu | jq -r '.slots[] | select(.stack.item == "enderio:conductive_alloy_ingot") | .slot' | head -1)
[ -n "$af_slot" ] || fail "the chest menu holds no conductive alloy: $(ctl menu | jq -c '.slots')"
ctl click-slot "$af_slot" >/dev/null
ctl wait 2
ctl click-slot 0 >/dev/null
ctl wait 2
ctl close
ctl wait 3
af_held=$(ctl inventory | jq -r '.counts["enderio:conductive_alloy_ingot"] // 0')
echo "  conductive alloy taken from the chest menu into hotbar slot 0: $af_held"
[ "$af_held" = 2 ] || fail "the player holds $af_held conductive alloy after the chest menu, expected 2"
ctl give enderio:pulsating_alloy_ingot 1 >/dev/null
ctl wait 3
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 70 100 6 item_conduit_alloy \
    || fail "the item_conduit recipe did not craft x8 with the smelted alloy"
# The rig's frame in the same e2e leg (read-open, then deleted).
ctl command "execute in minecraft:the_end run tp @s 75.5 100 5.5" >/dev/null
ctl wait 3
ctl look-at block 75 100 4 >/dev/null
ctl wait 2
ctl screenshot "$SHOTDIR/alloy-af.png" >/dev/null
echo "  alloy chain screenshot: $SHOTDIR/alloy-af.png"

echo "== AG: the alloy smelter's menu opens, feeds its slots and shows the craft =="
# The smelter at (80,8): a right click opens its menu, whose five machine
# slots are menu slots 300..304 (inputs 0..2, output 3, capacitor 4) followed by
# the player's 36. An iron and a copper ingot are clicked in from the inventory,
# 64,000 FE is pushed through the ENERGY capability, and the output slot is
# asserted (2 conductive alloy after exactly 3,200 FE), then clicked into the
# player's inventory. The data-slot arrow is drawn on the screen and read from
# the mid-craft frame.
block_at 80 8 enderio:alloy_smelter
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 80.5 100 6.5" >/dev/null
ctl wait 4
ctl look-at block 80 100 8 >/dev/null
ctl wait 3
ctl give minecraft:iron_ingot 1 >/dev/null || fail "the iron ingot was not given: $(ctl inventory | jq -c '.counts')"
ctl give minecraft:copper_ingot 1 >/dev/null || fail "the copper ingot was not given: $(ctl inventory | jq -c '.counts')"
ctl wait 3
ag_open=0
for ag_attempt in 1 2 3 4; do
    ag_interact=$(ctl interact 80 100 8 2>&1) || true
    ctl wait 10
    ag_screen=$(ctl screen 2>/dev/null) || ag_screen=""
    case "$ag_screen" in
        *"Alloy Smelter"* | *"alloy_smelter"*) ag_open=1; break ;;
    esac
    echo "  menu open attempt $ag_attempt missed: interact=${ag_interact:-no reply} screen=${ag_screen:-none}"
    ctl wait 10
done
[ "$ag_open" = 1 ] || fail "the alloy smelter menu did not open after 4 attempts"
ag_screen=$(ctl screen)
echo "  screen: $(jq -c '{screen, title, machine: [.slots[] | select(.slot >= 300) | {slot, item, count}], menu_slots: (.slots | length)}' <<<"$ag_screen")"
case "$ag_screen" in
    *"Alloy Smelter"* | *"alloy_smelter"*) ;;
    *) fail "the alloy smelter menu did not open with its title (screen: $ag_screen)" ;;
esac
ag_machine=$(jq '[.slots[] | select(.slot >= 300)] | length' <<<"$ag_screen")
ag_player=$(jq '[.slots[] | select(.slot < 300)] | length' <<<"$ag_screen")
echo "  menu slots: machine $ag_machine, player $ag_player"
[ "$ag_machine" = 5 ] || fail "the smelter menu has $ag_machine machine slots, expected 5 (3 inputs, output, capacitor)"
[ "$ag_player" = 36 ] || fail "the smelter menu has $ag_player player slots, expected 36"
ag_slot_of() { jq -r --arg i "$1" '[.slots[] | select(.item == $i)][0].slot // -1' <<<"$ag_screen"; }
ag_iron=$(ag_slot_of minecraft:iron_ingot)
ag_copper=$(ag_slot_of minecraft:copper_ingot)
[ "$ag_iron" != -1 ] && [ "$ag_copper" != -1 ] \
    || fail "the given ingots are not in the menu (iron $ag_iron, copper $ag_copper)"
ctl click-slot "$ag_iron" >/dev/null || fail "the iron slot $ag_iron did not click"
ctl wait 2
ctl click-slot 300 >/dev/null || fail "input slot 0 did not click"
ctl wait 2
ctl click-slot "$ag_copper" >/dev/null || fail "the copper slot $ag_copper did not click"
ctl wait 2
ctl click-slot 301 >/dev/null || fail "input slot 1 did not click"
ctl wait 2
echo "  inputs: $(ctl screen | jq -c '[.slots[] | select(.slot >= 300 and .slot <= 302) | {slot, item, count}]')"
say "enderio energy 80 100 8 push up 64000"
ctl wait 2
# A mid-craft frame while the arrow is partial (3,200 FE at 20 FE/t = 160 ticks).
ctl wait 40
ctl screenshot "$SHOTDIR/alloy-ag.png" >/dev/null
echo "  alloy menu screenshot: $SHOTDIR/alloy-ag.png"
ag_made=0
for _ in $(seq 1 120); do
    ctl wait 5
    ag_made=$(ctl screen | jq '[.slots[] | select(.slot == 303) | .count // 0] | add // 0')
    if [ "$ag_made" -ge 2 ]; then break; fi
done
ag_energy=$(alloy_energy 80 100 8)
echo "  menu output: conductive alloy $ag_made, energy $ag_energy"
[ "$ag_made" = 2 ] || fail "the smelter menu reads $ag_made conductive alloy, expected 2"
[ "$ag_energy" = 60800 ] || fail "the menu craft left $ag_energy FE, expected 60800 (64000 minus 3200)"
ag_empty=$(ctl screen | jq -r '[.slots[] | select(.slot < 300 and .item == null)][0].slot // -1')
[ "$ag_empty" != -1 ] || fail "no empty player slot to move the output into"
ctl click-slot 303 >/dev/null || fail "the output slot 303 did not click"
ctl wait 2
ctl click-slot "$ag_empty" >/dev/null || fail "the player slot $ag_empty did not click"
ctl wait 2
ag_moved=$(ctl screen | jq --argjson s "$ag_empty" '[.slots[] | select(.slot == $s) | .count] | add // 0')
echo "  conductive alloy in the player slot $ag_empty after the click: $ag_moved"
[ "$ag_moved" = 2 ] || fail "the output click put $ag_moved conductive alloy into the player slot, expected 2"
ctl close >/dev/null
ctl wait 3
ag_held=$(ctl inventory | jq -r '.counts["enderio:conductive_alloy_ingot"] // 0')
echo "  conductive alloy clicked from the output into the inventory: $ag_held"
[ "$ag_held" = 2 ] || fail "the player holds $ag_held conductive alloy after the menu click, expected 2"

echo "== AH: the SAG mill grinds from FE and its powdered coal feeds the dark steel recipe =="
# The SAG mill at (40,8) grinds coal (the carried sag_milling/coal recipe:
# 2,400 FE for the guaranteed 1 powdered coal plus two 10 % extras) from a
# pushed 64,000 FE buffer, then a stone (sag_milling/stone: one guaranteed
# cobblestone, no chance output, so the count is exact). Its ground powdered
# coal is carried by the item conduit at (41,8) into the alloy smelter at
# (42,8), which smelts the dark steel ingot recipe (iron + c:dusts/coal +
# c:obsidians -> 2, 3,200 FE). The mill at (44,8) holds the same coal with no
# energy as the control. Every reading is parsed: `ctl container` counts and
# the `/enderio energy` chat line.
block_at 40 8 enderio:sag_mill
block_at 42 8 enderio:alloy_smelter
block_at 41 8 enderio:conduit
block_at 44 8 enderio:sag_mill
ctl wait 5
case "$(state 40 100 8)" in
    enderio:sag_mill*facing=*) echo "  SAG mill state: $(state 40 100 8)" ;;
    *) fail "the SAG mill did not place at 40 100 8 ($(state 40 100 8))" ;;
esac
ah_idle=$(state 40 100 8)
case "$ah_idle" in
    enderio:sag_mill*facing=*powered=false*) echo "  SAG mill idle state: $ah_idle" ;;
    *) fail "the SAG mill reads '$ah_idle' idle, expected facing and powered=false" ;;
esac
ctl container 40 100 8 minecraft:coal 1 >/dev/null
ctl wait 2
ah_fed=$(ctl container 40 100 8 | jq -c '[.slots[] | select(. != null) | {item, count}]')
echo "  fed slots: $ah_fed"
say "enderio energy 40 100 8 push up 64000"
ctl wait 2
# The block's `powered` state mid-grind (upstream ProgressMachineBlock from
# isActive(): canAct && hasEnergy && the task host has a task).
ah_powered=""
for _ in $(seq 1 40); do
    ctl wait 1
    ah_now=$(state 40 100 8)
    case "$ah_now" in
        *powered=true*) ah_powered=$ah_now; break ;;
    esac
done
echo "  grinding state: ${ah_powered:-unread}"
[ -n "$ah_powered" ] || fail "the SAG mill never read powered=true while grinding from 64,000 FE"
# The active front, in the same leg: the front face is the north one.
ctl command "execute in minecraft:the_end run tp @s 40.5 100 10.5" >/dev/null
ctl wait 3
ctl look-at block 40 100 8 >/dev/null
ctl wait 2
ctl screenshot "$SHOTDIR/sag-ah-active.png" >/dev/null
echo "  grinding screenshot: $SHOTDIR/sag-ah-active.png"
ah_powder=0
for _ in $(seq 1 160); do
    ctl wait 5
    ah_powder=$(count 40 100 8 enderio:powdered_coal)
    if [ "$ah_powder" -ge 1 ]; then break; fi
done
ah_energy=$(alloy_energy 40 100 8)
ah_coal=$(count 40 100 8 minecraft:coal)
echo "  ground: powdered coal $ah_powder; energy 64000 -> $ah_energy; coal left $ah_coal"
[ "$ah_powder" -ge 1 ] || fail "the SAG mill ground no powdered coal from a coal"
[ "$ah_coal" = 0 ] || fail "the SAG mill kept its coal ($ah_coal left)"
[ "$ah_energy" = 61600 ] || fail "the grind left $ah_energy FE, expected 61600 (64000 minus the recipe's 2400)"
ah_after=$(state 40 100 8)
case "$ah_after" in
    *powered=false*) echo "  state after the craft: $ah_after" ;;
    *) fail "the SAG mill reads '$ah_after' after its coal craft, expected powered=false" ;;
esac
if [ "$SELFTEST" = 1 ]; then
    [ -n "$ah_powered" ] && fail "SELFTEST: the SAG mill read powered=true while grinding, so the check is alive (selftest, must fail)"
fi
# The dark steel chain: feed the smelter its other two ingredients, then let
# the conduit carry the ground powdered coal over before powering it.
ctl container 42 100 8 minecraft:iron_ingot 1 >/dev/null
ctl container 42 100 8 minecraft:obsidian 1 >/dev/null
say "enderio config 41 100 8 west redstone always_active"
say "enderio config 41 100 8 east insert on"
say "enderio config 41 100 8 east extract off"
ctl wait 2
ah_carried=0
for _ in $(seq 1 40); do
    ctl wait 5
    ah_carried=$(count 42 100 8 enderio:powdered_coal)
    if [ "$ah_carried" -ge 1 ]; then break; fi
done
echo "  powdered coal carried into the smelter: $ah_carried"
[ "$ah_carried" -ge 1 ] || fail "the conduit carried no powdered coal into the smelter"
say "enderio energy 42 100 8 push up 64000"
ctl wait 2
ah_dark=0
for _ in $(seq 1 200); do
    ctl wait 5
    ah_dark=$(count 42 100 8 enderio:dark_steel_ingot)
    if [ "$ah_dark" -ge 2 ]; then break; fi
done
ah_smelter_energy=$(alloy_energy 42 100 8)
ah_iron=$(count 42 100 8 minecraft:iron_ingot)
ah_obsidian=$(count 42 100 8 minecraft:obsidian)
echo "  dark steel $ah_dark; smelter energy $ah_smelter_energy; iron $ah_iron obsidian $ah_obsidian"
[ "$ah_dark" = 2 ] || fail "the dark steel recipe made $ah_dark ingots, expected 2"
[ "$ah_smelter_energy" = 60800 ] || fail "the dark steel craft left $ah_smelter_energy FE, expected 60800 (64000 minus 3200)"
[ "$ah_iron" = 0 ] && [ "$ah_obsidian" = 0 ] \
    || fail "the dark steel craft kept inputs (iron $ah_iron, obsidian $ah_obsidian)"
# The stone recipe on the same mill: one guaranteed cobblestone, no chance
# outputs. The conduit stops inserting first so the output stays in the mill.
say "enderio config 41 100 8 east insert off"
ctl container 40 100 8 minecraft:stone 1 >/dev/null
ctl wait 2
ah_cobble=0
for _ in $(seq 1 160); do
    ctl wait 5
    ah_cobble=$(count 40 100 8 minecraft:cobblestone)
    if [ "$ah_cobble" -ge 1 ]; then break; fi
done
ah_energy2=$(alloy_energy 40 100 8)
echo "  stone ground: cobblestone $ah_cobble; energy $ah_energy -> $ah_energy2"
[ "$ah_cobble" = 1 ] || fail "the SAG mill made $ah_cobble cobblestone from one stone, expected exactly 1"
[ "$ah_energy2" = 59200 ] || fail "the stone grind left $ah_energy2 FE, expected 59200 (61600 minus 2400)"
# No input left, energy still in the buffer: the task host has no task.
ah_noinput=$(state 40 100 8)
case "$ah_noinput" in
    *powered=false*) echo "  state with no input: $ah_noinput" ;;
    *) fail "the SAG mill reads '$ah_noinput' with no input, expected powered=false" ;;
esac
# Control: the same coal in a mill with no energy stays there.
ctl container 44 100 8 minecraft:coal 1 >/dev/null
ctl wait 140
ah_control_out=$(count 44 100 8 enderio:powdered_coal)
ah_control_in=$(count 44 100 8 minecraft:coal)
echo "  no-energy control after 140 ticks: powdered coal $ah_control_out, coal $ah_control_in"
[ "$ah_control_out" = 0 ] || fail "the unpowered control mill ground $ah_control_out powdered coal"
[ "$ah_control_in" = 1 ] || fail "the unpowered control mill consumed its coal ($ah_control_in left)"
ah_control=$(state 44 100 8)
case "$ah_control" in
    *powered=false*) echo "  no-energy control state: $ah_control" ;;
    *) fail "the no-energy SAG mill reads '$ah_control', expected powered=false" ;;
esac
# The rig's frame in the same e2e leg (read-open, then deleted).
ctl command "execute in minecraft:the_end run tp @s 40.5 100 10.5" >/dev/null
ctl wait 3
ctl look-at block 40 100 8 >/dev/null
ctl wait 2
ctl screenshot "$SHOTDIR/sag-ah.png" >/dev/null
echo "  SAG screenshot: $SHOTDIR/sag-ah.png"

echo "== AI: the SAG mill's menu opens, feeds its input and shows the grind =="
# The mill at (56,8): a right click opens its menu, whose five machine slots
# are menu slots 300..304 (input 0, outputs 1..4) followed by the player's 36.
# A coal is clicked in from the inventory, 64,000 FE is pushed through the
# ENERGY capability, and the output slot is asserted (the guaranteed powdered
# coal after exactly 2,400 FE) with the mid-craft progress bar read from the
# frame, then clicked into the player's inventory.
block_at 56 8 enderio:sag_mill
ctl wait 4
# Stand on the arena floor (z -8..8): at z 10.5 the player falls out of reach.
ctl command "execute in minecraft:the_end run tp @s 56.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 56 100 8 >/dev/null
ctl wait 3
ctl give minecraft:coal 1 >/dev/null || fail "the coal was not given: $(ctl inventory | jq -c '.counts')"
ctl wait 3
ai_open=0
for ai_attempt in 1 2 3 4; do
    ai_interact=$(ctl interact 56 100 8 2>&1) || true
    ctl wait 10
    ai_screen=$(ctl screen 2>/dev/null) || ai_screen=""
    case "$ai_screen" in
        *"SAG Mill"* | *"sag_mill"*) ai_open=1; break ;;
    esac
    echo "  menu open attempt $ai_attempt missed: interact=${ai_interact:-no reply} screen=${ai_screen:-none}"
    ctl wait 10
done
[ "$ai_open" = 1 ] || fail "the SAG mill menu did not open after 4 attempts"
ai_screen=$(ctl screen)
echo "  screen: $(jq -c '{screen, title, machine: [.slots[] | select(.slot >= 300) | {slot, item, count}], menu_slots: (.slots | length)}' <<<"$ai_screen")"
case "$ai_screen" in
    *"SAG Mill"* | *"sag_mill"*) ;;
    *) fail "the SAG mill menu did not open with its title (screen: $ai_screen)" ;;
esac
ai_machine=$(jq '[.slots[] | select(.slot >= 300)] | length' <<<"$ai_screen")
ai_player=$(jq '[.slots[] | select(.slot < 300)] | length' <<<"$ai_screen")
echo "  menu slots: machine $ai_machine, player $ai_player"
[ "$ai_machine" = 7 ] || fail "the SAG mill menu has $ai_machine machine slots, expected 7 (input, four outputs, grinding ball, capacitor)"
[ "$ai_player" = 36 ] || fail "the SAG mill menu has $ai_player player slots, expected 36"
ai_slot_of() { jq -r --arg i "$1" '[.slots[] | select(.item == $i)][0].slot // -1' <<<"$ai_screen"; }
ai_coal=$(ai_slot_of minecraft:coal)
[ "$ai_coal" != -1 ] || fail "the given coal is not in the menu"
ctl click-slot "$ai_coal" >/dev/null || fail "the coal slot $ai_coal did not click"
ctl wait 2
ctl click-slot 300 >/dev/null || fail "input slot 0 did not click"
ctl wait 2
echo "  input: $(ctl screen | jq -c '[.slots[] | select(.slot == 300) | {slot, item, count}]')"
say "enderio energy 56 100 8 push up 64000"
ctl wait 2
# A mid-craft frame while the bar is partial (2,400 FE at 20 FE/t = 120 ticks).
ctl wait 30
ctl screenshot "$SHOTDIR/sag-ai.png" >/dev/null
echo "  SAG menu screenshot: $SHOTDIR/sag-ai.png"
ai_powder=0
for _ in $(seq 1 120); do
    ctl wait 5
    ai_powder=$(ctl screen | jq '[.slots[] | select(.slot >= 301 and .slot <= 304) | select(.item == "enderio:powdered_coal") | .count // 0] | add // 0')
    if [ "$ai_powder" -ge 1 ]; then break; fi
done
ai_energy=$(alloy_energy 56 100 8)
ai_left=$(ctl screen | jq '[.slots[] | select(.slot == 300) | .count // 0] | add // 0')
echo "  menu output: powdered coal $ai_powder, energy 64000 -> $ai_energy, input left $ai_left"
[ "$ai_powder" -ge 1 ] || fail "the SAG mill menu read no powdered coal from a coal"
[ "$ai_left" = 0 ] || fail "the SAG mill kept its coal ($ai_left left)"
[ "$ai_energy" = 61600 ] || fail "the menu grind left $ai_energy FE, expected 61600 (64000 minus 2400)"
ai_out=$(ctl screen | jq -r '[.slots[] | select(.slot >= 301 and .slot <= 304 and .item == "enderio:powdered_coal")][0].slot // -1')
ai_empty=$(ctl screen | jq -r '[.slots[] | select(.slot < 300 and .item == null)][0].slot // -1')
[ "$ai_out" != -1 ] && [ "$ai_empty" != -1 ] \
    || fail "no powdered-coal output or empty player slot to click (out $ai_out, empty $ai_empty)"
ctl click-slot "$ai_out" >/dev/null || fail "the output slot $ai_out did not click"
ctl wait 2
ctl click-slot "$ai_empty" >/dev/null || fail "the player slot $ai_empty did not click"
ctl wait 2
ai_moved=$(ctl screen | jq --argjson s "$ai_empty" '[.slots[] | select(.slot == $s) | .count] | add // 0')
echo "  powdered coal in the player slot $ai_empty after the click: $ai_moved"
[ "$ai_moved" = "$ai_powder" ] \
    || fail "the output click put $ai_moved powdered coal into the player slot, expected $ai_powder"
ctl close >/dev/null
ctl wait 3
ai_held=$(ctl inventory | jq -r '.counts["enderio:powdered_coal"] // 0')
echo "  powdered coal clicked from the output into the inventory: $ai_held"
[ "$ai_held" = "$ai_powder" ] \
    || fail "the player holds $ai_held powdered coal after the menu click, expected $ai_powder"
if [ "$SELFTEST" = 1 ]; then
    [ "$ai_powder" -ge 1 ] && fail "SELFTEST: the SAG mill menu read $ai_powder powdered coal, so the check is alive (selftest, must fail)"
fi

echo "== AJ: a grinding ball scales the cost, the chances and wears by the craft =="
# The mill at (64,8) gets a dark steel grinding ball (crafted first, below).
# Upstream claims the ball at a craft's END (consumeInputs), so the first
# coal grind spends the plain 2,400 FE and loads the ball, and only the
# second spends 2,400 x 0.7 = exactly 1,680; the ball then wears by what it
# saves. The mill at (68,8) with no ball spends the plain 2,400. Six sugar
# canes then prove the 2.0 bonus multiplier: sugar's two 0.5-chance outputs
# read 0.5 x 2.0 = 1.0, so every craft yields at least the 4 guaranteed
# sugar.
block_at 64 8 enderio:sag_mill
block_at 68 8 enderio:sag_mill
ctl wait 5
for ball in conductive_alloy end_steel energetic_alloy pulsating_alloy redstone_alloy soularium vibrant_alloy dark_steel; do
    python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -6 "ball_$ball" \
        || fail "the $ball grinding ball recipe did not craft x24 with ingredients consumed"
done
# The crafted dark steel balls (the last case) are in the inventory: click
# them into the mill's ball slot (machine slot 5 = menu slot 305).
ctl command "execute in minecraft:the_end run tp @s 64.5 100 6.5" >/dev/null
ctl wait 4
ctl look-at block 64 100 8 >/dev/null
ctl wait 3
open_machine 64 100 8 || fail "the SAG mill menu at 64 100 8 did not open after 4 attempts"
aj_screen=$(ctl screen)
aj_ball_slot=$(jq -r '[.slots[] | select(.item == "enderio:dark_steel_grinding_ball")][0].slot // -1' <<<"$aj_screen")
[ "$aj_ball_slot" != -1 ] \
    || fail "the crafted dark steel ball is not in the menu: $(jq -c '[.slots[] | select(.item != null) | {slot, item, count}]' <<<"$aj_screen")"
ctl click-slot "$aj_ball_slot" >/dev/null || fail "the ball slot $aj_ball_slot did not click"
ctl wait 2
ctl click-slot 305 >/dev/null || fail "the grinding-ball slot 305 did not click"
ctl wait 2
aj_loaded=$(ctl screen | jq '[.slots[] | select(.slot == 305) | .count // 0] | add // 0')
echo "  grinding balls clicked into slot 305: $aj_loaded"
[ "$aj_loaded" = 24 ] || fail "the ball slot holds $aj_loaded balls after the click, expected the crafted 24"
ctl close >/dev/null
ctl wait 3
say "enderio energy 64 100 8 push up 64000"
ctl wait 2
# First coal grind: the plain cost, and the ball is claimed at its end.
ctl container 64 100 8 minecraft:coal 1 >/dev/null
ctl wait 2
aj_first=0
for _ in $(seq 1 160); do
    ctl wait 5
    aj_first=$(count 64 100 8 enderio:powdered_coal)
    if [ "$aj_first" -ge 1 ]; then break; fi
done
aj_energy=$(alloy_energy 64 100 8)
aj_ball_left=$(count 64 100 8 enderio:dark_steel_grinding_ball)
echo "  first grind (ball claimed at its end): powdered coal $aj_first; energy 64000 -> $aj_energy; balls left $aj_ball_left"
[ "$aj_first" -ge 1 ] || fail "the first SAG grind made no powdered coal"
[ "$aj_energy" = 61600 ] || fail "the first grind left $aj_energy FE, expected 61600 (the ball is claimed at the craft's end)"
[ "$aj_ball_left" = 23 ] || fail "the ball slot holds $aj_ball_left after one craft, expected 23 (one claimed)"
# Second coal grind: the loaded ball's 0.7 power use, and the ball wears.
ctl container 64 100 8 minecraft:coal 1 >/dev/null
ctl wait 2
aj_second=0
for _ in $(seq 1 160); do
    ctl wait 5
    aj_second=$(count 64 100 8 enderio:powdered_coal)
    if [ "$aj_second" -gt "$aj_first" ]; then break; fi
done
aj_energy2=$(alloy_energy 64 100 8)
echo "  second grind with the ball: powdered coal $aj_second; energy 61600 -> $aj_energy2"
[ "$aj_second" -gt "$aj_first" ] || fail "the second (balled) grind made no powdered coal"
[ "$aj_energy2" = 59920 ] || fail "the balled grind left $aj_energy2 FE, expected 59920 (61600 minus 2400 x 0.7)"
say "enderio info 64 100 8"
ctl wait 4
aj_machine=$(ctl messages 40 | jq -r '.chat[]' | grep -m1 '^Machine: ' || true)
aj_ball_line=$(ctl messages 40 | jq -r '.chat[]' | grep -m1 '^Grinding ball: ' || true)
echo "  $aj_machine"
echo "  $aj_ball_line"
[ "$aj_machine" = "Machine: enderio:sag_mill" ] || fail "the info machine line is '$aj_machine'"
[ "$aj_ball_line" = "Grinding ball: enderio:dark_steel_grinding_ball worn 1680/125000 (123320 FE left)" ] \
    || fail "the info ball line is '$aj_ball_line', expected the one-craft wear"
# The same menu frame with the ball in its slot (read-open, then deleted).
ctl look-at block 64 100 8 >/dev/null
ctl wait 3
open_machine 64 100 8 || fail "the SAG mill menu at 64 100 8 did not reopen for its frame"
ctl wait 5
# The grinding-ball durability widget (0.2.35): upstream's GrindingBallWidget
# at (142, 39), 4 x 16, filled top-down from the saved wear. The frame's panel
# origin comes from the GUI size; the mouse is parked in the panel's empty
# corner first so no slot tooltip covers the bar.
aj_ui=$(ctl ui)
aj_w=$(jq -r '.gui_size[0] | floor' <<<"$aj_ui")
aj_h=$(jq -r '.gui_size[1] | floor' <<<"$aj_ui")
case "$aj_w$aj_h" in '' | *[!0-9]*) fail "no GUI size to place the ball widget: $aj_ui" ;; esac
AJX=$(( (aj_w - 176) / 2 ))
AJY=$(( (aj_h - 208) / 2 ))
echo "  panel origin: $AJX,$AJY"
ctl click-at $((AJX + 2)) $((AJY + 2)) >/dev/null
ctl wait 3
ctl screenshot "$SHOTDIR/sag-aj.png" >/dev/null
echo "  SAG ball screenshot: $SHOTDIR/sag-aj.png"
# 1,680 of 125,000 worn is 98.656 % left, so ceil(16 x 0.01344) = 1 row is
# clipped: 15 of the 16 rows are filled, starting at row 1.
aj_bar=$(bar_rows "$SHOTDIR/sag-aj.png" "$aj_w" "$aj_h" $((AJX + 142)) $((AJY + 39)) 4 16)
echo "  ball bar: $aj_bar"
case "$aj_bar" in
    "rows=15 top=1 scale="*) ;;
    *) fail "the ball widget reads '$aj_bar', expected 15 filled rows from row 1 (98.656 % left)" ;;
esac
ctl close >/dev/null
ctl wait 3
# No-ball control: the plain recipe cost.
ctl container 68 100 8 minecraft:coal 1 >/dev/null
ctl wait 2
say "enderio energy 68 100 8 push up 64000"
ctl wait 2
aj_control=0
for _ in $(seq 1 160); do
    ctl wait 5
    aj_control=$(count 68 100 8 enderio:powdered_coal)
    if [ "$aj_control" -ge 1 ]; then break; fi
done
aj_plain=$(alloy_energy 68 100 8)
echo "  no-ball control: powdered coal $aj_control; energy 64000 -> $aj_plain"
[ "$aj_control" -ge 1 ] || fail "the no-ball control mill ground nothing"
[ "$aj_plain" = 61600 ] || fail "the no-ball grind left $aj_plain FE, expected 61600 (64000 minus 2400)"
# The differential frame: the same screen on the no-ball mill draws an empty
# bar (every row clear of the fill colour).
ctl command "execute in minecraft:the_end run tp @s 68.5 100 6.5" >/dev/null
ctl wait 3
ctl look-at block 68 100 8 >/dev/null
ctl wait 3
open_machine 68 100 8 || fail "the no-ball SAG mill menu at 68 100 8 did not open"
ctl wait 5
ctl click-at $((AJX + 2)) $((AJY + 2)) >/dev/null
ctl wait 3
ctl screenshot "$SHOTDIR/sag-aj-noball.png" >/dev/null
echo "  SAG no-ball screenshot: $SHOTDIR/sag-aj-noball.png"
aj_noball=$(bar_rows "$SHOTDIR/sag-aj-noball.png" "$aj_w" "$aj_h" $((AJX + 142)) $((AJY + 39)) 4 16)
echo "  no-ball bar: $aj_noball"
case "$aj_noball" in
    "rows=0 top=-1 scale="*) ;;
    *) fail "the no-ball ball widget reads '$aj_noball', expected an empty bar" ;;
esac
ctl close >/dev/null
ctl wait 3
# The chance multiplier: each balled sugar cane craft costs the same 1,680 FE
# and yields at least 4 sugar (1 guaranteed + 1 + 2 at 0.5 x 2.0).
aj_sugar=0
for i in 1 2 3 4 5 6; do
    aj_before=$aj_sugar
    ctl container 64 100 8 minecraft:sugar_cane 1 >/dev/null
    ctl wait 2
    for _ in $(seq 1 160); do
        ctl wait 5
        aj_sugar=$(count 64 100 8 minecraft:sugar)
        if [ "$aj_sugar" -ge $((aj_before + 4)) ]; then break; fi
    done
    echo "  sugar after craft $i: $aj_sugar (was $aj_before, >= $((aj_before + 4)))"
    [ "$aj_sugar" -ge $((aj_before + 4)) ] \
        || fail "craft $i yielded $((aj_sugar - aj_before)) sugar, below the 4 the 2.0 chance multiplier guarantees"
done
aj_energy_after=$(alloy_energy 64 100 8)
echo "  energy after six balled sugar crafts: $aj_energy_after"
[ "$aj_energy_after" = 49840 ] || fail "the sugar crafts left $aj_energy_after FE, expected 49840 (59920 minus 6 x 1680)"
say "enderio info 64 100 8"
ctl wait 4
aj_worn=$(ctl messages 40 | jq -r '.chat[]' | grep -m1 '^Grinding ball: ' || true)
echo "  $aj_worn"
[ "$aj_worn" = "Grinding ball: enderio:dark_steel_grinding_ball worn 11760/125000 (113240 FE left)" ] \
    || fail "the ball's wear after seven crafts is '$aj_worn', expected 7 x 1680"
# The inversion moved from the ball-slot count to the bar (0.2.35): the widget's
# own frame assertion is the one that must be alive.
if [ "$SELFTEST" = 1 ]; then
    case "$aj_bar" in
        "rows=15 top=1 scale="*) fail "SELFTEST: the ball widget drew 15 rows from row 1 with a ball loaded, so the check is alive (selftest, must fail)" ;;
    esac
fi

echo "== AK: the Stirling generator burns coal into the bank beside it =="
# The generator at (72,8) pushes its 40 FE/t burn into the bank at (73,8):
# one coal's 1,600 furnace ticks burn for floor(1600 x 0.375 x 0.8) = 480
# ticks, so the bank ends at exactly 480 x 40 = 19,200 FE; the generator at
# (76,8) with no fuel makes nothing in the same time (control). Every reading
# is parsed: the bank's `/enderio energy` chat line.
block_at 72 8 enderio:stirling_generator
block_at 73 8 enderio:basic_capacitor_bank
block_at 76 8 enderio:stirling_generator
block_at 77 8 enderio:basic_capacitor_bank
ctl wait 5
case "$(state 72 100 8)" in
    enderio:stirling_generator*facing=*) echo "  Stirling generator state: $(state 72 100 8)" ;;
    *) fail "the Stirling generator did not place at 72 100 8 ($(state 72 100 8))" ;;
esac
ak_start=$(alloy_energy 73 100 8)
echo "  bank before: ${ak_start:-unread} FE"
[ -n "$ak_start" ] || fail "the bank at 73 100 8 answered no energy line"
[ "$ak_start" = 0 ] || fail "the bank began with $ak_start FE"
ctl container 72 100 8 minecraft:coal 1 >/dev/null
ak_mid=$(alloy_energy 73 100 8)
ctl wait 100
ak_mid2=$(alloy_energy 73 100 8)
echo "  bank after ignition: ${ak_mid:-unread} FE, 100 ticks later: ${ak_mid2:-unread} FE"
[ -n "$ak_mid" ] && [ -n "$ak_mid2" ] || fail "the bank's energy line did not parse ($ak_mid, $ak_mid2)"
[ $((ak_mid2 - ak_mid)) -gt 0 ] || fail "the generator made no FE in 100 ticks"
[ $(( (ak_mid2 - ak_mid) % 40 )) = 0 ] \
    || fail "the bank rose by $((ak_mid2 - ak_mid)) FE, not a multiple of the 40 per tick"
# The coal's 480 ticks are over: the bank holds exactly 480 x 40, the fuel
# slot is empty (the coal was consumed at ignition) and the generator's own
# buffer is empty (everything is pushed out).
ctl wait 520
ak_total=$(alloy_energy 73 100 8)
ak_buffer=$(alloy_energy 72 100 8)
ak_control=$(alloy_energy 77 100 8)
ak_coal=$(count 72 100 8 minecraft:coal)
echo "  bank after one coal: ${ak_total:-unread} FE; generator buffer: ${ak_buffer:-unread}; coal left: $ak_coal; no-fuel control bank: ${ak_control:-unread}"
[ -n "$ak_total" ] && [ -n "$ak_buffer" ] && [ -n "$ak_control" ] \
    || fail "an energy line did not parse ($ak_total, $ak_buffer, $ak_control)"
[ "$ak_total" = 19200 ] || fail "one coal made $ak_total FE, expected 19200 (480 ticks x 40)"
[ "$ak_coal" = 0 ] || fail "the generator kept its coal ($ak_coal left)"
[ "$ak_buffer" = 0 ] || fail "the generator kept $ak_buffer FE instead of pushing it"
[ "$ak_control" = 0 ] || fail "the unfuelled generator made $ak_control FE"
ctl wait 100
ak_after=$(alloy_energy 73 100 8)
echo "  bank 100 ticks after the coal: ${ak_after:-unread} FE"
[ "$ak_after" = "$ak_total" ] || fail "the bank kept rising after the coal: $ak_after from $ak_total"
# The rig's frame in the same e2e leg (read-open, then deleted).
ctl command "execute in minecraft:the_end run tp @s 72.5 100 6.5" >/dev/null
ctl wait 3
ctl look-at block 72 100 8 >/dev/null
ctl wait 2
ctl screenshot "$SHOTDIR/stirling-ak.png" >/dev/null
echo "  Stirling screenshot: $SHOTDIR/stirling-ak.png"

echo "== AL: the Stirling generator's menu opens, takes coal and its burn data advances =="
# The generator at (80,8) pushes into the bank at (81,8). A right click opens
# its menu: two machine slots (fuel 300, capacitor 301) and the player's 36. A
# coal is
# clicked in from the inventory; /enderio info reads the burn data slots
# (burn ticks left / the fuel's duration) right after and 200 ticks later, so
# the advance is parsed. A second coal clicked in while the first burns stays
# in the fuel slot (upstream takes fuel only when idle). The bank beside it
# proves the burn, and the mid-burn frame shows the bottom-up widget.
block_at 80 8 enderio:stirling_generator
block_at 81 8 enderio:basic_capacitor_bank
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 80.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 80 100 8 >/dev/null
ctl wait 3
ctl give minecraft:coal 2 >/dev/null || fail "the coal was not given: $(ctl inventory | jq -c '.counts')"
ctl wait 3
al_open=0
for al_attempt in 1 2 3 4; do
    al_interact=$(ctl interact 80 100 8 2>&1) || true
    ctl wait 10
    al_screen=$(ctl screen 2>/dev/null) || al_screen=""
    case "$al_screen" in
        *"Stirling Generator"* | *"stirling_generator"*) al_open=1; break ;;
    esac
    echo "  menu open attempt $al_attempt missed: interact=${al_interact:-no reply} screen=${al_screen:-none}"
    ctl wait 10
done
[ "$al_open" = 1 ] || fail "the Stirling generator menu did not open after 4 attempts"
al_screen=$(ctl screen)
echo "  screen: $(jq -c '{screen, title, machine: [.slots[] | select(.slot >= 300) | {slot, item, count}], menu_slots: (.slots | length)}' <<<"$al_screen")"
al_machine=$(jq '[.slots[] | select(.slot >= 300)] | length' <<<"$al_screen")
al_player=$(jq '[.slots[] | select(.slot < 300)] | length' <<<"$al_screen")
echo "  menu slots: machine $al_machine, player $al_player"
[ "$al_machine" = 2 ] || fail "the Stirling menu has $al_machine machine slots, expected 2 (the fuel and the capacitor)"
[ "$al_player" = 36 ] || fail "the Stirling menu has $al_player player slots, expected 36"
al_slot_of() { jq -r --arg i "$1" '[.slots[] | select(.item == $i)][0].slot // -1' <<<"$al_screen"; }
al_coal=$(al_slot_of minecraft:coal)
[ "$al_coal" != -1 ] || fail "the given coal is not in the menu"
ctl click-slot "$al_coal" >/dev/null || fail "the coal slot $al_coal did not click"
ctl wait 2
ctl click-slot 300 >/dev/null || fail "the fuel slot 300 did not click"
ctl wait 2
# The burn data slots as /enderio info prints them: "<left>/<duration>".
stirling_burn() { # X Y Z -> burn ticks left / duration
    say "enderio info $1 $2 $3"
    ctl wait 2 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep -m1 '^Burn: ' \
        | sed -nE 's/^Burn: ([0-9]+)\/([0-9]+) ticks$/\1\/\2/p'
}
al_burn0=""
for _ in $(seq 1 20); do
    al_burn0=$(stirling_burn 80 100 8)
    case "$al_burn0" in
        [1-9]*/480) break ;;
    esac
    ctl wait 5
done
echo "  burn data right after the click: ${al_burn0:-unread}"
[ -n "$al_burn0" ] || fail "the generator printed no burn line"
al_time0=${al_burn0%%/*}
al_duration=${al_burn0##*/}
[ "$al_duration" = 480 ] || fail "the burn duration is $al_duration, expected a coal's 480"
[ "$al_time0" -gt 0 ] || fail "the coal did not ignite ($al_burn0)"
ctl wait 200
al_burn1=$(stirling_burn 80 100 8)
echo "  burn data 200 ticks later: ${al_burn1:-unread}"
[ -n "$al_burn1" ] || fail "the generator printed no burn line after 200 ticks"
al_time1=${al_burn1%%/*}
[ "${al_burn1##*/}" = 480 ] || fail "the duration changed mid-burn: $al_burn1"
[ "$al_time1" -lt "$al_time0" ] \
    || fail "the burn data slot did not advance: $al_time0 -> $al_time1"
# The mid-burn frame: the bottom-up widget is partially filled.
ctl screenshot "$SHOTDIR/stirling-al.png" >/dev/null
echo "  Stirling menu screenshot: $SHOTDIR/stirling-al.png"
# A second coal stays in the fuel slot while the first burns: the fuel slot
# reads it back through the menu.
al_coal2=$(ctl screen | jq -r '[.slots[] | select(.item == "minecraft:coal")][0].slot // -1')
[ "$al_coal2" != -1 ] || fail "the second coal is not in the menu"
ctl click-slot "$al_coal2" >/dev/null || fail "the second coal slot $al_coal2 did not click"
ctl wait 2
ctl click-slot 300 >/dev/null || fail "the fuel slot 300 did not click for the second coal"
ctl wait 2
al_fuel=$(ctl screen | jq -r '.slots[] | select(.slot == 300) | "\(.item) \(.count)"')
echo "  fuel slot while burning: ${al_fuel:-empty}"
[ "$al_fuel" = "minecraft:coal 1" ] \
    || fail "the fuel slot reads '${al_fuel:-empty}', expected the held coal while burning"
ctl close >/dev/null
ctl wait 3
ctl wait 100
al_bank=$(alloy_energy 81 100 8)
echo "  bank after the menu burn: ${al_bank:-unread} FE"
[ -n "$al_bank" ] || fail "the bank at 81 100 8 answered no energy line"
[ "$al_bank" -gt 0 ] || fail "the generator made no FE into the bank"
[ $((al_bank % 40)) = 0 ] || fail "the bank holds $al_bank FE, not a multiple of the 40 per tick"
if [ "$SELFTEST" = 1 ]; then
    [ "$al_time1" -lt "$al_time0" ] && fail "SELFTEST: the Stirling burn data advanced $al_time0 -> $al_time1, so the check is alive (selftest, must fail)"
fi

echo "== AM: the capacitor family scales the Stirling generator =="
# The generator at (84,8) pushes into the bank at (85,8). Upstream scales a
# machine by the capacitor in its slot: capacity 64,000 x level^2, generation
# 40 x level and fuel efficiency 80 + 20 x level. An octadic capacitor
# (level 3) clicked into menu slot 301 gives 576,000 FE capacity, 120 FE/t and
# 140 %, so one coal burns floor(1600 x 0.375 x 1.4) = 840 ticks and makes
# 840 x 120 = 100,800 FE - the un-capacitored AK control made exactly 19,200.
# The bank is then broken and a second coal fills the generator's own buffer,
# so the energy bar renders in the frame. Every reading is parsed:
# /enderio info's own lines, bounded by a chat marker.
block_at 84 8 enderio:stirling_generator
block_at 85 8 enderio:basic_capacitor_bank
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 84.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 84 100 8 >/dev/null
ctl wait 3
# am_field PREFIX X Y Z: the value after "<PREFIX>: " in /enderio info, read
# newest-first and bounded by a marker sent before the command.
# Client chat is a 100-message ring, newest-first: a message count saturates
# once full and repeated info lines make a text anchor ambiguous. A unique
# `/say` marker is the only reliable boundary, and it must actually be seen
# before any prefix line is accepted (otherwise an earlier leg's line leaks in).
am_field() { # PREFIX X Y Z
    local prefix=$1 x=$2 y=$3 z=$4
    local marker="AM-${x}-${y}-${z}-$(date +%s%N)" found=""
    say "say $marker"
    say "enderio info $x $y $z"
    for _ in $(seq 1 40); do
        ctl wait 1 >/dev/null
        found=$(ctl messages 100 | jq -r '.chat[]' \
            | awk -v m="$marker" -v p="^${prefix}: " \
                '$0 ~ m {seen=1; exit} $0 ~ p {found=$0} END { if (seen) print found }')
        if [ -n "$found" ]; then break; fi
    done
    [ -n "$found" ] \
        || fail "am_field $prefix $x $y $z: no fresh line after $marker; recent chat: $(ctl messages 12 | jq -c '.chat')"
    printf '%s' "${found#"$prefix": }"
}
am_give() { # ITEM COUNT
    ctl give "$1" "$2" >/dev/null || fail "the $1 was not given: $(ctl inventory | jq -c '.counts')"
    ctl wait 3
}
am_click_in() { # ITEM SLOT
    local from
    from=$(ctl screen | jq -r --arg i "$1" '[.slots[] | select(.item == $i)][0].slot // -1')
    [ "$from" != -1 ] || fail "the $1 is not in the menu"
    ctl click-slot "$from" >/dev/null || fail "the $1 slot $from did not click"
    ctl wait 2
    ctl click-slot "$2" >/dev/null || fail "the machine slot $2 did not click"
    ctl wait 2
}
am_open_menu() {
    local attempt reply screen_now
    for attempt in 1 2 3 4; do
        reply=$(ctl interact 84 100 8 2>&1) || true
        ctl wait 10
        screen_now=$(ctl screen 2>/dev/null) || screen_now=""
        case "$screen_now" in
            *"Stirling Generator"* | *"stirling_generator"*) return 0 ;;
        esac
        echo "  menu open attempt $attempt missed: interact=${reply:-no reply} screen=${screen_now:-none}"
        ctl wait 10
    done
    return 1
}
am_give enderio:octadic_capacitor 1
am_give minecraft:coal 1
am_open_menu || fail "the Stirling generator menu did not open for the capacitor"
am_screen=$(ctl screen)
am_machine=$(jq '[.slots[] | select(.slot >= 300)] | length' <<<"$am_screen")
echo "  menu machine slots: $am_machine"
[ "$am_machine" = 2 ] || fail "the Stirling menu has $am_machine machine slots, expected 2 (fuel + capacitor)"
am_click_in enderio:octadic_capacitor 301
am_installed=$(ctl screen | jq -r '.slots[] | select(.slot == 301) | "\(.item) \(.count)"')
echo "  capacitor slot 301: ${am_installed:-empty}"
[ "$am_installed" = "enderio:octadic_capacitor 1" ] \
    || fail "the capacitor slot reads '${am_installed:-empty}', expected the octadic capacitor"
am_capacity=$(am_field Energy 84 100 8)
am_generation=$(am_field Generating 84 100 8)
am_efficiency=$(am_field Efficiency 84 100 8)
echo "  with the octadic: capacity $am_capacity, generation $am_generation, efficiency $am_efficiency"
[ "$am_capacity" = "0/576000 FE" ] || fail "the octadic capacity is '$am_capacity', expected '0/576000 FE' (64,000 x 3^2, above the base 64,000)"
[ "$am_generation" = "120 FE/t" ] || fail "the octadic generation is '$am_generation', expected '120 FE/t' (40 x 3)"
[ "$am_efficiency" = "140%" ] || fail "the octadic efficiency is '$am_efficiency', expected '140%' (80 + 20 x 3)"
am_click_in minecraft:coal 300
am_burn=""
for _ in $(seq 1 20); do
    am_burn=$(am_field Burn 84 100 8)
    case "$am_burn" in
        [1-9]*/840\ ticks) break ;;
    esac
    ctl wait 5
done
echo "  burn data: ${am_burn:-unread}"
[ -n "$am_burn" ] || fail "the octadic generator printed no burn line"
[ "${am_burn##*/}" = "840 ticks" ] \
    || fail "the octadic burn duration is '${am_burn##*/}', expected '840 ticks' (the base 480 x 1.75 efficiency)"
ctl wait 900
am_bank=$(alloy_energy 85 100 8)
echo "  bank after one octadic coal: ${am_bank:-unread} FE (the un-capacitored AK control: 19200)"
[ -n "$am_bank" ] || fail "the bank at 85 100 8 answered no energy line"
[ "$am_bank" = 100800 ] || fail "one octadic coal made $am_bank FE, expected 100800 (840 ticks x 120)"
# The frame: with the bank gone, a second coal's energy stays in the buffer
# (100,800 of 576,000 = 17.5 %) and the energy bar renders.
ctl close >/dev/null
ctl wait 3
ctl command "execute in minecraft:the_end run setblock 85 100 8 minecraft:air" >/dev/null
ctl wait 3
am_give minecraft:coal 1
am_open_menu || fail "the Stirling generator menu did not reopen for the frame"
am_click_in minecraft:coal 300
ctl wait 860
am_buffer=$(am_field Energy 84 100 8)
echo "  buffer after the second octadic coal, no bank: ${am_buffer:-unread}"
[ "$am_buffer" = "100800/576000 FE" ] \
    || fail "the buffer reads '$am_buffer', expected '100800/576000 FE' (the energy bar's 17.5 %)"
ctl screenshot "$SHOTDIR/stirling-am.png" >/dev/null
echo "  Stirling capacitor screenshot: $SHOTDIR/stirling-am.png"
if [ "$SELFTEST" = 1 ]; then
    [ "$am_bank" = 100800 ] && fail "SELFTEST: the octadic Stirling made $am_bank FE, so the check is alive (selftest, must fail)"
fi

echo "== AO: the Stirling generator's redstone picker gates fuel intake =="
# The generator at (84,8) (AM's rig, cleared first) pushes into the bank at
# (85,8). Upstream MachineBlockEntity: `isRedstoneBlocked =
# !redstoneControl.isActive(hasNeighborSignal)`, and
# StirlingGeneratorBlockEntity.serverTick takes fuel only `if (canAct())` -
# a burn already going ignores redstone. The picker widget at (154, 6) on the
# screen cycles ALWAYS_ACTIVE -> ACTIVE_WITH_SIGNAL -> ACTIVE_WITHOUT_SIGNAL ->
# NEVER_ACTIVE -> ALWAYS_ACTIVE on a left click and the other way on a right
# one; the button id it sends is the mode to set, through screen_click ->
# menu_button.
ctl close >/dev/null 2>&1 || true
ctl command "execute in minecraft:the_end run setblock 84 100 8 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 85 100 8 minecraft:air" >/dev/null
block_at 84 8 enderio:stirling_generator
block_at 85 8 enderio:basic_capacitor_bank
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 84.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 84 100 8 >/dev/null
ctl wait 3
ao_open=0
for ao_attempt in 1 2 3 4; do
    ao_interact=$(ctl interact 84 100 8 2>&1) || true
    ctl wait 10
    ao_screen=$(ctl screen 2>/dev/null) || ao_screen=""
    case "$ao_screen" in
        *"Stirling Generator"* | *"stirling_generator"*) ao_open=1; break ;;
    esac
    echo "  menu open attempt $ao_attempt missed: interact=${ao_interact:-no reply} screen=${ao_screen:-none}"
    ctl wait 10
done
[ "$ao_open" = 1 ] || fail "the Stirling generator menu did not open for the picker"
ao_ui=$(ctl ui)
ao_w=$(jq -r '.gui_size[0] | floor' <<<"$ao_ui")
ao_h=$(jq -r '.gui_size[1] | floor' <<<"$ao_ui")
case "$ao_w$ao_h" in '' | *[!0-9]*) fail "no GUI size to place the picker: $ao_ui" ;; esac
AOX=$(( (ao_w - 176) / 2 ))
AOY=$(( (ao_h - 166) / 2 ))
echo "  panel origin: $AOX,$AOY"
ao_mode() { am_field Redstone 84 100 8; }
ao_press() { # RIGHT 0|1: the picker's centre, as the mouse would click it
    local x=$(( AOX + 154 + 8 )) y=$(( AOY + 6 + 8 ))
    if [ "$1" = 1 ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click on the picker did not send a menu button"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click on the picker did not send a menu button"
    fi
    ctl wait 6
}
ao_mode0=$(ao_mode)
echo "  mode at open: ${ao_mode0:-unread}"
[ "$ao_mode0" = always_active ] \
    || fail "the fresh generator's mode is '${ao_mode0:-unread}', expected always_active (upstream's machine default)"
# One right click: always_active -> never_active (the previous mode, wrapping).
ao_press 1
ao_mode1=$(ao_mode)
echo "  after one right click: ${ao_mode1:-unread}"
[ "$ao_mode1" = never_active ] || fail "the picker is '${ao_mode1:-unread}', expected never_active after one right click"
# A coal in the fuel slot: never_active must keep it from igniting at all.
ctl container 84 100 8 minecraft:coal 1 >/dev/null
ctl wait 5
ao_state0=$(state 84 100 8)
ao_bank0=$(alloy_energy 85 100 8)
echo "  never_active: state $ao_state0, bank ${ao_bank0:-unread}"
[ -n "$ao_bank0" ] || fail "the bank at 85 100 8 answered no energy line"
case "$ao_state0" in
    *powered=false*) ;;
    *) fail "the never_active generator reads '$ao_state0', expected powered=false" ;;
esac
ctl wait 100
ao_state1=$(state 84 100 8)
ao_bank1=$(alloy_energy 85 100 8)
ao_coal=$(count 84 100 8 minecraft:coal)
echo "  after 100 ticks: state $ao_state1, bank ${ao_bank1:-unread} FE, coal left ${ao_coal:-unread}"
[ -n "$ao_bank1" ] || fail "the bank at 85 100 8 answered no energy line after 100 ticks"
case "$ao_state1" in
    *powered=false*) ;;
    *) fail "the never_active generator reads '$ao_state1' after 100 ticks, expected powered=false" ;;
esac
[ "$ao_bank1" = "$ao_bank0" ] \
    || fail "the never_active generator made $((ao_bank1 - ao_bank0)) FE into the bank"
[ "$ao_coal" = 1 ] || fail "the never_active generator consumed its coal (${ao_coal:-unread} left)"
# One left click: never_active -> always_active (the next mode, wrapping).
ao_press 0
ao_mode2=$(ao_mode)
echo "  after one left click: ${ao_mode2:-unread}"
[ "$ao_mode2" = always_active ] || fail "the picker is '${ao_mode2:-unread}', expected always_active after one left click"
ao_state2=""
for _ in $(seq 1 40); do
    ctl wait 1
    ao_state2=$(state 84 100 8)
    case "$ao_state2" in
        *powered=true*) break ;;
    esac
done
echo "  after always_active: state ${ao_state2:-unread}"
case "$ao_state2" in
    *powered=true*) ;;
    *) fail "the always_active generator did not ignite ('${ao_state2:-unread}')" ;;
esac
ctl wait 50
ao_bank2=$(alloy_energy 85 100 8)
echo "  bank after always_active: ${ao_bank2:-unread} FE"
[ -n "$ao_bank2" ] || fail "the bank at 85 100 8 answered no energy line after always_active"
[ "$ao_bank2" -gt "$ao_bank1" ] \
    || fail "the always_active generator made no FE ($ao_bank1 -> $ao_bank2)"
# The picker's frame on the open screen, in the same leg.
ctl screenshot "$SHOTDIR/stirling-ao.png" >/dev/null
echo "  Stirling picker screenshot: $SHOTDIR/stirling-ao.png"
if [ "$SELFTEST" = 1 ]; then
    case "$ao_state1" in
        *powered=false*) fail "SELFTEST: the never_active Stirling generator read powered=false and made no FE, so the check is alive (selftest, must fail)" ;;
    esac
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5" >/dev/null

echo "== AP: the alloy smelter's mode widget gates smelting and alloying =="
# The smelter at (88,8): its mode widget sits at (154, 61) on the 176 x 208
# screen and cycles ALL -> ALLOYS -> FURNACE on a left click (upstream
# AlloySmelterModeWidget at (imageWidth - 6 - 16, 6 + 55); its canSmelt/
# canAlloy pair decides which recipe kinds the machine accepts). Clicked to
# ALLOYS first (canSmelt false), then a raw iron in input 0 and 64,000 FE
# pushed: the vanilla smelting recipe is refused - the output stays empty and
# the raw iron and the FE stay over 100 ticks; after one more click to FURNACE
# (canSmelt true) the same input smelts to exactly 1 minecraft:iron_ingot for
# the vanilla recipe's 1,500 FE.
ctl close >/dev/null 2>&1 || true
block_at 88 8 enderio:alloy_smelter
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 88.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 88 100 8 >/dev/null
ctl wait 3
ap_open=0
for ap_attempt in 1 2 3 4; do
    ap_interact=$(ctl interact 88 100 8 2>&1) || true
    ctl wait 10
    ap_screen=$(ctl screen 2>/dev/null) || ap_screen=""
    case "$ap_screen" in
        *"Alloy Smelter"* | *"alloy_smelter"*) ap_open=1; break ;;
    esac
    echo "  menu open attempt $ap_attempt missed: interact=${ap_interact:-no reply} screen=${ap_screen:-none}"
    ctl wait 10
done
[ "$ap_open" = 1 ] || fail "the alloy smelter menu did not open for the mode widget"
ap_ui=$(ctl ui)
ap_w=$(jq -r '.gui_size[0] | floor' <<<"$ap_ui")
ap_h=$(jq -r '.gui_size[1] | floor' <<<"$ap_ui")
case "$ap_w$ap_h" in '' | *[!0-9]*) fail "no GUI size to place the mode widget: $ap_ui" ;; esac
APX=$(( (ap_w - 176) / 2 ))
APY=$(( (ap_h - 208) / 2 ))
echo "  panel origin: $APX,$APY"
ap_mode() { am_field Mode 88 100 8; }
ap_press() { # RIGHT 0|1: the mode widget's centre, as the mouse would click it
    local x=$(( APX + 154 + 8 )) y=$(( APY + 61 + 8 ))
    if [ "$1" = 1 ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click on the mode widget did not send a menu button"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click on the mode widget did not send a menu button"
    fi
    ctl wait 6
}
ctl give minecraft:raw_iron 1 >/dev/null || fail "the raw iron was not given"
ctl wait 3
ap_mode0=$(ap_mode)
echo "  mode at open: ${ap_mode0:-unread}"
[ "$ap_mode0" = all ] || fail "the fresh smelter's mode is '${ap_mode0:-unread}', expected all (upstream's default)"
# One left click first: all -> alloys (canSmelt false, canAlloy true), before
# anything is loaded, so no earlier all-mode tick can have spent FE.
ap_press 0
ap_mode1=$(ap_mode)
echo "  after one left click: ${ap_mode1:-unread}"
[ "$ap_mode1" = alloys ] || fail "the mode widget is '${ap_mode1:-unread}', expected alloys after one left click"
ap_slot=-1
for _ in $(seq 1 10); do
    ap_slot=$(ctl screen | jq -r '[.slots[] | select(.item == "minecraft:raw_iron")][0].slot // -1')
    if [ "$ap_slot" != -1 ]; then break; fi
    ctl wait 2
done
[ "$ap_slot" != -1 ] || fail "the given raw iron is not in the menu"
ctl click-slot "$ap_slot" >/dev/null || fail "the raw iron slot $ap_slot did not click"
ctl wait 2
ctl click-slot 300 >/dev/null || fail "input slot 0 did not click"
ctl wait 2
say "enderio energy 88 100 8 push up 64000"
ctl wait 100
ap_input1=$(count 88 100 8 minecraft:raw_iron)
ap_output1=$(count 88 100 8 minecraft:iron_ingot)
ap_energy1=$(alloy_energy 88 100 8)
echo "  alloys mode after 100 ticks: raw iron ${ap_input1:-unread}, iron ingot ${ap_output1:-unread}, energy ${ap_energy1:-unread}"
[ "$ap_input1" = 1 ] || fail "the alloys-mode smelter consumed its raw iron (${ap_input1:-unread} left)"
[ "$ap_output1" = 0 ] || fail "the alloys-mode smelter made $ap_output1 iron ingot"
[ "$ap_energy1" = 64000 ] || fail "the alloys-mode smelter spent FE (${ap_energy1:-unread} left of 64000)"
# One more left click: alloys -> furnace (canSmelt true, canAlloy false).
ap_press 0
ap_mode2=$(ap_mode)
echo "  after another left click: ${ap_mode2:-unread}"
[ "$ap_mode2" = furnace ] || fail "the mode widget is '${ap_mode2:-unread}', expected furnace"
ap_ingot=0
for _ in $(seq 1 120); do
    ctl wait 5
    ap_ingot=$(ctl screen | jq '[.slots[] | select(.slot == 303) | .count // 0] | add // 0')
    if [ "$ap_ingot" -ge 1 ]; then break; fi
done
ap_read=$(ctl screen | jq -c '[.slots[] | select(.slot == 303) | {slot, item, count}]')
ap_energy=$(alloy_energy 88 100 8)
ap_input2=$(count 88 100 8 minecraft:raw_iron)
echo "  furnace mode: output $ap_read, energy ${ap_energy:-unread}, raw iron left ${ap_input2:-unread}"
[ "$ap_ingot" = 1 ] || fail "the furnace-mode smelter made $ap_ingot iron ingot, expected 1"
[ "$ap_energy" = 62500 ] || fail "the furnace-mode smelt left $ap_energy FE, expected 62500 (64000 minus the vanilla recipe's 1500)"
[ "$ap_input2" = 0 ] || fail "the furnace-mode smelt left ${ap_input2:-unread} raw iron"
ctl screenshot "$SHOTDIR/alloy-ap.png" >/dev/null
echo "  alloy mode-widget screenshot: $SHOTDIR/alloy-ap.png"
if [ "$SELFTEST" = 1 ] && [ "$ap_ingot" = 1 ]; then
    fail "SELFTEST: the alloy smelter made 1 iron ingot from a raw iron in FURNACE mode, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5" >/dev/null

echo "== AQ: the alloy smelter's redstone picker gates its crafting =="
# The smelter at (86,8): its redstone picker sits at (154, 43) on the 176 x 208
# screen (upstream RedstoneControlPickerWidget at
# (imageWidth - 6 - 16, 6 + 55 - (16 + 2))), one button above the mode widget,
# and its four modes gate canAcceptTask (hasEnergy() && !isRedstoneBlocked()).
# Clicked to never_active first (so no tick can craft before the click), then
# the red dye alloy recipe's inputs and 64,000 FE pushed: nothing crafts over
# 100 ticks (output empty, inputs kept, FE unchanged). One left click sets
# always_active: the same inputs make 12 red dye and spend exactly the
# recipe's 1,600 FE. /enderio info reads the mode after each click.
block_at 86 8 enderio:alloy_smelter
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 86.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 86 100 8 >/dev/null
ctl wait 3
aq_open=0
for aq_attempt in 1 2 3 4; do
    aq_interact=$(ctl interact 86 100 8 2>&1) || true
    ctl wait 10
    aq_screen=$(ctl screen 2>/dev/null) || aq_screen=""
    case "$aq_screen" in
        *"Alloy Smelter"* | *"alloy_smelter"*) aq_open=1; break ;;
    esac
    echo "  menu open attempt $aq_attempt missed: interact=${aq_interact:-no reply} screen=${aq_screen:-none}"
    ctl wait 10
done
[ "$aq_open" = 1 ] || fail "the alloy smelter menu did not open for the redstone picker"
aq_ui=$(ctl ui)
aq_w=$(jq -r '.gui_size[0] | floor' <<<"$aq_ui")
aq_h=$(jq -r '.gui_size[1] | floor' <<<"$aq_ui")
case "$aq_w$aq_h" in '' | *[!0-9]*) fail "no GUI size to place the redstone picker: $aq_ui" ;; esac
AQX=$(( (aq_w - 176) / 2 ))
AQY=$(( (aq_h - 208) / 2 ))
echo "  panel origin: $AQX,$AQY"
aq_red() { am_field Redstone 86 100 8; }
aq_press() { # RIGHT 0|1: the redstone picker's centre, as the mouse would click it
    local x=$(( AQX + 154 + 8 )) y=$(( AQY + 43 + 8 ))
    if [ "$1" = 1 ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click on the redstone picker did not send a menu button"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click on the redstone picker did not send a menu button"
    fi
    ctl wait 6
}
aq_red0=$(aq_red)
echo "  redstone at open: ${aq_red0:-unread}"
[ "$aq_red0" = always_active ] || fail "the fresh smelter's redstone is '${aq_red0:-unread}', expected always_active (the machine default)"
# One right click first: always_active -> never_active, before anything is
# loaded, so no earlier always-active tick can have spent FE.
aq_press 1
aq_red1=$(aq_red)
echo "  after one right click: ${aq_red1:-unread}"
[ "$aq_red1" = never_active ] || fail "the picker is '${aq_red1:-unread}', expected never_active after one right click"
ctl container 86 100 8 minecraft:beetroot 1 >/dev/null
ctl container 86 100 8 minecraft:clay_ball 3 >/dev/null
ctl container 86 100 8 minecraft:egg 6 >/dev/null
ctl wait 2
say "enderio energy 86 100 8 push up 64000"
ctl wait 2
aq_energy0=$(alloy_energy 86 100 8)
[ "$aq_energy0" = 64000 ] || fail "the smelter held '${aq_energy0:-unread}' FE before the blocked ticks, expected 64000"
ctl wait 100
aq_out1=$(count 86 100 8 minecraft:red_dye)
aq_in1=$(count 86 100 8 minecraft:beetroot)
aq_energy1=$(alloy_energy 86 100 8)
echo "  never_active after 100 ticks: red dye ${aq_out1:-unread}, beetroot ${aq_in1:-unread}, energy ${aq_energy1:-unread}"
[ "$aq_out1" = 0 ] || fail "the never_active smelter crafted $aq_out1 red dye"
[ "$aq_in1" = 1 ] || fail "the never_active smelter consumed its beetroot ($aq_in1 left)"
[ "$aq_energy1" = 64000 ] || fail "the never_active smelter spent FE (${aq_energy1:-unread} left of 64000)"
# One left click: never_active -> always_active.
aq_press 0
aq_red2=$(aq_red)
echo "  after one left click: ${aq_red2:-unread}"
[ "$aq_red2" = always_active ] || fail "the picker is '${aq_red2:-unread}', expected always_active after one left click"
aq_made=0
for _ in $(seq 1 100); do
    ctl wait 5
    aq_made=$(count 86 100 8 minecraft:red_dye)
    if [ "$aq_made" -ge 12 ]; then break; fi
done
aq_energy2=$(alloy_energy 86 100 8)
aq_in2=$(count 86 100 8 minecraft:beetroot)
echo "  always_active: red dye ${aq_made:-unread}, energy ${aq_energy2:-unread}, beetroot left ${aq_in2:-unread}"
[ "$aq_made" = 12 ] || fail "the always_active smelter made $aq_made red dye, expected 12"
[ "$aq_energy2" = 62400 ] || fail "the always_active smelter left $aq_energy2 FE, expected 62400 (64000 minus the recipe's 1600)"
[ "$aq_in2" = 0 ] || fail "the always_active smelter kept its beetroot ($aq_in2)"
ctl screenshot "$SHOTDIR/alloy-aq.png" >/dev/null
echo "  alloy redstone-picker screenshot: $SHOTDIR/alloy-aq.png"
if [ "$SELFTEST" = 1 ] && [ "$aq_made" = 12 ]; then
    fail "SELFTEST: the alloy smelter made 12 red dye with its redstone picker on always_active, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5" >/dev/null

echo "== AR: the SAG mill's redstone picker gates its grinding =="
# The mill at (52,8): its redstone picker sits at (154, 61) on the 176 x 208
# screen (upstream SagMillScreen.init's RedstoneControlPickerWidget at
# (leftPos + imageWidth - 6 - 16, topPos + 6 + 55)), and its four modes gate
# the tick's canAct (!isRedstoneBlocked()). Clicked to never_active first (so
# no tick can grind before the click), then a coal and 64,000 FE: nothing
# grinds over 100 ticks (powered false at every sample, output empty, coal and
# FE unchanged). One left click sets always_active: the coal grinds with
# powered=true mid-craft for exactly the recipe's 2,400 FE. /enderio info
# reads the mode after each click.
block_at 52 8 enderio:sag_mill
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 52.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 52 100 8 >/dev/null
ctl wait 3
ar_open=0
for ar_attempt in 1 2 3 4; do
    ar_interact=$(ctl interact 52 100 8 2>&1) || true
    ctl wait 10
    ar_screen=$(ctl screen 2>/dev/null) || ar_screen=""
    case "$ar_screen" in
        *"SAG Mill"* | *"sag_mill"*) ar_open=1; break ;;
    esac
    echo "  menu open attempt $ar_attempt missed: interact=${ar_interact:-no reply} screen=${ar_screen:-none}"
    ctl wait 10
done
[ "$ar_open" = 1 ] || fail "the SAG mill menu did not open for the redstone picker"
ar_ui=$(ctl ui)
ar_w=$(jq -r '.gui_size[0] | floor' <<<"$ar_ui")
ar_h=$(jq -r '.gui_size[1] | floor' <<<"$ar_ui")
case "$ar_w$ar_h" in '' | *[!0-9]*) fail "no GUI size to place the redstone picker: $ar_ui" ;; esac
ARX=$(( (ar_w - 176) / 2 ))
ARY=$(( (ar_h - 208) / 2 ))
echo "  panel origin: $ARX,$ARY"
ar_red() { am_field Redstone 52 100 8; }
ar_press() { # RIGHT 0|1: the redstone picker's centre, as the mouse would click it
    local x=$(( ARX + 154 + 8 )) y=$(( ARY + 61 + 8 ))
    if [ "$1" = 1 ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click on the SAG redstone picker did not send a menu button"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click on the SAG redstone picker did not send a menu button"
    fi
    ctl wait 6
}
ar_red0=$(ar_red)
echo "  redstone at open: ${ar_red0:-unread}"
[ "$ar_red0" = always_active ] || fail "the fresh SAG mill's redstone is '${ar_red0:-unread}', expected always_active (the machine default)"
# One right click first: always_active -> never_active, before anything is
# loaded, so no earlier always-active tick can have spent FE.
ar_press 1
ar_red1=$(ar_red)
echo "  after one right click: ${ar_red1:-unread}"
[ "$ar_red1" = never_active ] || fail "the SAG picker is '${ar_red1:-unread}', expected never_active after one right click"
ctl container 52 100 8 minecraft:coal 1 >/dev/null
ctl wait 2
say "enderio energy 52 100 8 push up 64000"
ctl wait 2
ar_energy0=$(alloy_energy 52 100 8)
[ "$ar_energy0" = 64000 ] || fail "the SAG mill held '${ar_energy0:-unread}' FE before the blocked ticks, expected 64000"
# 100 ticks, sampled every 5: the block never reads powered while blocked.
ar_blocked_power=""
ar_now=""
for _ in $(seq 1 20); do
    ctl wait 5
    ar_now=$(state 52 100 8)
    case "$ar_now" in
        *powered=true*) ar_blocked_power=$ar_now ;;
    esac
done
ar_out1=$(count 52 100 8 enderio:powdered_coal)
ar_in1=$(count 52 100 8 minecraft:coal)
ar_energy1=$(alloy_energy 52 100 8)
echo "  never_active after 100 ticks: powdered coal ${ar_out1:-unread}, coal ${ar_in1:-unread}, energy ${ar_energy1:-unread}, state ${ar_now:-unread}"
[ -z "$ar_blocked_power" ] || fail "the never_active SAG mill read powered=true ($ar_blocked_power)"
[ "$ar_out1" = 0 ] || fail "the never_active SAG mill ground $ar_out1 powdered coal"
[ "$ar_in1" = 1 ] || fail "the never_active SAG mill consumed its coal ($ar_in1 left)"
[ "$ar_energy1" = 64000 ] || fail "the never_active SAG mill spent FE (${ar_energy1:-unread} left of 64000)"
# One left click: never_active -> always_active.
ar_press 0
ar_red2=$(ar_red)
echo "  after one left click: ${ar_red2:-unread}"
[ "$ar_red2" = always_active ] || fail "the SAG picker is '${ar_red2:-unread}', expected always_active after one left click"
ar_powered=""
for _ in $(seq 1 40); do
    ctl wait 1
    ar_now=$(state 52 100 8)
    case "$ar_now" in
        *powered=true*) ar_powered=$ar_now; break ;;
    esac
done
echo "  grinding state: ${ar_powered:-unread}"
[ -n "$ar_powered" ] || fail "the SAG mill never read powered=true after its picker was set back to always_active"
ar_powder=0
for _ in $(seq 1 160); do
    ctl wait 5
    ar_powder=$(count 52 100 8 enderio:powdered_coal)
    if [ "$ar_powder" -ge 1 ]; then break; fi
done
ar_energy2=$(alloy_energy 52 100 8)
ar_in2=$(count 52 100 8 minecraft:coal)
echo "  always_active: powdered coal ${ar_powder:-unread}, energy ${ar_energy2:-unread}, coal left ${ar_in2:-unread}"
[ "$ar_powder" -ge 1 ] || fail "the always_active SAG mill ground no powdered coal"
[ "$ar_energy2" = 61600 ] || fail "the SAG grind left $ar_energy2 FE, expected 61600 (64000 minus the recipe's 2400)"
[ "$ar_in2" = 0 ] || fail "the always_active SAG mill kept its coal ($ar_in2)"
ctl screenshot "$SHOTDIR/sag-ar.png" >/dev/null
echo "  SAG redstone-picker screenshot: $SHOTDIR/sag-ar.png"
if [ "$SELFTEST" = 1 ] && [ "$ar_powder" -ge 1 ]; then
    fail "SELFTEST: the SAG mill ground $ar_powder powdered coal with its redstone picker on always_active, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5" >/dev/null

echo "== AS: the SAG mill's activity indicator shows the active state while grinding and idle after =="
# The mill at (76,8): upstream SagMillScreen.init's ActivityWidget at
# (leftPos + 153, topPos + 89), 16 x 16, draws the highest-priority machine
# state. With 64,000 FE pushed and the screen open, a coal starts the grind:
# the indicator's 16 x 16 box carries the ACTIVE fill. 100 ticks after the
# craft, with the coal consumed, it carries the IDLE fill instead and none of
# the ACTIVE one - the two frames' colour counts are the differential.
block_at 76 8 enderio:sag_mill
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 76.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 76 100 8 >/dev/null
ctl wait 3
say "enderio energy 76 100 8 push up 64000"
ctl wait 2
open_machine 76 100 8 || fail "the SAG mill menu at 76 100 8 did not open for the activity indicator"
ctl wait 3
as_ui=$(ctl ui)
as_w=$(jq -r '.gui_size[0] | floor' <<<"$as_ui")
as_h=$(jq -r '.gui_size[1] | floor' <<<"$as_ui")
case "$as_w$as_h" in '' | *[!0-9]*) fail "no GUI size to place the activity indicator: $as_ui" ;; esac
ASX=$(( (as_w - 176) / 2 ))
ASY=$(( (as_h - 208) / 2 ))
echo "  panel origin: $ASX,$ASY"
# Park the mouse in the panel's empty corner so no slot tooltip covers the
# indicator, then load the coal while the screen is already open: the grind's
# whole 120 ticks stay available for the ACTIVE frame.
ctl click-at $((ASX + 2)) $((ASY + 2)) >/dev/null
ctl wait 2
ctl container 76 100 8 minecraft:coal 1 >/dev/null
as_powered=""
for _ in $(seq 1 40); do
    as_powered=$(state 76 100 8)
    case "$as_powered" in
        *powered=true*) break ;;
    esac
    ctl wait 1
done
case "$as_powered" in
    *powered=true*) ;;
    *) fail "the SAG mill never read powered=true while grinding for the activity indicator ($as_powered)" ;;
esac
ctl wait 3
ctl screenshot "$SHOTDIR/sag-as-active.png" >/dev/null
echo "  SAG active screenshot: $SHOTDIR/sag-as-active.png"
as_active=$(box_pixels "$SHOTDIR/sag-as-active.png" "$as_w" "$as_h" $((ASX + 153)) $((ASY + 89)) 16 16 85 255 85)
echo "  active indicator: $as_active"
case "$as_active" in
    count=[1-9]*) ;;
    *) fail "the activity indicator carries no ACTIVE fill while the mill grinds ($as_active)" ;;
esac
# The craft completes (2,400 FE at 20 per tick): wait for its output, then
# 100 ticks with nothing to grind.
as_out=0
for _ in $(seq 1 200); do
    ctl wait 5
    as_out=$(count 76 100 8 enderio:powdered_coal)
    if [ "$as_out" -ge 1 ]; then break; fi
done
[ "$as_out" -ge 1 ] || fail "the SAG mill ground no powdered coal for the activity indicator"
ctl wait 100
as_coal=$(count 76 100 8 minecraft:coal)
as_idle_state=$(state 76 100 8)
echo "  after the craft: powdered coal $as_out, coal left $as_coal, state $as_idle_state"
[ "$as_coal" = 0 ] || fail "the mill still holds $as_coal coal, expected the craft to consume it"
case "$as_idle_state" in
    *powered=false*) ;;
    *) fail "the mill reads '$as_idle_state' 100 ticks after the craft, expected powered=false" ;;
esac
ctl screenshot "$SHOTDIR/sag-as-idle.png" >/dev/null
echo "  SAG idle screenshot: $SHOTDIR/sag-as-idle.png"
as_idle_active=$(box_pixels "$SHOTDIR/sag-as-idle.png" "$as_w" "$as_h" $((ASX + 153)) $((ASY + 89)) 16 16 85 255 85)
as_idle_grey=$(box_pixels "$SHOTDIR/sag-as-idle.png" "$as_w" "$as_h" $((ASX + 153)) $((ASY + 89)) 16 16 160 160 160)
echo "  idle indicator: active $as_idle_active, idle $as_idle_grey"
case "$as_idle_active" in
    count=0) ;;
    *) fail "the activity indicator still carries the ACTIVE fill ($as_idle_active) after the craft with no input" ;;
esac
case "$as_idle_grey" in
    count=[1-9]*) ;;
    *) fail "the activity indicator carries no IDLE fill after the craft with no input ($as_idle_grey)" ;;
esac
if [ "$SELFTEST" = 1 ] && [ "$as_idle_grey" != "count=0" ]; then
    fail "SELFTEST: the activity indicator drew the IDLE fill after the craft, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== AT: the SAG mill's IO config overlay cycles a face and gates its automation =="
# The mill at (64,8), a hopper on its north side (64,100,7) facing into it:
# upstream SagMillScreen.init's IOConfigButton at (154, 43) opens the IO config
# overlay, and the north face's cell cycles its IOMode (none -> push -> pull).
# The machine's per-face item handler is upstream MachineInventory.getForSide:
# a pull face takes the hopper's coal, a push face refuses it. The energy push
# on the same face follows the same mode (pull takes 1000 FE, push 0). The
# overlay's cells sit above the inventory (the pin sends a press over a slot
# to the slot, never to screen_click), so the strip is pixel-scanned.
block_at 64 8 enderio:sag_mill
ctl wait 5
block_at 64 7 'minecraft:hopper[facing=south]'
ctl wait 2
ctl command "execute in minecraft:the_end run tp @s 64.5 100 5.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 64 100 8 >/dev/null
ctl wait 3
open_machine 64 100 8 || fail "the SAG mill menu at 64 100 8 did not open for the IO overlay"
ctl wait 3
at_ui=$(ctl ui)
at_w=$(jq -r '.gui_size[0] | floor' <<<"$at_ui")
at_h=$(jq -r '.gui_size[1] | floor' <<<"$at_ui")
case "$at_w$at_h" in '' | *[!0-9]*) fail "no GUI size to place the IO overlay: $at_ui" ;; esac
ATX=$(( (at_w - 176) / 2 ))
ATY=$(( (at_h - 208) / 2 ))
echo "  panel origin: $ATX,$ATY"
# Park the mouse away from every widget and slot.
ctl click-at $((ATX + 2)) $((ATY + 2)) >/dev/null
ctl wait 2
at_press() { # X Y [right]: a click at a panel point
    local x=$(( ATX + $1 )) y=$(( ATY + $2 ))
    if [ "${3:-}" = right ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click at $1,$2 did not send"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click at $1,$2 did not send"
    fi
    ctl wait 8
}
# at_energy_push SIDE: push 1000 FE into the mill's face through the ENERGY
# capability (the /enderio energy command) and print the FE it accepted.
at_energy_push() {
    local marker="AT-$1-$(date +%s%N)" line="" moved
    say "say $marker"
    say "enderio energy 64 100 8 push $1 1000"
    for _ in $(seq 1 40); do
        ctl wait 1 >/dev/null
        line=$(ctl messages 100 | jq -r '.chat[]' \
            | awk -v m="$marker" '$0 ~ m {seen=1; exit} /pushed from the/ {found=$0} END { if (seen) print found }')
        if [ -n "$line" ]; then break; fi
    done
    moved=$(printf '%s' "$line" | sed -nE 's/.*: ([0-9]+) FE accepted/\1/p')
    printf '%s' "$moved"
}
at_open0=$(am_field "IO overlay" 64 100 8)
echo "  overlay at open: ${at_open0:-unread}"
[ "$at_open0" = closed ] || fail "the fresh mill's IO overlay is '${at_open0:-unread}', expected closed"
ctl screenshot "$SHOTDIR/sag-at-before.png" >/dev/null
at_press 162 51
at_open1=$(am_field "IO overlay" 64 100 8)
echo "  after the IO button: ${at_open1:-unread}"
[ "$at_open1" = open ] || fail "the IO button did not open the overlay ('${at_open1:-unread}')"
ctl screenshot "$SHOTDIR/sag-at-open.png" >/dev/null
at_before=$(box_pixels "$SHOTDIR/sag-at-before.png" "$at_w" "$at_h" $((ATX + 7)) $((ATY + 105)) 162 21 16 16 16)
at_after=$(box_pixels "$SHOTDIR/sag-at-open.png" "$at_w" "$at_h" $((ATX + 7)) $((ATY + 105)) 162 21 16 16 16)
at_edge_before=$(box_pixels "$SHOTDIR/sag-at-before.png" "$at_w" "$at_h" $((ATX + 7)) $((ATY + 105)) 162 21 128 128 128)
at_edge_after=$(box_pixels "$SHOTDIR/sag-at-open.png" "$at_w" "$at_h" $((ATX + 7)) $((ATY + 105)) 162 21 128 128 128)
echo "  overlay panel pixels: before $at_before, after $at_after"
echo "  overlay frame pixels: before $at_edge_before, after $at_edge_after"
at_before_n=${at_before#count=}
at_after_n=${at_after#count=}
at_edge_before_n=${at_edge_before#count=}
at_edge_after_n=${at_edge_after#count=}
[ "$at_after_n" -ge 50 ] || fail "the opened IO overlay drew only $at_after panel pixels"
[ "$at_after_n" -gt "$at_before_n" ] || fail "the IO overlay panel is not new ($at_before -> $at_after)"
[ "$at_edge_after_n" -ge 300 ] || fail "the opened IO overlay drew only $at_edge_after frame pixels"
[ "$at_edge_after_n" -gt "$at_edge_before_n" ] || fail "the IO overlay frame is not new ($at_edge_before -> $at_edge_after)"
at_io0=$(am_field "IO" 64 100 8)
echo "  IO at open: ${at_io0:-unread}"
[ "$at_io0" = none ] || fail "the fresh mill's IO config is '${at_io0:-unread}', expected none"
at_press 74 115
at_io1=$(am_field "IO" 64 100 8)
echo "  after one press on north: ${at_io1:-unread}"
[ "$at_io1" = north=push ] || fail "north is '${at_io1:-unread}', expected north=push"
at_press 74 115
at_io2=$(am_field "IO" 64 100 8)
echo "  after two presses on north: ${at_io2:-unread}"
[ "$at_io2" = north=pull ] || fail "north is '${at_io2:-unread}', expected north=pull (external insert allowed)"
ctl screenshot "$SHOTDIR/sag-at-pull.png" >/dev/null
at_pull=$(box_pixels "$SHOTDIR/sag-at-pull.png" "$at_w" "$at_h" $((ATX + 61)) $((ATY + 106)) 26 19 64 192 64)
at_pull_n=${at_pull#count=}
echo "  north cell pull colour: $at_pull"
[ "$at_pull_n" -ge 20 ] || fail "the north cell drew no pull colour ($at_pull)"
# The hopper pushes its coal in through the pull face.
ctl container 64 100 7 minecraft:coal 1 >/dev/null
at_in=0
for _ in $(seq 1 40); do
    ctl wait 5
    at_in=$(count 64 100 8 minecraft:coal)
    if [ "$at_in" -ge 1 ]; then break; fi
done
echo "  pull face: coal in the mill ${at_in:-unread}"
[ "$at_in" = 1 ] || fail "the hopper's coal did not enter through the pull face ($at_in in the mill)"
# One right press retreats pull -> push: the same face refuses the next coal.
at_press 74 115 right
at_io3=$(am_field "IO" 64 100 8)
echo "  after a right press on north: ${at_io3:-unread}"
[ "$at_io3" = north=push ] || fail "north is '${at_io3:-unread}', expected north=push"
ctl container 64 100 7 minecraft:coal 1 >/dev/null
ctl wait 60
at_in2=$(count 64 100 8 minecraft:coal)
at_hop=$(count 64 100 7 minecraft:coal)
echo "  push face: coal in the mill ${at_in2:-unread}, in the hopper ${at_hop:-unread}"
[ "$at_in2" = 1 ] || fail "the push face took the hopper's coal (mill holds $at_in2)"
[ "$at_hop" = 1 ] || fail "the hopper lost its coal under the push face ($at_hop left)"
ctl screenshot "$SHOTDIR/sag-at-push.png" >/dev/null
at_push=$(box_pixels "$SHOTDIR/sag-at-push.png" "$at_w" "$at_h" $((ATX + 61)) $((ATY + 106)) 26 19 224 160 32)
at_push_n=${at_push#count=}
echo "  north cell push colour: $at_push"
[ "$at_push_n" -ge 20 ] || fail "the north cell drew no push colour ($at_push)"
# The energy push on that face is refused too, and accepted again under pull.
at_refused=$(at_energy_push north)
echo "  push face energy: ${at_refused:-unread} FE accepted"
[ "$at_refused" = 0 ] || fail "the push face accepted ${at_refused:-unread} FE"
at_press 74 115
at_taken=$(at_energy_push north)
echo "  pull face energy: ${at_taken:-unread} FE accepted"
[ "$at_taken" = 1000 ] || fail "the pull face accepted ${at_taken:-unread} FE, expected 1000"
if [ "$SELFTEST" = 1 ] && [ "$at_in2" = 1 ]; then
    fail "SELFTEST: the push face kept the mill's coal at 1 and refused the hopper, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== AU: the alloy smelter's IO overlay cycles a face and gates its automation =="
# The smelter at (86,8): upstream AlloySmelterScreen.init's IOConfigButton at
# (154, 25) opens the IO config overlay, and the south face's cell cycles its
# IOMode (none -> push -> pull). The machine's per-face item and energy
# handlers are upstream MachineInventory/MachineEnergyStorage.getForSide: a
# pull face takes a hopper's coal and FE, a push face refuses both. The
# overlay's cells sit above the inventory (the pin sends a press over a slot
# to the slot, never to screen_click), so the strip is pixel-scanned.
ctl command "execute in minecraft:the_end run setblock 86 100 8 minecraft:air" >/dev/null
ctl wait 2
block_at 86 8 enderio:alloy_smelter
ctl wait 5
block_at 86 9 'minecraft:hopper[facing=north]'
ctl wait 2
ctl command "execute in minecraft:the_end run tp @s 86.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 86 100 8 >/dev/null
ctl wait 3
au_open=0
for au_attempt in 1 2 3 4; do
    au_interact=$(ctl interact 86 100 8 2>&1) || true
    ctl wait 10
    au_screen=$(ctl screen 2>/dev/null) || au_screen=""
    case "$au_screen" in
        *"Alloy Smelter"* | *"alloy_smelter"*) au_open=1; break ;;
    esac
    echo "  menu open attempt $au_attempt missed: interact=${au_interact:-no reply} screen=${au_screen:-none}"
    ctl wait 10
done
[ "$au_open" = 1 ] || fail "the alloy smelter menu did not open for the IO overlay"
au_ui=$(ctl ui)
au_w=$(jq -r '.gui_size[0] | floor' <<<"$au_ui")
au_h=$(jq -r '.gui_size[1] | floor' <<<"$au_ui")
case "$au_w$au_h" in '' | *[!0-9]*) fail "no GUI size to place the IO overlay: $au_ui" ;; esac
AUX=$(( (au_w - 176) / 2 ))
AUY=$(( (au_h - 208) / 2 ))
echo "  panel origin: $AUX,$AUY"
ctl click-at $((AUX + 2)) $((AUY + 2)) >/dev/null
ctl wait 2
au_press() { # X Y [right]: a click at a panel point
    local x=$(( AUX + $1 )) y=$(( AUY + $2 ))
    if [ "${3:-}" = right ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click at $1,$2 did not send"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click at $1,$2 did not send"
    fi
    ctl wait 8
}
au_energy_push() { # SIDE
    local marker="AU-$1-$(date +%s%N)" line="" moved
    say "say $marker"
    say "enderio energy 86 100 8 push $1 1000"
    for _ in $(seq 1 40); do
        ctl wait 1 >/dev/null
        line=$(ctl messages 100 | jq -r '.chat[]' \
            | awk -v m="$marker" '$0 ~ m {seen=1; exit} /pushed from the/ {found=$0} END { if (seen) print found }')
        if [ -n "$line" ]; then break; fi
    done
    moved=$(printf '%s' "$line" | sed -nE 's/.*: ([0-9]+) FE accepted/\1/p')
    printf '%s' "$moved"
}
au_open0=$(am_field "IO overlay" 86 100 8)
echo "  overlay at open: ${au_open0:-unread}"
[ "$au_open0" = closed ] || fail "the fresh smelter's IO overlay is '${au_open0:-unread}', expected closed"
ctl screenshot "$SHOTDIR/alloy-au-before.png" >/dev/null
au_press 162 33
au_open1=$(am_field "IO overlay" 86 100 8)
echo "  after the IO button: ${au_open1:-unread}"
[ "$au_open1" = open ] || fail "the IO button did not open the overlay ('${au_open1:-unread}')"
ctl screenshot "$SHOTDIR/alloy-au-open.png" >/dev/null
au_before=$(box_pixels "$SHOTDIR/alloy-au-before.png" "$au_w" "$au_h" $((AUX + 7)) $((AUY + 105)) 162 21 16 16 16)
au_after=$(box_pixels "$SHOTDIR/alloy-au-open.png" "$au_w" "$au_h" $((AUX + 7)) $((AUY + 105)) 162 21 16 16 16)
au_edge_before=$(box_pixels "$SHOTDIR/alloy-au-before.png" "$au_w" "$au_h" $((AUX + 7)) $((AUY + 105)) 162 21 128 128 128)
au_edge_after=$(box_pixels "$SHOTDIR/alloy-au-open.png" "$au_w" "$au_h" $((AUX + 7)) $((AUY + 105)) 162 21 128 128 128)
echo "  overlay panel pixels: before $au_before, after $au_after"
echo "  overlay frame pixels: before $au_edge_before, after $au_edge_after"
au_before_n=${au_before#count=}
au_after_n=${au_after#count=}
au_edge_before_n=${au_edge_before#count=}
au_edge_after_n=${au_edge_after#count=}
[ "$au_after_n" -ge 50 ] || fail "the opened IO overlay drew only $au_after panel pixels"
[ "$au_after_n" -gt "$au_before_n" ] || fail "the IO overlay panel is not new ($au_before -> $au_after)"
[ "$au_edge_after_n" -ge 300 ] || fail "the opened IO overlay drew only $au_edge_after frame pixels"
[ "$au_edge_after_n" -gt "$au_edge_before_n" ] || fail "the IO overlay frame is not new ($au_edge_before -> $au_edge_after)"
au_io0=$(am_field "IO" 86 100 8)
echo "  IO at open: ${au_io0:-unread}"
[ "$au_io0" = none ] || fail "the fresh smelter's IO config is '${au_io0:-unread}', expected none"
# South is face 3: one press sets push (the machine pushes, external may not).
au_press 90 108
au_io1=$(am_field "IO" 86 100 8)
echo "  after one press on south: ${au_io1:-unread}"
[ "$au_io1" = south=push ] || fail "south is '${au_io1:-unread}', expected south=push"
au_refused=$(au_energy_push south)
echo "  push face energy: ${au_refused:-unread} FE accepted"
[ "$au_refused" = 0 ] || fail "the push face accepted ${au_refused:-unread} FE"
ctl container 86 100 9 minecraft:coal 1 >/dev/null
ctl wait 60
au_hop0=$(count 86 100 9 minecraft:coal)
au_in0=$(count 86 100 8 minecraft:coal)
echo "  push face: coal in the smelter ${au_in0:-unread}, in the hopper ${au_hop0:-unread}"
[ "$au_in0" = 0 ] || fail "the push face took the hopper's coal (smelter holds $au_in0)"
[ "$au_hop0" = 1 ] || fail "the hopper lost its coal under the push face ($au_hop0 left)"
# One more press: push -> pull (external puts are allowed again).
au_press 90 108
au_io2=$(am_field "IO" 86 100 8)
echo "  after two presses on south: ${au_io2:-unread}"
[ "$au_io2" = south=pull ] || fail "south is '${au_io2:-unread}', expected south=pull"
ctl screenshot "$SHOTDIR/alloy-au-pull.png" >/dev/null
au_pull=$(box_pixels "$SHOTDIR/alloy-au-pull.png" "$au_w" "$au_h" $((AUX + 88)) $((AUY + 106)) 26 19 64 192 64)
au_pull_n=${au_pull#count=}
echo "  south cell pull colour: $au_pull"
[ "$au_pull_n" -ge 20 ] || fail "the south cell drew no pull colour ($au_pull)"
au_in=0
for _ in $(seq 1 40); do
    ctl wait 5
    au_in=$(count 86 100 8 minecraft:coal)
    if [ "$au_in" -ge 1 ]; then break; fi
done
echo "  pull face: coal in the smelter ${au_in:-unread}"
[ "$au_in" = 1 ] || fail "the hopper's coal did not enter through the pull face ($au_in in the smelter)"
au_taken=$(au_energy_push south)
echo "  pull face energy: ${au_taken:-unread} FE accepted"
[ "$au_taken" = 1000 ] || fail "the pull face accepted ${au_taken:-unread} FE, expected 1000"
if [ "$SELFTEST" = 1 ] && [ "$au_in" = 1 ]; then
    fail "SELFTEST: the pull face took the hopper's coal, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== AV: the Stirling generator's IO overlay gates its fuel intake =="
# The generator at (46,8) with a capacitor bank at (47,8) and a hopper on its
# north side: upstream StirlingGeneratorScreen.init's IOConfigButton at
# (154, 24) opens the overlay, and the north face's cell cycles its IOMode.
# A push face refuses the hopper's fuel (the bank stays 0); a pull face takes
# it and the burnt coal shows as bank FE.
block_at 46 8 enderio:stirling_generator
block_at 47 8 enderio:basic_capacitor_bank
ctl wait 5
block_at 46 7 'minecraft:hopper[facing=south]'
ctl wait 2
ctl command "execute in minecraft:the_end run tp @s 46.5 100 5.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 46 100 8 >/dev/null
ctl wait 3
av_open=0
for av_attempt in 1 2 3 4; do
    av_interact=$(ctl interact 46 100 8 2>&1) || true
    ctl wait 10
    av_screen=$(ctl screen 2>/dev/null) || av_screen=""
    case "$av_screen" in
        *"Stirling Generator"* | *"stirling_generator"*) av_open=1; break ;;
    esac
    echo "  menu open attempt $av_attempt missed: interact=${av_interact:-no reply} screen=${av_screen:-none}"
    ctl wait 10
done
[ "$av_open" = 1 ] || fail "the Stirling generator menu did not open for the IO overlay"
av_ui=$(ctl ui)
av_w=$(jq -r '.gui_size[0] | floor' <<<"$av_ui")
av_h=$(jq -r '.gui_size[1] | floor' <<<"$av_ui")
case "$av_w$av_h" in '' | *[!0-9]*) fail "no GUI size to place the IO overlay: $av_ui" ;; esac
AVX=$(( (av_w - 176) / 2 ))
AVY=$(( (av_h - 166) / 2 ))
echo "  panel origin: $AVX,$AVY"
ctl click-at $((AVX + 2)) $((AVY + 2)) >/dev/null
ctl wait 2
av_press() { # X Y [right]: a click at a panel point
    local x=$(( AVX + $1 )) y=$(( AVY + $2 ))
    if [ "${3:-}" = right ]; then
        ctl click-at "$x" "$y" right >/dev/null || fail "the right click at $1,$2 did not send"
    else
        ctl click-at "$x" "$y" >/dev/null || fail "the click at $1,$2 did not send"
    fi
    ctl wait 8
}
av_open0=$(am_field "IO overlay" 46 100 8)
echo "  overlay at open: ${av_open0:-unread}"
[ "$av_open0" = closed ] || fail "the fresh generator's IO overlay is '${av_open0:-unread}', expected closed"
av_press 162 32
av_open1=$(am_field "IO overlay" 46 100 8)
echo "  after the IO button: ${av_open1:-unread}"
[ "$av_open1" = open ] || fail "the IO button did not open the overlay ('${av_open1:-unread}')"
av_io0=$(am_field "IO" 46 100 8)
echo "  IO at open: ${av_io0:-unread}"
[ "$av_io0" = none ] || fail "the fresh generator's IO config is '${av_io0:-unread}', expected none"
# North is face 2: push (the machine's own push may leave, external may not).
av_press 80 66
av_io1=$(am_field "IO" 46 100 8)
echo "  after one press on north: ${av_io1:-unread}"
[ "$av_io1" = north=push ] || fail "north is '${av_io1:-unread}', expected north=push"
ctl container 46 100 7 minecraft:coal 1 >/dev/null
ctl wait 100
av_bank0=$(alloy_energy 47 100 8)
av_hop0=$(count 46 100 7 minecraft:coal)
echo "  push face: bank ${av_bank0:-unread} FE, hopper coal ${av_hop0:-unread}"
[ "$av_bank0" = 0 ] || fail "the bank made ${av_bank0:-unread} FE under the push face"
[ "$av_hop0" = 1 ] || fail "the hopper lost its coal under the push face ($av_hop0 left)"
# One more press: push -> pull, the hopper's coal enters and burns.
av_press 80 66
av_io2=$(am_field "IO" 46 100 8)
echo "  after two presses on north: ${av_io2:-unread}"
[ "$av_io2" = north=pull ] || fail "north is '${av_io2:-unread}', expected north=pull"
av_bank=0
for _ in $(seq 1 40); do
    ctl wait 5
    av_bank=$(alloy_energy 47 100 8)
    if [ -n "$av_bank" ] && [ "$av_bank" -gt 0 ]; then break; fi
done
echo "  pull face: bank ${av_bank:-unread} FE"
[ -n "$av_bank" ] && [ "$av_bank" -gt 0 ] || fail "the hopper's coal never burned through the pull face (bank ${av_bank:-unread})"
if [ "$SELFTEST" = 1 ] && [ "$av_bank" -gt 0 ]; then
    fail "SELFTEST: the pull face burned the hopper's coal into ${av_bank} FE, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== AW: the alloy smelter's activity indicator shows the active state while crafting and idle after =="
# The smelter at (50,8): upstream AlloySmelterScreen.init's ActivityWidget at
# (leftPos + 153, topPos + 89), 16 x 16, draws the highest-priority machine
# state. With 64,000 FE pushed and the screen open, the red-dye alloy recipe's
# inputs (beetroot 1, clay 3, egg 6) start the craft: the indicator's 16 x 16
# box carries the ACTIVE fill. 100 ticks after the craft, with the inputs
# consumed, it carries the IDLE fill instead and none of the ACTIVE one - the
# two frames' colour counts are the differential.
block_at 50 8 enderio:alloy_smelter
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 50.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 50 100 8 >/dev/null
ctl wait 3
say "enderio energy 50 100 8 push up 64000"
ctl wait 2
open_machine 50 100 8 'Alloy Smelter|alloy_smelter' || fail "the alloy smelter menu at 50 100 8 did not open for the activity indicator"
ctl wait 3
aw_ui=$(ctl ui)
aw_w=$(jq -r '.gui_size[0] | floor' <<<"$aw_ui")
aw_h=$(jq -r '.gui_size[1] | floor' <<<"$aw_ui")
case "$aw_w$aw_h" in '' | *[!0-9]*) fail "no GUI size to place the smelter's activity indicator: $aw_ui" ;; esac
AWX=$(( (aw_w - 176) / 2 ))
AWY=$(( (aw_h - 208) / 2 ))
echo "  panel origin: $AWX,$AWY"
# Park the mouse in the panel's empty corner so no slot tooltip covers the
# indicator, then load the inputs while the screen is already open: the
# craft's whole 80 ticks stay available for the ACTIVE frame.
ctl click-at $((AWX + 2)) $((AWY + 2)) >/dev/null
ctl wait 2
ctl container 50 100 8 minecraft:beetroot 1 >/dev/null
ctl container 50 100 8 minecraft:clay_ball 3 >/dev/null
ctl container 50 100 8 minecraft:egg 6 >/dev/null
ctl wait 3
ctl screenshot "$SHOTDIR/alloy-aw-active.png" >/dev/null
echo "  alloy active screenshot: $SHOTDIR/alloy-aw-active.png"
aw_active=$(box_pixels "$SHOTDIR/alloy-aw-active.png" "$aw_w" "$aw_h" $((AWX + 153)) $((AWY + 89)) 16 16 85 255 85)
echo "  active indicator: $aw_active"
case "$aw_active" in
    count=[1-9]*) ;;
    *) fail "the smelter's activity indicator carries no ACTIVE fill while it crafts ($aw_active)" ;;
esac
# The craft completes (1,600 FE at 20 per tick): wait for its output, then
# 100 ticks with nothing to craft.
aw_out=0
for _ in $(seq 1 100); do
    ctl wait 5
    aw_out=$(count 50 100 8 minecraft:red_dye)
    if [ "$aw_out" -ge 12 ]; then break; fi
done
[ "$aw_out" -ge 12 ] || fail "the smelter made no red dye for the activity indicator"
ctl wait 100
aw_beet=$(count 50 100 8 minecraft:beetroot)
aw_clay=$(count 50 100 8 minecraft:clay_ball)
aw_egg=$(count 50 100 8 minecraft:egg)
echo "  after the craft: red dye $aw_out, inputs left beetroot $aw_beet clay $aw_clay egg $aw_egg"
[ "$aw_beet" = 0 ] && [ "$aw_clay" = 0 ] && [ "$aw_egg" = 0 ] \
    || fail "the smelter kept inputs after the craft (beetroot $aw_beet clay $aw_clay egg $aw_egg)"
ctl screenshot "$SHOTDIR/alloy-aw-idle.png" >/dev/null
echo "  alloy idle screenshot: $SHOTDIR/alloy-aw-idle.png"
aw_idle_active=$(box_pixels "$SHOTDIR/alloy-aw-idle.png" "$aw_w" "$aw_h" $((AWX + 153)) $((AWY + 89)) 16 16 85 255 85)
aw_idle_grey=$(box_pixels "$SHOTDIR/alloy-aw-idle.png" "$aw_w" "$aw_h" $((AWX + 153)) $((AWY + 89)) 16 16 160 160 160)
echo "  idle indicator: active $aw_idle_active, idle $aw_idle_grey"
case "$aw_idle_active" in
    count=0) ;;
    *) fail "the smelter's activity indicator still carries the ACTIVE fill ($aw_idle_active) after the craft" ;;
esac
case "$aw_idle_grey" in
    count=[1-9]*) ;;
    *) fail "the smelter's activity indicator carries no IDLE fill after the craft ($aw_idle_grey)" ;;
esac
if [ "$SELFTEST" = 1 ] && [ "$aw_idle_grey" != "count=0" ]; then
    fail "SELFTEST: the smelter's activity indicator drew the IDLE fill after the craft, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== AX: the Stirling generator's activity indicator shows the active state while burning and idle after =="
# The generator at (54,8): upstream StirlingGeneratorScreen.init's ActivityWidget
# at (leftPos + imageWidth - 6 - 16, topPos + 16 * 4) = (154, 64), 16 x 16, draws
# the highest-priority machine state. With the screen open a coal ignites: the
# indicator's 16 x 16 box carries the ACTIVE fill. After the coal's 480 burn
# ticks, with the fuel consumed, it carries the IDLE fill instead and none of
# the ACTIVE one - the two frames' colour counts are the differential.
block_at 54 8 enderio:stirling_generator
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 54.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 54 100 8 >/dev/null
ctl wait 3
open_machine 54 100 8 'Stirling Generator|stirling_generator' || fail "the Stirling generator menu at 54 100 8 did not open for the activity indicator"
ctl wait 3
ax_ui=$(ctl ui)
ax_w=$(jq -r '.gui_size[0] | floor' <<<"$ax_ui")
ax_h=$(jq -r '.gui_size[1] | floor' <<<"$ax_ui")
case "$ax_w$ax_h" in '' | *[!0-9]*) fail "no GUI size to place the generator's activity indicator: $ax_ui" ;; esac
AXX=$(( (ax_w - 176) / 2 ))
AXY=$(( (ax_h - 166) / 2 ))
echo "  panel origin: $AXX,$AXY"
# Park the mouse in the panel's empty corner so no slot tooltip covers the
# indicator, then load the coal while the screen is already open: the burn's
# whole 480 ticks stay available for the ACTIVE frame.
ctl click-at $((AXX + 2)) $((AXY + 2)) >/dev/null
ctl wait 2
ctl container 54 100 8 minecraft:coal 1 >/dev/null
ax_powered=""
for _ in $(seq 1 40); do
    ax_powered=$(state 54 100 8)
    case "$ax_powered" in
        *powered=true*) break ;;
    esac
    ctl wait 1
done
case "$ax_powered" in
    *powered=true*) ;;
    *) fail "the Stirling generator never read powered=true while burning for the activity indicator ($ax_powered)" ;;
esac
ctl wait 3
ctl screenshot "$SHOTDIR/stirling-ax-active.png" >/dev/null
echo "  Stirling active screenshot: $SHOTDIR/stirling-ax-active.png"
ax_active=$(box_pixels "$SHOTDIR/stirling-ax-active.png" "$ax_w" "$ax_h" $((AXX + 154)) $((AXY + 64)) 16 16 85 255 85)
echo "  active indicator: $ax_active"
case "$ax_active" in
    count=[1-9]*) ;;
    *) fail "the generator's activity indicator carries no ACTIVE fill while it burns ($ax_active)" ;;
esac
# Wait out the coal's 480 burn ticks: powered clears when the burn ends.
for _ in $(seq 1 140); do
    ctl wait 5
    ax_powered=$(state 54 100 8)
    case "$ax_powered" in
        *powered=false*) break ;;
    esac
done
case "$ax_powered" in
    *powered=false*) ;;
    *) fail "the Stirling generator still reads '$ax_powered' after its 480-tick burn" ;;
esac
ctl wait 20
ax_fuel=$(count 54 100 8 minecraft:coal)
echo "  after the burn: coal left $ax_fuel, state $ax_powered"
[ "$ax_fuel" = 0 ] || fail "the generator still holds $ax_fuel coal after the burn"
ctl screenshot "$SHOTDIR/stirling-ax-idle.png" >/dev/null
ax_idle_active=$(box_pixels "$SHOTDIR/stirling-ax-idle.png" "$ax_w" "$ax_h" $((AXX + 154)) $((AXY + 64)) 16 16 85 255 85)
ax_idle_grey=$(box_pixels "$SHOTDIR/stirling-ax-idle.png" "$ax_w" "$ax_h" $((AXX + 154)) $((AXY + 64)) 16 16 160 160 160)
echo "  idle indicator: active $ax_idle_active, idle $ax_idle_grey"
case "$ax_idle_active" in
    count=0) ;;
    *) fail "the generator's activity indicator still carries the ACTIVE fill ($ax_idle_active) after the burn" ;;
esac
case "$ax_idle_grey" in
    count=[1-9]*) ;;
    *) fail "the generator's activity indicator carries no IDLE fill after the burn ($ax_idle_grey)" ;;
esac
if [ "$SELFTEST" = 1 ] && [ "$ax_idle_grey" != "count=0" ]; then
    fail "SELFTEST: the generator's activity indicator drew the IDLE fill after the burn, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== AY: the Stirling generator's full buffer draws FULL_POWER only with a capacitor =="
# The fresh generator at (58,8), nothing beside it. Upstream
# StirlingGeneratorBlockEntity's energy storage sets FULL_POWER when
# `getEnergyStored() >= getMaxEnergyStored() && isCapacitorInstalled()`, an
# ERROR-type state. A basic capacitor (level 1: capacity 64,000 x 1^2,
# efficiency 80 + 20 = 100 %) is clicked into menu slot 301 and a coal stack
# into the fuel slot: at 40 FE/t the buffer fills to exactly 64,000 while a
# coal still burns, and the 16 x 16 indicator box at (154, 64) must carry the
# ERROR fill (255, 85, 85) and none of the ACTIVE green (ERROR outranks
# ACTIVE). The control clicks the capacitor back out: the buffer stays full
# (this port keeps the base capacity without a capacitor, a recorded
# deviation) but FULL_POWER is gated on the capacitor, so no ERROR fill is
# drawn. NO_CAPACITOR stays a recorded deviation (the port's capacitor is
# optional), so the control is the same no-ERROR read upstream's gate implies.
block_at 58 8 enderio:stirling_generator
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 58.5 100 6.5" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl wait 2
ctl look-at block 58 100 8 >/dev/null
ctl wait 3
open_machine 58 100 8 'Stirling Generator|stirling_generator' || fail "the Stirling generator menu at 58 100 8 did not open for the FULL_POWER state"
ctl wait 3
ay_ui=$(ctl ui)
ay_w=$(jq -r '.gui_size[0] | floor' <<<"$ay_ui")
ay_h=$(jq -r '.gui_size[1] | floor' <<<"$ay_ui")
case "$ay_w$ay_h" in '' | *[!0-9]*) fail "no GUI size to place the FULL_POWER indicator: $ay_ui" ;; esac
AYX=$(( (ay_w - 176) / 2 ))
AYY=$(( (ay_h - 166) / 2 ))
echo "  panel origin: $AYX,$AYY"
# Park the mouse in the panel's empty corner so no slot tooltip covers the
# indicator while the frames are taken.
ctl click-at $((AYX + 2)) $((AYY + 2)) >/dev/null
ctl wait 2
# ay_read X Y Z: the Energy and Burn lines of one /enderio info readout, bounded
# by a marker sent before the command (chat is newest-first), as "ENERGY|BURN".
ay_read() { # X Y Z
    local x=$1 y=$2 z=$3 marker="AY-$(date +%s%N)" lines energy="" burn=""
    say "say $marker"
    say "enderio info $x $y $z"
    for _ in $(seq 1 40); do
        ctl wait 1 >/dev/null
        lines=$(ctl messages 80 | jq -r '.chat[]' | awk -v m="$marker" '$0 ~ m {exit} {print}')
        energy=$(printf '%s\n' "$lines" | sed -nE 's/^Energy: (.*) FE$/\1/p' | head -1)
        burn=$(printf '%s\n' "$lines" | sed -nE 's/^Burn: ([0-9]+)\/([0-9]+) ticks$/\1/p' | head -1)
        if [ -n "$energy" ] && [ -n "$burn" ]; then break; fi
    done
    printf '%s|%s' "$energy" "$burn"
}
ay_give() { # ITEM COUNT
    ctl give "$1" "$2" >/dev/null || fail "the $1 was not given: $(ctl inventory | jq -c '.counts')"
    ctl wait 3
}
ay_click_in() { # ITEM SLOT
    local from
    from=$(ctl screen | jq -r --arg i "$1" '[.slots[] | select(.item == $i)][0].slot // -1')
    [ "$from" != -1 ] || fail "the $1 is not in the menu"
    ctl click-slot "$from" >/dev/null || fail "the $1 slot $from did not click"
    ctl wait 2
    ctl click-slot "$2" >/dev/null || fail "the machine slot $2 did not click"
    ctl wait 2
}
ay_give enderio:basic_capacitor 1
ay_give minecraft:coal 8
ay_click_in enderio:basic_capacitor 301
ay_cap=$(ctl screen | jq -r '.slots[] | select(.slot == 301) | "\(.item) \(.count)"')
echo "  capacitor slot 301: ${ay_cap:-empty}"
[ "$ay_cap" = "enderio:basic_capacitor 1" ] \
    || fail "the capacitor slot reads '${ay_cap:-empty}', expected the basic capacitor"
ctl click-at $((AYX + 2)) $((AYY + 2)) >/dev/null
ctl wait 2
ctl container 58 100 8 minecraft:coal 8 >/dev/null
# From empty the buffer needs 1,600 burning ticks (64,000 / 40); a wait leaves
# the third coal still burning when it reads full, and the poll catches it.
ctl wait 1400
ay_energy="" ay_burn=""
for _ in $(seq 1 400); do
    ay_sample=$(ay_read 58 100 8)
    ay_energy=${ay_sample%%|*}
    ay_burn=${ay_sample##*|}
    if [ "$ay_energy" = "64000/64000" ] && [ -n "$ay_burn" ] && [ "${ay_burn%%/*}" != 0 ]; then break; fi
done
echo "  full buffer: energy $ay_energy, burn $ay_burn"
[ "$ay_energy" = "64000/64000" ] \
    || fail "the buffer did not reach 64000/64000 FE (read '$ay_energy')"
[ -n "$ay_burn" ] && [ "${ay_burn%%/*}" != 0 ] \
    || fail "the buffer was only full after the coal stopped burning (burn '$ay_burn')"
ctl screenshot "$SHOTDIR/stirling-ay-full.png" >/dev/null
echo "  Stirling FULL_POWER screenshot: $SHOTDIR/stirling-ay-full.png"
ay_error=$(box_pixels "$SHOTDIR/stirling-ay-full.png" "$ay_w" "$ay_h" $((AYX + 154)) $((AYY + 64)) 16 16 255 85 85)
ay_active=$(box_pixels "$SHOTDIR/stirling-ay-full.png" "$ay_w" "$ay_h" $((AYX + 154)) $((AYY + 64)) 16 16 85 255 85)
echo "  full-buffer indicator: error $ay_error, active $ay_active"
case "$ay_error" in
    count=[1-9]*) ;;
    *) fail "the generator's indicator carries no ERROR fill for a full buffer with a capacitor ($ay_error)" ;;
esac
case "$ay_active" in
    count=0) ;;
    *) fail "the generator's indicator still draws the ACTIVE fill over FULL_POWER ($ay_active)" ;;
esac
# The control: the capacitor clicked back out to an empty player slot.
ay_empty=$(ctl screen | jq -r '[.slots[] | select(.slot < 300 and .item == null)][0].slot // -1')
[ "$ay_empty" != -1 ] || fail "no empty player slot to park the capacitor in"
ctl click-slot 301 >/dev/null || fail "the capacitor slot 301 did not click out"
ctl wait 2
ctl click-slot "$ay_empty" >/dev/null || fail "the player slot $ay_empty did not take the capacitor"
ctl wait 3
ay_cap_after=$(ctl screen | jq -r '([.slots[] | select(.slot == 301) | .item][0]) // "empty"')
echo "  capacitor slot after the click out: $ay_cap_after"
[ "$ay_cap_after" = "empty" ] || fail "the capacitor slot still holds $ay_cap_after"
ctl click-at $((AYX + 2)) $((AYY + 2)) >/dev/null
ctl wait 2
ay_control=$(ay_read 58 100 8)
ay_energy_control=${ay_control%%|*}
echo "  control buffer: energy $ay_energy_control"
[ "$ay_energy_control" = "64000/64000" ] \
    || fail "the control buffer reads '$ay_energy_control', expected the same 64000/64000"
ctl screenshot "$SHOTDIR/stirling-ay-control.png" >/dev/null
ay_control_error=$(box_pixels "$SHOTDIR/stirling-ay-control.png" "$ay_w" "$ay_h" $((AYX + 154)) $((AYY + 64)) 16 16 255 85 85)
echo "  control indicator: error $ay_control_error"
case "$ay_control_error" in
    count=0) ;;
    *) fail "the generator's indicator drew the ERROR fill without a capacitor ($ay_control_error)" ;;
esac
if [ "$SELFTEST" = 1 ] && [ "$ay_error" != "count=0" ]; then
    fail "SELFTEST: the full-buffer indicator drew the ERROR fill with a capacitor, so the check is alive (selftest, must fail)"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 3

echo "== W: the conduit probe reads a conduit's configuration back in chat =="
# The probe is the item's own first say on the click (onItemUseFirst), so it
# must beat the conduit's screen opener, print the same eight lines
# `/enderio info` prints, and leave non-conduit clicks alone.
block_at 0 8 minecraft:chest
block_at 1 8 enderio:conduit
block_at 2 8 minecraft:chest
block_at 5 8 enderio:conduit
block_at 7 8 minecraft:stone
ctl wait 4
say "enderio config 1 100 8 west redstone always_active"
say "enderio config 1 100 8 east insert on"
say "enderio filter 1 100 8 west extract allow minecraft:stone"
say "enderio channel 1 100 8 west extract red"
say "enderio priority 1 100 8 west 7"
say "enderio config 1 100 8 west selffeed on"
say "enderio tier 1 100 8 enhanced_item"
# The readout after a chat marker: `ctl messages` is newest first and chat
# commands queue, so a marker sent after the command bounds exactly its lines
# (they sit older than the marker in the newest-first reply).
readout() {
    local marker="E2E-$1" lines
    say "say $marker"
    for _ in $(seq 1 80); do
        ctl wait 1 >/dev/null
        lines=$(ctl messages 80 | jq -r '.chat[]' \
            | awk -v m="$marker" '$0 ~ m {found=1; next} found && /^Conduit: / {print}' \
            | head -8 | tac)
        if [ "$(printf '%s\n' "$lines" | wc -l)" = 8 ]; then
            printf '%s\n' "$lines"
            return 0
        fi
    done
    return 1
}
say "enderio info 1 100 8"
w_info=$(readout W-INFO) || fail "the info command did not print a complete eight-line readout: '$w_info'"
echo "  info command:"
printf '    %s\n' "$w_info"
ctl give enderio:conduit_probe 1 >/dev/null
ctl wait 3
ctl select enderio:conduit_probe >/dev/null \
    || fail "the conduit probe is not in the hotbar to hold: $(ctl inventory | jq -c '.counts // .')"
ctl command "execute in minecraft:the_end run tp @s 1.5 100 6.5" >/dev/null
ctl wait 5
ctl look-at block 1 100 8 >/dev/null
ctl wait 5
ctl interact 1 100 8 >/dev/null
w_probe=$(readout W-PROBE) || fail "the probe did not print a complete eight-line readout: '$w_probe'"
echo "  probe click:"
printf '    %s\n' "$w_probe"
[ "$w_probe" = "$w_info" ] \
    || fail "the probe's readback differs from the info command's: '$w_probe' vs '$w_info'"
case "$(ctl screen)" in
    *"Ender IO Conduit"*) fail "the conduit screen opened under the probe: onItemUseFirst did not intercept" ;;
esac
# Differential 1: a fresh conduit reads its defaults back the same way.
ctl command "execute in minecraft:the_end run tp @s 5.5 100 6.5" >/dev/null
ctl wait 5
ctl look-at block 5 100 8 >/dev/null
ctl wait 5
say "enderio info 5 100 8"
w_default_info=$(readout W-FRESH-INFO) || fail "the fresh conduit's info did not print eight lines: '$w_default_info'"
ctl interact 5 100 8 >/dev/null
w_default_probe=$(readout W-FRESH-PROBE) || fail "the probe on the fresh conduit printed no complete readout: '$w_default_probe'"
echo "  fresh conduit info:  $(printf '%s' "$w_default_info" | head -1) ... $(printf '%s' "$w_default_info" | grep '^Conduit: tier')"
echo "  fresh conduit probe: $(printf '%s' "$w_default_probe" | head -1) ... $(printf '%s' "$w_default_probe" | grep '^Conduit: tier')"
[ "$w_default_probe" = "$w_default_info" ] \
    || fail "the probe's fresh-conduit readback differs from info's: '$w_default_probe' vs '$w_default_info'"
# Differential 2: a non-conduit block gets no readback at all.
ctl command "execute in minecraft:the_end run tp @s 7.5 100 6.5" >/dev/null
ctl wait 5
ctl look-at block 7 100 8 >/dev/null
ctl wait 5
w_before=$(ctl messages 60 | jq -r '.chat[]' | grep '^Conduit: ' | head -10)
ctl interact 7 100 8 >/dev/null
ctl wait 8
w_after=$(ctl messages 60 | jq -r '.chat[]' | grep '^Conduit: ' | head -10)
if [ "$w_after" != "$w_before" ]; then
    fail "the probe printed a conduit readback on a stone block: $w_after"
fi
echo "  stone block: no conduit readback"

echo "== AD: a bundle holds an item and a fluid conduit; each moves its own resource =="
# The rig at (44..46,-2) on x and (45,-3..-1) on z: chest - bundle - chest, and
# tank - bundle - tank. The bundle starts as the item conduit (the host) and a
# fluid conduit is added to it by right-clicking it with the fluid conduit item
# held (upstream `ConduitBundleBlock.useItemOn` -> `addConduit`); the extra lives
# in the block entity's `Conduits` list beside the host's legacy keys. Both
# entries then work in the same run: 5 stone west -> east, 2000 mB water
# north -> south, and the drawn state is the union of both kinds' faces.
# The conduit stands alone for the add click (a tank beside it would take the
# click's ray, as the facade leg AA found); the rest of the rig is built after.
block_at 45 -2 enderio:conduit
ctl wait 5
say "enderio config 45 100 -2 west redstone always_active"
say "enderio config 45 100 -2 east insert on"
ctl wait 2
# The host is one conduit until the fluid one is clicked on.
ad_single=$(state 45 100 -2)
echo "  before the add: $ad_single"
# Survival for the click: upstream's addConduit consumes the item outside
# creative (the same rule the facade leg AA proves), restored after.
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
ctl give enderio:fluid_conduit 1 >/dev/null
ctl wait 2
ctl select enderio:fluid_conduit >/dev/null \
    || fail "the fluid conduit item is not in the hotbar to hold: $(ctl inventory | jq -c '.counts // .')"
ctl command "execute in minecraft:the_end run tp @s 45.5 100 -0.5" >/dev/null
ctl wait 4
ad_held() { ctl inventory | jq '.counts["enderio:fluid_conduit"] // 0'; }
ad_before=$(ad_held)
ad_click=$(ctl interact 45 100 -2 south) || fail "the fluid conduit add failed: $ad_click"
echo "  add click reply: $ad_click"
ctl wait 5
ad_after=$(ad_held)
echo "  fluid conduit items $ad_before -> $ad_after"
[ "$ad_after" = "$((ad_before - 1))" ] \
    || fail "the add click did not consume exactly one conduit item: $ad_before -> $ad_after"
ctl command "gamemode creative @s" >/dev/null
ctl wait 2
# Build the rest of the rig now that the click has landed.
ctl command "execute in minecraft:the_end run tp @s 45.5 100 -4.5" >/dev/null
block_at 44 -2 minecraft:chest
block_at 46 -2 minecraft:chest
block_at 45 -3 enderio:fluid_tank
block_at 45 -1 enderio:fluid_tank
ctl wait 4
ctl container 44 100 -2 minecraft:stone 5 >/dev/null
tank_clear 45 100 -3
tank_set 45 100 -3 2000
ctl wait 2
# The fluid entry's own per-side config, addressed by the kind argument.
say "enderio config 45 100 -2 fluid north redstone always_active"
say "enderio config 45 100 -2 fluid south insert on"
ctl wait 2
say "enderio info 45 100 -2"
ctl wait 3
# The newest 18 chat lines are the two groups (header + eight lines each),
# newest first; the buffer's older lines are not read.
ad_chat=$(ctl messages 18 | jq -r '.chat[]')
# Here-strings, not pipes: grep exits at its first match and a piped writer
# would die of SIGPIPE under `set -o pipefail` (a measured harness flake).
grep -m1 '^Conduit item:' <<<"$ad_chat" || fail "info has no item group"
grep -m1 '^Conduit fluid:' <<<"$ad_chat" || fail "info has no fluid group"
grep -q 'Conduit: config.*insert east' <<<"$ad_chat" \
    || fail "the item entry does not read insert east"
grep -q 'Conduit: config.*insert south' <<<"$ad_chat" \
    || fail "the fluid entry does not read insert south"
# Both kinds move in the same run.
ctl wait 45
ad_item=$(count 46 100 -2 minecraft:stone)
ad_fluid=$(tank_fluid 45 100 -1)
echo "  item target: $ad_item stone, fluid target: $ad_fluid mB"
[ "$ad_item" = 5 ] || fail "the bundle's item conduit moved $ad_item stone (want 5)"
[ "$ad_fluid" = 2000 ] || fail "the bundle's fluid conduit moved $ad_fluid mB (want 2000)"
# The one drawn state is the union: every face any conduit connects.
ad_state=$(state 45 100 -2)
echo "  bundle state: $ad_state"
case "$ad_state" in
    *"east=true"*"north=true"*"south=true"*"west=true"*) ;;
    *) fail "the bundle's drawn state misses a kind's face: $ad_state" ;;
esac
if [ "$SELFTEST" = 1 ]; then
    if [ "$ad_item" = 5 ] && [ "$ad_fluid" = 2000 ]; then
        fail "SELFTEST: the bundle moved 5 items and 2000 mB, so the check is alive (selftest, must fail)"
    fi
fi
# The frame with both kinds' arms, read-open after the run, from the one spot
# with a clear line to the bundle (the south tank's top).
ctl command "execute in minecraft:the_end run tp @s 45.5 101 -0.5" >/dev/null
ctl wait 2
ctl look-at block 45 100 -2 >/dev/null
ctl wait 3
ctl screenshot "$SHOTDIR/bundle-ad.png" >/dev/null
echo "  bundle screenshot: $SHOTDIR/bundle-ad.png"
# The south tank sits on the line from every ground spot to the bundle's
# south face, so the click ray would hit the tank (measured, run 50202938070:
# the wrench reply showed an unchanged block and no item came back). Break it
# in creative for the click and put it back before the post-removal legs.
ctl break 45 100 -1 >/dev/null
ctl wait 3
# The sneak-wrench removes the newest conduit (the fluid one; the pin has one
# block shape, so the port cannot select the hit conduit as upstream does) and
# hands its item back to a survival player, then the item conduit keeps working
# while the fluid stops.
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
ctl give enderio:yeta_wrench 1 >/dev/null
ctl wait 2
ctl select enderio:yeta_wrench >/dev/null \
    || fail "the Yeta Wrench is not in the hotbar to hold: $(ctl inventory | jq -c '.counts // .')"
# Stand where the south tank was: with it gone, the bundle's south face is the
# first block on the ray from the floor.
ctl command "execute in minecraft:the_end run tp @s 45.5 100 -0.5" >/dev/null
ctl wait 4
ad_back_before=$(ctl inventory | jq '.counts["enderio:fluid_conduit"] // 0')
ad_wrench=$(ctl interact 45 100 -2 south --sneak) || fail "the sneak-wrench interact failed: $ad_wrench"
echo "  sneak-wrench reply: $ad_wrench"
echo "  player after the wrench: $(ctl state | jq -c '.player // .')"
ctl wait 4
say "enderio info 45 100 -2"
ctl wait 3
# One entry left: the newest eight lines are its group, with no kind header.
ad_chat2=$(ctl messages 8 | jq -r '.chat[]')
grep -q 'Conduit: config.*insert east' <<<"$ad_chat2" \
    || fail "the item conduit left with the wrench"
if grep -q '^Conduit [a-z_]*:' <<<"$ad_chat2"; then
    fail "the fluid conduit survived the sneak-wrench"
fi
ad_back_after=$(ctl inventory | jq '.counts["enderio:fluid_conduit"] // 0')
echo "  fluid conduit items handed back: $ad_back_before -> $ad_back_after"
[ "$ad_back_after" = "$((ad_back_before + 1))" ] \
    || fail "the removed fluid conduit was not handed back: $ad_back_before -> $ad_back_after"
ctl command "gamemode creative @s" >/dev/null
ctl wait 2
# The standing item conduit still moves; the removed fluid one no longer does.
# The south tank goes back (it was only out of the click's way) and is cleared:
# the removed fluid conduit must not refill it.
block_at 45 -1 enderio:fluid_tank
ctl wait 3
ctl container 44 100 -2 minecraft:stone 5 >/dev/null
tank_clear 45 100 -1
tank_set 45 100 -3 2000
ctl wait 45
ad_item2=$(count 46 100 -2 minecraft:stone)
ad_fluid2=$(tank_fluid 45 100 -1)
echo "  after the wrench: item target $ad_item2 stone, fluid target $ad_fluid2 mB"
[ "$ad_item2" = 10 ] || fail "the item conduit stopped after the wrench removal (target $ad_item2, want 10)"
[ "$ad_fluid2" = 0 ] || fail "the removed fluid conduit still moved $ad_fluid2 mB"

echo "== AC: a conduit placed into water is waterlogged; breaking it gives the water back =="
# The conduit block has not been waterloggable since slice 1; upstream's
# ConduitBundleBlock is a SimpleWaterloggedBlock, so a placement into water
# takes WATERLOGGED=true and the pin derives the state's fluid from that
# property - the break then leaves the water. A dry placement is the control
# (waterlogged=false, break leaves air), and the two breaks are the
# differential. The water sits in a one-block basin at (72,100,-8) (stone
# walls around it on the arena floor) so it cannot spread into the control.
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
ctl give enderio:conduit 3 >/dev/null
ctl wait 3
ctl select enderio:conduit >/dev/null \
    || fail "the conduit is not in the hotbar to place: $(ctl inventory | jq -c '.counts // .')"
# Dry control: the same placement on the stone floor, no water.
ctl command "execute in minecraft:the_end run tp @s 70.5 100 -6.5" >/dev/null
ctl wait 4
ctl place 70 100 -8 --item enderio:conduit >/dev/null || fail "the dry conduit could not be placed"
ctl wait 4
ac_dry=$(state 70 100 -8)
echo "  dry placement: $ac_dry"
case "$ac_dry" in
    *"waterlogged=false"*) ;;
    *) fail "a dry placement is waterlogged: $ac_dry" ;;
esac
ctl break 70 100 -8 >/dev/null || fail "the dry conduit did not break"
ctl wait 4
ac_dry_after=$(ctl block 70 100 -8 | jq -r '.block')
echo "  broken dry conduit leaves: $ac_dry_after"
[ "$ac_dry_after" = "minecraft:air" ] || fail "the dry conduit left $ac_dry_after, not air"
# The water pool at (72,100,-8) on the arena floor, and two probes in it:
# first the property written by setblock (the state, its fluid and the break
# alone), then a real placement (the state_for_placement hook). The pool is
# not walled, so the probes run within a few ticks (water spreads after 5)
# and the area is swept clean afterwards.
ctl command "execute in minecraft:the_end run tp @s 72.5 100 -6.5" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run setblock 72 100 -8 minecraft:water" >/dev/null
ctl wait 1
echo "  water before the probes: $(state 72 100 -8)"
# Probe 1: the property itself, written by setblock, then its fluid read by
# the break. This separates the block-state/fluid half from placement.
ctl command "execute in minecraft:the_end run setblock 72 100 -8 enderio:conduit[waterlogged=true]" >/dev/null
ctl wait 2
ac_set=$(state 72 100 -8)
echo "  setblock waterlogged state: $ac_set"
case "$ac_set" in
    *"waterlogged=true"*) ;;
    *) fail "the declared waterlogged property did not take: $ac_set" ;;
esac
ctl wait 4
echo "  setblock state after 4 ticks: $(state 72 100 -8)"
ctl break 72 100 -8 >/dev/null || fail "the setblock waterlogged conduit did not break"
ctl wait 4
ac_set_after=$(ctl block 72 100 -8 | jq -r '.block')
echo "  broken setblock waterlogged conduit leaves: $ac_set_after"
[ "$ac_set_after" = "minecraft:water" ] || fail "the waterlogged conduit's water did not return (setblock probe): $ac_set_after"
ctl command "execute in minecraft:the_end run fill 69 100 -10 75 100 -6 minecraft:air" >/dev/null
ctl wait 2
# Probe 2: a real placement into the water.
ctl command "execute in minecraft:the_end run setblock 72 100 -8 minecraft:water" >/dev/null
ctl wait 1
ac_reply=$(ctl place 72 100 -8 --item enderio:conduit) || fail "the conduit could not be placed into the water: $ac_reply"
echo "  place reply: $ac_reply"
echo "  state right after placement: $(state 72 100 -8)"
ctl wait 4
ac_wet=$(state 72 100 -8)
echo "  placement into water: $ac_wet"
case "$ac_wet" in
    *"waterlogged=true"*) ;;
    *) fail "a conduit placed into water is not waterlogged: $ac_wet" ;;
esac
if [ "$SELFTEST" = 1 ]; then
    case "$ac_wet" in
        *"waterlogged=true"*) fail "SELFTEST: the conduit placed into water is waterlogged, so the check is alive (selftest, must fail)" ;;
    esac
fi
ctl break 72 100 -8 >/dev/null || fail "the waterlogged conduit did not break"
ctl wait 4
ac_wet_after=$(ctl block 72 100 -8 | jq -r '.block')
echo "  broken waterlogged conduit leaves: $ac_wet_after"
[ "$ac_wet_after" = "minecraft:water" ] || fail "the waterlogged conduit's water did not return: $ac_wet_after"
# Sweep the pool away again.
ctl command "execute in minecraft:the_end run fill 69 100 -10 75 100 -6 minecraft:air" >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 2

echo "== AA: a facade covers one conduit face; the conduit still moves; breaking returns it =="
# The rig at (19..21,-6): chest - conduit - chest, the one-way settings of A.
# The facade is applied by right-clicking one face with the facade item held
# (upstream's `addFacade`); the block's facade_<face> property is the model's
# selector and the saved item lives in the block entity. The conduit keeps
# moving items under it (a cover is not a capability), and breaking the block
# returns the facade item through its loot table. The facade is applied while
# the conduit stands alone: a chest beside it would take the click's ray.
block_at 20 -6 enderio:conduit
ctl wait 4
# No-facade control: a fresh conduit shows no plate on any face.
aa_bare=$(state 20 100 -6)
echo "  no facade: $aa_bare"
case "$aa_bare" in
    enderio:conduit*) ;;
    *) fail "the conduit did not place at 20 100 -6 ($aa_bare)" ;;
esac
for face in down up north south west east; do
    case "$aa_bare" in
        *"facade_$face=false"*) ;;
        *) fail "the fresh conduit does not show facade_$face=false: $aa_bare" ;;
    esac
done
# Survival: upstream's `addFacade` consumes the item only outside creative,
# and a creative break drops nothing - the consume and the loot are asserted
# here, so the whole leg runs in survival (restored to creative at its end).
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
ctl give enderio:conduit_facade 2 >/dev/null
ctl wait 3
ctl select enderio:conduit_facade >/dev/null \
    || fail "the facade item is not in the hotbar to hold: $(ctl inventory | jq -c '.counts // .')"
ctl command "execute in minecraft:the_end run tp @s 22.5 100 -5.5" >/dev/null
ctl wait 4
aa_held() { ctl inventory | jq '.counts["enderio:conduit_facade"] // 0'; }
aa_before=$(aa_held)
aa_click=$(ctl interact 20 100 -6 east) || fail "the facade interact failed: $aa_click"
echo "  facade click reply: $aa_click"
ctl wait 5
aa_after=$(aa_held)
echo "  facade items $aa_before -> $aa_after; state: $(state 20 100 -6)"
[ "$aa_after" = "$((aa_before - 1))" ] \
    || fail "the facade click did not consume exactly one item: $aa_before -> $aa_after"
case "$(state 20 100 -6)" in
    *"facade_east=true"*) ;;
    *) fail "the east face does not show its facade: $(state 20 100 -6)" ;;
esac
for face in down up north south west; do
    case "$(state 20 100 -6)" in
        *"facade_$face=false"*) ;;
        *) fail "the facade leaked onto the $face face: $(state 20 100 -6)" ;;
    esac
done
if [ "$SELFTEST" = 1 ]; then
    case "$(state 20 100 -6)" in
        *"facade_east=true"*) fail "SELFTEST: the east face shows its facade (facade_east=true), so the check is alive (selftest, must fail)" ;;
    esac
fi
# The server-only apply must not let the predicted off-hand click open the
# conduit screen as well (the probe's measured double click, 0.2.12).
aa_screen=$(ctl screen)
echo "  screen after the facade click: $aa_screen"
case "$aa_screen" in
    *"Ender IO Conduit"*) fail "the conduit screen opened under the facade click: $aa_screen" ;;
esac
# The plate itself: one frame of the covered face, read-open after the run.
ctl command "execute in minecraft:the_end run tp @s 23.5 100 -5.5" >/dev/null
ctl wait 3
ctl look-at block 20 100 -6 east >/dev/null
ctl wait 3
ctl screenshot "$SHOTDIR/facade-aa.png" >/dev/null
echo "  facade screenshot: $SHOTDIR/facade-aa.png"
# The cover is no capability: the chest rig moves its 5 stone and then a
# second 5 under the facade (10 in the target).
block_at 19 -6 minecraft:chest
block_at 21 -6 minecraft:chest
ctl wait 4
ctl container 19 100 -6 minecraft:stone 5 >/dev/null
say "enderio config 20 100 -6 west redstone always_active"
say "enderio config 20 100 -6 east insert on"
ctl wait 45
aa_first=$(count 21 100 -6 minecraft:stone)
echo "  first move under the facade: target $aa_first stone, source $(count 19 100 -6 minecraft:stone)"
[ "$aa_first" = 5 ] || fail "the facaded conduit moved $aa_first stone (want 5)"
ctl container 19 100 -6 minecraft:stone 5 >/dev/null
ctl wait 45
aa_moved=$(count 21 100 -6 minecraft:stone)
echo "  second move under the facade: target $aa_moved stone, source $(count 19 100 -6 minecraft:stone)"
[ "$aa_moved" = 10 ] || fail "the facaded conduit moved nothing more (target $aa_moved, want 10)"
# Breaking it returns both the conduit and the facade item.
ctl command "execute in minecraft:the_end run tp @s 20.5 100 -6.5" >/dev/null
ctl wait 3
aa_break=$(ctl break 20 100 -6) || fail "the break of the facaded conduit failed: $aa_break"
echo "  break reply: $(jq -c '{block, drops, items_left_on_ground}' <<<"$aa_break")"
jq -e '.drops["enderio:conduit_facade"] >= 1' <<<"$aa_break" >/dev/null \
    || fail "the facaded conduit did not return its facade item: $aa_break"
jq -e '.drops["enderio:conduit"] >= 1' <<<"$aa_break" >/dev/null \
    || fail "the facaded conduit did not return the conduit itself: $aa_break"
# No-facade control for the break: a bare conduit drops the conduit and no facade.
block_at 24 -6 enderio:conduit
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s 24.5 100 -6.5" >/dev/null
ctl wait 2
ab_break=$(ctl break 24 100 -6) || fail "the break of the bare conduit failed: $ab_break"
ctl command "gamemode creative @s" >/dev/null
echo "  bare break reply: $(jq -c '{block, drops}' <<<"$ab_break")"
jq -e '(.drops["enderio:conduit_facade"] // 0) == 0' <<<"$ab_break" >/dev/null \
    || fail "a bare conduit dropped a facade item: $ab_break"
jq -e '.drops["enderio:conduit"] >= 1' <<<"$ab_break" >/dev/null \
    || fail "the bare conduit did not drop itself: $ab_break"

echo "== AB: the Yeta Wrench cuts a connection, re-enables it, and hides a facade from the break =="
# The rig at (30..32,-6): chest - conduit - chest, the one-way settings of A.
# The conduit's face is clicked from ON TOP of the chest: its 3 px core outline
# is only visible from there once the chest sits beside it (a floor-level ray
# stops at the chest). The wrench click cuts east (upstream
# `ConnectionStatus.DISABLED`), the info readout names it, the cut face moves
# nothing, and the second click reconnects and moves again.
block_at 30 -6 minecraft:chest
block_at 31 -6 enderio:conduit
block_at 32 -6 minecraft:chest
ctl wait 4
ctl container 30 100 -6 minecraft:stone 5 >/dev/null
say "enderio config 31 100 -6 west redstone always_active"
say "enderio config 31 100 -6 east insert on"
ctl wait 45
ab_first=$(count 32 100 -6 minecraft:stone)
echo "  before the wrench: target $ab_first stone"
[ "$ab_first" = 5 ] || fail "the wrench rig did not move its 5 stone first (target $ab_first)"
ctl give enderio:yeta_wrench 1 >/dev/null
ctl wait 3
ctl select enderio:yeta_wrench >/dev/null \
    || fail "the Yeta Wrench is not in the hotbar to hold: $(ctl inventory | jq -c '.counts // .')"
ctl command "execute in minecraft:the_end run tp @s 32.5 101 -5.5" >/dev/null
ctl wait 4
ab_click=$(ctl interact 31 100 -6 east) || fail "the wrench interact failed: $ab_click"
ctl wait 4
ab_state=$(state 31 100 -6)
echo "  wrench click reply: $(jq -c '{changed, state: .block.state}' <<<"$ab_click" 2>/dev/null || echo "$ab_click")"
echo "  state after the wrench: $ab_state"
case "$ab_state" in
    *"east=false"*) ;;
    *) fail "the wrench did not cut the east connection: $ab_state" ;;
esac
say "enderio info 31 100 -6"
ctl wait 3
ab_links=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: links' || true)
echo "  $ab_links"
case "$ab_links" in
    *"disabled east"*) ;;
    *) fail "the info readout does not name the disabled east face: '$ab_links'" ;;
esac
if [ "$SELFTEST" = 1 ]; then
    case "$ab_state" in
        *"east=true"*) fail "SELFTEST: the wrench did not cut east (east=true), so the check is alive (selftest, must fail)" ;;
    esac
fi
ab_screen=$(ctl screen)
echo "  screen after the wrench click: $ab_screen"
case "$ab_screen" in
    *"Ender IO Conduit"*) fail "the conduit screen opened under the wrench click: $ab_screen" ;;
esac
# The cut face is out of the network: a second 5 stone does not move.
ctl container 30 100 -6 minecraft:stone 5 >/dev/null
ctl wait 45
ab_held=$(count 32 100 -6 minecraft:stone)
echo "  with east cut: target $ab_held stone (want 5), source $(count 30 100 -6 minecraft:stone)"
[ "$ab_held" = 5 ] || fail "a cut connection still moved items (target $ab_held, want 5)"
# The second click takes the cut back: the pending stone moves.
ab_click2=$(ctl interact 31 100 -6 east) || fail "the second wrench interact failed: $ab_click2"
ctl wait 45
ab_after=$(count 32 100 -6 minecraft:stone)
echo "  after the second wrench: target $ab_after stone (want 10)"
[ "$ab_after" = 10 ] || fail "the re-enabled connection moved nothing more (target $ab_after, want 10)"
case "$(state 31 100 -6)" in
    *"east=true"*) ;;
    *) fail "the second wrench did not restore east: $(state 31 100 -6)" ;;
esac
# The hidden facade: with a hide_facades item held (the wrench) the break
# returns the conduit and not the facade; the same facaded shape broken while
# holding the facade item returns it (control). Survival: a creative break
# drops nothing.
hide_rig() { # hide_rig X: conduit at X,-6, facade on north, then the caller holds an item and breaks
    block_at "$1" -6 enderio:conduit
    ctl wait 4
    ctl command "execute in minecraft:the_end run tp @s ${1}.5 100 -7.5" >/dev/null
    ctl wait 3
    ctl give enderio:conduit_facade 2 >/dev/null
    ctl wait 3
    ctl select enderio:conduit_facade >/dev/null \
        || fail "the facade item is not in the hotbar to hold: $(ctl inventory | jq -c '.counts // .')"
    local reply
    reply=$(ctl interact "$1" 100 -6 north) || fail "the facade interact at $1 failed: $reply"
    ctl wait 4
    case "$(state "$1" 100 -6)" in
        *"facade_north=true"*) ;;
        *) fail "the facade did not cover north at $1: $(state "$1" 100 -6)" ;;
    esac
}
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
hide_rig 34
ab_control=$(ctl break 34 100 -6) || fail "the control break failed: $ab_control"
echo "  control break reply (facade held): $(jq -c '{block, drops}' <<<"$ab_control")"
jq -e '.drops["enderio:conduit_facade"] >= 1' <<<"$ab_control" >/dev/null \
    || fail "the control break did not return the facade: $ab_control"
hide_rig 36
ctl select enderio:yeta_wrench >/dev/null || fail "the wrench is not in the hotbar to hold"
ctl wait 2
ab_hidden=$(ctl break 36 100 -6) || fail "the wrench break failed: $ab_hidden"
ctl command "gamemode creative @s" >/dev/null
echo "  wrench break reply (facade hidden): $(jq -c '{block, drops, items_left_on_ground}' <<<"$ab_hidden")"
jq -e '(.drops["enderio:conduit_facade"] // 0) == 0' <<<"$ab_hidden" >/dev/null \
    || fail "the wrench break returned the hidden facade: $ab_hidden"
jq -e '.drops["enderio:conduit"] >= 1' <<<"$ab_hidden" >/dev/null \
    || fail "the wrench break did not return the conduit: $ab_hidden"

echo "== Y: the energy conduit moves FE from an extract side to an insert side =="
# The rig at z=-8: capacitor bank (10) - energy conduit (11) - capacitor bank
# (12). `set` writes the bank's saved buffer; a plain read reports stored and
# capacity; `push` calls the ENERGY capability on one side, as a neighbour
# machine does. The newest `Energy at` line in the chat window is the answer.
bank_energy() { # X Y Z -> stored FE (the chat list is newest first)
    say "enderio energy $1 $2 $3"
    ctl wait 2 >/dev/null
    ctl messages 30 | jq -r '.chat[]' | grep -m1 '^Energy at' \
        | sed -nE 's/.*: ([0-9]+)\/[0-9]+ FE.*/\1/p'
}
bank_set() { say "enderio energy $1 $2 $3 set $4"; ctl wait 1 >/dev/null; }
block_at 10 -8 enderio:basic_capacitor_bank
block_at 12 -8 enderio:basic_capacitor_bank
block_at 11 -8 enderio:energy_conduit
ctl wait 5
case "$(state 11 100 -8)" in
    enderio:energy_conduit*) echo "  energy conduit state: $(state 11 100 -8)" ;;
    *) fail "the energy conduit did not place at 11 100 -8 ($(state 11 100 -8))" ;;
esac
# One-way rig: west pulls from the source bank, east pushes into the consumer.
say "enderio config 11 100 -8 west insert off"
say "enderio config 11 100 -8 east extract off"
ctl wait 2
y_before=$(bank_energy 12 100 -8)
bank_set 10 100 -8 8000
ctl wait 5
y_after=$(bank_energy 12 100 -8)
y_source=$(bank_energy 10 100 -8)
echo "  consumer before: ${y_before:-unread}, after: ${y_after:-unread}; source after: ${y_source:-unread}"
[ "${y_before:-}" = 0 ] || fail "the consumer bank held '${y_before:-unread}' FE before the conduit ran"
[ "${y_after:-0}" -gt 0 ] || fail "the energy conduit moved no FE to the consumer bank"
[ "${y_source:-1}" = 0 ] || fail "the source bank kept ${y_source:-unread} FE after the one-way move"
# Control: no conduit between the banks moves nothing either way.
ctl command "execute in minecraft:the_end run setblock 11 100 -8 minecraft:air" >/dev/null
bank_set 12 100 -8 0
bank_set 10 100 -8 8000
ctl wait 10
y_gap=$(bank_energy 12 100 -8)
y_gap_source=$(bank_energy 10 100 -8)
echo "  no conduit: consumer $y_gap, source $y_gap_source"
[ "$y_gap" = 0 ] || fail "the consumer bank charged through a gap: $y_gap FE"
[ "$y_gap_source" = 8000 ] || fail "the source bank lost FE with no conduit: $y_gap_source"
# The capability proxy: a neighbour's push into an extract side goes straight
# to the network's insert side, inside the caller's transaction. The fresh
# conduit is configured one-way again so the tick cannot drain the consumer.
block_at 11 -8 enderio:energy_conduit
ctl wait 5
say "enderio config 11 100 -8 west insert off"
say "enderio config 11 100 -8 east extract off"
ctl wait 2
bank_set 10 100 -8 0
bank_set 12 100 -8 0
say "enderio energy 11 100 -8 push west 4000"
ctl wait 2
y_push=$(bank_energy 12 100 -8)
echo "  push west 4000: consumer $y_push"
[ "$y_push" = 4000 ] || fail "the conduit proxy delivered $y_push FE, expected 4000"
say "enderio config 11 100 -8 west extract off"
bank_set 12 100 -8 0
say "enderio energy 11 100 -8 push west 4000"
ctl wait 2
y_refused=$(bank_energy 12 100 -8)
echo "  push west with extract off: consumer $y_refused"
[ "$y_refused" = 0 ] || fail "a push into a non-extract side delivered $y_refused FE"
say "enderio config 11 100 -8 west extract on"
ctl wait 2
# The rig's frame in the same e2e leg (read-open locally, then deleted).
ctl screenshot "$SHOTDIR/energy-y.png" >/dev/null
echo "  energy screenshot: $SHOTDIR/energy-y.png"

echo "== Z: the fluid conduit moves fluid from an extract side to an insert side =="
# The rig at z=-10: fluid tank (10) - fluid conduit (11) - fluid tank (12).
# `set` fills through the pin's FLUIDS capability, `clear` drains, a plain
# read reports tank 0. The newest `Fluid at` chat line is the answer.
block_at 10 -10 enderio:fluid_tank
block_at 12 -10 enderio:fluid_tank
block_at 11 -10 enderio:fluid_conduit
ctl wait 5
case "$(state 11 100 -10)" in
    enderio:fluid_conduit*) echo "  fluid conduit state: $(state 11 100 -10)" ;;
    *) fail "the fluid conduit did not place at 11 100 -10 ($(state 11 100 -10))" ;;
esac
# One-way rig: west pulls from the source tank, east pushes into the consumer.
# (A fresh fluid conduit inserts nowhere and extracts on every side under
# `never_active`, upstream's defaults, so both are set here.)
say "enderio config 11 100 -10 west insert off"
say "enderio config 11 100 -10 east extract off"
say "enderio config 11 100 -10 east insert on"
say "enderio config 11 100 -10 west redstone always_active"
ctl wait 2
tank_clear 12 100 -10
tank_clear 10 100 -10
z_before=$(tank_fluid 12 100 -10)
echo "  consumer before: ${z_before:-unread} mB; source read $(tank_fluid 10 100 -10) mB"
[ "${z_before:-}" = 0 ] || fail "the consumer tank held '${z_before:-unread}' mB before the conduit ran"
tank_set 10 100 -10 2000
# Poll once per tick: with a 5-tick cycle and a poll shorter than it, the
# first non-zero reading is exactly one cycle's budget (1000 mB).
z_jump=0
for _ in $(seq 1 40); do
    ctl wait 1
    now=$(tank_fluid 12 100 -10)
    if [ "${now:-0}" -gt 0 ]; then z_jump=$now; break; fi
done
echo "  first cycle jump: $z_jump (source now $(tank_fluid 10 100 -10))"
[ "$z_jump" = 1000 ] \
    || fail "the first fluid cycle moved $z_jump mB, not the conduit's exact 1000 (200 mB/tick x 5 ticks)"
if [ "$SELFTEST" = 1 ]; then
    [ "${z_jump:-0}" = 0 ] || fail "SELFTEST: the consumer tank holds $z_jump mB, so the check is alive (selftest, must fail)"
fi
ctl wait 20
z_after=$(tank_fluid 12 100 -10)
z_source=$(tank_fluid 10 100 -10)
echo "  consumer after: $z_after, source after: $z_source"
[ "$z_after" = 2000 ] || fail "the consumer tank holds $z_after mB, not the source's 2000"
[ "$z_source" = 0 ] || fail "the source tank kept $z_source mB after the one-way move"
# Control: no conduit between the tanks moves nothing.
ctl command "execute in minecraft:the_end run setblock 11 100 -10 minecraft:air" >/dev/null
tank_clear 12 100 -10
tank_set 10 100 -10 2000
ctl wait 15
z_gap=$(tank_fluid 12 100 -10)
z_gap_source=$(tank_fluid 10 100 -10)
echo "  no conduit: consumer $z_gap, source $z_gap_source"
[ "$z_gap" = 0 ] || fail "the consumer tank filled through a gap: $z_gap mB"
[ "$z_gap_source" = 2000 ] || fail "the source tank lost fluid with no conduit: $z_gap_source mB"
# Restore the conduit for the frame, stand beside the rig and look at it.
block_at 11 -10 enderio:fluid_conduit
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 11.5 100 -7.5" >/dev/null
ctl wait 3
ctl look-at block 11 100 -10 >/dev/null
ctl wait 3
ctl screenshot "$SHOTDIR/fluid-z.png" >/dev/null
echo "  fluid screenshot: $SHOTDIR/fluid-z.png"

echo "== X: the redstone conduit carries power from an extract side to an insert side =="
# The rig at z=-6: redstone block (10) - redstone conduit (11) - redstone lamp
# (12). The lamp is read by its own lit property.
block_at 10 -6 minecraft:redstone_block
block_at 12 -6 minecraft:redstone_lamp
ctl command "execute in minecraft:the_end run setblock 11 100 -6 minecraft:air" >/dev/null
ctl wait 5
x_lamp() { state 12 100 -6; }
case "$(x_lamp)" in
    *"lit=true"*) fail "the lamp is lit with no conduit between it and the redstone block: $(x_lamp)" ;;
esac
echo "  no conduit (air) between source and lamp: lamp $(x_lamp)"
block_at 11 -6 enderio:redstone_conduit
ctl wait 5
case "$(x_lamp)" in
    *"lit=true"*) fail "the lamp lit with the fresh conduit's insert toggle off: $(x_lamp)" ;;
esac
echo "  fresh conduit (insert off): lamp $(x_lamp)"
say "enderio config 11 100 -6 east insert on"
ctl wait 5
case "$(x_lamp)" in
    *"lit=true"*) fail "the lamp lit although insert (green) and extract (red) channels differ: $(x_lamp)" ;;
esac
echo "  insert on, red extract / green insert: lamp $(x_lamp)"
say "enderio channel 11 100 -6 east insert red"
for _ in $(seq 1 40); do
    ctl wait 1
    case "$(x_lamp)" in *"lit=true"*) break ;; esac
done
echo "  after the insert channel is red: lamp $(x_lamp)"
case "$(x_lamp)" in
    *"lit=true"*) ;;
    *) fail "the lamp stayed unlit although the conduit's insert channel matched: $(x_lamp)" ;;
esac
if [ "$SELFTEST" = 1 ]; then
    case "$(x_lamp)" in
        *"lit=true"*) fail "SELFTEST: the redstone lamp is lit ($(x_lamp)), so the check is alive (selftest, must fail)" ;;
    esac
fi
say "enderio info 11 100 -6"
ctl wait 4
x_info=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: channels' || true)
echo "  $x_info"
case "$x_info" in
    *"west=extract:red"*) ;;
    *) fail "the info channel line does not name the red extract default: '$x_info'" ;;
esac
# A wire beside an output side reads the conduit's power; the side is an
# output only (its extract off), so the powered wire cannot feed back. The
# wire at z=-7 is NORTH of the conduit at z=-6 (-z is north).
say "enderio config 11 100 -6 north extract off"
say "enderio config 11 100 -6 north insert on"
say "enderio channel 11 100 -6 north insert red"
ctl command "execute in minecraft:the_end run setblock 11 100 -7 minecraft:redstone_wire" >/dev/null
for _ in $(seq 1 40); do
    ctl wait 1
    case "$(state 11 100 -7)" in *"power=15"*) break ;; esac
done
echo "  wire beside the output side: $(state 11 100 -7)"
case "$(state 11 100 -7)" in
    *"power=15"*) ;;
    *) fail "the redstone wire beside the conduit's insert side reads no power: $(state 11 100 -7)" ;;
esac
# Removing the source drains the lamp and the wire.
ctl command "execute in minecraft:the_end run setblock 10 100 -6 minecraft:air" >/dev/null
for _ in $(seq 1 40); do
    ctl wait 1
    case "$(x_lamp)" in *"lit=false"*) break ;; esac
done
echo "  source removed: lamp $(x_lamp), wire $(state 11 100 -7)"
case "$(x_lamp)" in
    *"lit=false"*) ;;
    *) fail "the lamp stayed lit after the redstone block was removed: $(x_lamp)" ;;
esac
case "$(state 11 100 -7)" in
    *"power=0"*) ;;
    *) fail "the wire stayed powered after the redstone block was removed: $(state 11 100 -7)" ;;
esac

echo "== V: tier items - binder chain, recipes, and the placed enhanced conduit =="
# The crafting table at (84,-2); the rig chests at (86,-2) and (88,-2) with
# the conduit placeable at (87,-2); furnaces at z=-4.
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 composite \
    || fail "the conduit_binder_composite shaped recipe did not craft x8 with ingredients consumed"
cook_binder() { # BLOCK X LABEL TICKS
    local block=$1 x=$2 label=$3 ticks=$4
    ctl command "execute in minecraft:the_end run setblock $x 100 -4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $x 100 -4 $block" >/dev/null
    ctl wait 3
    ctl command "execute in minecraft:the_end run item replace block $x 100 -4 container.0 with enderio:conduit_binder_composite 1" >/dev/null
    ctl command "execute in minecraft:the_end run item replace block $x 100 -4 container.1 with minecraft:coal 1" >/dev/null
    ctl wait 2
    local primed
    primed=$(ctl container "$x" 100 -4 | jq -r '[.slots[] | select(.item == "enderio:conduit_binder_composite") | .count] | add // 0')
    [ "$primed" = 1 ] || fail "the $label was not primed with one composite (primed=$primed)"
    ctl wait $((ticks + 120))
    local cooked
    cooked=$(ctl container "$x" 100 -4 | jq -c '[.slots[] | select(. != null) | {item, count}]')
    echo "  $label: composite -> $cooked"
    ctl container "$x" 100 -4 | jq -e '[.slots[] | select(.item == "enderio:conduit_binder" and .count >= 2)] | length == 1' >/dev/null \
        || fail "the $label did not make binder x2: $cooked"
    ctl container "$x" 100 -4 | jq -e '[.slots[] | select(.item == "enderio:conduit_binder_composite")] | length == 0' >/dev/null \
        || fail "the $label did not consume its composite: $cooked"
}
cook_binder minecraft:furnace 84 smelting 200
cook_binder minecraft:blast_furnace 85 blasting 100
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 basic \
    || fail "the basic item_conduit recipe did not craft x8 with ingredients consumed"
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 vibrant \
    || fail "the vibrant_item_conduit recipe did not craft x8 with ingredients consumed"
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 fluid_conduit \
    || fail "the fluid_conduit recipe did not craft x8 with ingredients consumed"
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 fluid_tank \
    || fail "the fluid_tank recipe did not craft x1 with ingredients consumed"
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 facade \
    || fail "the conduit_facade recipe did not craft x1 with ingredients consumed"
# `enhanced` runs last: it parks its result in hotbar slot 0 for the placement
# below, and every case starts with `clear @s`.
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 enhanced \
    || fail "the energetic_item_conduit recipe did not craft x8 with ingredients consumed"
block_at 86 -2 minecraft:chest
block_at 88 -2 minecraft:chest
ctl wait 4
ctl container 86 100 -2 minecraft:stone 128 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 87.5 100 -0.5" >/dev/null
ctl wait 5
ctl select enderio:conduit >/dev/null || fail "the crafted enhanced conduit is not in the hotbar to place: $(ctl inventory | jq -c '.counts // .')"
ctl place 87 100 -2 --item enderio:conduit >/dev/null || fail "the crafted enhanced conduit could not be placed at 87 100 -2"
ctl wait 10
case "$(state 87 100 -2)" in
    enderio:conduit*) echo "  placed conduit state: $(state 87 100 -2)" ;;
    *) fail "the enhanced placement did not set a conduit at 87 100 -2 ($(state 87 100 -2))" ;;
esac
say "enderio info 87 100 -2"
ctl wait 4
v_tier=$(ctl messages 20 | jq -r '.chat[]' | grep -m1 'Conduit: tier' || true)
echo "  $v_tier"
[ "$v_tier" = "Conduit: tier enderio:enhanced_item 64 per 20 ticks" ] \
    || fail "the placed enhanced conduit reads tier '$v_tier', expected 'Conduit: tier enderio:enhanced_item 64 per 20 ticks'"
say "enderio config 87 100 -2 west redstone always_active"
say "enderio config 87 100 -2 east insert on"
ctl wait 4
v_jump=$(first_jump 88 100 -2 minecraft:stone 0)
echo "  enhanced first cycle jump: $v_jump (target was 0, source now $(count 86 100 -2 minecraft:stone) of 128)"
[ "$v_jump" = 64 ] \
    || fail "V's first cycle moved $v_jump stone, not the enhanced tier's exact 64"
# The capacitor chain: a given basic capacitor crafts the double-layer, which
# crafts the octadic (each recipe's ingredients consumed).
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 double_layer_capacitor \
    || fail "the double_layer_capacitor recipe did not craft x1 with ingredients consumed"
python3 "$PORT/tools/craft_tier.py" "$SOCK" "$CTL" 84 100 -2 octadic_capacitor \
    || fail "the octadic_capacitor recipe did not craft x1 with ingredients consumed"

echo "== F: a broken conduit drops itself (the 26.3 loot condition shape) =="
# 0.2.0 shipped the 1.21.1 plural `conditions` list, which 26.3 parses to false, so
# a broken conduit dropped nothing. 26.3 wants the singular typed condition. A
# creative player drops nothing by design, so this one break is made in survival.
# `ctl break` reaches only what the player can: stand on the arena floor first.
ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run setblock 2 100 3 enderio:conduit" >/dev/null
ctl wait 4
case "$(state 2 100 3)" in
    enderio:conduit*) ;;
    *) fail "F's conduit was not placed ($(state 2 100 3))" ;;
esac
ctl command "gamemode survival @s" >/dev/null
ctl wait 2
# A survival break can time out on a slow tick (measured 2026-12-22: ctl break
# exited non-zero with the reply captured and lost under `set -e`); keep the
# reply visible and retry once from beside the block before failing.
break_reply=$(ctl break 2 100 3 2>&1) || true
echo "  break reply: $(jq -c '{block, drops, items_left_on_ground}' <<<"$break_reply" 2>/dev/null || echo "$break_reply")"
if ! jq -e '.drops["enderio:conduit"] >= 1' <<<"$break_reply" >/dev/null 2>&1; then
    echo "  first break did not drop the conduit; retrying once from beside it"
    ctl command "execute in minecraft:the_end run tp @s 1.5 100 3.5" >/dev/null
    ctl wait 4
    break_reply=$(ctl break 2 100 3 2>&1) || true
    echo "  break retry reply: $(jq -c '{block, drops, items_left_on_ground}' <<<"$break_reply" 2>/dev/null || echo "$break_reply")"
fi
ctl command "gamemode creative @s" >/dev/null
jq -e '.drops["enderio:conduit"] >= 1' <<<"$break_reply" >/dev/null \
    || fail "the broken conduit dropped nothing: $break_reply"
ctl wait 4
dropped=$(ctl entities 8 minecraft:item | jq '[.entities[] | select(.item.item == "enderio:conduit")] | length')
echo "  enderio:conduit item entities: $dropped"
if [ "$dropped" -lt 1 ]; then
    # The drop can land in the player's inventory instead of staying on the
    # ground (measured 2026-12-11: `items_left_on_ground: 0` with
    # `drops: {"enderio:conduit": 1}` in the same reply); either resting
    # place proves the loot table dropped it.
    held=$(ctl inventory | jq '[.. | objects | select(.item == "enderio:conduit") | .count] | add // 0')
    echo "  enderio:conduit in player inventory: $held"
    [ "$held" -ge 1 ] || fail "no enderio:conduit item entity or inventory stack after breaking one"
fi

echo "== AZ: the soul binder binds a captured soul with cobblestone from FE =="
# The binder at (20,8): a soul vial filled by a real right click on a silverfish
# is clicked into its soul slot, cobblestone into the ingredient slot, and
# 64,000 FE pushed through its ENERGY capability binds the carried
# infested_cobblestone recipe (10,000 FE): the output appears, the vial is
# consumed into an empty one and the exact FE spend is read back. The binder at
# (22,8) is the no-energy control with a second captured soul.
binder_energy() { # X Y Z -> stored FE (the newest `Energy at ...: n/cap FE` line)
    say "enderio energy $1 $2 $3"
    ctl wait 2 >/dev/null
    # The push reply also starts with `Energy at` (and is the newest line right
    # after a push): keep only the held/capacity readout.
    ctl messages 30 | jq -r '.chat[]' \
        | sed -nE 's/^Energy at [^:]*: ([0-9]+)\/[0-9]+ FE.*/\1/p' | head -1
}
# capture_silverfish X Z: summon one silverfish by the player and capture it
# with a freshly given soul vial (a real `interact-entity` right click).
capture_silverfish() {
    local x=$1 z=$2 id left
    ctl command "execute in minecraft:the_end run kill @e[type=minecraft:silverfish]" >/dev/null
    ctl wait 2
    ctl command "execute in minecraft:the_end run summon minecraft:silverfish $x.5 100 $z.5 {NoAI:1b,Silent:1b}" >/dev/null
    ctl wait 6
    id=$(ctl entities 8 minecraft:silverfish | jq -r '.entities[0].id')
    [ -n "$id" ] && [ "$id" != null ] || fail "no silverfish to capture: $(ctl entities 8 minecraft:silverfish | jq -c '.entities')"
    ctl give enderio:soul_vial 1 >/dev/null || fail "cannot give a soul vial"
    ctl wait 3
    ctl select enderio:soul_vial >/dev/null || fail "cannot select the soul vial"
    ctl wait 2
    ctl interact-entity "$id" >/dev/null || fail "the vial click on silverfish $id failed"
    ctl wait 6
    left=$(ctl entities 8 minecraft:silverfish | jq '[.entities[]] | length')
    echo "  captured silverfish $id: $left left"
    [ "$left" = 0 ] || fail "the captured silverfish is still there ($left)"
}
block_at 20 8 enderio:soul_binder
block_at 22 8 enderio:soul_binder
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 20.5 100 6.5" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
capture_silverfish 20 5
# Open the binder holding the cobblestone, not the vial: a block click consumes
# the interaction before the held item's own use, but an empty-handed click is
# the plainest way to open the menu.
ctl give minecraft:cobblestone 1 >/dev/null
ctl wait 3
ctl select minecraft:cobblestone >/dev/null || fail "cannot select the cobblestone"
ctl wait 2
open_machine 20 100 8 "Soul Binder|soul_binder" || fail "the soul binder menu did not open"
ctl wait 3
az_vial_slot=$(ctl menu | jq -r '.slots[] | select(.stack.item == "enderio:soul_vial") | .slot' | head -1)
[ -n "$az_vial_slot" ] || fail "the captured soul vial is not in a menu slot: $(ctl menu | jq -c '.slots')"
# Fill the buffer BEFORE the inputs go in: with no inputs the binder crafts
# nothing, so the read is exactly the pushed 64,000 (a craft already running
# would have spent some of it by the time of the read).
say "enderio energy 20 100 8 push up 64000"
ctl wait 3
az_before=$(binder_energy 20 100 8)
[ "$az_before" = 64000 ] || fail "the binder holds '${az_before:-unread}' FE after the push"
ctl click-slot "$az_vial_slot" >/dev/null
ctl wait 2
ctl click-slot 300 >/dev/null
ctl wait 2
az_cob_slot=$(ctl menu | jq -r '.slots[] | select(.stack.item == "minecraft:cobblestone") | .slot' | head -1)
[ -n "$az_cob_slot" ] || fail "the cobblestone is not in a menu slot: $(ctl menu | jq -c '.slots')"
ctl click-slot "$az_cob_slot" >/dev/null
ctl wait 2
ctl click-slot 301 >/dev/null
ctl wait 2
az_made=0
for _ in $(seq 1 80); do
    ctl wait 5
    az_made=$(count 20 100 8 minecraft:infested_cobblestone)
    if [ "$az_made" -ge 1 ]; then break; fi
done
az_after=$(binder_energy 20 100 8)
az_after=${az_after:-0}
az_soul=$(slot_of 20 100 8 0 enderio:soul_vial)
az_cob=$(count 20 100 8 minecraft:cobblestone)
az_vial=$(slot_of 20 100 8 3 enderio:soul_vial)
echo "  bound: infested cobblestone $az_made; energy $az_before -> $az_after; soul slot $az_soul, cobblestone left $az_cob, empty vial in output $az_vial"
[ "$az_made" = 1 ] || fail "the binder made $az_made infested cobblestone, expected 1"
[ "$((az_before - az_after))" = 10000 ] \
    || fail "the craft spent $((az_before - az_after)) FE, expected exactly the recipe's 10000"
[ "$az_soul" = 0 ] || fail "the soul vial stayed in the soul slot ($az_soul)"
[ "$az_cob" = 0 ] || fail "the binder kept its cobblestone ($az_cob)"
[ "$az_vial" = 1 ] || fail "the emptied soul vial was not returned to output slot 1 ($az_vial)"
if [ "$SELFTEST" = 1 ]; then
    [ "$((az_before - az_after))" != 10000 ] \
        || fail "SELFTEST: the soul binder spent 10000 FE, so the check is alive (selftest, must fail)"
fi
# The binder's screen with the bound output and the returned vial (read-open,
# then deleted).
ctl wait 3
ctl screenshot "$SHOTDIR/soulbinder-az.png" >/dev/null
echo "  soul binder screenshot: $SHOTDIR/soulbinder-az.png"
ctl close
ctl wait 3
# Control: the same captured soul and cobblestone in the second binder with no
# FE stay over 100 ticks.
ctl command "execute in minecraft:the_end run tp @s 22.5 100 6.5" >/dev/null
ctl wait 3
capture_silverfish 22 5
ctl give minecraft:cobblestone 1 >/dev/null
ctl wait 3
ctl select minecraft:cobblestone >/dev/null || fail "cannot select the control's cobblestone"
ctl wait 2
open_machine 22 100 8 "Soul Binder|soul_binder" || fail "the control soul binder menu did not open"
ctl wait 3
az_ctl_vial_slot=$(ctl menu | jq -r '.slots[] | select(.stack.item == "enderio:soul_vial") | .slot' | head -1)
[ -n "$az_ctl_vial_slot" ] || fail "the control's captured soul vial is not in a menu slot"
ctl click-slot "$az_ctl_vial_slot" >/dev/null
ctl wait 2
ctl click-slot 300 >/dev/null
ctl wait 2
az_ctl_cob_slot=$(ctl menu | jq -r '.slots[] | select(.stack.item == "minecraft:cobblestone") | .slot' | head -1)
ctl click-slot "$az_ctl_cob_slot" >/dev/null
ctl wait 2
ctl click-slot 301 >/dev/null
ctl wait 100
az_ctl_soul=$(slot_of 22 100 8 0 enderio:soul_vial)
az_ctl_cob=$(count 22 100 8 minecraft:cobblestone)
az_ctl_out=$(count 22 100 8 minecraft:infested_cobblestone)
echo "  no-energy control after 100 ticks: soul vial $az_ctl_soul, cobblestone $az_ctl_cob, infested cobblestone $az_ctl_out"
[ "$az_ctl_soul" = 1 ] || fail "the unpowered control consumed its soul vial ($az_ctl_soul left)"
[ "$az_ctl_cob" = 1 ] || fail "the unpowered control consumed its cobblestone ($az_ctl_cob left)"
[ "$az_ctl_out" = 0 ] || fail "the unpowered control bound $az_ctl_out infested cobblestone"
ctl close

echo "PASS: a conduit handed 5 stone from one chest to another only after its east side was set to insert and its west side's redstone control to always_active, its state showed both connections, a fresh conduit's never_active control extracted nothing, active_with_signal held the stone back until a redstone block supplied the signal and stopped again when it was removed, active_without_signal did the opposite, the basic conduit's first cycle moved exactly 32 items and the ender tier's exactly 64 (the jar-data rates), chests with no conduit / an unconfigured conduit / a full target moved nothing, an unfiltered rig moved its first stack and then the dirt, an extract allow-filter stone landed exactly 32 stone / 0 dirt with dirt placed first and no dirt on later cycles, the mirror dirt filter moved the dirt instead, an insert deny-filter held dirt at the destination, bad filter side/direction/mode commands were refused before writing, extract red vs insert green moved 0 stone in 3 cycles until the insert channel was set red and the 5 stone arrived, the green/green control moved its 5 stone, bad channel side/direction/color commands were refused before writing, a priority-10 insert destination (clamped from 20000 to 9999 first) took the first cycle's exact 32 stone ahead of the face-order destination while the priority-0 control kept face order, self-feed off kept a one-chest rig's slots frozen at slot0=64 slot1=0 while self-feed on returned the cycle's 32 to slot 1 leaving slot0=32 slot1=32 total 64 and froze again when switched off, the east face fed itself under its own flag to the same [32, 32] shape, the conduit screen opened on right-click showing east insert off and west extract on, a real menu click flipped east insert on (info reads insert east) and the 5 stone moved and flipped east self-feed on shuffling a full chest to [32, 32], the binder composite crafted shaped and smelted/blasted to binder with inputs consumed, the basic/energetic/vibrant conduit recipes each crafted x8 with ingredients consumed, and the crafted enhanced stack placed read tier enderio:enhanced_item 64 per 20 ticks in /enderio info and jumped exactly 64 first cycle, and a broken conduit dropped itself, and the conduit probe read back a configured conduit's eight info lines identically without opening the conduit screen, a fresh conduit's defaults identically, and nothing on a stone block, and the redstone conduit lit its lamp only once its insert channel matched the red extract default (unlit with air between, with insert off, and with mismatched channels), a wire beside its output side read power 15, and removing the source drained both, and the fluid conduit's first cycle moved exactly its 1000 mB budget (200 mB/tick x the type's 5-tick rate) from a 2000 mB source tank into a second tank, delivered the remaining 1000, and moved nothing with the conduit removed, and the fluid conduit and fluid tank recipes each crafted with ingredients consumed, and a conduit facade applied to one face showed on that face only and consumed exactly one item while the facaded conduit kept moving items, and breaking the covered conduit returned the facade item (a bare conduit's break returned none), and the conduit facade recipe crafted with ingredients consumed, and the Yeta Wrench cut the conduit's east connection (state east=false, info disabled east, screen closed, a second 5 stone held back) and the second click reconnected it and the 5 stone moved, and a facaded conduit broken while holding the wrench returned the conduit but not the facade while the same break holding the facade item returned it, and the alloy smelter crafted the carried red-dye alloy recipe from a pushed 64,000 FE buffer (12 red dye out, all three inputs consumed, exactly the recipe's 1,600 FE spent) while a second smelter with no energy kept its inputs over 120 ticks, and the alloy ingot recipes each smelted their exact output from a pushed 64,000 FE buffer (pulsating x2, redstone alloy x1, energetic x2, vibrant x2, soularium x1, every input consumed and exactly the recipe's FE spent), and the conductive alloy the smelter made travelled through an item conduit into a chest, was taken from the chest menu, and crafted the item conduit recipe x8 with a pulsating ingot and six binders, and the alloy smelter's menu opened on right-click with its four machine slots and the player's 36, an iron and a copper ingot clicked from the inventory into inputs 0/1 crafted 2 conductive alloy for exactly 3,200 FE into the output slot, and a click moved them into the player's inventory, and the SAG mill's powered state read false idle, true while it ground (the active front framed) and false after the craft, and a no-energy mill stayed unpowered, and the SAG mill ground a coal to powdered coal for exactly 2,400 FE from a pushed 64,000 FE buffer (61,600 left) and then a stone to exactly one cobblestone (59,200 left) while a no-energy mill kept its coal, and the ground powdered coal travelled through an item conduit into the alloy smelter and smelted 2 dark steel ingots for exactly 3,200 FE with the iron and obsidian consumed, and the Stirling generator burned one coal into the bank beside it for exactly 19,200 FE (480 ticks x 40), kept rising by a multiple of 40 mid-burn and stopped when the coal was gone, while an unfuelled generator left its bank at 0, and the Stirling generator's menu opened with its one fuel slot and the player's 36, a coal clicked into it ignited a 480-tick burn whose data slot advanced over 200 ticks, a second coal stayed in the fuel slot while the first burned, and the bank beside it filled in multiples of 40, and the Stirling generator's powered state read false idle, true while its coal burned with the active front framed, and false again after the 480-tick burn, and the Stirling generator's redstone picker set never_active with a real screen click (a coal in the fuel slot neither ignited nor made FE over 100 ticks: state powered=false, bank unchanged, coal kept) and always_active with the next one (the coal ignited, state powered=true, the bank rose), and the alloy smelter's mode widget set ALLOYS with a real screen click (a raw iron with 64,000 FE pushed kept its input, made no output and spent no FE over 100 ticks) and FURNACE with the next one (the same raw iron smelted to exactly 1 iron ingot for the vanilla recipe's 1,500 FE, 62,500 left) and the alloy smelter's redstone picker set never_active with a real screen click (the red dye recipe's inputs with 64,000 FE pushed kept them, made no output and spent no FE over 100 ticks) and always_active with the next one (12 red dye made for exactly the recipe's 1,600 FE, 62,400 left) and the SAG mill's redstone picker set never_active with a real screen click (a coal and 64,000 FE pushed kept the coal, made no output, spent no FE and stayed powered=false at every sample over 100 ticks) and always_active with the next one (the coal ground to powdered coal with powered=true mid-grind for exactly 2,400 FE, 61,600 left) and the SAG mill's grinding-ball durability widget drew 15 of its 16 bar rows from row 1 with a 1,680-worn dark steel ball loaded (98.656 % left) and no rows with no ball, both frames read pixel by pixel, and the alloy smelter's IO overlay opened from its (154, 25) button with the strip drawn (panel and frame pixels new), south cycled none -> push -> pull with /enderio info agreeing, and the hopper's coal and 1,000 FE were refused under push and taken under pull, and the Stirling generator's IO overlay opened from its (154, 24) button, north cycled to pull and the hopper's coal burnt into the bank beside it while the push face kept the coal and the bank at 0, and the alloy smelter's activity indicator scanned the ACTIVE fill while it crafted and 100 ticks after the craft scanned none of it and the IDLE fill instead (both frames read open; the SELFTEST inverts the burning read), and the Stirling generator's activity indicator scanned the ACTIVE fill while its coal burnt and, after the 480-tick burn with the fuel consumed, scanned none of it and the IDLE fill instead (both frames read open), and the Stirling generator's full buffer with a basic capacitor scanned the ERROR fill and none of the ACTIVE green while a coal still burnt, and the same full buffer after the capacitor was clicked out scanned no ERROR fill, and the soul binder bound a captured silverfish soul with cobblestone into infested cobblestone for exactly the recipe's 10,000 FE (soul vial and cobblestone consumed, an empty vial returned) while a no-energy binder kept both inputs"
