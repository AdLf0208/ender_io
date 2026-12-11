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
#
# SELFTEST=1 inverts M's mismatch assertion (the target must hold 5 stone),
# so the scenario must FAIL after the tier, filter and redstone legs; that
# proves the check can fail.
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

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/enderio
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-11cd443/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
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

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 80 >&2 || true; echo "FAIL: $*" >&2; exit 1; }

# The full state of a block in the End (`enderio:conduit[east=true,...]`).
state() { ctl block "$1" "$2" "$3" | jq -r '.state // .block // "unknown"'; }
# count X Y Z ITEM: how many of ITEM the container at X,Y,Z holds.
count() {
    ctl container "$1" "$2" "$3" \
        | jq -r --arg i "$4" '[.slots[] | select(.item == $i) | .count] | add // 0'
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
    local game=$1
    rm -f "$SOCK"
    cd "$SCRATCH"
    "$CTL" --socket "$SOCK" launch \
        --game "$game" --world "$WORLD" --seed 20261105 --creative --headless --wait \
        --resources "$RES" >/dev/null
    ctl wait-ready 120
    ctl wait 40
}

# A stone floor at y=99 in the End with clear air above, the player on it. The
# fill reaches x=88 so the redstone sections' chunks (x 40..50), the tier
# rig (x 56..58) and the dye-channel rigs (x 76..84) are loaded.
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
    rm -rf "$SCRATCH"
    mkdir -p "$HORIZON_HOME" "$HORIZON_LAUNCHER_HOME" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME"
fi

echo "== launch (The End arena, one SDK package: code + content) =="
launch "$GAME"
arena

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
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest: asserting the mismatched target holds 5 stone)"
    [ "$(count 78 100 0 minecraft:stone)" = 5 ] \
        || fail "SELFTEST: the mismatched target holds no stone (0), so the check is alive"
fi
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
break_reply=$(ctl break 2 100 3)
ctl command "gamemode creative @s" >/dev/null
echo "  break reply: $(jq -c '{block, drops, items_left_on_ground}' <<<"$break_reply")"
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

echo "PASS: a conduit handed 5 stone from one chest to another only after its east side was set to insert and its west side's redstone control to always_active, its state showed both connections, a fresh conduit's never_active control extracted nothing, active_with_signal held the stone back until a redstone block supplied the signal and stopped again when it was removed, active_without_signal did the opposite, the basic conduit's first cycle moved exactly 32 items and the ender tier's exactly 64 (the jar-data rates), chests with no conduit / an unconfigured conduit / a full target moved nothing, an unfiltered rig moved its first stack and then the dirt, an extract allow-filter stone landed exactly 32 stone / 0 dirt with dirt placed first and no dirt on later cycles, the mirror dirt filter moved the dirt instead, an insert deny-filter held dirt at the destination, bad filter side/direction/mode commands were refused before writing, extract red vs insert green moved 0 stone in 3 cycles until the insert channel was set red and the 5 stone arrived, the green/green control moved its 5 stone, bad channel side/direction/color commands were refused before writing, and a broken conduit dropped itself"
