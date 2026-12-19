// Pure item-conduit logic for Ender IO (standalone crate lib, injected as
// `crate::game::enderio`). No game access lives here.
//
// Upstream's item conduit (`ItemConduit`) moves `transfer_rate` items per
// network cycle, a cycle being `ticks_per_cycle` game ticks. The values that
// ship in the jar's conduit data are 32 items every 20 ticks for the basic
// item conduit (see [`ConduitTier`]); 4 per 20 ticks is only the codec
// fallback for absent data. Its connections are per side, and so is the
// configuration: `ItemConduitConnectionConfig.DEFAULT` extracts from every
// connected side, inserts nowhere until the player enables insertion on a
// side in the conduit's screen, and does not round-robin between insert
// sides. A side with round robin on starts at the next insert side each
// cycle, so one source spreads its items over several destinations.

/// One of a conduit's six sides, in vanilla's `Direction.values()` order.
pub type Face = usize;

pub const FACE_COUNT: usize = 6;

pub const DOWN: Face = 0;
pub const UP: Face = 1;
pub const NORTH: Face = 2;
pub const SOUTH: Face = 3;
pub const WEST: Face = 4;
pub const EAST: Face = 5;

/// `Direction.values()`'s names, which are also the block's state properties.
pub const FACE_NAMES: [&str; FACE_COUNT] = ["down", "up", "north", "south", "west", "east"];

/// One item-conduit tier's transfer budget: how many items one extracting
/// side moves per cycle, and how many game ticks a cycle lasts.
///
/// The values are the jar's own conduit data (`enderio-8.2.12-beta.jar`,
/// measured 2026-12-11), not the codec defaults:
///
/// | data file | `transfer_rate` | `ticks_per_cycle` |
/// |---|---|---|
/// | `data/enderio/enderio/conduit/item.json` (`enderio:item`) | 32 | absent → codec default 20 |
/// | `data/enderio/enderio/conduit/enhanced_item.json` (`enderio:enhanced_item`) | 64 | absent → codec default 20 |
/// | `data/enderio/enderio/conduit/ender_item.json` (`enderio:ender_item`) | 64 | 10 |
///
/// Upstream's recipes name the same three types: `item_conduit.json` →
/// `enderio:item`, `energetic_item_conduit.json` → `enderio:enhanced_item`,
/// `vibrant_item_conduit.json` → `enderio:ender_item`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConduitTier {
    /// The conduit type's id, as upstream's data and recipes name it.
    pub id: &'static str,
    /// Items one extracting side moves per cycle (upstream `transfer_rate`).
    pub transfer_rate: u32,
    /// Game ticks per cycle (upstream `ticks_per_cycle`).
    pub ticks_per_cycle: u64,
}

impl ConduitTier {
    /// The tier a name or id names: the full `enderio:…` ids, the short forms
    /// (`item`, `enhanced_item`, `ender_item`), and the recipe names
    /// (`basic`, `energetic`, `vibrant`). Anything else is no shipped tier.
    pub fn named(text: &str) -> Option<Self> {
        match text {
            "enderio:item" | "item" | "basic" => Some(TIER_ITEM),
            "enderio:enhanced_item" | "enhanced_item" | "energetic" => Some(TIER_ENHANCED_ITEM),
            "enderio:ender_item" | "ender_item" | "vibrant" => Some(TIER_ENDER_ITEM),
            _ => None,
        }
    }

    /// The tier `id` names, or [`CODEC_FALLBACK_TIER`] when it names none.
    ///
    /// The fallback applies **only when the tier data is absent or unknown**
    /// (a damaged or foreign save): it is upstream `ItemConduit.CODEC`'s
    /// pre-8.x fallback (`optionalFieldOf("transfer_rate", 4)`, ticks default
    /// 20), which the shipped jar data above overrides for every real tier.
    pub fn named_or_fallback(id: &str) -> Self {
        Self::named(id).unwrap_or(CODEC_FALLBACK_TIER)
    }
}

/// The basic item conduit, from `data/enderio/enderio/conduit/item.json`:
/// `"transfer_rate": 32`, no `ticks_per_cycle` (codec default 20).
pub const TIER_ITEM: ConduitTier = ConduitTier {
    id: "enderio:item",
    transfer_rate: 32,
    ticks_per_cycle: 20,
};

/// The enhanced (energetic-recipe) item conduit, from
/// `data/enderio/enderio/conduit/enhanced_item.json`: `"transfer_rate": 64`,
/// no `ticks_per_cycle` (codec default 20).
pub const TIER_ENHANCED_ITEM: ConduitTier = ConduitTier {
    id: "enderio:enhanced_item",
    transfer_rate: 64,
    ticks_per_cycle: 20,
};

/// The ender (vibrant-recipe) item conduit, from
/// `data/enderio/enderio/conduit/ender_item.json`: `"transfer_rate": 64`,
/// `"ticks_per_cycle": 10`.
pub const TIER_ENDER_ITEM: ConduitTier = ConduitTier {
    id: "enderio:ender_item",
    transfer_rate: 64,
    ticks_per_cycle: 10,
};

/// Every item-conduit tier the jar ships, in ascending order.
pub const TIERS: [ConduitTier; 3] = [TIER_ITEM, TIER_ENHANCED_ITEM, TIER_ENDER_ITEM];

/// Upstream `ItemConduit.CODEC`'s fallback for absent tier data: 4 items per
/// 20-tick cycle. Used only when a tier id is present but names no shipped
/// tier; a conduit with no tier data at all is the basic item conduit
/// ([`TIER_ITEM`]), which is what this port places.
pub const CODEC_FALLBACK_TIER: ConduitTier = ConduitTier {
    id: "",
    transfer_rate: 4,
    ticks_per_cycle: 20,
};

/// The codec fallback's transfer rate (see [`CODEC_FALLBACK_TIER`]).
pub const FALLBACK_SPEED: u32 = CODEC_FALLBACK_TIER.transfer_rate;

/// The codec fallback's cycle length (see [`CODEC_FALLBACK_TIER`]).
pub const FALLBACK_CYCLE_TICKS: u64 = CODEC_FALLBACK_TIER.ticks_per_cycle;

/// The tier a placed conduit item carries on its stack, read from the
/// `enderio:conduit` component's tier id text: absent component = the
/// basic item conduit (the only tier a plain stack names); a present id
/// names its tier, and an unknown id reads as the codec fallback — the
/// same absent/present split [`ConduitTier::named_or_fallback`] documents
/// for saved tier data.
pub fn tier_from_component(text: Option<&str>) -> ConduitTier {
    text.map_or(TIER_ITEM, ConduitTier::named_or_fallback)
}

/// Upstream `RedstoneControl` (`api/io/RedstoneControl`): how a side's own
/// redstone signal gates what it does. The item conduit applies it to
/// extraction (`ItemConduitConnectionConfig.canExtract`); its default is
/// [`RedstoneControl::NeverActive`], so a fresh conduit extracts nothing until
/// the player sets one of the other three on the side.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RedstoneControl {
    /// Acts whatever the signal is (upstream id 0).
    AlwaysActive,
    /// Acts only while the block beside it gives a signal (id 1).
    ActiveWithSignal,
    /// Acts only while there is no signal (id 2).
    ActiveWithoutSignal,
    /// Never acts (id 3, upstream's `ItemConduitConnectionConfig.DEFAULT`).
    #[default]
    NeverActive,
}

impl RedstoneControl {
    /// Whether a side with this control acts, given its block's signal.
    pub fn is_active(self, has_signal: bool) -> bool {
        match self {
            RedstoneControl::AlwaysActive => true,
            RedstoneControl::ActiveWithSignal => has_signal,
            RedstoneControl::ActiveWithoutSignal => !has_signal,
            RedstoneControl::NeverActive => false,
        }
    }

    /// Whether the mode reads the signal at all (upstream `isRedstoneSensitive`).
    pub fn is_sensitive(self) -> bool {
        matches!(
            self,
            RedstoneControl::ActiveWithSignal | RedstoneControl::ActiveWithoutSignal
        )
    }

    /// The mode's upstream id, as the block entity saves it.
    pub fn saved(self) -> i32 {
        match self {
            RedstoneControl::AlwaysActive => 0,
            RedstoneControl::ActiveWithSignal => 1,
            RedstoneControl::ActiveWithoutSignal => 2,
            RedstoneControl::NeverActive => 3,
        }
    }

    /// The mode an id names; a value outside 0..=3 falls back to
    /// [`RedstoneControl::NeverActive`], the fresh-conduit default (the same
    /// policy [`ConduitConfig::from_saved`] applies to a damaged mask).
    pub fn from_saved(id: i32) -> Self {
        match id {
            0 => RedstoneControl::AlwaysActive,
            1 => RedstoneControl::ActiveWithSignal,
            2 => RedstoneControl::ActiveWithoutSignal,
            _ => RedstoneControl::NeverActive,
        }
    }

    /// The upstream serialized name (`always_active`).
    pub fn name(self) -> &'static str {
        match self {
            RedstoneControl::AlwaysActive => "always_active",
            RedstoneControl::ActiveWithSignal => "active_with_signal",
            RedstoneControl::ActiveWithoutSignal => "active_without_signal",
            RedstoneControl::NeverActive => "never_active",
        }
    }

    /// The mode a name or short name sets: upstream's four serialized names,
    /// plus `always`, `with_signal`, `without_signal` and `never`.
    pub fn named(text: &str) -> Option<Self> {
        match text.to_lowercase().as_str() {
            "always_active" | "always" => Some(RedstoneControl::AlwaysActive),
            "active_with_signal" | "with_signal" => Some(RedstoneControl::ActiveWithSignal),
            "active_without_signal" | "without_signal" => {
                Some(RedstoneControl::ActiveWithoutSignal)
            }
            "never_active" | "never" => Some(RedstoneControl::NeverActive),
            _ => None,
        }
    }
}

/// One dye channel a conduit side extracts or inserts on: vanilla
/// `DyeColor`, whose sixteen values upstream's item conduit uses as its
/// per-side channels (`ItemConduitConnectionConfig` in upstream).
///
/// The order and ids are vanilla `DyeColor`'s (`WHITE` 0 … `BLACK` 15);
/// the serialized names are the lowercase enum names its codec writes.
/// Upstream's default is [`DyeChannel::Green`] for both directions
/// (`ItemConduitConnectionConfig.DEFAULT`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum DyeChannel {
    White,
    Orange,
    Magenta,
    LightBlue,
    Yellow,
    Lime,
    Pink,
    Gray,
    LightGray,
    Cyan,
    Purple,
    Blue,
    Brown,
    /// Upstream's `DEFAULT` channel for both insert and extract.
    #[default]
    Green,
    Red,
    Black,
}

/// Every dye channel, in vanilla `DyeColor` order.
pub const DYE_CHANNELS: [DyeChannel; 16] = [
    DyeChannel::White,
    DyeChannel::Orange,
    DyeChannel::Magenta,
    DyeChannel::LightBlue,
    DyeChannel::Yellow,
    DyeChannel::Lime,
    DyeChannel::Pink,
    DyeChannel::Gray,
    DyeChannel::LightGray,
    DyeChannel::Cyan,
    DyeChannel::Purple,
    DyeChannel::Blue,
    DyeChannel::Brown,
    DyeChannel::Green,
    DyeChannel::Red,
    DyeChannel::Black,
];

impl DyeChannel {
    /// The channel's vanilla id, as the block entity saves it.
    pub fn saved(self) -> i32 {
        match self {
            DyeChannel::White => 0,
            DyeChannel::Orange => 1,
            DyeChannel::Magenta => 2,
            DyeChannel::LightBlue => 3,
            DyeChannel::Yellow => 4,
            DyeChannel::Lime => 5,
            DyeChannel::Pink => 6,
            DyeChannel::Gray => 7,
            DyeChannel::LightGray => 8,
            DyeChannel::Cyan => 9,
            DyeChannel::Purple => 10,
            DyeChannel::Blue => 11,
            DyeChannel::Brown => 12,
            DyeChannel::Green => 13,
            DyeChannel::Red => 14,
            DyeChannel::Black => 15,
        }
    }

    /// The channel a saved id names; anything outside 0..=15 reads as
    /// [`DyeChannel::Green`], upstream's default channel.
    pub fn from_saved(id: i32) -> Self {
        match id {
            0 => DyeChannel::White,
            1 => DyeChannel::Orange,
            2 => DyeChannel::Magenta,
            3 => DyeChannel::LightBlue,
            4 => DyeChannel::Yellow,
            5 => DyeChannel::Lime,
            6 => DyeChannel::Pink,
            7 => DyeChannel::Gray,
            8 => DyeChannel::LightGray,
            9 => DyeChannel::Cyan,
            10 => DyeChannel::Purple,
            11 => DyeChannel::Blue,
            12 => DyeChannel::Brown,
            14 => DyeChannel::Red,
            15 => DyeChannel::Black,
            _ => DyeChannel::Green,
        }
    }

    /// The channel's serialized name: vanilla's lowercase enum name.
    pub fn name(self) -> &'static str {
        match self {
            DyeChannel::White => "white",
            DyeChannel::Orange => "orange",
            DyeChannel::Magenta => "magenta",
            DyeChannel::LightBlue => "light_blue",
            DyeChannel::Yellow => "yellow",
            DyeChannel::Lime => "lime",
            DyeChannel::Pink => "pink",
            DyeChannel::Gray => "gray",
            DyeChannel::LightGray => "light_gray",
            DyeChannel::Cyan => "cyan",
            DyeChannel::Purple => "purple",
            DyeChannel::Blue => "blue",
            DyeChannel::Brown => "brown",
            DyeChannel::Green => "green",
            DyeChannel::Red => "red",
            DyeChannel::Black => "black",
        }
    }

    /// The channel a name sets (its serialized name, any case).
    pub fn named(text: &str) -> Option<Self> {
        let lower = text.to_lowercase();
        DYE_CHANNELS
            .into_iter()
            .find(|channel| channel.name() == lower)
    }

    /// The channel's position in vanilla order: the index into a per-channel
    /// array (`redstone_channels`' sixteen signals).
    pub fn index(self) -> usize {
        self.saved() as usize
    }
}

/// Whether an extract side on `extract` may deliver to an insert side on
/// `insert`: upstream ticks a network per channel and only pairs sides
/// sharing one (`ItemConduitTicker.tickChannel` over
/// `network.allChannels()`; `ConduitNetworkImpl` links insert paths only
/// between matching extract/insert channels).
pub fn channels_match(extract: DyeChannel, insert: DyeChannel) -> bool {
    extract == insert
}

/// How many item ids one filter list holds at most: the largest upstream
/// filter menu's slot count (BIG / BIG_ADVANCED, 4 rows of 9;
/// `EnderItemFilterItem.Type` in upstream).
pub const MAX_FILTER_ITEMS: usize = 36;

/// Whether a filter list is an allow list or a deny list (upstream
/// `EnderItemFilter.isDenyList`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FilterMode {
    /// Only listed items pass (upstream `isDenyList = false`).
    #[default]
    Allow,
    /// Listed items are refused, everything else passes (`isDenyList = true`).
    Deny,
}

impl FilterMode {
    /// The mode's command name (`allow` / `deny`).
    pub fn name(self) -> &'static str {
        match self {
            FilterMode::Allow => "allow",
            FilterMode::Deny => "deny",
        }
    }

    /// The mode a name sets: `allow`/`whitelist` and `deny`/`blacklist`.
    pub fn named(text: &str) -> Option<Self> {
        match text.to_lowercase().as_str() {
            "allow" | "whitelist" => Some(FilterMode::Allow),
            "deny" | "blacklist" => Some(FilterMode::Deny),
            _ => None,
        }
    }

    /// The saved form: 0 for allow, 1 for deny.
    pub fn saved(self) -> i32 {
        match self {
            FilterMode::Allow => 0,
            FilterMode::Deny => 1,
        }
    }

    /// The mode a saved id names; anything but 1 reads as allow.
    pub fn from_saved(id: i32) -> Self {
        if id == 1 {
            FilterMode::Deny
        } else {
            FilterMode::Allow
        }
    }
}

/// One side's item filter: a mode and the item ids it lists (upstream
/// `EnderItemFilter`'s matches, reduced to ids by the command stand-in).
///
/// An empty list is no filter at all — upstream's ticker filters only when a
/// filter item sits in the node's slot, and this port has no filter items
/// (gap 2's screen), so an empty list is the absent filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemFilterList {
    mode: FilterMode,
    items: Vec<String>,
}

impl Default for ItemFilterList {
    fn default() -> Self {
        ItemFilterList::EMPTY
    }
}

impl ItemFilterList {
    /// No filter: an allow list with nothing in it.
    pub const EMPTY: ItemFilterList = ItemFilterList {
        mode: FilterMode::Allow,
        items: Vec::new(),
    };

    /// A list of `mode` over `items`: blanks dropped, duplicates dropped,
    /// capped at [`MAX_FILTER_ITEMS`].
    pub fn new(mode: FilterMode, items: Vec<String>) -> Self {
        let mut list = ItemFilterList {
            mode,
            items: Vec::new(),
        };
        for item in items {
            if !item.is_empty()
                && !list.items.contains(&item)
                && list.items.len() < MAX_FILTER_ITEMS
            {
                list.items.push(item);
            }
        }
        list
    }

    pub fn mode(&self) -> FilterMode {
        self.mode
    }

    pub fn items(&self) -> &[String] {
        &self.items
    }

    /// Whether this list filters anything: an empty list is no filter.
    pub fn is_active(&self) -> bool {
        !self.items.is_empty()
    }

    /// Whether `item_id` passes this filter. An empty list passes
    /// everything (the absent filter); an allow list passes only listed
    /// items; a deny list passes everything but listed items (upstream
    /// `EnderItemFilter.test` with item-identity matching).
    pub fn accepts(&self, item_id: &str) -> bool {
        if self.items.is_empty() {
            return true;
        }
        let listed = self.items.iter().any(|item| item == item_id);
        match self.mode {
            FilterMode::Allow => listed,
            FilterMode::Deny => !listed,
        }
    }

    /// This list with `item_id` added, or `None` when it already holds
    /// [`MAX_FILTER_ITEMS`] other items.
    pub fn with_item(&self, item_id: &str) -> Option<ItemFilterList> {
        if self.items.iter().any(|item| item == item_id) {
            return Some(self.clone());
        }
        if self.items.len() >= MAX_FILTER_ITEMS {
            return None;
        }
        let mut items = self.items.clone();
        items.push(item_id.to_string());
        Some(ItemFilterList {
            mode: self.mode,
            items,
        })
    }
}

/// Every face's connection bit, for [`connection_bits`]' `u8`.
const ALL_FACES: u8 = (1 << FACE_COUNT) - 1;

/// The face's unit vector, as `Direction.normal()` gives it.
pub const fn face_normal(face: Face) -> [i32; 3] {
    match face {
        DOWN => [0, -1, 0],
        UP => [0, 1, 0],
        NORTH => [0, 0, -1],
        SOUTH => [0, 0, 1],
        WEST => [-1, 0, 0],
        EAST => [1, 0, 0],
        _ => [0, 0, 0],
    }
}

/// The face a state property names (`down`..`east`), if it names one.
pub fn face_named(name: &str) -> Option<Face> {
    FACE_NAMES.iter().position(|known| *known == name)
}

/// The facade item this slice carries: upstream's basic `Conduit Facade`
/// (`enderio:conduit_facade`; the hardened and transparent variants are not
/// carried - they need the painting machine, gap 5).
pub const FACADE_ITEM: &str = "enderio:conduit_facade";

/// The block-state property that selects the facade plate on `face`
/// (`facade_down`..`facade_east`, beside the connection booleans). The state
/// space is the model's selector; the saved facade itself is in the block
/// entity, because a block state cannot name an arbitrary item.
pub fn facade_property(face: Face) -> String {
    format!("facade_{}", FACE_NAMES[face])
}

/// The face a clicked hit normal names, if it names one: the clicked side of
/// the block, as `BlockHit.face` gives it (`[0, 1, 0]` for the top).
pub fn face_towards(normal: [i32; 3]) -> Option<Face> {
    (0..FACE_COUNT).find(|face| face_normal(*face) == normal)
}

/// The Yeta Wrench, this slice's carried tool (`enderio:yeta_wrench`,
/// upstream `YetaWrenchItem`: `stacksTo(1)`, cycles a side config).
pub const YETA_WRENCH: &str = "enderio:yeta_wrench";

/// The conduit bundle item, upstream's `#enderio:hide_facades` tag's other
/// member (`EIOBlocks.CONDUIT_BUNDLE.asItem()`).
pub const CONDUIT_ITEM: &str = "enderio:conduit";

/// Whether holding `item_id` hides conduit facades: upstream's
/// `#enderio:hide_facades` tag holds the Yeta Wrench and the conduit item
/// (`FacadeUtil.areFacadesVisible` reads it from both hands). A hidden facade
/// is not returned by the break; the per-player plate hiding is a renderer
/// concern this port records as a gap.
pub fn hides_facades(item_id: &str) -> bool {
    item_id == YETA_WRENCH || item_id == CONDUIT_ITEM
}

/// Whether a drop of `item_id` is hidden from a break while facades are
/// hidden: exactly the facade item. The conduit and everything else drop.
pub fn drop_hidden(item_id: &str, hide_facades: bool) -> bool {
    hide_facades && item_id == FACADE_ITEM
}

/// The block-state property a waterloggable block carries: the one the pin's
/// engine derives a state's fluid from (a waterlogged state's fluid is water),
/// and upstream's `ConduitBundleBlock` is a `SimpleWaterloggedBlock` with it.
pub const WATERLOGGED: &str = "waterlogged";

/// What the fluid in a placement position is, reduced to what the
/// waterlogging rule reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementFluid {
    /// A source of water: the fluid a waterlogged state holds, as a source.
    WaterSource,
    /// Water that is not a source (flowing or falling).
    FlowingWater,
    /// No fluid, lava, or any other fluid.
    Other,
}

impl PlacementFluid {
    /// The fluid from the two facts a placement reads: whether it is the fluid
    /// a waterlogged state of the block holds (water), and whether it is a
    /// source.
    pub fn of(is_water: bool, source: bool) -> PlacementFluid {
        match (is_water, source) {
            (true, true) => PlacementFluid::WaterSource,
            (true, false) => PlacementFluid::FlowingWater,
            (false, _) => PlacementFluid::Other,
        }
    }

    /// Whether a block placed into it starts waterlogged: upstream's
    /// `ConduitBundleBlock.getStateForPlacement` sets `WATERLOGGED` when the
    /// position's fluid is `Fluids.WATER`, the water source - flowing water
    /// does not waterlog.
    pub fn waterlogs(self) -> bool {
        matches!(self, PlacementFluid::WaterSource)
    }
}

/// The `waterlogged` property value a placement into `fluid` takes.
pub fn waterlogged_value(fluid: PlacementFluid) -> &'static str {
    if fluid.waterlogs() { "true" } else { "false" }
}

/// Whether a conduit state holds water: its `waterlogged` property is true.
/// Upstream's `getFluidState` answers water exactly then, and vanilla's removal
/// leaves that fluid's block.
pub fn holds_water(waterlogged: Option<&str>) -> bool {
    waterlogged == Some("true")
}

/// What one Yeta Wrench click on a conduit face does. Upstream
/// `ConduitBundleBlockEntity.onWrenched` disables a connected neighbour and
/// forces a disabled one back on; a face with nothing to act on passes the
/// click to the block (which is how a facade or the screen still answers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrenchAction {
    /// Cut the face's connection (upstream `ConnectionStatus.DISABLED`).
    Disable,
    /// Take the player's disable back (upstream `tryConnectTo(..., true)`).
    Enable,
    /// Nothing to toggle on this face.
    Pass,
}

/// The wrench's action on `face`, from the saved configuration and the
/// face's drawn connection: a connected face is disabled, a disabled one is
/// enabled, anything else passes.
pub fn wrench_action(config: &ConduitConfig, face: Face, connected: bool) -> WrenchAction {
    if face >= FACE_COUNT {
        return WrenchAction::Pass;
    }
    if connected {
        WrenchAction::Disable
    } else if config.connection_disabled(face) {
        WrenchAction::Enable
    } else {
        WrenchAction::Pass
    }
}

/// `bits` without the faces the player disabled with the wrench: the drawn
/// connection state and the network ports both read this.
pub fn visible_connections(bits: u8, disabled: u8) -> u8 {
    bits & !disabled & ALL_FACES
}

/// What a face of a conduit reaches, read from the block beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbour {
    /// Air, or a block with no items.
    Nothing,
    /// Another conduit of the same type, which the network continues through.
    Conduit,
    /// A block with an item container reachable from the touching side.
    Inventory,
    /// A block with an energy handler reachable from the touching side
    /// (NeoForge's `Capabilities.Energy.BLOCK`).
    Energy,
    /// A block with a fluid handler reachable from the touching side
    /// (NeoForge's `Capabilities.Fluid.BLOCK`).
    Fluid,
    /// A plain non-air block: no item container, but something a redstone
    /// conduit may still connect to (at the pin there is no
    /// `canRedstoneConnectTo` query, so every non-air neighbour counts).
    Block,
}

/// Which conduit a position holds: the kinds differ in what their
/// connections reach and in the upstream defaults of their side configs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConduitKind {
    /// The item conduit: moves items between item containers.
    Item,
    /// The redstone conduit: carries redstone power between its sides.
    Redstone,
    /// The energy conduit: moves FE between energy handlers.
    Energy,
    /// The fluid conduit: moves fluids between fluid handlers.
    Fluid,
}

impl ConduitKind {
    /// The short name the saved bundle list and the commands use: upstream's
    /// conduit type names (`item`, `redstone`, `energy`, `fluid`).
    pub fn name(self) -> &'static str {
        match self {
            ConduitKind::Item => "item",
            ConduitKind::Redstone => "redstone",
            ConduitKind::Energy => "energy",
            ConduitKind::Fluid => "fluid",
        }
    }

    /// Parse a short name or a namespaced id (`item` or `enderio:item`); any
    /// other text is no conduit kind.
    pub fn named(text: &str) -> Option<ConduitKind> {
        let short = text.strip_prefix("enderio:").unwrap_or(text).to_lowercase();
        [
            ConduitKind::Item,
            ConduitKind::Redstone,
            ConduitKind::Energy,
            ConduitKind::Fluid,
        ]
        .into_iter()
        .find(|kind| kind.name() == short)
    }

    /// The channel a fresh side of this kind extracts on: upstream's
    /// defaults are [`DyeChannel::Green`] for the item conduit
    /// (`ItemConduitConnectionConfig.DEFAULT`) and [`DyeChannel::Red`] for
    /// the redstone one (`RedstoneConduitConnectionConfig.DEFAULT`).
    pub fn default_extract_channel(self) -> DyeChannel {
        match self {
            ConduitKind::Item => DyeChannel::Green,
            ConduitKind::Redstone => DyeChannel::Red,
            ConduitKind::Energy => DyeChannel::Red,
            // `FluidConduitConnectionConfig.DEFAULT` is green both ways.
            ConduitKind::Fluid => DyeChannel::Green,
        }
    }

    /// The channel a fresh side of this kind inserts on.
    pub fn default_insert_channel(self) -> DyeChannel {
        match self {
            ConduitKind::Item => DyeChannel::Green,
            ConduitKind::Redstone => DyeChannel::Green,
            ConduitKind::Energy => DyeChannel::Red,
            ConduitKind::Fluid => DyeChannel::Green,
        }
    }

    /// Whether a neighbour of this kind is a connection: the item conduit
    /// reaches conduits and item containers, the energy conduit conduits and
    /// energy handlers, the fluid conduit conduits and fluid handlers, the
    /// redstone conduit every non-air block (upstream's forced-connect
    /// fallback, since the pin has no `canRedstoneConnectTo`).
    pub fn connects(self, neighbour: Neighbour) -> bool {
        match self {
            ConduitKind::Item => matches!(neighbour, Neighbour::Conduit | Neighbour::Inventory),
            ConduitKind::Redstone => neighbour != Neighbour::Nothing,
            ConduitKind::Energy => matches!(neighbour, Neighbour::Conduit | Neighbour::Energy),
            ConduitKind::Fluid => matches!(neighbour, Neighbour::Conduit | Neighbour::Fluid),
        }
    }
}

/// The drawn connection state of a conduit of `kind`: a face connects where
/// the kind reaches.
pub fn connection_bits_for(kind: ConduitKind, neighbours: [Neighbour; FACE_COUNT]) -> u8 {
    neighbours
        .iter()
        .enumerate()
        .filter(|(_, neighbour)| kind.connects(**neighbour))
        .fold(0, |bits, (face, _)| bits | (1 << face))
}

/// The item conduit's drawn connection state: a face connects to another
/// conduit or to a container, as upstream's
/// `canConnectToConduit`/`canConnectToBlock` do.
pub fn connection_bits(neighbours: [Neighbour; FACE_COUNT]) -> u8 {
    connection_bits_for(ConduitKind::Item, neighbours)
}

/// Whether `face` is connected in a state from [`connection_bits`].
pub fn is_connected(bits: u8, face: Face) -> bool {
    face < FACE_COUNT && bits & (1 << face) != 0
}

/// Six empty (absent) filter lists, one per face.
fn empty_filters() -> [ItemFilterList; FACE_COUNT] {
    std::array::from_fn(|_| ItemFilterList::EMPTY)
}

/// The lowest priority a side may carry (upstream `withPriority`'s clamp).
pub const PRIORITY_MIN: i32 = -9999;

/// The highest priority a side may carry (upstream `withPriority`'s clamp).
pub const PRIORITY_MAX: i32 = 9999;

/// Upstream `ItemConduitConnectionConfig.withPriority` clamps every set into
/// `-9999..=9999`; a side's priority is the destination ordering of
/// `PriorityConnectionPathComparator` (higher first).
pub fn clamp_priority(priority: i32) -> i32 {
    priority.clamp(PRIORITY_MIN, PRIORITY_MAX)
}

/// Rows in the conduit screen's chest menu (the pin's `open_menu` rows).
pub const SCREEN_ROWS: u8 = 3;

/// Slots in the conduit screen: 9 per row, three rows.
pub const SCREEN_SLOTS: usize = 27;

/// The item a screen slot shows while its toggle is on.
pub const SCREEN_ON_ITEM: &str = "minecraft:lime_dye";

/// The item a screen slot shows while its toggle is off.
pub const SCREEN_OFF_ITEM: &str = "minecraft:gray_dye";

/// One boolean the conduit screen edits by clicking its slot: insert,
/// extract and self-feed per face, plus the global round-robin toggle.
/// Slot layout (face order down, up, north, south, west, east): insert
/// slots 0..=5, extract 6..=11, self-feed 12..=17, round robin 18;
/// slots 19.. stay empty. Multi-state values (redstone control, tier,
/// channels, priority, filters) are not screen slots in this slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenToggle {
    Insert(Face),
    Extract(Face),
    SelfFeed(Face),
    RoundRobin,
}

/// The toggle slot `slot` edits, or `None` for an empty slot.
pub fn screen_toggle_at(slot: usize) -> Option<ScreenToggle> {
    match slot {
        0..=5 => Some(ScreenToggle::Insert(slot)),
        6..=11 => Some(ScreenToggle::Extract(slot - 6)),
        12..=17 => Some(ScreenToggle::SelfFeed(slot - 12)),
        18 => Some(ScreenToggle::RoundRobin),
        _ => None,
    }
}

/// Whether `toggle` is on in `config`.
pub fn screen_toggle_is_on(config: &ConduitConfig, toggle: ScreenToggle) -> bool {
    match toggle {
        ScreenToggle::Insert(face) => config.insert(face),
        ScreenToggle::Extract(face) => config.extract(face),
        ScreenToggle::SelfFeed(face) => config.self_feed(face),
        ScreenToggle::RoundRobin => config.round_robin(),
    }
}

/// `config` with `toggle` flipped.
pub fn screen_toggle_flip(config: ConduitConfig, toggle: ScreenToggle) -> ConduitConfig {
    match toggle {
        ScreenToggle::Insert(face) => {
            let on = config.insert(face);
            config.with_insert(face, !on)
        }
        ScreenToggle::Extract(face) => {
            let on = config.extract(face);
            config.with_extract(face, !on)
        }
        ScreenToggle::SelfFeed(face) => {
            let on = config.self_feed(face);
            config.with_self_feed(face, !on)
        }
        ScreenToggle::RoundRobin => {
            let on = config.round_robin();
            config.with_round_robin(!on)
        }
    }
}

/// The item id slot `slot` shows for `config` (lime on, gray off), or
/// `None` for an empty slot.
pub fn screen_item(config: &ConduitConfig, slot: usize) -> Option<&'static str> {
    let toggle = screen_toggle_at(slot)?;
    Some(if screen_toggle_is_on(config, toggle) {
        SCREEN_ON_ITEM
    } else {
        SCREEN_OFF_ITEM
    })
}

/// A conduit's per-side configuration (upstream
/// `ItemConduitConnectionConfig`): which connected sides extract, which
/// insert, whether the extract sides round-robin their destinations, and which
/// redstone control gates each side's extraction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConduitConfig {
    /// One bit per face that may insert.
    insert: u8,
    /// One bit per face that may extract (the toggle; the redstone control
    /// decides whether an extracting side acts now).
    extract: u8,
    round_robin: bool,
    /// The redstone control of each face's extraction, in face order.
    extract_control: [RedstoneControl; FACE_COUNT],
    /// The conduit's tier: whose jar-data rate and cycle its extraction uses.
    tier: ConduitTier,
    /// Each face's extraction filter, in face order.
    extract_filters: [ItemFilterList; FACE_COUNT],
    /// Each face's insertion filter, in face order.
    insert_filters: [ItemFilterList; FACE_COUNT],
    /// The channel each face extracts on, in face order (default green).
    extract_channels: [DyeChannel; FACE_COUNT],
    /// The channel each face inserts on, in face order (default green).
    insert_channels: [DyeChannel; FACE_COUNT],
    /// Each face's priority, in face order (default 0; upstream clamps to
    /// `-9999..=9999`). One field per side, as upstream's config carries one:
    /// as an insert destination it orders the paths ending there.
    priorities: [i32; FACE_COUNT],
    /// One bit per face that may feed itself (upstream `isSelfFeed`,
    /// default off on every face).
    self_feed: u8,
    /// The facade item covering each face, in face order (none by default).
    /// Upstream keeps one facade provider per bundle; this port stores it per
    /// face - a recorded deviation, see `notes.md`.
    facades: [Option<String>; FACE_COUNT],
    /// One bit per face the player cut with the Yeta Wrench (upstream
    /// `ConnectionStatus.DISABLED`, which "should not automatically reconnect
    /// without Yeta Wrench"). Saved, so a disabled face stays disabled.
    disabled: u8,
}

impl Default for ConduitConfig {
    fn default() -> Self {
        ConduitConfig::new()
    }
}

impl ConduitConfig {
    /// Upstream's default: every side's extract toggle on, insert nowhere, no
    /// round robin, and extraction gated by
    /// [`RedstoneControl::NeverActive`] — so a fresh conduit moves nothing
    /// until a side's redstone control is set (`ItemConduitConnectionConfig`
    /// `canExtract`).
    pub fn new() -> Self {
        ConduitConfig {
            insert: 0,
            extract: ALL_FACES,
            round_robin: false,
            extract_control: [RedstoneControl::NeverActive; FACE_COUNT],
            // This port places the basic item conduit, so a fresh conduit is
            // `enderio:item` at its jar-data rate (32 per 20 ticks).
            tier: TIER_ITEM,
            extract_filters: empty_filters(),
            insert_filters: empty_filters(),
            extract_channels: [DyeChannel::Green; FACE_COUNT],
            insert_channels: [DyeChannel::Green; FACE_COUNT],
            priorities: [0; FACE_COUNT],
            self_feed: 0,
            facades: std::array::from_fn(|_| None),
            disabled: 0,
        }
    }

    /// A fresh conduit of `kind`, under that kind's upstream defaults. Item
    /// and redstone keep [`ConduitConfig::new`]'s shape (redstone's extract
    /// channel is red); the energy conduit defaults insert and extract on
    /// every side and always active, with red channels.
    pub fn for_kind(kind: ConduitKind) -> Self {
        let mut config = ConduitConfig::new();
        match kind {
            // `FluidConduitConnectionConfig.DEFAULT` is the base shape already:
            // insert off, extract on, never active, green channels, priority 0.
            ConduitKind::Item | ConduitKind::Fluid => {}
            ConduitKind::Redstone => {
                config.extract_channels = [DyeChannel::Red; FACE_COUNT];
            }
            // Upstream `EnergyConduitConnectionConfig.DEFAULT`: both directions
            // on every side, `ALWAYS_ACTIVE`, red channels, priority 0.
            ConduitKind::Energy => {
                config.insert = ALL_FACES;
                config.extract = ALL_FACES;
                config.extract_control = [RedstoneControl::AlwaysActive; FACE_COUNT];
                config.extract_channels = [DyeChannel::Red; FACE_COUNT];
                config.insert_channels = [DyeChannel::Red; FACE_COUNT];
            }
        }
        config
    }

    pub fn insert(&self, face: Face) -> bool {
        face < FACE_COUNT && self.insert & (1 << face) != 0
    }

    pub fn extract(&self, face: Face) -> bool {
        face < FACE_COUNT && self.extract & (1 << face) != 0
    }

    pub fn round_robin(&self) -> bool {
        self.round_robin
    }

    /// The conduit's tier: the per-cycle budget and cycle length its
    /// extracting sides use.
    pub fn tier(&self) -> ConduitTier {
        self.tier
    }

    /// The redstone control of `face`'s extraction.
    pub fn extract_control(&self, face: Face) -> RedstoneControl {
        if face < FACE_COUNT {
            self.extract_control[face]
        } else {
            RedstoneControl::NeverActive
        }
    }

    /// Whether `face` extracts now: its toggle is on **and** its redstone
    /// control is active for the block's signal.
    pub fn can_extract(&self, face: Face, has_signal: bool) -> bool {
        self.extract(face) && self.extract_control(face).is_active(has_signal)
    }

    pub fn with_insert(self, face: Face, on: bool) -> Self {
        ConduitConfig {
            insert: set(self.insert, face, on),
            ..self
        }
    }

    pub fn with_extract(self, face: Face, on: bool) -> Self {
        ConduitConfig {
            extract: set(self.extract, face, on),
            ..self
        }
    }

    pub fn with_round_robin(self, on: bool) -> Self {
        ConduitConfig {
            round_robin: on,
            ..self
        }
    }

    /// The conduit at another tier (its saved rate and cycle follow).
    pub fn with_tier(self, tier: ConduitTier) -> Self {
        ConduitConfig { tier, ..self }
    }

    /// `face`'s extraction under `control`.
    pub fn with_extract_control(mut self, face: Face, control: RedstoneControl) -> Self {
        if face < FACE_COUNT {
            self.extract_control[face] = control;
        }
        self
    }

    /// `face`'s extraction filter (empty = no filter).
    pub fn extract_filter(&self, face: Face) -> &ItemFilterList {
        static EMPTY: ItemFilterList = ItemFilterList::EMPTY;
        if face < FACE_COUNT {
            &self.extract_filters[face]
        } else {
            &EMPTY
        }
    }

    /// `face`'s insertion filter (empty = no filter).
    pub fn insert_filter(&self, face: Face) -> &ItemFilterList {
        static EMPTY: ItemFilterList = ItemFilterList::EMPTY;
        if face < FACE_COUNT {
            &self.insert_filters[face]
        } else {
            &EMPTY
        }
    }

    /// Whether `face`'s extraction filter passes `item_id`.
    pub fn accepts_extract(&self, face: Face, item_id: &str) -> bool {
        self.extract_filter(face).accepts(item_id)
    }

    /// Whether `face`'s insertion filter passes `item_id`.
    pub fn accepts_insert(&self, face: Face, item_id: &str) -> bool {
        self.insert_filter(face).accepts(item_id)
    }

    /// `face` extracting under `filter`.
    pub fn with_extract_filter(mut self, face: Face, filter: ItemFilterList) -> Self {
        if face < FACE_COUNT {
            self.extract_filters[face] = filter;
        }
        self
    }

    /// `face` inserting under `filter`.
    pub fn with_insert_filter(mut self, face: Face, filter: ItemFilterList) -> Self {
        if face < FACE_COUNT {
            self.insert_filters[face] = filter;
        }
        self
    }

    /// The channel `face` extracts on (green for a face past the six).
    pub fn extract_channel(&self, face: Face) -> DyeChannel {
        if face < FACE_COUNT {
            self.extract_channels[face]
        } else {
            DyeChannel::Green
        }
    }

    /// The channel `face` inserts on (green for a face past the six).
    pub fn insert_channel(&self, face: Face) -> DyeChannel {
        if face < FACE_COUNT {
            self.insert_channels[face]
        } else {
            DyeChannel::Green
        }
    }

    /// `face` extracting on `channel`.
    pub fn with_extract_channel(mut self, face: Face, channel: DyeChannel) -> Self {
        if face < FACE_COUNT {
            self.extract_channels[face] = channel;
        }
        self
    }

    /// `face` inserting on `channel`.
    pub fn with_insert_channel(mut self, face: Face, channel: DyeChannel) -> Self {
        if face < FACE_COUNT {
            self.insert_channels[face] = channel;
        }
        self
    }

    /// `face`'s priority (0 for a face past the six, upstream's default).
    pub fn priority(&self, face: Face) -> i32 {
        if face < FACE_COUNT {
            self.priorities[face]
        } else {
            0
        }
    }

    /// `face` at `priority`, clamped to upstream's `-9999..=9999`
    /// (`ItemConduitConnectionConfig.withPriority`).
    pub fn with_priority(mut self, face: Face, priority: i32) -> Self {
        if face < FACE_COUNT {
            self.priorities[face] = clamp_priority(priority);
        }
        self
    }

    /// Whether `face` may feed itself: its extract side may hand items to
    /// the insert side that is itself (upstream `isSelfFeed`, default off).
    pub fn self_feed(&self, face: Face) -> bool {
        face < FACE_COUNT && self.self_feed & (1 << face) != 0
    }

    /// `face` feeding itself under `on` (upstream `withIsSelfFeed`).
    pub fn with_self_feed(self, face: Face, on: bool) -> Self {
        ConduitConfig {
            self_feed: set(self.self_feed, face, on),
            ..self
        }
    }

    /// The facade covering `face`, if any: the item id saved there.
    pub fn facade(&self, face: Face) -> Option<&str> {
        if face < FACE_COUNT {
            self.facades[face].as_deref()
        } else {
            None
        }
    }

    /// Cover `face` with `facade` (or uncover it with `None`).
    pub fn with_facade(mut self, face: Face, facade: Option<String>) -> Self {
        if face < FACE_COUNT {
            self.facades[face] = facade;
        }
        self
    }

    /// Whether the player cut `face`'s connection with the Yeta Wrench
    /// (upstream `ConnectionStatus.DISABLED`).
    pub fn connection_disabled(&self, face: Face) -> bool {
        face < FACE_COUNT && self.disabled & (1 << face) != 0
    }

    /// `face`'s connection cut or restored.
    pub fn with_connection_disabled(self, face: Face, on: bool) -> Self {
        ConduitConfig {
            disabled: set(self.disabled, face, on),
            ..self
        }
    }

    /// The disabled faces as one bit per face.
    pub fn disabled_connections(&self) -> u8 {
        self.disabled
    }

    /// The configuration as the block entity saves it (upstream keeps each
    /// side's connection config in its node data).
    pub fn saved(&self) -> Saved {
        Saved {
            insert: i32::from(self.insert),
            extract: i32::from(self.extract),
            round_robin: self.round_robin,
            extract_control: std::array::from_fn(|face| self.extract_control[face].saved()),
            tier: self.tier.id.to_string(),
            extract_filters: std::array::from_fn(|face| saved_filter(&self.extract_filters[face])),
            insert_filters: std::array::from_fn(|face| saved_filter(&self.insert_filters[face])),
            extract_channels: std::array::from_fn(|face| self.extract_channels[face].saved()),
            insert_channels: std::array::from_fn(|face| self.insert_channels[face].saved()),
            priorities: std::array::from_fn(|face| self.priorities[face]),
            self_feed: i32::from(self.self_feed),
            facades: self.facades.clone(),
            disabled: i32::from(self.disabled),
        }
    }

    /// Restore [`ConduitConfig::saved`]'s shape. Bits past the six sides are dropped
    /// and an id outside 0..=3 reads as [`RedstoneControl::NeverActive`], so a
    /// damaged save behaves as a fresh conduit.
    pub fn from_saved(saved: Saved) -> Self {
        let mask = |value: i32, default: u8| {
            u8::try_from(value)
                .map(|value| value & ALL_FACES)
                .unwrap_or(default)
        };
        ConduitConfig {
            insert: mask(saved.insert, 0),
            extract: mask(saved.extract, ALL_FACES),
            round_robin: saved.round_robin,
            extract_control: std::array::from_fn(|face| {
                RedstoneControl::from_saved(saved.extract_control[face])
            }),
            // An id naming no shipped tier reads as the codec fallback
            // (4 per 20 ticks); an absent tier never reaches here, because
            // the glue reads a missing key as the basic item conduit.
            tier: ConduitTier::named_or_fallback(&saved.tier),
            extract_filters: std::array::from_fn(|face| {
                ItemFilterList::new(
                    filter_mode_of(&saved.extract_filters[face]),
                    saved.extract_filters[face].items.clone(),
                )
            }),
            insert_filters: std::array::from_fn(|face| {
                ItemFilterList::new(
                    filter_mode_of(&saved.insert_filters[face]),
                    saved.insert_filters[face].items.clone(),
                )
            }),
            extract_channels: std::array::from_fn(|face| {
                DyeChannel::from_saved(saved.extract_channels[face])
            }),
            insert_channels: std::array::from_fn(|face| {
                DyeChannel::from_saved(saved.insert_channels[face])
            }),
            // A damaged save reads clamped, the same range a set enforces.
            priorities: std::array::from_fn(|face| clamp_priority(saved.priorities[face])),
            self_feed: mask(saved.self_feed, 0),
            // An empty saved id is no facade, never an item named "".
            facades: std::array::from_fn(|face| {
                saved.facades[face].clone().filter(|id| !id.is_empty())
            }),
            disabled: mask(saved.disabled, 0),
        }
    }
}

/// The mode a saved filter's deny flag names.
fn filter_mode_of(saved: &SavedFilter) -> FilterMode {
    if saved.deny {
        FilterMode::Deny
    } else {
        FilterMode::Allow
    }
}

/// A filter list as the block entity saves it.
fn saved_filter(list: &ItemFilterList) -> SavedFilter {
    SavedFilter {
        deny: list.mode == FilterMode::Deny,
        items: list.items.clone(),
    }
}

/// A conduit's saved configuration: the two side masks and the round-robin
/// flag of slice 1, one redstone-control id per side, and the tier id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// The insert mask, one bit per face.
    pub insert: i32,
    /// The extract mask, one bit per face.
    pub extract: i32,
    pub round_robin: bool,
    /// The redstone-control ids of the six faces, in face order.
    pub extract_control: [i32; FACE_COUNT],
    /// The conduit tier's id (`enderio:item` and up); an unknown id reads as
    /// the codec fallback in [`ConduitConfig::from_saved`].
    pub tier: String,
    /// Each face's extraction filter, in face order.
    pub extract_filters: [SavedFilter; FACE_COUNT],
    /// Each face's insertion filter, in face order.
    pub insert_filters: [SavedFilter; FACE_COUNT],
    /// The saved extract-channel ids of the six faces, in face order.
    pub extract_channels: [i32; FACE_COUNT],
    /// The saved insert-channel ids of the six faces, in face order.
    pub insert_channels: [i32; FACE_COUNT],
    /// The saved priorities of the six faces, in face order.
    pub priorities: [i32; FACE_COUNT],
    /// The self-feed mask, one bit per face.
    pub self_feed: i32,
    /// The facade item covering each face, in face order (`None` = bare).
    pub facades: [Option<String>; FACE_COUNT],
    /// The faces the player disabled with the Yeta Wrench, one bit per face.
    pub disabled: i32,
}

/// A filter list as saved: its mode as a deny flag and its item ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedFilter {
    /// Whether the list is a deny list.
    pub deny: bool,
    /// The listed item ids.
    pub items: Vec<String>,
}

impl SavedFilter {
    /// An absent filter (allow, nothing listed).
    pub fn empty() -> Self {
        SavedFilter {
            deny: false,
            items: Vec::new(),
        }
    }
}

/// `mask` with `face`'s bit set or cleared.
const fn set(mask: u8, face: Face, on: bool) -> u8 {
    if face >= FACE_COUNT {
        return mask;
    }
    if on {
        mask | (1 << face)
    } else {
        mask & !(1 << face)
    }
}

/// One connected side of one conduit, with what its configuration allows
/// there. The glue pairs it with the conduit's position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port {
    pub face: Face,
    pub insert: bool,
    pub extract: bool,
    /// The channel this side extracts on.
    pub extract_channel: DyeChannel,
    /// The channel this side inserts on.
    pub insert_channel: DyeChannel,
    /// This side's priority (upstream's one per-side field).
    pub priority: i32,
    /// Whether this side may feed itself (upstream `isSelfFeed`).
    pub self_feed: bool,
}

/// Whether an extract side on `extract_self_feed` may deliver to a
/// destination that is itself (`same_endpoint`) or any other: upstream
/// skips the self path unless the extract connection's `isSelfFeed` is
/// on (`ItemConduitTicker`'s self-feed skip).
pub fn may_self_feed(extract_self_feed: bool, same_endpoint: bool) -> bool {
    extract_self_feed || !same_endpoint
}

/// The connected sides of a conduit, in face order, with their flags. `extract` is the side's
/// own toggle; the ticker asks [`ConduitConfig::can_extract`] with the conduit's signal to know whether
/// it extracts now, since the redstone control lives beside the toggle.
pub fn ports(bits: u8, config: &ConduitConfig) -> Vec<Port> {
    (0..FACE_COUNT)
        .filter(|&face| is_connected(bits, face))
        .map(|face| Port {
            face,
            insert: config.insert(face),
            extract: config.extract(face),
            extract_channel: config.extract_channel(face),
            insert_channel: config.insert_channel(face),
            priority: config.priority(face),
            self_feed: config.self_feed(face),
        })
        .collect()
}

/// The order an extract side tries the network's insert sides in, as indexes
/// into `ports`. Upstream orders the insert paths by the destination side's
/// priority, higher first (`PriorityConnectionPathComparator` over
/// `insertConnectionsFrom`), with ties keeping list order; without round
/// robin that priority order stands, and with it the list starts at
/// `cycle % len` of the sorted list, so one more destination is tried first
/// each cycle. Ports that may not insert are left out.
pub fn insert_order(ports: &[Port], cycle: u64, round_robin: bool) -> Vec<usize> {
    let mut order: Vec<usize> = ports
        .iter()
        .enumerate()
        .filter(|(_, port)| port.insert)
        .map(|(index, _)| index)
        .collect();
    order.sort_by(|&a, &b| ports[b].priority.cmp(&ports[a].priority));
    if round_robin && !order.is_empty() {
        let start = (cycle % order.len() as u64) as usize;
        order.rotate_left(start);
    }
    order
}

/// Whether this tick is a cycle tick for a `ticks_per_cycle`-long cycle.
/// `phase` spreads a level's networks over the cycle (upstream's `tickOffset`),
/// so they do not all act on the same tick. A zero-length cycle never ticks.
pub fn is_cycle(game_time: u64, phase: u64, ticks_per_cycle: u64) -> bool {
    ticks_per_cycle > 0
        && game_time
            .wrapping_add(phase)
            .is_multiple_of(ticks_per_cycle)
}

/// Whether this tick is a cycle tick for `tier`. `phase` spreads a level's
/// networks over the cycle (upstream's `tickOffset`), so they do not all move
/// items on the same tick; it is taken modulo the tier's own cycle length.
pub fn is_cycle_tick(game_time: u64, phase: u64, tier: ConduitTier) -> bool {
    is_cycle(game_time, phase, tier.ticks_per_cycle)
}

// ---------------------------------------------------------------------------
// The redstone conduit
// ---------------------------------------------------------------------------

/// How many dye channels a redstone network carries (vanilla's sixteen
/// colours; upstream keeps one signal per `DyeColor`).
pub const CHANNEL_COUNT: usize = 16;

// ---------------------------------------------------------------------------
// The energy conduit
// ---------------------------------------------------------------------------

/// The basic energy conduit's transfer rate, from the jar's
/// `data/enderio/enderio/conduit/energy.json` (`"transfer_rate": 8000`, FE
/// per tick).
pub const ENERGY_TRANSFER_RATE: u32 = 8000;

/// The basic capacitor bank's capacity in FE, from upstream's
/// `EnergyConfig.java` (`basic`, 500_000).
pub const BASIC_CAPACITOR_BANK_CAPACITY: u32 = 500_000;

/// How much FE or fluid one capability move may carry: the conduit's per-tick
/// (per-cycle) rate, capped by what the source holds and what the destination
/// has room for.
pub fn move_limit(rate: u32, available: u32, room: u32) -> u32 {
    rate.min(available).min(room)
}

/// One connected side of a capability-carrying conduit (energy or fluid), with
/// the flags its configuration gives it: whether it may pull from its
/// neighbour (extract) and push into it (insert), and the priority ordering
/// its insertion takes part in. Upstream keeps one config per conduit kind
/// (`EnergyConduitConnectionConfig`, `FluidConduitConnectionConfig`) with the
/// same four decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferPort {
    pub face: Face,
    /// Whether this side may pull from its neighbour (`isExtract`).
    pub extract: bool,
    /// Whether this side may push into its neighbour (`isInsert`).
    pub insert: bool,
    /// This side's priority: higher is a destination tried first.
    pub priority: i32,
}

/// The connected sides of a capability-carrying conduit, in face order, with
/// their configuration's flags.
pub fn transfer_ports(bits: u8, config: &ConduitConfig) -> Vec<TransferPort> {
    (0..FACE_COUNT)
        .filter(|&face| is_connected(bits, face))
        .map(|face| TransferPort {
            face,
            extract: config.extract(face),
            insert: config.insert(face),
            priority: config.priority(face),
        })
        .collect()
}

/// The FE (or mB) each insert destination is offered in one move, in
/// destination order: the extract side's rate, capped by what the source
/// holds, then each destination's room takes from what is left (upstream walks
/// its insert paths in order and stops when the rate is spent).
pub fn transfer_allocation(rate: u32, available: u32, rooms: &[u32]) -> Vec<u32> {
    let mut left = rate.min(available);
    rooms
        .iter()
        .map(|&room| {
            let take = left.min(room);
            left -= take;
            take
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The fluid conduit
// ---------------------------------------------------------------------------

/// The basic fluid conduit's transfer rate, from the jar's
/// `data/enderio/enderio/conduit/fluid.json` (`"transfer_rate": 200`,
/// millibuckets per tick; a bucket is 1000 mB).
pub const FLUID_TRANSFER_RATE: u32 = 200;

/// The fluid conduit type's tick rate: `EIOConduitTypes.FLUID` registers
/// `.ticker(FluidConduitTicker.INSTANCE, 5)`, so the ticker runs every five
/// game ticks.
pub const FLUID_TICKS_PER_CYCLE: u64 = 5;

/// One fluid ticker cycle's budget: the transfer rate times the tick rate
/// (`fluidRate = transferRatePerTick() * getTickRate(...)` in upstream's
/// `FluidConduitTicker`), 200 × 5 = 1000 mB.
pub const FLUID_TRANSFER_PER_CYCLE: u32 = FLUID_TRANSFER_RATE * FLUID_TICKS_PER_CYCLE as u32;

/// The basic fluid tank's capacity in mB: upstream
/// `FluidTankBlockEntity.Standard.CAPACITY` is 16 buckets
/// (`16 * FluidType.BUCKET_VOLUME`).
pub const FLUID_TANK_CAPACITY: u32 = 16_000;

/// One connected side of a redstone conduit, with the flags its
/// configuration gives it (upstream `RedstoneConduitConnectionConfig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedstonePort {
    pub face: Face,
    /// Whether this side takes a signal in (upstream `isExtract`).
    pub extract: bool,
    /// The channel this side takes its input on (upstream `extractChannel`).
    pub extract_channel: DyeChannel,
    /// Whether this side gives a signal out (upstream `isInsert`).
    pub insert: bool,
    /// The channel this side gives its output on (upstream `insertChannel`).
    pub insert_channel: DyeChannel,
    /// Whether the output is a strong (direct) signal too
    /// (upstream `isStrongOutputSignal`).
    pub strong: bool,
}

/// The per-channel signal a redstone network carries: the strongest signal
/// any extracting side read, per channel (upstream
/// `RedstoneConduitTicker.tickNetwork`: each extract connection's
/// `level.getSignal` raises its channel's value).
pub fn redstone_channels(reads: &[(DyeChannel, i32)]) -> [i32; CHANNEL_COUNT] {
    let mut signals = [0; CHANNEL_COUNT];
    for (channel, value) in reads {
        let slot = &mut signals[channel.index()];
        if *value > *slot {
            *slot = *value;
        }
    }
    signals
}

/// The weak and strong signal a redstone conduit provides per face: an
/// inserting side answers its insert channel's network signal, and the
/// strong (direct) array answers it only where the side's strong flag is on
/// (upstream `ConduitBundleBlock.getNetworkSignal`: `canInsert`, then the
/// insert channel, then `isStrongOutputSignal` for the direct query).
pub fn redstone_outputs(
    ports: &[RedstonePort],
    signals: &[i32; CHANNEL_COUNT],
) -> ([i32; FACE_COUNT], [i32; FACE_COUNT]) {
    let mut weak = [0; FACE_COUNT];
    let mut strong = [0; FACE_COUNT];
    for port in ports {
        if !port.insert || port.face >= FACE_COUNT {
            continue;
        }
        let signal = signals[port.insert_channel.index()];
        weak[port.face] = signal;
        if port.strong {
            strong[port.face] = signal;
        }
    }
    (weak, strong)
}

// ---------------------------------------------------------------------------
// The bundle: several conduit kinds in one block
// ---------------------------------------------------------------------------

/// The most conduit kinds one block can hold: this port has one conduit block
/// per type (upstream's bundle caps at nine conduits, `MAX_CONDUITS`).
pub const MAX_BUNDLE_CONDUITS: usize = 4;

/// One conduit held in a bundle: its kind and its own per-side configuration.
/// Upstream keeps one `Conduit` node per entry in `ConduitBundleBlockEntity`'s
/// `conduits` list, each with its own connection config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConduitEntry {
    /// Which conduit this is.
    pub kind: ConduitKind,
    /// Its per-side configuration, saved under the same keys as the host's.
    pub config: ConduitConfig,
}

/// The kinds a bundle holds, host first, each once: a duplicated or unknown
/// saved kind never reaches the tick paths.
pub fn bundle_kinds(entries: &[ConduitEntry]) -> Vec<ConduitKind> {
    let mut kinds = Vec::new();
    for entry in entries {
        if !kinds.contains(&entry.kind) {
            kinds.push(entry.kind);
        }
    }
    kinds
}

/// Whether the bundle holds `kind`.
pub fn bundle_holds(entries: &[ConduitEntry], kind: ConduitKind) -> bool {
    entries.iter().any(|entry| entry.kind == kind)
}

/// The configuration `kind` saves in the bundle.
pub fn entry_config(entries: &[ConduitEntry], kind: ConduitKind) -> Option<&ConduitConfig> {
    entries
        .iter()
        .find(|entry| entry.kind == kind)
        .map(|entry| &entry.config)
}

/// `entries` with `kind`'s configuration replaced, or the entry appended at the
/// end (upstream `addConduit`).
pub fn with_entry(
    mut entries: Vec<ConduitEntry>,
    kind: ConduitKind,
    config: ConduitConfig,
) -> Vec<ConduitEntry> {
    match entries.iter().position(|entry| entry.kind == kind) {
        Some(index) => entries[index].config = config,
        None => entries.push(ConduitEntry { kind, config }),
    }
    entries
}

/// `entries` without `kind`, the rest in their order (upstream `removeConduit`).
pub fn without_entry(entries: Vec<ConduitEntry>, kind: ConduitKind) -> Vec<ConduitEntry> {
    entries
        .into_iter()
        .filter(|entry| entry.kind != kind)
        .collect()
}

/// The conduit a sneak-wrench removes: the newest one added (the last saved),
/// or none when one is left. Upstream removes the conduit whose collision
/// shape was hit; the pin has one shape per block, so this port's documented
/// rule is newest-first. The remaining block is the host.
pub fn wrench_removal(entries: &[ConduitEntry]) -> Option<ConduitKind> {
    if entries.len() <= 1 {
        return None;
    }
    entries.last().map(|entry| entry.kind)
}

/// The bundle's drawn connection state: every face any conduit in it connects,
/// minus that conduit's own disabled faces. The block has one set of six
/// properties for all the conduits in it, and upstream draws each conduit's own
/// arms, so the union is what the one state can show.
pub fn bundle_connections(per_kind: &[(u8, u8)]) -> u8 {
    per_kind.iter().fold(0, |drawn, &(bits, disabled)| {
        drawn | visible_connections(bits, disabled)
    })
}

// ---------------------------------------------------------------------------
// The alloy smelter: the first machine
// ---------------------------------------------------------------------------

/// The alloy smelter's input slots (upstream
/// `AlloySmelterBlockEntity.INPUTS`, three slots).
pub const ALLOY_INPUT_SLOTS: usize = 3;

/// The alloy smelter's output slot, after the three inputs.
pub const ALLOY_OUTPUT_SLOT: usize = ALLOY_INPUT_SLOTS;

/// The machine's slots in container order: three inputs then the output. The
/// capacitor slot upstream's inventory layout adds is not ported (the capacitor
/// item is a later family), so the machine has no upgrades.
pub const ALLOY_SLOTS: usize = ALLOY_INPUT_SLOTS + 1;

/// Upstream `EnergyConfig.ALLOY_SMELTER_CAPACITY` (64,000 uI): the machine's
/// energy buffer, as the pin's `ModEnergyBuffer` reads its saved `energy`.
pub const ALLOY_SMELTER_CAPACITY: u32 = 64_000;

/// Upstream `EnergyConfig.ALLOY_SMELTER_USAGE` (20 uI per tick): what one
/// crafting tick draws from the buffer.
pub const ALLOY_SMELTER_USAGE: u32 = 20;

/// The recipe type the carried `data/enderio/recipe/alloy_smelting` files
/// declare (upstream `EIORecipes.ALLOY_SMELTING`).
pub const ALLOY_RECIPE_TYPE: &str = "enderio:alloy_smelting";

/// The saved compound key of the machine's energy buffer (the pin's
/// `ModEnergyBuffer` amount).
pub const ALLOY_ENERGY_KEY: &str = "energy";

/// The saved compound key of the FE consumed by the current craft.
pub const ALLOY_PROGRESS_KEY: &str = "progress";

/// The saved compound key of the recipe the progress belongs to.
pub const ALLOY_RECIPE_KEY: &str = "recipe";

/// One recipe input: the count it needs and the item ids it accepts (a tag is
/// expanded to its items when the recipe is read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlloyInput {
    pub count: u32,
    pub items: Vec<String>,
}

/// One alloy-smelting recipe, as the carried JSON files declare it: the total
/// FE one craft costs (upstream `MachineRecipe.getBaseEnergyCost`), the sized
/// inputs, and the output stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlloyRecipe {
    /// The recipe's file id (`enderio:alloy_smelting/red_dye`).
    pub id: String,
    /// Total FE one craft costs.
    pub energy: u32,
    pub inputs: Vec<AlloyInput>,
    /// The output item id.
    pub output: String,
    /// The output count.
    pub output_count: u32,
}

/// One occupied machine slot, by item id and count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineSlot {
    pub item: String,
    pub count: u32,
}

/// Which slot each recipe input matches, and how many it takes from it.
fn alloy_assignment(
    inputs: &[Option<MachineSlot>],
    recipe: &AlloyRecipe,
) -> Option<Vec<(usize, u32)>> {
    if recipe.inputs.is_empty() {
        return None;
    }
    let mut used = vec![false; inputs.len()];
    let mut plan = Vec::with_capacity(recipe.inputs.len());
    for wanted in &recipe.inputs {
        let found = inputs.iter().enumerate().position(|(index, slot)| {
            if used[index] {
                return false;
            }
            let Some(slot) = slot else {
                return false;
            };
            slot.count >= wanted.count && wanted.items.iter().any(|id| id == &slot.item)
        })?;
        used[found] = true;
        plan.push((found, wanted.count));
    }
    // Every slot the recipe does not use must be empty, as upstream's
    // `matches` requires a blank for each unexpected slot.
    if inputs
        .iter()
        .enumerate()
        .any(|(index, slot)| !used[index] && slot.is_some())
    {
        return None;
    }
    Some(plan)
}

/// Whether the input slots hold exactly the items a recipe wants, in any slot
/// order and with at least its counts (upstream `AlloySmeltingRecipe.matches`,
/// with the counts `SizedIngredient` checks).
pub fn alloy_matches(inputs: &[Option<MachineSlot>], recipe: &AlloyRecipe) -> bool {
    alloy_assignment(inputs, recipe).is_some()
}

/// Whether the output slot can take one craft's output: empty, or the same
/// item with room up to a full stack.
pub fn alloy_output_fits(output: Option<&MachineSlot>, recipe: &AlloyRecipe) -> bool {
    match output {
        None => true,
        Some(slot) => {
            slot.item == recipe.output && slot.count + recipe.output_count <= MACHINE_STACK_LIMIT
        }
    }
}

/// A full stack: the limit the output check applies (the carried alloy outputs
/// are all stackable materials).
pub const MACHINE_STACK_LIMIT: u32 = 64;

/// Take each recipe input's count from its matched slot (upstream
/// `AlloySmeltingMachineTask.consumeInputs`: one ingredient per slot).
pub fn alloy_consume(inputs: &mut [Option<MachineSlot>], recipe: &AlloyRecipe) {
    let Some(plan) = alloy_assignment(inputs, recipe) else {
        return;
    };
    for (index, count) in plan {
        let Some(slot) = inputs[index].as_mut() else {
            continue;
        };
        slot.count = slot.count.saturating_sub(count);
        let emptied = slot.count == 0;
        if emptied {
            inputs[index] = None;
        }
    }
}

/// One crafting tick's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MachineTick {
    /// FE consumed by the craft after this tick.
    pub progress: u32,
    /// The buffer after the tick.
    pub energy: u32,
    /// Whether this tick finished the craft (the inputs then make way for
    /// the output).
    pub made: bool,
}

/// One tick of a powered craft: consume up to `usage` FE from the buffer,
/// capped by what the recipe still needs (upstream `PoweredCraftingMachineTask`:
/// `makeProgress` drains the energy storage by the remaining progress, which
/// the machine's usage caps). Without energy nothing progresses. Shared by
/// every powered machine (the alloy smelter, the SAG mill).
pub fn machine_tick(progress: u32, energy: u32, recipe_energy: u32, usage: u32) -> MachineTick {
    let remaining = recipe_energy.saturating_sub(progress);
    let spent = usage.min(energy).min(remaining);
    let progress = progress + spent;
    MachineTick {
        progress,
        energy: energy - spent,
        made: recipe_energy > 0 && progress >= recipe_energy,
    }
}

/// The menu type the alloy smelter's block opens
/// (`data/enderio/horizon/menu/alloy_smelter.json`): the pin's mod menu type
/// `<id>:<name>`. Upstream `EIOMenus.ALLOY_SMELTER`.
pub const ALLOY_MENU: &str = "enderio:alloy_smelter";

/// The alloy smelter menu's data slots, in order: the FE the current craft
/// has consumed, then the recipe's total FE. The pin's menu data crosses as
/// 16-bit values (vanilla `ContainerData`), which every carried recipe fits
/// (the largest is 5,600 FE).
pub const ALLOY_DATA_PROGRESS: usize = 0;
pub const ALLOY_DATA_TOTAL: usize = 1;
pub const ALLOY_DATA_SLOTS: usize = 2;

/// The screen's size: upstream `AlloySmelterScreen` is 176 x 208 (a chest's
/// width, taller because the machine part sits above the player's inventory).
pub const ALLOY_SCREEN_WIDTH: f32 = 176.0;
pub const ALLOY_SCREEN_HEIGHT: f32 = 208.0;

/// The screen's player-inventory origin: upstream `addPlayerInventorySlots(8,
/// 126)`; the pin lays the hotbar out 58 below the first row.
pub const ALLOY_SCREEN_INVENTORY_X: f32 = 8.0;
pub const ALLOY_SCREEN_INVENTORY_Y: f32 = 126.0;

// The inventory (three main rows and the hotbar 58 below the first) and its
// nine columns stay inside the screen.
const _: () = assert!(ALLOY_SCREEN_INVENTORY_Y + 2.0 * 18.0 + 16.0 <= ALLOY_SCREEN_HEIGHT);
const _: () = assert!(ALLOY_SCREEN_INVENTORY_Y + 58.0 + 16.0 <= ALLOY_SCREEN_HEIGHT);
const _: () = assert!(ALLOY_SCREEN_INVENTORY_X + 9.0 * 18.0 <= ALLOY_SCREEN_WIDTH);

/// Each machine slot's screen position, in container order (inputs then
/// output): upstream `AlloySmelterMenu.addSlots` puts input 0 at (55, 38),
/// input 1 at (80, 28), input 2 at (104, 38) and the output at (80, 79). The
/// capacitor slot upstream adds at (8, 89) is not ported (no capacitor item).
pub const ALLOY_SCREEN_SLOTS: [[f32; 2]; ALLOY_SLOTS] =
    [[55.0, 38.0], [80.0, 28.0], [104.0, 38.0], [80.0, 79.0]];

/// The progress arrow's box on the screen, `[x, y, width, height]`: between
/// the two input columns and above the output slot. Upstream draws two
/// bottom-up `NewProgressWidget`s at (56, 56) and (104, 56); this subset draws
/// one horizontal arrow (a recorded deviation: no custom GUI texture).
pub const ALLOY_ARROW: [f32; 4] = [56.0, 48.0, 64.0, 8.0];

/// The arrow's filled fraction from the menu data: consumed FE over the
/// recipe's total. An unknown recipe (no total) is empty, and a finished or
/// over-drawn craft is full rather than past the arrow.
pub fn alloy_progress_fraction(progress: i32, total: i32) -> f32 {
    progress_fraction(progress, total)
}

/// The screen's slot list: every machine slot placed, none hidden (a hidden
/// slot would be missing from the server menu too, so shift-clicks skip it).
pub fn alloy_screen_layout() -> Vec<Option<[f32; 2]>> {
    ALLOY_SCREEN_SLOTS.iter().map(|&at| Some(at)).collect()
}

/// Write the menu's data slots into `data`, growing it to the declared count:
/// the consumed FE and the recipe's total, capped to the 16-bit wire. Answers
/// whether anything changed (so the tick only asks for a writeback when it did).
pub fn alloy_write_data(data: &mut Vec<i32>, progress: u32, total: u32) -> bool {
    write_menu_data(data, ALLOY_DATA_SLOTS, progress, total)
}

/// The horizontal facing a machine placed with this placer yaw gets: vanilla
/// `Direction.fromYRot` then its opposite (`MachineBlock.getStateForPlacement`:
/// `context.getHorizontalDirection().getOpposite()`). Yaw 0 faces south, 90
/// west, 180 north, 270 east.
pub fn machine_facing(yaw: f32) -> &'static str {
    match yaw.rem_euclid(360.0) {
        yaw if !(45.0..315.0).contains(&yaw) => "north",
        yaw if yaw < 135.0 => "east",
        yaw if yaw < 225.0 => "south",
        _ => "west",
    }
}

// ---------------------------------------------------------------------------
// The SAG mill: the second machine
// ---------------------------------------------------------------------------

/// The SAG mill's input slot (upstream `SagMillBlockEntity.INPUT`).
pub const SAG_INPUT_SLOT: usize = 0;

/// The SAG mill's four output slots (upstream `SagMillBlockEntity.OUTPUT`, a
/// `MultiSlotAccess` of four), in container order after the input.
pub const SAG_OUTPUT_FIRST: usize = 1;
pub const SAG_OUTPUT_SLOTS: usize = 4;

/// The SAG mill's grinding-ball slot: upstream `SagMillBlockEntity.GRINDING_BALL`,
/// the machine slot after the input and four outputs. The capacitor slot
/// upstream's inventory layout adds after it is not ported (no capacitor item).
pub const SAG_GRINDING_BALL_SLOT: usize = SAG_OUTPUT_FIRST + SAG_OUTPUT_SLOTS;

/// The machine's slots in container order: the input, four outputs and the
/// grinding-ball slot.
pub const SAG_SLOTS: usize = SAG_GRINDING_BALL_SLOT + 1;

/// Upstream `EnergyConfig.SAG_MILL_CAPACITY` (64,000 uI): the machine's energy
/// buffer, as the pin's `ModEnergyBuffer` reads its saved `energy`.
pub const SAG_MILL_CAPACITY: u32 = 64_000;

/// Upstream `EnergyConfig.SAG_MILL_USAGE` (20 uI per tick): what one crafting
/// tick draws from the buffer.
pub const SAG_MILL_USAGE: u32 = 20;

/// The recipe type the carried `data/enderio/recipe/sag_milling` files declare
/// (upstream `EIORecipes.SAG_MILLING`).
pub const SAG_RECIPE_TYPE: &str = "enderio:sag_milling";

/// The saved compound keys of the machine's buffer, the FE spent on the
/// current craft, the craft's effective FE total (its recipe's cost after the
/// grinding ball's power use) and the recipe that progress belongs to (the
/// alloy smelter's first three keys: both are `PoweredMachineBlockEntity`s).
pub const SAG_ENERGY_KEY: &str = "energy";
pub const SAG_PROGRESS_KEY: &str = "progress";
pub const SAG_TOTAL_KEY: &str = "total";
pub const SAG_RECIPE_KEY: &str = "recipe";

/// The grinding ball's saved keys in the machine's compound: the loaded ball's
/// item id and the FE it has worn (upstream's own key names, the first one's
/// typo included).
pub const SAG_BALL_KEY: &str = "GrindingBal";
pub const SAG_BALL_DAMAGE_KEY: &str = "GrindingBallDamage";

/// The menu type the SAG mill's block opens
/// (`data/enderio/horizon/menu/sag_mill.json`): the pin's mod menu type
/// `<id>:<name>`. Upstream `EIOMenus.SAG_MILL`.
pub const SAG_MENU: &str = "enderio:sag_mill";

/// The SAG mill menu's data slots, in order: the FE the current grind has
/// consumed, then the recipe's total FE. The pin's menu data crosses as
/// 16-bit values (vanilla `ContainerData`), which every carried recipe fits
/// (the carried sag recipes are 2,400 FE).
pub const SAG_DATA_PROGRESS: usize = 0;
pub const SAG_DATA_TOTAL: usize = 1;
pub const SAG_DATA_SLOTS: usize = 2;

/// The screen's size: upstream `SagMillScreen` is 176 x 208 (a chest's
/// width, taller because the machine part sits above the player's inventory).
pub const SAG_SCREEN_WIDTH: f32 = 176.0;
pub const SAG_SCREEN_HEIGHT: f32 = 208.0;

/// The screen's player-inventory origin: upstream `addPlayerInventorySlots(8,
/// 126)`; the pin lays the hotbar out 58 below the first row.
pub const SAG_SCREEN_INVENTORY_X: f32 = 8.0;
pub const SAG_SCREEN_INVENTORY_Y: f32 = 126.0;

// The inventory (three main rows and the hotbar 58 below the first) and its
// nine columns stay inside the screen.
const _: () = assert!(SAG_SCREEN_INVENTORY_Y + 2.0 * 18.0 + 16.0 <= SAG_SCREEN_HEIGHT);
const _: () = assert!(SAG_SCREEN_INVENTORY_Y + 58.0 + 16.0 <= SAG_SCREEN_HEIGHT);
const _: () = assert!(SAG_SCREEN_INVENTORY_X + 9.0 * 18.0 <= SAG_SCREEN_WIDTH);

/// Each machine slot's screen position, in container order (input, the four
/// outputs, the grinding ball): upstream `SagMillMenu.addSlots` puts the input
/// at (80, 28), the outputs at (49, 75), (70, 75), (91, 75) and (112, 75), and
/// the grinding-ball slot at (122, 39). The capacitor slot upstream adds at
/// (8, 89) is not ported (no capacitor item).
pub const SAG_SCREEN_SLOTS: [[f32; 2]; SAG_SLOTS] = [
    [80.0, 28.0],
    [49.0, 75.0],
    [70.0, 75.0],
    [91.0, 75.0],
    [112.0, 75.0],
    [122.0, 39.0],
];

/// The progress bar's box on the screen, `[x, y, width, height]`: upstream
/// `SagMillScreen` adds a top-down progress widget 16 x 24 at (80, 47); this
/// subset draws a vertical bar there (a recorded deviation: no custom GUI
/// texture).
pub const SAG_ARROW: [f32; 4] = [80.0, 47.0, 16.0, 24.0];

/// The bar's filled fraction from the menu data: consumed FE over the
/// recipe's total. An unknown recipe (no total) is empty, and a finished or
/// over-drawn craft is full rather than past the bar.
fn progress_fraction(progress: i32, total: i32) -> f32 {
    if total <= 0 {
        return 0.0;
    }
    (progress.max(0) as f32 / total as f32).clamp(0.0, 1.0)
}

/// The SAG mill's progress bar fraction from its menu data (consumed FE over
/// the recipe's total).
pub fn sag_progress_fraction(progress: i32, total: i32) -> f32 {
    progress_fraction(progress, total)
}

/// Write a machine menu's data slots into `data`, growing it to `slots`: the
/// consumed FE and the recipe's total, capped to the 16-bit wire. Answers
/// whether anything changed (so the tick only asks for a writeback when it
/// did).
fn write_menu_data(data: &mut Vec<i32>, slots: usize, progress: u32, total: u32) -> bool {
    let cap = i16::MAX as u32;
    let wanted = [progress.min(cap) as i32, total.min(cap) as i32];
    let mut changed = data.len() != slots;
    data.resize(slots, 0);
    for (slot, &value) in wanted.iter().take(slots).enumerate() {
        if data[slot] != value {
            data[slot] = value;
            changed = true;
        }
    }
    changed
}

/// The SAG mill's menu data (two slots: consumed FE, recipe total).
pub fn sag_write_data(data: &mut Vec<i32>, progress: u32, total: u32) -> bool {
    write_menu_data(data, SAG_DATA_SLOTS, progress, total)
}

/// The SAG mill screen's slot list: every machine slot placed, none hidden
/// (a hidden slot would be missing from the server menu too, so shift-clicks
/// skip it).
pub fn sag_screen_layout() -> Vec<Option<[f32; 2]>> {
    SAG_SCREEN_SLOTS.iter().map(|&at| Some(at)).collect()
}

/// One output of a SAG-milling recipe, as the carried JSON declares it: the
/// item it drops (a tag output resolves to this world's first member, `None`
/// when the tag names nothing), how many, and the chance it drops at (1.0 when
/// the file omits it).
#[derive(Debug, Clone, PartialEq)]
pub struct SagOutput {
    pub item: Option<String>,
    pub count: u32,
    pub chance: f32,
}

/// How a SAG recipe responds to a grinding ball, upstream
/// `SagMillingRecipe.BonusType`: the file's optional `bonus` field, the default
/// `multiply_output` when absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SagBonus {
    /// `none`: the ball neither multiplies the passes nor the chances (and is
    /// not claimed or worn by this recipe).
    None,
    /// `multiply_output` (the default): both the passes and the chances.
    #[default]
    MultiplyOutput,
    /// `chance_only`: the chances only, one pass.
    ChanceOnly,
}

impl SagBonus {
    /// The type a data file's `bonus` names; an absent or unknown name is
    /// upstream's default (its codec's `optionalFieldOf`).
    pub fn named(name: &str) -> Self {
        match name {
            "none" => Self::None,
            "chance_only" => Self::ChanceOnly,
            _ => Self::MultiplyOutput,
        }
    }

    /// Whether the ball's `output_multiplier` buys extra passes.
    pub fn multiplies(self) -> bool {
        self == Self::MultiplyOutput
    }

    /// Whether the ball's `bonus_multiplier` raises each output's chance.
    pub fn chances(self) -> bool {
        self != Self::None
    }

    /// Whether this recipe uses a grinding ball at all (claims and wears one).
    pub fn uses_ball(self) -> bool {
        self != Self::None
    }
}

/// One SAG-milling recipe, as the carried JSON files declare it: the single
/// input ingredient (expanded to the item ids it accepts), the total FE one
/// craft costs, the outputs it rolls and how a grinding ball applies.
#[derive(Debug, Clone, PartialEq)]
pub struct SagRecipe {
    /// The recipe's file id (`enderio:sag_milling/coal`).
    pub id: String,
    /// Total FE one craft costs (upstream `getBaseEnergyCost`).
    pub energy: u32,
    /// The item ids the input slot accepts (the ingredient's items).
    pub input: Vec<String>,
    pub outputs: Vec<SagOutput>,
    /// The `bonus` field's type (upstream `BonusType`).
    pub bonus: SagBonus,
}

impl SagRecipe {
    /// The recipe's input ids, deduplicated (the ingredient expansion).
    pub fn accepts(&self, item: &str) -> bool {
        self.input.iter().any(|id| id == item)
    }
}

/// Whether the input slot holds an item the recipe accepts (upstream
/// `SagMillingRecipe.matches`: the one ingredient tests the one input stack).
pub fn sag_matches(input: Option<&MachineSlot>, recipe: &SagRecipe) -> bool {
    let Some(slot) = input else {
        return false;
    };
    slot.count > 0 && recipe.accepts(&slot.item)
}

/// One craft's rolled outputs, upstream `SagMillingRecipe.craft`: the outer
/// loop runs `outputCount` times - the ball's `output_multiplier` when the
/// recipe's bonus multiplies, else one pass - and each present output drops
/// when a draw beats its chance times the ball's `bonus_multiplier` (when the
/// bonus rolls chances). `draw` is the level's random stream (each call one
/// `nextFloat`), so the roll is testable with a scripted sequence while the
/// game consumes the same draws in vanilla's order.
pub fn sag_craft(
    recipe: &SagRecipe,
    ball: Option<GrindingBall>,
    draw: &mut dyn FnMut() -> f32,
) -> Vec<(String, u32)> {
    // The identity is one pass and unmodified chances; `none` never reads the
    // ball, and a ball only multiplies what its bonus type allows.
    let mut passes = 1.0;
    let mut chance_mult = 1.0;
    if let Some(ball) = ball {
        if recipe.bonus.multiplies() {
            passes = ball.output_multiplier;
        }
        if recipe.bonus.chances() {
            chance_mult = ball.bonus_multiplier;
        }
    }
    let mut outputs: Vec<(String, u32)> = Vec::new();
    let mut output_count = passes;
    while output_count > 0.0 {
        // The outer gate consumes its draw even at 1.0, as upstream does.
        if draw() < output_count {
            for output in &recipe.outputs {
                let Some(item) = output.item.as_ref() else {
                    continue;
                };
                // Every present output consumes its draw, dropped or not.
                if draw() < output.chance * chance_mult {
                    match outputs.iter_mut().find(|(id, _)| id == item) {
                        Some((_, count)) => *count += output.count,
                        None => outputs.push((item.clone(), output.count)),
                    }
                }
            }
        }
        output_count -= 1.0;
    }
    outputs
}

/// The output slot an output stack can land in: the first empty one, or one
/// holding the same item with room to a full stack. `None` when all four are
/// full of other items - upstream's `placeOutputs` then refuses the craft and
/// the machine keeps working (and spending) until a slot frees.
pub fn sag_output_slot(outputs: &[Option<MachineSlot>], item: &str, count: u32) -> Option<usize> {
    outputs.iter().position(|slot| match slot {
        None => true,
        Some(slot) => slot.item == item && slot.count + count <= MACHINE_STACK_LIMIT,
    })
}

// ---------------------------------------------------------------------------
// The SAG mill's grinding ball
// ---------------------------------------------------------------------------

/// One grinding ball's data, upstream `GrindingBallData`: the item data map
/// the jar declares in `data/enderio/data_maps/item/grinding_ball.json`. Its
/// `output_multiplier` is how many outer passes a craft rolls, its
/// `bonus_multiplier` scales each output's chance, its `power_use` scales the
/// craft's FE cost and its `durability` is the FE it wears for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrindingBall {
    /// The item id the data is declared on.
    pub id: &'static str,
    pub output_multiplier: f32,
    pub bonus_multiplier: f32,
    pub power_use: f32,
    pub durability: u32,
}

/// One data-map entry, kept short so the table below reads as the jar's file.
const fn ball(
    id: &'static str,
    output_multiplier: f32,
    bonus_multiplier: f32,
    power_use: f32,
    durability: u32,
) -> GrindingBall {
    GrindingBall {
        id,
        output_multiplier,
        bonus_multiplier,
        power_use,
        durability,
    }
}

/// The jar's whole grinding-ball data map, by id: the eight Ender IO balls and
/// vanilla flint (whose entry the jar also declares).
pub const GRINDING_BALLS: [GrindingBall; 9] = [
    ball(
        "enderio:conductive_alloy_grinding_ball",
        1.35,
        1.0,
        1.0,
        40_000,
    ),
    ball("enderio:dark_steel_grinding_ball", 1.35, 2.0, 0.7, 125_000),
    ball("enderio:end_steel_grinding_ball", 1.4, 2.4, 0.7, 75_000),
    ball(
        "enderio:energetic_alloy_grinding_ball",
        1.6,
        1.1,
        1.1,
        80_000,
    ),
    ball(
        "enderio:pulsating_alloy_grinding_ball",
        1.0,
        1.85,
        1.0,
        100_000,
    ),
    ball(
        "enderio:redstone_alloy_grinding_ball",
        1.0,
        1.0,
        0.35,
        30_000,
    ),
    ball("enderio:soularium_grinding_ball", 1.2, 2.15, 0.9, 80_000),
    ball(
        "enderio:vibrant_alloy_grinding_ball",
        1.75,
        1.35,
        1.13,
        80_000,
    ),
    ball("minecraft:flint", 1.2, 1.25, 0.85, 24_000),
];

/// The grinding ball an item id declares, if any (upstream's data map lookup:
/// any item may carry the data - vanilla flint does).
pub fn grinding_ball(item: &str) -> Option<GrindingBall> {
    GRINDING_BALLS.iter().copied().find(|ball| ball.id == item)
}

/// The FE one craft costs with `ball` loaded: upstream
/// `SagMillingRecipe.getEnergyCost`, `(int) (energy * powerUse)`. The f32
/// product is truncated as Java's int cast truncates; the jar's factors land
/// exactly on the intended values (2,400 x 0.7 = 1,680).
pub fn sag_energy_cost(energy: u32, ball: Option<GrindingBall>) -> u32 {
    let power_use = ball.map_or(1.0, |ball| ball.power_use);
    (energy as f32 * power_use) as u32
}

/// A machine's loaded grinding ball and the FE it has worn: upstream
/// `SagMillBlockEntity.grindingBallData` and `grindingBallDamage`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallWear {
    pub ball: GrindingBall,
    /// FE worn so far, against the ball's `durability`.
    pub damage: u32,
}

impl BallWear {
    /// The share of the ball left, upstream `getGrindingBallDamage` (a fresh
    /// ball is 1.0, a used-up one 0.0).
    pub fn remaining_fraction(&self) -> f32 {
        if self.ball.durability == 0 {
            return 0.0;
        }
        1.0 - (self.damage as f32 / self.ball.durability as f32).clamp(0.0, 1.0)
    }

    /// Wear by one tick's spent FE (upstream `makeProgress`:
    /// `grindingBallDamage += energyConsumed`). Answers whether the ball is now
    /// used up: its data then reads as the identity, so the next craft may
    /// claim a new one.
    pub fn wear(&mut self, fe: u32) -> bool {
        self.damage = self.damage.saturating_add(fe);
        self.damage >= self.ball.durability
    }
}

/// A finished craft's effect on the ball slot: upstream `consumeInputs` claims
/// one ball from the slot when no ball is loaded (and the recipe uses one),
/// resetting its wear. Answers the loaded ball after the craft and the count
/// left in the slot.
pub fn claim_ball(
    slot_item: Option<&str>,
    slot_count: u32,
    loaded: Option<BallWear>,
) -> (Option<BallWear>, u32) {
    if loaded.is_some() || slot_count == 0 {
        return (loaded, slot_count);
    }
    let Some(ball) = slot_item.and_then(grinding_ball) else {
        return (None, slot_count);
    };
    (Some(BallWear { ball, damage: 0 }), slot_count - 1)
}

/// The grinding-ball line `/enderio info` prints for a machine: the loaded
/// ball, the FE it has worn against its durability and the FE it has left, or
/// `none`.
pub fn ball_line(loaded: Option<&BallWear>) -> String {
    match loaded {
        None => "Grinding ball: none".to_owned(),
        Some(wear) => {
            let left = wear.ball.durability.saturating_sub(wear.damage);
            format!(
                "Grinding ball: {} worn {}/{} ({left} FE left)",
                wear.ball.id, wear.damage, wear.ball.durability
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faces_follow_vanillas_direction_order() {
        assert_eq!(FACE_NAMES, ["down", "up", "north", "south", "west", "east"]);
        for (index, name) in FACE_NAMES.iter().enumerate() {
            assert_eq!(face_named(name), Some(index), "{name}");
        }
        assert_eq!(face_named("sideways"), None);
        assert_eq!(face_normal(NORTH), [0, 0, -1]);
        assert_eq!(face_normal(EAST), [1, 0, 0]);
        assert_eq!(face_normal(SOUTH), [0, 0, 1]);
    }

    #[test]
    fn the_default_config_extracts_from_every_side_and_inserts_nowhere() {
        let config = ConduitConfig::new();
        for face in 0..FACE_COUNT {
            assert!(config.extract(face), "face {face} extracts by default");
            assert!(!config.insert(face), "face {face} inserts only when set");
        }
        assert!(!config.round_robin());
    }

    #[test]
    fn config_toggles_one_side_and_keeps_the_others() {
        let config = ConduitConfig::new()
            .with_insert(NORTH, true)
            .with_extract(SOUTH, false)
            .with_round_robin(true);
        assert!(config.insert(NORTH));
        assert!(!config.extract(SOUTH));
        assert!(config.round_robin());
        assert!(!config.insert(UP));
        assert!(config.extract(UP));
    }

    #[test]
    fn config_round_trips_through_its_saved_masks() {
        let config = ConduitConfig::new()
            .with_insert(NORTH, true)
            .with_insert(EAST, true)
            .with_extract(DOWN, false)
            .with_round_robin(true);
        let saved = config.saved();
        assert_eq!(ConduitConfig::from_saved(saved), config);
        let never = [RedstoneControl::NeverActive.saved(); FACE_COUNT];
        assert_eq!(
            ConduitConfig::from_saved(Saved {
                insert: 0,
                extract: 0b11_1111,
                round_robin: false,
                extract_control: never,
                tier: TIER_ITEM.id.to_string(),
                extract_filters: std::array::from_fn(|_| SavedFilter::empty()),
                insert_filters: std::array::from_fn(|_| SavedFilter::empty()),
                extract_channels: [DyeChannel::Green.saved(); FACE_COUNT],
                insert_channels: [DyeChannel::Green.saved(); FACE_COUNT],
                priorities: [0; FACE_COUNT],
                self_feed: 0,
                facades: std::array::from_fn(|_| None),
                disabled: 0,
            }),
            ConduitConfig::new()
        );
        assert_eq!(
            ConduitConfig::from_saved(Saved {
                insert: -1,
                extract: -1,
                round_robin: false,
                extract_control: [9; FACE_COUNT],
                tier: TIER_ITEM.id.to_string(),
                extract_filters: std::array::from_fn(|_| SavedFilter::empty()),
                insert_filters: std::array::from_fn(|_| SavedFilter::empty()),
                extract_channels: [DyeChannel::Green.saved(); FACE_COUNT],
                insert_channels: [DyeChannel::Green.saved(); FACE_COUNT],
                priorities: [0; FACE_COUNT],
                self_feed: 0,
                facades: std::array::from_fn(|_| None),
                disabled: 0,
            }),
            ConduitConfig::new()
        );
    }

    #[test]
    fn a_fresh_conduit_extracts_nothing_until_its_redstone_control_is_set() {
        // Upstream's `ItemConduitConnectionConfig.DEFAULT` has the extract toggle
        // on and `RedstoneControl.NEVER_ACTIVE`, whose `canExtract` is false; the
        // gametest moves an item only after `ALWAYS_ACTIVE` is set.
        let fresh = ConduitConfig::new();
        for face in 0..FACE_COUNT {
            assert!(
                !fresh.can_extract(face, false) && !fresh.can_extract(face, true),
                "face {face} extracts on a fresh conduit"
            );
            assert!(
                fresh
                    .clone()
                    .with_extract_control(face, RedstoneControl::AlwaysActive)
                    .can_extract(face, false),
                "face {face} does not extract under AlwaysActive"
            );
        }
    }

    #[test]
    fn a_sides_redstone_control_gates_its_extraction() {
        let always = ConduitConfig::new().with_extract_control(EAST, RedstoneControl::AlwaysActive);
        let with =
            ConduitConfig::new().with_extract_control(EAST, RedstoneControl::ActiveWithSignal);
        let without =
            ConduitConfig::new().with_extract_control(EAST, RedstoneControl::ActiveWithoutSignal);
        let never = ConduitConfig::new().with_extract_control(EAST, RedstoneControl::NeverActive);

        assert!(always.can_extract(EAST, false) && always.can_extract(EAST, true));
        assert!(!with.can_extract(EAST, false) && with.can_extract(EAST, true));
        assert!(without.can_extract(EAST, false) && !without.can_extract(EAST, true));
        assert!(!never.can_extract(EAST, false) && !never.can_extract(EAST, true));
        // The control is per side: EAST's setting leaves WEST alone.
        assert!(!always.can_extract(WEST, true));
        assert!(!RedstoneControl::AlwaysActive.is_sensitive());
        assert!(RedstoneControl::ActiveWithSignal.is_sensitive());
        assert!(RedstoneControl::ActiveWithoutSignal.is_sensitive());
        assert!(!RedstoneControl::NeverActive.is_sensitive());
    }

    #[test]
    fn the_extract_toggle_still_wins_over_an_active_redstone_control() {
        let config = ConduitConfig::new()
            .with_extract(EAST, false)
            .with_extract_control(EAST, RedstoneControl::AlwaysActive);
        assert!(!config.extract(EAST), "the toggle is off");
        assert!(
            !config.can_extract(EAST, true),
            "an off side still extracts"
        );
        // A face past the six is never extractable and reads as the default.
        assert!(
            !ConduitConfig::new()
                .with_extract_control(FACE_COUNT, RedstoneControl::AlwaysActive)
                .can_extract(FACE_COUNT, true)
        );
        assert_eq!(
            ConduitConfig::new().extract_control(FACE_COUNT),
            RedstoneControl::NeverActive
        );
    }

    #[test]
    fn redstone_controls_keep_upstreams_ids_and_names() {
        let modes = [
            (0, RedstoneControl::AlwaysActive, "always_active"),
            (1, RedstoneControl::ActiveWithSignal, "active_with_signal"),
            (
                2,
                RedstoneControl::ActiveWithoutSignal,
                "active_without_signal",
            ),
            (3, RedstoneControl::NeverActive, "never_active"),
        ];
        for (id, control, name) in modes {
            assert_eq!(control.saved(), id);
            assert_eq!(control.name(), name);
            assert_eq!(RedstoneControl::from_saved(id), control);
            assert_eq!(RedstoneControl::named(name), Some(control));
        }
        for (name, control) in [
            ("always", RedstoneControl::AlwaysActive),
            ("with_signal", RedstoneControl::ActiveWithSignal),
            ("without_signal", RedstoneControl::ActiveWithoutSignal),
            ("never", RedstoneControl::NeverActive),
        ] {
            assert_eq!(RedstoneControl::named(name), Some(control), "{name}");
        }
        // A damaged id reads as the fresh default; an unknown word is no mode.
        assert_eq!(RedstoneControl::from_saved(4), RedstoneControl::NeverActive);
        assert_eq!(
            RedstoneControl::from_saved(-1),
            RedstoneControl::NeverActive
        );
        assert_eq!(RedstoneControl::named("sometimes"), None);
        assert_eq!(RedstoneControl::named(""), None);
    }

    #[test]
    fn the_per_side_redstone_controls_round_trip_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_extract_control(DOWN, RedstoneControl::AlwaysActive)
            .with_extract_control(UP, RedstoneControl::ActiveWithSignal)
            .with_extract_control(NORTH, RedstoneControl::ActiveWithoutSignal)
            .with_insert(SOUTH, true);
        let saved = config.saved();
        assert_eq!(saved.extract_control, [0, 1, 2, 3, 3, 3]);
        assert_eq!(ConduitConfig::from_saved(saved.clone()), config);
        // A damaged id reads as the fresh default rather than an arbitrary mode.
        let damaged = Saved {
            extract_control: [7, -2, 2, 3, 3, 3],
            ..saved
        };
        let restored = ConduitConfig::from_saved(damaged);
        assert_eq!(restored.extract_control(DOWN), RedstoneControl::NeverActive);
        assert_eq!(restored.extract_control(UP), RedstoneControl::NeverActive);
        assert_eq!(
            restored.extract_control(NORTH),
            RedstoneControl::ActiveWithoutSignal,
            "a valid id beside a damaged one still reads"
        );
    }

    #[test]
    fn a_face_connects_to_a_conduit_or_an_inventory_only() {
        let neighbours = [
            Neighbour::Inventory,
            Neighbour::Conduit,
            Neighbour::Nothing,
            Neighbour::Inventory,
            Neighbour::Nothing,
            Neighbour::Nothing,
        ];
        let bits = connection_bits(neighbours);
        assert!(is_connected(bits, DOWN));
        assert!(is_connected(bits, UP));
        assert!(!is_connected(bits, NORTH));
        assert!(is_connected(bits, SOUTH));
        assert!(!is_connected(bits, WEST));
        assert!(!is_connected(bits, EAST));
        assert_eq!(connection_bits([Neighbour::Nothing; FACE_COUNT]), 0);
    }

    #[test]
    fn a_redstone_conduit_connects_to_any_block_but_an_item_conduit_does_not() {
        let neighbours = [
            Neighbour::Conduit,
            Neighbour::Inventory,
            Neighbour::Block,
            Neighbour::Nothing,
            Neighbour::Block,
            Neighbour::Nothing,
        ];
        // The item conduit reaches conduits and containers, never a plain block.
        assert_eq!(
            connection_bits_for(ConduitKind::Item, neighbours),
            0b00_0011
        );
        // The redstone conduit reaches every non-air neighbour.
        assert_eq!(
            connection_bits_for(ConduitKind::Redstone, neighbours),
            0b01_0111
        );
        assert_eq!(
            connection_bits_for(ConduitKind::Redstone, [Neighbour::Nothing; FACE_COUNT]),
            0
        );
    }

    #[test]
    fn a_redstone_network_carries_the_strongest_input_per_channel() {
        let reads = [
            (DyeChannel::Red, 5),
            (DyeChannel::Red, 12),
            (DyeChannel::Green, 3),
        ];
        let signals = redstone_channels(&reads);
        assert_eq!(signals[DyeChannel::Red.index()], 12);
        assert_eq!(signals[DyeChannel::Green.index()], 3);
        assert_eq!(signals[DyeChannel::Blue.index()], 0);
        assert_eq!(redstone_channels(&[]), [0; CHANNEL_COUNT]);
    }

    #[test]
    fn only_insert_sides_output_and_on_their_insert_channel() {
        let mut signals = [0; CHANNEL_COUNT];
        signals[DyeChannel::Red.index()] = 12;
        let extract = RedstonePort {
            face: WEST,
            extract: true,
            extract_channel: DyeChannel::Red,
            insert: false,
            insert_channel: DyeChannel::Green,
            strong: false,
        };
        let insert_green = RedstonePort {
            face: EAST,
            extract: false,
            extract_channel: DyeChannel::Red,
            insert: true,
            insert_channel: DyeChannel::Green,
            strong: false,
        };
        let (weak, strong) = redstone_outputs(&[extract, insert_green], &signals);
        // The insert side answers its own insert channel (green), which carries
        // nothing; an extract side never outputs.
        assert_eq!(weak[EAST], 0);
        assert_eq!(weak[WEST], 0);
        assert_eq!(strong, [0; FACE_COUNT]);
        // Matching the channel delivers the network signal.
        let insert_red = RedstonePort {
            insert_channel: DyeChannel::Red,
            ..insert_green
        };
        let (weak, _) = redstone_outputs(&[insert_red], &signals);
        assert_eq!(weak[EAST], 12);
    }

    #[test]
    fn the_strong_flag_answers_the_direct_signal_only() {
        let mut signals = [0; CHANNEL_COUNT];
        signals[DyeChannel::Red.index()] = 9;
        let port = RedstonePort {
            face: EAST,
            extract: false,
            extract_channel: DyeChannel::Red,
            insert: true,
            insert_channel: DyeChannel::Red,
            strong: false,
        };
        let (weak, strong) = redstone_outputs(&[port], &signals);
        assert_eq!((weak[EAST], strong[EAST]), (9, 0));
        let (weak, strong) = redstone_outputs(
            &[RedstonePort {
                strong: true,
                ..port
            }],
            &signals,
        );
        assert_eq!((weak[EAST], strong[EAST]), (9, 9));
    }

    #[test]
    fn the_redstone_conduit_defaults_to_red_extract_and_green_insert() {
        assert_eq!(
            ConduitKind::Redstone.default_extract_channel(),
            DyeChannel::Red
        );
        assert_eq!(
            ConduitKind::Item.default_extract_channel(),
            DyeChannel::Green
        );
    }

    #[test]
    fn ports_are_the_connected_sides_with_their_flags() {
        let neighbours = [
            Neighbour::Inventory,
            Neighbour::Inventory,
            Neighbour::Nothing,
            Neighbour::Nothing,
            Neighbour::Nothing,
            Neighbour::Nothing,
        ];
        let bits = connection_bits(neighbours);
        let config = ConduitConfig::new()
            .with_insert(UP, true)
            .with_extract(DOWN, false);
        assert_eq!(
            ports(bits, &config),
            vec![
                Port {
                    face: DOWN,
                    insert: false,
                    extract: false,
                    extract_channel: DyeChannel::Green,
                    insert_channel: DyeChannel::Green,
                    priority: 0,
                    self_feed: false,
                },
                Port {
                    face: UP,
                    insert: true,
                    extract: true,
                    extract_channel: DyeChannel::Green,
                    insert_channel: DyeChannel::Green,
                    priority: 0,
                    self_feed: false,
                },
            ]
        );
    }

    fn inserts(faces: &[Face]) -> Vec<Port> {
        faces
            .iter()
            .map(|&face| Port {
                face,
                insert: true,
                extract: false,
                extract_channel: DyeChannel::Green,
                insert_channel: DyeChannel::Green,
                priority: 0,
                self_feed: false,
            })
            .collect()
    }

    fn inserts_with_priorities(faces: &[Face], priorities: &[i32]) -> Vec<Port> {
        let mut ports = inserts(faces);
        for (port, priority) in ports.iter_mut().zip(priorities) {
            port.priority = *priority;
        }
        ports
    }

    #[test]
    fn insert_order_takes_the_first_insert_when_round_robin_is_off() {
        let ports = inserts(&[NORTH, SOUTH]);
        assert_eq!(insert_order(&ports, 0, false), vec![0, 1]);
        assert_eq!(insert_order(&ports, 7, false), vec![0, 1]);
        // A connected side that only extracts is not a destination.
        let mixed = [
            Port {
                face: NORTH,
                insert: false,
                extract: true,
                extract_channel: DyeChannel::Green,
                insert_channel: DyeChannel::Green,
                priority: 0,
                self_feed: false,
            },
            Port {
                face: SOUTH,
                insert: true,
                extract: false,
                extract_channel: DyeChannel::Green,
                insert_channel: DyeChannel::Green,
                priority: 0,
                self_feed: false,
            },
        ];
        assert_eq!(insert_order(&mixed, 0, false), vec![1]);
    }

    #[test]
    fn round_robin_rotates_one_insert_per_cycle() {
        let ports = inserts(&[NORTH, SOUTH, EAST]);
        assert_eq!(insert_order(&ports, 0, true), vec![0, 1, 2]);
        assert_eq!(insert_order(&ports, 1, true), vec![1, 2, 0]);
        assert_eq!(insert_order(&ports, 2, true), vec![2, 0, 1]);
        assert_eq!(insert_order(&ports, 3, true), vec![0, 1, 2]);
        assert!(insert_order(&[], 5, true).is_empty());
    }

    #[test]
    fn priorities_default_to_zero_and_clamp_to_upstreams_range() {
        // Upstream DEFAULT priority is 0 and withPriority clamps to
        // -9999..=9999 (ItemConduitConnectionConfig.java:26-27,134-137).
        let fresh = ConduitConfig::new();
        for face in 0..FACE_COUNT {
            assert_eq!(fresh.priority(face), 0, "face {face}");
        }
        assert_eq!(fresh.clone().with_priority(WEST, 10).priority(WEST), 10);
        assert_eq!(
            fresh.clone().with_priority(WEST, 20_000).priority(WEST),
            9999
        );
        assert_eq!(
            fresh.clone().with_priority(WEST, -20_000).priority(WEST),
            -9999
        );
        assert_eq!(fresh.priority(FACE_COUNT), 0, "a face past the six reads 0");
        assert_eq!(
            fresh.clone().with_priority(FACE_COUNT, 5).priority(WEST),
            0,
            "an out-of-range face set is a no-op"
        );
        assert_eq!(PRIORITY_MIN, -9999);
        assert_eq!(PRIORITY_MAX, 9999);
        assert_eq!(clamp_priority(0), 0);
    }

    #[test]
    fn insert_order_puts_the_highest_priority_destination_first() {
        // Upstream's PriorityConnectionPathComparator orders the insert
        // paths ending at a destination by that side's priority, higher
        // first (gametest itemConduitManualPriority: the withPriority(2)
        // insert container takes the item ahead of the closer one).
        let ports = inserts_with_priorities(&[NORTH, SOUTH, EAST], &[0, 10, -5]);
        assert_eq!(
            insert_order(&ports, 0, false),
            vec![1, 0, 2],
            "south (10) before north (0) before east (-5), whatever the face order"
        );
        // Equal priorities keep list order (the both-zero control).
        let level = inserts_with_priorities(&[NORTH, SOUTH], &[0, 0]);
        assert_eq!(insert_order(&level, 0, false), vec![0, 1]);
        let tied = inserts_with_priorities(&[NORTH, SOUTH, EAST], &[7, 7, 7]);
        assert_eq!(insert_order(&tied, 4, false), vec![0, 1, 2]);
    }

    #[test]
    fn round_robin_rotates_the_priority_sorted_order() {
        // Upstream rotates its already priority-sorted insertPaths list, so
        // the rotation starts from the highest priority each cycle.
        let ports = inserts_with_priorities(&[NORTH, SOUTH, EAST], &[0, 10, 5]);
        assert_eq!(insert_order(&ports, 0, true), vec![1, 2, 0]);
        assert_eq!(insert_order(&ports, 1, true), vec![2, 0, 1]);
        assert_eq!(insert_order(&ports, 2, true), vec![0, 1, 2]);
    }

    #[test]
    fn priorities_round_trip_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_priority(WEST, 10)
            .with_priority(EAST, -3)
            .with_priority(DOWN, 9999);
        let saved = config.saved();
        // Face order down,up,north,south,west,east.
        assert_eq!(saved.priorities, [9999, 0, 0, 0, 10, -3]);
        assert_eq!(ConduitConfig::from_saved(saved.clone()), config);
        // A damaged saved value reads clamped, beside valid ones.
        let damaged = Saved {
            priorities: [20_000, 0, 0, 0, 10, -3],
            ..saved
        };
        assert_eq!(
            ConduitConfig::from_saved(damaged).priority(DOWN),
            9999,
            "a damaged priority clamps like a set does"
        );
    }

    #[test]
    fn self_feed_defaults_off_on_every_face() {
        // Upstream DEFAULT isSelfFeed false
        // (ItemConduitConnectionConfig.java:25-26).
        let fresh = ConduitConfig::new();
        for face in 0..FACE_COUNT {
            assert!(!fresh.self_feed(face), "face {face} self-feeds by default");
        }
        assert!(
            !fresh.self_feed(FACE_COUNT),
            "a face past the six reads off"
        );
    }

    #[test]
    fn self_feed_is_per_face_and_carried_by_ports() {
        let config = ConduitConfig::new().with_self_feed(WEST, true);
        assert!(config.self_feed(WEST), "west self-feeds");
        for face in [DOWN, UP, NORTH, SOUTH, EAST] {
            assert!(!config.self_feed(face), "face {face} stays off");
        }
        let out_of_range = config.clone().with_self_feed(FACE_COUNT, true);
        assert!(
            out_of_range.self_feed(WEST),
            "an out-of-range set keeps west"
        );
        assert!(
            !out_of_range.self_feed(EAST),
            "an out-of-range face set sets nothing"
        );
        // The flag rides the Port the ticker reads, per face.
        let neighbours = [
            Neighbour::Nothing,
            Neighbour::Nothing,
            Neighbour::Nothing,
            Neighbour::Nothing,
            Neighbour::Inventory,
            Neighbour::Inventory,
        ];
        let carried = ports(connection_bits(neighbours), &config);
        assert_eq!(carried.len(), 2);
        assert!(carried[0].self_feed, "west port carries its flag");
        assert!(!carried[1].self_feed, "east port keeps its own (off) flag");
    }

    #[test]
    fn may_self_feed_gates_only_the_self_path() {
        // Upstream's skip (ItemConduitTicker.java:123-127): off skips only
        // the path that is the extract connection itself.
        assert!(!may_self_feed(false, true), "off must skip the self path");
        assert!(may_self_feed(true, true), "on may take the self path");
        assert!(may_self_feed(false, false), "off still feeds other sides");
        assert!(may_self_feed(true, false), "on still feeds other sides");
    }

    #[test]
    fn self_feed_round_trips_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_self_feed(WEST, true)
            .with_self_feed(DOWN, true);
        let saved = config.saved();
        // Face order down,up,north,south,west,east: down (1) + west (16).
        assert_eq!(saved.self_feed, 0b01_0001);
        assert_eq!(ConduitConfig::from_saved(saved.clone()), config);
        // A damaged mask reads as the default (all off), like a fresh conduit.
        let damaged = Saved {
            self_feed: -1,
            ..saved
        };
        let restored = ConduitConfig::from_saved(damaged);
        for face in 0..FACE_COUNT {
            assert!(!restored.self_feed(face), "face {face} reads off");
        }
    }

    #[test]
    fn the_screen_slots_name_each_faces_insert_extract_and_self_feed() {
        assert_eq!(SCREEN_ROWS, 3);
        assert_eq!(SCREEN_SLOTS, 27);
        for face in 0..FACE_COUNT {
            assert_eq!(
                screen_toggle_at(face),
                Some(ScreenToggle::Insert(face)),
                "insert slot {face}"
            );
            assert_eq!(
                screen_toggle_at(6 + face),
                Some(ScreenToggle::Extract(face)),
                "extract slot {}",
                6 + face
            );
            assert_eq!(
                screen_toggle_at(12 + face),
                Some(ScreenToggle::SelfFeed(face)),
                "self-feed slot {}",
                12 + face
            );
        }
        assert_eq!(screen_toggle_at(18), Some(ScreenToggle::RoundRobin));
        for slot in 19..SCREEN_SLOTS {
            assert_eq!(screen_toggle_at(slot), None, "slot {slot} is empty");
        }
        assert_eq!(screen_toggle_at(SCREEN_SLOTS), None);
    }

    #[test]
    fn the_screen_reads_and_flips_each_toggle_independently() {
        let fresh = ConduitConfig::new();
        // Defaults: extract on everywhere, insert/self-feed/round off.
        assert!(screen_toggle_is_on(&fresh, ScreenToggle::Extract(EAST)));
        assert!(!screen_toggle_is_on(&fresh, ScreenToggle::Insert(EAST)));
        assert!(!screen_toggle_is_on(&fresh, ScreenToggle::SelfFeed(WEST)));
        assert!(!screen_toggle_is_on(&fresh, ScreenToggle::RoundRobin));
        // Flipping east insert touches only that bit, and flips back.
        let on = screen_toggle_flip(fresh.clone(), ScreenToggle::Insert(EAST));
        assert!(on.insert(EAST) && !on.insert(WEST), "only east inserts");
        assert_eq!(
            screen_toggle_flip(on.clone(), ScreenToggle::Insert(EAST)),
            fresh
        );
        // West self-feed and the global round robin flip independently.
        let fed = screen_toggle_flip(fresh.clone(), ScreenToggle::SelfFeed(WEST));
        assert!(fed.self_feed(WEST) && !fed.self_feed(EAST));
        let round = screen_toggle_flip(fresh.clone(), ScreenToggle::RoundRobin);
        assert!(round.round_robin());
        // A flipped config still round-trips its saved shape.
        let saved = on.saved();
        assert!(ConduitConfig::from_saved(saved).insert(EAST));
    }

    #[test]
    fn the_screen_shows_lime_for_on_gray_for_off_and_nothing_for_empty() {
        let config = ConduitConfig::new().with_insert(EAST, true);
        assert_eq!(screen_item(&config, EAST), Some(SCREEN_ON_ITEM));
        assert_eq!(screen_item(&config, WEST), Some(SCREEN_OFF_ITEM));
        assert_eq!(screen_item(&config, 6 + WEST), Some(SCREEN_ON_ITEM));
        assert_eq!(screen_item(&config, 12 + WEST), Some(SCREEN_OFF_ITEM));
        assert_eq!(screen_item(&config, 18), Some(SCREEN_OFF_ITEM));
        assert_eq!(screen_item(&config, 19), None);
        assert_eq!(SCREEN_ON_ITEM, "minecraft:lime_dye");
        assert_eq!(SCREEN_OFF_ITEM, "minecraft:gray_dye");
    }

    #[test]
    fn the_placed_tier_comes_from_the_stack_component() {
        // Absent component: the basic item conduit a plain stack places.
        assert_eq!(tier_from_component(None), TIER_ITEM);
        // The recipe components name their tiers (jar recipe results).
        assert_eq!(
            tier_from_component(Some("enderio:enhanced_item")),
            TIER_ENHANCED_ITEM
        );
        assert_eq!(TIER_ENHANCED_ITEM.transfer_rate, 64);
        assert_eq!(TIER_ENHANCED_ITEM.ticks_per_cycle, 20);
        assert_eq!(
            tier_from_component(Some("enderio:ender_item")),
            TIER_ENDER_ITEM
        );
        assert_eq!(
            tier_from_component(Some("enderio:item")),
            TIER_ITEM,
            "the basic recipe's component is the basic tier"
        );
        // A present-but-unknown id is the codec fallback, not basic.
        assert_eq!(
            tier_from_component(Some("enderio:fluid")),
            CODEC_FALLBACK_TIER
        );
    }

    #[test]
    fn a_network_cycles_once_every_tier_cycle_length() {
        // Basic and enhanced conduits cycle every 20 ticks (their data files
        // carry no `ticks_per_cycle`, so the codec default stands); the ender
        // conduit cycles every 10 (`ender_item.json` `"ticks_per_cycle": 10`).
        assert!(is_cycle_tick(0, 0, TIER_ITEM));
        assert!(!is_cycle_tick(1, 0, TIER_ITEM));
        assert!(is_cycle_tick(20, 0, TIER_ITEM));
        assert!(is_cycle_tick(19, 1, TIER_ITEM));
        assert!(!is_cycle_tick(20, 1, TIER_ITEM));
        assert!(is_cycle_tick(10, 0, TIER_ENDER_ITEM));
        assert!(is_cycle_tick(20, 0, TIER_ENDER_ITEM));
        assert!(!is_cycle_tick(15, 0, TIER_ENDER_ITEM));
        assert!(is_cycle_tick(9, 1, TIER_ENDER_ITEM));
    }

    #[test]
    fn the_tier_table_is_the_jars_shipped_conduit_data() {
        // Measured from `enderio-8.2.12-beta.jar` (2026-12-11):
        // `data/enderio/enderio/conduit/item.json` -> 32, ticks absent (20);
        // `enhanced_item.json` -> 64, ticks absent (20);
        // `ender_item.json` -> 64 @ 10. No other item tier ships.
        assert_eq!(
            TIERS,
            [
                ConduitTier {
                    id: "enderio:item",
                    transfer_rate: 32,
                    ticks_per_cycle: 20,
                },
                ConduitTier {
                    id: "enderio:enhanced_item",
                    transfer_rate: 64,
                    ticks_per_cycle: 20,
                },
                ConduitTier {
                    id: "enderio:ender_item",
                    transfer_rate: 64,
                    ticks_per_cycle: 10,
                },
            ]
        );
        // The codec fallback is for absent data only: 4 per 20 ticks.
        assert_eq!(CODEC_FALLBACK_TIER.transfer_rate, 4);
        assert_eq!(CODEC_FALLBACK_TIER.ticks_per_cycle, 20);
        assert_eq!(FALLBACK_SPEED, 4);
        assert_eq!(FALLBACK_CYCLE_TICKS, 20);
    }

    #[test]
    fn tier_names_resolve_and_unknown_data_takes_the_fallback() {
        assert_eq!(ConduitTier::named("enderio:item"), Some(TIER_ITEM));
        assert_eq!(ConduitTier::named("item"), Some(TIER_ITEM));
        assert_eq!(ConduitTier::named("basic"), Some(TIER_ITEM));
        assert_eq!(
            ConduitTier::named("enderio:enhanced_item"),
            Some(TIER_ENHANCED_ITEM)
        );
        assert_eq!(ConduitTier::named("energetic"), Some(TIER_ENHANCED_ITEM));
        assert_eq!(
            ConduitTier::named("enderio:ender_item"),
            Some(TIER_ENDER_ITEM)
        );
        assert_eq!(ConduitTier::named("vibrant"), Some(TIER_ENDER_ITEM));
        assert_eq!(ConduitTier::named("enderio:fluid"), None);
        assert_eq!(
            ConduitTier::named_or_fallback("enderio:fluid"),
            CODEC_FALLBACK_TIER
        );
        assert_eq!(ConduitTier::named_or_fallback(""), CODEC_FALLBACK_TIER);
    }

    #[test]
    fn the_default_item_conduit_moves_the_jar_datas_rate_per_cycle() {
        // The jar's shipped data (`data/enderio/enderio/conduit/item.json`) sets
        // `"transfer_rate": 32` for the basic item conduit, overriding the codec
        // fallback of 4; `ticks_per_cycle` is absent there, so the codec default
        // of 20 stands. A default conduit must therefore move 32 per 20 ticks:
        // this assertion read `left: 4` against the old `SPEED = 4` fallback.
        let fresh = ConduitConfig::new();
        assert_eq!(fresh.tier(), TIER_ITEM);
        assert_eq!(
            fresh.tier().transfer_rate,
            32,
            "jar-data rate for `enderio:item`"
        );
        assert_eq!(fresh.tier().ticks_per_cycle, 20);
    }

    #[test]
    fn a_conduits_tier_round_trips_and_damaged_data_takes_the_fallback() {
        let config = ConduitConfig::new().with_tier(TIER_ENDER_ITEM);
        let saved = config.saved();
        assert_eq!(saved.tier, "enderio:ender_item");
        assert_eq!(ConduitConfig::from_saved(saved.clone()), config);
        // A present-but-unknown tier id is absent data: the codec fallback.
        let damaged = Saved {
            tier: "enderio:made_up".to_string(),
            ..saved
        };
        let restored = ConduitConfig::from_saved(damaged);
        assert_eq!(restored.tier(), CODEC_FALLBACK_TIER);
        assert_eq!(restored.tier().transfer_rate, 4);
    }

    #[test]
    fn an_allow_filter_accepts_only_listed_items() {
        // Upstream `EnderItemFilter.test` (allow): a listed item passes, an
        // unlisted one is refused (empty result), per direction.
        let config = ConduitConfig::new().with_extract_filter(
            WEST,
            ItemFilterList::new(FilterMode::Allow, vec!["minecraft:stone".to_string()]),
        );
        assert!(config.accepts_extract(WEST, "minecraft:stone"));
        assert!(
            !config.accepts_extract(WEST, "minecraft:dirt"),
            "a filtered extract side must reject dirt"
        );
        // The filter is per side: EAST has none and accepts everything.
        assert!(config.accepts_extract(EAST, "minecraft:dirt"));
        // And per direction: WEST's insert side is unfiltered.
        assert!(config.accepts_insert(WEST, "minecraft:dirt"));
    }

    #[test]
    fn a_deny_filter_rejects_only_listed_items() {
        let config = ConduitConfig::new().with_insert_filter(
            EAST,
            ItemFilterList::new(FilterMode::Deny, vec!["minecraft:dirt".to_string()]),
        );
        assert!(!config.accepts_insert(EAST, "minecraft:dirt"));
        assert!(config.accepts_insert(EAST, "minecraft:stone"));
    }

    #[test]
    fn an_empty_filter_accepts_everything() {
        // No filter item in upstream's slot means no filtering; the empty
        // list is that absent filter here.
        let fresh = ConduitConfig::new();
        for face in 0..FACE_COUNT {
            assert!(fresh.accepts_extract(face, "minecraft:stone"));
            assert!(fresh.accepts_extract(face, "minecraft:dirt"));
            assert!(fresh.accepts_insert(face, "minecraft:stone"));
            assert!(!fresh.extract_filter(face).is_active());
        }
    }

    #[test]
    fn filter_lists_round_trip_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_extract_filter(
                WEST,
                ItemFilterList::new(
                    FilterMode::Allow,
                    vec!["minecraft:stone".to_string(), "minecraft:dirt".to_string()],
                ),
            )
            .with_insert_filter(
                EAST,
                ItemFilterList::new(FilterMode::Deny, vec!["minecraft:gravel".to_string()]),
            );
        let saved = config.saved();
        assert_eq!(saved.extract_filters[WEST].items.len(), 2);
        assert!(!saved.extract_filters[WEST].deny);
        assert!(saved.insert_filters[EAST].deny);
        assert_eq!(ConduitConfig::from_saved(saved), config);
    }

    #[test]
    fn a_filter_list_dedups_and_caps_at_the_largest_menu() {
        let list = ItemFilterList::new(
            FilterMode::Allow,
            vec![
                "minecraft:stone".to_string(),
                "minecraft:stone".to_string(),
                String::new(),
            ],
        );
        assert_eq!(list.items(), ["minecraft:stone"]);
        assert_eq!(list.with_item("minecraft:stone"), Some(list.clone()));
        let mut full = ItemFilterList::new(FilterMode::Allow, vec![]);
        for index in 0..MAX_FILTER_ITEMS {
            full = full
                .with_item(&format!("minecraft:item_{index}"))
                .expect("under the cap");
        }
        assert_eq!(full.items().len(), MAX_FILTER_ITEMS);
        assert_eq!(full.with_item("minecraft:one_more"), None);
        // Mode names and saved ids.
        assert_eq!(FilterMode::named("allow"), Some(FilterMode::Allow));
        assert_eq!(FilterMode::named("whitelist"), Some(FilterMode::Allow));
        assert_eq!(FilterMode::named("deny"), Some(FilterMode::Deny));
        assert_eq!(FilterMode::named("blacklist"), Some(FilterMode::Deny));
        assert_eq!(FilterMode::named("everything"), None);
        assert_eq!(FilterMode::Allow.saved(), 0);
        assert_eq!(FilterMode::Deny.saved(), 1);
        assert_eq!(FilterMode::from_saved(1), FilterMode::Deny);
        assert_eq!(FilterMode::from_saved(9), FilterMode::Allow);
    }

    #[test]
    fn dye_channels_keep_vanillas_ids_names_and_green_default() {
        // Vanilla `DyeColor` ids/names; upstream `DEFAULT` is green both ways
        // (`ItemConduitConnectionConfig.java:25-26`).
        let expected = [
            (DyeChannel::White, 0, "white"),
            (DyeChannel::Orange, 1, "orange"),
            (DyeChannel::Magenta, 2, "magenta"),
            (DyeChannel::LightBlue, 3, "light_blue"),
            (DyeChannel::Yellow, 4, "yellow"),
            (DyeChannel::Lime, 5, "lime"),
            (DyeChannel::Pink, 6, "pink"),
            (DyeChannel::Gray, 7, "gray"),
            (DyeChannel::LightGray, 8, "light_gray"),
            (DyeChannel::Cyan, 9, "cyan"),
            (DyeChannel::Purple, 10, "purple"),
            (DyeChannel::Blue, 11, "blue"),
            (DyeChannel::Brown, 12, "brown"),
            (DyeChannel::Green, 13, "green"),
            (DyeChannel::Red, 14, "red"),
            (DyeChannel::Black, 15, "black"),
        ];
        assert_eq!(DYE_CHANNELS.len(), 16);
        for (index, (channel, id, name)) in expected.iter().enumerate() {
            assert_eq!(DYE_CHANNELS[index], *channel, "{name}");
            assert_eq!(channel.saved(), *id, "{name}");
            assert_eq!(channel.name(), *name);
            assert_eq!(DyeChannel::from_saved(*id), *channel);
            assert_eq!(DyeChannel::named(name), Some(*channel));
        }
        assert_eq!(DyeChannel::default(), DyeChannel::Green);
        let fresh = ConduitConfig::new();
        for face in 0..FACE_COUNT {
            assert_eq!(fresh.extract_channel(face), DyeChannel::Green);
            assert_eq!(fresh.insert_channel(face), DyeChannel::Green);
        }
        // A damaged id reads as the default; an unknown word is no channel.
        assert_eq!(DyeChannel::from_saved(16), DyeChannel::Green);
        assert_eq!(DyeChannel::from_saved(-1), DyeChannel::Green);
        assert_eq!(DyeChannel::named("puce"), None);
        assert_eq!(DyeChannel::named(""), None);
        assert_eq!(DyeChannel::named("RED"), Some(DyeChannel::Red));
    }

    #[test]
    fn a_mismatched_channel_moves_nothing() {
        // Upstream pairs an extract side only with insert sides on its own
        // channel (`ConduitNetworkImpl.java:440,456`; ticker per channel
        // `ItemConduitTicker.java:38-45`). Red extract vs green insert must
        // not deliver; matching channels must.
        let source = ConduitConfig::new().with_extract_channel(WEST, DyeChannel::Red);
        let dest_green = ConduitConfig::new();
        assert!(
            !channels_match(
                source.extract_channel(WEST),
                dest_green.insert_channel(EAST)
            ),
            "a mismatched channel must move nothing"
        );
        let dest_red = ConduitConfig::new().with_insert_channel(EAST, DyeChannel::Red);
        assert!(channels_match(
            source.extract_channel(WEST),
            dest_red.insert_channel(EAST)
        ));
        // Green/green (both defaults) moves.
        assert!(channels_match(
            ConduitConfig::new().extract_channel(WEST),
            ConduitConfig::new().insert_channel(EAST)
        ));
        // The two directions are independent per side: WEST extracts red
        // while its own insert channel stays green.
        assert_eq!(source.insert_channel(WEST), DyeChannel::Green);
        // A face past the six reads as the default channel.
        assert_eq!(source.extract_channel(FACE_COUNT), DyeChannel::Green);
    }

    #[test]
    fn dye_channels_round_trip_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_extract_channel(WEST, DyeChannel::Red)
            .with_insert_channel(EAST, DyeChannel::Blue)
            .with_extract_channel(DOWN, DyeChannel::Black);
        let saved = config.saved();
        // Face order down,up,north,south,west,east: green is 13, red 14,
        // blue 11, black 15.
        assert_eq!(saved.extract_channels, [15, 13, 13, 13, 14, 13]);
        assert_eq!(saved.insert_channels, [13, 13, 13, 13, 13, 11]);
        assert_eq!(ConduitConfig::from_saved(saved.clone()), config);
        // A damaged id reads as green beside valid ids.
        let damaged = Saved {
            extract_channels: [99, 13, 13, 13, 14, 13],
            ..saved
        };
        let restored = ConduitConfig::from_saved(damaged);
        assert_eq!(restored.extract_channel(DOWN), DyeChannel::Green);
        assert_eq!(restored.extract_channel(WEST), DyeChannel::Red);
    }

    #[test]
    fn an_energy_conduit_connects_only_to_conduits_and_energy_blocks() {
        let neighbours = [
            Neighbour::Conduit,
            Neighbour::Energy,
            Neighbour::Inventory,
            Neighbour::Block,
            Neighbour::Nothing,
            Neighbour::Nothing,
        ];
        assert_eq!(
            connection_bits_for(ConduitKind::Energy, neighbours),
            0b000011,
            "the energy conduit connects to a conduit and an energy handler only"
        );
        assert_eq!(
            connection_bits_for(ConduitKind::Item, neighbours),
            0b000101,
            "the item conduit reaches a conduit and an inventory, not an energy block"
        );
        assert_eq!(
            connection_bits_for(ConduitKind::Redstone, neighbours),
            0b001111,
            "the redstone conduit reaches every non-air neighbour"
        );
    }

    #[test]
    fn the_energy_conduit_defaults_insert_and_extract_with_always_active() {
        // Upstream `EnergyConduitConnectionConfig.DEFAULT`: isInsert true,
        // isExtract true, ALWAYS_ACTIVE, red channels, priority 0.
        let energy = ConduitConfig::for_kind(ConduitKind::Energy);
        for face in 0..FACE_COUNT {
            assert!(energy.insert(face), "energy face {face} inserts by default");
            assert!(
                energy.extract(face),
                "energy face {face} extracts by default"
            );
            assert_eq!(
                energy.extract_control(face),
                RedstoneControl::AlwaysActive,
                "energy face {face} is always active"
            );
            assert_eq!(energy.extract_channel(face), DyeChannel::Red);
            assert_eq!(energy.insert_channel(face), DyeChannel::Red);
            assert_eq!(energy.priority(face), 0);
        }
        assert!(!energy.round_robin());
        // The item conduit keeps its own upstream defaults.
        let item = ConduitConfig::for_kind(ConduitKind::Item);
        assert!(!item.insert(WEST));
        assert_eq!(item.extract_control(WEST), RedstoneControl::NeverActive);
        assert_eq!(item.extract_channel(WEST), DyeChannel::Green);
        // The redstone conduit's fresh extract channel is red.
        let redstone = ConduitConfig::for_kind(ConduitKind::Redstone);
        assert_eq!(redstone.extract_channel(WEST), DyeChannel::Red);
        assert_eq!(redstone.insert_channel(WEST), DyeChannel::Green);
    }

    #[test]
    fn the_energy_conduit_rate_is_the_jars_energy_data() {
        // `data/enderio/enderio/conduit/energy.json`: transfer_rate 8000;
        // `EnergyConfig.java`: basic capacitor bank capacity 500_000.
        assert_eq!(ENERGY_TRANSFER_RATE, 8000);
        assert_eq!(BASIC_CAPACITOR_BANK_CAPACITY, 500_000);
        assert_eq!(move_limit(8000, 20_000, 500_000), 8000);
        assert_eq!(move_limit(8000, 3_000, 500_000), 3_000);
        assert_eq!(move_limit(8000, 20_000, 500), 500);
        assert_eq!(move_limit(8000, 0, 500_000), 0);
        assert_eq!(move_limit(8000, 20_000, 0), 0);
    }

    #[test]
    fn an_energy_config_round_trips_through_its_saved_masks() {
        let config = ConduitConfig::for_kind(ConduitKind::Energy)
            .with_extract(WEST, false)
            .with_insert(EAST, false)
            .with_extract_control(EAST, RedstoneControl::ActiveWithSignal)
            .with_priority(EAST, 7);
        let saved = config.saved();
        assert_eq!(ConduitConfig::from_saved(saved), config);
    }

    #[test]
    fn an_energy_conduit_offers_its_connected_sides_as_ports() {
        let config = ConduitConfig::for_kind(ConduitKind::Energy);
        // Down (bit 0) and east (bit 5) connected.
        let ports = transfer_ports(0b100001, &config);
        assert_eq!(ports.len(), 2, "one port per connected side");
        assert_eq!(ports[0].face, DOWN);
        assert!(
            ports[0].extract && ports[0].insert,
            "energy ports are both ways"
        );
        assert_eq!(ports[0].priority, 0);
        assert_eq!(ports[1].face, EAST);
        // No connection, no port.
        assert!(transfer_ports(0, &config).is_empty());
    }

    #[test]
    fn an_energy_move_fills_destinations_in_order_up_to_the_rate() {
        // The rate is the extract side's per-move budget: the first destination's
        // room gets the first share, the next takes the rest, nothing beyond.
        assert_eq!(
            transfer_allocation(8000, 100_000, &[3000, 10_000]),
            vec![3000, 5000]
        );
        // The source caps the move when it holds less than the rate.
        assert_eq!(
            transfer_allocation(8000, 1000, &[3000, 10_000]),
            vec![1000, 0]
        );
        // No destination, no move; a full destination takes nothing.
        assert_eq!(transfer_allocation(8000, 100_000, &[]), Vec::<u32>::new());
        assert_eq!(transfer_allocation(8000, 100_000, &[0, 0]), vec![0, 0]);
    }

    // -----------------------------------------------------------------------
    // The fluid conduit
    // -----------------------------------------------------------------------

    #[test]
    fn a_fluid_conduit_connects_only_to_conduits_and_fluid_blocks() {
        let neighbours = [
            Neighbour::Conduit,
            Neighbour::Fluid,
            Neighbour::Energy,
            Neighbour::Inventory,
            Neighbour::Block,
            Neighbour::Nothing,
        ];
        assert_eq!(
            connection_bits_for(ConduitKind::Fluid, neighbours),
            0b000011,
            "the fluid conduit connects to a conduit and a fluid handler only"
        );
        assert_eq!(
            connection_bits_for(ConduitKind::Energy, neighbours),
            0b000101,
            "the energy conduit reaches a conduit and an energy handler, not a fluid one"
        );
    }

    #[test]
    fn the_fluid_conduit_defaults_match_upstreams_fluid_config() {
        // Upstream `FluidConduitConnectionConfig.DEFAULT`: isInsert false,
        // isExtract true, NEVER_ACTIVE, green channels, insertPriority 0.
        let fluid = ConduitConfig::for_kind(ConduitKind::Fluid);
        for face in 0..FACE_COUNT {
            assert!(
                !fluid.insert(face),
                "fluid face {face} inserts nowhere by default"
            );
            assert!(fluid.extract(face), "fluid face {face} extracts by default");
            assert_eq!(
                fluid.extract_control(face),
                RedstoneControl::NeverActive,
                "fluid face {face} is never active by default"
            );
            assert_eq!(fluid.extract_channel(face), DyeChannel::Green);
            assert_eq!(fluid.insert_channel(face), DyeChannel::Green);
            assert_eq!(fluid.priority(face), 0);
            assert!(
                !fluid.can_extract(face, true),
                "a fresh fluid side extracts nothing until its control is set"
            );
        }
        assert!(!fluid.round_robin());
    }

    #[test]
    fn the_fluid_conduit_rate_is_the_jars_fluid_data() {
        // `data/enderio/enderio/conduit/fluid.json`: transfer_rate 200 mB;
        // EIOConduitTypes FLUID `.ticker(FluidConduitTicker.INSTANCE, 5)`;
        // FluidTankBlockEntity.Standard capacity 16 buckets.
        assert_eq!(FLUID_TRANSFER_RATE, 200);
        assert_eq!(FLUID_TICKS_PER_CYCLE, 5);
        assert_eq!(FLUID_TRANSFER_PER_CYCLE, 1000);
        assert_eq!(FLUID_TANK_CAPACITY, 16_000);
        assert_eq!(move_limit(FLUID_TRANSFER_PER_CYCLE, 2_000, 16_000), 1000);
        assert_eq!(move_limit(FLUID_TRANSFER_PER_CYCLE, 300, 16_000), 300);
        assert_eq!(move_limit(FLUID_TRANSFER_PER_CYCLE, 2_000, 400), 400);
        assert_eq!(move_limit(FLUID_TRANSFER_PER_CYCLE, 0, 16_000), 0);
        assert_eq!(move_limit(FLUID_TRANSFER_PER_CYCLE, 2_000, 0), 0);
    }

    #[test]
    fn the_fluid_cycle_is_every_five_ticks_with_a_position_phase() {
        assert!(is_cycle(0, 0, FLUID_TICKS_PER_CYCLE));
        assert!(is_cycle(10, 0, FLUID_TICKS_PER_CYCLE));
        assert!(!is_cycle(1, 0, FLUID_TICKS_PER_CYCLE));
        // The phase spreads networks over the cycle: tick 1 with phase 4 is a
        // cycle tick, tick 1 with phase 0 is not.
        assert!(is_cycle(1, 4, FLUID_TICKS_PER_CYCLE));
        assert!(!is_cycle(1, 3, FLUID_TICKS_PER_CYCLE));
        // A zero-length cycle never ticks (a damaged tier could name one).
        assert!(!is_cycle(3, 0, 0));
    }

    #[test]
    fn a_fluid_config_round_trips_through_its_saved_masks() {
        let config = ConduitConfig::for_kind(ConduitKind::Fluid)
            .with_insert(WEST, true)
            .with_extract(WEST, false)
            .with_extract_control(EAST, RedstoneControl::ActiveWithSignal)
            .with_priority(EAST, 3);
        let saved = config.saved();
        assert_eq!(ConduitConfig::from_saved(saved), config);
    }

    #[test]
    fn a_fluid_conduit_offers_its_connected_sides_as_ports() {
        let config = ConduitConfig::for_kind(ConduitKind::Fluid);
        // Down (bit 0) and east (bit 5) connected.
        let ports = transfer_ports(0b100001, &config);
        assert_eq!(ports.len(), 2, "one port per connected side");
        assert_eq!(ports[0].face, DOWN);
        assert!(
            ports[0].extract && !ports[0].insert,
            "fluid ports extract by default and insert nowhere"
        );
        assert_eq!(ports[0].priority, 0);
        assert_eq!(ports[1].face, EAST);
        // No connection, no port.
        assert!(transfer_ports(0, &config).is_empty());
    }

    #[test]
    fn a_fluid_move_fills_destinations_in_order_up_to_the_rate() {
        // The same rate split the energy move uses, in millibuckets.
        assert_eq!(
            transfer_allocation(1000, 100_000, &[300, 2000]),
            vec![300, 700]
        );
        assert_eq!(transfer_allocation(1000, 400, &[300, 2000]), vec![300, 100]);
        assert_eq!(transfer_allocation(1000, 100_000, &[]), Vec::<u32>::new());
        assert_eq!(transfer_allocation(1000, 100_000, &[0, 0]), vec![0, 0]);
    }

    #[test]
    fn a_facade_round_trips_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_facade(EAST, Some(FACADE_ITEM.to_string()))
            .with_facade(UP, Some(FACADE_ITEM.to_string()));
        assert_eq!(config.facade(EAST), Some(FACADE_ITEM));
        assert_eq!(config.facade(UP), Some(FACADE_ITEM));
        assert_eq!(config.facade(WEST), None);
        assert_eq!(ConduitConfig::from_saved(config.saved()), config);
        // A damaged (empty) saved id reads as no facade, never an item named "".
        let mut damaged = config.saved();
        damaged.facades[NORTH] = Some(String::new());
        assert_eq!(ConduitConfig::from_saved(damaged).facade(NORTH), None);
    }

    #[test]
    fn a_facade_does_not_change_a_sides_transfer_settings() {
        // A facade is a cover: the ports, the insert order and the redstone
        // gate read exactly the same with or without it.
        let plain = ConduitConfig::new()
            .with_insert(EAST, true)
            .with_extract_control(WEST, RedstoneControl::AlwaysActive);
        let covered = plain
            .clone()
            .with_facade(WEST, Some(FACADE_ITEM.to_string()))
            .with_facade(EAST, Some(FACADE_ITEM.to_string()));
        let bits = 0b10_0001;
        assert_eq!(ports(bits, &plain), ports(bits, &covered));
        assert_eq!(
            insert_order(&ports(bits, &plain), 3, false),
            insert_order(&ports(bits, &covered), 3, false)
        );
        for signal in [false, true] {
            assert_eq!(
                plain.can_extract(WEST, signal),
                covered.can_extract(WEST, signal)
            );
        }
    }

    #[test]
    fn the_facade_state_property_names_follow_the_face_names() {
        let names: Vec<String> = (0..FACE_COUNT).map(facade_property).collect();
        assert_eq!(
            names,
            [
                "facade_down",
                "facade_up",
                "facade_north",
                "facade_south",
                "facade_west",
                "facade_east"
            ]
        );
    }

    #[test]
    fn a_hit_normal_names_the_face_it_points_at() {
        assert_eq!(face_towards([0, -1, 0]), Some(DOWN));
        assert_eq!(face_towards([0, 1, 0]), Some(UP));
        assert_eq!(face_towards([0, 0, -1]), Some(NORTH));
        assert_eq!(face_towards([0, 0, 1]), Some(SOUTH));
        assert_eq!(face_towards([-1, 0, 0]), Some(WEST));
        assert_eq!(face_towards([1, 0, 0]), Some(EAST));
        assert_eq!(face_towards([0, 0, 0]), None);
        assert_eq!(face_towards([1, 1, 0]), None);
    }

    #[test]
    fn the_wrench_cycles_a_faces_connection() {
        // Upstream `onWrenched`: a connected face is disabled, a disabled one
        // is forced back on, and a face with nothing there passes.
        let config = ConduitConfig::new();
        assert_eq!(wrench_action(&config, EAST, true), WrenchAction::Disable);
        assert_eq!(wrench_action(&config, EAST, false), WrenchAction::Pass);
        let cut = config.clone().with_connection_disabled(EAST, true);
        assert!(cut.connection_disabled(EAST));
        assert!(!cut.connection_disabled(WEST));
        assert_eq!(wrench_action(&cut, EAST, false), WrenchAction::Enable);
        let back = cut.with_connection_disabled(EAST, false);
        assert_eq!(wrench_action(&back, EAST, true), WrenchAction::Disable);
        // A face past the six is never acted on.
        assert_eq!(wrench_action(&config, FACE_COUNT, true), WrenchAction::Pass);
    }

    #[test]
    fn a_disabled_face_is_not_drawn_as_connected() {
        let bits = (1 << EAST) | (1 << WEST) | (1 << NORTH);
        assert_eq!(visible_connections(bits, 0), bits);
        assert_eq!(
            visible_connections(bits, 1 << EAST),
            (1 << WEST) | (1 << NORTH)
        );
        // Bits past the six are dropped, never drawn.
        assert_eq!(visible_connections(0xff, 0), 0b11_1111);
    }

    #[test]
    fn the_disabled_faces_round_trip_through_the_saved_config() {
        let config = ConduitConfig::new()
            .with_connection_disabled(EAST, true)
            .with_connection_disabled(DOWN, true);
        assert_eq!(config.disabled_connections(), (1 << EAST) | (1 << DOWN));
        let restored = ConduitConfig::from_saved(config.saved());
        assert_eq!(restored, config);
        assert!(restored.connection_disabled(EAST));
        // A damaged save reads as nothing disabled (the mask's default, as
        // self-feed's does), never as a face that was not cut.
        let mut damaged = config.saved();
        damaged.disabled = -1;
        assert_eq!(ConduitConfig::from_saved(damaged).disabled_connections(), 0);
        let mut past_six = config.saved();
        past_six.disabled = i32::from(0b1111_1111u8);
        assert_eq!(
            ConduitConfig::from_saved(past_six).disabled_connections(),
            0b11_1111
        );
    }

    #[test]
    fn the_wrench_and_the_conduit_hide_facades() {
        // Upstream's `#enderio:hide_facades` tag: the Yeta Wrench and the
        // conduit bundle item.
        assert!(hides_facades(YETA_WRENCH));
        assert!(hides_facades(CONDUIT_ITEM));
        assert!(!hides_facades(FACADE_ITEM));
        assert!(!hides_facades("minecraft:stone"));
    }

    #[test]
    fn a_hidden_facade_is_not_dropped() {
        assert!(drop_hidden(FACADE_ITEM, true));
        assert!(!drop_hidden(FACADE_ITEM, false));
        // The conduit itself still drops while the facade is hidden.
        assert!(!drop_hidden(CONDUIT_ITEM, true));
    }

    #[test]
    fn a_water_source_waterlogs_a_placed_conduit_and_flowing_water_does_not() {
        // Upstream `ConduitBundleBlock.getStateForPlacement` compares the
        // position's fluid with `Fluids.WATER`, the source: flowing water
        // (and lava, and air) never waterlogs.
        assert!(PlacementFluid::of(true, true).waterlogs());
        assert!(!PlacementFluid::of(true, false).waterlogs());
        assert!(!PlacementFluid::of(false, true).waterlogs());
        assert!(!PlacementFluid::of(false, false).waterlogs());
    }

    #[test]
    fn the_waterlogged_property_value_follows_the_placement_fluid() {
        // The property is the one the pin derives a state's fluid from, so a
        // waterlogged conduit holds (and gives back on break) its water.
        assert_eq!(WATERLOGGED, "waterlogged");
        assert_eq!(waterlogged_value(PlacementFluid::WaterSource), "true");
        assert_eq!(waterlogged_value(PlacementFluid::FlowingWater), "false");
        assert_eq!(waterlogged_value(PlacementFluid::Other), "false");
    }

    #[test]
    fn a_waterlogged_state_holds_water_until_it_is_removed() {
        // Upstream `getFluidState` answers water exactly for a waterlogged
        // state, and vanilla's removal leaves that fluid's block.
        assert!(holds_water(Some("true")));
        assert!(!holds_water(Some("false")));
        assert!(!holds_water(None));
        // A damaged value is not water (the engine refuses it before this).
        assert!(!holds_water(Some("maybe")));
    }

    #[test]
    fn a_bundle_keeps_its_host_first_and_each_kind_once() {
        let host = ConduitEntry {
            kind: ConduitKind::Item,
            config: ConduitConfig::new(),
        };
        let fluid = ConduitConfig::for_kind(ConduitKind::Fluid);
        let entries = with_entry(vec![host], ConduitKind::Fluid, fluid);
        assert_eq!(
            bundle_kinds(&entries),
            vec![ConduitKind::Item, ConduitKind::Fluid]
        );
        // A second add of the same kind replaces its config, never duplicates it.
        let entries = with_entry(
            entries,
            ConduitKind::Fluid,
            ConduitConfig::new().with_insert(EAST, true),
        );
        assert_eq!(
            bundle_kinds(&entries),
            vec![ConduitKind::Item, ConduitKind::Fluid]
        );
        assert!(
            entry_config(&entries, ConduitKind::Fluid)
                .expect("the fluid entry is there")
                .insert(EAST)
        );
        assert!(bundle_holds(&entries, ConduitKind::Fluid));
        assert!(!bundle_holds(&entries, ConduitKind::Energy));
        assert_eq!(entry_config(&entries, ConduitKind::Energy), None);
    }

    #[test]
    fn removing_a_conduit_keeps_the_others_in_order() {
        let entries = vec![
            ConduitEntry {
                kind: ConduitKind::Item,
                config: ConduitConfig::new(),
            },
            ConduitEntry {
                kind: ConduitKind::Fluid,
                config: ConduitConfig::new(),
            },
            ConduitEntry {
                kind: ConduitKind::Energy,
                config: ConduitConfig::new(),
            },
        ];
        let left = without_entry(entries, ConduitKind::Fluid);
        assert_eq!(
            bundle_kinds(&left),
            vec![ConduitKind::Item, ConduitKind::Energy]
        );
        let left = without_entry(left, ConduitKind::Energy);
        assert_eq!(bundle_kinds(&left), vec![ConduitKind::Item]);
    }

    #[test]
    fn the_wrench_removes_the_newest_conduit_and_never_the_last() {
        // Upstream removes the conduit whose collision shape was hit; the pin
        // has one shape per block, so the rule is the newest one added.
        let one = vec![ConduitEntry {
            kind: ConduitKind::Item,
            config: ConduitConfig::new(),
        }];
        assert_eq!(
            wrench_removal(&one),
            None,
            "a single conduit is not removed by the wrench"
        );
        let two = with_entry(one, ConduitKind::Fluid, ConduitConfig::new());
        assert_eq!(
            wrench_removal(&two),
            Some(ConduitKind::Fluid),
            "the newest added conduit goes first"
        );
        let two = with_entry(two, ConduitKind::Energy, ConduitConfig::new());
        assert_eq!(wrench_removal(&two), Some(ConduitKind::Energy));
    }

    #[test]
    fn the_drawn_state_is_the_union_of_the_bundles_conduits() {
        // The item conduit connects west, the fluid one east: both arms draw.
        let drawn = bundle_connections(&[(1 << WEST, 0), (1 << EAST, 0)]);
        assert_eq!(drawn, (1 << WEST) | (1 << EAST));
        // A face one conduit disabled stays drawn when another connects there.
        let drawn = bundle_connections(&[((1 << WEST) | (1 << EAST), 1 << EAST), (1 << EAST, 0)]);
        assert_eq!(drawn & (1 << WEST), 1 << WEST);
        assert_eq!(
            drawn & (1 << EAST),
            1 << EAST,
            "the fluid conduit still draws east"
        );
        // Nothing connected, nothing drawn.
        assert_eq!(bundle_connections(&[(0, 0), (0, 0)]), 0);
    }

    #[test]
    fn conduit_kind_names_parse_short_and_namespaced() {
        for kind in [
            ConduitKind::Item,
            ConduitKind::Redstone,
            ConduitKind::Energy,
            ConduitKind::Fluid,
        ] {
            assert_eq!(ConduitKind::named(kind.name()), Some(kind));
            assert_eq!(
                ConduitKind::named(&format!("enderio:{}", kind.name())),
                Some(kind)
            );
        }
        assert_eq!(ConduitKind::named("gas"), None);
        assert_eq!(ConduitKind::named("enderio:made_up"), None);
        assert_eq!(ConduitKind::named(""), None);
    }

    fn alloy_input(count: u32, items: &[&str]) -> AlloyInput {
        AlloyInput {
            count,
            items: items.iter().map(|item| item.to_string()).collect(),
        }
    }

    fn alloy_recipe() -> AlloyRecipe {
        AlloyRecipe {
            id: "enderio:alloy_smelting/red_dye".into(),
            energy: 1600,
            inputs: vec![
                alloy_input(1, &["minecraft:beetroot"]),
                alloy_input(3, &["minecraft:clay_ball"]),
                alloy_input(6, &["minecraft:egg"]),
            ],
            output: "minecraft:red_dye".into(),
            output_count: 12,
        }
    }

    fn alloy_slot(item: &str, count: u32) -> Option<MachineSlot> {
        Some(MachineSlot {
            item: item.into(),
            count,
        })
    }

    #[test]
    fn the_alloy_smelter_defaults_are_upstreams() {
        // EnergyConfig: capacity 64,000 uI, usage 20 uI/t.
        assert_eq!(ALLOY_SMELTER_CAPACITY, 64_000);
        assert_eq!(ALLOY_SMELTER_USAGE, 20);
        // Three inputs then the output; no capacitor slot.
        assert_eq!(ALLOY_SLOTS, 4);
        assert_eq!(ALLOY_OUTPUT_SLOT, 3);
    }

    #[test]
    fn an_alloy_recipe_matches_its_items_in_any_slot_order_with_counts() {
        let recipe = alloy_recipe();
        let in_order = [
            alloy_slot("minecraft:beetroot", 1),
            alloy_slot("minecraft:clay_ball", 3),
            alloy_slot("minecraft:egg", 6),
        ];
        assert!(alloy_matches(&in_order, &recipe));
        // Any slot order is the same multiset.
        let shuffled = [
            alloy_slot("minecraft:egg", 6),
            alloy_slot("minecraft:beetroot", 1),
            alloy_slot("minecraft:clay_ball", 3),
        ];
        assert!(alloy_matches(&shuffled, &recipe));
        // Counts above the requirement still match; below it does not.
        let extra = [
            alloy_slot("minecraft:beetroot", 2),
            alloy_slot("minecraft:clay_ball", 3),
            alloy_slot("minecraft:egg", 6),
        ];
        assert!(alloy_matches(&extra, &recipe));
        let short = [
            alloy_slot("minecraft:beetroot", 1),
            alloy_slot("minecraft:clay_ball", 2),
            alloy_slot("minecraft:egg", 6),
        ];
        assert!(!alloy_matches(&short, &recipe));
        // An unexpected extra item refuses the recipe (a blank slot is needed).
        let extra_item = [
            alloy_slot("minecraft:beetroot", 1),
            alloy_slot("minecraft:clay_ball", 3),
            alloy_slot("minecraft:egg", 6),
            alloy_slot("minecraft:dirt", 1),
        ];
        assert!(!alloy_matches(&extra_item, &recipe));
        // A missing input refuses it.
        let missing = [
            alloy_slot("minecraft:beetroot", 1),
            None,
            alloy_slot("minecraft:egg", 6),
        ];
        assert!(!alloy_matches(&missing, &recipe));
        // A recipe with no inputs never matches.
        let empty = AlloyRecipe {
            inputs: Vec::new(),
            ..alloy_recipe()
        };
        assert!(!alloy_matches(&in_order, &empty));
    }

    #[test]
    fn alloy_consumption_takes_exact_counts_and_clears_emptied_slots() {
        let mut slots = [
            alloy_slot("minecraft:egg", 8),
            alloy_slot("minecraft:beetroot", 1),
            alloy_slot("minecraft:clay_ball", 3),
        ];
        alloy_consume(&mut slots, &alloy_recipe());
        assert_eq!(slots[0], alloy_slot("minecraft:egg", 2));
        assert_eq!(slots[1], None);
        assert_eq!(slots[2], None);
        // A non-matching inventory is left alone.
        let mut other = [alloy_slot("minecraft:dirt", 5), None, None];
        alloy_consume(&mut other, &alloy_recipe());
        assert_eq!(other[0], alloy_slot("minecraft:dirt", 5));
    }

    #[test]
    fn the_alloy_output_only_fits_an_empty_or_same_item_slot_with_room() {
        let recipe = alloy_recipe();
        assert!(alloy_output_fits(None, &recipe));
        assert!(alloy_output_fits(
            alloy_slot("minecraft:red_dye", 1).as_ref(),
            &recipe
        ));
        assert!(alloy_output_fits(
            alloy_slot("minecraft:red_dye", 52).as_ref(),
            &recipe
        ));
        // 53 + 12 overflows a stack.
        assert!(!alloy_output_fits(
            alloy_slot("minecraft:red_dye", 53).as_ref(),
            &recipe
        ));
        // Another item blocks it.
        assert!(!alloy_output_fits(
            alloy_slot("minecraft:dirt", 1).as_ref(),
            &recipe
        ));
    }

    #[test]
    fn a_craft_tick_spends_the_usage_until_the_recipe_is_done() {
        // One tick spends the 20 FE usage and adds it to the progress.
        let first = machine_tick(0, 64_000, 1600, 20);
        assert_eq!(
            first,
            MachineTick {
                progress: 20,
                energy: 63_980,
                made: false
            }
        );
        // The last tick spends only what the recipe still needs.
        let last = machine_tick(1590, 100, 1600, 20);
        assert_eq!(
            last,
            MachineTick {
                progress: 1600,
                energy: 90,
                made: true
            }
        );
        // No energy: no progress, never made.
        let idle = machine_tick(0, 0, 1600, 20);
        assert_eq!(
            idle,
            MachineTick {
                progress: 0,
                energy: 0,
                made: false
            }
        );
        // Less than one usage in the buffer is spent to the last FE.
        let low = machine_tick(0, 7, 1600, 20);
        assert_eq!(
            low,
            MachineTick {
                progress: 7,
                energy: 0,
                made: false
            }
        );
        // A zero-energy recipe is never "made" (a guard against a divide by
        // zero shape upstream rejects: a recipe always states its energy).
        assert!(!machine_tick(0, 100, 0, 20).made);
    }

    #[test]
    fn a_machine_faces_the_opposite_of_its_placer() {
        // Direction.fromYRot: 0 faces south, 90 west, 180 north, 270 east.
        assert_eq!(machine_facing(0.0), "north");
        assert_eq!(machine_facing(90.0), "east");
        assert_eq!(machine_facing(180.0), "south");
        assert_eq!(machine_facing(270.0), "west");
        // Yaw wraps and is normalized.
        assert_eq!(machine_facing(360.0), "north");
        assert_eq!(machine_facing(-90.0), "west");
        assert_eq!(machine_facing(44.0), "north");
        assert_eq!(machine_facing(46.0), "east");
    }

    #[test]
    fn the_alloy_screen_places_every_machine_slot_and_hides_none() {
        let layout = alloy_screen_layout();
        assert_eq!(layout.len(), ALLOY_SLOTS);
        assert_eq!(
            layout,
            vec![
                Some([55.0, 38.0]),
                Some([80.0, 28.0]),
                Some([104.0, 38.0]),
                Some([80.0, 79.0]),
            ]
        );
        assert!(
            layout.iter().all(Option::is_some),
            "no machine slot is hidden"
        );
        // Every machine slot sits above the player inventory.
        let lowest = layout
            .iter()
            .flatten()
            .map(|at| at[1])
            .fold(0.0_f32, f32::max);
        assert!(
            lowest + 16.0 <= ALLOY_SCREEN_INVENTORY_Y,
            "a machine slot overlaps the player inventory"
        );
    }

    #[test]
    fn the_alloy_arrow_reads_progress_over_total_and_clamps() {
        assert_eq!(alloy_progress_fraction(0, 0), 0.0);
        assert_eq!(alloy_progress_fraction(0, 1600), 0.0);
        assert_eq!(alloy_progress_fraction(800, 1600), 0.5);
        assert_eq!(alloy_progress_fraction(1600, 1600), 1.0);
        // A stale progress past the recipe or a negative read never overdraws.
        assert_eq!(alloy_progress_fraction(2000, 1600), 1.0);
        assert_eq!(alloy_progress_fraction(-5, 1600), 0.0);
    }

    #[test]
    fn the_alloy_menu_data_carries_progress_and_total_capped_to_the_wire() {
        let mut data = Vec::new();
        assert!(alloy_write_data(&mut data, 800, 1600));
        assert_eq!(data, [800, 1600]);
        // The same values write nothing (the tick stays Unchanged).
        assert!(!alloy_write_data(&mut data, 800, 1600));
        assert!(alloy_write_data(&mut data, 20, 1600));
        assert_eq!(data, [20, 1600]);
        // The wire is 16-bit: a larger value is capped, never wrapped.
        assert!(alloy_write_data(&mut data, 70_000, 90_000));
        assert_eq!(data, [i32::from(i16::MAX), i32::from(i16::MAX)]);
        assert_eq!(data.len(), ALLOY_DATA_SLOTS);
    }

    // The SAG mill's own rules.

    fn sag_output(item: Option<&str>, count: u32, chance: f32) -> SagOutput {
        SagOutput {
            item: item.map(str::to_owned),
            count,
            chance,
        }
    }

    fn sag_recipe() -> SagRecipe {
        SagRecipe {
            id: "enderio:sag_milling/test".into(),
            energy: 2400,
            input: vec!["minecraft:coal".into(), "minecraft:charcoal".into()],
            outputs: vec![
                sag_output(Some("minecraft:cobblestone"), 1, 1.0),
                sag_output(Some("minecraft:diamond"), 2, 0.5),
                // A tag output this world cannot resolve: present in the file,
                // never dropped, and it must consume no draw.
                sag_output(None, 3, 1.0),
            ],
            bonus: SagBonus::MultiplyOutput,
        }
    }

    #[test]
    fn a_sag_recipe_matches_only_its_input_items() {
        let recipe = sag_recipe();
        let coal = MachineSlot {
            item: "minecraft:coal".into(),
            count: 1,
        };
        assert!(sag_matches(Some(&coal), &recipe));
        let charcoal = MachineSlot {
            item: "minecraft:charcoal".into(),
            count: 64,
        };
        assert!(sag_matches(Some(&charcoal), &recipe));
        let stone = MachineSlot {
            item: "minecraft:stone".into(),
            count: 1,
        };
        assert!(!sag_matches(Some(&stone), &recipe));
        assert!(!sag_matches(None, &recipe));
    }

    #[test]
    fn sag_crafting_consumes_the_gate_draw_and_rolls_each_present_output() {
        let recipe = sag_recipe();
        // One craft consumes three draws: the outer gate, cobblestone, diamond.
        // The unresolvable output consumes none.
        let mut draws = vec![0.9f32, 0.0, 0.6].into_iter();
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            draws.next().unwrap_or(0.0)
        };
        let rolled = sag_craft(&recipe, None, &mut next);
        assert_eq!(calls, 3, "one draw per gate and present output");
        // The guaranteed output dropped; the 0.5 chance missed at 0.6.
        assert_eq!(rolled, vec![("minecraft:cobblestone".to_owned(), 1)]);

        // The chance output drops below its chance.
        let mut draws = vec![0.0f32, 0.0, 0.1].into_iter();
        let mut next = || draws.next().unwrap_or(0.0);
        let rolled = sag_craft(&recipe, None, &mut next);
        assert_eq!(
            rolled,
            vec![
                ("minecraft:cobblestone".to_owned(), 1),
                ("minecraft:diamond".to_owned(), 2),
            ]
        );
        // Repeated drops of one item merge into one stack.
        let merge = SagRecipe {
            id: "enderio:sag_milling/merge".into(),
            energy: 100,
            input: vec!["minecraft:stone".into()],
            outputs: vec![
                sag_output(Some("minecraft:gravel"), 1, 1.0),
                sag_output(Some("minecraft:gravel"), 2, 1.0),
            ],
            bonus: SagBonus::MultiplyOutput,
        };
        let mut draws = vec![0.0f32, 0.0, 0.0].into_iter();
        let mut next = || draws.next().unwrap_or(0.0);
        assert_eq!(
            sag_craft(&merge, None, &mut next),
            vec![("minecraft:gravel".to_owned(), 3)]
        );
    }

    #[test]
    fn a_sag_output_takes_the_first_empty_or_matching_slot_with_room() {
        let cobble = MachineSlot {
            item: "minecraft:cobblestone".into(),
            count: 60,
        };
        let diamond = MachineSlot {
            item: "minecraft:diamond".into(),
            count: 1,
        };
        let slots = [Some(cobble.clone()), Some(diamond.clone()), None, None];
        // Room for four more cobblestone in slot 0 (60 + 4 = 64).
        assert_eq!(sag_output_slot(&slots, "minecraft:cobblestone", 4), Some(0));
        // Five would overflow slot 0, so the first empty slot takes it.
        assert_eq!(sag_output_slot(&slots, "minecraft:cobblestone", 5), Some(2));
        // A different item never merges into an occupied slot.
        assert_eq!(sag_output_slot(&slots, "minecraft:dirt", 1), Some(2));
        let full = [
            Some(cobble),
            Some(diamond),
            Some(MachineSlot {
                item: "minecraft:dirt".into(),
                count: 64,
            }),
            Some(MachineSlot {
                item: "minecraft:gravel".into(),
                count: 64,
            }),
        ];
        assert_eq!(sag_output_slot(&full, "minecraft:cobblestone", 5), None);
        assert_eq!(sag_output_slot(&full, "minecraft:cobblestone", 2), Some(0));
    }

    // The SAG mill's grinding ball.

    fn ball_named(id: &str) -> GrindingBall {
        GRINDING_BALLS
            .iter()
            .copied()
            .find(|ball| ball.id == id)
            .expect("a declared grinding ball")
    }

    #[test]
    fn the_grinding_ball_table_is_the_jars_data_map() {
        assert_eq!(GRINDING_BALLS.len(), 9);
        assert_eq!(grinding_ball("minecraft:dirt"), None);
        let dark = grinding_ball("enderio:dark_steel_grinding_ball").expect("declared");
        assert_eq!(dark.output_multiplier, 1.35);
        assert_eq!(dark.bonus_multiplier, 2.0);
        assert_eq!(dark.power_use, 0.7);
        assert_eq!(dark.durability, 125_000);
        let flint = grinding_ball("minecraft:flint").expect("the jar declares vanilla flint");
        assert_eq!(flint.output_multiplier, 1.2);
        assert_eq!(flint.bonus_multiplier, 1.25);
        assert_eq!(flint.power_use, 0.85);
        assert_eq!(flint.durability, 24_000);
    }

    #[test]
    fn the_energy_cost_is_the_recipes_times_the_balls_power_use() {
        assert_eq!(sag_energy_cost(2400, None), 2400);
        let dark = ball_named("enderio:dark_steel_grinding_ball");
        assert_eq!(sag_energy_cost(2400, Some(dark)), 1680);
        let redstone = ball_named("enderio:redstone_alloy_grinding_ball");
        assert_eq!(sag_energy_cost(2400, Some(redstone)), 840);
        let vibrant = ball_named("enderio:vibrant_alloy_grinding_ball");
        assert_eq!(sag_energy_cost(2400, Some(vibrant)), 2712);
        // The mill spends the effective cost: 1,680 FE at 20 FE a tick is 84 ticks.
        let cost = sag_energy_cost(2400, Some(dark));
        let mut step = machine_tick(0, 64_000, cost, SAG_MILL_USAGE);
        let mut ticks = 1;
        while !step.made {
            step = machine_tick(step.progress, step.energy, cost, SAG_MILL_USAGE);
            ticks += 1;
        }
        assert_eq!(ticks, 84);
        assert_eq!(step.energy, 64_000 - 1680);
    }

    #[test]
    fn a_sag_ball_multiplies_the_output_passes() {
        let recipe = SagRecipe {
            id: "enderio:sag_milling/ball-pass".into(),
            energy: 2400,
            input: vec!["minecraft:stone".into()],
            outputs: vec![sag_output(Some("minecraft:cobblestone"), 1, 1.0)],
            bonus: SagBonus::MultiplyOutput,
        };
        // 1.75 passes: pass 1 always, pass 2 below a 0.75 gate draw.
        let vibrant = ball_named("enderio:vibrant_alloy_grinding_ball");
        let mut draws = vec![0.9f32, 0.5, 0.5, 0.5].into_iter();
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            draws.next().unwrap_or(0.0)
        };
        let rolled = sag_craft(&recipe, Some(vibrant), &mut next);
        assert_eq!(rolled, vec![("minecraft:cobblestone".to_owned(), 2)]);
        assert_eq!(calls, 4, "two gate draws and one output draw per pass");
        // The second pass misses at 0.8 (> 0.75): its output draw is not consumed.
        let mut draws = vec![0.9f32, 0.5, 0.8].into_iter();
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            draws.next().unwrap_or(0.0)
        };
        let rolled = sag_craft(&recipe, Some(vibrant), &mut next);
        assert_eq!(rolled, vec![("minecraft:cobblestone".to_owned(), 1)]);
        assert_eq!(calls, 3);
        // No ball: one pass, as before.
        let mut draws = vec![0.9f32, 0.5].into_iter();
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            draws.next().unwrap_or(0.0)
        };
        let rolled = sag_craft(&recipe, None, &mut next);
        assert_eq!(rolled, vec![("minecraft:cobblestone".to_owned(), 1)]);
        assert_eq!(calls, 2);
    }

    #[test]
    fn a_sag_ball_multiplies_each_outputs_chance() {
        let recipe = SagRecipe {
            id: "enderio:sag_milling/ball-chance".into(),
            energy: 2400,
            input: vec!["minecraft:sugar_cane".into()],
            outputs: vec![sag_output(Some("minecraft:sugar"), 1, 0.5)],
            bonus: SagBonus::MultiplyOutput,
        };
        // 0.5 x 1.85 = 0.925: a 0.9 draw still drops (the plain 0.5 would not).
        let pulsating = ball_named("enderio:pulsating_alloy_grinding_ball");
        let mut draws = vec![0.9f32, 0.9].into_iter();
        let mut next = || draws.next().unwrap_or(0.0);
        let rolled = sag_craft(&recipe, Some(pulsating), &mut next);
        assert_eq!(rolled, vec![("minecraft:sugar".to_owned(), 1)]);
        let mut draws = vec![0.9f32, 0.9].into_iter();
        let mut next = || draws.next().unwrap_or(0.0);
        assert!(sag_craft(&recipe, None, &mut next).is_empty());
    }

    #[test]
    fn a_balls_bonus_type_decides_whether_it_applies() {
        assert_eq!(SagBonus::named("none"), SagBonus::None);
        assert_eq!(SagBonus::named("chance_only"), SagBonus::ChanceOnly);
        assert_eq!(SagBonus::named("multiply_output"), SagBonus::MultiplyOutput);
        assert_eq!(SagBonus::named("bogus"), SagBonus::MultiplyOutput);
        assert!(!SagBonus::None.uses_ball());
        let chance_only = SagRecipe {
            id: "enderio:sag_milling/ball-bonus".into(),
            energy: 2400,
            input: vec!["minecraft:quartz_slab".into()],
            outputs: vec![sag_output(Some("minecraft:quartz"), 1, 0.5)],
            bonus: SagBonus::ChanceOnly,
        };
        let vibrant = ball_named("enderio:vibrant_alloy_grinding_ball");
        // chance_only: one pass (no pass multiplier) but the chance one:
        // 0.5 x 1.35 = 0.675, so a 0.6 draw drops.
        let mut draws = vec![0.9f32, 0.6].into_iter();
        let mut calls = 0;
        let mut next = || {
            calls += 1;
            draws.next().unwrap_or(0.0)
        };
        assert_eq!(sag_craft(&chance_only, Some(vibrant), &mut next).len(), 1);
        assert_eq!(calls, 2, "one pass only");
        // none: neither - the same 0.6 draw beats the plain 0.5 and drops nothing.
        let no_bonus = SagRecipe {
            bonus: SagBonus::None,
            ..chance_only.clone()
        };
        let mut draws = vec![0.9f32, 0.6].into_iter();
        let mut next = || draws.next().unwrap_or(0.0);
        assert!(sag_craft(&no_bonus, Some(vibrant), &mut next).is_empty());
    }

    #[test]
    fn a_ball_wears_by_the_fe_it_spends_and_breaks_at_its_durability() {
        let ball = ball_named("enderio:dark_steel_grinding_ball");
        let mut wear = BallWear { ball, damage: 0 };
        assert_eq!(wear.remaining_fraction(), 1.0);
        assert!(
            !wear.wear(1680),
            "one craft does not use up a 125,000 FE ball"
        );
        assert_eq!(wear.damage, 1680);
        assert_eq!(wear.remaining_fraction(), 1.0 - 1680.0f32 / 125_000.0f32);
        // The break lands exactly when the damage reaches the durability.
        assert!(!wear.wear(125_000 - 1680 - 1));
        assert!(wear.wear(1));
        assert_eq!(wear.damage, 125_000);
        assert_eq!(wear.remaining_fraction(), 0.0);
    }

    #[test]
    fn a_craft_claims_one_ball_only_when_none_is_loaded() {
        // No loaded ball: one dark steel ball leaves the slot and loads at 0 wear.
        let (loaded, left) = claim_ball(Some("enderio:dark_steel_grinding_ball"), 2, None);
        assert_eq!(left, 1);
        let loaded = loaded.expect("the ball is loaded");
        assert_eq!(loaded.ball.id, "enderio:dark_steel_grinding_ball");
        assert_eq!(loaded.damage, 0);
        // A loaded ball keeps the slot untouched, even a different ball's.
        let worn = BallWear {
            ball: loaded.ball,
            damage: 1680,
        };
        assert_eq!(
            claim_ball(Some("enderio:soularium_grinding_ball"), 2, Some(worn)),
            (Some(worn), 2)
        );
        // A non-ball item is never claimed, nor is an empty slot.
        assert_eq!(claim_ball(Some("minecraft:coal"), 2, None), (None, 2));
        assert_eq!(claim_ball(None, 0, None), (None, 0));
        // Vanilla flint is a declared ball: the last one loads and empties the slot.
        let (flint, left) = claim_ball(Some("minecraft:flint"), 1, None);
        assert_eq!(left, 0);
        assert_eq!(flint.expect("flint loads").ball.id, "minecraft:flint");
    }

    #[test]
    fn the_ball_line_names_the_loaded_ball_and_its_wear() {
        assert_eq!(ball_line(None), "Grinding ball: none");
        let ball = ball_named("enderio:dark_steel_grinding_ball");
        let wear = BallWear { ball, damage: 1680 };
        assert_eq!(
            ball_line(Some(&wear)),
            "Grinding ball: enderio:dark_steel_grinding_ball worn 1680/125000 (123320 FE left)"
        );
    }

    #[test]
    fn the_sag_mill_spends_its_usage_until_the_recipe_is_done() {
        // The carried coal recipe costs 2,400 FE at 20 FE per tick: 120 ticks
        // to the recipe's total, then made.
        let mut progress = 0;
        let mut energy = 64_000;
        for _ in 0..119 {
            let step = machine_tick(progress, energy, 2400, SAG_MILL_USAGE);
            assert!(!step.made);
            progress = step.progress;
            energy = step.energy;
        }
        let last = machine_tick(progress, energy, 2400, SAG_MILL_USAGE);
        assert!(last.made);
        assert_eq!(last.energy, SAG_MILL_CAPACITY - 2400);
        // The defaults are upstream's EnergyConfig row.
        assert_eq!(SAG_MILL_CAPACITY, 64_000);
        assert_eq!(SAG_MILL_USAGE, 20);
        // The input, the four outputs and the grinding-ball slot; the
        // capacitor slot upstream adds is not ported.
        assert_eq!(SAG_SLOTS, 6);
        assert_eq!(SAG_GRINDING_BALL_SLOT, 5);
        assert_eq!(SAG_OUTPUT_SLOTS, 4);
    }

    #[test]
    fn the_sag_screen_places_every_machine_slot_and_hides_none() {
        let layout = sag_screen_layout();
        assert_eq!(layout.len(), SAG_SLOTS);
        assert_eq!(
            layout,
            vec![
                Some([80.0, 28.0]),
                Some([49.0, 75.0]),
                Some([70.0, 75.0]),
                Some([91.0, 75.0]),
                Some([112.0, 75.0]),
                Some([122.0, 39.0]),
            ]
        );
        assert!(
            layout.iter().all(Option::is_some),
            "no machine slot is hidden"
        );
        // Every machine slot sits above the player inventory.
        let lowest = layout
            .iter()
            .flatten()
            .map(|at| at[1])
            .fold(0.0_f32, f32::max);
        assert!(
            lowest + 16.0 <= SAG_SCREEN_INVENTORY_Y,
            "a machine slot overlaps the player inventory"
        );
    }

    #[test]
    fn the_sag_arrow_reads_progress_over_total_and_clamps() {
        assert_eq!(sag_progress_fraction(0, 0), 0.0);
        assert_eq!(sag_progress_fraction(0, 2400), 0.0);
        assert_eq!(sag_progress_fraction(1200, 2400), 0.5);
        assert_eq!(sag_progress_fraction(2400, 2400), 1.0);
        // A stale progress past the recipe or a negative read never overdraws.
        assert_eq!(sag_progress_fraction(3000, 2400), 1.0);
        assert_eq!(sag_progress_fraction(-5, 2400), 0.0);
    }

    #[test]
    fn the_sag_menu_data_carries_progress_and_total_capped_to_the_wire() {
        let mut data = Vec::new();
        assert!(sag_write_data(&mut data, 800, 2400));
        assert_eq!(data, [800, 2400]);
        // The same values write nothing (the tick stays Unchanged).
        assert!(!sag_write_data(&mut data, 800, 2400));
        assert!(sag_write_data(&mut data, 20, 2400));
        assert_eq!(data, [20, 2400]);
        // The wire is 16-bit: a larger value is capped, never wrapped.
        assert!(sag_write_data(&mut data, 70_000, 90_000));
        assert_eq!(data, [i32::from(i16::MAX), i32::from(i16::MAX)]);
        assert_eq!(data.len(), SAG_DATA_SLOTS);
    }
}
