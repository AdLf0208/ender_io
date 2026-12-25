//! Ender IO for Horizon — slice 1, the item conduit.
//!
//! Upstream a conduit bundle is a block entity whose node holds, per side, the connection
//! configuration, and whose network moves items between the inventories its connections reach.
//! This slice keeps the per-side configuration in the block entity's saved compound (as
//! upstream's node data is), draws the connection state as the block's six boolean properties,
//! and moves the items at the end of the level's tick: every cycle, each extracting side hands
//! up to its conduit tier's jar-data `transfer_rate` items ([`runtime::TIER_ITEM`] is 32 per 20
//! ticks, the basic tier this port places) to the network's inserting sides. Each side's extraction is
//! gated by its own redstone control (`always_active`, `active_with_signal`,
//! `active_without_signal`, or upstream's default `never_active`), read from the block's
//! neighbour signal. Each side also carries allow/deny item filter lists
//! (upstream's extract/insert filter items, held per side here until the
//! conduit screen lands), set by `/enderio filter`, and its own dye channel
//! for each direction (upstream's per-side `insertChannel`/`extractChannel`,
//! green by default), set by `/enderio channel`: the network ticks per
//! channel, so items move only between sides sharing a channel.
//!
//! The rules — the faces, the default configuration, the connection masks, the insert order and
//! the cycle — live in [`runtime`], byte-identical to the retired `.hnmod` bundle's `runtime.rs`
//! and tested by `cargo test` without the game. [`support`] is the glue: the block entity part
//! that queues a conduit, the level tick that drains the queue, the network and the commands.
//!
//! | Moment | Here |
//! |---|---|
//! | a placed conduit has a block entity | [`Hooks::register`]: `block_entity_type("conduit")` |
//! | its tick | [`support::ConduitPart`] (`block_entity_ticks`, `block_entity_tick`) |
//! | the connections and the transfer | [`Hooks::level_tick_post`] → [`support::on_level_tick_post`] |
//! | a right click with the conduit probe | [`support::ConduitProbe`] (`on_item_use_first`) |
//! | FE between energy handlers | [`support::energy_network_tick`], the `ENERGY` proxy [`support::ConduitEnergy`] |
//! | `/enderio info|config|tier|filter|channel` | [`Hooks::register_commands`], [`Hooks::run_mod_command`] |
pub mod runtime;

mod support;

use std::sync::{Arc, Mutex};

use mod_api::{
    self, ComponentTypesEvent, ENERGY, Flow, Hooks, HostSide, LevelTickPostEvent, LootDropsEvent,
    MenuClickedEvent, MenuClosedEvent, RegisterCommandsEvent, Registrar, RegistrationContext,
    RunModCommandEvent, ServerHost,
};

use crate::support::{
    ALLOY_SMELTER, AlloySmelterClick, AlloySmelterPart, AlloySmelterScreen, CAPACITOR_BANK,
    CONDUIT, CONDUIT_PROBE, ConduitClick, ConduitEnergy, ConduitPart, ConduitProbe, ENERGY_CONDUIT,
    FLUID_CONDUIT, FLUID_TANK, PlacedTier, Queue, REDSTONE_CONDUIT, RedstoneSignalPart, SAG_MILL,
    SOUL_BINDER, SagMillClick, SagMillFacing, SagMillPart, SagMillScreen, ScreenMenus,
    SoulBinderClick, SoulBinderFacing, SoulBinderPart, SoulBinderScreen, SoulVialCatch,
    SoulVialRelease, SoulVialTooltip, StirlingGeneratorClick, StirlingGeneratorScreen, Waterlogged,
    YetaWrenchPart, alloy_smelter_battery, alloy_smelter_container, basic_fluid_tank_tanks,
    capacitor_bank_battery, sag_mill_battery, sag_mill_container, soul_binder_battery,
    soul_binder_container,
};

use crate::runtime::{
    ALLOY_RECIPE_TYPE, MachineKind, SAG_RECIPE_TYPE, SOUL_BINDING_RECIPE_TYPE, SOUL_VIAL,
    YETA_WRENCH,
};

/// The mod's session state: the conduits whose block entity ticked this tick.
#[derive(Default)]
struct Mod {
    queue: Arc<Mutex<Queue>>,
    menus: ScreenMenus,
}

/// Register one machine's face-gated automation handlers: the game's own
/// handlers answer the faces that allow both ways, these answer the rest.
fn register_io_capabilities(
    registrar: &mut dyn Registrar,
    kind: mod_api::BlockEntityTypeKey,
    machine: MachineKind,
) {
    registrar.block_entity_capability_before_game(&mod_api::ITEMS, &kind, move |host, at| {
        support::machine_item_handler(host, at, machine)
    });
    registrar.block_entity_capability_before_game(&mod_api::ENERGY, &kind, move |host, at| {
        support::machine_energy_handler(host, at, machine)
    });
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the conduit's block entity type (the home of its per-side configuration) and
    /// attach the part that makes it tick. A refusal here can only mean the same part attached
    /// twice, which is a broken build rather than a world.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        let kind = registrar
            .block_entity_type("conduit")
            .blocks(&[CONDUIT, REDSTONE_CONDUIT, ENERGY_CONDUIT, FLUID_CONDUIT])
            .build();
        let attached =
            registrar.block_entity_part(&kind, ConduitPart::new(Arc::clone(&self.queue)));
        debug_assert!(
            attached.is_ok(),
            "the conduit part attaches once: {attached:?}"
        );
        // The conduit screen: a right click on the block opens it.
        let block = registrar.block_key(CONDUIT);
        registrar.block_part(block, ConduitClick::new(Arc::clone(&self.menus)));
        // The redstone conduit: the same screen, and its redstone answer.
        let redstone = registrar.block_key(REDSTONE_CONDUIT);
        registrar.block_part(redstone, ConduitClick::new(Arc::clone(&self.menus)));
        registrar.block_part(redstone, RedstoneSignalPart);
        // The energy conduit: the same screen, and the ENERGY capability a
        // neighbour pushes FE into (upstream's EnergyConduitStorage proxy).
        let energy = registrar.block_key(ENERGY_CONDUIT);
        registrar.block_part(energy, ConduitClick::new(Arc::clone(&self.menus)));
        registrar.block_entity_capability(&ENERGY, &kind, |_host, at| {
            Some(Box::new(ConduitEnergy::new(at)))
        });
        // The fluid conduit: the same screen; its move is the network tick's.
        let fluid = registrar.block_key(FLUID_CONDUIT);
        registrar.block_part(fluid, ConduitClick::new(Arc::clone(&self.menus)));
        // Every conduit block is waterloggable (upstream's bundle block is a
        // `SimpleWaterloggedBlock`): a placement into water starts waterlogged,
        // and the pin's fluid read follows the property, so a break gives it back.
        for id in [CONDUIT, REDSTONE_CONDUIT, ENERGY_CONDUIT, FLUID_CONDUIT] {
            let key = registrar.block_key(id);
            registrar.block_part(key, Waterlogged);
        }
        // The basic capacitor bank: a 500,000 FE buffer on every side, the
        // energy endpoint the conduit moves FE between.
        let _bank_kind = registrar
            .block_entity_type("capacitor_bank")
            .blocks(&[CAPACITOR_BANK])
            .build();
        let bank = registrar.block_key(CAPACITOR_BANK);
        registrar.block_energy(&bank, capacitor_bank_battery());
        // The basic fluid tank: one 16-bucket tank on every side, the fluid
        // endpoint the fluid conduit moves fluids between.
        let _tank_kind = registrar
            .block_entity_type("fluid_tank")
            .blocks(&[FLUID_TANK])
            .build();
        let tank = registrar.block_key(FLUID_TANK);
        registrar.block_fluids(&tank, basic_fluid_tank_tanks());
        // The alloy smelter: the first machine. Its block entity holds three
        // input slots and an output, a 64,000 FE buffer and the crafting
        // progress; its recipe type reads the carried alloy_smelting data.
        let smelter_kind = registrar
            .block_entity_type("alloy_smelter")
            .blocks(&[ALLOY_SMELTER])
            .build();
        let smelter = registrar.block_key(ALLOY_SMELTER);
        registrar.block_container(&smelter, alloy_smelter_container());
        registrar.block_energy(&smelter, alloy_smelter_battery());
        // The smelter's automation faces obey its IO configuration, as
        // upstream's MachineInventory/MachineEnergyStorage getForSide wrappers
        // do: the game's own handlers answer the faces that allow both ways,
        // the port's answer the ones that do not.
        register_io_capabilities(registrar, smelter_kind, MachineKind::AlloySmelter);
        registrar.block_part(smelter, support::AlloySmelterFacing);
        // The menu opens on right-click, and its screen lays the four machine
        // slots out with the progress arrow.
        registrar.block_part(smelter, AlloySmelterClick);
        let ticker = registrar.block_entity_part(&smelter_kind, AlloySmelterPart);
        debug_assert!(
            ticker.is_ok(),
            "the alloy smelter part attaches once: {ticker:?}"
        );
        let screen = registrar.block_entity_part(&smelter_kind, AlloySmelterScreen);
        debug_assert!(
            screen.is_ok(),
            "the alloy smelter screen part attaches once: {screen:?}"
        );
        registrar.register_recipe_type(ALLOY_RECIPE_TYPE);
        registrar.register_raw_recipe_serializer(ALLOY_RECIPE_TYPE, ALLOY_RECIPE_TYPE);
        // The SAG mill: the second machine. One input and four outputs, the
        // same 64,000 FE input-only buffer and the sag_milling recipe type
        // over the carried data files.
        let sag_kind = registrar
            .block_entity_type("sag_mill")
            .blocks(&[SAG_MILL])
            .build();
        let sag = registrar.block_key(SAG_MILL);
        registrar.block_container(&sag, sag_mill_container());
        registrar.block_energy(&sag, sag_mill_battery());
        // The mill's automation faces obey its IO configuration, as upstream's
        // MachineInventory/MachineEnergyStorage getForSide wrappers do: the
        // game's own handlers answer the faces that allow both ways, the
        // port's answer the ones that do not.
        // The mill's automation faces obey its IO configuration too.
        register_io_capabilities(registrar, sag_kind, MachineKind::SagMill);
        registrar.block_part(sag, SagMillFacing);
        // The menu opens on right-click, and its screen lays the five machine
        // slots out with the progress bar.
        registrar.block_part(sag, SagMillClick);
        let grinder = registrar.block_entity_part(&sag_kind, SagMillPart);
        debug_assert!(
            grinder.is_ok(),
            "the SAG mill part attaches once: {grinder:?}"
        );
        let sag_screen = registrar.block_entity_part(&sag_kind, SagMillScreen);
        debug_assert!(
            sag_screen.is_ok(),
            "the SAG mill screen part attaches once: {sag_screen:?}"
        );
        registrar.register_recipe_type(SAG_RECIPE_TYPE);
        registrar.register_raw_recipe_serializer(SAG_RECIPE_TYPE, SAG_RECIPE_TYPE);
        // The Stirling generator: the third machine. One fuel slot, a 64,000 FE
        // output-only buffer and the tick that burns fuel into it and pushes it
        // into the energy handlers beside it.
        let stirling_kind = registrar
            .block_entity_type("stirling_generator")
            .blocks(&[support::STIRLING_GENERATOR])
            .build();
        let stirling = registrar.block_key(support::STIRLING_GENERATOR);
        registrar.block_container(&stirling, support::stirling_generator_container());
        registrar.block_energy(&stirling, support::stirling_generator_battery());
        // Its automation faces obey its IO configuration too.
        register_io_capabilities(registrar, stirling_kind, MachineKind::StirlingGenerator);
        registrar.block_part(stirling, support::StirlingGeneratorFacing);
        // The menu opens on right-click, and its screen lays the fuel slot out
        // with the bottom-up burn widget.
        registrar.block_part(stirling, StirlingGeneratorClick);
        let burner = registrar.block_entity_part(&stirling_kind, support::StirlingGeneratorPart);
        debug_assert!(
            burner.is_ok(),
            "the Stirling generator part attaches once: {burner:?}"
        );
        let stirling_screen = registrar.block_entity_part(&stirling_kind, StirlingGeneratorScreen);
        debug_assert!(
            stirling_screen.is_ok(),
            "the Stirling generator screen part attaches once: {stirling_screen:?}"
        );
        // The soul binder: the fourth machine. Its block entity holds the soul
        // storage, the ingredient, two outputs and a 128,000 FE buffer; its
        // recipe type reads the carried soulbinding data.
        let binder_kind = registrar
            .block_entity_type("soul_binder")
            .blocks(&[SOUL_BINDER])
            .build();
        let binder = registrar.block_key(SOUL_BINDER);
        registrar.block_container(&binder, soul_binder_container());
        registrar.block_energy(&binder, soul_binder_battery());
        register_io_capabilities(registrar, binder_kind, MachineKind::SoulBinder);
        registrar.block_part(binder, SoulBinderFacing);
        registrar.block_part(binder, SoulBinderClick);
        let binder_tick = registrar.block_entity_part(&binder_kind, SoulBinderPart);
        debug_assert!(
            binder_tick.is_ok(),
            "the soul binder part attaches once: {binder_tick:?}"
        );
        let binder_screen = registrar.block_entity_part(&binder_kind, SoulBinderScreen);
        debug_assert!(
            binder_screen.is_ok(),
            "the soul binder screen part attaches once: {binder_screen:?}"
        );
        registrar.register_recipe_type(SOUL_BINDING_RECIPE_TYPE);
        registrar
            .register_raw_recipe_serializer(SOUL_BINDING_RECIPE_TYPE, SOUL_BINDING_RECIPE_TYPE);
        // The soul vial: capture on a mob right click, release on a block,
        // tooltips for the stored soul.
        let vial = registrar.item_key(SOUL_VIAL);
        registrar.item_part(vial, SoulVialCatch);
        registrar.item_part(vial, SoulVialRelease);
        registrar.item_part(vial, SoulVialTooltip);
        // A placed conduit takes its stack's tier component.
        let item = registrar.item_key(CONDUIT);
        registrar.item_part(item, PlacedTier);
        // The conduit probe reads a conduit's configuration back in chat.
        let probe = registrar.item_key(CONDUIT_PROBE);
        registrar.item_part(probe, ConduitProbe);
        // The Yeta Wrench's sneak-removal is the item's own first say.
        let wrench = registrar.item_key(YETA_WRENCH);
        registrar.item_part(wrench, YetaWrenchPart);
    }

    /// The `enderio:conduit` tier component and the `enderio:soul` stored-soul
    /// component, registered before content (and so the recipes' result
    /// components and the stack codec) loads.
    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        support::declare_tier_component(event.types);
        support::declare_soul_component(event.types);
    }

    /// A conduit-screen click: flip its toggle on the bound conduit.
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        support::on_menu_clicked(host, event, &self.menus);
    }

    /// A broken conduit's drops: while a `#enderio:hide_facades` item is held
    /// (the Yeta Wrench or the conduit item) the hidden facade item is not
    /// returned, as upstream hides it.
    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        support::filter_hidden_facade_drops(host, event);
    }

    /// A conduit-screen close: forget its binding.
    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        support::on_menu_closed(event, &self.menus);
    }

    /// After the level's tick: refresh each queued conduit's connections and, on a network's
    /// cycle tick, move its items. A client's tick runs nothing.
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        // The pass reaches containers through this level's `ITEMS` capability, and
        // `LevelRef::capability` answers only for the level the server ticks now. Outside that
        // window the queue is left alone and the next tick retries, rather than dropping a
        // conduit's work: the queue is bounded by the number of conduits, so waiting costs
        // nothing.
        if !event.level.in_place(host) {
            return;
        }
        let queued = {
            // Only this expression runs under the lock: one `remove` on the port's own state,
            // which cannot panic and so cannot poison it.
            self.queue
                .lock()
                .expect("the conduit queue lock is held for one drain")
                .take(event.level)
        };
        support::on_level_tick_post(host, event.level, queued);
    }

    /// `/enderio info|config`.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event.commands);
    }

    /// Run the two usages [`Hooks::register_commands`] declares.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }
}
