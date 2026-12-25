//! Game glue for Ender IO's item conduit: the block entity that saves the per-side
//! configuration, the connection state on the block's six properties, the network walk and the
//! cycle that moves items, plus the `/enderio` commands.
//!
//! Upstream a conduit bundle is a block entity whose node holds, per side, the connection
//! configuration, and whose network moves items between the inventories its connections reach.
//! This slice keeps the per-side configuration in the block entity's saved compound (as
//! upstream's node data is), draws the connection state as the block's six boolean properties,
//! and does the moving after the level's tick: every cycle, each extracting side hands up to
//! its conduit tier's jar-data `transfer_rate` ([`ConduitTier`]) items to the network's
//! inserting sides.
//!
//! The rules live in [`crate::runtime`] and are tested without the game; this file reads the
//! world, calls those rules and writes the result back. The SDK cannot enumerate a level's block
//! entities, so a conduit's own tick only queues it and [`on_level_tick_post`] drains the queue
//! for that level — the same shape `laserio`, `integratedtunnels` and `naturesaura` use.

use std::collections::BTreeSet;

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityRef, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockKey, BlockPart, BlockSide, BlockSignalEvent, BlockState,
    BlockUpdateFlags, Capability, ClientHost, Command, CommandArgumentValue, Component, Compound,
    Direction, ENERGY, EnergyHandler, FLUIDS, Flow, FluidResource, FluidStack, Hand, Host,
    HostTransaction, ITEMS, Identifier, InteractionResult, IsSignalSourceEvent, ItemPart,
    ItemResource, ItemStack, LevelHost, LevelRef, LootDropsEvent, MenuButtonEvent,
    MenuClickedEvent, MenuReplace, MenuSlotBacking, ModContainer, ModEnergyBuffer, ModFluidTanks,
    NeighbourUpdate, OnBlockPlacedByEvent, OnItemUseFirstEvent, PlayerRef, RandomSource, Recipe,
    RemoveBlockEvent, ResourceHandler, RunModCommandEvent, Screen, ScreenClickEvent,
    ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, ShouldRedstoneWireConnectToEvent,
    StateForPlacementEvent, Tag, Text, Transaction, UseItemOnEvent, UseWithoutItemEvent,
    move_energy, move_resources,
};

use crate::runtime::{
    ALLOY_ARROW, ALLOY_DATA_ENERGY, ALLOY_DATA_MODE, ALLOY_DATA_PROGRESS, ALLOY_DATA_REDSTONE,
    ALLOY_DATA_TOTAL, ALLOY_ENERGY_BAR, ALLOY_ENERGY_KEY, ALLOY_INPUT_SLOTS, ALLOY_IO_BUTTON,
    ALLOY_IO_CELLS, ALLOY_IO_OVERLAY, ALLOY_MENU, ALLOY_MODE_DEFAULT, ALLOY_MODE_KEY,
    ALLOY_MODE_WIDGET, ALLOY_OUTPUT_SLOT, ALLOY_PROGRESS_KEY, ALLOY_RECIPE_KEY, ALLOY_RECIPE_TYPE,
    ALLOY_REDSTONE_BUTTON_BASE, ALLOY_REDSTONE_BUTTON_LAST, ALLOY_REDSTONE_WIDGET,
    ALLOY_SCREEN_HEIGHT, ALLOY_SCREEN_INVENTORY_X, ALLOY_SCREEN_INVENTORY_Y, ALLOY_SCREEN_WIDTH,
    ALLOY_SLOTS, ALLOY_SMELTER_CAPACITY, ALLOY_SMELTER_USAGE, ALLOY_SMELTER_VANILLA_ITEM_ENERGY,
    AlloyInput, AlloyMenuData, AlloyRecipe, AlloySmelterMode, BASIC_CAPACITOR_BANK_CAPACITY,
    BallWear, ConduitConfig, ConduitEntry, ConduitKind, ConduitTier, DyeChannel,
    ENERGY_TRANSFER_RATE, FACADE_ITEM, FACE_COUNT, FACE_NAMES, FLUID_TANK_CAPACITY,
    FLUID_TICKS_PER_CYCLE, FLUID_TRANSFER_PER_CYCLE, Face, FilterMode, ItemFilterList,
    MACHINE_REDSTONE_KEY, MAX_BUNDLE_CONDUITS, MachineKind, MachineSlot, Neighbour, PlacementFluid,
    Port, RedstoneControl, RedstonePort, SAG_ARROW, SAG_BALL_DAMAGE_KEY, SAG_BALL_KEY,
    SAG_BALL_WIDGET, SAG_CAPACITOR_SLOT, SAG_DATA_BALL, SAG_DATA_BALL_KIND, SAG_DATA_ENERGY,
    SAG_DATA_PROGRESS, SAG_DATA_REDSTONE, SAG_DATA_TOTAL, SAG_ENERGY_BAR, SAG_ENERGY_KEY,
    SAG_GRINDING_BALL_SLOT, SAG_INPUT_SLOT, SAG_MENU, SAG_MILL_CAPACITY, SAG_MILL_USAGE,
    SAG_OUTPUT_FIRST, SAG_OUTPUT_SLOTS, SAG_PROGRESS_KEY, SAG_RECIPE_KEY, SAG_RECIPE_TYPE,
    SAG_REDSTONE_WIDGET, SAG_SCREEN_HEIGHT, SAG_SCREEN_INVENTORY_X, SAG_SCREEN_INVENTORY_Y,
    SAG_SCREEN_WIDTH, SAG_SLOTS, SAG_TOTAL_KEY, SCREEN_ROWS, SCREEN_SLOTS, STIRLING_BURN,
    STIRLING_BURN_DURATION_KEY, STIRLING_BURN_TIME_KEY, STIRLING_CAPACITOR_SLOT,
    STIRLING_DATA_BURN, STIRLING_DATA_DURATION, STIRLING_DATA_ENERGY, STIRLING_DATA_REDSTONE,
    STIRLING_ENERGY_BAR, STIRLING_ENERGY_KEY, STIRLING_IO_BUTTON, STIRLING_IO_CELLS,
    STIRLING_IO_OVERLAY, STIRLING_MENU, STIRLING_REDSTONE_WIDGET, STIRLING_SCREEN_HEIGHT,
    STIRLING_SCREEN_INVENTORY_X, STIRLING_SCREEN_INVENTORY_Y, STIRLING_SCREEN_WIDTH, SagBonus,
    SagOutput, SagRecipe, Saved, SavedFilter, StirlingMenuData, TIER_ITEM, WATERLOGGED,
    WrenchAction, YETA_WRENCH, alloy_can_accept_task, alloy_consume, alloy_craft, alloy_io_config,
    alloy_io_open, alloy_mode_at, alloy_mode_fill, alloy_mode_label, alloy_mode_next,
    alloy_output_fits, alloy_progress_fraction, alloy_redstone_at, alloy_screen_layout,
    alloy_write_data, ball_line, bundle_connections, bundle_holds, bundle_kinds, capacitor_level,
    capacitor_quadratic, channels_match, claim_ball, connection_bits_for, drop_hidden,
    energy_bar_fraction, entry_config, facade_property, face_named, face_normal, face_towards,
    grinding_ball, hides_facades, holds_water, insert_order, is_connected, is_cycle, is_cycle_tick,
    machine_can_act, machine_facing, machine_redstone, machine_tick, may_self_feed, ports,
    redstone_channels, redstone_outputs, redstone_picker_fill, redstone_picker_label,
    redstone_picker_next, sag_ball_at, sag_ball_offset, sag_ball_tooltip, sag_craft,
    sag_energy_cost, sag_has_task, sag_matches, sag_output_slot, sag_powered,
    sag_progress_fraction, sag_redstone_at, sag_screen_layout, sag_write_data, screen_item,
    screen_toggle_at, screen_toggle_flip, stirling_burn_fraction, stirling_io_config,
    stirling_io_open, stirling_powered, stirling_redstone_at, stirling_screen_layout,
    stirling_stats, stirling_tick_with, stirling_write_data, tier_from_component,
    transfer_allocation, transfer_ports, visible_connections, waterlogged_value, with_entry,
    without_entry, wrench_action, wrench_removal,
};

use crate::runtime::{
    ALLOY_ACTIVITY_WIDGET, ALLOY_DATA_STATES, SAG_ACTIVITY_WIDGET, SAG_DATA_STATES, SagMenuData,
    activity_fill, activity_label, activity_tooltip, activity_type, alloy_activity_at,
    machine_states, sag_activity_at,
};

use crate::runtime::{
    FACE_LABELS, IO_TOGGLE_BUTTON, IOButton, MachineIOConfig, MachineIOMode, SAG_IO_BUTTON,
    SAG_IO_CELLS, SAG_IO_OVERLAY, face_allows, io_button_at, io_button_target, io_cell_at,
    io_mode_button, io_mode_fill, sag_io_config, sag_io_open,
};

use crate::runtime::{
    BINDER_ARROW, BINDER_CAPACITOR_SLOT, BINDER_DATA_ENERGY, BINDER_DATA_PROGRESS,
    BINDER_DATA_TOTAL, BINDER_ENERGY_BAR, BINDER_ENERGY_KEY, BINDER_INPUT_SLOT, BINDER_MENU,
    BINDER_OUTPUT_FIRST, BINDER_PROGRESS_KEY, BINDER_RECIPE_KEY, BINDER_SCREEN_HEIGHT,
    BINDER_SCREEN_INVENTORY_X, BINDER_SCREEN_INVENTORY_Y, BINDER_SCREEN_WIDTH, BINDER_SLOTS,
    BINDER_SOUL_SLOT, BinderMenuData, SOUL_BINDER_CAPACITY, SOUL_BINDER_USAGE,
    SOUL_BINDING_RECIPE_TYPE, SOUL_VIAL, SoulBindingRecipe, StoredSoul, binder_output_fits,
    binder_progress_fraction, binder_screen_layout, binder_write_data, soul_binding_matches,
};

use mod_api::{HostSide, ItemInteractMobEvent, TooltipEvent, UseOnEvent};

/// The conduit bundle block (and its item).
pub(crate) const CONDUIT: &str = "enderio:conduit";

/// The redstone conduit block (and its item): the same block entity type,
/// carrying redstone power between its connected sides.
pub(crate) const REDSTONE_CONDUIT: &str = "enderio:redstone_conduit";

/// The energy conduit block (and its item): the same block entity type,
/// moving FE between the energy handlers its connected sides reach.
pub(crate) const ENERGY_CONDUIT: &str = "enderio:energy_conduit";

/// The basic capacitor bank block (and its item): the energy endpoint the
/// energy conduit moves FE between (its buffer lives in the block entity's
/// saved `energy`, as the pin's `ModEnergyBuffer` reads it).
pub(crate) const CAPACITOR_BANK: &str = "enderio:basic_capacitor_bank";

/// The fluid conduit block (and its item): the same block entity type, moving
/// fluids between the fluid handlers its connected sides reach.
pub(crate) const FLUID_CONDUIT: &str = "enderio:fluid_conduit";

/// The basic fluid tank block (and its item): the fluid endpoint the fluid
/// conduit moves fluids between (its tanks live in the block entity's saved
/// `fluids` list, as the pin's `ModFluidTanks` reads them).
pub(crate) const FLUID_TANK: &str = "enderio:fluid_tank";

/// The conduit probe item.
pub(crate) const CONDUIT_PROBE: &str = "enderio:conduit_probe";

/// The readouts 0.1.0 printed, byte for byte: the existing e2e assertions match them.
pub(crate) const USAGE_INFO: &str = "Usage: /enderio info <x> <y> <z>";
pub(crate) const USAGE_CONFIG: &str = "Usage: /enderio config <x> <y> <z> <side> <insert|extract|round|redstone|selffeed> <on|off|mode>";
pub(crate) const USAGE_TIER: &str = "Usage: /enderio tier <x> <y> <z> <tier>";
pub(crate) const USAGE_FILTER: &str =
    "Usage: /enderio filter <x> <y> <z> <side> <extract|insert> <allow|deny> <item>";
pub(crate) const USAGE_FILTER_CLEAR: &str =
    "Usage: /enderio filter <x> <y> <z> <side> <extract|insert> clear";
pub(crate) const USAGE_CHANNEL: &str =
    "Usage: /enderio channel <x> <y> <z> <side> <extract|insert> <color>";
pub(crate) const USAGE_PRIORITY: &str = "Usage: /enderio priority <x> <y> <z> <side> <value>";
pub(crate) const USAGE_ENERGY: &str =
    "Usage: /enderio energy <x> <y> <z> [set <amount> | push <side> <amount>]";
pub(crate) const USAGE_FLUID: &str = "Usage: /enderio fluid <x> <y> <z> [set <amount> | clear]";
pub(crate) const NO_CONDUIT: &str = "No conduit there.";
pub(crate) const NO_ENERGY: &str = "No energy storage there.";
pub(crate) const NO_FLUID: &str = "No fluid tank there.";

type Pos = [i32; 3];

// A compound's key type is UTF-16 and the API does not export it, so a key is taken from
// `Tag::String`'s own payload: the same conversion a mod's NBT string uses, with no name needed.

fn key_tag(name: &str) -> Tag {
    Tag::String(name.into())
}

fn tag<'a>(nbt: &'a Compound, name: &str) -> Option<&'a Tag> {
    let Tag::String(utf16) = key_tag(name) else {
        return None;
    };
    nbt.get(&utf16)
}

fn put(nbt: &mut Compound, name: &str, value: Tag) {
    if let Tag::String(utf16) = key_tag(name) {
        nbt.insert(utf16, value);
    }
}

fn int(nbt: &Compound, name: &str) -> Option<i32> {
    match tag(nbt, name) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// A saved nonnegative amount (energy, progress): 0 when absent or negative.
fn saved_amount(nbt: &Compound, name: &str) -> u32 {
    int(nbt, name).unwrap_or(0).max(0) as u32
}

/// A machine's saved redstone control: upstream `MachineNBTKeys.REDSTONE_CONTROL`
/// holds the mode's serialized name. An absent or non-string tag (a world from
/// before the picker) reads the machine default, `always_active`.
fn saved_redstone_control(nbt: &Compound) -> RedstoneControl {
    match tag(nbt, MACHINE_REDSTONE_KEY) {
        Some(Tag::String(text)) => machine_redstone(Some(&text.to_string_lossy())),
        _ => machine_redstone(None),
    }
}

/// The alloy smelter's saved mode: upstream `MachineNBTKeys.MACHINE_MODE` holds
/// the mode's int ordinal. An absent, non-int or unknown id reads the field
/// default, `ALL` (a world from before the widget keeps crafting both kinds).
fn saved_alloy_mode(nbt: &Compound) -> AlloySmelterMode {
    match tag(nbt, ALLOY_MODE_KEY) {
        Some(Tag::Int(id)) => AlloySmelterMode::from_saved(*id),
        _ => ALLOY_MODE_DEFAULT,
    }
}

/// The extract mask of a fresh conduit: every side, upstream's
/// `ItemConduitConnectionConfig.DEFAULT`.
const DEFAULT_EXTRACT: u8 = (1 << FACE_COUNT) - 1;

/// A conduit's saved configuration; a fresh conduit has upstream's defaults (every side's
/// extract toggle on, insert nowhere, no round robin, extraction gated by `never_active`),
/// which is also what an empty compound reads as.
fn read_config(nbt: &Compound) -> ConduitConfig {
    ConduitConfig::from_saved(Saved {
        insert: int(nbt, "insert").unwrap_or(0),
        extract: int(nbt, "extract").unwrap_or(i32::from(DEFAULT_EXTRACT)),
        round_robin: int(nbt, "roundRobin").unwrap_or(0) != 0,
        extract_control: extract_controls(nbt),
        tier: tier_id(nbt),
        extract_filters: saved_filters(nbt, "extractFilter"),
        insert_filters: saved_filters(nbt, "insertFilter"),
        extract_channels: saved_channels(nbt, "extractChannel"),
        insert_channels: saved_channels(nbt, "insertChannel"),
        priorities: saved_priorities(nbt),
        self_feed: int(nbt, "selfFeed").unwrap_or(0),
        facades: saved_facades(nbt),
        disabled: int(nbt, "disabled").unwrap_or(0),
    })
}

/// The facade item covering each face, saved under `facade0`..`facade5` (face
/// order). Absent (a pre-facade world) or an empty string reads as no facade.
fn saved_facades(nbt: &Compound) -> [Option<String>; FACE_COUNT] {
    std::array::from_fn(|face| match tag(nbt, &format!("facade{face}")) {
        Some(Tag::String(text)) if !text.to_string_lossy().is_empty() => {
            Some(text.to_string_lossy())
        }
        _ => None,
    })
}

/// A conduit's saved configuration under its kind's upstream defaults: the
/// item conduit's are [`read_config`]'s, the redstone conduit's extract
/// channel is upstream's red default (`RedstoneConduitConnectionConfig
/// .DEFAULT`) unless the block entity saved one, and the energy conduit's
/// both directions, always-active control and red channels are
/// `EnergyConduitConnectionConfig.DEFAULT` unless saved.
fn read_config_for(kind: ConduitKind, nbt: &Compound) -> ConduitConfig {
    let mut config = read_config(nbt);
    if kind == ConduitKind::Redstone && tag(nbt, "extractChannel").is_none() {
        config = (0..FACE_COUNT).fold(config, |config, face| {
            config.with_extract_channel(face, kind.default_extract_channel())
        });
    }
    if kind == ConduitKind::Energy {
        let defaults = ConduitConfig::for_kind(kind);
        if tag(nbt, "insert").is_none() {
            config = (0..FACE_COUNT).fold(config, |config, face| {
                config.with_insert(face, defaults.insert(face))
            });
        }
        if tag(nbt, "extractControl").is_none() {
            config = (0..FACE_COUNT).fold(config, |config, face| {
                config.with_extract_control(face, defaults.extract_control(face))
            });
        }
        if tag(nbt, "extractChannel").is_none() {
            config = (0..FACE_COUNT).fold(config, |config, face| {
                config.with_extract_channel(face, defaults.extract_channel(face))
            });
        }
        if tag(nbt, "insertChannel").is_none() {
            config = (0..FACE_COUNT).fold(config, |config, face| {
                config.with_insert_channel(face, defaults.insert_channel(face))
            });
        }
    }
    config
}

/// The saved tier id. Absent or not a string (a world saved before tiers
/// existed) reads as the basic item conduit — the only tier this port places
/// as an item, so it is the tier a conduit with no tier data is. A present
/// but unknown id falls through to [`ConduitConfig::from_saved`], which reads
/// it as the codec fallback (the fallback applies only when data is absent
/// or names no shipped tier).
fn tier_id(nbt: &Compound) -> String {
    match tag(nbt, "tier") {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => TIER_ITEM.id.to_string(),
    }
}

/// The six per-side redstone-control ids, in face order. Absent (a 0.2.1 world), the wrong
/// length, or another tag type reads as all `never_active`, the fresh conduit's default.
fn extract_controls(nbt: &Compound) -> [i32; FACE_COUNT] {
    match tag(nbt, "extractControl") {
        Some(Tag::IntArray(ids)) if ids.len() == FACE_COUNT => {
            std::array::from_fn(|face| ids[face])
        }
        _ => [RedstoneControl::NeverActive.saved(); FACE_COUNT],
    }
}

/// The six per-face channel ids saved under `key`, in face order. Absent
/// (a pre-channel world), the wrong length, or another tag type reads as
/// all green, upstream's default channel; a damaged id beside valid ones
/// reads as green in [`DyeChannel::from_saved`].
fn saved_channels(nbt: &Compound, key: &str) -> [i32; FACE_COUNT] {
    match tag(nbt, key) {
        Some(Tag::IntArray(ids)) if ids.len() == FACE_COUNT => {
            std::array::from_fn(|face| ids[face])
        }
        _ => [DyeChannel::Green.saved(); FACE_COUNT],
    }
}

/// The six per-face priorities saved under `priority`, in face order. Absent
/// (a pre-priority world), the wrong length, or another tag type reads as all
/// zero, upstream's default; an out-of-range saved value reads clamped in
/// [`ConduitConfig::from_saved`].
fn saved_priorities(nbt: &Compound) -> [i32; FACE_COUNT] {
    match tag(nbt, "priority") {
        Some(Tag::IntArray(ids)) if ids.len() == FACE_COUNT => {
            std::array::from_fn(|face| ids[face])
        }
        _ => [0; FACE_COUNT],
    }
}

/// The six per-face filter lists saved under `<prefix>0`..`<prefix>5`, each
/// the string `allow:<id>,<id>` or `deny:<id>,<id>`. Absent (a pre-filter
/// world) or damaged text reads as the absent filter.
fn saved_filters(nbt: &Compound, prefix: &str) -> [SavedFilter; FACE_COUNT] {
    std::array::from_fn(|face| match tag(nbt, &format!("{prefix}{face}")) {
        Some(Tag::String(text)) => parse_filter_text(&text.to_string_lossy()),
        _ => SavedFilter::empty(),
    })
}

/// One saved filter string (`allow:minecraft:stone`): the mode before the
/// first colon (item ids keep their own colons), the ids comma-separated
/// after it. Anything without that shape is the absent filter.
fn parse_filter_text(text: &str) -> SavedFilter {
    match text.split_once(':') {
        Some((mode, rest)) if mode == "allow" || mode == "deny" => SavedFilter {
            deny: mode == "deny",
            items: rest
                .split(',')
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect(),
        },
        _ => SavedFilter::empty(),
    }
}

/// A filter list as its saved string.
fn filter_text(list: &ItemFilterList) -> String {
    format!("{}:{}", list.mode().name(), list.items().join(","))
}

fn write_config(nbt: &mut Compound, config: &ConduitConfig) {
    let saved = config.saved();
    put(nbt, "insert", Tag::Int(saved.insert));
    put(nbt, "extract", Tag::Int(saved.extract));
    put(nbt, "roundRobin", Tag::Int(i32::from(saved.round_robin)));
    put(
        nbt,
        "extractControl",
        Tag::IntArray(saved.extract_control.to_vec()),
    );
    put(nbt, "tier", Tag::String(saved.tier.as_str().into()));
    put(
        nbt,
        "extractChannel",
        Tag::IntArray(saved.extract_channels.to_vec()),
    );
    put(
        nbt,
        "insertChannel",
        Tag::IntArray(saved.insert_channels.to_vec()),
    );
    put(nbt, "priority", Tag::IntArray(saved.priorities.to_vec()));
    put(nbt, "selfFeed", Tag::Int(saved.self_feed));
    put(nbt, "disabled", Tag::Int(saved.disabled));
    for face in 0..FACE_COUNT {
        // One key per face: the covering item's id, or the empty string for a
        // bare face (the port has no `remove` on a compound key it may not own).
        put(
            nbt,
            &format!("facade{face}"),
            Tag::String(config.facade(face).unwrap_or("").into()),
        );
    }
    for (face, _) in FACE_NAMES.iter().enumerate() {
        put(
            nbt,
            &format!("extractFilter{face}"),
            Tag::String(filter_text(config.extract_filter(face)).as_str().into()),
        );
        put(
            nbt,
            &format!("insertFilter{face}"),
            Tag::String(filter_text(config.insert_filter(face)).as_str().into()),
        );
    }
}

// ---------------------------------------------------------------------------
// The bundle: several conduit entries in one block entity
// ---------------------------------------------------------------------------

/// The block entity key the extra conduit entries save under: upstream's
/// `Conduits` list (`ConduitBundleBlockEntity.CONDUITS_KEY`).
pub(crate) const BUNDLE_KEY: &str = "Conduits";

/// Every conduit the block entity `nbt` belongs to, host kind first. The
/// legacy top-level fields are the host's configuration - a compound saved
/// before the bundle has no `Conduits` list and reads as exactly one conduit,
/// which is the save migration - and the list holds the other kinds, each a
/// compound with its `kind` and the same per-side keys. A saved entry that is
/// not a compound, has no readable kind, or repeats a kind already present is
/// skipped (it can never reach a tick path).
fn read_bundle_for(host_kind: ConduitKind, nbt: &Compound) -> Vec<ConduitEntry> {
    let mut entries = vec![ConduitEntry {
        kind: host_kind,
        config: read_config_for(host_kind, nbt),
    }];
    let Some(Tag::List(list)) = tag(nbt, BUNDLE_KEY) else {
        return entries;
    };
    for saved in list {
        let Tag::Compound(compound) = saved else {
            continue;
        };
        let Some(Tag::String(text)) = tag(compound, "kind") else {
            continue;
        };
        let Some(kind) = ConduitKind::named(&text.to_string_lossy()) else {
            continue;
        };
        if bundle_holds(&entries, kind) {
            continue;
        }
        entries.push(ConduitEntry {
            kind,
            config: read_config_for(kind, compound),
        });
    }
    entries
}

/// Save `entries`: the first (host) kind in the legacy top-level keys, so every
/// older reader still finds it, and every other kind as a compound in the
/// `Conduits` list, in added order (the sneak-wrench removal takes the last).
fn write_bundle(nbt: &mut Compound, entries: &[ConduitEntry]) {
    let Some(host) = entries.first() else {
        return;
    };
    write_config(nbt, &host.config);
    let list: Vec<Tag> = entries[1..]
        .iter()
        .map(|entry| {
            let mut saved = Compound::new();
            put(&mut saved, "kind", Tag::String(entry.kind.name().into()));
            write_config(&mut saved, &entry.config);
            Tag::Compound(saved)
        })
        .collect();
    put(nbt, BUNDLE_KEY, Tag::List(list));
}

/// The conduit entries at `pos`, with the block entity holding them.
fn bundle_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
) -> Option<(BlockEntityRef, Vec<ConduitEntry>)> {
    let kind = conduit_kind(host, level, pos)?;
    let conduit = conduit_key(host, kind)?;
    let entity = entity_at(host, level, pos, conduit)?;
    let data = entity.data(host)?;
    Some((entity, read_bundle_for(kind, &data)))
}

/// `kind`'s configuration at `pos`.
fn config_in_bundle(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    kind: ConduitKind,
) -> Option<ConduitConfig> {
    let (_, entries) = bundle_at(host, level, pos)?;
    entry_config(&entries, kind).cloned()
}

/// Whether the bundle at `pos` holds `kind`: a conduit of another kind in
/// between does not continue this network (upstream connects per type).
fn holds_kind(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, kind: ConduitKind) -> bool {
    bundle_at(host, level, pos).is_some_and(|(_, entries)| bundle_holds(&entries, kind))
}

/// Replace `kind`'s configuration at `pos` - the host's in the legacy keys, an
/// extra's in its list compound - and save it. False where no conduit or no
/// such kind stands.
fn update_bundle_config(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    kind: ConduitKind,
    change: impl FnOnce(ConduitConfig) -> ConduitConfig,
) -> bool {
    let Some((entity, entries)) = bundle_at(host, level, pos) else {
        return false;
    };
    let Some(config) = entry_config(&entries, kind).cloned() else {
        return false;
    };
    let entries = with_entry(entries, kind, change(config));
    let Some(mut data) = entity.data(host) else {
        return false;
    };
    write_bundle(&mut data, &entries);
    entity.replace_data(host, data).is_ok()
}

/// The item id of one conduit kind's block item.
fn conduit_item(kind: ConduitKind) -> &'static str {
    match kind {
        ConduitKind::Item => CONDUIT,
        ConduitKind::Redstone => REDSTONE_CONDUIT,
        ConduitKind::Energy => ENERGY_CONDUIT,
        ConduitKind::Fluid => FLUID_CONDUIT,
    }
}

/// The conduit kind an item id names, if it is one of the four conduit items.
fn conduit_kind_of_item(item_id: &str) -> Option<ConduitKind> {
    [
        ConduitKind::Item,
        ConduitKind::Redstone,
        ConduitKind::Energy,
        ConduitKind::Fluid,
    ]
    .into_iter()
    .find(|kind| conduit_item(*kind) == item_id)
}

/// The faces a predicate picks, as `north,south`.
fn face_list(pick: impl Fn(Face) -> bool) -> String {
    let names: Vec<&str> = (0..FACE_COUNT)
        .filter(|&face| pick(face))
        .map(|face| FACE_NAMES[face])
        .collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(",")
    }
}

/// `on`/`true` and `off`/`false`, in any case.
fn on_off(value: &str) -> Option<bool> {
    match value.to_lowercase().as_str() {
        "on" | "true" => Some(true),
        "off" | "false" => Some(false),
        _ => None,
    }
}

/// `/enderio info`'s first line, the connected sides as the block's properties show them,
/// plus the faces the Yeta Wrench cut - only when some are cut, so a fresh conduit's line is
/// unchanged (`Conduit: links west,east`).
fn links_line(connected: &str) -> String {
    format!("Conduit: links {connected}")
}

/// The links line for `config`, naming its disabled faces after the connected ones.
fn links_line_for(config: &ConduitConfig, connected: &str) -> String {
    let mut line = links_line(connected);
    let disabled = face_list(|face| config.connection_disabled(face));
    if disabled != "none" {
        line.push_str(&format!("; disabled {disabled}"));
    }
    line
}

/// `/enderio info`'s second line, the saved configuration.
fn config_line(extract: &str, insert: &str, round_robin: bool) -> String {
    format!(
        "Conduit: config extract {extract}; insert {insert}; round robin {}",
        if round_robin { "on" } else { "off" }
    )
}

/// `/enderio info`'s redstone line: the sides whose extraction control is not the fresh
/// default, or one line saying every side is still `never_active`.
fn redstone_line(config: &ConduitConfig) -> String {
    let modes: Vec<String> = (0..FACE_COUNT)
        .filter(|&face| config.extract_control(face) != RedstoneControl::NeverActive)
        .map(|face| {
            format!(
                "{}={}",
                FACE_NAMES[face],
                config.extract_control(face).name()
            )
        })
        .collect();
    if modes.is_empty() {
        "Conduit: redstone never_active on every side".to_string()
    } else {
        format!("Conduit: redstone {}", modes.join(","))
    }
}

/// `/enderio info`'s tier line: the conduit's tier id and its jar-data budget.
fn tier_line(config: &ConduitConfig) -> String {
    let tier = config.tier();
    format!(
        "Conduit: tier {} {} per {} ticks",
        tier.id, tier.transfer_rate, tier.ticks_per_cycle
    )
}

/// `/enderio tier`'s confirmation.
fn tier_set_line(tier: ConduitTier) -> String {
    format!(
        "Conduit: tier now {} ({} per {} ticks)",
        tier.id, tier.transfer_rate, tier.ticks_per_cycle
    )
}

/// `/enderio info`'s filter line: every side's active extract/insert list,
/// or one line saying no side filters.
fn filters_line(config: &ConduitConfig) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (face, name) in FACE_NAMES.iter().enumerate() {
        for (direction, list) in [
            ("extract", config.extract_filter(face)),
            ("insert", config.insert_filter(face)),
        ] {
            if list.is_active() {
                parts.push(format!(
                    "{}={}={}:{}",
                    name,
                    direction,
                    list.mode().name(),
                    list.items().join("+")
                ));
            }
        }
    }
    if parts.is_empty() {
        "Conduit: filters none".to_string()
    } else {
        format!("Conduit: filters {}", parts.join(" "))
    }
}

/// `/enderio filter`'s confirmation for an add.
fn filter_set_line(face: Face, direction: &str, mode: FilterMode, item_id: &str) -> String {
    format!(
        "Conduit: {} {direction} filter {} {}",
        FACE_NAMES[face],
        mode.name(),
        item_id
    )
}

/// `/enderio filter`'s confirmation for a clear.
fn filter_cleared_line(face: Face, direction: &str) -> String {
    format!("Conduit: {} {direction} filter cleared", FACE_NAMES[face])
}

/// `/enderio info`'s channel line: the sides whose extract/insert channel
/// is not the green default, or one line saying every side is green.
fn channels_line(config: &ConduitConfig) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (face, name) in FACE_NAMES.iter().enumerate() {
        let extract = config.extract_channel(face);
        if extract != DyeChannel::Green {
            parts.push(format!("{name}=extract:{}", extract.name()));
        }
        let insert = config.insert_channel(face);
        if insert != DyeChannel::Green {
            parts.push(format!("{name}=insert:{}", insert.name()));
        }
    }
    if parts.is_empty() {
        "Conduit: channels green on every side".to_string()
    } else {
        format!("Conduit: channels {}", parts.join(","))
    }
}

/// `/enderio info`'s priority line: the sides whose priority is not the
/// zero default, or one line saying every side is zero.
fn priorities_line(config: &ConduitConfig) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (face, name) in FACE_NAMES.iter().enumerate() {
        let priority = config.priority(face);
        if priority != 0 {
            parts.push(format!("{name}={priority}"));
        }
    }
    if parts.is_empty() {
        "Conduit: priorities 0 on every side".to_string()
    } else {
        format!("Conduit: priorities {}", parts.join(","))
    }
}

/// `/enderio info`'s self-feed line: the sides that may feed themselves,
/// or one line saying every side is off (upstream's default).
fn self_feed_line(config: &ConduitConfig) -> String {
    let faces = face_list(|face| config.self_feed(face));
    if faces == "none" {
        "Conduit: self-feed off on every side".to_string()
    } else {
        format!("Conduit: self-feed on {faces}")
    }
}

/// The conduit probe's and `/enderio info`'s readout: the eight lines in
/// this order.
fn probe_lines(config: &ConduitConfig, connected: &str) -> [String; 8] {
    [
        links_line_for(config, connected),
        config_line(
            &face_list(|face| config.extract(face)),
            &face_list(|face| config.insert(face)),
            config.round_robin(),
        ),
        redstone_line(config),
        tier_line(config),
        filters_line(config),
        channels_line(config),
        priorities_line(config),
        self_feed_line(config),
    ]
}

/// Print the `/enderio info` readout of the conduit at `pos`: its eight lines.
/// Whether there was a conduit there at all (the probe prints nothing else).
fn show_info(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    let Some((_, entries)) = bundle_at(host, level, pos) else {
        return show_machine_info(host, level, pos);
    };
    // One conduit prints exactly the eight lines it always did; a bundle names
    // each conduit before its own lines, so both entries are readable.
    let several = entries.len() > 1;
    for entry in &entries {
        let bits = visible_connections(
            connection_bits_for(entry.kind, neighbours(host, level, pos, entry.kind)),
            entry.config.disabled_connections(),
        );
        let connected = face_list(|face| is_connected(bits, face));
        if several {
            feedback(host, &format!("Conduit {}:", entry.kind.name()));
        }
        for line in probe_lines(&entry.config, &connected) {
            feedback(host, &line);
        }
    }
    true
}

/// Print the `/enderio info` readout of a machine at `pos`: its energy buffer
/// and its own widget values as command lines (the SAG mill's grinding ball,
/// the Stirling generator's burn ticks). Whether there was a machine there at
/// all.
fn show_machine_info(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    let block = level.block(host, pos);
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    if block == host.block_key(ALLOY_SMELTER) {
        let Some(data) = entity.data(host) else {
            return false;
        };
        feedback(host, &format!("Machine: {}", ALLOY_SMELTER));
        if let Some(handler) = level.capability(host, &ENERGY, pos, None) {
            let held = handler.amount(host);
            let capacity = handler.capacity(host);
            feedback(host, &format!("Energy: {held}/{capacity} FE"));
        }
        // The mode widget's own setting: which recipe kinds the machine takes.
        let mode = saved_alloy_mode(&data);
        feedback(host, &format!("Mode: {}", mode.name()));
        // The redstone picker's own setting: the mode that gates the machine.
        let control = saved_redstone_control(&data);
        feedback(host, &format!("Redstone: {}", control.name()));
        // The IO overlay's per-face configuration and whether the panel is
        // drawn; the same readout the overlay cells show.
        feedback(host, &read_machine_io(&data).line());
        let overlay = if io_overlay_open(&data) {
            "open"
        } else {
            "closed"
        };
        feedback(host, &format!("IO overlay: {overlay}"));
        return true;
    }
    if block == host.block_key(SAG_MILL) {
        let Some(data) = entity.data(host) else {
            return false;
        };
        feedback(host, &format!("Machine: {}", SAG_MILL));
        if let Some(handler) = level.capability(host, &ENERGY, pos, None) {
            let held = handler.amount(host);
            let capacity = handler.capacity(host);
            feedback(host, &format!("Energy: {held}/{capacity} FE"));
        }
        feedback(host, &ball_line(read_ball(&data).as_ref()));
        // The redstone picker's own setting: the mode that gates the mill.
        let control = saved_redstone_control(&data);
        feedback(host, &format!("Redstone: {}", control.name()));
        // The IO overlay's per-face configuration and whether the panel is
        // drawn; the same readout the overlay cells show.
        feedback(host, &read_machine_io(&data).line());
        let overlay = if io_overlay_open(&data) {
            "open"
        } else {
            "closed"
        };
        feedback(host, &format!("IO overlay: {overlay}"));
        return true;
    }
    if block == host.block_key(STIRLING_GENERATOR) {
        let Some(data) = entity.data(host) else {
            return false;
        };
        feedback(host, &format!("Machine: {}", STIRLING_GENERATOR));
        // The capacitor's stats: the buffer's own capacity (the static block
        // capability cannot scale), what one burning tick makes and the fuel
        // efficiency.
        let capacitor = entity
            .item_slot(host, STIRLING_CAPACITOR_SLOT as u32)
            .ok()
            .flatten()
            .map(|stack| stack.item().id(host));
        let stats = stirling_stats(capacitor_level(capacitor.as_deref()));
        let held = saved_amount(&data, STIRLING_ENERGY_KEY);
        feedback(host, &format!("Energy: {held}/{} FE", stats.capacity));
        feedback(host, &format!("Generating: {} FE/t", stats.generation));
        feedback(host, &format!("Efficiency: {}%", stats.efficiency));
        // The redstone picker's own setting: the mode the screen shows and
        // that gates the next fuel's intake.
        let control = saved_redstone_control(&data);
        feedback(host, &format!("Redstone: {}", control.name()));
        // The burn widget's own numbers: the ticks left and the fuel's
        // duration, the values its data slots carry.
        let burn = saved_amount(&data, STIRLING_BURN_TIME_KEY);
        let duration = saved_amount(&data, STIRLING_BURN_DURATION_KEY);
        feedback(host, &format!("Burn: {burn}/{duration} ticks"));
        // The IO overlay's per-face configuration and whether the panel is
        // drawn; the same readout the overlay cells show.
        feedback(host, &read_machine_io(&data).line());
        let overlay = if io_overlay_open(&data) {
            "open"
        } else {
            "closed"
        };
        feedback(host, &format!("IO overlay: {overlay}"));
        return true;
    }
    false
}

/// `/enderio priority`'s confirmation (the clamped value).
fn priority_set_line(face: Face, priority: i32) -> String {
    format!("Conduit: {} priority now {}", FACE_NAMES[face], priority)
}

/// `/enderio channel`'s confirmation.
fn channel_set_line(face: Face, direction: &str, channel: DyeChannel) -> String {
    format!(
        "Conduit: {} {direction} channel now {}",
        FACE_NAMES[face],
        channel.name()
    )
}

/// One `/enderio config` write, parsed before the conduit is touched so a typo cannot leave a
/// half-applied change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setting {
    Insert(bool),
    Extract(bool),
    Round(bool),
    Redstone(RedstoneControl),
    SelfFeed(bool),
}

impl Setting {
    /// The configuration with this setting applied to `face`.
    fn apply(self, config: ConduitConfig, face: Face) -> ConduitConfig {
        match self {
            Setting::Insert(on) => config.with_insert(face, on),
            Setting::Extract(on) => config.with_extract(face, on),
            Setting::Round(on) => config.with_round_robin(on),
            Setting::Redstone(control) => config.with_extract_control(face, control),
            Setting::SelfFeed(on) => config.with_self_feed(face, on),
        }
    }

    /// The value as the confirmation prints it: `on`/`off`, or the mode's upstream name.
    fn value_text(self) -> &'static str {
        match self {
            Setting::Insert(on)
            | Setting::Extract(on)
            | Setting::Round(on)
            | Setting::SelfFeed(on) => {
                if on {
                    "on"
                } else {
                    "off"
                }
            }
            Setting::Redstone(control) => control.name(),
        }
    }
}

/// `/enderio config`'s confirmation.
fn set_line(face: Face, option: &str, value: &str) -> String {
    format!("Conduit: {} {option} now {value}", FACE_NAMES[face])
}

/// The position one face reaches.
fn beside(pos: Pos, face: Face) -> Pos {
    let [dx, dy, dz] = face_normal(face);
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

/// The level the server is ticking now: the one a block entity's tick runs in.
fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|&level| level.in_place(host))
}

/// Conduits whose block entity ticked this tick, per level, drained at the end of that level's
/// tick (the SDK cannot enumerate a level's block entities).
#[derive(Default)]
pub(crate) struct Queue {
    pending: std::collections::HashMap<LevelRef, BTreeSet<Pos>>,
}

impl Queue {
    fn push(&mut self, level: LevelRef, pos: Pos) {
        self.pending.entry(level).or_default().insert(pos);
    }

    /// Everything queued for `level`, in position order (empty afterwards).
    pub(crate) fn take(&mut self, level: LevelRef) -> BTreeSet<Pos> {
        self.pending.remove(&level).unwrap_or_default()
    }
}

/// The part this mod attaches to the conduit block entity type: it makes a placed conduit tick,
/// and its tick only queues the conduit for the level tick's end.
pub(crate) struct ConduitPart {
    queue: std::sync::Arc<std::sync::Mutex<Queue>>,
}

impl ConduitPart {
    pub(crate) fn new(queue: std::sync::Arc<std::sync::Mutex<Queue>>) -> ConduitPart {
        ConduitPart { queue }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ConduitPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ConduitPart {
    /// A conduit's block entity ticks on the server.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One conduit tick: queue it for the level tick's end. A tick that reads the world and
    /// writes only block properties changes none of its own saved data, so it answers
    /// [`BlockEntityTickReply::Unchanged`] and does not dirty the chunk every tick.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = in_place_level(host) else {
            return;
        };
        // Only this expression runs under the lock: one insert on the port's own state, which
        // cannot panic and so cannot poison it.
        self.queue
            .lock()
            .expect("the conduit queue lock is held for one insert")
            .push(level, event.pos);
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The conduit screen's title, as the menu shows it.
pub(crate) const SCREEN_TITLE: &str = "Ender IO Conduit";

/// Which conduit each open screen is bound to, per player:
/// `(window, conduit position, dimension id)`. In-memory only, like the
/// travel/menu bindings other ports keep; a close forgets the binding.
pub(crate) type ScreenMenus =
    std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u128, (i32, Pos, String)>>>;

/// The click part on the conduit block: a right click opens its screen
/// (upstream's conduit screen, subset: the boolean toggles). Sneaking
/// passes through, so placing a block against a conduit still works.
pub(crate) struct ConduitClick {
    menus: ScreenMenus,
}

impl ConduitClick {
    pub(crate) fn new(menus: ScreenMenus) -> ConduitClick {
        ConduitClick { menus }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ConduitClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if apply_wrench(host, event.click) {
            return Some(InteractionResult::SuccessServer);
        }
        if apply_facade(host, event.click) {
            return Some(InteractionResult::SuccessServer);
        }
        if apply_conduit_add(host, event.click) {
            return Some(InteractionResult::SuccessServer);
        }
        open_conduit_screen(host, event.click, &self.menus)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_conduit_screen(host, event.click, &self.menus)
    }
}

/// The placement part on the four conduit blocks: a conduit placed into water
/// starts waterlogged, as upstream's `ConduitBundleBlock` (a
/// `SimpleWaterloggedBlock`) does, and a waterlogged conduit gives its water
/// back when removed. No extra storage: the water is the block state's own
/// `waterlogged` property.
pub(crate) struct Waterlogged;

#[mod_api::horizon_part]
impl BlockPart for Waterlogged {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        // Upstream compares the position's fluid with `Fluids.WATER`
        // (`getType() == Fluids.WATER`): read the water from the vanilla water
        // block, the engine's own reference, not from a waterlogged state (the
        // engine's per-state fluid facts do not see a content-declared
        // property - measured in run 50129131608).
        let water_state = level.block_state_id("minecraft:water")?;
        let water = level.state_fluid_state(water_state)?;
        let fluid = PlacementFluid::of(event.fluid.fluid == water.fluid, event.fluid.source);
        let value = waterlogged_value(fluid);
        let answer = level.state_with_property(event.state, WATERLOGGED, value)?;
        Some(Some(answer))
    }

    /// A removed waterlogged conduit leaves its water: upstream's
    /// `onDestroyedByPlayer` hands vanilla's removal the state's fluid, which
    /// is water exactly when waterlogged. The engine derives that fluid from
    /// the template's facts, not from a content-declared property, so the port
    /// answers the water block itself (the same state vanilla would write).
    fn remove_block(
        &self,
        level: &dyn LevelHost,
        event: &mut RemoveBlockEvent,
    ) -> Option<BlockState> {
        if !holds_water(level.state_property(event.state, WATERLOGGED)) {
            return None;
        }
        level.block_state_id("minecraft:water")
    }
}

/// The off-hand slot in the numbering `PlayerRef::inventory_slots` uses (the
/// game's off hand index, 40; the `ctl inventory` JSON numbers differently).
const OFF_HAND_SLOT: u32 = 40;

/// A Yeta Wrench click on a conduit face. Sneaking removes the newest conduit
/// from the bundle (upstream `onWrenched` removes the hit conduit, drops its
/// item and turns an emptied bundle into its fluid's block; the pin has one
/// shape per block, so this port's rule is newest-first and the host block
/// always stays). Otherwise upstream cuts a connected face
/// (`ConnectionStatus.DISABLED`) and forces a disabled one back on where there
/// is something to reconnect; the cut applies to every conduit in the bundle
/// (one drawn state serves them all). Answers whether the click was the
/// wrench's; a face with nothing to toggle lets the facade apply or the screen
/// open.
fn apply_wrench(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> bool {
    let Some(stack) = click.stack else {
        return false;
    };
    if stack.item().id(host) != YETA_WRENCH {
        return false;
    }
    let Some(face) = face_towards(click.hit.face) else {
        return false;
    };
    let dimension = click.dimension.key().id().to_owned();
    let Some(level) = host.level(&dimension) else {
        return false;
    };
    let Some((entity, entries)) = bundle_at(host, level, click.pos) else {
        return false;
    };
    // The sneak gesture (removing a conduit) belongs to the wrench item's own
    // `on_item_use_first` ([`YetaWrenchPart`]), as upstream's `YetaWrenchItem`
    // handles it; the block part passes on it so the face is never cut too.
    if host
        .player(click.player)
        .and_then(|player| player.is_secondary_use_active(&*host))
        .unwrap_or(false)
    {
        return false;
    }
    let Some(host_kind) = conduit_kind(host, level, click.pos) else {
        return false;
    };
    let Some(config) = entry_config(&entries, host_kind).cloned() else {
        return false;
    };
    let connected = level
        .block_property(host, click.pos, FACE_NAMES[face])
        .as_deref()
        == Some("true");
    match wrench_action(&config, face, connected) {
        WrenchAction::Disable => {
            let saved = entries
                .into_iter()
                .map(|entry| ConduitEntry {
                    kind: entry.kind,
                    config: entry.config.with_connection_disabled(face, true),
                })
                .collect::<Vec<_>>();
            if !save_bundle(host, entity, &saved) {
                return false;
            }
            host.set_block_property_with(
                click.pos,
                FACE_NAMES[face],
                "false",
                BlockUpdateFlags::CLIENTS.bits(),
            );
            true
        }
        WrenchAction::Enable => {
            // Upstream forces the connection back on only where there is
            // something to connect to (`tryConnectTo(..., true)`); otherwise
            // the click passes and the face stays disabled.
            let reachable = entries.iter().any(|entry| {
                neighbour(host, level, click.pos, face, entry.kind) != Neighbour::Nothing
            });
            if !reachable {
                return false;
            }
            let saved = entries
                .into_iter()
                .map(|entry| ConduitEntry {
                    kind: entry.kind,
                    config: entry.config.with_connection_disabled(face, false),
                })
                .collect::<Vec<_>>();
            if !save_bundle(host, entity, &saved) {
                return false;
            }
            host.set_block_property_with(
                click.pos,
                FACE_NAMES[face],
                "true",
                BlockUpdateFlags::CLIENTS.bits(),
            );
            true
        }
        WrenchAction::Pass => false,
    }
}

/// Save `entries` into the block entity, the host's in the legacy keys.
fn save_bundle(
    host: &mut dyn ServerHost,
    entity: BlockEntityRef,
    entries: &[ConduitEntry],
) -> bool {
    let Some(mut data) = entity.data(host) else {
        return false;
    };
    write_bundle(&mut data, entries);
    entity.replace_data(host, data).is_ok()
}

/// The sneak-wrench removal: drop the newest conduit (its block item, outside
/// creative as upstream's `removeConduit` does) and keep the rest.
fn remove_newest_conduit(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    entity: BlockEntityRef,
    entries: Vec<ConduitEntry>,
) -> bool {
    let Some(kind) = wrench_removal(&entries) else {
        return false;
    };
    let saved = without_entry(entries, kind);
    if !save_bundle(host, entity, &saved) {
        return false;
    }
    let creative = host
        .player(click.player)
        .and_then(|player| player.is_creative(&*host))
        .unwrap_or(false);
    if !creative
        && let Ok(id) = Identifier::parse(conduit_item(kind))
        && let Some(item) = host.item_key(&id)
        && let Some(player) = host.player(click.player)
    {
        // Upstream drops the removed conduit at the player; the pin gives it
        // straight to the inventory (a recorded deviation, the item arrives
        // either way), so a survival removal hands it back.
        let _ = player.give_stack(host, ItemStack::of(item));
    }
    true
}

/// The block key of one conduit kind's block.
fn conduit_key(host: &dyn ServerHost, kind: ConduitKind) -> Option<BlockKey> {
    host.block_key(match kind {
        ConduitKind::Item => CONDUIT,
        ConduitKind::Redstone => REDSTONE_CONDUIT,
        ConduitKind::Energy => ENERGY_CONDUIT,
        ConduitKind::Fluid => FLUID_CONDUIT,
    })
}

/// In `loot_drops`: a break with a `#enderio:hide_facades` item held (the Yeta
/// Wrench or the conduit item) returns no facade item - upstream hides the
/// facade while such an item is held. The conduit itself and every other
/// drop stay. The saved facade is lost with the block (upstream keeps it in
/// the bundle): recorded in `notes.md`.
pub(crate) fn filter_hidden_facade_drops(
    host: &mut dyn ServerHost,
    event: &mut LootDropsEvent<'_>,
) {
    let Some((_pos, state)) = event.context.block else {
        return;
    };
    let Some(tool) = event.context.tool else {
        return;
    };
    let Some(text) = host.block_state_string(state) else {
        return;
    };
    let name = text.split('[').next().unwrap_or(&text);
    if ![CONDUIT, REDSTONE_CONDUIT, ENERGY_CONDUIT, FLUID_CONDUIT].contains(&name) {
        return;
    }
    let held = tool.item().id(host);
    let hide = hides_facades(&held);
    let reads: &dyn Host = &*host;
    event
        .drops
        .retain(|stack| !drop_hidden(&stack.item().id(reads), hide));
}

/// A right click with a facade item on a conduit face covers that face: the
/// item id is saved in the block entity, the block's `facade_<face>` property
/// selects the plate, and one item leaves the clicking hand (not in creative,
/// as upstream's `addFacade`). Answers whether the click was the facade's; a
/// face that already has one, or a hand without a facade, lets the conduit
/// screen open instead (upstream passes the interaction on).
fn apply_facade(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> bool {
    let Some(stack) = click.stack else {
        return false;
    };
    if stack.item().id(host) != FACADE_ITEM {
        return false;
    }
    let Some(face) = face_towards(click.hit.face) else {
        return false;
    };
    let dimension = click.dimension.key().id().to_owned();
    let Some(level) = host.level(&dimension) else {
        return false;
    };
    let Some((kind, entity)) = any_conduit_at(host, level, click.pos) else {
        return false;
    };
    let Some(mut data) = entity.data(host) else {
        return false;
    };
    let config = read_config_for(kind, &data);
    if config.facade(face).is_some() {
        return false;
    }
    let config = config.with_facade(face, Some(FACADE_ITEM.to_string()));
    write_config(&mut data, &config);
    if entity.replace_data(host, data).is_err() {
        return false;
    }
    host.set_block_property_with(
        click.pos,
        &facade_property(face),
        "true",
        BlockUpdateFlags::CLIENTS.bits(),
    );
    consume_one(host, click);
    true
}

/// A right click with a conduit item on a conduit of another kind adds it to
/// the bundle (upstream `ConduitBundleBlock.useItemOn` -> `addConduit`): one
/// item leaves the clicking hand outside creative, the bundle is capped at
/// [`MAX_BUNDLE_CONDUITS`] and refuses a kind it already holds. Answers whether
/// the click was the bundle's.
fn apply_conduit_add(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> bool {
    let Some(stack) = click.stack else {
        return false;
    };
    let Some(kind) = conduit_kind_of_item(&stack.item().id(host)) else {
        return false;
    };
    let dimension = click.dimension.key().id().to_owned();
    let Some(level) = host.level(&dimension) else {
        return false;
    };
    let Some((entity, entries)) = bundle_at(host, level, click.pos) else {
        return false;
    };
    if bundle_holds(&entries, kind) || entries.len() >= MAX_BUNDLE_CONDUITS {
        return false;
    }
    let entries = with_entry(entries, kind, ConduitConfig::for_kind(kind));
    if !save_bundle(host, entity, &entries) {
        return false;
    }
    consume_one(host, click);
    true
}

/// Take one item from the clicking hand, outside creative: what placing a
/// conduit into a bundle or applying a facade costs.
fn consume_one(host: &mut dyn ServerHost, click: &BlockClick<'_>) {
    let Some(player) = host.player(click.player) else {
        return;
    };
    if player.is_creative(&*host).unwrap_or(false) {
        return;
    }
    let Some(selected) = player
        .selected_slot(&*host)
        .and_then(|slot| u32::try_from(slot).ok())
    else {
        return;
    };
    let slot = match click.hand {
        Hand::Main => selected,
        Hand::Off => OFF_HAND_SLOT,
    };
    let Some(slots) = player.inventory_slots(&*host) else {
        return;
    };
    let Some((_, held)) = slots.into_iter().find(|(at, _)| *at == slot) else {
        return;
    };
    let _ = player.set_inventory_slot(host, slot, held.shrink(1));
}

/// The items the screen shows for `config`: lime dye for a toggle that is
/// on, gray dye for off, empty for the unused slots (see
/// [`crate::runtime::screen_item`]'s layout).
fn screen_items(host: &dyn ServerHost, config: &ConduitConfig) -> Vec<Option<ItemStack>> {
    let mut items: Vec<Option<ItemStack>> = vec![None; SCREEN_SLOTS];
    for (slot, item) in items.iter_mut().enumerate() {
        if let Some(id) = screen_item(config, slot)
            && let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            *item = Some(ItemStack::of(key));
        }
    }
    items
}

/// Whether the player's main hand holds `item`. The probe's readback and the
/// facade apply answer on the server only, but the client still predicts an
/// empty off-hand click on the same block; the conduit must not open its
/// screen under either (measured for the probe in 0.2.12, for the facade in
/// 0.2.16).
fn main_hand_holds(host: &dyn ServerHost, player: PlayerRef, item: &str) -> bool {
    let Some(slot) = player.selected_slot(host) else {
        return false;
    };
    let Some(slots) = player.inventory_slots(host) else {
        return false;
    };
    let Ok(slot) = u32::try_from(slot) else {
        return false;
    };
    slots
        .into_iter()
        .any(|(at, stack)| at == slot && stack.item().id(host) == item)
}

/// A right click on a conduit: open its screen over its saved configuration
/// and bind the window to the conduit. The click is consumed.
fn open_conduit_screen(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    menus: &ScreenMenus,
) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    if player.is_secondary_use_active(&*host).unwrap_or(false) {
        return None;
    }
    if main_hand_holds(&*host, player, CONDUIT_PROBE)
        || main_hand_holds(&*host, player, FACADE_ITEM)
        || main_hand_holds(&*host, player, YETA_WRENCH)
    {
        return None;
    }
    let dimension = click.dimension.key().id().to_owned();
    let level = host.level(&dimension)?;
    let config = config_at(host, level, click.pos)?;
    let window = match host.open_menu(
        click.player,
        SCREEN_ROWS,
        Text::literal(SCREEN_TITLE),
        screen_items(host, &config),
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(window)) => window,
        _ => return None,
    };
    menus
        .lock()
        .expect("the conduit screen lock is held for one insert")
        .insert(click.player, (window, click.pos, dimension));
    Some(InteractionResult::SuccessServer)
}

/// A screen click: flip the clicked toggle on the bound conduit (the same
/// BE write the operator commands make), redraw the screen, and ignore
/// clicks in the player's own inventory part of the window.
pub(crate) fn on_menu_clicked(
    host: &mut dyn ServerHost,
    event: &MenuClickedEvent,
    menus: &ScreenMenus,
) {
    let bound = menus
        .lock()
        .expect("the conduit screen lock is held for one read")
        .get(&event.uuid)
        .cloned();
    let Some((window, pos, dimension)) = bound else {
        return;
    };
    if window != event.window {
        return;
    }
    let Some(menu) = host.menu(event.uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let Some(MenuSlotBacking::Native(index)) = menu.slot_backing(host, slot) else {
        return;
    };
    let Some(toggle) = screen_toggle_at(index) else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some((kind, entity)) = any_conduit_at(host, level, pos) else {
        return;
    };
    let Some(mut data) = entity.data(host) else {
        return;
    };
    let config = screen_toggle_flip(read_config_for(kind, &data), toggle);
    write_config(&mut data, &config);
    if entity.replace_data(host, data).is_err() {
        return;
    }
    let _ = host.menu_set_items(event.uuid, window, screen_items(host, &config));
}

/// A screen close: forget its binding.
pub(crate) fn on_menu_closed(event: &mod_api::MenuClosedEvent, menus: &ScreenMenus) {
    let mut bound = menus
        .lock()
        .expect("the conduit screen lock is held for one forget");
    if bound
        .get(&event.uuid)
        .is_some_and(|(window, _, _)| *window == event.window)
    {
        bound.remove(&event.uuid);
    }
}

/// The stack component that carries a conduit item's tier, upstream's
/// `enderio:conduit`: the tier id text (`enderio:item`,
/// `enderio:enhanced_item`, `enderio:ender_item`) its recipe stamped on
/// the stack. Registered before content loads ([`declare_tier_component`]).
pub(crate) const TIER_COMPONENT: &str = "enderio:conduit";

/// The `enderio:conduit` component's typed handle: a string tag or not
/// this component (a non-string value reads as no tier, never guessed).
struct TierTag;

impl Component for TierTag {
    type Value = Tag;

    fn id(&self) -> &str {
        TIER_COMPONENT
    }

    /// A value that is not the tier-id string is not this component.
    fn decode(&self, value: &Tag) -> Option<Tag> {
        match value {
            Tag::String(_) => Some(value.clone()),
            _ => None,
        }
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Register the tier component before content (and so the item's stack
/// codec and the recipes' result components) load.
pub(crate) fn declare_tier_component(types: &mut Vec<String>) {
    types.push(TIER_COMPONENT.to_owned());
}

/// The tier `stack` carries, if it carries the component at all.
fn stack_tier(stack: &ItemStack) -> Option<ConduitTier> {
    match stack.get(&TierTag)? {
        Tag::String(text) => Some(tier_from_component(Some(&text.to_string_lossy()))),
        _ => None,
    }
}

/// The conduit item's Part: a placed conduit takes its stack's tier
/// (upstream: the placed stack's `enderio:conduit` component decides the
/// bundle node's conduit type). A stack with no component places the
/// basic tier, which is the fresh conduit's default, so nothing writes.
pub(crate) struct PlacedTier;

#[mod_api::horizon_part]
impl ItemPart for PlacedTier {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(tier) = stack_tier(event.stack) else {
            return;
        };
        let dimension = event.placer.map_or_else(
            || host.dimension().to_owned(),
            |placer| {
                placer
                    .dimension(&*host)
                    .map_or_else(|| host.dimension().to_owned(), |id| id.to_string())
            },
        );
        let Some(level) = host.level(&dimension) else {
            return;
        };
        let Some((_kind, entity)) = any_conduit_at(host, level, event.pos) else {
            return;
        };
        let Some(mut data) = entity.data(host) else {
            return;
        };
        let config = read_config(&data).with_tier(tier);
        write_config(&mut data, &config);
        let _ = entity.replace_data(host, data);
    }
}

/// The Yeta Wrench's own first say on a click: upstream's `YetaWrenchItem`
/// handles the sneak-removal on the item, before the block. Sneaking on a
/// conduit removes the newest conduit from its bundle and hands its item
/// back; every other click passes to the block's part, which cuts or
/// restores a face.
pub(crate) struct YetaWrenchPart;

#[mod_api::horizon_part]
impl ItemPart for YetaWrenchPart {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.stack;
        if stack.item().id(&*host) != YETA_WRENCH {
            return None;
        }
        let click = event.click;
        let sneaking = host
            .player(click.player)
            .and_then(|player| player.is_secondary_use_active(&*host))
            .unwrap_or(false);
        if !sneaking {
            return None;
        }
        let dimension = click.dimension.key().id().to_owned();
        let level = host.level(&dimension)?;
        let (entity, entries) = bundle_at(host, level, click.pos)?;
        remove_newest_conduit(host, click, entity, entries)
            .then_some(InteractionResult::SuccessServer)
    }
}

/// The conduit probe: a right click on a conduit prints its readout (the
/// same eight `/enderio info` lines) and ends the click; on any other block
/// the click passes through to the block and the item.
pub(crate) struct ConduitProbe;

#[mod_api::horizon_part]
impl ItemPart for ConduitProbe {
    /// Upstream `ConduitProbeItem.onItemUseFirst`: the held item's first say
    /// on the click, before the block's own behaviour (a conduit's screen).
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dimension = click.dimension.key().id().to_owned();
        let level = host.level(&dimension)?;
        show_info(host, level, click.pos).then_some(InteractionResult::SuccessServer)
    }
}

/// The conduit block entity at `pos` when the block there is `conduit`.
fn entity_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    conduit: BlockKey,
) -> Option<BlockEntityRef> {
    (level.block(host, pos) == Some(conduit))
        .then(|| host.block_entity(level, pos))
        .flatten()
}

/// The conduit kind `pos` holds, if a conduit block stands there.
fn conduit_kind(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> Option<ConduitKind> {
    let block = level.block(host, pos)?;
    if Some(block) == host.block_key(CONDUIT) {
        Some(ConduitKind::Item)
    } else if Some(block) == host.block_key(REDSTONE_CONDUIT) {
        Some(ConduitKind::Redstone)
    } else if Some(block) == host.block_key(ENERGY_CONDUIT) {
        Some(ConduitKind::Energy)
    } else if Some(block) == host.block_key(FLUID_CONDUIT) {
        Some(ConduitKind::Fluid)
    } else {
        None
    }
}

/// Either conduit's block entity at `pos`, with its kind: the commands, the
/// probe and the screen address a conduit by position, not by type.
fn any_conduit_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
) -> Option<(ConduitKind, BlockEntityRef)> {
    let kind = conduit_kind(host, level, pos)?;
    let conduit = match kind {
        ConduitKind::Item => host.block_key(CONDUIT)?,
        ConduitKind::Redstone => host.block_key(REDSTONE_CONDUIT)?,
        ConduitKind::Energy => host.block_key(ENERGY_CONDUIT)?,
        ConduitKind::Fluid => host.block_key(FLUID_CONDUIT)?,
    };
    Some((kind, entity_at(host, level, pos, conduit)?))
}

/// The configuration the conduit at `pos` saves, under its kind's upstream
/// defaults; `None` where no conduit or no block entity stands.
fn config_at(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> Option<ConduitConfig> {
    let (kind, entity) = any_conduit_at(host, level, pos)?;
    let data = entity.data(host)?;
    Some(read_config_for(kind, &data))
}

/// The side of the block beside a conduit that faces it: the face opposite the conduit's own (a
/// conduit above a chest takes and puts items through the chest's upward side).
fn side_towards_conduit(face: Face) -> Direction {
    Direction::ALL[face].opposite()
}

/// The item handler of the block beside `face`, if that block has one reachable from the
/// touching side (the pin's `ITEMS` capability, NeoForge's `Capabilities.Item.BLOCK`).
fn inventory(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: Face,
) -> Option<Capability<dyn ResourceHandler<ItemResource>>> {
    // The neighbour is reached through the side facing the conduit.
    let side = side_towards_conduit(face);
    let handler = level.capability(host, &ITEMS, pos, Some(side))?;
    (handler.size(host) > 0).then_some(handler)
}

/// The energy handler of the block beside `face` of the conduit at `pos`, if
/// that block has one reachable from the touching side (the pin's `ENERGY`
/// capability, NeoForge's `Capabilities.Energy.BLOCK`).
fn energy_handler(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: Face,
) -> Option<Capability<dyn EnergyHandler>> {
    // The neighbour is reached through the side facing the conduit.
    let next = beside(pos, face);
    let side = side_towards_conduit(face);
    level.capability(host, &ENERGY, next, Some(side))
}

/// The fluid handler of the block beside `face` of the conduit at `pos`, if
/// that block has one reachable from the touching side (the pin's `FLUIDS`
/// capability, NeoForge's `Capabilities.Fluid.BLOCK`).
fn fluid_handler(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: Face,
) -> Option<Capability<dyn ResourceHandler<FluidResource>>> {
    // The neighbour is reached through the side facing the conduit.
    let next = beside(pos, face);
    let side = side_towards_conduit(face);
    level.capability(host, &FLUIDS, next, Some(side))
}

/// What the block beside face `face` of the conduit at `pos` is, as `kind`
/// reaches it: an item conduit an item container, an energy conduit an energy
/// handler, a redstone conduit any non-air block. A neighbouring conduit
/// continues the network only when its own bundle holds the same kind.
fn neighbour(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: Face,
    kind: ConduitKind,
) -> Neighbour {
    let next = beside(pos, face);
    if holds_kind(host, level, next, kind) {
        return Neighbour::Conduit;
    }
    match kind {
        ConduitKind::Energy => {
            if energy_handler(host, level, pos, face).is_some() {
                Neighbour::Energy
            } else if level.block(host, next).is_some() {
                Neighbour::Block
            } else {
                Neighbour::Nothing
            }
        }
        ConduitKind::Fluid => {
            if fluid_handler(host, level, pos, face).is_some() {
                Neighbour::Fluid
            } else if level.block(host, next).is_some() {
                Neighbour::Block
            } else {
                Neighbour::Nothing
            }
        }
        ConduitKind::Redstone => match level.block(host, next) {
            Some(_) => Neighbour::Block,
            None => Neighbour::Nothing,
        },
        ConduitKind::Item => match inventory(host, level, next, face) {
            Some(_) => Neighbour::Inventory,
            None => match level.block(host, next) {
                Some(_) => Neighbour::Block,
                None => Neighbour::Nothing,
            },
        },
    }
}

fn neighbours(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    kind: ConduitKind,
) -> [Neighbour; FACE_COUNT] {
    std::array::from_fn(|face| neighbour(host, level, pos, face, kind))
}

/// Give the conduit at `pos` the connection state `bits`, writing only the faces that changed.
/// The state is the block's six boolean properties, so the drawn arms follow it.
fn show_connections(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, bits: u8) {
    for (face, name) in FACE_NAMES.iter().enumerate() {
        let want = if is_connected(bits, face) {
            "true"
        } else {
            "false"
        };
        if level.block_property(host, pos, name).as_deref() == Some(want) {
            continue;
        }
        // `UPDATE_CLIENTS`, as a crop's growth: the clients get the write and neighbours'
        // shapes update, without neighbour updates of their own.
        host.set_block_property_with(pos, name, want, BlockUpdateFlags::CLIENTS.bits());
    }
}

/// Give the conduit at `pos` its facade plate properties from the saved
/// configuration (`facade_<face>` true on a covered face), writing only the
/// faces that changed. The saved facade itself is the block entity's; the
/// property is the model's selector, so a restored world heals here.
fn show_facades(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, config: &ConduitConfig) {
    for face in 0..FACE_COUNT {
        let want = if config.facade(face).is_some() {
            "true"
        } else {
            "false"
        };
        let name = facade_property(face);
        if level.block_property(host, pos, &name).as_deref() == Some(want) {
            continue;
        }
        host.set_block_property_with(pos, &name, want, BlockUpdateFlags::CLIENTS.bits());
    }
}

/// The network one conduit kind belongs to: every position reachable through
/// other bundles holding that same kind.
fn network_of(
    host: &mut dyn ServerHost,
    level: LevelRef,
    start: Pos,
    kind: ConduitKind,
) -> Vec<Pos> {
    let mut seen: BTreeSet<Pos> = BTreeSet::new();
    let mut queue = vec![start];
    seen.insert(start);
    while let Some(pos) = queue.pop() {
        // A face the player cut with the Yeta Wrench is not part of the
        // network (upstream `ConnectionStatus.DISABLED` is not connected).
        let disabled = config_in_bundle(host, level, pos, kind)
            .map(|config| config.disabled_connections())
            .unwrap_or(0);
        for face in 0..FACE_COUNT {
            if disabled & (1 << face) != 0 {
                continue;
            }
            let next = beside(pos, face);
            if seen.contains(&next) || neighbour(host, level, pos, face, kind) != Neighbour::Conduit
            {
                continue;
            }
            seen.insert(next);
            queue.push(next);
        }
    }
    seen.into_iter().collect()
}

/// One inventory a network reaches: the conduit and face that reach it.
#[derive(Debug, Clone, Copy)]
struct Endpoint {
    conduit: Pos,
    face: Face,
    port: Port,
}

/// The inventories the network's conduits reach, in conduit then face order. Each side's
/// extraction is gated here by its redstone control and the conduit's own signal (upstream
/// `ConduitBundleBlockEntity.hasRedstoneSignal` = `level.hasNeighborSignal(pos)`), so the
/// cycle below only sees the sides that may extract now.
fn endpoints(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    kind: ConduitKind,
) -> Vec<Endpoint> {
    let mut found = Vec::new();
    for &pos in conduits {
        let Some(config) = config_in_bundle(host, level, pos, kind) else {
            continue;
        };
        let bits = visible_connections(
            connection_bits_for(kind, neighbours(host, level, pos, kind)),
            config.disabled_connections(),
        );
        let has_signal = level.has_neighbor_signal(host, pos);
        for mut port in ports(bits, &config) {
            if neighbour(host, level, pos, port.face, kind) != Neighbour::Inventory {
                continue;
            }
            port.extract = config.can_extract(port.face, has_signal);
            found.push(Endpoint {
                conduit: pos,
                face: port.face,
                port,
            });
        }
    }
    found
}

/// A network cycle's phase, from the lowest conduit's position: it spreads a level's networks
/// over the cycle as upstream's `tickOffset` does. Taken modulo the extracting
/// conduit tier's own cycle length.
fn phase_of(conduits: &[Pos], ticks_per_cycle: u64) -> u64 {
    let Some([x, y, z]) = conduits.first().copied() else {
        return 0;
    };
    (i64::from(x) + i64::from(y) + i64::from(z)).rem_euclid(ticks_per_cycle as i64) as u64
}

/// Move items from a handler into itself the way upstream's ticker does:
/// the extract is only simulated, the items are inserted into the still
/// full handler first, and the real extract follows (`ItemConduitTicker`
/// lines 75-76,150-155). A full source slot therefore cannot take its own
/// returned items back and they land in the next accepting slot, which is
/// the slot-level difference self-feed on/off shows. `move_resources`
/// extracts first and would merge them straight back, netting zero.
/// Each slot's move is one transaction: an insert the matching extract
/// cannot answer is rolled back whole.
fn move_self_feed(
    host: &mut dyn ServerHost,
    handler: &Capability<dyn ResourceHandler<ItemResource>>,
    accepted: &std::collections::HashMap<mod_api::ItemKey, bool>,
    budget: u32,
) -> u32 {
    let mut moved = 0;
    for index in 0..handler.size(host) {
        while moved < budget {
            let Some(resource) = handler
                .resource(host, index)
                .filter(|resource| accepted.get(&resource.item()).copied().unwrap_or(false))
            else {
                break;
            };
            let want = (budget - moved).min(handler.amount(host, index));
            if want == 0 {
                break;
            }
            let step = host.transaction(|host, tx| {
                let inserted = handler.insert_any(host, tx, &resource, want);
                if inserted == 0 {
                    return Ok(0);
                }
                let extracted = handler.extract(host, tx, index, &resource, inserted);
                if extracted != inserted {
                    return Err(());
                }
                Ok(inserted)
            });
            match step {
                Ok(0) | Err(()) => break,
                Ok(went) => moved += went,
            }
        }
        if moved >= budget {
            break;
        }
    }
    moved
}

/// Move items in one network for one cycle: each extracting side hands up to
/// its conduit tier's jar-data `transfer_rate` items to the inserting sides,
/// in the order its configuration gives, on its tier's own cycle ticks. An
/// inventory that has room takes the items; the next one gets what is left,
/// as upstream walks its insert paths. Only insert sides on the extracting
/// side's own dye channel are destinations — upstream ticks a network per
/// channel (`ItemConduitTicker.tickChannel` over `network.allChannels()`),
/// so a channel with no matching insert side moves nothing that cycle.
fn tick_network(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    game_time: u64,
    kind: ConduitKind,
) {
    let ends = endpoints(host, level, conduits, kind);
    for source in &ends {
        if !source.port.extract {
            continue;
        }
        let Some(source_config) = config_in_bundle(host, level, source.conduit, kind) else {
            continue;
        };
        let tier = source_config.tier();
        if !is_cycle_tick(game_time, phase_of(conduits, tier.ticks_per_cycle), tier) {
            continue;
        }
        let cycle = game_time / tier.ticks_per_cycle;
        let channel = source.port.extract_channel;
        let insert: Vec<Endpoint> = ends
            .iter()
            .copied()
            // The self path (this same conduit and face) is taken only when
            // the extract side's self-feed flag is on, upstream's default
            // being off. A destination must also share the extracting
            // side's dye channel (upstream's per-channel tick).
            .filter(|endpoint| {
                endpoint.port.insert
                    && channels_match(channel, endpoint.port.insert_channel)
                    && may_self_feed(
                        source.port.self_feed,
                        endpoint.conduit == source.conduit && endpoint.face == source.face,
                    )
            })
            .collect();
        if insert.is_empty() {
            continue;
        }
        let ports: Vec<Port> = insert.iter().map(|endpoint| endpoint.port).collect();
        let round_robin = source_config.round_robin();
        let (from_pos, from_face) = (beside(source.conduit, source.face), source.face);
        let Some(from) = inventory(host, level, from_pos, from_face) else {
            continue;
        };
        let mut budget = tier.transfer_rate;
        for index in insert_order(&ports, cycle, round_robin) {
            if budget == 0 {
                break;
            }
            let (to_pos, to_face) = (
                beside(insert[index].conduit, insert[index].face),
                insert[index].face,
            );
            let Some(to) = inventory(host, level, to_pos, to_face) else {
                continue;
            };
            let Some(dest_config) = config_in_bundle(host, level, insert[index].conduit, kind)
            else {
                continue;
            };
            // Both filters judge every kind: the source side's extract list
            // and this destination side's insert list (upstream
            // `ItemConduitTicker` tests EXTRACT then INSERT per path). The
            // kinds the source holds now are mapped to their ids once, so
            // the move's predicate stays the runtime's tested one.
            let mut accepted: std::collections::HashMap<mod_api::ItemKey, bool> =
                std::collections::HashMap::new();
            for slot in 0..from.size(host) {
                if let Some(resource) = from.resource(host, slot) {
                    let key = resource.item();
                    accepted.entry(key).or_insert_with(|| {
                        let id = key.id(host);
                        source_config.accepts_extract(source.face, &id)
                            && dest_config.accepts_insert(insert[index].face, &id)
                    });
                }
            }
            // The capability's own move, in a transaction: an item the target refuses stays in
            // its slot and the next destination gets what is left of the cycle's budget.
            // The self path moves insert-first instead (see `move_self_feed`):
            // extract-first into the same handler would net zero.
            let is_self =
                insert[index].conduit == source.conduit && insert[index].face == source.face;
            let went = if is_self {
                move_self_feed(host, &from, &accepted, budget)
            } else {
                host.transaction(|host, tx| {
                    move_resources(
                        host,
                        &from,
                        &to,
                        |resource| accepted.get(&resource.item()).copied().unwrap_or(false),
                        budget,
                        tx,
                    )
                })
                .unwrap_or(0)
            };
            budget -= went.min(budget);
        }
    }
}

/// After the level's tick: refresh every queued conduit's drawn connections and, on each
/// network's cycle tick, move items (item conduit) or pass redstone power (redstone conduit).
/// A position may hold several conduit kinds (the bundle): each kind walks and ticks its own
/// network, and is deduplicated per kind, not per position.
pub(crate) fn on_level_tick_post(
    host: &mut dyn ServerHost,
    level: LevelRef,
    queued: BTreeSet<Pos>,
) {
    if queued.is_empty() {
        return;
    }
    let Some(game_time) = level.game_time(host) else {
        return;
    };
    let game_time = game_time.max(0) as u64;
    let mut done: BTreeSet<(ConduitKind, Pos)> = BTreeSet::new();
    for pos in queued {
        let Some((_, entries)) = bundle_at(host, level, pos) else {
            continue;
        };
        for kind in bundle_kinds(&entries) {
            if !done.insert((kind, pos)) {
                continue;
            }
            let network = network_of(host, level, pos, kind);
            for &member in &network {
                refresh_drawn(host, level, member);
                if let Some((_, member_entries)) = bundle_at(host, level, member)
                    && let Some(host_entry) = member_entries.first()
                {
                    show_facades(host, level, member, &host_entry.config);
                }
            }
            match kind {
                // Each extracting side gates itself on its own tier's cycle ticks
                // inside `tick_network` (basic/enhanced 20, ender 10).
                ConduitKind::Item => tick_network(host, level, &network, game_time, kind),
                ConduitKind::Redstone => redstone_network_tick(host, level, &network, kind),
                ConduitKind::Energy => energy_network_tick(host, level, &network, kind),
                ConduitKind::Fluid => {
                    fluid_network_tick(host, level, &network, kind, game_time);
                }
            }
            done.extend(network.into_iter().map(|member| (kind, member)));
        }
    }
}

/// Write a position's drawn connection state: the union over every conduit in
/// its bundle, each with its own neighbours and cut faces. The block has one
/// set of six properties, so the union is all it can show; upstream draws each
/// conduit's own arms.
fn refresh_drawn(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
    let Some((_, entries)) = bundle_at(host, level, pos) else {
        return;
    };
    let per_kind: Vec<(u8, u8)> = entries
        .iter()
        .map(|entry| {
            (
                connection_bits_for(entry.kind, neighbours(host, level, pos, entry.kind)),
                entry.config.disabled_connections(),
            )
        })
        .collect();
    show_connections(host, level, pos, bundle_connections(&per_kind));
}

// ---------------------------------------------------------------------------
// The redstone conduit: per-channel signal pass and the published mirror
// ---------------------------------------------------------------------------

/// The weak and strong signal each redstone conduit provides per face, keyed
/// by `(dimension id, position)`. The `block_signal` Part answers from this
/// mirror instead of reading the world (the pin hook is a hot path that must
/// not), so an answer is at most one tick old; the level tick republishes it.
type SignalCache = std::collections::HashMap<(String, Pos), ([i32; FACE_COUNT], [i32; FACE_COUNT])>;

static SIGNALS: std::sync::LazyLock<std::sync::Mutex<SignalCache>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(SignalCache::new()));

/// The mirror at `pos` in `dimension`, zero before the first tick published
/// there (a fresh conduit provides nothing).
fn signals_at(dimension: &str, pos: Pos) -> ([i32; FACE_COUNT], [i32; FACE_COUNT]) {
    SIGNALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&(dimension.to_owned(), pos))
        .copied()
        .unwrap_or(([0; FACE_COUNT], [0; FACE_COUNT]))
}

/// Publish the mirror; true when it changed, so the caller wakes neighbours.
fn publish_signals(
    dimension: String,
    pos: Pos,
    arrays: ([i32; FACE_COUNT], [i32; FACE_COUNT]),
) -> bool {
    let mut map = SIGNALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    map.insert((dimension, pos), arrays) != Some(arrays)
}

/// The index of a `Direction` in vanilla's order (our [`Face`] ids).
fn face_of(direction: Direction) -> Face {
    Direction::ALL
        .iter()
        .position(|known| *known == direction)
        .unwrap_or(0)
}

/// The redstone Part of the redstone conduit block: it answers redstone queries
/// from the tick-published mirror, declares itself a signal source (so vanilla
/// wire connects) and lets wire connect to it.
pub(crate) struct RedstoneSignalPart;

#[mod_api::horizon_part]
impl BlockPart for RedstoneSignalPart {
    /// `ConduitBundleBlock.getSignal/getDirectSignal` via
    /// `getNetworkSignal`: the weak signal is the face's insert-channel
    /// signal, the direct signal only where the side asks for a strong one.
    /// The pin fires this Part with the **output side** (the opposite of
    /// `SignalGetter`'s input direction, `native_level_signals.rs`), so
    /// `event.face` is the conduit's own side and indexes the mirror directly.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_block(event.state) != Some(REDSTONE_CONDUIT) {
            return;
        }
        let (weak, strong) = signals_at(
            event.dimension.key().id(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
        let face = face_of(event.face);
        event.signal = if event.direct {
            strong[face]
        } else {
            weak[face]
        };
    }

    fn is_signal_source(&self, level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        if level.state_block(event.state) == Some(REDSTONE_CONDUIT) {
            event.source = true;
        }
    }

    /// Vanilla redstone wire connects to the conduit, as it does to any
    /// signal source (upstream's `canRedstoneConnectTo`).
    fn should_redstone_wire_connect_to(
        &self,
        level: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        if level.state_block(event.state) == Some(REDSTONE_CONDUIT) {
            event.connected = true;
        }
    }
}

/// One level tick of a redstone conduit network: every extracting side's
/// neighbour signal raises its channel (upstream `RedstoneConduitTicker
/// .tickNetwork` reading `level.getSignal`), then every inserting side
/// publishes its insert channel's signal and the blocks around it re-read
/// when that output changed (`ConduitBundleBlock.getNetworkSignal`).
fn redstone_network_tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    kind: ConduitKind,
) {
    let mut reads: Vec<(DyeChannel, i32)> = Vec::new();
    let mut sides: Vec<(Pos, Vec<RedstonePort>)> = Vec::new();
    for &pos in conduits {
        let Some(config) = config_in_bundle(host, level, pos, kind) else {
            continue;
        };
        let bits = visible_connections(
            connection_bits_for(kind, neighbours(host, level, pos, kind)),
            config.disabled_connections(),
        );
        let mut ports_here = Vec::new();
        for face in 0..FACE_COUNT {
            if !is_connected(bits, face) {
                continue;
            }
            if config.extract(face) {
                // The neighbour's signal toward the conduit: `signal(pos,
                // direction)` is called by the receiver with `direction`
                // pointing from itself to `pos` (`SignalGetter
                // .hasNeighborSignal`), so the conduit reads the source
                // beside `face` with that same face direction.
                let read = level
                    .signal(host, beside(pos, face), Direction::ALL[face])
                    .unwrap_or(0);
                reads.push((config.extract_channel(face), read));
            }
            ports_here.push(RedstonePort {
                face,
                extract: config.extract(face),
                extract_channel: config.extract_channel(face),
                insert: config.insert(face),
                insert_channel: config.insert_channel(face),
                // Upstream's per-side `isStrongOutputSignal` is not ported:
                // no saved field carries it, so every output is weak.
                strong: false,
            });
        }
        sides.push((pos, ports_here));
    }
    let signals = redstone_channels(&reads);
    let dimension = level.dimension().id(host).unwrap_or_default();
    for (pos, ports_here) in sides {
        let (weak, strong) = redstone_outputs(&ports_here, &signals);
        if publish_signals(dimension.clone(), pos, (weak, strong))
            && let Some(state) = level.block_state(host, pos)
        {
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

// ---------------------------------------------------------------------------
// The energy conduit: FE between energy handlers and its capability proxy
// ---------------------------------------------------------------------------

/// One energy handler a network reaches: the conduit and face that reach it.
#[derive(Debug, Clone, Copy)]
struct EnergyEndpoint {
    conduit: Pos,
    face: Face,
    /// Whether this side may pull now (its toggle and its redstone control).
    extract: bool,
    /// Whether this side may push (upstream `canInsert` is the toggle alone).
    insert: bool,
    /// Higher is tried first as an insert destination.
    priority: i32,
}

/// The energy handlers the network's conduits reach, in conduit then face
/// order. A side is an endpoint when its neighbour answers `ENERGY`; its
/// extraction is gated by the redstone control here, as the item network's is.
fn energy_endpoints(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    kind: ConduitKind,
) -> Vec<EnergyEndpoint> {
    let mut found = Vec::new();
    for &pos in conduits {
        let Some(config) = config_in_bundle(host, level, pos, kind) else {
            continue;
        };
        let bits = visible_connections(
            connection_bits_for(kind, neighbours(host, level, pos, kind)),
            config.disabled_connections(),
        );
        let has_signal = level.has_neighbor_signal(host, pos);
        for port in transfer_ports(bits, &config) {
            if neighbour(host, level, pos, port.face, kind) != Neighbour::Energy {
                continue;
            }
            found.push(EnergyEndpoint {
                conduit: pos,
                face: port.face,
                extract: config.can_extract(port.face, has_signal),
                insert: port.insert,
                priority: port.priority,
            });
        }
    }
    found
}

/// The insert destinations of a network, highest priority first (ties keep
/// face order), each with the room its handler reports. The self path is
/// skipped: upstream's energy conduit never feeds itself (GH-1384).
fn energy_destinations(
    host: &mut dyn ServerHost,
    level: LevelRef,
    ends: &[EnergyEndpoint],
    source: &EnergyEndpoint,
) -> Vec<(Capability<dyn EnergyHandler>, u32)> {
    let mut order: Vec<&EnergyEndpoint> = ends
        .iter()
        .filter(|end| end.insert && !(end.conduit == source.conduit && end.face == source.face))
        .collect();
    order.sort_by_key(|end| std::cmp::Reverse(end.priority));
    let mut found = Vec::new();
    for end in order {
        if let Some(handler) = energy_handler(host, level, end.conduit, end.face) {
            let room = handler.capacity(host).saturating_sub(handler.amount(host));
            found.push((handler, room));
        }
    }
    found
}

/// One tick of an energy conduit network: each extracting side pulls up to
/// `ENERGY_TRANSFER_RATE` FE from its neighbour and hands it to the network's
/// inserting sides in priority order. Upstream's `EnergyConduitStorage`
/// forwards what a neighbour pushes into an extract side; a passive battery
/// pushes nothing, so the network also pulls from its extract sides here, the
/// same per-side configuration driving both ways.
fn energy_network_tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    kind: ConduitKind,
) {
    let ends = energy_endpoints(host, level, conduits, kind);
    for source in &ends {
        if !source.extract {
            continue;
        }
        let Some(from) = energy_handler(host, level, source.conduit, source.face) else {
            continue;
        };
        let mut available = from.amount(host);
        if available == 0 {
            continue;
        }
        let destinations = energy_destinations(host, level, &ends, source);
        let rooms: Vec<u32> = destinations.iter().map(|(_, room)| *room).collect();
        let allocations = transfer_allocation(ENERGY_TRANSFER_RATE, available, &rooms);
        for ((to, _), want) in destinations.iter().zip(allocations) {
            if want == 0 {
                continue;
            }
            let moved = host
                .transaction(|host, tx| move_energy(host, &from, to, want, tx))
                .unwrap_or(0);
            available = available.saturating_sub(moved);
            if available == 0 {
                break;
            }
        }
    }
}

/// The `ENERGY` capability of an energy conduit, upstream's
/// `EnergyConduitStorage`: a side that may extract accepts FE from its
/// neighbour and forwards it, in the caller's transaction, to the network's
/// inserting sides. Every other side answers an empty handler
/// (`EnergyConduitStorageStub`) so a neighbour still sees a capability.
pub(crate) struct ConduitEnergy {
    at: BlockSide,
}

impl ConduitEnergy {
    pub(crate) fn new(at: BlockSide) -> Self {
        ConduitEnergy { at }
    }

    /// The face the side names, in the port's face order.
    fn face(&self) -> Option<Face> {
        let side = self.at.side?;
        Direction::ALL
            .iter()
            .position(|direction| *direction == side)
    }
}

impl EnergyHandler for ConduitEnergy {
    fn amount(&self, _host: &mut dyn ServerHost) -> u32 {
        0
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        0
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }

    /// Upstream `EnergyConduitStorage.receiveEnergy`: a neighbour hands FE to
    /// an extract side and it goes straight to the network's insert sides,
    /// capped per path by the conduit's transfer rate.
    fn insert(&self, host: &mut dyn ServerHost, tx: &Transaction, amount: u32) -> u32 {
        let Some(face) = self.face() else {
            return 0;
        };
        let (level, pos) = (self.at.level, self.at.pos);
        // The bundle must hold an energy conduit; its entry carries the config.
        let Some(config) = config_in_bundle(host, level, pos, ConduitKind::Energy) else {
            return 0;
        };
        if !config.can_extract(face, level.has_neighbor_signal(host, pos)) {
            return 0;
        }
        let network = network_of(host, level, pos, ConduitKind::Energy);
        let ends = energy_endpoints(host, level, &network, ConduitKind::Energy);
        let source = EnergyEndpoint {
            conduit: pos,
            face,
            extract: true,
            insert: config.insert(face),
            priority: config.priority(face),
        };
        let destinations = energy_destinations(host, level, &ends, &source);
        let rooms: Vec<u32> = destinations.iter().map(|(_, room)| *room).collect();
        let allocations = transfer_allocation(ENERGY_TRANSFER_RATE, amount, &rooms);
        let mut moved = 0;
        for ((to, _), want) in destinations.iter().zip(allocations) {
            if want == 0 {
                continue;
            }
            let went = to.insert(host, tx, want).min(want);
            moved += went;
            if went < want {
                break;
            }
        }
        moved
    }
}

/// The basic capacitor bank's buffer: upstream `EnergyConfig.java` gives the
/// basic bank a capacity of 500,000 FE, and Both IO mode reaches every side.
pub(crate) fn capacitor_bank_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BASIC_CAPACITOR_BANK_CAPACITY as i32,
        max_insert: BASIC_CAPACITOR_BANK_CAPACITY as i32,
        max_extract: BASIC_CAPACITOR_BANK_CAPACITY as i32,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    }
}

// ---------------------------------------------------------------------------
// The fluid conduit: fluids between fluid handlers
// ---------------------------------------------------------------------------

/// One fluid handler a network reaches: the conduit and face that reach it.
#[derive(Debug, Clone, Copy)]
struct FluidEndpoint {
    conduit: Pos,
    face: Face,
    /// Whether this side may pull now (its toggle and its redstone control).
    extract: bool,
    /// Whether this side may push (upstream `canInsert` is the toggle alone).
    insert: bool,
    /// Higher is tried first as an insert destination.
    priority: i32,
}

/// The fluid handlers the network's conduits reach, in conduit then face
/// order. A side is an endpoint when its neighbour answers `FLUIDS`; its
/// extraction is gated by the redstone control here, as the energy
/// network's is.
fn fluid_endpoints(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    kind: ConduitKind,
) -> Vec<FluidEndpoint> {
    let mut found = Vec::new();
    for &pos in conduits {
        let Some(config) = config_in_bundle(host, level, pos, kind) else {
            continue;
        };
        let bits = visible_connections(
            connection_bits_for(kind, neighbours(host, level, pos, kind)),
            config.disabled_connections(),
        );
        let has_signal = level.has_neighbor_signal(host, pos);
        for port in transfer_ports(bits, &config) {
            if neighbour(host, level, pos, port.face, kind) != Neighbour::Fluid {
                continue;
            }
            found.push(FluidEndpoint {
                conduit: pos,
                face: port.face,
                extract: config.can_extract(port.face, has_signal),
                insert: port.insert,
                priority: port.priority,
            });
        }
    }
    found
}

/// The insert destinations of a network, highest priority first (ties keep
/// face order). The self path is skipped: an insert path ends at another
/// connection, never at the extracting one.
fn fluid_destinations(
    host: &mut dyn ServerHost,
    level: LevelRef,
    ends: &[FluidEndpoint],
    source: &FluidEndpoint,
) -> Vec<Capability<dyn ResourceHandler<FluidResource>>> {
    let mut order: Vec<&FluidEndpoint> = ends
        .iter()
        .filter(|end| end.insert && !(end.conduit == source.conduit && end.face == source.face))
        .collect();
    order.sort_by_key(|end| std::cmp::Reverse(end.priority));
    order
        .into_iter()
        .filter_map(|end| fluid_handler(host, level, end.conduit, end.face))
        .collect()
}

/// One fluid ticker cycle on a network: every five game ticks each extracting
/// side drains up to [`FLUID_TRANSFER_PER_CYCLE`] mB from its neighbour's
/// tanks and hands it to the network's inserting sides in priority order,
/// each destination taking what its tanks accept (`FluidConduitTicker`:
/// `fluidRate = transferRatePerTick() * tickRate`, then the insert paths in
/// order).
fn fluid_network_tick(
    host: &mut dyn ServerHost,
    level: LevelRef,
    conduits: &[Pos],
    kind: ConduitKind,
    game_time: u64,
) {
    if !is_cycle(
        game_time,
        phase_of(conduits, FLUID_TICKS_PER_CYCLE),
        FLUID_TICKS_PER_CYCLE,
    ) {
        return;
    }
    let ends = fluid_endpoints(host, level, conduits, kind);
    for source in &ends {
        if !source.extract {
            continue;
        }
        let Some(from) = fluid_handler(host, level, source.conduit, source.face) else {
            continue;
        };
        let destinations = fluid_destinations(host, level, &ends, source);
        let mut budget = FLUID_TRANSFER_PER_CYCLE;
        for to in destinations {
            if budget == 0 {
                break;
            }
            let moved = host
                .transaction(|host, tx| move_resources(host, &from, &to, |_| true, budget, tx))
                .unwrap_or(0);
            budget -= moved;
        }
    }
}

/// The basic fluid tank's tanks: upstream `FluidTankBlockEntity.Standard`
/// holds one 16-bucket tank, and its handler reaches every face, fills and
/// drains.
pub(crate) fn basic_fluid_tank_tanks() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![FLUID_TANK_CAPACITY as i32];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = vec![0];
    tanks
}

fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// The capacitor level in a machine's capacitor slot, upstream
/// `PoweredMachineBlockEntity.getCapacitorData`: 0 for an empty or foreign
/// slot, 1/2/3 for the carried capacitor items.
fn capacitor_at(host: &mut dyn ServerHost, items: &[Option<ItemStack>], slot: usize) -> u32 {
    let item = items
        .get(slot)
        .and_then(|stack| stack.as_ref())
        .map(|stack| stack.item().id(host));
    capacitor_level(item.as_deref())
}

// ---------------------------------------------------------------------------
// The alloy smelter: the first machine
// ---------------------------------------------------------------------------

/// The alloy smelter block (and its item).
pub(crate) const ALLOY_SMELTER: &str = "enderio:alloy_smelter";

/// The alloy smelter's container: three input slots, the output and the
/// capacitor, every face reaching the four automation slots (the capacitor is
/// the player's, as upstream's `capacitor()` slot is), and the menu its block
/// opens on use (`data/enderio/horizon/menu/alloy_smelter.json`).
pub(crate) fn alloy_smelter_container() -> ModContainer {
    ModContainer {
        slots: ALLOY_SLOTS,
        faces: std::array::from_fn(|_| vec![0, 1, 2, 3]),
        inputs: vec![0, 1, 2],
        outputs: vec![3],
        menu: Some(ALLOY_MENU.to_owned()),
    }
}

/// The alloy smelter's energy buffer: upstream `EnergyConfig` gives it a
/// 64,000 uI capacity. It only takes energy (`EnergyIOMode.Input`), so no face
/// gives any out.
pub(crate) fn alloy_smelter_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: ALLOY_SMELTER_CAPACITY as i32,
        max_insert: ALLOY_SMELTER_CAPACITY as i32,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The alloy smelter's placement facing (the block part). It is a separate
/// type from the ticking part because the pin attaches a part once per block:
/// one type in both tables is refused as "attached twice".
pub(crate) struct AlloySmelterFacing;

#[mod_api::horizon_part]
impl BlockPart for AlloySmelterFacing {
    /// Upstream `MachineBlock.getStateForPlacement`: the machine faces the
    /// placer's opposite horizontal direction.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = machine_facing(event.context.yaw);
        let answer = level.state_with_property(event.state, "facing", facing)?;
        Some(Some(answer))
    }
}

/// The alloy smelter's crafting tick (the block entity part).
pub(crate) struct AlloySmelterPart;

// `BlockEntityPart` has `BlockPart` as its supertrait, so the ticking part
// needs the empty impl - as the conduit's own part has - but it is registered
// only in the block entity table.
#[mod_api::horizon_part]
impl BlockPart for AlloySmelterPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AlloySmelterPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        alloy_smelter_tick(host, event);
    }
}

/// A right click on the alloy smelter opens its menu (upstream
/// `MachineBlock.useWithoutItem`). The block's stone template opens nothing by
/// itself, so the port opens the block entity's menu itself; sneaking passes,
/// so a block can still be placed against the machine.
pub(crate) struct AlloySmelterClick;

#[mod_api::horizon_part]
impl BlockPart for AlloySmelterClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }
}

/// Open a machine's menu for the clicking player: the block's container names
/// its menu type (`ModContainer::menu`) and the player opens the block entity's
/// menu (`ServerPlayer.openMenu`). Answers whether a menu opened.
fn open_machine_menu(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    if player.is_secondary_use_active(&*host).unwrap_or(false) {
        return None;
    }
    let dimension = click.dimension.key().id().to_owned();
    let level = host.level(&dimension)?;
    let entity = host.block_entity(level, click.pos)?;
    match player.open_menu(host, entity) {
        Ok(true) => Some(InteractionResult::SuccessServer),
        _ => None,
    }
}

/// The alloy smelter's screen over its menu: the machine slots, the progress
/// arrow and the energy bar (upstream `AlloySmelterScreen`, subset: no mode
/// widget, redstone picker or IO overlay).
pub(crate) struct AlloySmelterScreen;

#[mod_api::horizon_part]
impl BlockPart for AlloySmelterScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for AlloySmelterScreen {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != ALLOY_SMELTER {
            return None;
        }
        Some(Screen {
            width: ALLOY_SCREEN_WIDTH,
            height: ALLOY_SCREEN_HEIGHT,
            slots: alloy_screen_layout(),
            inventory_x: ALLOY_SCREEN_INVENTORY_X,
            inventory_y: ALLOY_SCREEN_INVENTORY_Y,
            ..Screen::default()
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != ALLOY_SMELTER {
            return;
        }
        let data = |slot: usize| event.data.get(slot).copied().unwrap_or(0);
        let fraction = alloy_progress_fraction(data(ALLOY_DATA_PROGRESS), data(ALLOY_DATA_TOTAL));
        let [x, y, width, height] = ALLOY_ARROW;
        let [ox, oy] = event.origin;
        event
            .draw
            .fill([ox + x, oy + y, width, height], ALLOY_ARROW_TRACK);
        if fraction > 0.0 {
            event
                .draw
                .fill([ox + x, oy + y, width * fraction, height], ALLOY_ARROW_FILL);
        }
        // The energy bar: bottom-up, stored over capacity in per-mille.
        let energy = energy_bar_fraction(data(ALLOY_DATA_ENERGY));
        let [bx, by, bwidth, bheight] = ALLOY_ENERGY_BAR;
        event
            .draw
            .fill([ox + bx, oy + by, bwidth, bheight], ENERGY_BAR_TRACK);
        if energy > 0.0 {
            let filled = bheight * energy;
            event.draw.fill(
                [ox + bx, oy + by + bheight - filled, bwidth, filled],
                ENERGY_BAR_FILL,
            );
        }
        // The mode widget: upstream's AlloySmelterModeWidget, a 16x16 button
        // at (imageWidth - 6 - 16, 6 + 55). Its colour and initial say the
        // mode the data slot carries.
        let mode = AlloySmelterMode::from_saved(data(ALLOY_DATA_MODE));
        let [wx, wy, ww, wh] = ALLOY_MODE_WIDGET;
        event
            .draw
            .fill([ox + wx, oy + wy, ww, wh], STIRLING_REDSTONE_EDGE);
        event.draw.fill(
            [ox + wx + 1.0, oy + wy + 1.0, ww - 2.0, wh - 2.0],
            alloy_mode_fill(mode),
        );
        event.draw.text(
            alloy_mode_label(mode),
            [ox + wx + 5.0, oy + wy + 4.0],
            STIRLING_REDSTONE_TEXT,
            false,
        );
        // The redstone picker: upstream's RedstoneControlPickerWidget, a 16x16
        // button just above the mode widget at
        // (imageWidth - 6 - 16, 6 + 55 - (16 + 2)).
        let control = RedstoneControl::from_saved(data(ALLOY_DATA_REDSTONE));
        let [rx, ry, rw, rh] = ALLOY_REDSTONE_WIDGET;
        event
            .draw
            .fill([ox + rx, oy + ry, rw, rh], STIRLING_REDSTONE_EDGE);
        event.draw.fill(
            [ox + rx + 1.0, oy + ry + 1.0, rw - 2.0, rh - 2.0],
            redstone_picker_fill(control),
        );
        event.draw.text(
            redstone_picker_label(control),
            [ox + rx + 5.0, oy + ry + 4.0],
            STIRLING_REDSTONE_TEXT,
            false,
        );
        // The activity indicator: upstream's ActivityWidget at (153, 89),
        // 16 x 16, the highest-priority machine state's icon.
        let states = data(ALLOY_DATA_STATES) as u16;
        draw_activity_widget(event.draw, event.origin, ALLOY_ACTIVITY_WIDGET, states);
        // The IO config button (upstream's IOConfigButton at (154, 25)) and,
        // when open, the overlay strip.
        let io = alloy_io_config(event.data);
        let io_open = alloy_io_open(event.data);
        draw_io_widgets(
            event,
            ALLOY_IO_BUTTON,
            ALLOY_IO_OVERLAY,
            &ALLOY_IO_CELLS,
            io,
            io_open,
        );
    }

    /// A press on one of the screen's two pickers: the next value's menu
    /// button id (a left press advances, a right one retreats, as upstream's
    /// enum pickers). The mode widget keeps its saved ordinals; the redstone
    /// picker's ids start at [`ALLOY_REDSTONE_BUTTON_BASE`] so the one
    /// menu-button channel tells the two widgets apart.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != ALLOY_SMELTER {
            return None;
        }
        // The IO button toggles the overlay; an open overlay's cell cycles
        // that face's mode.
        if let Some(id) = io_press(
            ALLOY_IO_BUTTON,
            &ALLOY_IO_CELLS,
            event.at,
            alloy_io_open(event.data),
            alloy_io_config(event.data),
            event.right,
        ) {
            return Some(id);
        }
        if alloy_mode_at(event.at) {
            let saved = event.data.get(ALLOY_DATA_MODE).copied().unwrap_or(0);
            let mode = AlloySmelterMode::from_saved(saved);
            return Some(alloy_mode_next(mode, event.right).saved());
        }
        if alloy_redstone_at(event.at) {
            let saved = event.data.get(ALLOY_DATA_REDSTONE).copied().unwrap_or(0);
            let control = RedstoneControl::from_saved(saved);
            return Some(
                ALLOY_REDSTONE_BUTTON_BASE + redstone_picker_next(control, event.right).saved(),
            );
        }
        None
    }

    /// The pickers' tooltips: the mode's and the redstone control's upstream
    /// names.
    fn screen_tooltip(&self, _host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if event.block != ALLOY_SMELTER {
            return;
        }
        // The IO controls sit above the two pickers.
        if let Some(line) = io_tooltip(
            ALLOY_IO_BUTTON,
            &ALLOY_IO_CELLS,
            event.at,
            alloy_io_open(event.data),
            alloy_io_config(event.data),
        ) {
            event.lines.push(line);
            return;
        }
        if alloy_mode_at(event.at) {
            let saved = event.data.get(ALLOY_DATA_MODE).copied().unwrap_or(0);
            let mode = AlloySmelterMode::from_saved(saved);
            event.lines.push(format!("Mode: {}", mode.name()));
        }
        if alloy_redstone_at(event.at) {
            let saved = event.data.get(ALLOY_DATA_REDSTONE).copied().unwrap_or(0);
            let control = RedstoneControl::from_saved(saved);
            event.lines.push(format!("Redstone: {}", control.name()));
        }
        if alloy_activity_at(event.at) {
            let states = event.data.get(ALLOY_DATA_STATES).copied().unwrap_or(0);
            event.lines.extend(activity_tooltip(states as u16));
        }
    }

    /// The server half of a press: save what the button id names - a mode
    /// ordinal (upstream's `setMode` writes the `Mode` int) or, from
    /// [`ALLOY_REDSTONE_BUTTON_BASE`], a redstone control (upstream's
    /// `setRedstoneControl` writes the `RedstoneControl` name).
    fn menu_button(&self, _host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if io_menu_button(event) {
            return;
        }
        let id = event.context.id;
        match id {
            0..=2 => {
                let mode = AlloySmelterMode::from_saved(id);
                put(
                    &mut event.entity.nbt,
                    ALLOY_MODE_KEY,
                    Tag::Int(mode.saved()),
                );
            }
            ALLOY_REDSTONE_BUTTON_BASE..=ALLOY_REDSTONE_BUTTON_LAST => {
                let control = RedstoneControl::from_saved(id - ALLOY_REDSTONE_BUTTON_BASE);
                put(
                    &mut event.entity.nbt,
                    MACHINE_REDSTONE_KEY,
                    Tag::String(control.name().into()),
                );
            }
            _ => {}
        }
    }
}

/// The arrow's colours: a dark track, an orange Ender-IO-ish fill.
const ALLOY_ARROW_TRACK: u32 = 0xFF30_3030;
const ALLOY_ARROW_FILL: u32 = 0xFFFF_A540;

/// The energy bar's colours: a dark track and a red FE fill.
const ENERGY_BAR_TRACK: u32 = 0xFF30_3030;
const ENERGY_BAR_FILL: u32 = 0xFFE0_3030;

/// The redstone picker's frame and its label.
const STIRLING_REDSTONE_EDGE: u32 = 0xFF20_2020;
const STIRLING_REDSTONE_TEXT: u32 = 0xFFFF_FFFF;

/// Draw one machine's activity indicator at its widget box: a framed colour
/// square carrying the highest-priority state class's fill and initial
/// (upstream blits a per-type sprite there).
fn draw_activity_widget(
    draw: &mut dyn mod_api::DrawContext,
    origin: [f32; 2],
    widget: [f32; 4],
    states: u16,
) {
    let kind = activity_type(states);
    let [ox, oy] = origin;
    let [ax, ay, aw, ah] = widget;
    // The fill sits inside a one-pixel frame, as the picker's does.
    draw.fill([ox + ax, oy + ay, aw, ah], STIRLING_REDSTONE_EDGE);
    draw.fill(
        [ox + ax + 1.0, oy + ay + 1.0, aw - 2.0, ah - 2.0],
        activity_fill(kind),
    );
    draw.text(
        activity_label(kind),
        [ox + ax + 5.0, oy + ay + 4.0],
        STIRLING_REDSTONE_TEXT,
        false,
    );
}

/// One alloy smelter tick: pick the first recipe (file order) whose inputs the
/// three input slots hold and whose output fits, spend up to the machine's
/// usage from the saved energy buffer on it, and finish it when the recipe's
/// total FE is reached - consuming the inputs and producing the output
/// (upstream `AlloySmelterBlockEntity.serverTick` -> `craftingTaskHost.tick`
/// -> `PoweredCraftingMachineTask`).
fn alloy_smelter_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    // The recipes are the server's table; only the level the server ticks now
    // can read them.
    let Some(level) = in_place_level(host) else {
        return;
    };
    if event.entity.items.len() < ALLOY_SLOTS {
        return;
    }
    // The capacitor (upstream's `CapacitorSupport.REQUIRED`): its level scales
    // the FE one crafting tick draws (`QuadraticScalable(ENERGY_USE, 20)`).
    let capacitor = capacitor_at(
        host,
        &event.entity.items,
        crate::runtime::ALLOY_CAPACITOR_SLOT,
    );
    // The redstone control and the block's own signal: upstream's
    // `canAcceptTask()` is `hasEnergy() && !isRedstoneBlocked()`, and its
    // `serverTick` runs the crafting task host only while `canAct()`. A
    // blocked machine keeps its progress but advances none.
    let control = saved_redstone_control(&event.entity.nbt);
    let has_signal = level.has_neighbor_signal(host, event.pos);
    // Upstream `canAct()` for the state set: the redstone control allows
    // action (the energy half is the separate NO_POWER state).
    let can_act = machine_can_act(control, has_signal);
    let io = read_machine_io(&event.entity.nbt);
    let io_open = io_overlay_open(&event.entity.nbt);
    let mut inputs: [Option<MachineSlot>; ALLOY_INPUT_SLOTS] = std::array::from_fn(|_| None);
    for (index, slot) in inputs.iter_mut().enumerate() {
        if let Some(stack) = event.entity.items[index].as_ref() {
            *slot = Some(MachineSlot {
                item: stack.item().id(host),
                count: stack.count(),
            });
        }
    }
    let output = event.entity.items[ALLOY_OUTPUT_SLOT]
        .as_ref()
        .map(|stack| MachineSlot {
            item: stack.item().id(host),
            count: stack.count(),
        });
    let stored_energy = saved_amount(&event.entity.nbt, ALLOY_ENERGY_KEY);
    // What one crafting tick may spend: the machine's usage while the task is
    // accepted, nothing while the buffer is empty or the redstone control
    // blocks it (upstream never ticks the task host then).
    let usage = if alloy_can_accept_task(stored_energy, control, has_signal) {
        capacitor_quadratic(ALLOY_SMELTER_USAGE, capacitor)
    } else {
        0
    };
    let stored_progress = saved_amount(&event.entity.nbt, ALLOY_PROGRESS_KEY);
    let stored_recipe = match tag(&event.entity.nbt, ALLOY_RECIPE_KEY) {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => String::new(),
    };
    // The mode decides which recipe kinds the machine accepts (upstream
    // `findRecipe`): a vanilla smelting recipe only while `canSmelt()`, an alloy
    // one only while `canAlloy()`. The candidates keep upstream's lookup order:
    // the mod's own files, then vanilla smelting folded in as alloy recipes
    // (upstream's `RecipeManagerMixin`).
    let mode = saved_alloy_mode(&event.entity.nbt);
    let mut candidates: Vec<AlloyRecipe> = Vec::new();
    if mode.can_alloy() {
        candidates.extend(
            host.recipes_of_type(ALLOY_RECIPE_TYPE)
                .iter()
                .filter_map(|recipe| alloy_recipe_from_json(host, recipe)),
        );
    }
    if mode.can_smelt() {
        candidates.extend(
            host.recipes_of_type(VANILLA_SMELTING_TYPE)
                .iter()
                .filter_map(|recipe| smelting_recipe(host, recipe)),
        );
    }
    // The first candidate whose inputs match and whose output has room is the
    // task; a matching input with no room is upstream's FULL_OUTPUT.
    let mut matched: Option<&AlloyRecipe> = None;
    let mut input_matched = false;
    for recipe in &candidates {
        let Some(craft) = alloy_craft(&inputs, recipe) else {
            continue;
        };
        input_matched = true;
        if alloy_output_fits(output.as_ref(), &craft) {
            matched = Some(recipe);
            break;
        }
    }
    let Some(recipe) = matched else {
        // Nothing to craft: an unfinished craft loses its progress, as a
        // changed inventory gives upstream's task host a new task. The
        // menu's arrow empties too, and the indicator reads what the machine
        // reports: a matched input whose output has no room is FULL_OUTPUT,
        // an unmatched one EMPTY_INPUT, an empty buffer NO_POWER and a
        // blocking redstone control REDSTONE.
        let data = alloy_write_data(
            &mut event.entity.data,
            &AlloyMenuData {
                progress: 0,
                total: 0,
                energy: stored_energy,
                mode,
                control,
                io,
                io_open,
                states: machine_states(
                    can_act,
                    stored_energy > 0,
                    false,
                    input_matched,
                    input_matched,
                ),
            },
        );
        if stored_progress != 0 || !stored_recipe.is_empty() {
            put(&mut event.entity.nbt, ALLOY_PROGRESS_KEY, Tag::Int(0));
            put(
                &mut event.entity.nbt,
                ALLOY_RECIPE_KEY,
                Tag::String("".into()),
            );
            *event.reply = BlockEntityTickReply::Changed;
        } else if data {
            *event.reply = BlockEntityTickReply::Changed;
        }
        return;
    };
    // Progress belongs to the recipe it was made for.
    let mut progress = 0;
    if recipe.id == stored_recipe {
        progress = stored_progress;
    }
    let step = machine_tick(progress, stored_energy, recipe.energy, usage);
    let mut changed = false;
    if step.energy != stored_energy {
        put(
            &mut event.entity.nbt,
            ALLOY_ENERGY_KEY,
            Tag::Int(step.energy as i32),
        );
        changed = true;
    }
    let mut next_progress = step.progress;
    let mut next_recipe = recipe.id.as_str();
    if step.made {
        // Consume only when the output can actually be made: an unknown
        // output item must never eat the inputs.
        let made = alloy_craft(&inputs, recipe)
            .and_then(|craft| machine_stack(host, &craft.output, craft.output_count));
        if let Some(made) = made {
            alloy_consume(&mut inputs, recipe);
            for (index, slot) in inputs.iter().enumerate() {
                let stack = slot
                    .as_ref()
                    .and_then(|slot| machine_stack(host, &slot.item, slot.count));
                event.entity.items[index] = stack;
            }
            let held = event.entity.items[ALLOY_OUTPUT_SLOT].take();
            event.entity.items[ALLOY_OUTPUT_SLOT] = match held {
                Some(mut held) if held.item() == made.item() => {
                    let _ = held.grow(made.count());
                    Some(held)
                }
                _ => Some(made),
            };
            next_progress = 0;
            next_recipe = "";
            changed = true;
        } else {
            next_progress = 0;
            next_recipe = "";
        }
    }
    if next_progress != stored_progress {
        put(
            &mut event.entity.nbt,
            ALLOY_PROGRESS_KEY,
            Tag::Int(next_progress as i32),
        );
        changed = true;
    }
    if next_recipe != stored_recipe {
        put(
            &mut event.entity.nbt,
            ALLOY_RECIPE_KEY,
            Tag::String(next_recipe.into()),
        );
        changed = true;
    }
    // The menu's arrow: the FE this craft has spent and the recipe's total.
    // The entity is out for its tick, so the handle cannot be read; the tick
    // payload is the write, and `Changed` commits it to the open menu's sync.
    // The state set is upstream's getMachineStates read at the end of the
    // tick: a task runs on the matched recipe, so the input matches.
    if alloy_write_data(
        &mut event.entity.data,
        &AlloyMenuData {
            progress: step.progress,
            total: recipe.energy,
            energy: step.energy,
            mode,
            control,
            io,
            io_open,
            states: machine_states(can_act, step.energy > 0, true, true, false),
        },
    ) {
        changed = true;
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// A stack of `count` of the item `item`, when this game knows it.
fn machine_stack(host: &dyn ServerHost, item: &str, count: u32) -> Option<ItemStack> {
    let id = Identifier::parse(item).ok()?;
    let key = host.item_key(&id)?;
    ItemStack::new(key, count)
}

/// The ingredient texts one recipe entry names: an item or tag object becomes
/// `"<id>"` / `"#<tag>"`, and a NeoForge compound is walked to its children
/// (any child matches, as upstream's `CompoundIngredient`). The host's
/// `recipe_ingredient` reads only the string and list shapes, so every child
/// is read on its own; an object of any other shape contributes nothing.
fn ingredient_texts(entry: &mod_api::serde_json::Value) -> Vec<String> {
    let mut wanted = Vec::new();
    let mut pending = vec![entry];
    while let Some(node) = pending.pop() {
        let kind = node
            .get("neoforge:ingredient_type")
            .or_else(|| node.get("type"))
            .and_then(|kind| kind.as_str());
        if kind == Some("neoforge:compound") {
            if let Some(children) = node.get("children").and_then(|kids| kids.as_array()) {
                pending.extend(children);
            }
            continue;
        }
        if let Some(item) = node.get("item").and_then(|item| item.as_str()) {
            wanted.push(format!("\"{item}\""));
        } else if let Some(tag) = node.get("tag").and_then(|tag| tag.as_str()) {
            wanted.push(format!("\"#{tag}\""));
        }
    }
    wanted
}

/// One alloy-smelting recipe from its data file: the energy, the sized inputs
/// (each expanded to the items it accepts through the host's ingredient parse)
/// and the output stack.
fn alloy_recipe_from_json(host: &mut dyn ServerHost, recipe: &Recipe) -> Option<AlloyRecipe> {
    let json = &recipe.json;
    let energy = u32::try_from(json.get("energy")?.as_u64()?).ok()?;
    let mut inputs = Vec::new();
    for entry in json.get("inputs")?.as_array()? {
        let saved_count = entry.get("count").and_then(|count| count.as_u64());
        let count = u32::try_from(saved_count.unwrap_or(1)).ok()?;
        // `recipe_ingredient` reads ingredient JSON text, not a sized entry:
        // an item or tag must be a JSON string (`"minecraft:beetroot"`,
        // `"#c:ingots"`) - a bare id is invalid JSON and is refused - and the
        // host reads only the string and list shapes, so NeoForge's compound
        // is walked here to its children and each child is read on its own.
        let mut items: Vec<String> = Vec::new();
        for text in ingredient_texts(entry) {
            if let Ok(Some(ingredient)) = host.recipe_ingredient(&text) {
                items.extend(ingredient.items);
            }
        }
        items.sort();
        items.dedup();
        inputs.push(AlloyInput { count, items });
    }
    let output = json.get("output")?;
    let saved_count = output.get("count").and_then(|count| count.as_u64());
    Some(AlloyRecipe {
        id: recipe.id.clone(),
        energy,
        inputs,
        output: output.get("id")?.as_str()?.to_owned(),
        output_count: u32::try_from(saved_count.unwrap_or(1)).ok()?,
        smelting: false,
    })
}

/// Vanilla's smelting recipe type, which the alloy smelter folds in upstream
/// (`RecipeManagerMixin` converts every `SmeltingRecipe` into an alloy one).
const VANILLA_SMELTING_TYPE: &str = "minecraft:smelting";

/// One vanilla smelting recipe as the alloy smelter runs it: upstream's
/// `RecipeManagerMixin` wraps it into an `AlloySmeltingRecipe` with the
/// config's per-item energy (`vanillaItemEnergy`, 1,500) and `isSmelting` true,
/// its one sized ingredient and its result stack.
fn smelting_recipe(host: &mut dyn ServerHost, recipe: &Recipe) -> Option<AlloyRecipe> {
    let ingredient = recipe.ingredients.first()?;
    let mut items: Vec<String> = ingredient.items.iter().cloned().collect();
    items.sort();
    items.dedup();
    if items.is_empty() {
        return None;
    }
    let result = recipe.results.first()?;
    Some(AlloyRecipe {
        id: recipe.id.clone(),
        energy: ALLOY_SMELTER_VANILLA_ITEM_ENERGY,
        inputs: vec![AlloyInput { count: 1, items }],
        output: result.item().id(host),
        output_count: result.count(),
        smelting: true,
    })
}

// ---------------------------------------------------------------------------
// The SAG mill: the second machine
// ---------------------------------------------------------------------------

/// The SAG mill block (and its item).
pub(crate) const SAG_MILL: &str = "enderio:sag_mill";

/// The SAG mill's container: the input slot, its four output slots, the
/// grinding-ball slot and the capacitor, every face reaching the six
/// automation slots (the capacitor is the player's), and the menu its block
/// opens on use (`data/enderio/horizon/menu/sag_mill.json`).
pub(crate) fn sag_mill_container() -> ModContainer {
    ModContainer {
        slots: SAG_SLOTS,
        faces: std::array::from_fn(|_| (SAG_INPUT_SLOT..SAG_CAPACITOR_SLOT).collect()),
        inputs: vec![SAG_INPUT_SLOT],
        outputs: (SAG_OUTPUT_FIRST..SAG_OUTPUT_FIRST + SAG_OUTPUT_SLOTS).collect(),
        menu: Some(SAG_MENU.to_owned()),
    }
}

/// The SAG mill's energy buffer: upstream `EnergyConfig` gives it a 64,000 uI
/// capacity. It only takes energy (`EnergyIOMode.Input`), so no face gives
/// any out.
pub(crate) fn sag_mill_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: SAG_MILL_CAPACITY as i32,
        max_insert: SAG_MILL_CAPACITY as i32,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The SAG mill's placement facing (its own part: one part type may fill only
/// one table, so the facing hook is separate from the tick).
pub(crate) struct SagMillFacing;

#[mod_api::horizon_part]
impl BlockPart for SagMillFacing {
    /// Upstream `MachineBlock.getStateForPlacement`: the machine faces the
    /// placer's opposite horizontal direction.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = machine_facing(event.context.yaw);
        let answer = level.state_with_property(event.state, "facing", facing)?;
        Some(Some(answer))
    }
}

/// The SAG mill's grinding tick (the block entity part).
pub(crate) struct SagMillPart;

// `BlockEntityPart` has `BlockPart` as its supertrait, so the ticking part
// needs the empty impl - as the conduit's and the smelter's own parts have -
// but it is registered only in the block entity table.
#[mod_api::horizon_part]
impl BlockPart for SagMillPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SagMillPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        sag_mill_tick(host, event);
    }
}

/// A right click on the SAG mill opens its menu (upstream
/// `MachineBlock.useWithoutItem`). Sneaking passes, so a block can still be
/// placed against the machine.
pub(crate) struct SagMillClick;

#[mod_api::horizon_part]
impl BlockPart for SagMillClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }
}

/// The SAG mill's screen over its menu: the machine slots, the progress bar,
/// the energy bar, the grinding-ball durability bar, the redstone picker and
/// the activity indicator (upstream `SagMillScreen`, subset: no IO overlay).
pub(crate) struct SagMillScreen;

#[mod_api::horizon_part]
impl BlockPart for SagMillScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for SagMillScreen {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != SAG_MILL {
            return None;
        }
        Some(Screen {
            width: SAG_SCREEN_WIDTH,
            height: SAG_SCREEN_HEIGHT,
            slots: sag_screen_layout(),
            inventory_x: SAG_SCREEN_INVENTORY_X,
            inventory_y: SAG_SCREEN_INVENTORY_Y,
            ..Screen::default()
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != SAG_MILL {
            return;
        }
        let data = |slot: usize| event.data.get(slot).copied().unwrap_or(0);
        let fraction = sag_progress_fraction(data(SAG_DATA_PROGRESS), data(SAG_DATA_TOTAL));
        let [x, y, width, height] = SAG_ARROW;
        let [ox, oy] = event.origin;
        event
            .draw
            .fill([ox + x, oy + y, width, height], ALLOY_ARROW_TRACK);
        if fraction > 0.0 {
            // Top-down, as upstream's progress widget: the filled part is the
            // bottom `height * fraction` of the bar.
            let filled = height * fraction;
            event.draw.fill(
                [ox + x, oy + y + height - filled, width, filled],
                ALLOY_ARROW_FILL,
            );
        }
        // The energy bar: bottom-up, stored over capacity in per-mille.
        let energy = energy_bar_fraction(data(SAG_DATA_ENERGY));
        let [bx, by, bwidth, bheight] = SAG_ENERGY_BAR;
        event
            .draw
            .fill([ox + bx, oy + by, bwidth, bheight], ENERGY_BAR_TRACK);
        if energy > 0.0 {
            let filled = bheight * energy;
            event.draw.fill(
                [ox + bx, oy + by + bheight - filled, bwidth, filled],
                ENERGY_BAR_FILL,
            );
        }
        // The grinding ball's durability: upstream SagMillScreen's
        // GrindingBallWidget at (142, 39), 4 x 16, the bar filled top-down from
        // the wear saved in the machine (empty with no ball loaded).
        let [gx, gy, gw, gh] = SAG_BALL_WIDGET;
        event
            .draw
            .fill([ox + gx, oy + gy, gw, gh], ENERGY_BAR_TRACK);
        let offset = sag_ball_offset(data(SAG_DATA_BALL));
        if offset < gh {
            event.draw.fill(
                [ox + gx, oy + gy + offset, gw, gh - offset],
                ALLOY_ARROW_FILL,
            );
        }
        // The activity indicator: upstream's ActivityWidget at (153, 89),
        // 16 x 16, the highest-priority machine state's icon.
        let states = data(SAG_DATA_STATES) as u16;
        draw_activity_widget(event.draw, event.origin, SAG_ACTIVITY_WIDGET, states);
        // The redstone picker: upstream's RedstoneControlPickerWidget, a 16x16
        // button at (imageWidth - 6 - 16, 6 + 55). Its colour and initial say
        // the mode the data slot carries.
        let control = RedstoneControl::from_saved(data(SAG_DATA_REDSTONE));
        let [rx, ry, rw, rh] = SAG_REDSTONE_WIDGET;
        event
            .draw
            .fill([ox + rx, oy + ry, rw, rh], STIRLING_REDSTONE_EDGE);
        event.draw.fill(
            [ox + rx + 1.0, oy + ry + 1.0, rw - 2.0, rh - 2.0],
            redstone_picker_fill(control),
        );
        event.draw.text(
            redstone_picker_label(control),
            [ox + rx + 5.0, oy + ry + 4.0],
            STIRLING_REDSTONE_TEXT,
            false,
        );
        // The IO config button (upstream's IOConfigButton at (154, 43)) and,
        // when open, the overlay strip.
        let io = sag_io_config(event.data);
        let io_open = sag_io_open(event.data);
        draw_io_widgets(
            event,
            SAG_IO_BUTTON,
            SAG_IO_OVERLAY,
            &SAG_IO_CELLS,
            io,
            io_open,
        );
    }

    /// A press on the redstone picker: the mode it cycles to, as the menu
    /// button id the server applies (a left press advances, a right one
    /// retreats, as upstream's picker).
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != SAG_MILL {
            return None;
        }
        // The IO button toggles the overlay; an open overlay's cell cycles
        // that face's mode.
        if let Some(id) = io_press(
            SAG_IO_BUTTON,
            &SAG_IO_CELLS,
            event.at,
            sag_io_open(event.data),
            sag_io_config(event.data),
            event.right,
        ) {
            return Some(id);
        }
        if !sag_redstone_at(event.at) {
            return None;
        }
        let saved = event.data.get(SAG_DATA_REDSTONE).copied().unwrap_or(0);
        let control = RedstoneControl::from_saved(saved);
        Some(redstone_picker_next(control, event.right).saved())
    }

    /// The picker's tooltip: the mode's upstream name; the ball widget's: the
    /// ball and what is left of it; the activity indicator's: every state the
    /// machine reports.
    fn screen_tooltip(&self, _host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if event.block != SAG_MILL {
            return;
        }
        // The IO controls sit above the machine widgets.
        if let Some(line) = io_tooltip(
            SAG_IO_BUTTON,
            &SAG_IO_CELLS,
            event.at,
            sag_io_open(event.data),
            sag_io_config(event.data),
        ) {
            event.lines.push(line);
            return;
        }
        let at = |slot: usize| event.data.get(slot).copied().unwrap_or(0);
        let ball = at(SAG_DATA_BALL);
        let kind = at(SAG_DATA_BALL_KIND);
        if sag_ball_at(event.at) {
            event.lines.extend(sag_ball_tooltip(ball, kind));
            return;
        }
        if sag_activity_at(event.at) {
            event
                .lines
                .extend(activity_tooltip(at(SAG_DATA_STATES) as u16));
            return;
        }
        if !sag_redstone_at(event.at) {
            return;
        }
        let control = RedstoneControl::from_saved(at(SAG_DATA_REDSTONE));
        event.lines.push(format!("Redstone: {}", control.name()));
    }

    /// The server half of a picker press: save the mode the button id names
    /// (upstream's `setRedstoneControl` writes the `RedstoneControl` tag).
    fn menu_button(&self, _host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        // The IO overlay's controls first: the button flips the open flag, a
        // cell writes that face's mode.
        if io_menu_button(event) {
            return;
        }
        // The redstone picker's ids are 0..=3; anything else is not its.
        if !(0..=3).contains(&event.context.id) {
            return;
        }
        let control = RedstoneControl::from_saved(event.context.id);
        let name = Tag::String(control.name().into());
        put(&mut event.entity.nbt, MACHINE_REDSTONE_KEY, name);
    }
}

/// The IO overlay's colours: a dark panel with a light frame, dark cells whose
/// top edge and mode name carry the mode's own colour, and white labels.
const IO_BUTTON_FILL: u32 = 0xFF40_4040;
const IO_PANEL_FILL: u32 = 0xFF10_1010;
const IO_PANEL_EDGE: u32 = 0xFF80_8080;
const IO_CELL_TRACK: u32 = 0xFF28_2828;
const IO_TEXT: u32 = 0xFFFF_FFFF;

/// Draw one machine's IO controls: the button, and when the overlay is open,
/// its panel and frame with one cell per face (the mode's colour on the top
/// edge, the face and mode initials under it).
fn draw_io_widgets(
    event: &mut ScreenDrawEvent<'_>,
    button: [f32; 4],
    overlay: [f32; 4],
    cells: &[[f32; 4]; FACE_COUNT],
    config: MachineIOConfig,
    open: bool,
) {
    let [ox, oy] = event.origin;
    let [ix, iy, iw, ih] = button;
    event
        .draw
        .fill([ox + ix, oy + iy, iw, ih], STIRLING_REDSTONE_EDGE);
    event.draw.fill(
        [ox + ix + 1.0, oy + iy + 1.0, iw - 2.0, ih - 2.0],
        IO_BUTTON_FILL,
    );
    event
        .draw
        .text("IO", [ox + ix + 5.0, oy + iy + 4.0], IO_TEXT, false);
    if !open {
        return;
    }
    let [px, py, pw, ph] = overlay;
    event.draw.fill([ox + px, oy + py, pw, ph], IO_PANEL_FILL);
    event.draw.fill([ox + px, oy + py, pw, 1.0], IO_PANEL_EDGE);
    event
        .draw
        .fill([ox + px, oy + py + ph - 1.0, pw, 1.0], IO_PANEL_EDGE);
    event.draw.fill([ox + px, oy + py, 1.0, ph], IO_PANEL_EDGE);
    event
        .draw
        .fill([ox + px + pw - 1.0, oy + py, 1.0, ph], IO_PANEL_EDGE);
    for (face, cell) in cells.iter().enumerate() {
        let [cx, cy, cw, ch] = *cell;
        let mode = config.mode(face);
        event.draw.fill([ox + cx, oy + cy, cw, ch], IO_CELL_TRACK);
        event
            .draw
            .fill([ox + cx, oy + cy, cw, 1.0], io_mode_fill(mode));
        event.draw.text(
            FACE_LABELS[face],
            [ox + cx + 3.0, oy + cy + 2.0],
            IO_TEXT,
            false,
        );
        event.draw.text(
            mode.label(),
            [ox + cx + 3.0, oy + cy + 11.0],
            io_mode_fill(mode),
            false,
        );
    }
}

/// What a press on one machine's IO controls asks the server for, if any: the
/// toggle button, or the cell's next mode (a left press advances, a right one
/// retreats - upstream's overlay cycles on a right click only).
fn io_press(
    button: [f32; 4],
    cells: &[[f32; 4]; FACE_COUNT],
    at: [f32; 2],
    open: bool,
    config: MachineIOConfig,
    right: bool,
) -> Option<i32> {
    if io_button_at(button, at) {
        return Some(IO_TOGGLE_BUTTON);
    }
    if open && let Some(face) = io_cell_at(cells, at) {
        let mode = config.mode(face);
        let next = if right { mode.previous() } else { mode.next() };
        return Some(io_mode_button(face, next));
    }
    None
}

/// The IO controls' tooltip at a panel point, if it is on one: the button's
/// name or the cell's face and mode.
fn io_tooltip(
    button: [f32; 4],
    cells: &[[f32; 4]; FACE_COUNT],
    at: [f32; 2],
    open: bool,
    config: MachineIOConfig,
) -> Option<String> {
    if io_button_at(button, at) {
        return Some("IO config".to_owned());
    }
    if open && let Some(face) = io_cell_at(cells, at) {
        let mode = config.mode(face);
        return Some(format!("IO {}: {}", FACE_NAMES[face], mode.name()));
    }
    None
}

/// Apply an IO menu button to a machine's saved compound; answers whether the
/// id was one of the IO controls (the toggle flips the saved open flag, a cell
/// writes that face's mode - upstream `setIOMode` -> `IOConfig.withMode`).
fn io_menu_button(event: &mut MenuButtonEvent<'_>) -> bool {
    match io_button_target(event.context.id) {
        Some(IOButton::Toggle) => {
            let open = io_overlay_open(&event.entity.nbt);
            put(
                &mut event.entity.nbt,
                MACHINE_IO_OPEN_KEY,
                Tag::Int(i32::from(!open)),
            );
            true
        }
        Some(IOButton::Mode(face, mode)) => {
            let config = read_machine_io(&event.entity.nbt).with_mode(face, mode);
            write_machine_io(&mut event.entity.nbt, &config);
            true
        }
        None => false,
    }
}

/// The IO mode one face of a machine is set to, read from its saved compound:
/// the face the capability asks for, or `NONE` for the unsided handler (which
/// reaches the whole container as upstream's `side == null` does).
fn machine_io_mode(host: &mut dyn ServerHost, at: &BlockSide) -> MachineIOMode {
    let Some(side) = at.side else {
        return MachineIOMode::None;
    };
    let Some(entity) = host.block_entity(at.level, at.pos) else {
        return MachineIOMode::None;
    };
    let Some(nbt) = entity.data(host) else {
        return MachineIOMode::None;
    };
    read_machine_io(&nbt).mode(face_of(side))
}

/// One machine's item handler for a face, upstream `MachineInventory.
/// getForSide`: the game's own container already answers the faces whose mode
/// allows both ways (`NONE`, `BOTH`); a face that allows one way only, or
/// none, gets this handler, which refuses the other direction (and honours
/// the machine's slot layout: inputs take inserts, outputs give extracts, the
/// capacitor is the player's).
pub(crate) fn machine_item_handler(
    host: &mut dyn ServerHost,
    at: BlockSide,
    kind: MachineKind,
) -> Option<Box<dyn ResourceHandler<ItemResource>>> {
    match machine_io_mode(host, &at) {
        MachineIOMode::None | MachineIOMode::Both => None,
        _ => Some(Box::new(MachineItems { at, kind })),
    }
}

/// One machine's energy handler for a face, upstream
/// `MachineEnergyStorage.getForSide`: the game's buffer already answers the
/// faces whose mode allows both ways; a face whose mode denies the direction
/// the buffer has (external puts for the consumers, external takes for the
/// generator) gets this handler, which refuses every move.
pub(crate) fn machine_energy_handler(
    host: &mut dyn ServerHost,
    at: BlockSide,
    kind: MachineKind,
) -> Option<Box<dyn EnergyHandler>> {
    let mode = machine_io_mode(host, &at);
    let restricted = match kind {
        // The smelter's, the mill's and the binder's buffers only take energy.
        MachineKind::AlloySmelter | MachineKind::SagMill | MachineKind::SoulBinder => {
            !mode.can_input()
        }
        // The generator's buffer only gives energy out.
        MachineKind::StirlingGenerator => !mode.can_output(),
    };
    if !restricted {
        return None;
    }
    Some(Box::new(MachineEnergy { at, kind }))
}

/// The item capability of one machine face: the machine's slots as that face
/// reaches them under its saved IO mode.
struct MachineItems {
    at: BlockSide,
    kind: MachineKind,
}

impl MachineItems {
    fn entity(&self, host: &dyn ServerHost) -> Option<BlockEntityRef> {
        host.block_entity(self.at.level, self.at.pos)
    }

    /// Whether the face's saved mode lets one direction through.
    fn allows(&self, host: &mut dyn ServerHost, insert: bool) -> bool {
        face_allows(machine_io_mode(host, &self.at), insert)
    }
}

impl ResourceHandler<ItemResource> for MachineItems {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        self.kind.slots()
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let entity = self.entity(host)?;
        let stack = entity.item_slot(host, index as u32).ok().flatten()?;
        Some(ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let Some(entity) = self.entity(host) else {
            return 0;
        };
        entity
            .item_slot(host, index as u32)
            .ok()
            .flatten()
            .map_or(0, |stack| stack.count())
    }

    fn capacity(&self, _host: &mut dyn ServerHost, index: usize, _resource: &ItemResource) -> u32 {
        if self.kind.slot_inserts(index) { 64 } else { 0 }
    }

    fn is_valid(&self, _host: &mut dyn ServerHost, index: usize, _resource: &ItemResource) -> bool {
        self.kind.slot_inserts(index)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.kind.slot_inserts(index) || !self.allows(host, true) {
            return 0;
        }
        let Some(entity) = self.entity(host) else {
            return 0;
        };
        let existing = entity.item_slot(host, index as u32).ok().flatten();
        let (stack, went) = match existing {
            Some(mut stack) => {
                if !resource.matches(&stack) {
                    return 0;
                }
                let went = amount.min(64u32.saturating_sub(stack.count()));
                if went == 0 || stack.grow(went).is_err() {
                    return 0;
                }
                (stack, went)
            }
            None => {
                let went = amount.min(64);
                let Some(stack) = resource.to_stack(went) else {
                    return 0;
                };
                (stack, went)
            }
        };
        match entity.set_item_slot(host, tx, index as u32, Some(stack)) {
            Ok(true) => went,
            _ => 0,
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.kind.slot_extracts(index) || !self.allows(host, false) {
            return 0;
        }
        let Some(entity) = self.entity(host) else {
            return 0;
        };
        let Some(stack) = entity.item_slot(host, index as u32).ok().flatten() else {
            return 0;
        };
        if !resource.matches(&stack) {
            return 0;
        }
        let went = amount.min(stack.count());
        if went == 0 {
            return 0;
        }
        let left = stack.count() - went;
        let remaining = if left == 0 {
            None
        } else {
            let mut stack = stack;
            if stack.set_count(left).is_err() {
                return 0;
            }
            Some(stack)
        };
        match entity.set_item_slot(host, tx, index as u32, remaining) {
            Ok(true) => went,
            _ => 0,
        }
    }
}

/// The energy capability of one machine face whose mode denies the buffer's
/// direction: it reads the buffer but refuses every move.
struct MachineEnergy {
    at: BlockSide,
    kind: MachineKind,
}

impl EnergyHandler for MachineEnergy {
    fn amount(&self, host: &mut dyn ServerHost) -> u32 {
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return 0;
        };
        let Some(nbt) = entity.data(host) else {
            return 0;
        };
        saved_amount(&nbt, self.kind.energy_key())
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        self.kind.energy_capacity()
    }

    fn insert(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

/// The grinding ball saved in a machine's compound: the loaded ball and the
/// FE it has worn. An absent, damaged or unknown id reads as no ball (a
/// stray wear key alone is ignored, as upstream's optional parse is).
fn read_ball(nbt: &Compound) -> Option<BallWear> {
    let id = match tag(nbt, SAG_BALL_KEY) {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => return None,
    };
    let ball = grinding_ball(&id)?;
    Some(BallWear {
        ball,
        damage: int(nbt, SAG_BALL_DAMAGE_KEY).unwrap_or(0).max(0) as u32,
    })
}

/// Save a machine's loaded ball, both keys together. An absent ball saves an
/// empty id, which [`read_ball`] reads back as none - upstream removes the
/// keys instead: the saved bytes differ, the behaviour does not.
fn write_ball(nbt: &mut Compound, loaded: Option<BallWear>) {
    match loaded {
        Some(wear) => {
            put(nbt, SAG_BALL_KEY, Tag::String(wear.ball.id.into()));
            put(nbt, SAG_BALL_DAMAGE_KEY, Tag::Int(wear.damage as i32));
        }
        None => {
            put(nbt, SAG_BALL_KEY, Tag::String("".into()));
            put(nbt, SAG_BALL_DAMAGE_KEY, Tag::Int(0));
        }
    }
}

/// The saved compound key of a machine's per-face IO configuration
/// (upstream's `enderio:io_config` attachment; the port keeps its plain-key
/// convention) and of the IO overlay's open flag. The configuration saves as
/// a compound of one mode name per face.
pub const MACHINE_IO_KEY: &str = "io_config";
pub const MACHINE_IO_OPEN_KEY: &str = "io_overlay";

/// The IO configuration saved on a machine: upstream `IOConfig`, a mode per
/// face. An absent, damaged or unknown leaf reads as the fresh `NONE`.
fn read_machine_io(nbt: &Compound) -> MachineIOConfig {
    let Some(Tag::Compound(modes)) = tag(nbt, MACHINE_IO_KEY) else {
        return MachineIOConfig::new();
    };
    MachineIOConfig::from_mode(|face| match tag(modes, FACE_NAMES[face]) {
        Some(Tag::String(text)) => {
            let name = text.to_string_lossy();
            MachineIOMode::named(&name).unwrap_or_default()
        }
        _ => MachineIOMode::None,
    })
}

/// Save a machine's IO configuration under [`MACHINE_IO_KEY`], every face
/// written so the readback is exact.
fn write_machine_io(nbt: &mut Compound, config: &MachineIOConfig) {
    let mut modes = Compound::new();
    for (face, name) in FACE_NAMES.iter().enumerate() {
        put(
            &mut modes,
            name,
            Tag::String(config.mode(face).name().into()),
        );
    }
    put(nbt, MACHINE_IO_KEY, Tag::Compound(modes));
}

/// Whether the IO overlay is open on a machine (absent = closed).
fn io_overlay_open(nbt: &Compound) -> bool {
    int(nbt, MACHINE_IO_OPEN_KEY).unwrap_or(0) == 1
}

/// One SAG mill tick: pick the first carried recipe whose input the input slot
/// holds, spend up to the machine's usage from the saved energy buffer on it,
/// and when the recipe's total FE is reached roll its outputs and place them -
/// only then consuming the input (upstream `SagMillBlockEntity.serverTick` ->
/// `craftingTaskHost.tick` -> `PoweredCraftingMachineTask`). The grinding ball
/// in the ball slot scales the cost, the outputs and their chances, and wears
/// by the FE spent until it is used up.
fn sag_mill_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(world) = in_place_level(host) else {
        return;
    };
    if event.entity.items.len() < SAG_SLOTS {
        return;
    }
    // The capacitor scales the FE one grinding tick draws
    // (`QuadraticScalable(ENERGY_USE, 20)`), as it does in the smelter.
    let capacitor = capacitor_at(host, &event.entity.items, SAG_CAPACITOR_SLOT);
    // The redstone control and the block's own signal: upstream's `canAct()`
    // is `!isRedstoneBlocked()`, and its `serverTick` runs the task host only
    // while it allows action. The picker on the screen saves the mode; a
    // fresh mill reads upstream's default `always_active`.
    let control = saved_redstone_control(&event.entity.nbt);
    let can_act = machine_can_act(control, world.has_neighbor_signal(host, event.pos));
    let usage = if can_act {
        capacitor_quadratic(SAG_MILL_USAGE, capacitor)
    } else {
        0
    };
    let input = event.entity.items[SAG_INPUT_SLOT]
        .as_ref()
        .map(|stack| MachineSlot {
            item: stack.item().id(host),
            count: stack.count(),
        });
    let outputs: [Option<MachineSlot>; SAG_OUTPUT_SLOTS] = std::array::from_fn(|index| {
        event.entity.items[SAG_OUTPUT_FIRST + index]
            .as_ref()
            .map(|stack| MachineSlot {
                item: stack.item().id(host),
                count: stack.count(),
            })
    });
    let stored_energy = saved_amount(&event.entity.nbt, SAG_ENERGY_KEY);
    let stored_progress = saved_amount(&event.entity.nbt, SAG_PROGRESS_KEY);
    let stored_recipe = match tag(&event.entity.nbt, SAG_RECIPE_KEY) {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => String::new(),
    };
    let stored_total = saved_amount(&event.entity.nbt, SAG_TOTAL_KEY);
    let stored_ball = read_ball(&event.entity.nbt);
    // The IO configuration and the overlay's open flag: the overlay draws
    // them, and the automation faces below obey them.
    let io = read_machine_io(&event.entity.nbt);
    let io_open = io_overlay_open(&event.entity.nbt);
    let matched = host
        .recipes_of_type(SAG_RECIPE_TYPE)
        .iter()
        .filter_map(|recipe| sag_recipe_from_json(host, recipe))
        .find(|recipe| sag_matches(input.as_ref(), recipe));
    let Some(recipe) = matched else {
        // Nothing to grind: an unfinished craft loses its progress, as a
        // changed inventory gives upstream's task host a new task. The
        // menu's bar empties too.
        let menu = SagMenuData {
            progress: 0,
            total: 0,
            energy: stored_energy,
            control,
            ball: stored_ball,
            states: machine_states(can_act, stored_energy > 0, false, false, false),
            io,
            io_open,
        };
        let data = sag_write_data(&mut event.entity.data, &menu);
        if stored_progress != 0 || stored_total != 0 || !stored_recipe.is_empty() {
            put(&mut event.entity.nbt, SAG_PROGRESS_KEY, Tag::Int(0));
            put(&mut event.entity.nbt, SAG_TOTAL_KEY, Tag::Int(0));
            put(
                &mut event.entity.nbt,
                SAG_RECIPE_KEY,
                Tag::String("".into()),
            );
            *event.reply = BlockEntityTickReply::Changed;
        } else if data {
            *event.reply = BlockEntityTickReply::Changed;
        }
        // No task: the front goes dark (upstream `ProgressMachineBlock.POWERED`).
        host.set_block_property(event.pos, "powered", "false");
        return;
    };
    // Progress belongs to the recipe it was made for, and so does its cost:
    // the loaded ball's power use is read when the craft starts (upstream's
    // task input carries the ball data it was created with), so a ball that
    // is used up at a craft's end cannot change that craft's remaining cost.
    let (progress, total) = if recipe.id == stored_recipe && stored_total > 0 {
        (stored_progress, stored_total)
    } else {
        (
            0,
            sag_energy_cost(recipe.energy, stored_ball.map(|wear| wear.ball)),
        )
    };
    let step = machine_tick(progress, stored_energy, total, usage);
    let mut changed = false;
    if step.energy != stored_energy {
        put(
            &mut event.entity.nbt,
            SAG_ENERGY_KEY,
            Tag::Int(step.energy as i32),
        );
        changed = true;
    }
    // The ball wears by the FE this tick spent (upstream `makeProgress`:
    // `grindingBallDamage += energyConsumed`), only for a recipe whose bonus
    // uses one; it is used up when the wear reaches its durability. The
    // craft's own roll keeps the ball it started the tick with, so the craft
    // that uses a ball up still gets its bonuses.
    let craft_ball = stored_ball.map(|wear| wear.ball);
    let mut loaded = stored_ball;
    let spent = step.progress - progress;
    if recipe.bonus.uses_ball()
        && spent > 0
        && let Some(mut wear) = loaded
    {
        loaded = if wear.wear(spent) { None } else { Some(wear) };
    }
    let mut next_progress = step.progress;
    let mut next_recipe = recipe.id.as_str();
    let mut next_total = total;
    let mut output_full = false;
    if step.made {
        // Upstream rolls the outputs once when the task starts and caches
        // them; this port rolls at completion (recorded deviation: a craft
        // retried because the outputs are full re-rolls). The level's own
        // random stream is drawn in vanilla's order.
        let rolled = match in_place_level(host) {
            Some(level) => level
                .with_random(host, |random| {
                    sag_craft(&recipe, craft_ball, &mut || random.next_float())
                })
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let mut snapshot = outputs;
        let mut placed: Vec<(usize, String, u32)> = Vec::new();
        let mut all_fit = true;
        for (item, count) in &rolled {
            match sag_output_slot(&snapshot, item, *count) {
                Some(index) => {
                    snapshot[index] = Some(match snapshot[index].take() {
                        Some(existing) => MachineSlot {
                            item: existing.item,
                            count: existing.count + count,
                        },
                        None => MachineSlot {
                            item: item.clone(),
                            count: *count,
                        },
                    });
                    placed.push((index, item.clone(), *count));
                }
                None => {
                    all_fit = false;
                    break;
                }
            }
        }
        if all_fit {
            // Write the rolled outputs, then consume one input (upstream's
            // order: placeOutputs succeeded, then consumeInputs).
            for (index, item, count) in placed {
                let slot = SAG_OUTPUT_FIRST + index;
                let made = machine_stack(host, &item, count);
                event.entity.items[slot] = match (event.entity.items[slot].take(), made) {
                    (Some(mut held), Some(made)) if held.item() == made.item() => {
                        let _ = held.grow(made.count());
                        Some(held)
                    }
                    (_, made) => made,
                };
            }
            if let Some(mut left) = input.clone() {
                left.count -= 1;
                event.entity.items[SAG_INPUT_SLOT] = if left.count == 0 {
                    None
                } else {
                    machine_stack(host, &left.item, left.count)
                };
            }
            // Then claim one ball from the ball slot when none is loaded,
            // resetting its wear (upstream `consumeInputs`; only a recipe
            // whose bonus uses a ball claims one).
            if recipe.bonus.uses_ball() {
                let ball_stack = event.entity.items[SAG_GRINDING_BALL_SLOT].as_ref();
                let slot_item = ball_stack.map(|stack| stack.item().id(host));
                let slot_count = ball_stack.map_or(0, |stack| stack.count());
                let (claimed, ball_left) = claim_ball(slot_item.as_deref(), slot_count, loaded);
                loaded = claimed;
                if ball_left != slot_count {
                    let remaining = event.entity.items[SAG_GRINDING_BALL_SLOT]
                        .take()
                        .and_then(|stack| stack.shrink(slot_count - ball_left));
                    event.entity.items[SAG_GRINDING_BALL_SLOT] = remaining;
                }
            }
            next_progress = 0;
            next_recipe = "";
            next_total = 0;
            changed = true;
        }
        // Otherwise the finished craft waits with its progress for a free
        // output slot (upstream keeps the task and retries placement) and
        // the activity indicator reads FULL_OUTPUT.
        output_full = !all_fit;
    }
    if next_progress != stored_progress {
        put(
            &mut event.entity.nbt,
            SAG_PROGRESS_KEY,
            Tag::Int(next_progress as i32),
        );
        changed = true;
    }
    if next_total != stored_total {
        put(
            &mut event.entity.nbt,
            SAG_TOTAL_KEY,
            Tag::Int(next_total as i32),
        );
        changed = true;
    }
    if next_recipe != stored_recipe {
        put(
            &mut event.entity.nbt,
            SAG_RECIPE_KEY,
            Tag::String(next_recipe.into()),
        );
        changed = true;
    }
    if loaded != stored_ball {
        write_ball(&mut event.entity.nbt, loaded);
        changed = true;
    }
    // The menu's bar: the FE this grind has spent and the recipe's total. The
    // entity is out for its tick, so the handle cannot be read; the tick
    // payload is the write, and `Changed` commits it to the open menu's sync.
    // The state set is upstream's getMachineStates read at the end of the
    // tick: the input still matches when its slot still holds the item (the
    // craft consumed at most one).
    let states = machine_states(
        can_act,
        step.energy > 0,
        sag_has_task(next_recipe, next_total),
        event.entity.items[SAG_INPUT_SLOT].is_some(),
        output_full,
    );
    let menu = SagMenuData {
        progress: step.progress,
        total,
        energy: step.energy,
        control,
        ball: loaded,
        states,
        io,
        io_open,
    };
    if sag_write_data(&mut event.entity.data, &menu) {
        changed = true;
    }
    // The block's `powered` state is upstream's shared `ProgressMachineBlock`
    // read of `isActive()`: the control allows action, the buffer holds FE and
    // the task host has a task. It clears on the tick the craft completes (the
    // task is gone), stays lit while a finished craft waits for output room
    // (the task waits), and the pin's setter ignores an unchanged value, so
    // neighbours are told only on a change.
    let powered = sag_powered(
        can_act,
        step.energy > 0,
        sag_has_task(next_recipe, next_total),
    );
    host.set_block_property(event.pos, "powered", if powered { "true" } else { "false" });
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// One SAG-milling recipe from its data file: the energy, the one input
/// ingredient expanded to its items, and each output with its count and
/// chance (a tag output resolves to this world's first member, absent when the
/// tag names nothing - upstream's `isPresent`).
fn sag_recipe_from_json(host: &mut dyn ServerHost, recipe: &Recipe) -> Option<SagRecipe> {
    let json = &recipe.json;
    let energy = u32::try_from(json.get("energy")?.as_u64()?).ok()?;
    let bonus = json
        .get("bonus")
        .and_then(|bonus| bonus.as_str())
        .map_or(SagBonus::default(), SagBonus::named);
    let mut input: Vec<String> = Vec::new();
    for text in ingredient_texts(json.get("input")?) {
        if let Ok(Some(ingredient)) = host.recipe_ingredient(&text) {
            input.extend(ingredient.items);
        }
    }
    input.sort();
    input.dedup();
    let mut outputs = Vec::new();
    for entry in json.get("outputs")?.as_array()? {
        let chance = entry.get("chance").and_then(|chance| chance.as_f64());
        let chance = chance.unwrap_or(1.0) as f32;
        let item = entry.get("item")?;
        let saved_count = item.get("count").and_then(|count| count.as_u64());
        let count = u32::try_from(saved_count.unwrap_or(1)).ok()?;
        let resolved = if let Some(id) = item.get("id").and_then(|id| id.as_str()) {
            Some(id.to_owned())
        } else if let Some(tag) = item.get("tag").and_then(|tag| tag.as_str()) {
            let text = format!("\"#{tag}\"");
            match host.recipe_ingredient(&text) {
                // The ingredient's members are an unordered set: sort before
                // taking one so the choice is the same on every run.
                Ok(Some(ingredient)) => {
                    let mut members: Vec<String> = ingredient.items.into_iter().collect();
                    members.sort();
                    members.first().cloned()
                }
                _ => None,
            }
        } else {
            None
        };
        outputs.push(SagOutput {
            item: resolved,
            count,
            chance,
        });
    }
    Some(SagRecipe {
        id: recipe.id.clone(),
        energy,
        input,
        outputs,
        bonus,
    })
}

// ---------------------------------------------------------------------------
// The Stirling generator: the third machine
// ---------------------------------------------------------------------------

/// The Stirling generator block (and its item).
pub(crate) const STIRLING_GENERATOR: &str = "enderio:stirling_generator";

/// The Stirling generator's container: the fuel slot and its capacitor (the
/// player's), the fuel reachable from every face (upstream's `inputSlot` with
/// its fuel predicate), under its own menu type.
pub(crate) fn stirling_generator_container() -> ModContainer {
    ModContainer {
        slots: crate::runtime::STIRLING_SLOTS,
        faces: std::array::from_fn(|_| vec![crate::runtime::STIRLING_FUEL_SLOT]),
        inputs: vec![crate::runtime::STIRLING_FUEL_SLOT],
        outputs: Vec::new(),
        menu: Some(STIRLING_MENU.to_owned()),
    }
}

/// The Stirling generator's energy buffer: upstream `EnergyConfig` gives it a
/// 64,000 uI capacity, and its `EnergyIOMode.Output` means it only gives
/// energy out, so no face takes any in.
pub(crate) fn stirling_generator_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: crate::runtime::STIRLING_GENERATOR_CAPACITY as i32,
        max_insert: 0,
        max_extract: crate::runtime::STIRLING_GENERATOR_CAPACITY as i32,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// The Stirling generator's placement facing (its own part: one part type may
/// fill only one table, so the facing hook is separate from the tick).
pub(crate) struct StirlingGeneratorFacing;

#[mod_api::horizon_part]
impl BlockPart for StirlingGeneratorFacing {
    /// Upstream `MachineBlock.getStateForPlacement`: the machine faces the
    /// placer's opposite horizontal direction.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = machine_facing(event.context.yaw);
        let answer = level.state_with_property(event.state, "facing", facing)?;
        Some(Some(answer))
    }
}

/// The Stirling generator's burning tick (the block entity part).
pub(crate) struct StirlingGeneratorPart;

// `BlockEntityPart` has `BlockPart` as its supertrait, so the ticking part
// needs the empty impl - as the smelter's and the mill's own parts have - but
// it is registered only in the block entity table.
#[mod_api::horizon_part]
impl BlockPart for StirlingGeneratorPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for StirlingGeneratorPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        stirling_generator_tick(host, event);
    }
}

/// A right click on the Stirling generator opens its menu (upstream
/// `MachineBlock.useWithoutItem`). Sneaking passes, so a block can still be
/// placed against the machine.
pub(crate) struct StirlingGeneratorClick;

#[mod_api::horizon_part]
impl BlockPart for StirlingGeneratorClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }
}

/// The Stirling generator's screen over its menu: the machine slots, the
/// bottom-up burn widget, the energy bar, the activity indicator, the redstone
/// picker and the IO overlay (upstream `StirlingGeneratorScreen`).
pub(crate) struct StirlingGeneratorScreen;

#[mod_api::horizon_part]
impl BlockPart for StirlingGeneratorScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for StirlingGeneratorScreen {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != STIRLING_GENERATOR {
            return None;
        }
        Some(Screen {
            width: STIRLING_SCREEN_WIDTH,
            height: STIRLING_SCREEN_HEIGHT,
            slots: stirling_screen_layout(),
            inventory_x: STIRLING_SCREEN_INVENTORY_X,
            inventory_y: STIRLING_SCREEN_INVENTORY_Y,
            ..Screen::default()
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != STIRLING_GENERATOR {
            return;
        }
        let data = |slot: usize| event.data.get(slot).copied().unwrap_or(0);
        let fraction =
            stirling_burn_fraction(data(STIRLING_DATA_BURN), data(STIRLING_DATA_DURATION));
        let [x, y, width, height] = STIRLING_BURN;
        let [ox, oy] = event.origin;
        event
            .draw
            .fill([ox + x, oy + y, width, height], ALLOY_ARROW_TRACK);
        if fraction > 0.0 {
            // Bottom-up, as upstream's ProgressWidget.BottomUp: the filled part
            // is the bottom `height * fraction` of the box.
            let filled = height * fraction;
            event.draw.fill(
                [ox + x, oy + y + height - filled, width, filled],
                ALLOY_ARROW_FILL,
            );
        }
        // The energy bar: bottom-up, stored over capacity in per-mille.
        let energy = energy_bar_fraction(data(STIRLING_DATA_ENERGY));
        let [bx, by, bwidth, bheight] = STIRLING_ENERGY_BAR;
        event
            .draw
            .fill([ox + bx, oy + by, bwidth, bheight], ENERGY_BAR_TRACK);
        if energy > 0.0 {
            let filled = bheight * energy;
            event.draw.fill(
                [ox + bx, oy + by + bheight - filled, bwidth, filled],
                ENERGY_BAR_FILL,
            );
        }
        // The activity indicator: upstream's ActivityWidget at (154, 64),
        // 16 x 16, the highest-priority machine state's icon.
        let states = data(crate::runtime::STIRLING_DATA_STATES) as u16;
        draw_activity_widget(
            event.draw,
            event.origin,
            crate::runtime::STIRLING_ACTIVITY_WIDGET,
            states,
        );
        // The redstone picker: upstream's RedstoneControlPickerWidget, a 16x16
        // button at the panel's top-right. Its colour and initial say the mode
        // the data slot carries.
        let control = RedstoneControl::from_saved(data(STIRLING_DATA_REDSTONE));
        let [wx, wy, ww, wh] = STIRLING_REDSTONE_WIDGET;
        event
            .draw
            .fill([ox + wx, oy + wy, ww, wh], STIRLING_REDSTONE_EDGE);
        event.draw.fill(
            [ox + wx + 1.0, oy + wy + 1.0, ww - 2.0, wh - 2.0],
            redstone_picker_fill(control),
        );
        event.draw.text(
            redstone_picker_label(control),
            [ox + wx + 5.0, oy + wy + 4.0],
            STIRLING_REDSTONE_TEXT,
            false,
        );
        // The IO config button (upstream's IOConfigButton at (154, 24)) and,
        // when open, the overlay strip.
        let io = stirling_io_config(event.data);
        let io_open = stirling_io_open(event.data);
        draw_io_widgets(
            event,
            STIRLING_IO_BUTTON,
            STIRLING_IO_OVERLAY,
            &STIRLING_IO_CELLS,
            io,
            io_open,
        );
    }

    /// A press on the redstone picker or the IO controls: the menu button id
    /// the server applies (a left press advances, a right one retreats, as
    /// upstream's pickers).
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != STIRLING_GENERATOR {
            return None;
        }
        if let Some(id) = io_press(
            STIRLING_IO_BUTTON,
            &STIRLING_IO_CELLS,
            event.at,
            stirling_io_open(event.data),
            stirling_io_config(event.data),
            event.right,
        ) {
            return Some(id);
        }
        if !stirling_redstone_at(event.at) {
            return None;
        }
        let saved = event.data.get(STIRLING_DATA_REDSTONE).copied().unwrap_or(0);
        let control = RedstoneControl::from_saved(saved);
        Some(redstone_picker_next(control, event.right).saved())
    }

    /// The picker's tooltip: the mode's upstream name; the IO controls':
    /// their own; the activity indicator's: every state the machine reports.
    fn screen_tooltip(&self, _host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if event.block != STIRLING_GENERATOR {
            return;
        }
        if let Some(line) = io_tooltip(
            STIRLING_IO_BUTTON,
            &STIRLING_IO_CELLS,
            event.at,
            stirling_io_open(event.data),
            stirling_io_config(event.data),
        ) {
            event.lines.push(line);
            return;
        }
        if crate::runtime::stirling_activity_at(event.at) {
            let states = event
                .data
                .get(crate::runtime::STIRLING_DATA_STATES)
                .copied()
                .unwrap_or(0);
            event.lines.extend(activity_tooltip(states as u16));
            return;
        }
        if !stirling_redstone_at(event.at) {
            return;
        }
        let saved = event.data.get(STIRLING_DATA_REDSTONE).copied().unwrap_or(0);
        let control = RedstoneControl::from_saved(saved);
        event.lines.push(format!("Redstone: {}", control.name()));
    }

    /// The server half of a press: save the mode the button id names
    /// (upstream's `setRedstoneControl` writes the `RedstoneControl` tag) or
    /// the IO controls' own write.
    fn menu_button(&self, _host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if io_menu_button(event) {
            return;
        }
        let control = RedstoneControl::from_saved(event.context.id);
        let name = Tag::String(control.name().into());
        put(&mut event.entity.nbt, MACHINE_REDSTONE_KEY, name);
    }
}

/// One Stirling generator tick (upstream `serverTick` then `super.serverTick`'s
/// `distributeResources`): burn one fuel tick into the buffer, ignite the next
/// fuel when idle and not full, then push the buffer into every adjacent
/// `ENERGY` handler, evenly. The capacitor in its slot scales the buffer, the
/// generation and the burn ticks (see `stirling_stats`).
fn stirling_generator_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    if event.entity.items.len() < crate::runtime::STIRLING_SLOTS {
        return;
    }
    // The capacitor (upstream's `CapacitorSupport.REQUIRED`): its level scales
    // the buffer's capacity, the FE per burning tick and the fuel efficiency.
    let capacitor = capacitor_at(host, &event.entity.items, STIRLING_CAPACITOR_SLOT);
    let stats = stirling_stats(capacitor);
    // The redstone control and the block's own signal: upstream's
    // `checkIsRedstoneBlocked` reads `isRedstoneBlocked = !redstoneControl
    // .isActive(isRedstonePowered())`, and `canAct()` is `!isRedstoneBlocked`.
    let control = saved_redstone_control(&event.entity.nbt);
    let has_signal = level.has_neighbor_signal(host, event.pos);
    let can_act = machine_can_act(control, has_signal);
    let stored_energy = saved_amount(&event.entity.nbt, crate::runtime::STIRLING_ENERGY_KEY);
    let stored_burn = saved_amount(&event.entity.nbt, crate::runtime::STIRLING_BURN_TIME_KEY);
    let stored_duration = saved_amount(
        &event.entity.nbt,
        crate::runtime::STIRLING_BURN_DURATION_KEY,
    );
    // The fuel's furnace burn time (`ItemStack.getBurnTime(SMELTING)`); a
    // non-fuel item in the slot answers none and never burns.
    let fuel_burn = event.entity.items[crate::runtime::STIRLING_FUEL_SLOT]
        .as_ref()
        .and_then(|stack| host.item_burn_time(stack.item()))
        .and_then(|ticks| u32::try_from(ticks).ok())
        .filter(|ticks| *ticks > 0);
    let step = stirling_tick_with(
        stored_burn,
        stored_duration,
        stored_energy,
        fuel_burn,
        stats,
        can_act,
    );
    let mut changed = false;
    if step.consumed {
        let stack = event.entity.items[crate::runtime::STIRLING_FUEL_SLOT].take();
        event.entity.items[crate::runtime::STIRLING_FUEL_SLOT] =
            stack.and_then(|stack| stack.shrink(1));
        changed = true;
    }
    // The whole buffer is pushed out every tick (upstream's output machines
    // distribute each tick); what the neighbours refuse stays in the buffer.
    let left = push_energy(host, level, event.pos, step.energy);
    if left != stored_energy {
        put(
            &mut event.entity.nbt,
            crate::runtime::STIRLING_ENERGY_KEY,
            Tag::Int(left as i32),
        );
        changed = true;
    }
    if step.burn_time != stored_burn {
        put(
            &mut event.entity.nbt,
            crate::runtime::STIRLING_BURN_TIME_KEY,
            Tag::Int(step.burn_time as i32),
        );
        changed = true;
    }
    if step.burn_duration != stored_duration {
        put(
            &mut event.entity.nbt,
            crate::runtime::STIRLING_BURN_DURATION_KEY,
            Tag::Int(step.burn_duration as i32),
        );
        changed = true;
    }
    // The block's `powered` state follows the burn *and* the redstone control
    // (upstream `ProgressMachineBlock.POWERED` from `isActive()`): it is set
    // while a fuel burns and the control allows action, and cleared when the
    // burn stops or the control blocks it. The pin's setter ignores an
    // unchanged value, so neighbours and clients are told only on a change -
    // upstream applies it every 5 ticks to avoid flicker, which this
    // change-only write gets for free.
    let powered = stirling_powered(step.burn_time, can_act);
    host.set_block_property(event.pos, "powered", if powered { "true" } else { "false" });
    // The menu's burn widget, energy bar and activity indicator: the ticks
    // left, the fuel's duration, the buffer left after the push - the two ints
    // upstream's FloatSyncSlot of `burnTime / burnDuration` stands for, and the
    // bar's per-mille because the pin's menu data is 16-bit - and the state set
    // upstream's getMachineStates maintains (read here from this tick's own
    // values, the SAG mill's recorded deviation).
    let io = read_machine_io(&event.entity.nbt);
    let io_open = io_overlay_open(&event.entity.nbt);
    let states = crate::runtime::stirling_states(
        step.burn_time,
        can_act,
        event.entity.items[crate::runtime::STIRLING_FUEL_SLOT].is_some(),
        left,
        stats.capacity,
        capacitor > 0,
    );
    if stirling_write_data(
        &mut event.entity.data,
        &StirlingMenuData {
            burn_time: step.burn_time,
            burn_duration: step.burn_duration,
            energy: left,
            capacity: stats.capacity,
            control,
            io,
            io_open,
            states,
        },
    ) {
        changed = true;
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// Push `energy` FE from the block at `pos` into every adjacent `ENERGY`
/// handler, evenly and in face order (upstream `distributeEnergyEvenly`): each
/// receiver is offered its share of what is left over the receivers still to
/// try, and only what it accepted counts. Returns what no receiver took.
fn push_energy(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, energy: u32) -> u32 {
    if energy == 0 {
        return 0;
    }
    let receivers: Vec<Capability<dyn EnergyHandler>> = (0..FACE_COUNT)
        .filter_map(|face| {
            let next = beside(pos, face);
            let side = side_towards_conduit(face);
            level.capability(host, &ENERGY, next, Some(side))
        })
        .collect();
    let mut remaining = energy;
    let mut left = receivers.len();
    for receiver in &receivers {
        if remaining == 0 {
            break;
        }
        let share = crate::runtime::energy_share(remaining, left);
        let moved = host
            .transaction(|host, tx| Ok::<u32, ()>(receiver.insert(host, tx, share)))
            .unwrap_or(0);
        remaining = remaining.saturating_sub(moved.min(share));
        left -= 1;
    }
    remaining
}

// ---------------------------------------------------------------------------
// The soul binder: the fourth machine
// ---------------------------------------------------------------------------

/// The soul binder block (and its item).
pub(crate) const SOUL_BINDER: &str = "enderio:soul_binder";

/// The stack component that carries a stored soul, upstream's
/// `EIODataComponents.SOUL`: the `Soul` codec's compound - the entity type
/// (`entity_type`) and the entity's own saved data (`entity_tag`) - plus the
/// captured maximum health (`max_health`) the vial's tooltip shows
/// (upstream's separate `ENTITY_MAX_HEALTH`). Registered before content loads
/// ([`declare_soul_component`]).
pub(crate) const SOUL_COMPONENT: &str = "enderio:soul";

/// The compound keys of [`SOUL_COMPONENT`], upstream `Soul`'s codec field
/// names.
pub(crate) const SOUL_ENTITY_TYPE_KEY: &str = "entity_type";
pub(crate) const SOUL_ENTITY_TAG_KEY: &str = "entity_tag";
pub(crate) const SOUL_MAX_HEALTH_KEY: &str = "max_health";

/// The tooltip line's colour: upstream's grey entity name.
const SOUL_TOOLTIP_COLOR: u32 = 0xFFAA_AAAA;

/// The `enderio:soul` component's typed handle: a compound is this component,
/// anything else reads as no soul (never guessed).
struct SoulTag;

impl Component for SoulTag {
    type Value = Compound;

    fn id(&self) -> &str {
        SOUL_COMPONENT
    }

    fn decode(&self, value: &Tag) -> Option<Compound> {
        match value {
            Tag::Compound(compound) => Some(compound.clone()),
            _ => None,
        }
    }

    fn encode(&self, value: Compound) -> Tag {
        Tag::Compound(value)
    }
}

/// Register the soul component before content (and so the item's stack codec
/// and the recipes' result components) load.
pub(crate) fn declare_soul_component(types: &mut Vec<String>) {
    types.push(SOUL_COMPONENT.to_owned());
}

/// The entity keys a stored soul drops, upstream `Soul.IGNORED_KEYS`: the
/// entity type is stored separately, and the rest describe the body that was
/// left behind (its position, motion, damage timers, passengers' state), not
/// the soul a release recreates.
const SOUL_IGNORED_KEYS: [&str; 18] = [
    "id",
    "Air",
    "Brain",
    "DeathTime",
    "FallDistance",
    "FallFlying",
    "HurtByTimestamp",
    "HurtTime",
    "Motion",
    "OnGround",
    "PortalCooldown",
    "Pos",
    "Rotation",
    "SleepingX",
    "SleepingY",
    "SleepingZ",
    "Leash",
    "UUID",
];

/// The soul a stack carries, as the rules read it (entity type and health).
fn stack_soul(stack: &ItemStack) -> Option<StoredSoul> {
    let compound = stack.get(&SoulTag)?;
    let entity_type = match compound.get(&SOUL_ENTITY_TYPE_KEY.into())? {
        Tag::String(text) => text.to_string_lossy(),
        _ => return None,
    };
    let max_health = match compound.get(&SOUL_MAX_HEALTH_KEY.into()) {
        // The pin's NBT Float carries its IEEE bits as a u32.
        Some(Tag::Float(value)) => f32::from_bits(*value),
        Some(Tag::Double(value)) => *value as f32,
        _ => 0.0,
    };
    Some(StoredSoul {
        entity_type,
        max_health,
    })
}

/// The stored entity compound a stack carries (its `entity_tag`), for a
/// release's summon.
fn stack_soul_tag(stack: &ItemStack) -> Option<Compound> {
    let compound = stack.get(&SoulTag)?;
    match compound.get(&SOUL_ENTITY_TAG_KEY.into()) {
        Some(Tag::Compound(tag)) => Some(tag.clone()),
        _ => None,
    }
}

/// Write a soul onto `stack` (upstream `Soul`'s codec fields): the entity
/// type, its saved compound and the maximum health the tooltip shows.
fn set_stack_soul(
    stack: &mut ItemStack,
    entity_type: &str,
    entity_tag: Compound,
    max_health: f32,
) -> bool {
    let mut compound = Compound::new();
    compound.insert(SOUL_ENTITY_TYPE_KEY.into(), Tag::String(entity_type.into()));
    compound.insert(SOUL_ENTITY_TAG_KEY.into(), Tag::Compound(entity_tag));
    if max_health > 0.0 {
        compound.insert(SOUL_MAX_HEALTH_KEY.into(), Tag::Float(max_health.to_bits()));
    }
    stack.set(&SoulTag, compound).is_ok()
}

/// The player's hand slot for a click's hand: the selected hotbar slot, or the
/// off hand's fixed number.
fn soul_hand_slot(host: &dyn Host, player: PlayerRef, hand: Hand) -> Option<u32> {
    match hand {
        Hand::Main => player
            .selected_slot(host)
            .and_then(|slot| u32::try_from(slot).ok()),
        Hand::Off => Some(OFF_HAND_SLOT),
    }
}

/// The soul vial's mob capture, upstream `SoulVialItem.interactLivingEntity`: a
/// right click on a living mob with an empty vial stores its soul in the vial
/// and removes the mob from the level.
pub(crate) struct SoulVialCatch;

#[mod_api::horizon_part]
impl ItemPart for SoulVialCatch {
    fn item_interact_mob(
        &self,
        host: HostSide,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // Players are not capturable (upstream refuses them with a message).
        if event.kind == "minecraft:player" {
            return None;
        }
        // A filled vial cannot capture (upstream returns empty).
        if stack_soul(event.stack).is_some() {
            return None;
        }
        let player = host.players().acting_player()?;
        let entity = host.entity(u32::try_from(event.entity).ok()?)?;
        let mut entity_tag = entity.nbt(&mut *host)?;
        for key in SOUL_IGNORED_KEYS {
            entity_tag.remove(&key.into());
        }
        let max_health = host
            .living(entity)
            .and_then(|living| living.max_health(&*host))
            .unwrap_or(0.0);
        let slot = soul_hand_slot(&*host, player, event.hand)?;
        let mut filled = (*event.stack).clone();
        if !set_stack_soul(&mut filled, event.kind, entity_tag, max_health) {
            return None;
        }
        // The mob leaves the level and the vial takes its place in the hand.
        entity.discard(&mut *host);
        player
            .set_inventory_slot(&mut *host, slot, Some(filled))
            .ok()?;
        Some(InteractionResult::SuccessServer)
    }
}

/// The soul vial's release, upstream `SoulVialItem.useOn`: a right click on a
/// block with a filled vial summons the stored entity beside the clicked face
/// and leaves an empty vial in the hand.
pub(crate) struct SoulVialRelease;

#[mod_api::horizon_part]
impl ItemPart for SoulVialRelease {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let soul = stack_soul(event.stack)?;
        if !soul.has_entity() {
            return None;
        }
        let entity_tag = stack_soul_tag(event.stack).unwrap_or_default();
        let player = host.player(event.player)?;
        let slot = soul_hand_slot(&*host, player, event.hand)?;
        // Upstream `getEntityTagWithId`: the id the soul stores separately is
        // written back into the entity's own compound before it is created.
        let mut full = entity_tag;
        full.insert("id".into(), Tag::String(soul.entity_type.as_str().into()));
        let [x, y, z] = event.pos;
        let [fx, fy, fz] = event.face;
        let at = [
            x as f64 + fx as f64 + 0.5,
            y as f64 + fy as f64,
            z as f64 + fz as f64 + 0.5,
        ];
        let dimension = host.dimension().to_owned();
        host.summon(&dimension, &soul.entity_type, at, full)?;
        // Upstream consumes the vial and hands back an empty one; the vial
        // stacks to one here, so the hand slot becomes that empty vial.
        let mut empty = (*event.stack).clone();
        empty.remove(&SoulTag);
        player
            .set_inventory_slot(&mut *host, slot, Some(empty))
            .ok()?;
        Some(InteractionResult::SuccessServer)
    }
}

/// The soul vial's tooltip: the stored entity's name (upstream
/// `addCommonTooltips`) and, when the capture saved it, its health
/// (`addDetailedTooltips`).
pub(crate) struct SoulVialTooltip;

#[mod_api::horizon_part]
impl ItemPart for SoulVialTooltip {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(soul) = stack_soul(event.stack) else {
            return;
        };
        if !soul.has_entity() {
            return;
        }
        event
            .lines
            .push((Text::literal(soul.entity_type.clone()), SOUL_TOOLTIP_COLOR));
        if soul.max_health > 0.0 {
            event.lines.push((
                Text::literal(format!("{:.0} health", soul.max_health)),
                SOUL_TOOLTIP_COLOR,
            ));
        }
    }
}

/// The soul binder's container: the soul slot, the ingredient, the two
/// outputs and the capacitor, every face reaching the four automation slots
/// (the capacitor is the player's, as upstream's `capacitor()` slot is), and
/// the menu its block opens on use (`data/enderio/horizon/menu/soul_binder.json`).
pub(crate) fn soul_binder_container() -> ModContainer {
    ModContainer {
        slots: BINDER_SLOTS,
        faces: std::array::from_fn(|_| vec![0, 1, 2, 3]),
        inputs: vec![BINDER_SOUL_SLOT, BINDER_INPUT_SLOT],
        outputs: (BINDER_OUTPUT_FIRST..BINDER_OUTPUT_FIRST + 2).collect(),
        menu: Some(BINDER_MENU.to_owned()),
    }
}

/// The soul binder's energy buffer: upstream `EnergyConfig` gives it a
/// 128,000 uI capacity. It only takes energy (`EnergyIOMode.Input`), so no
/// face gives any out.
pub(crate) fn soul_binder_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: SOUL_BINDER_CAPACITY as i32,
        max_insert: SOUL_BINDER_CAPACITY as i32,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The soul binder's placement facing (its own part: one part type may fill
/// only one table, so the facing hook is separate from the tick).
pub(crate) struct SoulBinderFacing;

#[mod_api::horizon_part]
impl BlockPart for SoulBinderFacing {
    /// Upstream `MachineBlock.getStateForPlacement`: the machine faces the
    /// placer's opposite horizontal direction.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = machine_facing(event.context.yaw);
        let answer = level.state_with_property(event.state, "facing", facing)?;
        Some(Some(answer))
    }
}

/// The soul binder's crafting tick (the block entity part).
pub(crate) struct SoulBinderPart;

#[mod_api::horizon_part]
impl BlockPart for SoulBinderPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SoulBinderPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        soul_binder_tick(host, event);
    }
}

/// A right click on the binder opens its menu (upstream
/// `MachineBlock.useWithoutItem`); sneaking passes, so a block can still be
/// placed against the machine.
pub(crate) struct SoulBinderClick;

#[mod_api::horizon_part]
impl BlockPart for SoulBinderClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_machine_menu(host, event.click)
    }
}

/// The soul binder's screen over its menu: the machine slots, the progress
/// arrow and the energy bar (upstream `SoulBinderScreen`, subset: no redstone
/// picker, IO overlay, XP widget or activity indicator).
pub(crate) struct SoulBinderScreen;

#[mod_api::horizon_part]
impl BlockPart for SoulBinderScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for SoulBinderScreen {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != SOUL_BINDER {
            return None;
        }
        Some(Screen {
            width: BINDER_SCREEN_WIDTH,
            height: BINDER_SCREEN_HEIGHT,
            slots: binder_screen_layout(),
            inventory_x: BINDER_SCREEN_INVENTORY_X,
            inventory_y: BINDER_SCREEN_INVENTORY_Y,
            ..Screen::default()
        })
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != SOUL_BINDER {
            return;
        }
        let data = |slot: usize| event.data.get(slot).copied().unwrap_or(0);
        let fraction =
            binder_progress_fraction(data(BINDER_DATA_PROGRESS), data(BINDER_DATA_TOTAL));
        let [x, y, width, height] = BINDER_ARROW;
        let [ox, oy] = event.origin;
        event
            .draw
            .fill([ox + x, oy + y, width, height], ALLOY_ARROW_TRACK);
        if fraction > 0.0 {
            event
                .draw
                .fill([ox + x, oy + y, width * fraction, height], ALLOY_ARROW_FILL);
        }
        // The energy bar: bottom-up, stored over capacity in per-mille.
        let energy = energy_bar_fraction(data(BINDER_DATA_ENERGY));
        let [bx, by, bwidth, bheight] = BINDER_ENERGY_BAR;
        event
            .draw
            .fill([ox + bx, oy + by, bwidth, bheight], ENERGY_BAR_TRACK);
        if energy > 0.0 {
            let filled = bheight * energy;
            event.draw.fill(
                [ox + bx, oy + by + bheight - filled, bwidth, filled],
                ENERGY_BAR_FILL,
            );
        }
    }
}

/// One soul binder tick: pick the first recipe (file order) whose soul and
/// ingredient the two input slots hold and whose outputs fit, spend up to the
/// machine's usage from the saved buffer on it, and finish it when the
/// recipe's total FE is reached - consuming the vial and the ingredient and
/// producing the bound item and an empty vial (upstream
/// `SoulBinderBlockEntity.serverTick` -> `craftingTaskHost.tick` ->
/// `PoweredCraftingMachineTask`).
fn soul_binder_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = in_place_level(host) else {
        return;
    };
    if event.entity.items.len() < BINDER_SLOTS {
        return;
    }
    let capacitor = capacitor_at(host, &event.entity.items, BINDER_CAPACITOR_SLOT);
    let control = saved_redstone_control(&event.entity.nbt);
    let has_signal = level.has_neighbor_signal(host, event.pos);
    let can_act = machine_can_act(control, has_signal);
    let bound_out = event.entity.items[BINDER_OUTPUT_FIRST]
        .as_ref()
        .map(|stack| MachineSlot {
            item: stack.item().id(host),
            count: stack.count(),
        });
    let vial_out = event.entity.items[BINDER_OUTPUT_FIRST + 1]
        .as_ref()
        .map(|stack| MachineSlot {
            item: stack.item().id(host),
            count: stack.count(),
        });
    let stored_energy = saved_amount(&event.entity.nbt, BINDER_ENERGY_KEY);
    let usage = if stored_energy > 0 && can_act {
        capacitor_quadratic(SOUL_BINDER_USAGE, capacitor)
    } else {
        0
    };
    let stored_progress = saved_amount(&event.entity.nbt, BINDER_PROGRESS_KEY);
    let stored_recipe = match tag(&event.entity.nbt, BINDER_RECIPE_KEY) {
        Some(Tag::String(text)) => text.to_string_lossy(),
        _ => String::new(),
    };
    let soul = event.entity.items[BINDER_SOUL_SLOT]
        .as_ref()
        .and_then(stack_soul);
    let input_id = event.entity.items[BINDER_INPUT_SLOT]
        .as_ref()
        .map(|stack| stack.item().id(host))
        .unwrap_or_default();
    let candidates: Vec<SoulBindingRecipe> = host
        .recipes_of_type(SOUL_BINDING_RECIPE_TYPE)
        .iter()
        .filter_map(|recipe| soul_binding_recipe_from_json(host, recipe))
        .collect();
    let mut matched: Option<&SoulBindingRecipe> = None;
    let mut input_matched = false;
    for recipe in &candidates {
        if !soul_binding_matches(recipe, soul.as_ref(), &input_id) {
            continue;
        }
        input_matched = true;
        if binder_output_fits(bound_out.as_ref(), vial_out.as_ref(), &recipe.craft()) {
            matched = Some(recipe);
            break;
        }
    }
    let Some(recipe) = matched else {
        // Nothing to craft: an unfinished craft loses its progress, as a
        // changed inventory gives upstream's task host a new task.
        let data = binder_write_data(
            &mut event.entity.data,
            &BinderMenuData {
                progress: 0,
                total: 0,
                energy: stored_energy,
                states: machine_states(
                    can_act,
                    stored_energy > 0,
                    false,
                    input_matched,
                    input_matched,
                ),
            },
        );
        if stored_progress != 0 || !stored_recipe.is_empty() {
            put(&mut event.entity.nbt, BINDER_PROGRESS_KEY, Tag::Int(0));
            put(
                &mut event.entity.nbt,
                BINDER_RECIPE_KEY,
                Tag::String("".into()),
            );
            *event.reply = BlockEntityTickReply::Changed;
        } else if data {
            *event.reply = BlockEntityTickReply::Changed;
        }
        return;
    };
    // Progress belongs to the recipe it was made for.
    let mut progress = 0;
    if recipe.id == stored_recipe {
        progress = stored_progress;
    }
    let step = machine_tick(progress, stored_energy, recipe.energy, usage);
    let mut changed = false;
    if step.energy != stored_energy {
        put(
            &mut event.entity.nbt,
            BINDER_ENERGY_KEY,
            Tag::Int(step.energy as i32),
        );
        changed = true;
    }
    let mut next_progress = step.progress;
    let mut next_recipe = recipe.id.as_str();
    if step.made {
        let craft = recipe.craft();
        let made = machine_stack(host, &craft.output, craft.output_count);
        let empty = machine_stack(host, SOUL_VIAL, 1);
        if let (Some(made), Some(empty)) = (made, empty) {
            event.entity.items[BINDER_SOUL_SLOT] = None;
            event.entity.items[BINDER_INPUT_SLOT] = event.entity.items[BINDER_INPUT_SLOT]
                .take()
                .and_then(|stack| stack.shrink(1));
            let held = event.entity.items[BINDER_OUTPUT_FIRST].take();
            event.entity.items[BINDER_OUTPUT_FIRST] = match held {
                Some(mut held) if held.item() == made.item() => {
                    let _ = held.grow(made.count());
                    Some(held)
                }
                _ => Some(made),
            };
            let held = event.entity.items[BINDER_OUTPUT_FIRST + 1].take();
            event.entity.items[BINDER_OUTPUT_FIRST + 1] = match held {
                Some(mut held) if held.item() == empty.item() => {
                    let _ = held.grow(empty.count());
                    Some(held)
                }
                _ => Some(empty),
            };
            next_progress = 0;
            next_recipe = "";
            changed = true;
        } else {
            next_progress = 0;
            next_recipe = "";
        }
    }
    if next_progress != stored_progress {
        put(
            &mut event.entity.nbt,
            BINDER_PROGRESS_KEY,
            Tag::Int(next_progress as i32),
        );
        changed = true;
    }
    if next_recipe != stored_recipe {
        put(
            &mut event.entity.nbt,
            BINDER_RECIPE_KEY,
            Tag::String(next_recipe.into()),
        );
        changed = true;
    }
    if binder_write_data(
        &mut event.entity.data,
        &BinderMenuData {
            progress: step.progress,
            total: recipe.energy,
            energy: step.energy,
            states: machine_states(can_act, step.energy > 0, true, true, false),
        },
    ) {
        changed = true;
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// One `enderio:soul_binding` recipe from the carried JSON: the FE cost, the
/// experience (recorded only), at most one soul selector, the ingredient and
/// the output (upstream `SoulBindingRecipe.Serializer`).
fn soul_binding_recipe_from_json(
    host: &mut dyn ServerHost,
    recipe: &Recipe,
) -> Option<SoulBindingRecipe> {
    let json = &recipe.json;
    let energy = u32::try_from(json.get("energy")?.as_u64()?).ok()?;
    let experience =
        u32::try_from(json.get("experience").and_then(|v| v.as_u64()).unwrap_or(0)).ok()?;
    let text = |key: &str| json.get(key).and_then(|v| v.as_str()).map(str::to_owned);
    let input_json = json.get("input")?;
    let mut input: Vec<String> = Vec::new();
    for entry in ingredient_texts(input_json) {
        if let Ok(Some(ingredient)) = host.recipe_ingredient(&entry) {
            input.extend(ingredient.items);
        }
    }
    input.sort();
    input.dedup();
    if input.is_empty() {
        return None;
    }
    let output = json.get("output")?;
    Some(SoulBindingRecipe {
        id: recipe.id.clone(),
        energy,
        experience,
        entity_type: text("entity_type"),
        mob_category: text("mob_category"),
        soul_data: text("soul_data"),
        input,
        output: output.get("id")?.as_str()?.to_owned(),
        output_count: u32::try_from(output.get("count").and_then(|c| c.as_u64()).unwrap_or(1))
            .ok()?,
        copy_input_components: json
            .get("copyInputComponents")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    })
}

/// Declare `/enderio config`, `/enderio info`, `/enderio tier`, `/enderio filter`,
/// `/enderio channel` and `/enderio priority`, all operator-only (level 2).
///
/// `config` writes a conduit's per-side extraction and insertion, `tier` writes which
/// jar-data tier the conduit extracts at, `filter` writes a side's allow/deny
/// item list, `channel` writes a side's dye channel, `priority` writes a
/// side's destination-ordering priority, and `info` reads the same
/// configuration, at coordinates the caller chooses: the review of 2026-11-18
/// found that a level-0 registration let any player redirect another player's
/// item transfers from any distance. Upstream's own controls are its conduit
/// screen and probe, which are not ported, so all commands are operator
/// diagnostics. Upstream's tiers arrive as the placed stack's
/// `enderio:conduit` component; this port places one basic item conduit, so
/// the tier is set the same operator way the toggles are.
pub(crate) fn declare_commands(commands: &mut Vec<Command>) {
    commands.push(Command::op(
        "enderio config <pos:block_pos> <side:word> <option:word> <value:word>",
        2,
    ));
    commands.push(Command::op(
        "enderio config <pos:block_pos> <kind:word> <side:word> <option:word> <value:word>",
        2,
    ));
    commands.push(Command::op("enderio info <pos:block_pos>", 2));
    commands.push(Command::op("enderio tier <pos:block_pos> <tier:word>", 2));
    commands.push(Command::op(
        "enderio filter <pos:block_pos> <side:word> <direction:word> <mode:word> <item:item>",
        2,
    ));
    commands.push(Command::op(
        "enderio filter <pos:block_pos> <side:word> <direction:word> clear",
        2,
    ));
    commands.push(Command::op(
        "enderio channel <pos:block_pos> <side:word> <direction:word> <color:word>",
        2,
    ));
    commands.push(Command::op(
        "enderio priority <pos:block_pos> <side:word> <value:integer>",
        2,
    ));
    commands.push(Command::op("enderio energy <pos:block_pos>", 2));
    commands.push(Command::op(
        "enderio energy <pos:block_pos> set <amount:integer>",
        2,
    ));
    commands.push(Command::op(
        "enderio energy <pos:block_pos> push <side:word> <amount:integer>",
        2,
    ));
    commands.push(Command::op("enderio fluid <pos:block_pos>", 2));
    commands.push(Command::op(
        "enderio fluid <pos:block_pos> set <amount:integer>",
        2,
    ));
    commands.push(Command::op("enderio fluid <pos:block_pos> clear", 2));
}

/// The level a command runs in, after `execute in`.
fn command_level(host: &dyn ServerHost, event: &RunModCommandEvent<'_>) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension() == event.command.dimension)
}

/// Run the `/enderio` commands a player types.
pub(crate) fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let invocation = event.command;
    let words: Vec<&str> = invocation.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"enderio") {
        return Flow::Continue;
    }
    let Some(action) = words.get(1).copied() else {
        return Flow::Continue;
    };
    if !matches!(
        action,
        "info" | "config" | "tier" | "filter" | "channel" | "priority" | "energy" | "fluid"
    ) {
        return Flow::Continue;
    }
    let usage = match action {
        "info" => USAGE_INFO,
        "tier" => USAGE_TIER,
        "filter" => USAGE_FILTER,
        "channel" => USAGE_CHANNEL,
        "priority" => USAGE_PRIORITY,
        "energy" => USAGE_ENERGY,
        "fluid" => USAGE_FLUID,
        _ => USAGE_CONFIG,
    };
    let Some(CommandArgumentValue::BlockPos(pos)) = invocation.argument("pos") else {
        feedback(host, usage);
        return Flow::Cancel;
    };
    let pos = *pos;
    let Some(level) = command_level(host, event) else {
        feedback(host, NO_CONDUIT);
        return Flow::Cancel;
    };
    if action == "info" {
        if !show_info(host, level, pos) {
            feedback(host, NO_CONDUIT);
        }
        return Flow::Cancel;
    }
    if action == "tier" {
        // Parsed before the conduit is looked up, so a typo cannot leave a
        // half-applied write (the same rule `config`'s redstone value follows).
        let Some(CommandArgumentValue::String(tier_text)) = invocation.argument("tier") else {
            feedback(host, USAGE_TIER);
            return Flow::Cancel;
        };
        let Some(tier) = ConduitTier::named(tier_text) else {
            feedback(
                host,
                &format!(
                    "Unknown conduit tier '{tier_text}': enderio:item, \
                     enderio:enhanced_item or enderio:ender_item."
                ),
            );
            return Flow::Cancel;
        };
        let Some((kind, entity)) = any_conduit_at(host, level, pos) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let Some(mut data) = entity.data(host) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let config = read_config_for(kind, &data).with_tier(tier);
        write_config(&mut data, &config);
        if entity.replace_data(host, data).is_err() {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        }
        feedback(host, &tier_set_line(tier));
        return Flow::Cancel;
    }
    if action == "channel" {
        // Side, direction and color are parsed before the conduit is looked
        // up, so an unknown word is refused pre-write — the same rule
        // `config`, `tier` and `filter` follow.
        let Some(CommandArgumentValue::String(side)) = invocation.argument("side") else {
            feedback(host, USAGE_CHANNEL);
            return Flow::Cancel;
        };
        let Some(CommandArgumentValue::String(direction)) = invocation.argument("direction") else {
            feedback(host, USAGE_CHANNEL);
            return Flow::Cancel;
        };
        let Some(CommandArgumentValue::String(color_text)) = invocation.argument("color") else {
            feedback(host, USAGE_CHANNEL);
            return Flow::Cancel;
        };
        let Some(face) = face_named(&side.to_lowercase()) else {
            feedback(
                host,
                &format!("Unknown side '{side}': down, up, north, south, west or east."),
            );
            return Flow::Cancel;
        };
        let direction = direction.to_lowercase();
        if !matches!(direction.as_str(), "extract" | "insert") {
            feedback(
                host,
                &format!("Unknown channel direction '{direction}': extract or insert."),
            );
            return Flow::Cancel;
        }
        let Some(channel) = DyeChannel::named(color_text) else {
            feedback(
                host,
                &format!(
                    "Unknown channel color '{color_text}': white, orange, magenta, \
                     light_blue, yellow, lime, pink, gray, light_gray, cyan, purple, \
                     blue, brown, green, red or black."
                ),
            );
            return Flow::Cancel;
        };
        let Some((kind, entity)) = any_conduit_at(host, level, pos) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let Some(mut data) = entity.data(host) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let config = read_config_for(kind, &data);
        let config = if direction == "extract" {
            config.with_extract_channel(face, channel)
        } else {
            config.with_insert_channel(face, channel)
        };
        write_config(&mut data, &config);
        if entity.replace_data(host, data).is_err() {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        }
        feedback(host, &channel_set_line(face, &direction, channel));
        return Flow::Cancel;
    }
    if action == "priority" {
        // Side and value are parsed before the conduit is looked up, so an
        // unknown side is refused pre-write — the same rule `config`, `tier`,
        // `filter` and `channel` follow. The runtime clamps the value to
        // upstream's -9999..=9999, and the confirmation prints the clamped
        // value actually saved.
        let Some(CommandArgumentValue::String(side)) = invocation.argument("side") else {
            feedback(host, USAGE_PRIORITY);
            return Flow::Cancel;
        };
        let Some(face) = face_named(&side.to_lowercase()) else {
            feedback(
                host,
                &format!("Unknown side '{side}': down, up, north, south, west or east."),
            );
            return Flow::Cancel;
        };
        let Some(CommandArgumentValue::Integer(value)) = invocation.argument("value") else {
            feedback(host, USAGE_PRIORITY);
            return Flow::Cancel;
        };
        let Some((kind, entity)) = any_conduit_at(host, level, pos) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let Some(mut data) = entity.data(host) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let config = read_config_for(kind, &data).with_priority(face, *value);
        let clamped = config.priority(face);
        write_config(&mut data, &config);
        if entity.replace_data(host, data).is_err() {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        }
        feedback(host, &priority_set_line(face, clamped));
        return Flow::Cancel;
    }
    if action == "energy" {
        // The verb and its words are parsed before the block is looked up, so
        // a typo cannot leave a half-applied write (the same rule the other
        // commands follow). `set` writes the capacitor bank's saved buffer
        // (the operator's setup); `push` calls the ENERGY capability on that
        // side the way a neighbour machine pushes FE (proving the conduit's
        // proxy); no verb reads the buffer back.
        let verb = words.get(2).copied().unwrap_or("");
        if verb == "set" {
            let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount") else {
                feedback(host, USAGE_ENERGY);
                return Flow::Cancel;
            };
            let Some(bank) = host.block_key(CAPACITOR_BANK) else {
                feedback(host, NO_ENERGY);
                return Flow::Cancel;
            };
            if level.block(host, pos) != Some(bank) {
                feedback(host, NO_ENERGY);
                return Flow::Cancel;
            }
            let Some(entity) = host.block_entity(level, pos) else {
                feedback(host, NO_ENERGY);
                return Flow::Cancel;
            };
            let Some(mut data) = entity.data(host) else {
                feedback(host, NO_ENERGY);
                return Flow::Cancel;
            };
            let amount = (*amount).max(0);
            data.insert("energy".into(), Tag::Int(amount));
            if entity.replace_data(host, data).is_err() {
                feedback(host, NO_ENERGY);
                return Flow::Cancel;
            }
            feedback(
                host,
                &format!(
                    "Capacitor bank at {},{},{}: {} FE",
                    pos[0], pos[1], pos[2], amount
                ),
            );
            return Flow::Cancel;
        }
        if verb == "push" {
            let Some(CommandArgumentValue::String(side)) = invocation.argument("side") else {
                feedback(host, USAGE_ENERGY);
                return Flow::Cancel;
            };
            let Some(face) = face_named(&side.to_lowercase()) else {
                feedback(
                    host,
                    &format!("Unknown side '{side}': down, up, north, south, west or east."),
                );
                return Flow::Cancel;
            };
            let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount") else {
                feedback(host, USAGE_ENERGY);
                return Flow::Cancel;
            };
            let Some(handler) = level.capability(host, &ENERGY, pos, Some(Direction::ALL[face]))
            else {
                feedback(host, NO_ENERGY);
                return Flow::Cancel;
            };
            let want = u32::try_from(*amount).unwrap_or(0);
            let moved = host
                .transaction(|host, tx| Ok::<u32, ()>(handler.insert(host, tx, want)))
                .unwrap_or(0);
            feedback(
                host,
                &format!(
                    "Energy at {},{},{} pushed from the {} side: {moved} FE accepted",
                    pos[0], pos[1], pos[2], FACE_NAMES[face]
                ),
            );
            return Flow::Cancel;
        }
        let Some(handler) = level.capability(host, &ENERGY, pos, None) else {
            feedback(host, NO_ENERGY);
            return Flow::Cancel;
        };
        let held = handler.amount(host);
        let capacity = handler.capacity(host);
        feedback(
            host,
            &format!(
                "Energy at {},{},{}: {held}/{capacity} FE",
                pos[0], pos[1], pos[2]
            ),
        );
        return Flow::Cancel;
    }
    if action == "fluid" {
        // The verb is read before the tank is looked up (a typo writes
        // nothing). `set` fills tank 0 with water through the real FLUIDS
        // path (the operator's rig), `clear` drains it, and no verb reports
        // tank 0's contents and the declared tank count.
        let verb = words.get(2).copied().unwrap_or("");
        let Some(handler) = level.capability(host, &FLUIDS, pos, None) else {
            feedback(host, NO_FLUID);
            return Flow::Cancel;
        };
        if verb == "set" {
            let Some(CommandArgumentValue::Integer(amount)) = invocation.argument("amount") else {
                feedback(host, USAGE_FLUID);
                return Flow::Cancel;
            };
            let want = u32::try_from(*amount).unwrap_or(0).min(FLUID_TANK_CAPACITY);
            let Some(water) = host.fluid_key("minecraft:water") else {
                feedback(host, NO_FLUID);
                return Flow::Cancel;
            };
            let resource = FluidResource::of(&FluidStack::new(water, want));
            let moved = host
                .transaction(|host, tx| {
                    Ok::<u32, ()>(handler.insert_any(host, tx, &resource, want))
                })
                .unwrap_or(0);
            feedback(
                host,
                &format!(
                    "Fluid at {},{},{}: set {moved} mB of water",
                    pos[0], pos[1], pos[2]
                ),
            );
            return Flow::Cancel;
        }
        if verb == "clear" {
            let cleared = match handler.resource(host, 0) {
                Some(resource) => {
                    let amount = handler.amount(host, 0);
                    host.transaction(|host, tx| {
                        Ok::<u32, ()>(handler.extract_any(host, tx, &resource, amount))
                    })
                    .unwrap_or(0)
                }
                None => 0,
            };
            feedback(
                host,
                &format!(
                    "Fluid at {},{},{}: cleared {cleared} mB",
                    pos[0], pos[1], pos[2]
                ),
            );
            return Flow::Cancel;
        }
        let tanks = handler.size(host);
        let (held, capacity) = match handler.resource(host, 0) {
            Some(resource) => (
                handler.amount(host, 0),
                handler.capacity(host, 0, &resource),
            ),
            // An empty tank takes any fluid at its declared capacity.
            None => (0, FLUID_TANK_CAPACITY),
        };
        feedback(
            host,
            &format!(
                "Fluid at {},{},{}: {held}/{capacity} mB in {tanks} tank(s)",
                pos[0], pos[1], pos[2]
            ),
        );
        return Flow::Cancel;
    }
    if action == "filter" {
        // Every word is parsed (and the item resolved) before the conduit is
        // looked up, so a typo cannot leave a half-applied write — the same
        // rule `config` and `tier` follow. An item id the registry does not
        // hold never reaches here: the typed `item` argument refuses it.
        let Some(CommandArgumentValue::String(side)) = invocation.argument("side") else {
            feedback(host, USAGE_FILTER);
            return Flow::Cancel;
        };
        let Some(CommandArgumentValue::String(direction)) = invocation.argument("direction") else {
            feedback(host, USAGE_FILTER);
            return Flow::Cancel;
        };
        let Some(face) = face_named(&side.to_lowercase()) else {
            feedback(
                host,
                &format!("Unknown side '{side}': down, up, north, south, west or east."),
            );
            return Flow::Cancel;
        };
        let direction = direction.to_lowercase();
        if !matches!(direction.as_str(), "extract" | "insert") {
            feedback(
                host,
                &format!("Unknown filter direction '{direction}': extract or insert."),
            );
            return Flow::Cancel;
        }
        // `clear` is its own usage (no item, no mode argument): the word
        // arrives as the third literal. Allow/deny arrive as the mode word
        // of the item usage.
        let clear_literal = words
            .get(2)
            .is_some_and(|word| word.eq_ignore_ascii_case("clear"));
        let mode_text = match invocation.argument("mode") {
            Some(CommandArgumentValue::String(mode)) => mode.clone(),
            _ if clear_literal => "clear".to_string(),
            _ => {
                feedback(host, USAGE_FILTER_CLEAR);
                return Flow::Cancel;
            }
        };
        let clear = mode_text.eq_ignore_ascii_case("clear");
        let mode = if clear {
            None
        } else if let Some(mode) = FilterMode::named(&mode_text) {
            Some(mode)
        } else {
            feedback(
                host,
                &format!("Unknown filter mode '{mode_text}': allow, deny or clear."),
            );
            return Flow::Cancel;
        };
        let item_id = if clear {
            None
        } else {
            match invocation.argument("item") {
                Some(CommandArgumentValue::Item(stack)) => Some(stack.item().id(host)),
                _ => {
                    feedback(host, USAGE_FILTER);
                    return Flow::Cancel;
                }
            }
        };
        let Some((kind, entity)) = any_conduit_at(host, level, pos) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let Some(mut data) = entity.data(host) else {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        };
        let config = read_config_for(kind, &data);
        let current = if direction == "extract" {
            config.extract_filter(face).clone()
        } else {
            config.insert_filter(face).clone()
        };
        let (next, confirmation) = match (mode, &item_id) {
            (None, _) => (ItemFilterList::EMPTY, filter_cleared_line(face, &direction)),
            (Some(mode), Some(item_id)) => {
                if current.is_active() && current.mode() != mode {
                    feedback(
                        host,
                        &format!(
                            "That side's {direction} filter is a {} list of {} item(s): \
                             clear it before switching mode.",
                            current.mode().name(),
                            current.items().len()
                        ),
                    );
                    return Flow::Cancel;
                }
                let base = if current.mode() == mode {
                    current.clone()
                } else {
                    ItemFilterList::new(mode, Vec::new())
                };
                match base.with_item(item_id) {
                    Some(list) => (list, filter_set_line(face, &direction, mode, item_id)),
                    None => {
                        feedback(
                            host,
                            &format!(
                                "That filter list is full ({} items).",
                                crate::runtime::MAX_FILTER_ITEMS
                            ),
                        );
                        return Flow::Cancel;
                    }
                }
            }
            _ => {
                feedback(host, USAGE_FILTER);
                return Flow::Cancel;
            }
        };
        let config = if direction == "extract" {
            config.with_extract_filter(face, next)
        } else {
            config.with_insert_filter(face, next)
        };
        write_config(&mut data, &config);
        if entity.replace_data(host, data).is_err() {
            feedback(host, NO_CONDUIT);
            return Flow::Cancel;
        }
        feedback(host, &confirmation);
        return Flow::Cancel;
    }
    let Some(CommandArgumentValue::String(side)) = invocation.argument("side") else {
        feedback(host, USAGE_CONFIG);
        return Flow::Cancel;
    };
    // The optional kind usage (`config <pos> <kind> <side> <option> <value>`)
    // names which conduit in a bundle to write; without it the host conduit.
    let kind_arg = match invocation.argument("kind") {
        Some(CommandArgumentValue::String(text)) => Some(text.clone()),
        _ => None,
    };
    let Some(CommandArgumentValue::String(option)) = invocation.argument("option") else {
        feedback(host, USAGE_CONFIG);
        return Flow::Cancel;
    };
    let Some(CommandArgumentValue::String(value)) = invocation.argument("value") else {
        feedback(host, USAGE_CONFIG);
        return Flow::Cancel;
    };
    let Some(face) = face_named(&side.to_lowercase()) else {
        feedback(
            host,
            &format!("Unknown side '{side}': down, up, north, south, west or east."),
        );
        return Flow::Cancel;
    };
    let option = option.to_lowercase();
    let setting = match option.as_str() {
        "insert" | "extract" | "round" | "round_robin" | "selffeed" | "self_feed" => {
            let Some(on) = on_off(value) else {
                feedback(host, &format!("'{value}' is not on or off."));
                return Flow::Cancel;
            };
            match option.as_str() {
                "insert" => Setting::Insert(on),
                "extract" => Setting::Extract(on),
                "selffeed" | "self_feed" => Setting::SelfFeed(on),
                _ => Setting::Round(on),
            }
        }
        "redstone" => {
            let Some(control) = RedstoneControl::named(value) else {
                feedback(
                    host,
                    &format!(
                        "Unknown redstone control '{value}': always_active, active_with_signal, \
                         active_without_signal or never_active."
                    ),
                );
                return Flow::Cancel;
            };
            Setting::Redstone(control)
        }
        other => {
            feedback(
                host,
                &format!("Unknown option '{other}': insert, extract, round, redstone or selffeed."),
            );
            return Flow::Cancel;
        }
    };
    let Some((_, entries)) = bundle_at(host, level, pos) else {
        feedback(host, NO_CONDUIT);
        return Flow::Cancel;
    };
    let kind = match &kind_arg {
        Some(text) => match ConduitKind::named(text) {
            Some(kind) => kind,
            None => {
                feedback(
                    host,
                    &format!("Unknown conduit kind '{text}': item, redstone, energy or fluid."),
                );
                return Flow::Cancel;
            }
        },
        None => entries[0].kind,
    };
    if !bundle_holds(&entries, kind) {
        feedback(host, &format!("No {} conduit in that bundle.", kind.name()));
        return Flow::Cancel;
    }
    // The saved compound is the config, so the write goes back through the entity's own load
    // path: the chunk is marked changed and clients get the block update.
    if !update_bundle_config(host, level, pos, kind, |config| setting.apply(config, face)) {
        feedback(host, NO_CONDUIT);
        return Flow::Cancel;
    }
    feedback(host, &set_line(face, &option, setting.value_text()));
    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{DOWN, EAST, NORTH, SOUTH, UP, WEST};

    #[test]
    fn the_tier_component_is_the_string_the_recipes_stamp() {
        assert_eq!(TierTag.id(), "enderio:conduit");
        let stamped = Tag::String("enderio:enhanced_item".into());
        assert_eq!(TierTag.decode(&stamped), Some(stamped));
        assert_eq!(
            TierTag.decode(&Tag::Int(3)),
            None,
            "a non-string value is not a tier component"
        );
        let mut types = Vec::new();
        declare_tier_component(&mut types);
        assert_eq!(
            types,
            ["enderio:conduit"],
            "registered before content loads"
        );
    }

    /// The review finding (2026-11-18): `config` writes a conduit's per-side extraction and
    /// insertion at coordinates the caller chooses, and `info` reads the same configuration of
    /// another player's conduit, so a level-0 registration let any player do either. Both are
    /// operator-only; this test fails on a `Command::new` registration (level 0).
    #[test]
    fn the_conduit_commands_are_operator_only() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        assert_eq!(
            commands.len(),
            14,
            "config x2, info, tier, filter x2, channel, priority, energy x3 and fluid x3"
        );
        for command in &commands {
            assert!(
                command.usage.starts_with("enderio "),
                "{} is this mod's",
                command.usage
            );
            assert_eq!(
                command.level, 2,
                "{} acts on a conduit at chosen coordinates",
                command.usage
            );
        }
    }

    #[test]
    fn a_fresh_compound_reads_upstreams_default_configuration() {
        let config = read_config(&Compound::new());
        for face in 0..FACE_COUNT {
            assert!(config.extract(face), "face {face} extracts by default");
            assert!(!config.insert(face), "face {face} inserts only when set");
        }
        assert!(!config.round_robin());
        // No tier key (a pre-tier world): the basic item conduit at its
        // jar-data rate, not the codec fallback.
        assert_eq!(config.tier(), TIER_ITEM);
        assert_eq!(config.tier().transfer_rate, 32);
    }

    #[test]
    fn a_compound_with_an_unknown_tier_reads_the_codec_fallback() {
        // Present-but-unknown tier data is the one case the fallback exists
        // for: 4 items per 20 ticks (`ItemConduit.CODEC`'s pre-8.x defaults).
        let mut nbt = Compound::new();
        put(&mut nbt, "tier", Tag::String("enderio:made_up".into()));
        let config = read_config(&nbt);
        assert_eq!(config.tier().transfer_rate, 4);
        assert_eq!(config.tier().ticks_per_cycle, 20);
        // A non-string tier value is absent data: the basic item conduit.
        let mut nbt = Compound::new();
        put(&mut nbt, "tier", Tag::Int(3));
        assert_eq!(read_config(&nbt).tier(), TIER_ITEM);
    }

    #[test]
    fn the_config_round_trips_through_the_saved_compound() {
        let config = ConduitConfig::new()
            .with_insert(NORTH, true)
            .with_insert(EAST, true)
            .with_extract(DOWN, false)
            .with_round_robin(true)
            .with_extract_control(UP, RedstoneControl::ActiveWithSignal)
            .with_extract_control(WEST, RedstoneControl::AlwaysActive)
            .with_tier(crate::runtime::TIER_ENDER_ITEM)
            .with_self_feed(WEST, true);
        let mut nbt = Compound::new();
        write_config(&mut nbt, &config);
        assert_eq!(read_config(&nbt), config);
        // The self-feed mask saves as one int, west's bit (face 4).
        assert_eq!(int(&nbt, "selfFeed"), Some(0b01_0000));
        // The keys are the ones 0.1.0 wrote, so an existing world's conduit keeps its settings.
        assert_eq!(int(&nbt, "insert"), Some(0b10_0100));
        assert_eq!(int(&nbt, "extract"), Some(0b11_1110));
        assert_eq!(int(&nbt, "roundRobin"), Some(1));
        // The new key is one id per side, in face order (down, up, north, south, west, east).
        assert_eq!(
            tag(&nbt, "extractControl"),
            Some(&Tag::IntArray(vec![3, 1, 3, 3, 0, 3]))
        );
        // The tier travels as its upstream id string.
        assert_eq!(
            tag(&nbt, "tier"),
            Some(&Tag::String("enderio:ender_item".into()))
        );
    }

    #[test]
    fn the_filter_lists_round_trip_through_the_saved_compound() {
        let config = ConduitConfig::new()
            .with_extract_filter(
                WEST,
                ItemFilterList::new(FilterMode::Allow, vec!["minecraft:stone".to_string()]),
            )
            .with_insert_filter(
                EAST,
                ItemFilterList::new(
                    FilterMode::Deny,
                    vec!["minecraft:dirt".to_string(), "minecraft:gravel".to_string()],
                ),
            );
        let mut nbt = Compound::new();
        write_config(&mut nbt, &config);
        assert_eq!(read_config(&nbt), config);
        // Face order west=4, east=5; the saved text is mode:ids.
        assert_eq!(
            tag(&nbt, "extractFilter4"),
            Some(&Tag::String("allow:minecraft:stone".into()))
        );
        assert_eq!(
            tag(&nbt, "insertFilter5"),
            Some(&Tag::String("deny:minecraft:dirt,minecraft:gravel".into()))
        );
        // A damaged string is the absent filter, never a crash or a trap.
        let mut damaged = Compound::new();
        put(&mut damaged, "extractFilter4", Tag::String("bogus".into()));
        assert_eq!(read_config(&damaged), ConduitConfig::new());
        // The info line names active lists, or says none.
        assert_eq!(filters_line(&ConduitConfig::new()), "Conduit: filters none");
        assert_eq!(
            filters_line(&config),
            "Conduit: filters west=extract=allow:minecraft:stone \
             east=insert=deny:minecraft:dirt+minecraft:gravel"
        );
        assert_eq!(
            filter_set_line(WEST, "extract", FilterMode::Allow, "minecraft:stone"),
            "Conduit: west extract filter allow minecraft:stone"
        );
        assert_eq!(
            filter_cleared_line(WEST, "extract"),
            "Conduit: west extract filter cleared"
        );
        assert_eq!(
            USAGE_FILTER,
            "Usage: /enderio filter <x> <y> <z> <side> <extract|insert> <allow|deny> <item>"
        );
        assert_eq!(
            USAGE_FILTER_CLEAR,
            "Usage: /enderio filter <x> <y> <z> <side> <extract|insert> clear"
        );
    }

    #[test]
    fn a_compound_without_a_usable_redstone_array_reads_never_active() {
        // A 0.2.1 world has no key at all; a hand-edited or damaged one may have the wrong
        // shape or an id outside 0..=3. Every such side behaves as a fresh conduit.
        let fresh = ConduitConfig::new();
        assert_eq!(read_config(&Compound::new()), fresh);

        let mut short = Compound::new();
        put(&mut short, "extractControl", Tag::IntArray(vec![0, 0]));
        assert_eq!(read_config(&short), fresh);

        let mut damaged = Compound::new();
        put(
            &mut damaged,
            "extractControl",
            Tag::IntArray(vec![0, 9, -1, 3, 3, 3]),
        );
        let config = read_config(&damaged);
        assert_eq!(config.extract_control(DOWN), RedstoneControl::AlwaysActive);
        assert_eq!(config.extract_control(UP), RedstoneControl::NeverActive);
        assert_eq!(config.extract_control(NORTH), RedstoneControl::NeverActive);
    }

    #[test]
    fn the_info_readout_names_the_sides_whose_redstone_control_is_not_the_default() {
        assert_eq!(
            redstone_line(&ConduitConfig::new()),
            "Conduit: redstone never_active on every side"
        );
        let config = ConduitConfig::new()
            .with_extract_control(WEST, RedstoneControl::AlwaysActive)
            .with_extract_control(EAST, RedstoneControl::ActiveWithSignal);
        assert_eq!(
            redstone_line(&config),
            "Conduit: redstone west=always_active,east=active_with_signal"
        );
    }

    #[test]
    fn a_damaged_saved_config_falls_back_to_the_defaults() {
        let mut nbt = Compound::new();
        put(&mut nbt, "insert", Tag::Int(-1));
        put(&mut nbt, "extract", Tag::Int(0x7fff));
        assert_eq!(
            read_config(&nbt),
            ConduitConfig::new().with_round_robin(false)
        );
    }

    #[test]
    fn the_info_readouts_are_the_zero_one_zero_text() {
        assert_eq!(links_line("west,east"), "Conduit: links west,east");
        assert_eq!(links_line("none"), "Conduit: links none");
        assert_eq!(
            config_line("down,up,east", "none", false),
            "Conduit: config extract down,up,east; insert none; round robin off"
        );
        assert_eq!(
            config_line("none", "north", true),
            "Conduit: config extract none; insert north; round robin on"
        );
        assert_eq!(USAGE_TIER, "Usage: /enderio tier <x> <y> <z> <tier>");
        // The tier readout names the id and its jar-data budget.
        assert_eq!(
            tier_line(&ConduitConfig::new()),
            "Conduit: tier enderio:item 32 per 20 ticks"
        );
        assert_eq!(
            tier_line(&ConduitConfig::new().with_tier(crate::runtime::TIER_ENDER_ITEM)),
            "Conduit: tier enderio:ender_item 64 per 10 ticks"
        );
        assert_eq!(
            tier_set_line(crate::runtime::TIER_ENHANCED_ITEM),
            "Conduit: tier now enderio:enhanced_item (64 per 20 ticks)"
        );
        assert_eq!(USAGE_INFO, "Usage: /enderio info <x> <y> <z>");
        assert_eq!(
            USAGE_CONFIG,
            "Usage: /enderio config <x> <y> <z> <side> <insert|extract|round|redstone|selffeed> <on|off|mode>"
        );
        assert_eq!(NO_CONDUIT, "No conduit there.");
    }

    /// The conduit probe's readback is `/enderio info`'s: the same eight
    /// lines in the same order, from the saved configuration and the
    /// connected faces.
    #[test]
    fn the_probe_reads_back_the_same_eight_lines_as_info() {
        let config = ConduitConfig::new()
            .with_insert(EAST, true)
            .with_extract_control(WEST, RedstoneControl::AlwaysActive)
            .with_tier(crate::runtime::TIER_ENHANCED_ITEM);
        assert_eq!(
            probe_lines(&config, "west,east"),
            [
                "Conduit: links west,east".to_string(),
                "Conduit: config extract down,up,north,south,west,east; insert east; round robin off"
                    .to_string(),
                "Conduit: redstone west=always_active".to_string(),
                "Conduit: tier enderio:enhanced_item 64 per 20 ticks".to_string(),
                "Conduit: filters none".to_string(),
                "Conduit: channels green on every side".to_string(),
                "Conduit: priorities 0 on every side".to_string(),
                "Conduit: self-feed off on every side".to_string(),
            ],
            "the probe prints the info command's eight lines in order"
        );
    }

    #[test]
    fn the_config_readout_names_some_faces_or_none() {
        let config = ConduitConfig::new()
            .with_insert(EAST, true)
            .with_extract(DOWN, false)
            .with_extract(WEST, false);
        assert_eq!(face_list(|face| config.insert(face)), "east");
        assert_eq!(
            face_list(|face| config.extract(face)),
            "up,north,south,east"
        );
        assert_eq!(
            face_list(|face| config.insert(face) && face == DOWN),
            "none"
        );
    }

    #[test]
    fn the_config_confirmation_names_the_side_and_the_state() {
        assert_eq!(
            set_line(EAST, "insert", "on"),
            "Conduit: east insert now on"
        );
        assert_eq!(set_line(UP, "round", "off"), "Conduit: up round now off");
        assert_eq!(
            set_line(WEST, "redstone", "always_active"),
            "Conduit: west redstone now always_active"
        );
    }

    #[test]
    fn on_and_off_parse_in_any_case() {
        assert_eq!(on_off("on"), Some(true));
        assert_eq!(on_off("TRUE"), Some(true));
        assert_eq!(on_off("Off"), Some(false));
        assert_eq!(on_off("false"), Some(false));
        assert_eq!(on_off("maybe"), None);
        assert_eq!(on_off(""), None);
    }

    #[test]
    fn side_names_are_the_block_properties() {
        assert_eq!(face_named("down"), Some(DOWN));
        assert_eq!(face_named("east"), Some(EAST));
        assert_eq!(face_named("sideways"), None);
    }

    #[test]
    fn the_dye_channels_round_trip_through_the_saved_compound() {
        use crate::runtime::DyeChannel;
        let config = ConduitConfig::new()
            .with_extract_channel(WEST, DyeChannel::Red)
            .with_insert_channel(EAST, DyeChannel::Blue);
        let mut nbt = Compound::new();
        write_config(&mut nbt, &config);
        assert_eq!(read_config(&nbt), config);
        // Face order west=4, east=5; the saved arrays are vanilla dye ids
        // (green 13 default, red 14, blue 11).
        assert_eq!(
            tag(&nbt, "extractChannel"),
            Some(&Tag::IntArray(vec![13, 13, 13, 13, 14, 13]))
        );
        assert_eq!(
            tag(&nbt, "insertChannel"),
            Some(&Tag::IntArray(vec![13, 13, 13, 13, 13, 11]))
        );
        // A pre-channel world (no keys) reads as upstream's green default.
        assert_eq!(read_config(&Compound::new()), ConduitConfig::new());
        // A damaged array (wrong length) reads as the default too.
        let mut damaged = Compound::new();
        put(&mut damaged, "extractChannel", Tag::IntArray(vec![14, 14]));
        assert_eq!(read_config(&damaged), ConduitConfig::new());
        // The info line names non-default sides, or says green everywhere.
        assert_eq!(
            channels_line(&ConduitConfig::new()),
            "Conduit: channels green on every side"
        );
        assert_eq!(
            channels_line(&config),
            "Conduit: channels west=extract:red,east=insert:blue"
        );
        assert_eq!(
            channel_set_line(WEST, "extract", DyeChannel::Red),
            "Conduit: west extract channel now red"
        );
        assert_eq!(
            USAGE_CHANNEL,
            "Usage: /enderio channel <x> <y> <z> <side> <extract|insert> <color>"
        );
    }

    #[test]
    fn the_priorities_round_trip_through_the_saved_compound() {
        let config = ConduitConfig::new()
            .with_priority(DOWN, 20_000)
            .with_priority(WEST, 10)
            .with_priority(EAST, -3);
        let mut nbt = Compound::new();
        write_config(&mut nbt, &config);
        assert_eq!(read_config(&nbt), config);
        // Face order down,up,north,south,west,east; the set clamped 20000.
        assert_eq!(
            tag(&nbt, "priority"),
            Some(&Tag::IntArray(vec![9999, 0, 0, 0, 10, -3]))
        );
        // A pre-priority world (no key) reads as upstream's zero default.
        assert_eq!(read_config(&Compound::new()), ConduitConfig::new());
        // A damaged array (wrong length) reads as the default too.
        let mut damaged = Compound::new();
        put(&mut damaged, "priority", Tag::IntArray(vec![10, 10]));
        assert_eq!(read_config(&damaged), ConduitConfig::new());
        // The info line names non-zero sides, or says zero everywhere.
        assert_eq!(
            priorities_line(&ConduitConfig::new()),
            "Conduit: priorities 0 on every side"
        );
        assert_eq!(
            priorities_line(&config),
            "Conduit: priorities down=9999,west=10,east=-3"
        );
        assert_eq!(priority_set_line(WEST, 10), "Conduit: west priority now 10");
        // The info line names the self-feeding sides, or says off everywhere.
        assert_eq!(
            self_feed_line(&ConduitConfig::new()),
            "Conduit: self-feed off on every side"
        );
        assert_eq!(
            self_feed_line(
                &ConduitConfig::new()
                    .with_self_feed(WEST, true)
                    .with_self_feed(EAST, true)
            ),
            "Conduit: self-feed on west,east"
        );
        assert_eq!(
            USAGE_PRIORITY,
            "Usage: /enderio priority <x> <y> <z> <side> <value>"
        );
    }

    #[test]
    fn the_facades_round_trip_through_the_saved_compound() {
        let config = ConduitConfig::new()
            .with_facade(WEST, Some(crate::runtime::FACADE_ITEM.to_string()))
            .with_facade(UP, Some(crate::runtime::FACADE_ITEM.to_string()));
        let mut nbt = Compound::new();
        write_config(&mut nbt, &config);
        assert_eq!(read_config(&nbt), config);
        // One key per face in face order; a bare face saves the empty string.
        assert_eq!(
            tag(&nbt, "facade4"),
            Some(&Tag::String(crate::runtime::FACADE_ITEM.into()))
        );
        assert_eq!(
            tag(&nbt, "facade1"),
            Some(&Tag::String(crate::runtime::FACADE_ITEM.into()))
        );
        assert_eq!(tag(&nbt, "facade0"), Some(&Tag::String("".into())));
        // A pre-facade world (no keys) reads as bare on every face.
        assert_eq!(read_config(&Compound::new()), ConduitConfig::new());
    }

    #[test]
    fn the_disabled_faces_round_trip_through_the_saved_compound() {
        let config = ConduitConfig::new()
            .with_connection_disabled(EAST, true)
            .with_connection_disabled(NORTH, true);
        let mut nbt = Compound::new();
        write_config(&mut nbt, &config);
        assert_eq!(read_config(&nbt), config);
        assert_eq!(
            tag(&nbt, "disabled"),
            Some(&Tag::Int(i32::from((1u8 << EAST) | (1u8 << NORTH))))
        );
        // A pre-wrench world (no key) reads as nothing disabled.
        assert_eq!(read_config(&Compound::new()).disabled_connections(), 0);
    }

    #[test]
    fn the_energy_conduit_defaults_and_capacitor_bank_buffer_are_upstreams() {
        let config = read_config_for(ConduitKind::Energy, &Compound::new());
        for face in 0..FACE_COUNT {
            assert!(config.insert(face), "energy face {face} inserts by default");
            assert!(
                config.extract(face),
                "energy face {face} extracts by default"
            );
            assert_eq!(config.extract_control(face), RedstoneControl::AlwaysActive);
            assert_eq!(
                config.extract_channel(face),
                crate::runtime::DyeChannel::Red
            );
        }
        let battery = capacitor_bank_battery();
        assert_eq!(battery.capacity, 500_000);
        assert_eq!(battery.max_insert, 500_000);
        assert_eq!(battery.max_extract, 500_000);
        assert_eq!(battery.insert_faces, [true; 6]);
        assert_eq!(battery.extract_faces, [true; 6]);
    }

    #[test]
    fn the_fluid_conduit_defaults_and_tank_declaration_are_upstreams() {
        // Upstream `FluidConduitConnectionConfig.DEFAULT`: insert off, extract
        // on, NEVER_ACTIVE, green channels; the standard tank is 16 buckets.
        let config = read_config_for(ConduitKind::Fluid, &Compound::new());
        for face in 0..FACE_COUNT {
            assert!(!config.insert(face), "fluid face {face} inserts nowhere");
            assert!(config.extract(face), "fluid face {face} extracts");
            assert_eq!(config.extract_control(face), RedstoneControl::NeverActive);
            assert_eq!(config.extract_channel(face), DyeChannel::Green);
            assert_eq!(config.insert_channel(face), DyeChannel::Green);
        }
        let tanks = basic_fluid_tank_tanks();
        assert_eq!(tanks.tanks, vec![16_000]);
        assert_eq!(tanks.faces, std::array::from_fn(|_| vec![0]));
        assert_eq!(tanks.inputs, vec![0]);
        assert_eq!(tanks.outputs, vec![0]);
    }

    #[test]
    fn a_face_reaches_the_position_beside_it() {
        let pos = [4, 64, -7];
        assert_eq!(beside(pos, DOWN), [4, 63, -7]);
        assert_eq!(beside(pos, UP), [4, 65, -7]);
        assert_eq!(beside(pos, NORTH), [4, 64, -8]);
        assert_eq!(beside(pos, EAST), [5, 64, -7]);
        // The inventory is reached through the side of it that faces the conduit.
        assert_eq!(side_towards_conduit(EAST), Direction::ALL[EAST].opposite());
        assert_eq!(side_towards_conduit(DOWN), Direction::ALL[UP]);
    }

    #[test]
    fn a_legacy_compound_reads_as_the_one_host_conduit() {
        // A world saved before the bundle is one conduit: the block's kind with
        // the legacy top-level fields, and no `Conduits` list.
        let mut nbt = Compound::new();
        put(&mut nbt, "insert", Tag::Int(1 << EAST));
        put(&mut nbt, "tier", Tag::String("enderio:ender_item".into()));
        let entries = read_bundle_for(ConduitKind::Item, &nbt);
        assert_eq!(
            bundle_kinds(&entries),
            vec![ConduitKind::Item],
            "a pre-bundle compound is the one host conduit"
        );
        let config = entry_config(&entries, ConduitKind::Item).expect("the host entry");
        assert!(config.insert(EAST));
        assert_eq!(config.tier(), crate::runtime::TIER_ENDER_ITEM);
    }

    #[test]
    fn the_bundle_list_round_trips_two_kinds() {
        let item = ConduitConfig::new().with_insert(EAST, true);
        let fluid = ConduitConfig::for_kind(ConduitKind::Fluid)
            .with_extract_control(WEST, RedstoneControl::AlwaysActive);
        let mut nbt = Compound::new();
        write_bundle(
            &mut nbt,
            &[
                ConduitEntry {
                    kind: ConduitKind::Item,
                    config: item.clone(),
                },
                ConduitEntry {
                    kind: ConduitKind::Fluid,
                    config: fluid.clone(),
                },
            ],
        );
        // The host keeps the legacy top-level keys: the old reader still works.
        assert_eq!(read_config(&nbt), item);
        let entries = read_bundle_for(ConduitKind::Item, &nbt);
        assert_eq!(
            bundle_kinds(&entries),
            vec![ConduitKind::Item, ConduitKind::Fluid]
        );
        assert_eq!(entry_config(&entries, ConduitKind::Fluid), Some(&fluid));
        // A world read back with another host kind keeps the saved entry too.
        let entries = read_bundle_for(ConduitKind::Energy, &nbt);
        assert!(bundle_holds(&entries, ConduitKind::Fluid));
        assert!(bundle_holds(&entries, ConduitKind::Energy));
    }

    // -----------------------------------------------------------------------
    // The alloy family's carried data (0.2.21): the ingots, their smelting
    // recipes and the tags the conduit recipes read. These are census tests:
    // they read the package tree the tests run in, so a missing or stale file
    // is the failure, and the numbers are the jar's own.
    // -----------------------------------------------------------------------

    /// One carried file's text from the package tree.
    fn carried(path: &str) -> String {
        std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
            .unwrap_or_else(|err| panic!("the carried file {path} is missing: {err}"))
    }

    /// The quoted strings of one of this port's own JSON files, in order.
    fn quoted(text: &str) -> Vec<String> {
        text.split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect()
    }

    /// A tag file's members.
    fn tag_members(path: &str) -> Vec<String> {
        let text = carried(path);
        let mut values = quoted(&text);
        assert_eq!(values.first().map(String::as_str), Some("values"), "{path}");
        values.remove(0);
        values
    }

    /// The integer after `"key": ` in one of this port's own JSON files.
    fn number_after(text: &str, key: &str) -> u32 {
        let needle = format!("\"{key}\": ");
        let at = text
            .find(needle.as_str())
            .unwrap_or_else(|| panic!("no {key} in {text}"));
        text[at + needle.len()..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .expect("a number")
    }

    /// The quoted value after `"key": `.
    fn string_after(text: &str, key: &str) -> String {
        let needle = format!("\"{key}\": \"");
        let at = text
            .find(needle.as_str())
            .unwrap_or_else(|| panic!("no {key} in {text}"));
        text[at + needle.len()..]
            .split('"')
            .next()
            .expect("a value")
            .to_owned()
    }

    /// The alloy ingots this slice carries: the tag name and the item id.
    const ALLOY_INGOTS: [(&str, &str); 8] = [
        ("conductive_alloy", "enderio:conductive_alloy_ingot"),
        ("energetic_alloy", "enderio:energetic_alloy_ingot"),
        ("pulsating_alloy", "enderio:pulsating_alloy_ingot"),
        ("vibrant_alloy", "enderio:vibrant_alloy_ingot"),
        ("redstone_alloy", "enderio:redstone_alloy_ingot"),
        ("dark_steel", "enderio:dark_steel_ingot"),
        ("soularium", "enderio:soularium_ingot"),
        ("end_steel", "enderio:end_steel_ingot"),
    ];

    /// The carried alloy-smelting files that produce an ingot, with the jar's
    /// exact output count and energy cost.
    const ALLOY_RECIPES: [(&str, &str, u32, u32); 7] = [
        (
            "conductive_alloy_ingot",
            "enderio:conductive_alloy_ingot",
            2,
            3_200,
        ),
        (
            "pulsating_alloy_ingot",
            "enderio:pulsating_alloy_ingot",
            2,
            4_800,
        ),
        (
            "redstone_alloy_ingot",
            "enderio:redstone_alloy_ingot",
            1,
            3_200,
        ),
        (
            "energetic_alloy_ingot",
            "enderio:energetic_alloy_ingot",
            2,
            4_800,
        ),
        (
            "vibrant_alloy_ingot",
            "enderio:vibrant_alloy_ingot",
            2,
            5_600,
        ),
        ("soularium_ingot", "enderio:soularium_ingot", 1, 5_600),
        ("dark_steel_ingot", "enderio:dark_steel_ingot", 2, 3_200),
    ];

    #[test]
    fn every_alloy_tag_names_the_ports_ingot_not_a_stand_in() {
        for (tag, ingot) in ALLOY_INGOTS {
            let path = format!("data/c/tags/item/ingots/{tag}.json");
            assert_eq!(tag_members(&path), [ingot.to_owned()], "{path}");
        }
    }

    #[test]
    fn every_carried_alloy_recipe_has_the_jars_output_and_energy() {
        for (file, output, want_count, want_energy) in ALLOY_RECIPES {
            let text = carried(&format!("data/enderio/recipe/alloy_smelting/{file}.json"));
            assert!(
                text.contains("\"type\": \"enderio:alloy_smelting\""),
                "{file} is not an alloy smelting recipe"
            );
            let output_json = &text[text.find("\"output\"").expect("an output")..];
            assert_eq!(
                string_after(output_json, "id"),
                output,
                "{file}'s output id"
            );
            assert_eq!(
                number_after(output_json, "count"),
                want_count,
                "{file}'s output count"
            );
            assert_eq!(
                number_after(&text, "energy"),
                want_energy,
                "{file}'s energy"
            );
        }
    }

    #[test]
    fn every_tag_a_carried_alloy_recipe_reads_is_declared_here() {
        for (file, ..) in ALLOY_RECIPES {
            let text = carried(&format!("data/enderio/recipe/alloy_smelting/{file}.json"));
            let tags: Vec<&str> = text
                .split("\"tag\": \"")
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .collect();
            for tag in tags {
                let path = format!(
                    "data/c/tags/item/{}.json",
                    tag.strip_prefix("c:").expect("a common tag")
                );
                assert!(
                    !tag_members(&path).is_empty(),
                    "{file} reads {tag} but {path} has no members"
                );
            }
        }
    }

    #[test]
    fn the_alloy_mode_round_trips_through_the_saved_compound() {
        let mut nbt = Compound::new();
        // Absent reads upstream's field default, ALL.
        assert_eq!(saved_alloy_mode(&nbt), AlloySmelterMode::All);
        put(&mut nbt, ALLOY_MODE_KEY, Tag::Int(2));
        assert_eq!(saved_alloy_mode(&nbt), AlloySmelterMode::Alloys);
        put(&mut nbt, ALLOY_MODE_KEY, Tag::Int(0));
        assert_eq!(saved_alloy_mode(&nbt), AlloySmelterMode::Furnace);
        // An id this build does not know, or a damaged tag, reads the default.
        put(&mut nbt, ALLOY_MODE_KEY, Tag::Int(9));
        assert_eq!(saved_alloy_mode(&nbt), AlloySmelterMode::All);
        put(&mut nbt, ALLOY_MODE_KEY, Tag::String("alloys".into()));
        assert_eq!(saved_alloy_mode(&nbt), AlloySmelterMode::All);
    }

    #[test]
    fn the_alloy_menu_declares_the_mode_and_redstone_data_slots() {
        let text = carried("data/enderio/horizon/menu/alloy_smelter.json");
        assert_eq!(number_after(&text, "data_slots"), 9);
        assert_eq!(crate::runtime::ALLOY_DATA_SLOTS, 9);
    }

    #[test]
    fn the_stirling_menu_declares_every_data_slot() {
        let text = carried("data/enderio/horizon/menu/stirling_generator.json");
        assert_eq!(number_after(&text, "data_slots"), 8);
        assert_eq!(crate::runtime::STIRLING_DATA_SLOTS, 8);
    }

    #[test]
    fn the_sag_menu_declares_every_data_slot() {
        let text = carried("data/enderio/horizon/menu/sag_mill.json");
        assert_eq!(number_after(&text, "data_slots"), 10);
        assert_eq!(crate::runtime::SAG_DATA_SLOTS, 10);
    }

    #[test]
    fn the_io_config_round_trips_through_the_machine_compound() {
        // A fresh machine has no key: upstream's IOConfig.empty().
        let mut nbt = Compound::new();
        assert_eq!(read_machine_io(&nbt), MachineIOConfig::new());
        assert!(!io_overlay_open(&nbt));
        let config = MachineIOConfig::new()
            .with_mode(NORTH, MachineIOMode::Pull)
            .with_mode(WEST, MachineIOMode::Disabled);
        write_machine_io(&mut nbt, &config);
        assert_eq!(read_machine_io(&nbt), config);
        // One string leaf per face, under the port's plain key.
        let Some(Tag::Compound(modes)) = tag(&nbt, MACHINE_IO_KEY) else {
            panic!("the IO config is not a compound");
        };
        assert_eq!(modes.len(), FACE_COUNT);
        assert_eq!(
            tag(modes, "north"),
            Some(&Tag::String("pull".into())),
            "the mode's upstream name"
        );
        // A damaged leaf is the fresh NONE, never a crash.
        let mut damaged_leaf = Compound::new();
        let mut wrong_leaf = Compound::new();
        put(&mut wrong_leaf, "north", Tag::Int(3));
        put(&mut damaged_leaf, MACHINE_IO_KEY, Tag::Compound(wrong_leaf));
        assert_eq!(
            read_machine_io(&damaged_leaf).mode(NORTH),
            MachineIOMode::None
        );
        let mut damaged = Compound::new();
        put(&mut damaged, MACHINE_IO_KEY, Tag::String("bogus".into()));
        assert_eq!(read_machine_io(&damaged), MachineIOConfig::new());
        // The overlay flag saves as an int.
        put(&mut nbt, MACHINE_IO_OPEN_KEY, Tag::Int(1));
        assert!(io_overlay_open(&nbt));
        put(&mut nbt, MACHINE_IO_OPEN_KEY, Tag::Int(0));
        assert!(!io_overlay_open(&nbt));
        // The face order is the pin's Direction order.
        assert_eq!(face_of(Direction::North), NORTH);
        assert_eq!(face_of(Direction::East), EAST);
    }

    /// The carried SAG-milling files with their guaranteed (chance 1.0) output.
    const SAG_RECIPES: [(&str, &str, u32); 2] = [
        ("coal", "enderio:powdered_coal", 1),
        ("stone", "minecraft:cobblestone", 1),
    ];

    #[test]
    fn every_carried_sag_recipe_is_the_jars_and_its_input_resolves() {
        for (file, output, want_count) in SAG_RECIPES {
            let text = carried(&format!("data/enderio/recipe/sag_milling/{file}.json"));
            assert!(
                text.contains("\"type\": \"enderio:sag_milling\""),
                "{file} is not a sag milling recipe"
            );
            assert_eq!(number_after(&text, "energy"), 2_400, "{file}'s energy");
            assert!(
                text.contains(&format!("\"id\": \"{output}\"")),
                "{file} does not drop {output}: {text}"
            );
            assert!(
                text.contains(&format!("\"count\": {want_count}")),
                "{file}'s guaranteed output is not x{want_count}"
            );
        }
        // The stone recipe reads c:stones, which this port declares; the coal
        // recipe reads vanilla's coals tag.
        assert_eq!(
            tag_members("data/c/tags/item/stones.json"),
            ["minecraft:stone"]
        );
        assert!(
            carried("data/enderio/recipe/sag_milling/coal.json")
                .contains("\"tag\": \"minecraft:coals\"")
        );
    }

    #[test]
    fn the_dark_steel_recipe_reads_the_ports_powdered_coal() {
        // The SAG mill's powdered coal is c:dusts/coal's member, and the dark
        // steel alloy recipe is the one that spends it.
        assert_eq!(
            tag_members("data/c/tags/item/dusts/coal.json"),
            ["enderio:powdered_coal"]
        );
        assert_eq!(
            tag_members("data/c/tags/item/obsidians.json"),
            ["minecraft:obsidian"]
        );
        let text = carried("data/enderio/recipe/alloy_smelting/dark_steel_ingot.json");
        assert!(text.contains("\"tag\": \"c:dusts/coal\""), "{text}");
        assert!(text.contains("\"tag\": \"c:obsidians\""), "{text}");
    }

    #[test]
    fn the_sag_mill_declaration_is_upstreams() {
        let container = sag_mill_container();
        assert_eq!(container.slots, SAG_SLOTS);
        assert_eq!(container.slots, 7);
        assert_eq!(container.inputs, vec![SAG_INPUT_SLOT]);
        assert_eq!(
            container.outputs,
            (SAG_OUTPUT_FIRST..SAG_OUTPUT_FIRST + SAG_OUTPUT_SLOTS).collect::<Vec<_>>()
        );
        // The grinding-ball slot is a machine slot, never an output, and the
        // capacitor is the player's: no face reaches it.
        assert!(!container.outputs.contains(&SAG_GRINDING_BALL_SLOT));
        assert!(!container.inputs.contains(&SAG_CAPACITOR_SLOT));
        assert_eq!(container.menu.as_deref(), Some(SAG_MENU));
        for face in container.faces {
            assert_eq!(face, (0..SAG_CAPACITOR_SLOT).collect::<Vec<_>>());
        }
        let battery = sag_mill_battery();
        assert_eq!(battery.capacity, 64_000);
        assert_eq!(battery.max_insert, 64_000);
        assert_eq!(battery.max_extract, 0, "the SAG mill only takes energy");
        assert_eq!(battery.insert_faces, [true; 6]);
        assert_eq!(battery.extract_faces, [false; 6]);
    }

    #[test]
    fn the_stirling_generator_declaration_is_upstreams() {
        let container = stirling_generator_container();
        assert_eq!(container.slots, crate::runtime::STIRLING_SLOTS);
        assert_eq!(container.slots, 2, "the fuel slot and the capacitor slot");
        assert_eq!(container.inputs, vec![crate::runtime::STIRLING_FUEL_SLOT]);
        assert!(container.outputs.is_empty());
        assert_eq!(container.menu.as_deref(), Some(STIRLING_MENU));
        for face in container.faces {
            assert_eq!(face, vec![crate::runtime::STIRLING_FUEL_SLOT]);
        }
        let battery = stirling_generator_battery();
        assert_eq!(battery.capacity, 64_000);
        assert_eq!(battery.max_insert, 0, "the generator only gives energy out");
        assert_eq!(battery.max_extract, 64_000);
        assert_eq!(battery.insert_faces, [false; 6]);
        assert_eq!(battery.extract_faces, [true; 6]);
    }

    #[test]
    fn every_carried_grinding_ball_recipe_makes_a_declared_ball() {
        let mut made = 0;
        for ball in crate::runtime::GRINDING_BALLS {
            if !ball.id.starts_with("enderio:") {
                continue;
            }
            let name = ball
                .id
                .trim_start_matches("enderio:")
                .trim_end_matches("_grinding_ball");
            let text = carried(&format!("data/enderio/recipe/{name}_grinding_ball.json"));
            assert!(
                text.contains("\"type\": \"minecraft:crafting_shaped\""),
                "{name}: {text}"
            );
            // The 26.3 ingredient shape: a "#tag" string, never 1.21.1's
            // {"tag": …} object, which the game ignores (the 0.2.25 first run
            // crafted nothing).
            assert!(
                text.contains(&format!("\"#c:ingots/{name}\"")),
                "{name} does not name its alloy tag as a 26.3 string: {text}"
            );
            assert!(
                text.contains(&format!("\"id\": \"{}\"", ball.id)),
                "{name}: {text}"
            );
            made += 1;
        }
        // The eight Ender IO balls; vanilla flint has no recipe of this port.
        assert_eq!(made, 8);
    }

    #[test]
    fn the_saved_grinding_ball_round_trips_and_a_damaged_id_reads_as_none() {
        let mut nbt = Compound::new();
        assert_eq!(read_ball(&nbt), None);
        let ball = grinding_ball("enderio:dark_steel_grinding_ball").expect("declared");
        let wear = BallWear { ball, damage: 1680 };
        write_ball(&mut nbt, Some(wear));
        assert_eq!(read_ball(&nbt), Some(wear));
        write_ball(&mut nbt, None);
        assert_eq!(read_ball(&nbt), None);
        put(
            &mut nbt,
            SAG_BALL_KEY,
            Tag::String("enderio:not_a_ball".into()),
        );
        put(&mut nbt, SAG_BALL_DAMAGE_KEY, Tag::Int(99));
        assert_eq!(read_ball(&nbt), None);
    }

    #[test]
    fn a_saved_bundle_entry_with_an_unknown_or_repeated_kind_is_skipped() {
        let mut duplicated = Compound::new();
        put(&mut duplicated, "kind", Tag::String("item".into()));
        let mut unknown = Compound::new();
        put(&mut unknown, "kind", Tag::String("gas".into()));
        let mut fluid = Compound::new();
        put(&mut fluid, "kind", Tag::String("fluid".into()));
        put(&mut fluid, "insert", Tag::Int(1 << SOUTH));
        let mut nbt = Compound::new();
        put(
            &mut nbt,
            BUNDLE_KEY,
            Tag::List(vec![
                Tag::Compound(duplicated),
                Tag::Compound(unknown),
                Tag::Compound(fluid),
            ]),
        );
        let entries = read_bundle_for(ConduitKind::Item, &nbt);
        assert_eq!(
            bundle_kinds(&entries),
            vec![ConduitKind::Item, ConduitKind::Fluid]
        );
        assert!(
            entry_config(&entries, ConduitKind::Fluid)
                .expect("the fluid entry")
                .insert(SOUTH)
        );
    }

    #[test]
    fn the_soul_binder_menu_declares_every_data_slot() {
        let text = carried("data/enderio/horizon/menu/soul_binder.json");
        assert_eq!(number_after(&text, "slots"), BINDER_SLOTS as u32);
        assert_eq!(
            number_after(&text, "data_slots"),
            crate::runtime::BINDER_DATA_SLOTS as u32
        );
    }

    #[test]
    fn the_carried_soul_binding_recipe_is_the_infested_cobblestone_family() {
        let text = carried("data/enderio/recipe/soulbinding/infested_cobblestone.json");
        assert!(text.contains("\"type\": \"enderio:soul_binding\""));
        assert_eq!(string_after(&text, "entity_type"), "minecraft:silverfish");
        assert_eq!(number_after(&text, "energy"), 10_000);
        let output = &text[text.find("\"output\"").expect("an output")..];
        assert_eq!(string_after(output, "id"), "minecraft:infested_cobblestone");
        assert_eq!(number_after(output, "count"), 1);
    }
}
