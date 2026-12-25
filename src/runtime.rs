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
// The capacitor family
// ---------------------------------------------------------------------------

/// One carried capacitor: the item id and the modifier level its data
/// carries. Upstream `EIOItems` registers `basic_capacitor` with
/// `CapacitorData.simple(1)`, `double_layer_capacitor` with 2 and
/// `octadic_capacitor` with 3: every modifier reads the same base.
pub const CAPACITORS: [(&str, u32); 3] = [
    ("enderio:basic_capacitor", 1),
    ("enderio:double_layer_capacitor", 2),
    ("enderio:octadic_capacitor", 3),
];

/// The level a capacitor item carries, upstream `CapacitorData.getModifier`'s
/// base: 0 for no capacitor (an empty slot, or any item that is not one),
/// 1/2/3 for the carried items.
pub fn capacitor_level(item: Option<&str>) -> u32 {
    let Some(item) = item else {
        return 0;
    };
    CAPACITORS
        .iter()
        .find(|(id, _)| *id == item)
        .map_or(0, |(_, level)| *level)
}

/// The level a scaling formula reads: no capacitor keeps the base (level 1)
/// so the machine still runs - a recorded deviation, as upstream's
/// `CapacitorSupport.REQUIRED` machines do nothing without one.
fn scaling_level(level: u32) -> u32 {
    level.max(1)
}

/// Upstream `QuadraticScalable`: `base * level^2`, the shape a machine's
/// energy capacity and energy use scale with. No capacitor (level 0) keeps
/// the base so the machine still runs: a recorded deviation, as upstream's
/// `CapacitorSupport.REQUIRED` machines do nothing without one.
pub fn capacitor_quadratic(base: u32, level: u32) -> u32 {
    let level = scaling_level(level);
    base.saturating_mul(level).saturating_mul(level)
}

/// Upstream `LinearScalable`: `base * level` (the Stirling generator's
/// burning energy generation).
pub fn capacitor_linear(base: u32, level: u32) -> u32 {
    base.saturating_mul(scaling_level(level))
}

/// Upstream `SteppedScalable`: `base + step * level` (the Stirling
/// generator's fuel efficiency; no capacitor is upstream's 0 level).
pub fn capacitor_stepped(base: u32, step: u32, level: u32) -> u32 {
    base.saturating_add(step.saturating_mul(level))
}

/// A machine's energy bar as the menu data crosses it: stored over capacity
/// in per-mille, because the pin's menu data is a 16-bit int and a
/// capacitor-scaled capacity (576,000 FE) does not fit. A zero capacity is
/// empty.
pub fn energy_permille(energy: u32, capacity: u32) -> u32 {
    if capacity == 0 {
        return 0;
    }
    ((energy.min(capacity) as u64 * 1000) / capacity as u64) as u32
}

/// The energy bar's filled fraction from its per-mille data, clamped to the
/// widget.
pub fn energy_bar_fraction(permille: i32) -> f32 {
    (permille.max(0) as f32 / 1000.0).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// The alloy smelter: the first machine
// ---------------------------------------------------------------------------

/// The alloy smelter's input slots (upstream
/// `AlloySmelterBlockEntity.INPUTS`, three slots).
pub const ALLOY_INPUT_SLOTS: usize = 3;

/// The alloy smelter's output slot, after the three inputs.
pub const ALLOY_OUTPUT_SLOT: usize = ALLOY_INPUT_SLOTS;

/// The alloy smelter's capacitor slot, upstream's inventory layout
/// `capacitor()`: the machine slot after the output.
pub const ALLOY_CAPACITOR_SLOT: usize = ALLOY_OUTPUT_SLOT + 1;

/// The machine's slots in container order: three inputs, the output, then the
/// capacitor.
pub const ALLOY_SLOTS: usize = ALLOY_CAPACITOR_SLOT + 1;

/// Upstream `EnergyConfig.ALLOY_SMELTER_CAPACITY` (64,000 uI): the machine's
/// energy buffer, as the pin's `ModEnergyBuffer` reads its saved `energy`.
pub const ALLOY_SMELTER_CAPACITY: u32 = 64_000;

/// Upstream `EnergyConfig.ALLOY_SMELTER_USAGE` (20 uI per tick): what one
/// crafting tick draws from the buffer.
pub const ALLOY_SMELTER_USAGE: u32 = 20;

/// The recipe type the carried `data/enderio/recipe/alloy_smelting` files
/// declare (upstream `EIORecipes.ALLOY_SMELTING`).
pub const ALLOY_RECIPE_TYPE: &str = "enderio:alloy_smelting";

/// Upstream `EnergyConfig.ALLOY_SMELTER_VANILLA_ITEM_ENERGY` (1,500 uI): what
/// one folded-in vanilla smelting craft costs.
pub const ALLOY_SMELTER_VANILLA_ITEM_ENERGY: u32 = 1_500;

/// The saved compound key of the smelter's mode (upstream
/// `MachineNBTKeys.MACHINE_MODE`): an int ordinal, `0` furnace, `1` all, `2` alloys.
pub const ALLOY_MODE_KEY: &str = "Mode";

/// Upstream `AlloySmelterMode` (`content/machines/alloy/AlloySmelterMode`):
/// which recipes the alloy smelter accepts. Its `canSmelt`/`canAlloy` pair
/// decides between vanilla smelting recipes and alloy smelting ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlloySmelterMode {
    /// Only performs smelting recipes (upstream `FURNACE`).
    Furnace,
    /// Performs smelting and alloying (upstream `ALL`).
    All,
    /// Only performs alloying (upstream `ALLOYS`).
    Alloys,
}

/// The mode a fresh smelter runs: upstream's field initializer
/// `AlloySmelterMode.ALL`.
pub const ALLOY_MODE_DEFAULT: AlloySmelterMode = AlloySmelterMode::All;

impl AlloySmelterMode {
    /// The mode's upstream ordinal: its `ByIdMap` id and the `Mode` int the
    /// block entity saves.
    pub const fn saved(self) -> i32 {
        match self {
            AlloySmelterMode::Furnace => 0,
            AlloySmelterMode::All => 1,
            AlloySmelterMode::Alloys => 2,
        }
    }

    /// The mode a saved id reads: upstream `loadAdditional` indexes `values()`
    /// and keeps the field default (ALL) for an id it does not know; an absent
    /// tag is the default too.
    pub fn from_saved(id: i32) -> AlloySmelterMode {
        match id {
            0 => AlloySmelterMode::Furnace,
            2 => AlloySmelterMode::Alloys,
            _ => ALLOY_MODE_DEFAULT,
        }
    }

    /// The mode's upstream serialized name (`StringRepresentable`).
    pub const fn name(self) -> &'static str {
        match self {
            AlloySmelterMode::Furnace => "furnace",
            AlloySmelterMode::All => "all",
            AlloySmelterMode::Alloys => "alloys",
        }
    }

    /// The mode a name reads, for a command or a readout.
    pub fn named(name: &str) -> Option<AlloySmelterMode> {
        match name {
            "furnace" => Some(AlloySmelterMode::Furnace),
            "all" => Some(AlloySmelterMode::All),
            "alloys" => Some(AlloySmelterMode::Alloys),
            _ => None,
        }
    }

    /// Upstream `canSmelt()`: accepts vanilla smelting recipes (FURNACE, ALL).
    pub const fn can_smelt(self) -> bool {
        !matches!(self, AlloySmelterMode::Alloys)
    }

    /// Upstream `canAlloy()`: accepts alloy smelting recipes (ALL, ALLOYS).
    pub const fn can_alloy(self) -> bool {
        !matches!(self, AlloySmelterMode::Furnace)
    }
}

/// Whether a mode accepts a recipe, upstream
/// `AlloySmeltingMachineTaskHost.findRecipe`: a folded-in vanilla smelting
/// recipe needs `canSmelt()`, an alloy one `canAlloy()`.
pub fn alloy_mode_accepts(mode: AlloySmelterMode, smelting: bool) -> bool {
    if smelting {
        mode.can_smelt()
    } else {
        mode.can_alloy()
    }
}

/// Upstream `AlloySmelterBlockEntity.canAcceptTask()`: `hasEnergy() &&
/// !isRedstoneBlocked()`. The task host asks it before starting a craft, and
/// upstream's `serverTick` runs the host only while `canAct()` - so a smelter
/// with no FE or with a blocking redstone control makes no progress, and an
/// unfinished craft keeps its progress until the control allows action again.
pub fn alloy_can_accept_task(energy: u32, control: RedstoneControl, has_signal: bool) -> bool {
    energy > 0 && machine_can_act(control, has_signal)
}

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
    /// Whether this is a vanilla smelting recipe folded into the smelter
    /// (upstream `AlloySmeltingRecipe.isSmelting`): up to three matching input
    /// items are consumed and the output multiplies by them.
    pub smelting: bool,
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

/// One craft's output: the item, how many it makes and how many input items
/// it takes (a smelting recipe's output multiplies by up to three).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlloyCraft {
    pub output: String,
    pub output_count: u32,
    /// The input items consumed (a smelting recipe's multiplier; 1 otherwise).
    pub consumed: u32,
}

/// The input items a smelting recipe takes, upstream
/// `prepareToDetermineOutputs`: the matching slots from the last to the first,
/// up to three items in all.
fn smelting_consumed(inputs: &[Option<MachineSlot>], ingredient: &AlloyInput) -> u32 {
    let mut consumed = 0;
    for slot in inputs.iter().rev().flatten() {
        if ingredient.items.iter().any(|id| id == &slot.item) {
            consumed += (3 - consumed).min(slot.count);
        }
    }
    consumed
}

/// What one craft of `recipe` makes from these inputs, or `None` when they do
/// not match it (upstream `AlloySmeltingRecipe.matches` then
/// `prepareToDetermineOutputs`): an alloy recipe's multiset match; a smelting
/// recipe's "every non-empty slot matches its one ingredient, at least one is
/// there", whose output multiplies by the up-to-three items it consumes.
pub fn alloy_craft(inputs: &[Option<MachineSlot>], recipe: &AlloyRecipe) -> Option<AlloyCraft> {
    if recipe.smelting {
        let ingredient = recipe.inputs.first()?;
        if ingredient.items.is_empty() {
            return None;
        }
        let mut any = false;
        for slot in inputs.iter().flatten() {
            if !ingredient.items.iter().any(|id| id == &slot.item) {
                return None;
            }
            any = true;
        }
        if !any {
            return None;
        }
        let consumed = smelting_consumed(inputs, ingredient);
        return Some(AlloyCraft {
            output: recipe.output.clone(),
            output_count: recipe.output_count * consumed,
            consumed,
        });
    }
    alloy_assignment(inputs, recipe)?;
    Some(AlloyCraft {
        output: recipe.output.clone(),
        output_count: recipe.output_count,
        consumed: 1,
    })
}

/// Whether the input slots hold exactly the items a recipe wants, in any slot
/// order and with at least its counts (upstream `AlloySmeltingRecipe.matches`,
/// with the counts `SizedIngredient` checks).
pub fn alloy_matches(inputs: &[Option<MachineSlot>], recipe: &AlloyRecipe) -> bool {
    alloy_craft(inputs, recipe).is_some()
}

/// Whether the output slot can take one craft's output: empty, or the same
/// item with room up to a full stack.
pub fn alloy_output_fits(output: Option<&MachineSlot>, craft: &AlloyCraft) -> bool {
    match output {
        None => true,
        Some(slot) => {
            slot.item == craft.output && slot.count + craft.output_count <= MACHINE_STACK_LIMIT
        }
    }
}

/// A full stack: the limit the output check applies (the carried alloy outputs
/// are all stackable materials).
pub const MACHINE_STACK_LIMIT: u32 = 64;

/// Take one craft's inputs from their slots (upstream
/// `AlloySmeltingMachineTask.consumeInputs`): an alloy recipe takes each
/// ingredient's count from its matched slot; a smelting recipe takes its
/// consumed items from the last matching slot first.
pub fn alloy_consume(inputs: &mut [Option<MachineSlot>], recipe: &AlloyRecipe) {
    if recipe.smelting {
        let Some(ingredient) = recipe.inputs.first() else {
            return;
        };
        let mut left = smelting_consumed(inputs, ingredient);
        for slot in inputs.iter_mut().rev() {
            if left == 0 {
                break;
            }
            let Some(inner) = slot.as_mut() else {
                continue;
            };
            if !ingredient.items.iter().any(|id| id == &inner.item) {
                continue;
            }
            let taken = left.min(inner.count);
            inner.count -= taken;
            left -= taken;
            if inner.count == 0 {
                *slot = None;
            }
        }
        return;
    }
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
/// has consumed, then the recipe's total FE, then the energy bar in per-mille.
/// The pin's menu data crosses as 16-bit values (vanilla `ContainerData`),
/// which every carried recipe fits (the largest is 5,600 FE).
pub const ALLOY_DATA_PROGRESS: usize = 0;
pub const ALLOY_DATA_TOTAL: usize = 1;
pub const ALLOY_DATA_ENERGY: usize = 2;
/// The mode's saved id: what the widget draws and a press reads.
pub const ALLOY_DATA_MODE: usize = 3;
/// The redstone control's id: what the picker draws and a press reads.
pub const ALLOY_DATA_REDSTONE: usize = 4;
/// The IO configuration's two packed wire values and the overlay's open flag,
/// the slots the shared IO widget reads on every machine screen.
pub const ALLOY_DATA_IO_A: usize = 5;
pub const ALLOY_DATA_IO_B: usize = 6;
pub const ALLOY_DATA_IO_OPEN: usize = 7;
/// The machine state set as a bit mask over [`MachineState`]: what the
/// activity indicator draws and tooltips (upstream `AlloySmelterMenu`'s
/// `getMachineStates`, the same set the SAG mill's menu carries).
pub const ALLOY_DATA_STATES: usize = 8;
pub const ALLOY_DATA_SLOTS: usize = 9;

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

/// Each machine slot's screen position, in container order (inputs, output,
/// capacitor): upstream `AlloySmelterMenu.addSlots` puts input 0 at (55, 38),
/// input 1 at (80, 28), input 2 at (104, 38), the output at (80, 79) and the
/// capacitor at (8, 89); this port appends the capacitor last, a recorded
/// order deviation.
pub const ALLOY_SCREEN_SLOTS: [[f32; 2]; ALLOY_SLOTS] = [
    [55.0, 38.0],
    [80.0, 28.0],
    [104.0, 38.0],
    [80.0, 79.0],
    [8.0, 89.0],
];

/// The progress arrow's box on the screen, `[x, y, width, height]`: between
/// the two input columns and above the output slot. Upstream draws two
/// bottom-up `NewProgressWidget`s at (56, 56) and (104, 56); this subset draws
/// one horizontal arrow (a recorded deviation: no custom GUI texture).
pub const ALLOY_ARROW: [f32; 4] = [56.0, 48.0, 64.0, 8.0];

/// The energy bar's box on the screen, `[x, y, width, height]`: upstream
/// `NewCapacitorEnergyWidget` at (7, 27), filled bottom-up.
pub const ALLOY_ENERGY_BAR: [f32; 4] = [7.0, 27.0, 9.0, 42.0];

/// The mode widget's box on the screen, `[x, y, width, height]`: upstream
/// `AlloySmelterScreen` puts its `AlloySmelterModeWidget` at
/// `(imageWidth - 6 - 16, 6 + 55)`, 16 x 16.
pub const ALLOY_MODE_WIDGET: [f32; 4] = [154.0, 61.0, 16.0, 16.0];

// The widget stays inside the panel.
const _: () = assert!(ALLOY_MODE_WIDGET[0] + ALLOY_MODE_WIDGET[2] <= ALLOY_SCREEN_WIDTH);
const _: () = assert!(ALLOY_MODE_WIDGET[1] + ALLOY_MODE_WIDGET[3] <= ALLOY_SCREEN_HEIGHT);

/// Whether a press at panel point `at` is on the mode widget (its whole 16x16
/// box, as upstream's button is).
pub fn alloy_mode_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = ALLOY_MODE_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The redstone picker's box on the smelter screen, `[x, y, width, height]`:
/// upstream `AlloySmelterScreen` puts its `RedstoneControlPickerWidget` at
/// `(imageWidth - 6 - 16, 6 + 55 - (16 + 2))`, one button above the mode widget.
pub const ALLOY_REDSTONE_WIDGET: [f32; 4] = [154.0, 43.0, 16.0, 16.0];

// The picker stays inside the panel.
const _: () = assert!(ALLOY_REDSTONE_WIDGET[0] + ALLOY_REDSTONE_WIDGET[2] <= ALLOY_SCREEN_WIDTH);
const _: () = assert!(ALLOY_REDSTONE_WIDGET[1] + ALLOY_REDSTONE_WIDGET[3] <= ALLOY_SCREEN_HEIGHT);

/// Whether a press at panel point `at` is on the redstone picker (its whole
/// 16x16 box, as upstream's button is).
pub fn alloy_redstone_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = ALLOY_REDSTONE_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The menu button id base of the smelter's redstone picker. Both screen
/// widgets share the one menu-button channel: the mode widget keeps its saved
/// ordinals `0..=2`, so the picker's four modes are `4..=7`.
pub const ALLOY_REDSTONE_BUTTON_BASE: i32 = 4;
/// The last redstone picker button id (`never_active`).
pub const ALLOY_REDSTONE_BUTTON_LAST: i32 = ALLOY_REDSTONE_BUTTON_BASE + 3;

/// The activity indicator's box on the smelter screen, `[x, y, width,
/// height]`: upstream `AlloySmelterScreen.init`'s
/// `new ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`,
/// 16 x 16 - the same widget and position the SAG mill's screen carries.
pub const ALLOY_ACTIVITY_WIDGET: [f32; 4] = [153.0, 89.0, 16.0, 16.0];

// The indicator stays inside the panel.
const _: () = assert!(ALLOY_ACTIVITY_WIDGET[0] + ALLOY_ACTIVITY_WIDGET[2] <= ALLOY_SCREEN_WIDTH);
const _: () = assert!(ALLOY_ACTIVITY_WIDGET[1] + ALLOY_ACTIVITY_WIDGET[3] <= ALLOY_SCREEN_HEIGHT);

/// Whether the mouse at panel point `at` is over the smelter's activity
/// indicator (its whole 16x16 box, as upstream's `AbstractWidget` hover is).
pub fn alloy_activity_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = ALLOY_ACTIVITY_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The mode one press of the widget moves to: upstream `BaseEnumPickerWidget`
/// cycles its enum in declaration order on a left click and backwards on a
/// right (`selectNext(button != RIGHT)`).
pub fn alloy_mode_next(current: AlloySmelterMode, backwards: bool) -> AlloySmelterMode {
    let step = if backwards { 2 } else { 1 };
    AlloySmelterMode::from_saved((current.saved() + step) % 3)
}

/// The widget's inner colour per mode, so the drawn frame says which mode is
/// active at a glance: orange furnace, green all, purple alloys.
pub fn alloy_mode_fill(mode: AlloySmelterMode) -> u32 {
    match mode {
        AlloySmelterMode::Furnace => 0xFFD0_7020,
        AlloySmelterMode::All => 0xFF3C_A53C,
        AlloySmelterMode::Alloys => 0xFF7A_40C0,
    }
}

/// The one-character label drawn inside the widget: `F` furnace, `A` all,
/// `Y` alloys (the names' unique initials; `all` owns the `A`).
pub fn alloy_mode_label(mode: AlloySmelterMode) -> &'static str {
    match mode {
        AlloySmelterMode::Furnace => "F",
        AlloySmelterMode::All => "A",
        AlloySmelterMode::Alloys => "Y",
    }
}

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

/// One alloy smelter menu write's values: what the eight data slots carry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlloyMenuData {
    /// FE the current craft has consumed.
    pub progress: u32,
    /// The recipe's total FE.
    pub total: u32,
    /// The energy buffer, for the energy bar's per-mille.
    pub energy: u32,
    /// The mode widget's saved setting.
    pub mode: AlloySmelterMode,
    /// The redstone control saved on the machine.
    pub control: RedstoneControl,
    /// The per-face IO configuration saved on the machine.
    pub io: MachineIOConfig,
    /// Whether the IO overlay is open.
    pub io_open: bool,
    /// The machine state set's mask: what the activity indicator draws.
    pub states: u16,
}

/// Write the menu's data slots into `data`, growing it to the declared count:
/// the consumed FE, the recipe's total, the energy bar in per-mille, the
/// mode's saved id and the redstone control's id, capped to the 16-bit wire.
/// Answers whether anything changed (so the tick only asks for a writeback
/// when it did).
pub fn alloy_write_data(data: &mut Vec<i32>, menu: &AlloyMenuData) -> bool {
    write_menu_data(
        data,
        ALLOY_DATA_SLOTS,
        &[
            menu.progress,
            menu.total,
            energy_permille(menu.energy, ALLOY_SMELTER_CAPACITY),
            menu.mode.saved().max(0) as u32,
            menu.control.saved().max(0) as u32,
            menu.io.saved_a() as u32,
            menu.io.saved_b() as u32,
            u32::from(menu.io_open),
            menu.states as u32,
        ],
    )
}

/// The IO configuration an alloy smelter menu data snapshot carries.
pub fn alloy_io_config(data: &[i32]) -> MachineIOConfig {
    io_config_from(data, ALLOY_DATA_IO_A, ALLOY_DATA_IO_B)
}

/// Whether an alloy smelter menu data snapshot says the IO overlay is open.
pub fn alloy_io_open(data: &[i32]) -> bool {
    io_open_from(data, ALLOY_DATA_IO_OPEN)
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
/// the machine slot after the input and four outputs.
pub const SAG_GRINDING_BALL_SLOT: usize = SAG_OUTPUT_FIRST + SAG_OUTPUT_SLOTS;

/// The SAG mill's capacitor slot, upstream's inventory layout `capacitor()`:
/// the machine slot after the grinding ball.
pub const SAG_CAPACITOR_SLOT: usize = SAG_GRINDING_BALL_SLOT + 1;

/// The machine's slots in container order: the input, four outputs, the
/// grinding-ball slot and the capacitor.
pub const SAG_SLOTS: usize = SAG_CAPACITOR_SLOT + 1;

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
/// consumed, then the recipe's total FE, then the energy bar in per-mille, then
/// the redstone control's saved id, then the grinding ball's remaining wear in
/// per-mille and its data-map index plus one (0 = no ball). The pin's menu data
/// crosses as 16-bit values (vanilla `ContainerData`), which every carried
/// recipe fits (the carried sag recipes are 2,400 FE) and an index of nine
/// balls does.
pub const SAG_DATA_PROGRESS: usize = 0;
pub const SAG_DATA_TOTAL: usize = 1;
pub const SAG_DATA_ENERGY: usize = 2;
/// The redstone control's id: what the picker draws and a press reads.
pub const SAG_DATA_REDSTONE: usize = 3;
/// The grinding ball's remaining wear in per-mille: what the durability widget
/// fills its bar from (0 = no ball, 1000 = a fresh one).
pub const SAG_DATA_BALL: usize = 4;
/// The loaded ball's index in [`GRINDING_BALLS`] plus one: a data slot is an
/// int, so it cannot carry the id string the widget's tooltip names.
pub const SAG_DATA_BALL_KIND: usize = 5;
/// The machine state set as a bit mask over [`MachineState`]: what the
/// activity indicator draws and tooltips.
pub const SAG_DATA_STATES: usize = 6;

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
/// outputs, the grinding ball, the capacitor): upstream `SagMillMenu.addSlots`
/// puts the input at (80, 28), the outputs at (49, 75), (70, 75), (91, 75) and
/// (112, 75), the grinding-ball slot at (122, 39) and the capacitor at
/// (8, 89); this port appends the capacitor last, a recorded order deviation.
pub const SAG_SCREEN_SLOTS: [[f32; 2]; SAG_SLOTS] = [
    [80.0, 28.0],
    [49.0, 75.0],
    [70.0, 75.0],
    [91.0, 75.0],
    [112.0, 75.0],
    [122.0, 39.0],
    [8.0, 89.0],
];

/// The progress bar's box on the screen, `[x, y, width, height]`: upstream
/// `SagMillScreen` adds a top-down progress widget 16 x 24 at (80, 47); this
/// subset draws a vertical bar there (a recorded deviation: no custom GUI
/// texture).
pub const SAG_ARROW: [f32; 4] = [80.0, 47.0, 16.0, 24.0];

/// The energy bar's box on the screen, `[x, y, width, height]`: upstream
/// `NewCapacitorEnergyWidget` at (7, 27), filled bottom-up.
pub const SAG_ENERGY_BAR: [f32; 4] = [7.0, 27.0, 9.0, 42.0];

/// The redstone picker's box on the mill screen, `[x, y, width, height]`:
/// upstream `SagMillScreen.init` puts its `RedstoneControlPickerWidget` at
/// `(leftPos + imageWidth - 6 - 16, topPos + 6 + 55)`, 16 x 16.
pub const SAG_REDSTONE_WIDGET: [f32; 4] = [154.0, 61.0, 16.0, 16.0];

/// The grinding-ball durability widget's box on the mill screen,
/// `[x, y, width, height]`: upstream `SagMillScreen.init`'s
/// `new GrindingBallWidget(142 + leftPos, 39 + topPos)`, 4 x 16.
pub const SAG_BALL_WIDGET: [f32; 4] = [142.0, 39.0, 4.0, 16.0];

// The picker and the ball bar stay inside the panel.
const _: () = assert!(SAG_REDSTONE_WIDGET[0] + SAG_REDSTONE_WIDGET[2] <= SAG_SCREEN_WIDTH);
const _: () = assert!(SAG_REDSTONE_WIDGET[1] + SAG_REDSTONE_WIDGET[3] <= SAG_SCREEN_HEIGHT);
const _: () = assert!(SAG_BALL_WIDGET[0] + SAG_BALL_WIDGET[2] <= SAG_SCREEN_WIDTH);
const _: () = assert!(SAG_BALL_WIDGET[1] + SAG_BALL_WIDGET[3] <= SAG_SCREEN_HEIGHT);

/// Whether a press at panel point `at` is on the redstone picker (its whole
/// 16x16 box, as upstream's button is).
pub fn sag_redstone_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = SAG_REDSTONE_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// Whether the mouse at panel point `at` is over the grinding-ball durability
/// widget (its whole 4x16 box, as upstream's `AbstractWidget` hover is).
pub fn sag_ball_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = SAG_BALL_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The grinding-ball bar's top offset in pixels from its remaining per-mille:
/// upstream `GrindingBallWidget.renderWidget`'s
/// `yOffset = (int) Math.ceil(height * (1.0f - durability))`, where
/// `durability` is the remaining fraction [`BallWear::remaining_fraction`]
/// reads. A missing ball (0 per-mille) offsets the whole height (the bar is
/// empty), a fresh one (1000) offsets nothing (the bar is full).
pub fn sag_ball_offset(permille: i32) -> f32 {
    let remaining = permille.clamp(0, 1000) as f32 / 1000.0;
    (SAG_BALL_WIDGET[3] * (1.0 - remaining)).ceil()
}

/// The activity indicator's box on the mill screen, `[x, y, width, height]`:
/// upstream `SagMillScreen.init`'s
/// `new ActivityWidget(leftPos + 153, topPos + 89, menu::getMachineStates, true)`,
/// 16 x 16.
pub const SAG_ACTIVITY_WIDGET: [f32; 4] = [153.0, 89.0, 16.0, 16.0];

// The indicator stays inside the panel.
const _: () = assert!(SAG_ACTIVITY_WIDGET[0] + SAG_ACTIVITY_WIDGET[2] <= SAG_SCREEN_WIDTH);
const _: () = assert!(SAG_ACTIVITY_WIDGET[1] + SAG_ACTIVITY_WIDGET[3] <= SAG_SCREEN_HEIGHT);

/// Whether the mouse at panel point `at` is over the activity indicator (its
/// whole 16x16 box, as upstream's `AbstractWidget` hover is).
pub fn sag_activity_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = SAG_ACTIVITY_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// Upstream `MachineStateType`: the icon class the activity widget draws for a
/// state, declared with its priority. The widget draws the state with the
/// *highest* priority number, so DISABLED (redstone) outranks ERROR, which
/// outranks IDLE, which outranks ACTIVE.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MachineStateType {
    Active,
    Idle,
    Error,
    Disabled,
}

impl MachineStateType {
    /// Every type, in upstream's declaration order (the icon order).
    pub const ALL: [MachineStateType; 4] = [
        MachineStateType::Active,
        MachineStateType::Idle,
        MachineStateType::Error,
        MachineStateType::Disabled,
    ];

    /// Upstream's declared priority: ACTIVE 0, IDLE 1, ERROR 2, DISABLED 3.
    pub fn priority(self) -> i32 {
        match self {
            MachineStateType::Active => 0,
            MachineStateType::Idle => 1,
            MachineStateType::Error => 2,
            MachineStateType::Disabled => 3,
        }
    }

    /// The type's upstream serialized name.
    pub fn name(self) -> &'static str {
        match self {
            MachineStateType::Active => "active",
            MachineStateType::Idle => "idle",
            MachineStateType::Error => "error",
            MachineStateType::Disabled => "disabled",
        }
    }
}

/// One upstream `MachineState` instance the SAG mill can report, in the
/// declaration order this port lists them in its tooltip (upstream's set has
/// no defined order; this port's is deterministic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineState {
    /// `MachineState.ACTIVE`: the machine is acting (`isActive()`).
    Active,
    /// `MachineState.EMPTY_INPUT`: no recipe matches the input.
    EmptyInput,
    /// `MachineState.NO_POWER`: the energy buffer is empty.
    NoPower,
    /// `MachineState.FULL_OUTPUT`: a finished craft waits for output room.
    FullOutput,
    /// `MachineState.FULL_POWER`: the energy buffer is full.
    FullPower,
    /// `MachineState.REDSTONE`: the redstone control blocks action.
    Redstone,
}

impl MachineState {
    /// Every state, in the tooltip order.
    pub const ALL: [MachineState; 6] = [
        MachineState::Active,
        MachineState::EmptyInput,
        MachineState::NoPower,
        MachineState::FullOutput,
        MachineState::FullPower,
        MachineState::Redstone,
    ];

    /// The icon class upstream gives this instance.
    pub fn kind(self) -> MachineStateType {
        match self {
            MachineState::Active => MachineStateType::Active,
            MachineState::EmptyInput => MachineStateType::Idle,
            MachineState::NoPower | MachineState::FullOutput | MachineState::FullPower => {
                MachineStateType::Error
            }
            MachineState::Redstone => MachineStateType::Disabled,
        }
    }

    /// The state's bit in the menu data slot.
    pub fn bit(self) -> u16 {
        match self {
            MachineState::Active => 1,
            MachineState::EmptyInput => 2,
            MachineState::NoPower => 4,
            MachineState::FullOutput => 8,
            MachineState::FullPower => 32,
            MachineState::Redstone => 16,
        }
    }

    /// The tooltip line upstream's `MachinesLang` shows for it (its en_us
    /// English text; this port carries no lang key for it).
    pub fn name(self) -> &'static str {
        match self {
            MachineState::Active => "The machine is active",
            MachineState::EmptyInput => "There is no item in the input",
            MachineState::NoPower => "There is not enough power to use the machine",
            MachineState::FullOutput => "There is not enough room for the output",
            MachineState::FullPower => "The energy storage is full",
            MachineState::Redstone => "The machine is blocked by redstone",
        }
    }

    /// The states a mask carries, in [`MachineState::ALL`] order.
    pub fn from_mask(mask: u16) -> Vec<MachineState> {
        MachineState::ALL
            .into_iter()
            .filter(|state| mask & state.bit() != 0)
            .collect()
    }
}

/// The mask of a state list: the menu data slot's form of a state set.
pub fn machine_state_mask(states: &[MachineState]) -> u16 {
    let mut mask = 0;
    for state in states {
        mask |= state.bit();
    }
    mask
}

/// A machine's state set for one tick, upstream
/// `MachineBlockEntity::getMachineStates` as its subclasses update it - the
/// SAG mill's and the alloy smelter's alike: ACTIVE while `isActive()`
/// (`canAct && hasEnergy && hasTask`), EMPTY_INPUT while no recipe matches the
/// input, NO_POWER while the buffer is empty, FULL_OUTPUT while a finished
/// craft waits for output room, REDSTONE while the control blocks action.
pub fn machine_states(
    can_act: bool,
    has_energy: bool,
    has_task: bool,
    input_matches: bool,
    output_full: bool,
) -> u16 {
    let mut states = Vec::new();
    if sag_powered(can_act, has_energy, has_task) {
        states.push(MachineState::Active);
    }
    if !input_matches {
        states.push(MachineState::EmptyInput);
    }
    if !has_energy {
        states.push(MachineState::NoPower);
    }
    if output_full {
        states.push(MachineState::FullOutput);
    }
    if !can_act {
        states.push(MachineState::Redstone);
    }
    machine_state_mask(&states)
}

/// The state the indicator draws from a mask: the highest priority number,
/// ties keeping the earlier state in [`MachineState::ALL`] order.
pub fn activity_state(mask: u16) -> Option<MachineState> {
    let mut best: Option<MachineState> = None;
    for state in MachineState::from_mask(mask) {
        let outranks =
            best.is_none_or(|current| state.kind().priority() > current.kind().priority());
        if outranks {
            best = Some(state);
        }
    }
    best
}

/// The icon class drawn for a mask: the state's class, or IDLE when the set
/// is empty (upstream's `prio == null` fallback).
pub fn activity_type(mask: u16) -> MachineStateType {
    activity_state(mask).map_or(MachineStateType::Idle, MachineState::kind)
}

/// The indicator's fill colour per icon class, so the drawn frame says the
/// state at a glance: green active, grey idle, red error, dark red disabled.
pub fn activity_fill(kind: MachineStateType) -> u32 {
    match kind {
        MachineStateType::Active => 0xFF55_FF55,
        MachineStateType::Idle => 0xFFA0_A0A0,
        MachineStateType::Error => 0xFFFF_5555,
        MachineStateType::Disabled => 0xFFB0_0000,
    }
}

/// The one-character label drawn inside the indicator: the class's initial.
pub fn activity_label(kind: MachineStateType) -> &'static str {
    match kind {
        MachineStateType::Active => "A",
        MachineStateType::Idle => "I",
        MachineStateType::Error => "!",
        MachineStateType::Disabled => "R",
    }
}

/// The indicator's tooltip lines, upstream `ActivityWidget.updateTooltip`:
/// every state's line, except ACTIVE when more than one state is set; an
/// empty set shows IDLE.
pub fn activity_tooltip(mask: u16) -> Vec<String> {
    let states = MachineState::from_mask(mask);
    let lines: Vec<String> = states
        .iter()
        .filter(|state| states.len() <= 1 || state.kind() != MachineStateType::Active)
        .map(|state| state.name().to_owned())
        .collect();
    if lines.is_empty() {
        vec!["The machine is idle".to_owned()]
    } else {
        lines
    }
}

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
fn write_menu_data(data: &mut Vec<i32>, slots: usize, values: &[u32]) -> bool {
    let cap = i16::MAX as u32;
    let wanted: Vec<i32> = values
        .iter()
        .take(slots)
        .map(|&value| value.min(cap) as i32)
        .collect();
    let mut changed = data.len() != slots;
    data.resize(slots, 0);
    for (slot, &value) in wanted.iter().enumerate() {
        if data[slot] != value {
            data[slot] = value;
            changed = true;
        }
    }
    changed
}

/// One SAG mill menu write's values: what the ten data slots carry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SagMenuData {
    /// FE the current grind has consumed.
    pub progress: u32,
    /// The recipe's effective total FE.
    pub total: u32,
    /// The energy buffer, for the energy bar's per-mille.
    pub energy: u32,
    /// The redstone control saved on the machine.
    pub control: RedstoneControl,
    /// The loaded grinding ball and its wear, if any.
    pub ball: Option<BallWear>,
    /// The machine state set's mask.
    pub states: u16,
    /// The per-face IO configuration saved on the machine.
    pub io: MachineIOConfig,
    /// Whether the IO overlay is open.
    pub io_open: bool,
}

/// The SAG mill's menu data (ten slots: consumed FE, recipe total, energy bar
/// per-mille, redstone control id, grinding-ball wear per-mille, ball kind,
/// machine states, the two packed IO values and the overlay flag). Answers
/// whether anything changed.
pub fn sag_write_data(data: &mut Vec<i32>, menu: &SagMenuData) -> bool {
    write_menu_data(
        data,
        SAG_DATA_SLOTS,
        &[
            menu.progress,
            menu.total,
            energy_permille(menu.energy, SAG_MILL_CAPACITY),
            menu.control.saved().max(0) as u32,
            menu.ball.as_ref().map_or(0, BallWear::remaining_permille),
            ball_kind(menu.ball.as_ref()) as u32,
            menu.states as u32,
            menu.io.saved_a() as u32,
            menu.io.saved_b() as u32,
            u32::from(menu.io_open),
        ],
    )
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

/// Whether the SAG mill's crafting task host holds a task (upstream
/// `MachineTaskHost.hasTask`): a matched recipe with a positive effective FE
/// total. Both are saved together and cleared together when the craft
/// completes, so a finished craft answers false on its own tick.
pub fn sag_has_task(recipe: &str, total: u32) -> bool {
    !recipe.is_empty() && total > 0
}

/// The machine's `powered` block state, upstream `ProgressMachineBlock.POWERED`
/// set from `SagMillBlockEntity.isActive()`: `canAct() && hasEnergy() &&
/// craftingTaskHost.hasTask()` - the redstone control allows action, the
/// buffer holds FE and a craft is in progress.
pub fn sag_powered(can_act: bool, has_energy: bool, has_task: bool) -> bool {
    can_act && has_energy && has_task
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

    /// The share of the ball left in per-mille (1000 = fresh, 0 = used up or
    /// no durability), the menu data slot's form of
    /// [`remaining_fraction`](Self::remaining_fraction): integer arithmetic
    /// truncated like the energy bar's per-mille, so a worn ball never reads
    /// fuller than it is.
    pub fn remaining_permille(&self) -> u32 {
        if self.ball.durability == 0 {
            return 0;
        }
        let durability = self.ball.durability;
        let left = durability.saturating_sub(self.damage.min(durability));
        ((left as u64 * 1000) / durability as u64) as u32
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

/// The loaded ball's data-map index plus one, as the menu data slot carries it
/// (0 = no ball): [`ball_from_kind`] is its inverse.
pub fn ball_kind(loaded: Option<&BallWear>) -> i32 {
    loaded
        .and_then(|wear| {
            GRINDING_BALLS
                .iter()
                .position(|ball| ball.id == wear.ball.id)
        })
        .map_or(0, |index| index as i32 + 1)
}

/// The ball a kind data slot names, if any: the entry at `kind - 1` of the
/// data map, an unknown index reading as no ball.
pub fn ball_from_kind(kind: i32) -> Option<GrindingBall> {
    let index = usize::try_from(kind - 1).ok()?;
    GRINDING_BALLS.get(index).copied()
}

/// The tooltip lines of the grinding-ball durability widget: the remaining
/// percentage and the loaded ball's id, or nothing for an empty bar (upstream
/// shows its tooltip only when the durability is positive). Upstream's further
/// lines (the output multipliers and power use) are not shown in this subset.
pub fn sag_ball_tooltip(permille: i32, kind: i32) -> Vec<String> {
    if permille <= 0 {
        return Vec::new();
    }
    let percent = permille.clamp(0, 1000) / 10;
    let mut lines = vec![format!("Remaining: {percent}%")];
    if let Some(ball) = ball_from_kind(kind) {
        lines.push(format!("Grinding ball: {}", ball.id));
    }
    lines
}

// ---------------------------------------------------------------------------
// The Stirling generator: the third machine
// ---------------------------------------------------------------------------

/// The Stirling generator's fuel slot (upstream
/// `StirlingGeneratorBlockEntity.FUEL`, a `SingleSlotAccess`).
pub const STIRLING_FUEL_SLOT: usize = 0;

/// The Stirling generator's capacitor slot, upstream's inventory layout
/// `capacitor()`: the machine slot after the fuel.
pub const STIRLING_CAPACITOR_SLOT: usize = STIRLING_FUEL_SLOT + 1;

/// The machine's slots in container order: the fuel, then its capacitor.
pub const STIRLING_SLOTS: usize = STIRLING_CAPACITOR_SLOT + 1;

/// Upstream `EnergyConfig.STIRLING_GENERATOR_CAPACITY` (64,000 uI): the
/// generator's energy buffer, as the pin's `ModEnergyBuffer` reads its saved
/// `energy`.
pub const STIRLING_GENERATOR_CAPACITY: u32 = 64_000;

/// Upstream `EnergyConfig.STIRLING_GENERATOR_PRODUCTION` (40 uI per tick): what
/// one burning tick adds to the buffer.
pub const STIRLING_GENERATION: u32 = 40;

/// Upstream `EnergyConfig.STIRLING_GENERATOR_BURN_SPEED` (0.375 burn ticks per
/// machine tick).
pub const STIRLING_BURN_SPEED: f32 = 0.375;

/// Upstream `EnergyConfig.STIRLING_GENERATOR_FUEL_EFFICIENCY_BASE` (80 %): the
/// efficiency the burn time is multiplied by (the capacitor would raise it).
pub const STIRLING_FUEL_EFFICIENCY: u32 = 80;

/// Upstream `EnergyConfig.STIRLING_GENERATOR_FUEL_EFFICIENCY_STEP` (20 %): the
/// efficiency each capacitor level adds (`SteppedScalable`).
pub const STIRLING_FUEL_EFFICIENCY_STEP: u32 = 20;

/// The saved compound keys of the buffer, the burn ticks left and the ticks the
/// current fuel started with (upstream `MachineNBTKeys`: `ENERGY_STORED`,
/// `BURN_TIME`, `BURN_DURATION`).
pub const STIRLING_ENERGY_KEY: &str = "energy";
pub const STIRLING_BURN_TIME_KEY: &str = "burnTime";
pub const STIRLING_BURN_DURATION_KEY: &str = "burnDuration";

/// The saved compound key of a machine's redstone control (upstream
/// `MachineNBTKeys.REDSTONE_CONTROL`): a string tag holding the mode's
/// serialized name (`always_active`, ...). Every `MachineBlockEntity` saves it
/// under this key - the Stirling generator and the alloy smelter alike.
pub const MACHINE_REDSTONE_KEY: &str = "RedstoneControl";

/// The burn ticks one fuel's furnace burn time gives, upstream `serverTick`:
/// `floor(burningTime * burnSpeed * efficiency)` with the efficiency a
/// fraction. Coal's 1,600 furnace ticks last 480 machine ticks.
pub fn stirling_burn_ticks(furnace_ticks: u32) -> u32 {
    stirling_burn_ticks_for(furnace_ticks, STIRLING_FUEL_EFFICIENCY)
}

/// The burn ticks one fuel's furnace burn time gives at `efficiency` percent:
/// upstream's `floor(burningTime * burnSpeed * efficiency / 100)` evaluated in
/// f32 as Java does (the octadic's 140 % is 600 x 1.4f = 840 after rounding).
pub fn stirling_burn_ticks_for(furnace_ticks: u32, efficiency: u32) -> u32 {
    let efficiency = efficiency as f32 / 100.0;
    (furnace_ticks as f32 * STIRLING_BURN_SPEED * efficiency).floor() as u32
}

/// One generator tick's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StirlingTick {
    /// The burn ticks left after this tick.
    pub burn_time: u32,
    /// The burn ticks the current fuel started with.
    pub burn_duration: u32,
    /// The energy buffer after this tick.
    pub energy: u32,
    /// Whether this tick took one fuel from the slot.
    pub consumed: bool,
}

/// One tick (upstream `StirlingGeneratorBlockEntity.serverTick`): a burning
/// generator spends one burn tick and adds [`STIRLING_GENERATION`] to its
/// buffer, capped at the capacity; when it is not burning and its buffer is
/// not full it ignites one fuel for its burn ticks. `fuel_burn` is the furnace
/// burn time of the fuel in the slot (`None` when the slot is empty or the item
/// is no fuel). Generation precedes the intake, so the igniting tick makes
/// nothing - and the tick that spends a fuel's last burn tick may ignite the
/// next in the same tick, as upstream's order does.
pub fn stirling_tick(
    burn_time: u32,
    burn_duration: u32,
    energy: u32,
    fuel_burn: Option<u32>,
) -> StirlingTick {
    stirling_tick_with(
        burn_time,
        burn_duration,
        energy,
        fuel_burn,
        stirling_stats(0),
        true,
    )
}

/// The Stirling generator's three capacitor-scaled stats, upstream
/// `StirlingGeneratorBlockEntity`'s `CAPACITY`, `FUEL_EFFICIENCY` and
/// `GENERATION_SPEED`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StirlingStats {
    /// The energy buffer's capacity (quadratic in the level).
    pub capacity: u32,
    /// The FE one burning tick makes (linear).
    pub generation: u32,
    /// The fuel efficiency percent (stepped).
    pub efficiency: u32,
}

/// The Stirling generator's stats at a capacitor level, upstream's three
/// scalables over the config's base values.
pub fn stirling_stats(level: u32) -> StirlingStats {
    StirlingStats {
        capacity: capacitor_quadratic(STIRLING_GENERATOR_CAPACITY, level),
        generation: capacitor_linear(STIRLING_GENERATION, level),
        efficiency: capacitor_stepped(
            STIRLING_FUEL_EFFICIENCY,
            STIRLING_FUEL_EFFICIENCY_STEP,
            level,
        ),
    }
}

/// [`stirling_tick`] with the capacitor's stats: the buffer caps at
/// `stats.capacity`, one burning tick makes `stats.generation`, and a fuel's
/// burn ticks come from `stats.efficiency`. `can_act` is the redstone
/// control's verdict: upstream gates **only the fuel intake** on it ("We
/// ignore redstone control here" above the generation), so a blocked
/// generator still finishes a burn it already started.
pub fn stirling_tick_with(
    burn_time: u32,
    burn_duration: u32,
    energy: u32,
    fuel_burn: Option<u32>,
    stats: StirlingStats,
    can_act: bool,
) -> StirlingTick {
    let mut result = StirlingTick {
        burn_time,
        burn_duration,
        energy,
        consumed: false,
    };
    if result.burn_time > 0 {
        result.burn_time -= 1;
        result.energy = result
            .energy
            .saturating_add(stats.generation)
            .min(stats.capacity);
    }
    if result.burn_time == 0
        && result.energy < stats.capacity
        && can_act
        && let Some(furnace_ticks) = fuel_burn
    {
        let ticks = stirling_burn_ticks_for(furnace_ticks, stats.efficiency);
        if ticks > 0 {
            result.burn_time = ticks;
            result.burn_duration = ticks;
            result.consumed = true;
        }
    }
    result
}

/// The generator's `powered` block state, upstream `ProgressMachineBlock.POWERED`
/// set from `StirlingGeneratorBlockEntity.isActive()` (`canAct() &&
/// isGenerating()`, and `isGenerating()` is `burnTime > 0`): lit exactly while a
/// fuel's burn ticks remain **and** the redstone control allows action, cleared
/// when the burn stops or the control blocks it.
pub fn stirling_powered(burn_time: u32, can_act: bool) -> bool {
    can_act && burn_time > 0
}

/// The Stirling generator's machine state set, upstream `getMachineStates` over
/// its own updates (the base `MachineBlockEntity`, `PoweredMachineBlockEntity`
/// and `StirlingGeneratorBlockEntity`): ACTIVE while it generates under the
/// redstone control (`isActive()`), EMPTY_INPUT while the fuel slot is empty
/// and it is not active (upstream pushes it from the inventory change and
/// `setChanged` clears it again while active), FULL_POWER while the buffer is
/// full and a capacitor is installed, and REDSTONE while the control blocks
/// action. NO_POWER is never reported: the Stirling overrides
/// `updatePowerState` to a no-op (`StirlingGeneratorBlockEntity`), so its set
/// only ever has that flag cleared, at load.
pub fn stirling_states(
    burn_time: u32,
    can_act: bool,
    has_fuel: bool,
    energy: u32,
    capacity: u32,
    capacitor: bool,
) -> u16 {
    let active = stirling_powered(burn_time, can_act);
    let mut states = Vec::new();
    if active {
        states.push(MachineState::Active);
    }
    if !has_fuel && !active {
        states.push(MachineState::EmptyInput);
    }
    if energy >= capacity && capacitor {
        states.push(MachineState::FullPower);
    }
    if !can_act {
        states.push(MachineState::Redstone);
    }
    machine_state_mask(&states)
}

/// A machine's fresh redstone control: upstream `MachineBlockEntity`'s field
/// default, `RedstoneControl.ALWAYS_ACTIVE` - not the conduit's never-active
/// default, which is a different upstream class.
pub const MACHINE_REDSTONE_DEFAULT: RedstoneControl = RedstoneControl::AlwaysActive;

/// The control a saved name reads: upstream parses the mode's serialized name
/// from the `RedstoneControl` tag. An absent tag (a world from before the
/// picker) or a name this build does not know reads the default rather than
/// throwing.
pub fn machine_redstone(saved: Option<&str>) -> RedstoneControl {
    saved
        .and_then(RedstoneControl::named)
        .unwrap_or(MACHINE_REDSTONE_DEFAULT)
}

/// Upstream `MachineBlockEntity.canAct()`: whether a machine's redstone control
/// lets it act, given whether its block has a neighbour signal
/// (`isRedstoneBlocked` is `!redstoneControl.isActive(isRedstonePowered())`).
pub fn machine_can_act(control: RedstoneControl, has_signal: bool) -> bool {
    control.is_active(has_signal)
}

/// The share the next receiver is offered, upstream
/// `TransferUtil.distributeEnergyEvenly`: [`remaining`] split evenly over the
/// receivers still to try (all of it when it is smaller than their count).
pub fn energy_share(remaining: u32, receivers_left: usize) -> u32 {
    if receivers_left == 0 {
        return 0;
    }
    let receivers = receivers_left as u32;
    if remaining <= receivers {
        remaining
    } else {
        remaining / receivers
    }
}

/// The menu type the Stirling generator's block opens
/// (`data/enderio/horizon/menu/stirling_generator.json`): the pin's mod menu
/// type `<id>:<name>`. Upstream `EIOMenus.STIRLING_GENERATOR`.
pub const STIRLING_MENU: &str = "enderio:stirling_generator";

/// The Stirling generator menu's data slots, in order: the burn ticks left of
/// the current fuel, then the ticks it started with, then the energy bar in
/// per-mille of the capacitor-scaled capacity. Upstream syncs one
/// `FloatSyncSlot` of `getBurnProgress()` (`burnTime / burnDuration`); the
/// pin's menu data crosses as ints, so the same two fields cross separately
/// and the client computes the exact same fraction.
pub const STIRLING_DATA_BURN: usize = 0;
pub const STIRLING_DATA_DURATION: usize = 1;
pub const STIRLING_DATA_ENERGY: usize = 2;
/// The redstone control's id: what the picker draws and a press reads.
pub const STIRLING_DATA_REDSTONE: usize = 3;
/// The IO configuration's two packed wire values and the overlay's open flag.
pub const STIRLING_DATA_IO_A: usize = 4;
pub const STIRLING_DATA_IO_B: usize = 5;
pub const STIRLING_DATA_IO_OPEN: usize = 6;
/// The machine state set as a bit mask over [`MachineState`]: what the activity
/// indicator draws and tooltips (upstream `StirlingGeneratorMenu`'s
/// `getMachineStates`, the set the generator's own updates maintain).
pub const STIRLING_DATA_STATES: usize = 7;
pub const STIRLING_DATA_SLOTS: usize = 8;

/// The screen's size: upstream `StirlingGeneratorScreen` is 176 x 166 (a
/// chest's width, shorter than the machines' 208 - no grinding-ball row).
pub const STIRLING_SCREEN_WIDTH: f32 = 176.0;
pub const STIRLING_SCREEN_HEIGHT: f32 = 166.0;

/// The screen's player-inventory origin: upstream `addPlayerInventorySlots(8,
/// 84)`; the pin lays the hotbar out 58 below the first row.
pub const STIRLING_SCREEN_INVENTORY_X: f32 = 8.0;
pub const STIRLING_SCREEN_INVENTORY_Y: f32 = 84.0;

// The inventory (three main rows and the hotbar 58 below the first) and its
// nine columns stay inside the screen.
const _: () = assert!(STIRLING_SCREEN_INVENTORY_Y + 2.0 * 18.0 + 16.0 <= STIRLING_SCREEN_HEIGHT);
const _: () = assert!(STIRLING_SCREEN_INVENTORY_Y + 58.0 + 16.0 <= STIRLING_SCREEN_HEIGHT);
const _: () = assert!(STIRLING_SCREEN_INVENTORY_X + 9.0 * 18.0 <= STIRLING_SCREEN_WIDTH);

/// Each machine slot's screen position, in container order: upstream
/// `StirlingGeneratorMenu.addSlots` puts the capacitor slot at (12, 60) and
/// the fuel slot at (80, 34); this port keeps the fuel first (the AL leg's
/// slot 300) and appends the capacitor (menu slot 301), a recorded order
/// deviation.
pub const STIRLING_SCREEN_SLOTS: [[f32; 2]; STIRLING_SLOTS] = [[80.0, 34.0], [12.0, 60.0]];

/// The burn widget's box on the screen, `[x, y, width, height]`: upstream
/// `ProgressWidget.BottomUp` at (80, 52), 14 x 14. It fills bottom-up, the
/// bottom `height * fraction`.
pub const STIRLING_BURN: [f32; 4] = [80.0, 52.0, 14.0, 14.0];

// The burn widget ends above the player inventory.
const _: () = assert!(STIRLING_BURN[1] + STIRLING_BURN[3] <= STIRLING_SCREEN_INVENTORY_Y);

/// The energy bar's box on the screen, `[x, y, width, height]`: upstream
/// `CapacitorEnergyWidget` at (16, 14), 9 x 42, filled bottom-up.
pub const STIRLING_ENERGY_BAR: [f32; 4] = [16.0, 14.0, 9.0, 42.0];

// The energy bar (14..56) ends above the capacitor slot at y 60.
const _: () = assert!(STIRLING_ENERGY_BAR[1] + STIRLING_ENERGY_BAR[3] <= 60.0);

/// The redstone picker's box on the screen, `[x, y, width, height]`: upstream
/// `StirlingGeneratorScreen` puts its `RedstoneControlPickerWidget` at
/// `(imageWidth - 6 - 16, 6)`, 16 x 16, on the panel's top-right corner.
pub const STIRLING_REDSTONE_WIDGET: [f32; 4] = [154.0, 6.0, 16.0, 16.0];

// The picker stays inside the panel.
const _: () =
    assert!(STIRLING_REDSTONE_WIDGET[0] + STIRLING_REDSTONE_WIDGET[2] <= STIRLING_SCREEN_WIDTH);
const _: () =
    assert!(STIRLING_REDSTONE_WIDGET[1] + STIRLING_REDSTONE_WIDGET[3] <= STIRLING_SCREEN_HEIGHT);

/// Whether a press at panel point `at` is on the picker (its whole 16x16 box,
/// as upstream's button is).
pub fn stirling_redstone_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = STIRLING_REDSTONE_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The activity indicator's box on the generator screen, `[x, y, width,
/// height]`: upstream `StirlingGeneratorScreen.init`'s
/// `new ActivityWidget(leftPos + imageWidth - 6 - 16, topPos + 16 * 4,
/// menu::getMachineStates)` - 16 x 16 at (154, 64), the constructor without
/// `useNewIcons`, so the old icon set.
pub const STIRLING_ACTIVITY_WIDGET: [f32; 4] = [154.0, 64.0, 16.0, 16.0];

// The indicator stays inside the panel.
const _: () =
    assert!(STIRLING_ACTIVITY_WIDGET[0] + STIRLING_ACTIVITY_WIDGET[2] <= STIRLING_SCREEN_WIDTH);
const _: () =
    assert!(STIRLING_ACTIVITY_WIDGET[1] + STIRLING_ACTIVITY_WIDGET[3] <= STIRLING_SCREEN_HEIGHT);

/// Whether the mouse at panel point `at` is over the generator's activity
/// indicator (its whole 16x16 box, as upstream's `AbstractWidget` hover is).
pub fn stirling_activity_at(at: [f32; 2]) -> bool {
    let [x, y, w, h] = STIRLING_ACTIVITY_WIDGET;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The mode one press of the picker moves to: upstream `BaseEnumPickerWidget`
/// cycles its enum in declaration order on a left click and backwards on a
/// right (`selectNext(button != RIGHT)`); the order is `always_active`,
/// `active_with_signal`, `active_without_signal`, `never_active`.
pub fn redstone_picker_next(current: RedstoneControl, backwards: bool) -> RedstoneControl {
    let step = if backwards { 3 } else { 1 };
    RedstoneControl::from_saved((current.saved() + step) % 4)
}

/// The picker's inner colour per mode, so the drawn frame says which mode is
/// active at a glance: green always active, red with signal, amber inverted
/// (without signal), grey never active.
pub fn redstone_picker_fill(mode: RedstoneControl) -> u32 {
    match mode {
        RedstoneControl::AlwaysActive => 0xFF3C_A53C,
        RedstoneControl::ActiveWithSignal => 0xFFC0_3030,
        RedstoneControl::ActiveWithoutSignal => 0xFFD0_A020,
        RedstoneControl::NeverActive => 0xFF70_7070,
    }
}

/// The one-character label drawn inside the picker: `A` always, `S` with
/// signal, `I` inverted, `N` never - the mode's initial where it is unique.
pub fn redstone_picker_label(mode: RedstoneControl) -> &'static str {
    match mode {
        RedstoneControl::AlwaysActive => "A",
        RedstoneControl::ActiveWithSignal => "S",
        RedstoneControl::ActiveWithoutSignal => "I",
        RedstoneControl::NeverActive => "N",
    }
}

/// The burn fraction from the menu data, upstream `getBurnProgress`:
/// remaining burn ticks over the fuel's duration. No fuel (duration 0) is
/// empty, and an over-drawn fraction is full rather than past the widget.
pub fn stirling_burn_fraction(burn_time: i32, burn_duration: i32) -> f32 {
    if burn_duration <= 0 {
        return 0.0;
    }
    (burn_time.max(0) as f32 / burn_duration as f32).clamp(0.0, 1.0)
}

/// One Stirling generator menu write's values: what the eight data slots
/// carry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StirlingMenuData {
    /// Burn ticks left of the current fuel.
    pub burn_time: u32,
    /// The ticks the current fuel started with.
    pub burn_duration: u32,
    /// The energy buffer, for the energy bar's per-mille.
    pub energy: u32,
    /// The capacitor-scaled capacity the bar crosses against.
    pub capacity: u32,
    /// The redstone control saved on the machine.
    pub control: RedstoneControl,
    /// The per-face IO configuration saved on the machine.
    pub io: MachineIOConfig,
    /// Whether the IO overlay is open.
    pub io_open: bool,
    /// The machine state set's mask: what the activity indicator draws.
    pub states: u16,
}

/// Write the menu's data into `data`, growing it to the declared count: the
/// burn ticks left, the fuel's duration, the energy bar in per-mille, the
/// redstone control's id and the machine state mask, capped to the 16-bit
/// wire. Answers whether anything changed (so the tick only asks for a
/// writeback when it did).
pub fn stirling_write_data(data: &mut Vec<i32>, menu: &StirlingMenuData) -> bool {
    write_menu_data(
        data,
        STIRLING_DATA_SLOTS,
        &[
            menu.burn_time,
            menu.burn_duration,
            energy_permille(menu.energy, menu.capacity),
            menu.control.saved().max(0) as u32,
            menu.io.saved_a() as u32,
            menu.io.saved_b() as u32,
            u32::from(menu.io_open),
            menu.states as u32,
        ],
    )
}

/// The IO configuration a Stirling generator menu data snapshot carries.
pub fn stirling_io_config(data: &[i32]) -> MachineIOConfig {
    io_config_from(data, STIRLING_DATA_IO_A, STIRLING_DATA_IO_B)
}

/// Whether a Stirling generator menu data snapshot says the IO overlay is
/// open.
pub fn stirling_io_open(data: &[i32]) -> bool {
    io_open_from(data, STIRLING_DATA_IO_OPEN)
}

/// The screen's slot list: every machine slot placed, none hidden (a hidden
/// slot would be missing from the server menu too, so shift-clicks skip it).
pub fn stirling_screen_layout() -> Vec<Option<[f32; 2]>> {
    STIRLING_SCREEN_SLOTS.iter().map(|&at| Some(at)).collect()
}

// ---------------------------------------------------------------------------
// The machines' IO configuration (upstream IOMode / IOConfig)
// ---------------------------------------------------------------------------

/// Upstream `IOMode`: how one side of a machine exchanges resources with its
/// neighbour. `NONE` allows both external ways without the machine forcing
/// either; `PUSH` lets the machine push out (so an external block may pull);
/// `PULL` lets it pull in (external may push); `BOTH` forces both; `DISABLED`
/// allows nothing. The saved ids are the enum's ordinals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MachineIOMode {
    /// Upstream `NONE`: external input and output, no machine push/pull.
    #[default]
    None,
    /// Upstream `PUSH`: the machine pushes; external blocks may pull.
    Push,
    /// Upstream `PULL`: the machine pulls; external blocks may push.
    Pull,
    /// Upstream `BOTH`: both forced.
    Both,
    /// Upstream `DISABLED`: no access at all.
    Disabled,
}

impl MachineIOMode {
    /// The five modes in cycle order (upstream's declaration order).
    pub const ALL: [MachineIOMode; 5] = [
        Self::None,
        Self::Push,
        Self::Pull,
        Self::Both,
        Self::Disabled,
    ];

    /// The saved id (upstream's ordinal).
    pub const fn saved(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Push => 1,
            Self::Pull => 2,
            Self::Both => 3,
            Self::Disabled => 4,
        }
    }

    /// The mode a saved id names; an id outside 0..=4 reads as `NONE` (the
    /// default, as upstream's codec fallback does).
    pub fn from_saved(id: i32) -> Self {
        match id {
            1 => Self::Push,
            2 => Self::Pull,
            3 => Self::Both,
            4 => Self::Disabled,
            _ => Self::None,
        }
    }

    /// The mode's serialized name (upstream `StringRepresentable`): `none`,
    /// `push`, `pull`, `both`, `disable`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Push => "push",
            Self::Pull => "pull",
            Self::Both => "both",
            Self::Disabled => "disable",
        }
    }

    /// The mode a serialized name reads; unknown text is none.
    pub fn named(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == text)
    }

    /// Upstream `IOMode.canInput`: external blocks may put resources in.
    pub const fn can_input(self) -> bool {
        matches!(self, Self::None | Self::Pull | Self::Both)
    }

    /// Upstream `IOMode.canOutput`: external blocks may take resources out.
    pub const fn can_output(self) -> bool {
        matches!(self, Self::None | Self::Push | Self::Both)
    }

    /// Upstream `IOMode.canConnect`: every mode but `DISABLED` exposes a
    /// handler on the side.
    pub const fn can_connect(self) -> bool {
        !matches!(self, Self::Disabled)
    }

    /// The next mode in upstream's cycle order.
    pub fn next(self) -> Self {
        Self::ALL[(self.saved() as usize + 1) % Self::ALL.len()]
    }

    /// The previous mode in the cycle order (the port's right-click).
    pub fn previous(self) -> Self {
        Self::ALL[(self.saved() as usize + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// The one-letter label an overlay cell draws beside the face.
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "N",
            Self::Push => "O",
            Self::Pull => "I",
            Self::Both => "B",
            Self::Disabled => "X",
        }
    }
}

/// One machine's per-face IO configuration, upstream `IOConfig`: a mode for
/// each of the six faces (here the world faces, as the port's other face data
/// is; upstream keys them by machine-local side and rotates with the block's
/// facing). A fresh machine is upstream's `IOConfig.empty()`: every face
/// `NONE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MachineIOConfig {
    modes: [MachineIOMode; FACE_COUNT],
}

impl MachineIOConfig {
    /// The fresh configuration, upstream `IOConfig.empty()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// The mode of one face.
    pub fn mode(&self, face: Face) -> MachineIOMode {
        self.modes[face]
    }

    /// This configuration with one face's mode replaced.
    pub fn with_mode(mut self, face: Face, mode: MachineIOMode) -> Self {
        self.modes[face] = mode;
        self
    }

    /// The configuration a per-face lookup builds (a saved compound's leaves).
    pub fn from_mode(mut mode_of: impl FnMut(Face) -> MachineIOMode) -> Self {
        let modes = std::array::from_fn(&mut mode_of);
        Self { modes }
    }

    /// The first three faces' modes packed three bits each (the menu wire
    /// carries one 16-bit value per slot).
    pub fn saved_a(&self) -> i32 {
        pack_modes(&self.modes[0..3])
    }

    /// The last three faces' modes packed three bits each.
    pub fn saved_b(&self) -> i32 {
        pack_modes(&self.modes[3..6])
    }

    /// The configuration two wire slots carry (a damaged value reads none).
    pub fn from_saved(a: i32, b: i32) -> Self {
        let mut modes = [MachineIOMode::None; FACE_COUNT];
        unpack_modes(a, &mut modes[0..3]);
        unpack_modes(b, &mut modes[3..6]);
        Self { modes }
    }

    /// `/enderio info`'s IO line: the faces whose mode is not the default, or
    /// `IO: none`.
    pub fn line(&self) -> String {
        let named: Vec<String> = (0..FACE_COUNT)
            .filter(|&face| self.modes[face] != MachineIOMode::None)
            .map(|face| format!("{}={}", FACE_NAMES[face], self.modes[face].name()))
            .collect();
        if named.is_empty() {
            "IO: none".to_owned()
        } else {
            format!("IO: {}", named.join(", "))
        }
    }
}

/// Pack three-bit mode ids, face order, low bits first.
fn pack_modes(modes: &[MachineIOMode]) -> i32 {
    let mut packed = 0;
    for (index, mode) in modes.iter().enumerate() {
        packed |= mode.saved() << (3 * index);
    }
    packed
}

/// Unpack three-bit mode ids into `out`; a group outside 0..=4 reads none.
fn unpack_modes(packed: i32, out: &mut [MachineIOMode]) {
    for (index, slot) in out.iter_mut().enumerate() {
        let id = (packed >> (3 * index)) & 0b111;
        *slot = if id <= 4 {
            MachineIOMode::from_saved(id)
        } else {
            MachineIOMode::None
        };
    }
}

/// The SAG mill's menu data slots after the seven of 0.2.36: the two packed IO
/// wire values and the overlay's open flag.
pub const SAG_DATA_IO_A: usize = 7;
pub const SAG_DATA_IO_B: usize = 8;
pub const SAG_DATA_IO_OPEN: usize = 9;

/// The SAG mill's menu data slot count (`data/enderio/horizon/menu/sag_mill.json`).
pub const SAG_DATA_SLOTS: usize = 10;

/// The IO configuration a menu data snapshot carries from two packed slots.
pub fn io_config_from(data: &[i32], a: usize, b: usize) -> MachineIOConfig {
    let at = |slot: usize| data.get(slot).copied().unwrap_or(0);
    MachineIOConfig::from_saved(at(a), at(b))
}

/// Whether a menu data snapshot says the IO overlay is open.
pub fn io_open_from(data: &[i32], open: usize) -> bool {
    data.get(open).copied().unwrap_or(0) == 1
}

/// The IO configuration a SAG mill menu data snapshot carries.
pub fn sag_io_config(data: &[i32]) -> MachineIOConfig {
    io_config_from(data, SAG_DATA_IO_A, SAG_DATA_IO_B)
}

/// Whether a SAG mill menu data snapshot says the IO overlay is open.
pub fn sag_io_open(data: &[i32]) -> bool {
    io_open_from(data, SAG_DATA_IO_OPEN)
}

/// The IO config button on the SAG mill screen: upstream
/// `SagMillScreen.init`'s `addIOConfigButton(leftPos + imageWidth - 6 - 16,
/// topPos + 6 + 55 - 16 - 2)` = (154, 43) on the 176 x 208 panel.
pub const SAG_IO_BUTTON: [f32; 4] = [154.0, 43.0, 16.0, 16.0];

/// The IO config overlay's panel: one 162-wide strip over the band between
/// the machine slots and the player inventory. Upstream
/// `addIOConfigOverlay(1, leftPos + 7, topPos + 125, 162, 76)` covers the
/// inventory rows; the pin routes a press over a menu slot to the slot and
/// never to `screen_click`, so the overlay's clickable cells must sit where no
/// slot is - a recorded position deviation (the 3D preview is another).
pub const SAG_IO_OVERLAY: [f32; 4] = [7.0, 105.0, 162.0, 21.0];

// The strip ends where the player inventory's first slot row starts.
const _: () = assert!(SAG_IO_OVERLAY[1] + SAG_IO_OVERLAY[3] <= SAG_SCREEN_INVENTORY_Y);

/// One cell per face inside the overlay, face order (down, up, north, south,
/// west, east): one row of six 26 x 19 cells, the mode's colour on the top
/// edge and its initial under the face's.
pub const SAG_IO_CELLS: [[f32; 4]; FACE_COUNT] = [
    [7.0, 106.0, 26.0, 19.0],
    [34.0, 106.0, 26.0, 19.0],
    [61.0, 106.0, 26.0, 19.0],
    [88.0, 106.0, 26.0, 19.0],
    [115.0, 106.0, 26.0, 19.0],
    [142.0, 106.0, 26.0, 19.0],
];

/// The IO config button on the alloy smelter screen: upstream
/// `AlloySmelterScreen.init`'s `addIOConfigButton(leftPos + imageWidth - 6 - 16,
/// topPos + 6 + 55 - (16 + 2) * 2)` = (154, 25) on the 176 x 208 panel (one
/// widget row above the redstone picker).
pub const ALLOY_IO_BUTTON: [f32; 4] = [154.0, 25.0, 16.0, 16.0];

/// The alloy smelter's IO overlay panel: upstream `addIOConfigOverlay(1,
/// leftPos + 7, topPos + 114, 162, 87)`; this port keeps the strip in the band
/// above the player inventory (the pin sends a press over a menu slot to the
/// slot, never to `screen_click`), the same recorded position deviation as the
/// SAG mill's.
pub const ALLOY_IO_OVERLAY: [f32; 4] = [7.0, 105.0, 162.0, 21.0];

// The strip ends where the smelter's player inventory starts.
const _: () = assert!(ALLOY_IO_OVERLAY[1] + ALLOY_IO_OVERLAY[3] <= ALLOY_SCREEN_INVENTORY_Y);

/// One cell per face inside the smelter's overlay, face order: the same 26 x 19
/// row as the SAG mill's.
pub const ALLOY_IO_CELLS: [[f32; 4]; FACE_COUNT] = [
    [7.0, 106.0, 26.0, 19.0],
    [34.0, 106.0, 26.0, 19.0],
    [61.0, 106.0, 26.0, 19.0],
    [88.0, 106.0, 26.0, 19.0],
    [115.0, 106.0, 26.0, 19.0],
    [142.0, 106.0, 26.0, 19.0],
];

/// The IO config button on the Stirling generator screen: upstream
/// `StirlingGeneratorScreen.init`'s `addIOConfigButton(leftPos + imageWidth -
/// 6 - 16, topPos + 24)` = (154, 24).
pub const STIRLING_IO_BUTTON: [f32; 4] = [154.0, 24.0, 16.0, 16.0];

/// The Stirling generator's IO overlay strip: upstream `addIOConfigOverlay(1,
/// leftPos + 7, topPos + 83, 162, 76)`; shifted right of the capacitor slot
/// and up into the band above the inventory (the same recorded position
/// deviation: the pin cannot click over a menu slot).
pub const STIRLING_IO_OVERLAY: [f32; 4] = [30.0, 63.0, 144.0, 21.0];

// The strip ends where the Stirling's player inventory starts.
const _: () =
    assert!(STIRLING_IO_OVERLAY[1] + STIRLING_IO_OVERLAY[3] <= STIRLING_SCREEN_INVENTORY_Y);

/// One cell per face inside the Stirling's overlay, face order: 24-wide cells
/// starting right of the capacitor slot.
pub const STIRLING_IO_CELLS: [[f32; 4]; FACE_COUNT] = [
    [30.0, 64.0, 24.0, 19.0],
    [54.0, 64.0, 24.0, 19.0],
    [78.0, 64.0, 24.0, 19.0],
    [102.0, 64.0, 24.0, 19.0],
    [126.0, 64.0, 24.0, 19.0],
    [150.0, 64.0, 24.0, 19.0],
];

/// Whether a panel-relative point is on an IO config button box.
pub fn io_button_at(button: [f32; 4], at: [f32; 2]) -> bool {
    let [x, y, w, h] = button;
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

/// The face whose overlay cell holds a panel-relative point, if any.
pub fn io_cell_at(cells: &[[f32; 4]; FACE_COUNT], at: [f32; 2]) -> Option<Face> {
    (0..FACE_COUNT).find(|&face| {
        let [x, y, w, h] = cells[face];
        (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
    })
}

/// The menu button id that opens or closes the IO overlay. The pickers use
/// 0..=7, so the IO controls sit above them on the same channel.
pub const IO_TOGGLE_BUTTON: i32 = 8;

/// The first menu button id a face-mode press sends: the id is
/// `IO_MODE_BUTTON_BASE + face * 5 + mode`.
pub const IO_MODE_BUTTON_BASE: i32 = 16;

/// The menu button id that sets `face` to `mode`.
pub fn io_mode_button(face: Face, mode: MachineIOMode) -> i32 {
    IO_MODE_BUTTON_BASE + face as i32 * 5 + mode.saved()
}

/// What an IO menu button id asks the server to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IOButton {
    /// Open or close the overlay.
    Toggle,
    /// Set one face's mode.
    Mode(Face, MachineIOMode),
}

/// Decode an IO menu button id; the pickers' ids are not IO buttons.
pub fn io_button_target(id: i32) -> Option<IOButton> {
    if id == IO_TOGGLE_BUTTON {
        return Some(IOButton::Toggle);
    }
    let offset = id.checked_sub(IO_MODE_BUTTON_BASE)?;
    if !(0..FACE_COUNT as i32 * 5).contains(&offset) {
        return None;
    }
    let face = (offset / 5) as usize;
    let mode = MachineIOMode::from_saved(offset % 5);
    Some(IOButton::Mode(face, mode))
}

/// The one-letter face labels the IO cells draw, in face order.
pub const FACE_LABELS: [&str; FACE_COUNT] = ["D", "U", "N", "S", "W", "E"];

/// The overlay cell's mode colour, so the drawn frame says the mode at a
/// glance: grey none, orange push, green pull, blue both, red disabled.
pub fn io_mode_fill(mode: MachineIOMode) -> u32 {
    match mode {
        MachineIOMode::None => 0xFFB0_B0B0,
        MachineIOMode::Push => 0xFFE0_A020,
        MachineIOMode::Pull => 0xFF40_C040,
        MachineIOMode::Both => 0xFF40_A0E0,
        MachineIOMode::Disabled => 0xFFE0_4040,
    }
}

/// The SAG mill's inventory layout, upstream `SagMillBlockEntity`'s
/// `createInventoryLayout`: the input and the grinding ball take inserts, the
/// four outputs give extracts, the capacitor does neither.
pub fn sag_slot_inserts(slot: usize) -> bool {
    MachineKind::SagMill.slot_inserts(slot)
}

/// Whether automation may take from a SAG slot (the four outputs).
pub fn sag_slot_extracts(slot: usize) -> bool {
    MachineKind::SagMill.slot_extracts(slot)
}

/// The four machines whose automation faces follow their IO configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineKind {
    /// The alloy smelter: three inputs, an output and the capacitor.
    AlloySmelter,
    /// The SAG mill: an input, four outputs, the grinding ball and the
    /// capacitor.
    SagMill,
    /// The Stirling generator: the fuel slot and the capacitor.
    StirlingGenerator,
    /// The soul binder: a soul slot, an ingredient, two outputs and the
    /// capacitor.
    SoulBinder,
}

impl MachineKind {
    /// Every machine, in the order the port declared them.
    pub const ALL: [MachineKind; 4] = [
        MachineKind::AlloySmelter,
        MachineKind::SagMill,
        MachineKind::StirlingGenerator,
        MachineKind::SoulBinder,
    ];

    /// The machine's container slot count.
    pub const fn slots(self) -> usize {
        match self {
            Self::AlloySmelter => ALLOY_SLOTS,
            Self::SagMill => SAG_SLOTS,
            Self::StirlingGenerator => STIRLING_SLOTS,
            Self::SoulBinder => BINDER_SLOTS,
        }
    }

    /// Upstream's inventory layout: whether automation may put an item in.
    pub fn slot_inserts(self, slot: usize) -> bool {
        match self {
            // The smelter's three inputs.
            Self::AlloySmelter => matches!(slot, 0..=2),
            // The mill's input and grinding ball.
            Self::SagMill => matches!(slot, SAG_INPUT_SLOT | SAG_GRINDING_BALL_SLOT),
            // The generator's fuel.
            Self::StirlingGenerator => slot == STIRLING_FUEL_SLOT,
            // The binder's soul storage and ingredient.
            Self::SoulBinder => matches!(slot, BINDER_SOUL_SLOT | BINDER_INPUT_SLOT),
        }
    }

    /// Upstream's inventory layout: whether automation may take an item out.
    pub fn slot_extracts(self, slot: usize) -> bool {
        match self {
            // The smelter's output.
            Self::AlloySmelter => slot == ALLOY_OUTPUT_SLOT,
            // The mill's four outputs.
            Self::SagMill => {
                (SAG_OUTPUT_FIRST..SAG_OUTPUT_FIRST + SAG_OUTPUT_SLOTS).contains(&slot)
            }
            // The generator has no item output (the capacitor is the player's).
            Self::StirlingGenerator => false,
            // The binder's two outputs.
            Self::SoulBinder => {
                (BINDER_OUTPUT_FIRST..BINDER_OUTPUT_FIRST + BINDER_OUTPUT_SLOTS).contains(&slot)
            }
        }
    }

    /// The saved compound key of the machine's energy buffer.
    pub fn energy_key(self) -> &'static str {
        match self {
            Self::AlloySmelter => ALLOY_ENERGY_KEY,
            Self::SagMill => SAG_ENERGY_KEY,
            Self::StirlingGenerator => STIRLING_ENERGY_KEY,
            Self::SoulBinder => BINDER_ENERGY_KEY,
        }
    }

    /// The machine's statically declared energy capacity: the block
    /// capability's, not the capacitor-scaled one the machine's own menu shows.
    pub fn energy_capacity(self) -> u32 {
        match self {
            Self::AlloySmelter => ALLOY_SMELTER_CAPACITY,
            Self::SagMill => SAG_MILL_CAPACITY,
            Self::StirlingGenerator => STIRLING_GENERATOR_CAPACITY,
            Self::SoulBinder => SOUL_BINDER_CAPACITY,
        }
    }
}

/// Upstream `MachineInventory.Wrapped`: whether a face's mode lets one
/// direction through (`insert` for external puts, else external takes).
pub fn face_allows(mode: MachineIOMode, insert: bool) -> bool {
    if insert {
        mode.can_input()
    } else {
        mode.can_output()
    }
}

// ---------------------------------------------------------------------------
// The soul binder: the fourth machine
// ---------------------------------------------------------------------------

/// The soul vial item: upstream `EIOItems.SOUL_VIAL`, the one soul storage
/// this slice ships.
pub const SOUL_VIAL: &str = "enderio:soul_vial";

/// The soul binder's soul slot: upstream `SoulBinderBlockEntity.INPUT_SOUL`,
/// a one-item slot that takes a bound soul storage (the soul vial).
pub const BINDER_SOUL_SLOT: usize = 0;

/// The soul binder's ingredient slot: upstream `INPUT_OTHER`.
pub const BINDER_INPUT_SLOT: usize = 1;

/// The soul binder's two output slots: upstream `SoulBinderBlockEntity.OUTPUT`
/// (a `MultiSlotAccess` of two) - the bound item and the emptied soul vial.
pub const BINDER_OUTPUT_FIRST: usize = 2;
pub const BINDER_OUTPUT_SLOTS: usize = 2;

/// The soul binder's capacitor slot, upstream's inventory layout
/// `capacitor()`: the machine slot after the two outputs.
pub const BINDER_CAPACITOR_SLOT: usize = BINDER_OUTPUT_FIRST + BINDER_OUTPUT_SLOTS;

/// The soul binder's slots in container order: the soul, the ingredient, two
/// outputs and the capacitor.
pub const BINDER_SLOTS: usize = BINDER_CAPACITOR_SLOT + 1;

/// Upstream `EnergyConfig.SOUL_BINDER_CAPACITY` (128,000 uI): the machine's
/// energy buffer, as the pin's `ModEnergyBuffer` reads its saved `energy`.
pub const SOUL_BINDER_CAPACITY: u32 = 128_000;

/// Upstream `EnergyConfig.SOUL_BINDER_USAGE` (60 uI per tick): what one
/// crafting tick draws from the buffer.
pub const SOUL_BINDER_USAGE: u32 = 60;

/// The recipe type the carried `data/enderio/recipe/soulbinding` files declare
/// (upstream `EIORecipes.SOUL_BINDING`).
pub const SOUL_BINDING_RECIPE_TYPE: &str = "enderio:soul_binding";

/// The menu type the binder's block opens
/// (`data/enderio/horizon/menu/soul_binder.json`): the pin's mod menu type
/// `<id>:<name>`. Upstream `EIOMenus.SOUL_BINDER`.
pub const BINDER_MENU: &str = "enderio:soul_binder";

/// The saved compound keys of the binder's buffer, the FE spent on the
/// current craft and the recipe that progress belongs to (the other
/// machines' keys: every powered machine is a `PoweredMachineBlockEntity`).
pub const BINDER_ENERGY_KEY: &str = "energy";
pub const BINDER_PROGRESS_KEY: &str = "progress";
pub const BINDER_RECIPE_KEY: &str = "recipe";

/// The binder menu's data slots, in order: the FE the current craft has
/// consumed, the recipe's total FE, the energy bar in per-mille and the
/// machine state set's mask.
pub const BINDER_DATA_PROGRESS: usize = 0;
pub const BINDER_DATA_TOTAL: usize = 1;
pub const BINDER_DATA_ENERGY: usize = 2;
pub const BINDER_DATA_STATES: usize = 3;
pub const BINDER_DATA_SLOTS: usize = 4;

/// A stored soul as the rules read it: the entity type id and the saved
/// maximum health the vial's tooltip shows. The entity's own compound travels
/// beside it in the item component (upstream `Soul`).
#[derive(Debug, Clone, PartialEq)]
pub struct StoredSoul {
    pub entity_type: String,
    pub max_health: f32,
}

impl StoredSoul {
    /// A soul of `entity_type` whose maximum health was not saved.
    pub fn of(entity_type: &str) -> StoredSoul {
        StoredSoul {
            entity_type: entity_type.to_owned(),
            max_health: 0.0,
        }
    }

    /// Whether the soul names an entity (upstream `Soul.hasEntity`): a soul
    /// read from a component always does; the empty default does not.
    pub fn has_entity(&self) -> bool {
        !self.entity_type.is_empty()
    }
}

/// One soul-binding recipe as the carried files declare it (upstream
/// `SoulBindingRecipe`): the FE one craft costs, the experience it wants
/// (recorded; the XP tank is a later slice), one of the three exclusive soul
/// selectors, the ingredient and the output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoulBindingRecipe {
    /// The recipe's file id (`enderio:soulbinding/infested_cobblestone`).
    pub id: String,
    /// Total FE one craft costs (upstream `getBaseEnergyCost`).
    pub energy: u32,
    /// The experience level upstream drains from the XP tank.
    pub experience: u32,
    /// The exact entity type the soul must name, when the recipe names one.
    pub entity_type: Option<String>,
    /// Upstream `mob_category`: not judged here (recorded gap).
    pub mob_category: Option<String>,
    /// Upstream `soul_data`: not judged here (recorded gap).
    pub soul_data: Option<String>,
    /// The item ids the ingredient accepts (a tag expanded when read).
    pub input: Vec<String>,
    /// The output item id.
    pub output: String,
    /// The output count.
    pub output_count: u32,
    /// Whether the ingredient's components are copied onto the output
    /// (upstream `copyInputComponents`).
    pub copy_input_components: bool,
}

impl SoulBindingRecipe {
    /// The recipe's products: the bound item and one empty soul vial
    /// (upstream `getResultStacks`: the recipe output then
    /// `EIOItems.SOUL_VIAL.getDefaultInstance()`).
    pub fn craft(&self) -> SoulBindingCraft {
        SoulBindingCraft {
            output: self.output.clone(),
            output_count: self.output_count,
        }
    }
}

/// One binder craft's bound product (the empty vial is always the second).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoulBindingCraft {
    pub output: String,
    pub output_count: u32,
}

/// Whether a stored soul and an ingredient satisfy `recipe`, upstream
/// `SoulBindingRecipe.matches`: the soul slot holds a bound soul storage
/// whose soul is not empty, the ingredient matches, and the recipe's soul
/// selector accepts the soul.
pub fn soul_binding_matches(
    recipe: &SoulBindingRecipe,
    soul: Option<&StoredSoul>,
    input_item: &str,
) -> bool {
    let Some(soul) = soul else {
        return false;
    };
    if !soul.has_entity() {
        return false;
    }
    if !recipe.input.iter().any(|id| id == input_item) {
        return false;
    }
    match (
        recipe.entity_type.as_deref(),
        recipe.mob_category.as_deref(),
        recipe.soul_data.as_deref(),
    ) {
        (Some(wanted), None, None) => wanted == soul.entity_type,
        // No selector: any soul (upstream binds whatever the vial holds).
        (None, None, None) => true,
        // A mob category needs the entity type's category table and a
        // soul-data selector needs the soul data reload listener; neither
        // surface exists in this port, so these forms are never guessed.
        _ => false,
    }
}

/// The soul vial's stack limit: one vial holds one soul, and the content
/// declares `max_stack_size` 1 (a recorded deviation from upstream's default
/// 64; a filled vial never stacks anyway because of its component).
pub const SOUL_VIAL_STACK_LIMIT: u32 = 1;

/// Whether both output slots can take one craft: the bound item in the first
/// and one empty soul vial in the second (empty, or the same item with room).
pub fn binder_output_fits(
    bound: Option<&MachineSlot>,
    vial: Option<&MachineSlot>,
    craft: &SoulBindingCraft,
) -> bool {
    let fits = |slot: Option<&MachineSlot>, item: &str, count: u32, limit: u32| match slot {
        None => true,
        Some(slot) => slot.item == item && slot.count + count <= limit,
    };
    fits(
        bound,
        &craft.output,
        craft.output_count,
        MACHINE_STACK_LIMIT,
    ) && fits(vial, SOUL_VIAL, 1, SOUL_VIAL_STACK_LIMIT)
}

/// One soul binder menu write's values: what the four data slots carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BinderMenuData {
    /// FE the current craft has consumed.
    pub progress: u32,
    /// The recipe's total FE.
    pub total: u32,
    /// The energy buffer, for the energy bar's per-mille.
    pub energy: u32,
    /// The machine state set's mask: what the activity indicator draws.
    pub states: u16,
}

/// Write the binder menu's data slots into `data`, growing it to the declared
/// count: the consumed FE, the recipe's total, the energy bar in per-mille and
/// the state mask, capped to the 16-bit wire. Answers whether anything
/// changed (so the tick only asks for a writeback when it did).
pub fn binder_write_data(data: &mut Vec<i32>, menu: &BinderMenuData) -> bool {
    write_menu_data(
        data,
        BINDER_DATA_SLOTS,
        &[
            menu.progress,
            menu.total,
            energy_permille(menu.energy, SOUL_BINDER_CAPACITY),
            menu.states as u32,
        ],
    )
}

/// The arrow's filled fraction from the binder menu data: consumed FE over
/// the recipe's total. An unknown recipe (no total) is empty.
pub fn binder_progress_fraction(progress: i32, total: i32) -> f32 {
    progress_fraction(progress, total)
}

/// The binder screen's size: upstream `SoulBinderScreen` is 176 x 166.
pub const BINDER_SCREEN_WIDTH: f32 = 176.0;
pub const BINDER_SCREEN_HEIGHT: f32 = 166.0;

/// The screen's player-inventory origin: upstream `addPlayerInventorySlots(8,
/// 84)`; the pin lays the hotbar out 58 below the first row.
pub const BINDER_SCREEN_INVENTORY_X: f32 = 8.0;
pub const BINDER_SCREEN_INVENTORY_Y: f32 = 84.0;

// The inventory (three main rows and the hotbar 58 below the first) and its
// nine columns stay inside the screen.
const _: () = assert!(BINDER_SCREEN_INVENTORY_Y + 2.0 * 18.0 + 16.0 <= BINDER_SCREEN_HEIGHT);
const _: () = assert!(BINDER_SCREEN_INVENTORY_Y + 58.0 + 16.0 <= BINDER_SCREEN_HEIGHT);
const _: () = assert!(BINDER_SCREEN_INVENTORY_X + 9.0 * 18.0 <= BINDER_SCREEN_WIDTH);

/// Each binder machine slot's screen position, in container order (the soul,
/// the ingredient, the two outputs, the capacitor): upstream `SoulBinderMenu`
/// puts the soul at (38, 34), the ingredient at (59, 34), the outputs at
/// (112, 34) and (134, 34) and the capacitor at (12, 60); this port keeps the
/// capacitor last in the container, a recorded order deviation (the same one
/// the alloy smelter carries).
pub const BINDER_SCREEN_SLOTS: [[f32; 2]; BINDER_SLOTS] = [
    [38.0, 34.0],
    [59.0, 34.0],
    [112.0, 34.0],
    [134.0, 34.0],
    [12.0, 60.0],
];

/// The progress arrow's box on the screen, `[x, y, width, height]`: upstream
/// `ProgressWidget.LeftRight` at (80, 34), 24 x 17.
pub const BINDER_ARROW: [f32; 4] = [80.0, 34.0, 24.0, 17.0];

/// The energy bar's box on the screen, `[x, y, width, height]`: upstream
/// `CapacitorEnergyWidget` at (16, 14), 9 x 42, filled bottom-up.
pub const BINDER_ENERGY_BAR: [f32; 4] = [16.0, 14.0, 9.0, 42.0];

/// The screen's slot list: every machine slot placed, none hidden.
pub fn binder_screen_layout() -> Vec<Option<[f32; 2]>> {
    BINDER_SCREEN_SLOTS.iter().map(|&at| Some(at)).collect()
}

// ---------------------------------------------------------------------------
// The shaped entity-storage crafting recipes: the fifth recipe family
// ---------------------------------------------------------------------------

/// The `enderio:shaped_entity_storage` crafting serializer's kind name
/// (upstream `EIORecipes.SHAPED_ENTITY_STORAGE`, a `WrappedShapedRecipe`
/// serializer over vanilla's shaped recipe codec). The registry owns the
/// namespace, so the kind's id is `<mod>:shaped_entity_storage`.
pub const SHAPED_ENTITY_STORAGE_KIND: &str = "shaped_entity_storage";

/// The broken spawner item: upstream `EIOItems.BROKEN_SPAWNER`, the soul
/// binder's crafted soul storage (a writable soul-bindable item).
pub const BROKEN_SPAWNER: &str = "enderio:broken_spawner";

/// The powered spawner block item: upstream `EIOBlocks.POWERED_SPAWNER_ITEM`,
/// the shaped entity-storage recipe's result (a writable soul-bindable item).
pub const POWERED_SPAWNER: &str = "enderio:powered_spawner";

/// The ingredient one symbol of a shaped entity-storage recipe names in its
/// `key`: an exact item id or an item tag (without its `#`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapedIngredient {
    /// An exact item id (`{"item": "enderio:broken_spawner"}`).
    Item(String),
    /// An item tag, without its leading `#` (`{"tag": "c:ingots/soularium"}`).
    Tag(String),
}

/// One decoded `enderio:shaped_entity_storage` crafting recipe: upstream
/// `ShapedEntityStorageRecipe` wraps a vanilla shaped recipe and only matches
/// while a soul storage holding a soul sits in the grid, binding that soul
/// onto the crafted result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapedEntityStorageRecipe {
    /// The shaped pattern's rows, top to bottom; spaces are empty cells. The
    /// rows are already shrunk as vanilla's `ShapedRecipePattern.shrink` does.
    pub pattern: Vec<String>,
    /// The pattern's symbols and the ingredient each names.
    pub key: Vec<(char, ShapedIngredient)>,
    /// The result item id.
    pub result: String,
    /// The result stack count (1..=99).
    pub result_count: u32,
}

impl ShapedEntityStorageRecipe {
    /// Validate and keep one decoded recipe: one to three rows of equal width
    /// (at most three columns), every non-space symbol named in `key`, a
    /// non-empty pattern, and a result count of 1 through 99.
    pub fn new(
        pattern: Vec<String>,
        key: Vec<(char, ShapedIngredient)>,
        result: &str,
        result_count: u32,
    ) -> Result<ShapedEntityStorageRecipe, String> {
        todo!("shaped entity-storage recipe validation")
    }

    /// The ingredient `symbol` names, if the key carries it.
    pub fn ingredient(&self, symbol: char) -> Option<&ShapedIngredient> {
        todo!("shaped entity-storage key lookup")
    }

    /// The pattern's width in cells (0 for a pattern with no rows).
    pub fn width(&self) -> usize {
        todo!("shaped entity-storage pattern width")
    }

    /// The pattern's height in rows.
    pub fn height(&self) -> usize {
        todo!("shaped entity-storage pattern height")
    }
}

/// Apply vanilla's `ShapedRecipePattern.shrink` to raw pattern rows: validate
/// one to three rows of equal width (at most three columns), then drop empty
/// border rows and columns. An all-space pattern shrinks to no rows.
pub fn shrink_shaped_pattern(rows: &[String]) -> Result<Vec<String>, String> {
    todo!("shaped pattern shrink")
}

/// Whether `ingredient` accepts the item `id`; `in_tag` answers
/// `(item_id, tag_id)` membership for the current item tags.
fn shaped_ingredient_matches(
    ingredient: &ShapedIngredient,
    id: &str,
    in_tag: &dyn Fn(&str, &str) -> bool,
) -> bool {
    match ingredient {
        ShapedIngredient::Item(want) => id == want,
        ShapedIngredient::Tag(tag) => in_tag(id, tag),
    }
}

/// Whether the wrapped shaped recipe matches the grid snapshot: `cells` is
/// row-major `grid_width x grid_height` item ids, and the pattern may sit at
/// any offset of a grid at least as large (cells outside the pattern must be
/// empty; spaces inside it must be empty). A pattern with no rows matches
/// nothing.
pub fn shaped_pattern_matches(
    recipe: &ShapedEntityStorageRecipe,
    grid_width: usize,
    grid_height: usize,
    cells: &[Option<String>],
    in_tag: &dyn Fn(&str, &str) -> bool,
) -> bool {
    todo!("shaped pattern match")
}

/// Whether `item` is a soul storage upstream registers `SOUL_BINDABLE_ITEM`
/// for among the carried items: the soul vial (read-only) and the two
/// writable bindable items (the broken spawner and the powered spawner).
pub fn soul_storage_item(item: &str) -> bool {
    todo!("soul storage item")
}

/// Whether upstream's `ShapedEntityStorageRecipe.assemble` can bind a soul
/// onto `item` (`SoulBoundUtils.tryBindSoul` asks `canBind`): the carried
/// writable bindable items. The soul vial is read-only, so a vial result is
/// never bound; any other item is not bindable at all.
pub fn soul_bindable_target(item: &str) -> bool {
    todo!("soul bindable target")
}

/// Whether the grid holds a soul storage whose soul has an entity (upstream
/// `ShapedEntityStorageRecipe.getItemStoringEntity`): the index of the first
/// such cell, searched row-major. `cell_has_soul` tells whether a cell holds
/// a soul storage carrying a soul (the glue reads the `enderio:soul`
/// component).
pub fn shaped_entity_storage_source(
    grid_width: usize,
    grid_height: usize,
    cells: &[Option<String>],
    cell_has_soul: &dyn Fn(usize) -> bool,
) -> Option<usize> {
    todo!("shaped entity-storage soul source")
}

/// Whether the shaped entity-storage recipe matches the grid snapshot:
/// upstream `ShapedEntityStorageRecipe.matches` requires a soul storage with
/// a soul in the grid and the wrapped shaped recipe matching. Returns the
/// index of that soul storage (the soul `assemble` binds onto the result).
pub fn shaped_entity_storage_matches(
    recipe: &ShapedEntityStorageRecipe,
    grid_width: usize,
    grid_height: usize,
    cells: &[Option<String>],
    in_tag: &dyn Fn(&str, &str) -> bool,
    cell_has_soul: &dyn Fn(usize) -> bool,
) -> Option<usize> {
    todo!("shaped entity-storage match")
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
            smelting: false,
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
        // Three inputs, the output and the capacitor.
        assert_eq!(ALLOY_SLOTS, 5);
        assert_eq!(ALLOY_OUTPUT_SLOT, 3);
        assert_eq!(ALLOY_CAPACITOR_SLOT, 4);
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
        let craft = AlloyCraft {
            output: recipe.output.clone(),
            output_count: recipe.output_count,
            consumed: 1,
        };
        assert!(alloy_output_fits(None, &craft));
        assert!(alloy_output_fits(
            alloy_slot("minecraft:red_dye", 1).as_ref(),
            &craft
        ));
        assert!(alloy_output_fits(
            alloy_slot("minecraft:red_dye", 52).as_ref(),
            &craft
        ));
        // 53 + 12 overflows a stack.
        assert!(!alloy_output_fits(
            alloy_slot("minecraft:red_dye", 53).as_ref(),
            &craft
        ));
        // Another item blocks it.
        assert!(!alloy_output_fits(
            alloy_slot("minecraft:dirt", 1).as_ref(),
            &craft
        ));
    }

    fn smelting_recipe() -> AlloyRecipe {
        AlloyRecipe {
            id: "minecraft:iron_ingot_from_smelting_raw_iron".into(),
            energy: 1_500,
            inputs: vec![alloy_input(1, &["minecraft:raw_iron"])],
            output: "minecraft:iron_ingot".into(),
            output_count: 1,
            smelting: true,
        }
    }

    #[test]
    fn the_alloy_modes_keep_upstreams_ids_names_and_pairs() {
        assert_eq!(AlloySmelterMode::Furnace.saved(), 0);
        assert_eq!(AlloySmelterMode::All.saved(), 1);
        assert_eq!(AlloySmelterMode::Alloys.saved(), 2);
        assert_eq!(AlloySmelterMode::Furnace.name(), "furnace");
        assert_eq!(AlloySmelterMode::All.name(), "all");
        assert_eq!(AlloySmelterMode::Alloys.name(), "alloys");
        assert_eq!(
            AlloySmelterMode::named("alloys"),
            Some(AlloySmelterMode::Alloys)
        );
        assert_eq!(AlloySmelterMode::named("sometimes"), None);
        assert_eq!(AlloySmelterMode::from_saved(0), AlloySmelterMode::Furnace);
        assert_eq!(AlloySmelterMode::from_saved(1), AlloySmelterMode::All);
        assert_eq!(AlloySmelterMode::from_saved(2), AlloySmelterMode::Alloys);
        // An id this build does not know reads the field default, ALL.
        assert_eq!(AlloySmelterMode::from_saved(7), AlloySmelterMode::All);
        assert_eq!(ALLOY_MODE_DEFAULT, AlloySmelterMode::All);
        // The canSmelt/canAlloy pair, upstream's constructor arguments.
        assert!(AlloySmelterMode::Furnace.can_smelt());
        assert!(!AlloySmelterMode::Furnace.can_alloy());
        assert!(AlloySmelterMode::All.can_smelt());
        assert!(AlloySmelterMode::All.can_alloy());
        assert!(!AlloySmelterMode::Alloys.can_smelt());
        assert!(AlloySmelterMode::Alloys.can_alloy());
    }

    #[test]
    fn a_mode_accepts_only_the_recipes_it_can_run() {
        assert!(alloy_mode_accepts(AlloySmelterMode::Furnace, true));
        assert!(!alloy_mode_accepts(AlloySmelterMode::Furnace, false));
        assert!(alloy_mode_accepts(AlloySmelterMode::All, true));
        assert!(alloy_mode_accepts(AlloySmelterMode::All, false));
        assert!(!alloy_mode_accepts(AlloySmelterMode::Alloys, true));
        assert!(alloy_mode_accepts(AlloySmelterMode::Alloys, false));
    }

    #[test]
    fn a_redstone_blocked_alloy_smelter_accepts_no_task() {
        // Upstream canAcceptTask(): hasEnergy() && !isRedstoneBlocked().
        assert!(alloy_can_accept_task(
            64_000,
            RedstoneControl::AlwaysActive,
            false
        ));
        assert!(alloy_can_accept_task(
            64_000,
            RedstoneControl::AlwaysActive,
            true
        ));
        // A blocking mode wins over the buffer, whatever the signal.
        assert!(!alloy_can_accept_task(
            64_000,
            RedstoneControl::NeverActive,
            false
        ));
        assert!(!alloy_can_accept_task(
            64_000,
            RedstoneControl::NeverActive,
            true
        ));
        // The signal-sensitive modes read the block's own signal.
        assert!(alloy_can_accept_task(
            64_000,
            RedstoneControl::ActiveWithSignal,
            true
        ));
        assert!(!alloy_can_accept_task(
            64_000,
            RedstoneControl::ActiveWithSignal,
            false
        ));
        assert!(alloy_can_accept_task(
            64_000,
            RedstoneControl::ActiveWithoutSignal,
            false
        ));
        assert!(!alloy_can_accept_task(
            64_000,
            RedstoneControl::ActiveWithoutSignal,
            true
        ));
        // No FE: nothing is accepted even with the control open.
        assert!(!alloy_can_accept_task(
            0,
            RedstoneControl::AlwaysActive,
            false
        ));
    }

    #[test]
    fn the_alloy_redstone_picker_press_cycles_the_four_modes_and_hits_its_square() {
        // Upstream AlloySmelterScreen: the picker at
        // (imageWidth - 6 - 16, 6 + 55 - (16 + 2)) = (154, 43), 16 x 16, one
        // button above the mode widget at (154, 61).
        assert_eq!(ALLOY_REDSTONE_WIDGET, [154.0, 43.0, 16.0, 16.0]);
        assert_eq!(ALLOY_REDSTONE_WIDGET[1] + 18.0, ALLOY_MODE_WIDGET[1]);
        assert!(alloy_redstone_at([162.0, 51.0]), "the widget's centre");
        assert!(!alloy_redstone_at([153.0, 51.0]), "one pixel left");
        assert!(!alloy_redstone_at([162.0, 59.0]), "one pixel below");
        // A press on the mode widget is not a press on the redstone picker.
        assert!(alloy_mode_at([162.0, 69.0]));
        assert!(!alloy_redstone_at([162.0, 69.0]));
        // The picker cycles the same four modes as the Stirling's.
        assert_eq!(
            redstone_picker_next(RedstoneControl::AlwaysActive, true),
            RedstoneControl::NeverActive
        );
        assert_eq!(
            redstone_picker_next(RedstoneControl::NeverActive, false),
            RedstoneControl::AlwaysActive
        );
        // The mode widget's ids and the picker's never collide on the one
        // menu-button channel.
        for mode in [
            AlloySmelterMode::Furnace,
            AlloySmelterMode::All,
            AlloySmelterMode::Alloys,
        ] {
            for control in [
                RedstoneControl::AlwaysActive,
                RedstoneControl::ActiveWithSignal,
                RedstoneControl::ActiveWithoutSignal,
                RedstoneControl::NeverActive,
            ] {
                assert_ne!(mode.saved(), ALLOY_REDSTONE_BUTTON_BASE + control.saved());
            }
        }
    }

    #[test]
    fn a_smelting_recipe_matches_one_ingredient_across_slots_and_scales_its_output() {
        let recipe = smelting_recipe();
        let one = [alloy_slot("minecraft:raw_iron", 1), None, None];
        assert!(alloy_matches(&one, &recipe));
        let craft = alloy_craft(&one, &recipe).expect("one raw iron matches");
        assert_eq!(craft.output, "minecraft:iron_ingot");
        assert_eq!(craft.output_count, 1);
        assert_eq!(craft.consumed, 1);
        // Up to three matching items are consumed, and the output multiplies.
        let many = [
            alloy_slot("minecraft:raw_iron", 2),
            None,
            alloy_slot("minecraft:raw_iron", 5),
        ];
        let craft = alloy_craft(&many, &recipe).expect("two slots of raw iron match");
        assert_eq!(craft.consumed, 3);
        assert_eq!(craft.output_count, 3);
        assert!(alloy_output_fits(None, &craft));
        assert!(!alloy_output_fits(
            alloy_slot("minecraft:iron_ingot", 62).as_ref(),
            &craft
        ));
        // Another item in any slot refuses it, and so does an empty inventory.
        let other = [
            alloy_slot("minecraft:raw_iron", 1),
            alloy_slot("minecraft:dirt", 1),
            None,
        ];
        assert!(!alloy_matches(&other, &recipe));
        assert!(!alloy_matches(&[None, None, None], &recipe));
    }

    #[test]
    fn smelting_consumption_takes_the_matched_items_from_the_last_slot_first() {
        let mut slots = [
            alloy_slot("minecraft:raw_iron", 2),
            alloy_slot("minecraft:raw_iron", 2),
            None,
        ];
        alloy_consume(&mut slots, &smelting_recipe());
        // Three items total: the last matching slot first, then the next.
        assert_eq!(slots[0], alloy_slot("minecraft:raw_iron", 1));
        assert_eq!(slots[1], None);
        assert_eq!(slots[2], None);
    }

    #[test]
    fn the_mode_widget_press_cycles_the_three_modes_and_hits_its_square() {
        assert_eq!(ALLOY_MODE_WIDGET, [154.0, 61.0, 16.0, 16.0]);
        assert!(alloy_mode_at([154.0, 61.0]));
        assert!(alloy_mode_at([169.0, 76.0]));
        assert!(!alloy_mode_at([153.0, 61.0]));
        assert!(!alloy_mode_at([154.0, 77.0]));
        // A left press advances in declaration order, a right one retreats.
        assert_eq!(
            alloy_mode_next(AlloySmelterMode::Furnace, false),
            AlloySmelterMode::All
        );
        assert_eq!(
            alloy_mode_next(AlloySmelterMode::All, false),
            AlloySmelterMode::Alloys
        );
        assert_eq!(
            alloy_mode_next(AlloySmelterMode::Alloys, false),
            AlloySmelterMode::Furnace
        );
        assert_eq!(
            alloy_mode_next(AlloySmelterMode::Furnace, true),
            AlloySmelterMode::Alloys
        );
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
                Some([8.0, 89.0]),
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

    /// One alloy menu write with the IO slots left fresh: the non-IO wire
    /// values are what this helper's tests assert.
    fn alloy_data(
        progress: u32,
        total: u32,
        energy: u32,
        mode: AlloySmelterMode,
        control: RedstoneControl,
    ) -> AlloyMenuData {
        AlloyMenuData {
            progress,
            total,
            energy,
            mode,
            control,
            io: MachineIOConfig::new(),
            io_open: false,
            states: 0,
        }
    }

    #[test]
    fn the_alloy_menu_data_carries_progress_total_energy_mode_and_redstone_to_the_wire() {
        let mut data = Vec::new();
        let menu = alloy_data(
            800,
            1600,
            0,
            AlloySmelterMode::All,
            RedstoneControl::AlwaysActive,
        );
        assert!(alloy_write_data(&mut data, &menu));
        assert_eq!(data, [800, 1600, 0, 1, 0, 0, 0, 0, 0]);
        // The same values write nothing (the tick stays Unchanged).
        assert!(!alloy_write_data(&mut data, &menu));
        let menu = AlloyMenuData {
            progress: 20,
            energy: 32_000,
            mode: AlloySmelterMode::Alloys,
            control: RedstoneControl::NeverActive,
            ..menu
        };
        assert!(alloy_write_data(&mut data, &menu));
        assert_eq!(data, [20, 1600, 500, 2, 3, 0, 0, 0, 0]);
        // The wire is 16-bit: a larger value is capped, never wrapped.
        let menu = AlloyMenuData {
            progress: 70_000,
            total: 90_000,
            mode: AlloySmelterMode::Furnace,
            control: RedstoneControl::ActiveWithSignal,
            ..menu
        };
        assert!(alloy_write_data(&mut data, &menu));
        assert_eq!(
            data,
            [
                i32::from(i16::MAX),
                i32::from(i16::MAX),
                500,
                0,
                1,
                0,
                0,
                0,
                0
            ]
        );
        assert_eq!(data.len(), ALLOY_DATA_SLOTS);
    }

    #[test]
    fn the_alloy_activity_indicator_reads_its_own_menu_slot() {
        // Upstream AlloySmelterScreen.init passes `menu::getMachineStates` to
        // its ActivityWidget, so the smelter's own set crosses the menu in a
        // data slot of its own - the mask the widget draws and tooltips.
        let states = machine_state_mask(&[MachineState::Active, MachineState::FullOutput]);
        let base = alloy_data(
            800,
            1600,
            32_000,
            AlloySmelterMode::All,
            RedstoneControl::AlwaysActive,
        );
        let menu = AlloyMenuData { states, ..base };
        let mut data = Vec::new();
        assert!(alloy_write_data(&mut data, &menu));
        assert_eq!(data.len(), ALLOY_DATA_SLOTS);
        assert_eq!(ALLOY_DATA_SLOTS, 9);
        assert_eq!(data[ALLOY_DATA_STATES], states as i32);
        // FULL_OUTPUT (an ERROR) outranks ACTIVE, so that is the drawn icon.
        assert_eq!(
            activity_type(data[ALLOY_DATA_STATES] as u16),
            MachineStateType::Error
        );
        // A changed set changes the slot (the tick asks for the writeback).
        let changed = AlloyMenuData {
            states: machine_state_mask(&[MachineState::Active]),
            ..menu
        };
        assert!(alloy_write_data(&mut data, &changed));
        assert_eq!(
            activity_type(data[ALLOY_DATA_STATES] as u16),
            MachineStateType::Active
        );
    }

    #[test]
    fn the_alloy_activity_widget_sits_where_upstream_puts_it() {
        // Upstream AlloySmelterScreen.init:
        // new ActivityWidget(leftPos + 153, topPos + 89, ...), 16 x 16.
        assert_eq!(ALLOY_ACTIVITY_WIDGET, [153.0, 89.0, 16.0, 16.0]);
        assert!(alloy_activity_at([161.0, 97.0]), "the widget's centre");
        assert!(!alloy_activity_at([152.0, 97.0]), "one pixel left");
        assert!(!alloy_activity_at([161.0, 105.0]), "one pixel below");
        assert!(!alloy_activity_at([161.0, 69.0]), "not the mode widget");
        assert!(!alloy_activity_at([161.0, 51.0]), "not the redstone picker");
        assert!(!alloy_activity_at([161.0, 33.0]), "not the IO button");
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
        // The input, the four outputs, the grinding-ball slot and the
        // capacitor.
        assert_eq!(SAG_SLOTS, 7);
        assert_eq!(SAG_GRINDING_BALL_SLOT, 5);
        assert_eq!(SAG_CAPACITOR_SLOT, 6);
        assert_eq!(SAG_OUTPUT_SLOTS, 4);
    }

    #[test]
    fn the_sag_mill_is_powered_only_with_energy_a_task_and_no_redstone_block() {
        // Upstream `ProgressMachineBlock.POWERED`, set from `SagMillBlockEntity
        // .isActive()`: `canAct() && hasEnergy() && craftingTaskHost.hasTask()`.
        assert!(sag_powered(true, true, true), "a grinding mill is lit");
        assert!(
            !sag_powered(false, true, true),
            "a redstone-blocked mill is dark"
        );
        assert!(!sag_powered(true, false, true), "an empty buffer is dark");
        assert!(!sag_powered(true, true, false), "a finished craft is dark");
        // The task is a matched recipe with a positive total; completing the
        // craft clears both, so the state goes dark on the same tick.
        assert!(sag_has_task("enderio:sag_milling/coal", 2400));
        assert!(!sag_has_task("", 0), "no recipe, no task");
        assert!(
            !sag_has_task("enderio:sag_milling/coal", 0),
            "a total is required"
        );
        assert!(!sag_has_task("", 2400), "a recipe is required");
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
                Some([8.0, 89.0]),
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
    fn the_sag_menu_data_carries_progress_total_energy_redstone_and_the_ball_to_the_wire() {
        let ball = ball_named("enderio:dark_steel_grinding_ball");
        let fresh = BallWear { ball, damage: 0 };
        let worn = BallWear { ball, damage: 1680 };
        let running = SagMenuData {
            progress: 800,
            total: 2400,
            energy: 0,
            control: RedstoneControl::AlwaysActive,
            ball: None,
            states: machine_state_mask(&[MachineState::Active]),
            io: MachineIOConfig::new(),
            io_open: false,
        };
        let mut data = Vec::new();
        assert!(sag_write_data(&mut data, &running));
        assert_eq!(data, [800, 2400, 0, 0, 0, 0, 1, 0, 0, 0]);
        // The same values write nothing (the tick stays Unchanged).
        assert!(!sag_write_data(&mut data, &running));
        let with_ball = SagMenuData {
            progress: 20,
            total: 2400,
            energy: 32_000,
            control: RedstoneControl::ActiveWithSignal,
            ball: Some(worn),
            states: machine_state_mask(&[MachineState::Active, MachineState::FullOutput]),
            io: MachineIOConfig::new(),
            io_open: false,
        };
        assert!(sag_write_data(&mut data, &with_ball));
        // The ball slots: the wear in per-mille (123,320 of 125,000 left is
        // 986 after truncation) and the data-map index plus one (dark steel is
        // the second entry); the state slot carries the set's mask.
        assert_eq!(data, [20, 2400, 500, 1, 986, 2, 9, 0, 0, 0]);
        // A fresh ball is the full bar; a used-up one is the empty bar.
        let fresh_menu = SagMenuData {
            ball: Some(fresh),
            states: 0,
            ..running
        };
        sag_write_data(&mut data, &fresh_menu);
        assert_eq!(data[SAG_DATA_BALL], 1000);
        assert_eq!(data[SAG_DATA_BALL_KIND], 2);
        assert_eq!(data[SAG_DATA_STATES], 0);
        let used_up = BallWear {
            ball,
            damage: 125_000,
        };
        let used_up_menu = SagMenuData {
            ball: Some(used_up),
            states: machine_state_mask(&[MachineState::NoPower, MachineState::Redstone]),
            ..running
        };
        sag_write_data(&mut data, &used_up_menu);
        assert_eq!(data[SAG_DATA_BALL], 0, "a used-up ball reads empty");
        assert_eq!(data[SAG_DATA_BALL_KIND], 2, "its kind is still named");
        assert_eq!(data[SAG_DATA_STATES], 20, "no power and blocked");
        // The wire is 16-bit: a larger value is capped, never wrapped.
        let capped = SagMenuData {
            progress: 70_000,
            total: 90_000,
            energy: 32_000,
            control: RedstoneControl::NeverActive,
            ball: None,
            states: u16::MAX,
            io: MachineIOConfig::new(),
            io_open: false,
        };
        assert!(sag_write_data(&mut data, &capped));
        assert_eq!(data[0], i32::from(i16::MAX));
        assert_eq!(data[1], i32::from(i16::MAX));
        assert_eq!(data[2], 500);
        assert_eq!(data[3], 3);
        assert_eq!(data[4], 0);
        assert_eq!(data[5], 0);
        assert_eq!(data[6], i32::from(i16::MAX));
        assert_eq!(data[7], 0);
        assert_eq!(data[8], 0);
        assert_eq!(data[9], 0);
        assert_eq!(data.len(), SAG_DATA_SLOTS);
    }

    #[test]
    fn the_sag_redstone_picker_press_cycles_the_four_modes_and_hits_its_square() {
        // Upstream SagMillScreen.init: the picker at
        // (leftPos + imageWidth - 6 - 16, topPos + 6 + 55) = (154, 61), 16 x 16.
        assert_eq!(SAG_REDSTONE_WIDGET, [154.0, 61.0, 16.0, 16.0]);
        assert!(sag_redstone_at([162.0, 69.0]), "the widget's centre");
        assert!(!sag_redstone_at([153.0, 69.0]), "one pixel left");
        assert!(!sag_redstone_at([162.0, 77.0]), "one pixel below");
        // A press elsewhere on the panel is not a press on the picker.
        assert!(!sag_redstone_at([162.0, 51.0]));
        // The picker cycles the same four modes as the other machines'.
        assert_eq!(
            redstone_picker_next(RedstoneControl::AlwaysActive, true),
            RedstoneControl::NeverActive
        );
        assert_eq!(
            redstone_picker_next(RedstoneControl::NeverActive, false),
            RedstoneControl::AlwaysActive
        );
    }

    #[test]
    fn the_sag_ball_widget_reads_the_wear_top_down() {
        // Upstream SagMillScreen.init: new GrindingBallWidget(142 + leftPos,
        // 39 + topPos), 4 x 16.
        assert_eq!(SAG_BALL_WIDGET, [142.0, 39.0, 4.0, 16.0]);
        assert!(sag_ball_at([144.0, 47.0]), "the widget's centre");
        assert!(!sag_ball_at([141.0, 47.0]), "one pixel left");
        assert!(!sag_ball_at([144.0, 55.0]), "one pixel below");
        // The picker and the ball bar are different boxes.
        assert!(!sag_ball_at([162.0, 69.0]));
        assert!(!sag_redstone_at([144.0, 47.0]));
        // The dark steel ball after one craft: 1,680 of 125,000 worn is
        // 98.656 % left, per-mille 986 truncated.
        let ball = ball_named("enderio:dark_steel_grinding_ball");
        let worn = BallWear { ball, damage: 1680 };
        assert_eq!(worn.remaining_permille(), 986);
        // The bar's top offset, upstream's
        // `ceil(height * (1 - durability))`: the whole height with no ball,
        // one pixel at 986, none for a fresh one.
        assert_eq!(sag_ball_offset(0), 16.0);
        assert_eq!(sag_ball_offset(986), 1.0);
        assert_eq!(sag_ball_offset(1000), 0.0);
        // It is the ceiling, not a round: a hair under a row already clips it.
        assert_eq!(sag_ball_offset(999), 1.0);
        assert_eq!(sag_ball_offset(937), 2.0);
        assert_eq!(sag_ball_offset(938), 1.0);
        // A damaged slot never overdraws the bar.
        assert_eq!(sag_ball_offset(-5), 16.0);
        assert_eq!(sag_ball_offset(4000), 0.0);
    }

    #[test]
    fn the_ball_tooltip_names_the_ball_and_its_remaining_percentage() {
        let ball = ball_named("enderio:dark_steel_grinding_ball");
        let worn = BallWear { ball, damage: 1680 };
        let kind = ball_kind(Some(&worn));
        assert_eq!(kind, 2, "dark steel is the second data-map entry");
        assert_eq!(ball_from_kind(kind), Some(ball));
        assert_eq!(ball_kind(None), 0);
        assert_eq!(ball_from_kind(0), None);
        assert_eq!(ball_from_kind(99), None, "an unknown kind reads as no ball");
        assert_eq!(
            sag_ball_tooltip(worn.remaining_permille() as i32, kind),
            [
                "Remaining: 98%",
                "Grinding ball: enderio:dark_steel_grinding_ball"
            ]
        );
        // No wear, no tooltip (upstream gates it on a positive durability).
        assert!(sag_ball_tooltip(0, kind).is_empty());
        // An unknown kind still shows what is left, without a name.
        assert_eq!(sag_ball_tooltip(500, 0), ["Remaining: 50%"]);
    }

    #[test]
    fn the_sag_activity_widget_is_upstreams_and_hits_its_square() {
        // Upstream SagMillScreen.init: new ActivityWidget(leftPos + 153,
        // topPos + 89, menu::getMachineStates, true), 16 x 16.
        assert_eq!(SAG_ACTIVITY_WIDGET, [153.0, 89.0, 16.0, 16.0]);
        assert!(sag_activity_at([161.0, 97.0]), "the widget's centre");
        assert!(!sag_activity_at([152.0, 97.0]), "one pixel left");
        assert!(!sag_activity_at([161.0, 105.0]), "one pixel below");
        // The mill's three widgets are different boxes.
        assert!(!sag_activity_at([162.0, 69.0]), "not the redstone picker");
        assert!(!sag_activity_at([144.0, 47.0]), "not the ball bar");
        assert!(!sag_redstone_at([161.0, 97.0]));
        assert!(!sag_ball_at([161.0, 97.0]));
    }

    #[test]
    fn machine_states_keep_upstreams_types_and_priorities() {
        // MachineStateType: ACTIVE(0), IDLE(1), ERROR(2), DISABLED(3); the
        // widget draws the highest priority number.
        let priorities: Vec<i32> = MachineStateType::ALL
            .iter()
            .copied()
            .map(MachineStateType::priority)
            .collect();
        assert_eq!(priorities, [0, 1, 2, 3]);
        assert_eq!(
            MachineStateType::ALL.map(MachineStateType::name),
            ["active", "idle", "error", "disabled"]
        );
        // The instances: upstream MachineState.ACTIVE / EMPTY_INPUT /
        // NO_POWER / FULL_OUTPUT / FULL_POWER / REDSTONE.
        assert_eq!(MachineState::Active.kind(), MachineStateType::Active);
        assert_eq!(MachineState::EmptyInput.kind(), MachineStateType::Idle);
        assert_eq!(MachineState::NoPower.kind(), MachineStateType::Error);
        assert_eq!(MachineState::FullOutput.kind(), MachineStateType::Error);
        assert_eq!(MachineState::FullPower.kind(), MachineStateType::Error);
        assert_eq!(MachineState::Redstone.kind(), MachineStateType::Disabled);
        // Every state has its own bit, and the mask round-trips in order.
        let mask = machine_state_mask(&MachineState::ALL);
        assert_eq!(mask.count_ones(), 6);
        assert_eq!(MachineState::from_mask(mask), MachineState::ALL);
        assert_eq!(MachineState::from_mask(0), Vec::new());
        assert_eq!(
            MachineState::from_mask(u16::MAX),
            MachineState::ALL,
            "unknown bits read as nothing"
        );
    }

    #[test]
    fn the_sag_state_set_is_upstreams() {
        let active = machine_state_mask(&[MachineState::Active]);
        let empty = machine_state_mask(&[MachineState::EmptyInput]);
        let no_power = machine_state_mask(&[MachineState::NoPower]);
        let full = machine_state_mask(&[MachineState::FullOutput]);
        let redstone = machine_state_mask(&[MachineState::Redstone]);
        // A grinding mill with input and power: only ACTIVE.
        assert_eq!(machine_states(true, true, true, true, false), active);
        // Nothing matches its input: EMPTY_INPUT (upstream type IDLE).
        assert_eq!(machine_states(true, true, false, false, false), empty);
        // A redstone-blocked mill with an empty buffer and no input:
        // REDSTONE, NO_POWER and EMPTY_INPUT together.
        assert_eq!(
            machine_states(false, false, false, false, false),
            empty | no_power | redstone
        );
        // A finished craft waiting for output room: FULL_OUTPUT beside ACTIVE.
        assert_eq!(machine_states(true, true, true, true, true), active | full);
        // A blocked mill that also holds a task is not ACTIVE (isActive()
        // reads canAct), but it is REDSTONE.
        assert_eq!(machine_states(false, true, true, true, false), redstone);
    }

    #[test]
    fn the_activity_widget_draws_the_highest_priority_state() {
        let running = machine_state_mask(&[MachineState::Active]);
        let waiting = machine_state_mask(&[MachineState::Active, MachineState::FullOutput]);
        let blocked = machine_state_mask(&[MachineState::FullOutput, MachineState::Redstone]);
        let starved = machine_state_mask(&[MachineState::NoPower, MachineState::FullOutput]);
        let empty = machine_state_mask(&[MachineState::EmptyInput]);
        assert_eq!(activity_state(running), Some(MachineState::Active));
        // ERROR beats ACTIVE, DISABLED beats ERROR.
        assert_eq!(activity_state(waiting), Some(MachineState::FullOutput));
        assert_eq!(activity_state(blocked), Some(MachineState::Redstone));
        // No state at all: the widget falls back to IDLE.
        assert_eq!(activity_state(0), None);
        assert_eq!(activity_type(0), MachineStateType::Idle);
        assert_eq!(activity_type(empty), MachineStateType::Idle);
        assert_eq!(activity_type(running), MachineStateType::Active);
        // Ties keep the earlier declared state (upstream's set order is
        // unspecified; this port is deterministic).
        assert_eq!(activity_state(starved), Some(MachineState::NoPower));
    }

    #[test]
    fn the_activity_indicator_is_coloured_and_labelled_per_state_type() {
        // The four icon classes draw four different fills.
        let mut fills: Vec<u32> = MachineStateType::ALL
            .iter()
            .copied()
            .map(activity_fill)
            .collect();
        assert_eq!(
            MachineStateType::ALL.map(activity_label),
            ["A", "I", "!", "R"]
        );
        let count = fills.len();
        fills.sort_unstable();
        fills.dedup();
        assert_eq!(fills.len(), count, "two state types share one fill colour");
        // The idle fallback is the idle class's own fill.
        assert_eq!(
            activity_fill(activity_type(0)),
            activity_fill(MachineStateType::Idle)
        );
        assert_eq!(
            activity_fill(activity_type(machine_state_mask(&[MachineState::NoPower]))),
            activity_fill(MachineStateType::Error)
        );
    }

    #[test]
    fn the_activity_tooltip_names_the_states_and_drops_active_beside_others() {
        let one = machine_state_mask(&[MachineState::Active]);
        let waiting = machine_state_mask(&[MachineState::Active, MachineState::FullOutput]);
        let blocked = machine_state_mask(&[MachineState::Redstone, MachineState::NoPower]);
        // One state: its own line, ACTIVE included.
        assert_eq!(activity_tooltip(one), ["The machine is active"]);
        // Several: ACTIVE is dropped, as upstream's tooltip filters it.
        assert_eq!(
            activity_tooltip(waiting),
            ["There is not enough room for the output"]
        );
        // None: IDLE.
        assert_eq!(activity_tooltip(0), ["The machine is idle"]);
        // Several non-active states: every line, in declaration order.
        assert_eq!(
            activity_tooltip(blocked),
            [
                "There is not enough power to use the machine",
                "The machine is blocked by redstone"
            ]
        );
    }

    // The Stirling generator.

    #[test]
    fn a_stirling_coal_burns_for_the_jars_ticks_and_makes_the_jars_energy() {
        // EnergyConfig: burnSpeed 0.375, fuel efficiency 80 %: coal's 1,600
        // furnace ticks last floor(1600 x 0.375 x 0.8) = 480 machine ticks.
        assert_eq!(stirling_burn_ticks(1600), 480);
        assert_eq!(stirling_burn_ticks(100), 30); // a stick's 100
        assert_eq!(stirling_burn_ticks(0), 0);
        // One coal: ignite, then 480 ticks at 40 FE each (the buffer drained
        // every tick, as the machine pushes it out) make exactly 480 x 40.
        let lit = stirling_tick(0, 0, 0, Some(1600));
        assert!(lit.consumed);
        assert_eq!(lit.burn_time, 480);
        assert_eq!(lit.burn_duration, 480);
        let mut made = 0;
        let mut burn = lit;
        for _ in 0..480 {
            burn = stirling_tick(burn.burn_time, burn.burn_duration, 0, None);
            made += burn.energy;
        }
        assert_eq!(made, 19_200);
        assert_eq!(burn.burn_time, 0, "the coal is used up after its 480 ticks");
        // The last burning tick generated too; the next one does not.
        assert_eq!(stirling_tick(0, 480, 0, None).energy, 0);
    }

    #[test]
    fn the_stirling_generator_is_powered_exactly_while_it_burns() {
        // Upstream ProgressMachineBlock.POWERED from isActive(): lit while the
        // burn has ticks left, cleared the tick it runs out.
        assert!(!stirling_powered(0, true), "an idle generator is unpowered");
        assert!(stirling_powered(1, true), "the last burn tick is still lit");
        assert!(stirling_powered(480, true), "a fresh coal");
        // Through the tick: ignition lights it in the same tick, the burn
        // keeps it lit, and the tick that spends the last burn tick with no
        // fuel clears it.
        let lit = stirling_tick(0, 0, 0, Some(1600));
        assert!(lit.consumed);
        assert!(stirling_powered(lit.burn_time, true));
        let last = stirling_tick(1, 480, 0, None);
        assert_eq!(last.burn_time, 0);
        assert!(!stirling_powered(last.burn_time, true));
        // A burning generator that ignites the next fuel on its last tick
        // stays lit (upstream's generation-before-intake order).
        let relit = stirling_tick(1, 480, 0, Some(1600));
        assert_eq!(relit.burn_time, 480);
        assert!(stirling_powered(relit.burn_time, true));
    }

    #[test]
    fn a_redstone_blocked_stirling_generator_takes_no_fuel_but_finishes_its_burn() {
        // Upstream StirlingGeneratorBlockEntity.serverTick: the generation
        // block runs first and ignores redstone ("We ignore redstone control
        // here"); only the fuel intake is behind canAct().
        let blocked = stirling_tick_with(0, 0, 0, Some(1600), stirling_stats(0), false);
        assert!(
            !blocked.consumed,
            "a redstone-blocked generator takes no fuel"
        );
        assert_eq!((blocked.burn_time, blocked.energy), (0, 0));
        let burning = stirling_tick_with(480, 480, 0, Some(1600), stirling_stats(0), false);
        assert!(!burning.consumed);
        assert_eq!(burning.burn_time, 479, "a started burn keeps burning");
        assert_eq!(burning.energy, 40, "and still generates FE");
        // canAct() is RedstoneControl.isActive over the block's signal.
        for (control, signal, acts) in [
            (RedstoneControl::AlwaysActive, false, true),
            (RedstoneControl::ActiveWithSignal, true, true),
            (RedstoneControl::ActiveWithSignal, false, false),
            (RedstoneControl::ActiveWithoutSignal, false, true),
            (RedstoneControl::ActiveWithoutSignal, true, false),
            (RedstoneControl::NeverActive, true, false),
            (RedstoneControl::NeverActive, false, false),
        ] {
            assert_eq!(
                machine_can_act(control, signal),
                acts,
                "{control:?} {signal}"
            );
        }
    }

    #[test]
    fn the_stirling_generator_is_unpowered_while_its_redstone_control_blocks_it() {
        // isActive() is canAct() && isGenerating(): a burning generator under
        // never_active reads powered=false even though the burn continues.
        assert!(stirling_powered(480, true));
        assert!(!stirling_powered(480, false), "never_active hides the burn");
        assert!(!stirling_powered(1, false), "the last tick too");
        assert!(!stirling_powered(0, true), "and an idle one is unpowered");
    }

    #[test]
    fn the_stirling_generator_reads_its_saved_redstone_control_with_the_machines_default() {
        // MachineBlockEntity's field default is ALWAYS_ACTIVE; the saved tag is
        // the mode's serialized name (MachineNBTKeys.REDSTONE_CONTROL).
        assert_eq!(MACHINE_REDSTONE_KEY, "RedstoneControl");
        assert_eq!(MACHINE_REDSTONE_DEFAULT, RedstoneControl::AlwaysActive);
        assert_eq!(machine_redstone(None), RedstoneControl::AlwaysActive);
        for (saved, want) in [
            ("always_active", RedstoneControl::AlwaysActive),
            ("active_with_signal", RedstoneControl::ActiveWithSignal),
            (
                "active_without_signal",
                RedstoneControl::ActiveWithoutSignal,
            ),
            ("never_active", RedstoneControl::NeverActive),
        ] {
            assert_eq!(machine_redstone(Some(saved)), want, "{saved}");
        }
        // An unknown name (a newer save) reads the default, never a panic.
        assert_eq!(
            machine_redstone(Some("boss_mode")),
            RedstoneControl::AlwaysActive
        );
    }

    #[test]
    fn the_stirling_pickers_press_cycles_the_four_modes_and_hits_its_square() {
        // Upstream StirlingGeneratorScreen: the picker at
        // (imageWidth - 6 - 16, 6), 16 x 16.
        assert_eq!(STIRLING_REDSTONE_WIDGET, [154.0, 6.0, 16.0, 16.0]);
        assert!(stirling_redstone_at([162.0, 14.0]), "the widget's centre");
        assert!(!stirling_redstone_at([153.0, 14.0]), "one pixel left");
        assert!(!stirling_redstone_at([162.0, 22.0]), "one pixel below");
        // A left press advances in enum order, a right press retreats, both
        // wrapping (BaseEnumPickerWidget.selectNext(button != RIGHT)).
        for (from, backwards, to) in [
            (
                RedstoneControl::AlwaysActive,
                false,
                RedstoneControl::ActiveWithSignal,
            ),
            (
                RedstoneControl::ActiveWithSignal,
                false,
                RedstoneControl::ActiveWithoutSignal,
            ),
            (
                RedstoneControl::ActiveWithoutSignal,
                false,
                RedstoneControl::NeverActive,
            ),
            (
                RedstoneControl::NeverActive,
                false,
                RedstoneControl::AlwaysActive,
            ),
            (
                RedstoneControl::AlwaysActive,
                true,
                RedstoneControl::NeverActive,
            ),
            (
                RedstoneControl::NeverActive,
                true,
                RedstoneControl::ActiveWithoutSignal,
            ),
        ] {
            assert_eq!(
                redstone_picker_next(from, backwards),
                to,
                "{from:?} {backwards}"
            );
        }
        // The drawing tells the modes apart: four distinct fills and labels.
        let modes = [
            RedstoneControl::AlwaysActive,
            RedstoneControl::ActiveWithSignal,
            RedstoneControl::ActiveWithoutSignal,
            RedstoneControl::NeverActive,
        ];
        let mut fills: Vec<u32> = modes.iter().copied().map(redstone_picker_fill).collect();
        let mut labels: Vec<&str> = modes.iter().copied().map(redstone_picker_label).collect();
        fills.sort_unstable();
        fills.dedup();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(fills.len(), 4, "four modes, four fills");
        assert_eq!(labels.len(), 4, "four modes, four labels");
    }

    #[test]
    fn the_stirling_menu_data_carries_the_redstone_mode() {
        let mut data = Vec::new();
        assert!(stirling_write_data(
            &mut data,
            &stirling_data(0, 0, 0, RedstoneControl::NeverActive)
        ));
        assert_eq!(
            data[STIRLING_DATA_REDSTONE],
            RedstoneControl::NeverActive.saved()
        );
        // An unchanged mode writes nothing (the tick stays Unchanged).
        assert!(!stirling_write_data(
            &mut data,
            &stirling_data(0, 0, 0, RedstoneControl::NeverActive)
        ));
        assert!(stirling_write_data(
            &mut data,
            &stirling_data(0, 0, 0, RedstoneControl::ActiveWithSignal)
        ));
        assert_eq!(data[STIRLING_DATA_REDSTONE], 1);
    }

    #[test]
    fn the_stirling_generator_ignites_one_fuel_and_only_when_idle() {
        // A burning generator spends a burn tick and makes 40 FE; it takes
        // no new fuel while it burns.
        let burning = stirling_tick(480, 480, 0, Some(1600));
        assert!(!burning.consumed);
        assert_eq!(burning.burn_time, 479);
        assert_eq!(burning.burn_duration, 480);
        assert_eq!(burning.energy, 40);
        // Idle with fuel: it ignites one (generation happens before the
        // intake, so this tick makes nothing).
        let lit = stirling_tick(0, 0, 0, Some(1600));
        assert!(lit.consumed);
        assert_eq!((lit.burn_time, lit.burn_duration), (480, 480));
        assert_eq!(lit.energy, 0);
        // Idle with no fuel: nothing to take.
        let empty = stirling_tick(0, 0, 0, None);
        assert!(!empty.consumed);
        assert_eq!((empty.burn_time, empty.energy), (0, 0));
        // A full buffer takes no fuel either (upstream's buffer < capacity).
        let full = stirling_tick(0, 0, STIRLING_GENERATOR_CAPACITY, Some(1600));
        assert!(!full.consumed);
        assert_eq!(full.burn_time, 0);
    }

    #[test]
    fn the_stirling_generator_buffer_caps_at_its_capacity() {
        assert_eq!(STIRLING_GENERATOR_CAPACITY, 64_000);
        assert_eq!(STIRLING_GENERATION, 40);
        // 63,990 + 40 caps at 64,000: the last 30 FE are lost, as addEnergy's
        // min() loses them.
        let capped = stirling_tick(5, 5, 63_990, None);
        assert_eq!(capped.energy, 64_000);
        assert_eq!(capped.burn_time, 4);
        // Below the cap the whole 40 lands.
        let roomy = stirling_tick(5, 5, 63_950, None);
        assert_eq!(roomy.energy, 63_990);
    }

    #[test]
    fn the_stirling_generator_shares_its_buffer_evenly() {
        // Upstream distributeEnergyEvenly: an even split of what is left over
        // the receivers still to try, the remainder going to the earlier ones.
        assert_eq!(energy_share(40, 1), 40);
        assert_eq!(energy_share(40, 2), 20);
        assert_eq!(energy_share(40, 3), 13);
        assert_eq!(energy_share(3, 2), 1);
        assert_eq!(energy_share(0, 4), 0);
        assert_eq!(energy_share(40, 0), 0);
        // The whole cascade over three receivers, as the support loop runs it.
        let (mut left, mut receivers, mut shares) = (40, 3, Vec::new());
        while receivers > 0 {
            let share = energy_share(left, receivers);
            shares.push(share);
            left -= share;
            receivers -= 1;
        }
        assert_eq!(shares, [13, 13, 14]);
        assert_eq!(left, 0);
    }

    #[test]
    fn the_stirling_burn_fraction_reads_remaining_over_duration_and_clamps() {
        assert_eq!(stirling_burn_fraction(0, 0), 0.0, "no fuel is empty");
        assert_eq!(stirling_burn_fraction(480, 480), 1.0, "a fresh coal");
        assert_eq!(stirling_burn_fraction(240, 480), 0.5, "half burnt");
        assert_eq!(stirling_burn_fraction(0, 480), 0.0, "used up");
        // A stale read past the duration or below zero never overdraws.
        assert_eq!(stirling_burn_fraction(600, 480), 1.0);
        assert_eq!(stirling_burn_fraction(-5, 480), 0.0);
    }

    /// One Stirling menu write with the IO slots left fresh and no machine
    /// state: the non-IO wire values are what this helper's tests assert.
    fn stirling_data(
        burn_time: u32,
        burn_duration: u32,
        energy: u32,
        control: RedstoneControl,
    ) -> StirlingMenuData {
        StirlingMenuData {
            burn_time,
            burn_duration,
            energy,
            capacity: STIRLING_GENERATOR_CAPACITY,
            control,
            io: MachineIOConfig::new(),
            io_open: false,
            states: 0,
        }
    }

    #[test]
    fn the_stirling_menu_data_carries_burn_and_duration_capped_to_the_wire() {
        let mut data = Vec::new();
        let always = RedstoneControl::AlwaysActive;
        assert!(stirling_write_data(
            &mut data,
            &stirling_data(480, 480, 0, always)
        ));
        assert_eq!(data, [480, 480, 0, 0, 0, 0, 0, 0]);
        assert_eq!(STIRLING_DATA_BURN, 0);
        assert_eq!(STIRLING_DATA_DURATION, 1);
        assert_eq!(STIRLING_DATA_ENERGY, 2);
        assert_eq!(STIRLING_DATA_REDSTONE, 3);
        // The same values write nothing (the tick stays Unchanged).
        assert!(!stirling_write_data(
            &mut data,
            &stirling_data(480, 480, 0, always)
        ));
        assert!(stirling_write_data(
            &mut data,
            &stirling_data(460, 480, 32_000, always)
        ));
        assert_eq!(data, [460, 480, 500, 0, 0, 0, 0, 0]);
        // The wire is 16-bit: a larger value is capped, never wrapped.
        assert!(stirling_write_data(
            &mut data,
            &stirling_data(70_000, 90_000, 32_000, always)
        ));
        assert_eq!(
            data,
            [i32::from(i16::MAX), i32::from(i16::MAX), 500, 0, 0, 0, 0, 0]
        );
        assert_eq!(data.len(), STIRLING_DATA_SLOTS);
    }

    #[test]
    fn the_stirling_activity_indicator_reads_its_own_menu_slot() {
        // Upstream StirlingGeneratorMenu syncs getMachineStates through its
        // own data slot; the widget draws the highest-priority state of it.
        let capacity = STIRLING_GENERATOR_CAPACITY;
        let mut data = Vec::new();
        let burning = stirling_states(480, true, true, 40, capacity, false);
        let mut menu = stirling_data(480, 480, 40, RedstoneControl::AlwaysActive);
        menu.states = burning;
        assert!(stirling_write_data(&mut data, &menu));
        assert_eq!(data[STIRLING_DATA_STATES], i32::from(burning));
        assert_eq!(
            activity_type(data[STIRLING_DATA_STATES] as u16),
            MachineStateType::Active
        );
        // After the burn, with the fuel gone and no input left: IDLE.
        let idle = stirling_states(0, true, false, 19_200, capacity, false);
        let mut menu = stirling_data(0, 480, 19_200, RedstoneControl::AlwaysActive);
        menu.states = idle;
        assert!(stirling_write_data(&mut data, &menu));
        assert_eq!(data[STIRLING_DATA_STATES], i32::from(idle));
        assert_eq!(
            activity_type(data[STIRLING_DATA_STATES] as u16),
            MachineStateType::Idle
        );
        assert_eq!(STIRLING_DATA_SLOTS, 8);
    }

    #[test]
    fn the_stirling_activity_widget_sits_where_upstream_puts_it() {
        // Upstream StirlingGeneratorScreen.init: new ActivityWidget(leftPos +
        // imageWidth - 6 - 16, topPos + 16 * 4, menu::getMachineStates),
        // 16 x 16 - (154, 64) on the 176 x 166 panel, the old icon set.
        assert_eq!(STIRLING_ACTIVITY_WIDGET, [154.0, 64.0, 16.0, 16.0]);
        assert!(stirling_activity_at([162.0, 72.0]), "the widget's centre");
        assert!(!stirling_activity_at([153.0, 72.0]), "one pixel left");
        assert!(!stirling_activity_at([162.0, 80.0]), "one pixel below");
        // The generator's other widgets are different boxes.
        assert!(!stirling_activity_at([162.0, 14.0]), "not the picker");
        assert!(!stirling_activity_at([162.0, 32.0]), "not the IO button");
        assert!(!stirling_activity_at([88.0, 59.0]), "not the burn widget");
        assert!(!stirling_redstone_at([162.0, 72.0]));
    }

    #[test]
    fn the_stirling_state_set_is_upstreams() {
        let active = machine_state_mask(&[MachineState::Active]);
        let empty = machine_state_mask(&[MachineState::EmptyInput]);
        let full_power = machine_state_mask(&[MachineState::FullPower]);
        let redstone = machine_state_mask(&[MachineState::Redstone]);
        let cap = STIRLING_GENERATOR_CAPACITY;
        // Burning with fuel and energy, under the control: only ACTIVE.
        assert_eq!(stirling_states(480, true, true, 40, cap, false), active);
        // After the burn with an empty fuel slot: EMPTY_INPUT (upstream type
        // IDLE) - the frame the e2e reads as idle.
        assert_eq!(stirling_states(0, true, false, 19_200, cap, false), empty);
        // A full buffer with a capacitor installed: FULL_POWER; without one
        // upstream's widget reads it only when isCapacitorInstalled().
        assert_eq!(stirling_states(0, true, true, cap, cap, true), full_power);
        assert_eq!(stirling_states(0, true, true, cap, cap, false), 0);
        // The control blocking action: REDSTONE, and never ACTIVE.
        assert_eq!(stirling_states(480, false, true, 40, cap, false), redstone);
        // Upstream clears EMPTY_INPUT again while the generator is active, so
        // a burning generator with an empty slot does not report it.
        assert_eq!(stirling_states(480, true, false, 40, cap, false), active);
        // NO_POWER is never in the set: the Stirling's updatePowerState is a
        // no-op, so an empty buffer alone reports nothing.
        assert_eq!(stirling_states(0, true, true, 0, cap, false), 0);
    }

    #[test]
    fn the_stirling_screen_places_the_fuel_slot_and_hides_none() {
        let layout = stirling_screen_layout();
        assert_eq!(layout.len(), STIRLING_SLOTS);
        assert_eq!(layout, vec![Some([80.0, 34.0]), Some([12.0, 60.0])]);
        assert!(
            layout.iter().all(Option::is_some),
            "no machine slot is hidden"
        );
        // The burn widget is 14 x 14 at (80, 52), above the player inventory.
        assert_eq!(STIRLING_BURN, [80.0, 52.0, 14.0, 14.0]);
        assert_eq!(STIRLING_SCREEN_WIDTH, 176.0);
        assert_eq!(STIRLING_SCREEN_HEIGHT, 166.0);
        assert_eq!(STIRLING_SCREEN_INVENTORY_X, 8.0);
        assert_eq!(STIRLING_SCREEN_INVENTORY_Y, 84.0);
    }

    #[test]
    fn the_capacitor_items_carry_upstreams_levels() {
        assert_eq!(CAPACITORS.len(), 3);
        assert_eq!(capacitor_level(Some("enderio:basic_capacitor")), 1);
        assert_eq!(capacitor_level(Some("enderio:double_layer_capacitor")), 2);
        assert_eq!(capacitor_level(Some("enderio:octadic_capacitor")), 3);
        assert_eq!(capacitor_level(None), 0, "an empty slot");
        assert_eq!(
            capacitor_level(Some("minecraft:coal")),
            0,
            "not a capacitor"
        );
    }

    #[test]
    fn the_capacitors_scale_energy_capacity_quadratically() {
        // Upstream `QuadraticScalable(ENERGY_CAPACITY, 64_000)`.
        assert_eq!(capacitor_quadratic(64_000, 3), 576_000);
        assert_eq!(capacitor_quadratic(64_000, 2), 256_000);
        assert_eq!(capacitor_quadratic(64_000, 1), 64_000);
        assert_eq!(
            capacitor_quadratic(64_000, 0),
            64_000,
            "no capacitor keeps the base (the recorded deviation)"
        );
        // The smelter's 20 FE/t use is the same quadratic.
        assert_eq!(capacitor_quadratic(20, 3), 180);
    }

    #[test]
    fn the_capacitors_scale_generation_linearly_and_efficiency_in_steps() {
        assert_eq!(STIRLING_FUEL_EFFICIENCY_STEP, 20);
        assert_eq!(capacitor_linear(40, 3), 120);
        assert_eq!(capacitor_linear(40, 2), 80);
        assert_eq!(capacitor_linear(40, 1), 40);
        assert_eq!(capacitor_linear(40, 0), 40, "no capacitor keeps the base");
        assert_eq!(
            capacitor_stepped(80, 20, 0),
            80,
            "upstream's no-capacitor base"
        );
        assert_eq!(capacitor_stepped(80, 20, 1), 100);
        assert_eq!(capacitor_stepped(80, 20, 2), 120);
        assert_eq!(capacitor_stepped(80, 20, 3), 140);
    }

    #[test]
    fn the_stirling_stats_are_upstreams_three_scalables() {
        assert_eq!(
            stirling_stats(0),
            StirlingStats {
                capacity: 64_000,
                generation: 40,
                efficiency: 80
            }
        );
        assert_eq!(
            stirling_stats(1),
            StirlingStats {
                capacity: 64_000,
                generation: 40,
                efficiency: 100
            }
        );
        assert_eq!(
            stirling_stats(2),
            StirlingStats {
                capacity: 256_000,
                generation: 80,
                efficiency: 120
            }
        );
        assert_eq!(
            stirling_stats(3),
            StirlingStats {
                capacity: 576_000,
                generation: 120,
                efficiency: 140
            }
        );
    }

    #[test]
    fn the_stirling_generator_with_an_octadic_capacitor_burns_longer_and_makes_more() {
        // floor(1600 x 0.375 x efficiency/100), in f32 as Java evaluates it.
        assert_eq!(stirling_burn_ticks_for(1600, 80), 480);
        assert_eq!(stirling_burn_ticks_for(1600, 100), 600);
        assert_eq!(stirling_burn_ticks_for(1600, 120), 720);
        assert_eq!(stirling_burn_ticks_for(1600, 140), 840);
        // The same one coal: 840 ticks x 120 FE.
        let stats = stirling_stats(3);
        let mut state = stirling_tick_with(0, 0, 0, Some(1600), stats, true);
        assert_eq!(state.burn_time, 840);
        assert_eq!(state.burn_duration, 840);
        assert!(state.consumed);
        for _ in 0..840 {
            state = stirling_tick_with(
                state.burn_time,
                state.burn_duration,
                state.energy,
                None,
                stats,
                true,
            );
        }
        assert_eq!(state.burn_time, 0);
        assert_eq!(state.energy, 100_800, "840 x 120");
        // The buffer caps at the capacitor's capacity.
        let capped = stirling_tick_with(5, 5, 576_000 - 60, None, stats, true);
        assert_eq!(capped.energy, 576_000);
        // The un-capacitored generator is the base (the brief's control).
        assert_eq!(
            stirling_tick_with(0, 0, 0, Some(1600), stirling_stats(0), true).burn_time,
            480
        );
    }

    #[test]
    fn the_energy_bar_crosses_stored_over_capacity_in_per_mille() {
        assert_eq!(energy_permille(0, 64_000), 0);
        assert_eq!(energy_permille(32_000, 64_000), 500);
        assert_eq!(energy_permille(64_000, 64_000), 1000);
        assert_eq!(energy_permille(100_800, 576_000), 175);
        assert_eq!(energy_permille(9_000, 64_000), 140); // 140.625 truncated
        assert_eq!(
            energy_permille(70_000, 64_000),
            1000,
            "over capacity reads full"
        );
        assert_eq!(energy_permille(10, 0), 0, "no capacity is empty");
        assert!((energy_bar_fraction(500) - 0.5).abs() < f32::EPSILON);
        assert_eq!(energy_bar_fraction(-20), 0.0);
        assert_eq!(energy_bar_fraction(4_000), 1.0);
    }

    #[test]
    fn the_io_mode_carries_upstreams_flags_and_cycles_its_five_modes() {
        // IOMode's own table: NONE(true,true), PUSH(false,true),
        // PULL(true,false), BOTH(true,true), DISABLED(false,false).
        assert!(MachineIOMode::None.can_input());
        assert!(MachineIOMode::None.can_output());
        assert!(!MachineIOMode::Push.can_input());
        assert!(MachineIOMode::Push.can_output());
        assert!(MachineIOMode::Pull.can_input());
        assert!(!MachineIOMode::Pull.can_output());
        assert!(MachineIOMode::Both.can_input());
        assert!(MachineIOMode::Both.can_output());
        assert!(!MachineIOMode::Disabled.can_input());
        assert!(!MachineIOMode::Disabled.can_output());
        assert!(
            MachineIOMode::ALL[..4]
                .iter()
                .all(|mode| mode.can_connect())
        );
        assert!(!MachineIOMode::Disabled.can_connect());
        // The saved ids and serialized names are upstream's ordinals.
        assert_eq!(MachineIOMode::None.saved(), 0);
        assert_eq!(MachineIOMode::Push.saved(), 1);
        assert_eq!(MachineIOMode::Pull.saved(), 2);
        assert_eq!(MachineIOMode::Both.saved(), 3);
        assert_eq!(MachineIOMode::Disabled.saved(), 4);
        assert_eq!(MachineIOMode::None.name(), "none");
        assert_eq!(MachineIOMode::Push.name(), "push");
        assert_eq!(MachineIOMode::Pull.name(), "pull");
        assert_eq!(MachineIOMode::Both.name(), "both");
        assert_eq!(MachineIOMode::Disabled.name(), "disable");
        for mode in MachineIOMode::ALL {
            assert_eq!(MachineIOMode::from_saved(mode.saved()), mode);
            assert_eq!(MachineIOMode::named(mode.name()), Some(mode));
            assert_eq!(mode.next().previous(), mode);
        }
        // The cycle is the declaration order, wrapping.
        assert_eq!(MachineIOMode::None.next(), MachineIOMode::Push);
        assert_eq!(MachineIOMode::Both.next(), MachineIOMode::Disabled);
        assert_eq!(MachineIOMode::Disabled.next(), MachineIOMode::None);
        assert_eq!(MachineIOMode::None.previous(), MachineIOMode::Disabled);
        // Damaged saved data is the default, never a panic.
        assert_eq!(MachineIOMode::from_saved(5), MachineIOMode::None);
        assert_eq!(MachineIOMode::from_saved(-1), MachineIOMode::None);
        assert_eq!(MachineIOMode::named("bogus"), None);
        assert_eq!(MachineIOMode::default(), MachineIOMode::None);
    }

    #[test]
    fn the_io_config_packs_six_faces_into_two_wire_slots_and_round_trips() {
        let fresh = MachineIOConfig::new();
        assert_eq!(fresh, MachineIOConfig::default());
        assert!((0..FACE_COUNT).all(|face| fresh.mode(face) == MachineIOMode::None));
        let config = MachineIOConfig::new()
            .with_mode(NORTH, MachineIOMode::Pull)
            .with_mode(EAST, MachineIOMode::Push)
            .with_mode(DOWN, MachineIOMode::Both)
            .with_mode(SOUTH, MachineIOMode::Disabled);
        // Three bits per face, low face first: down/up/north in A,
        // south/west/east in B.
        assert_eq!(config.saved_a(), (2 << 6) | 3);
        assert_eq!(config.saved_b(), (1 << 6) | 4);
        assert_eq!(
            MachineIOConfig::from_saved(config.saved_a(), config.saved_b()),
            config
        );
        // A 3-bit group outside the five modes reads none.
        let damaged = MachineIOConfig::from_saved(7 | (7 << 3) | (7 << 6), 7);
        assert_eq!(damaged.mode(NORTH), MachineIOMode::None);
        assert_eq!(MachineIOConfig::from_saved(0, 0), MachineIOConfig::new());
        let pulled = MachineIOConfig::from_mode(|_| MachineIOMode::Pull);
        assert_eq!(pulled.mode(WEST), MachineIOMode::Pull);
    }

    #[test]
    fn the_io_button_and_cells_hit_their_squares_inside_the_overlay() {
        // Upstream SagMillScreen.init: the button at (154, 43). The overlay's
        // strip is a recorded position deviation (the pin cannot click over a
        // menu slot): 162 wide over the band above the inventory.
        assert_eq!(SAG_IO_BUTTON, [154.0, 43.0, 16.0, 16.0]);
        assert_eq!(SAG_IO_OVERLAY, [7.0, 105.0, 162.0, 21.0]);
        assert!(io_button_at(SAG_IO_BUTTON, [154.0, 43.0]));
        assert!(io_button_at(SAG_IO_BUTTON, [169.9, 58.9]));
        assert!(!io_button_at(SAG_IO_BUTTON, [153.9, 43.0]));
        assert!(!io_button_at(SAG_IO_BUTTON, [154.0, 59.0]));
        // One cell per face, all inside the panel and none overlapping.
        for (face, cell) in SAG_IO_CELLS.iter().enumerate() {
            let [x, y, w, h] = *cell;
            assert!(x >= SAG_IO_OVERLAY[0] && x + w <= SAG_IO_OVERLAY[0] + SAG_IO_OVERLAY[2]);
            assert!(y >= SAG_IO_OVERLAY[1] && y + h <= SAG_IO_OVERLAY[1] + SAG_IO_OVERLAY[3]);
            assert_eq!(io_cell_at(&SAG_IO_CELLS, [x, y]), Some(face));
            assert_eq!(
                io_cell_at(&SAG_IO_CELLS, [x + w - 0.1, y + h - 0.1]),
                Some(face)
            );
            assert_eq!(io_cell_at(&SAG_IO_CELLS, [x + w, y]), None);
            // No machine slot sits under a cell.
            for [sx, sy] in SAG_SCREEN_SLOTS {
                assert!(
                    sx + 16.0 <= x || sx >= x + w || sy + 16.0 <= y || sy >= y + h,
                    "cell {face} covers the slot at {sx},{sy}"
                );
            }
        }
        assert_eq!(io_cell_at(&SAG_IO_CELLS, [0.0, 0.0]), None);
    }

    #[test]
    fn the_io_menu_button_ids_decode_face_and_mode() {
        // The toggle is above the pickers' 0..=7 ids.
        assert_eq!(IO_TOGGLE_BUTTON, 8);
        assert_eq!(io_button_target(IO_TOGGLE_BUTTON), Some(IOButton::Toggle));
        for face in 0..FACE_COUNT {
            for mode in MachineIOMode::ALL {
                let id = io_mode_button(face, mode);
                assert!(id >= IO_MODE_BUTTON_BASE);
                assert_eq!(io_button_target(id), Some(IOButton::Mode(face, mode)));
            }
        }
        // The pickers' ids and out-of-range ones are not IO buttons (the
        // toggle's own id aside).
        for id in 0..IO_TOGGLE_BUTTON {
            assert_eq!(io_button_target(id), None);
        }
        for id in IO_TOGGLE_BUTTON + 1..IO_MODE_BUTTON_BASE {
            assert_eq!(io_button_target(id), None);
        }
        assert_eq!(io_button_target(IO_MODE_BUTTON_BASE + 30), None);
        assert_eq!(io_button_target(-4), None);
    }

    #[test]
    fn the_sag_menu_data_carries_the_io_config_and_the_overlay_flag() {
        let io = MachineIOConfig::new()
            .with_mode(NORTH, MachineIOMode::Pull)
            .with_mode(EAST, MachineIOMode::Disabled);
        let menu = SagMenuData {
            progress: 1_200,
            total: 2_400,
            energy: 32_000,
            control: RedstoneControl::NeverActive,
            ball: None,
            states: 0,
            io,
            io_open: true,
        };
        let mut data = Vec::new();
        assert!(sag_write_data(&mut data, &menu));
        assert_eq!(data.len(), SAG_DATA_SLOTS);
        assert_eq!(SAG_DATA_SLOTS, 10);
        assert_eq!(data[SAG_DATA_IO_A], io.saved_a());
        assert_eq!(data[SAG_DATA_IO_B], io.saved_b());
        assert_eq!(data[SAG_DATA_IO_OPEN], 1);
        assert_eq!(sag_io_config(&data), io);
        assert!(sag_io_open(&data));
        // A second write of the same values changes nothing.
        assert!(!sag_write_data(&mut data, &menu));
        // The flag is off by default and a short snapshot reads defaults.
        let closed = SagMenuData {
            io_open: false,
            ..menu
        };
        assert!(sag_write_data(&mut data, &closed));
        assert!(!sag_io_open(&data));
        assert!(!sag_io_open(&[]));
        assert_eq!(sag_io_config(&[]), MachineIOConfig::new());
    }

    #[test]
    fn the_sag_slot_policy_is_upstreams_layout_and_a_face_follows_its_mode() {
        // The layout: input and ball insert, the four outputs extract,
        // the capacitor neither.
        let inserts: Vec<usize> = (0..SAG_SLOTS)
            .filter(|&slot| sag_slot_inserts(slot))
            .collect();
        let extracts: Vec<usize> = (0..SAG_SLOTS)
            .filter(|&slot| sag_slot_extracts(slot))
            .collect();
        assert_eq!(inserts, [SAG_INPUT_SLOT, SAG_GRINDING_BALL_SLOT]);
        assert_eq!(extracts, [1, 2, 3, 4]);
        assert!(!sag_slot_inserts(SAG_CAPACITOR_SLOT));
        assert!(!sag_slot_extracts(SAG_CAPACITOR_SLOT));
        // The face gate is upstream's IOMode table.
        assert!(face_allows(MachineIOMode::None, true));
        assert!(face_allows(MachineIOMode::None, false));
        assert!(
            !face_allows(MachineIOMode::Push, true),
            "push takes no external put"
        );
        assert!(face_allows(MachineIOMode::Push, false));
        assert!(face_allows(MachineIOMode::Pull, true));
        assert!(!face_allows(MachineIOMode::Pull, false));
        assert!(face_allows(MachineIOMode::Both, true));
        assert!(face_allows(MachineIOMode::Both, false));
        assert!(!face_allows(MachineIOMode::Disabled, true));
        assert!(!face_allows(MachineIOMode::Disabled, false));
    }

    #[test]
    fn the_io_line_names_the_non_default_faces() {
        assert_eq!(MachineIOConfig::new().line(), "IO: none");
        let config = MachineIOConfig::new()
            .with_mode(NORTH, MachineIOMode::Pull)
            .with_mode(SOUTH, MachineIOMode::Push);
        assert_eq!(config.line(), "IO: north=pull, south=push");
    }

    /// One screen's IO widget geometry: the button hits its own 16x16 square,
    /// and every face cell lies inside the strip, hits its own square and
    /// covers no machine slot.
    fn check_io_screen(
        button: [f32; 4],
        overlay: [f32; 4],
        cells: &[[f32; 4]; FACE_COUNT],
        slots: &[[f32; 2]],
        inventory_y: f32,
    ) {
        assert_eq!(
            button[0], 154.0,
            "the button is on the panel's right column"
        );
        assert_eq!(button[2..], [16.0, 16.0], "the button is 16 x 16");
        assert!(io_button_at(button, [button[0], button[1]]));
        assert!(io_button_at(button, [button[0] + 15.9, button[1] + 15.9]));
        assert!(!io_button_at(button, [button[0] - 0.1, button[1]]));
        assert!(!io_button_at(button, [button[0], button[1] + 16.0]));
        assert!(
            overlay[1] + overlay[3] <= inventory_y,
            "the strip ends above the player inventory"
        );
        for (face, cell) in cells.iter().enumerate() {
            let [x, y, w, h] = *cell;
            assert!(
                x >= overlay[0] && x + w <= overlay[0] + overlay[2],
                "cell {face} is inside the strip"
            );
            assert!(y >= overlay[1] && y + h <= overlay[1] + overlay[3]);
            assert_eq!(io_cell_at(cells, [x, y]), Some(face));
            assert_eq!(io_cell_at(cells, [x + w - 0.1, y + h - 0.1]), Some(face));
            // The cell ends at its right edge: the next pixel is another
            // face's cell (the Stirling's cells are contiguous) or nothing.
            assert_ne!(io_cell_at(cells, [x + w, y]), Some(face));
            for &[sx, sy] in slots {
                assert!(
                    sx + 16.0 <= x || sx >= x + w || sy + 16.0 <= y || sy >= y + h,
                    "cell {face} covers the slot at {sx},{sy}"
                );
            }
        }
    }

    #[test]
    fn the_io_widgets_are_upstreams_on_every_machine_screen() {
        // Upstream's IO button sits one widget row above each screen's last
        // widget: the SAG mill at (154, 43), the smelter at (154, 25), the
        // Stirling generator at (154, 24). The strips are the recorded
        // position deviation (the pin cannot click over a menu slot).
        assert_eq!(SAG_IO_BUTTON, [154.0, 43.0, 16.0, 16.0]);
        assert_eq!(ALLOY_IO_BUTTON, [154.0, 25.0, 16.0, 16.0]);
        assert_eq!(STIRLING_IO_BUTTON, [154.0, 24.0, 16.0, 16.0]);
        check_io_screen(
            SAG_IO_BUTTON,
            SAG_IO_OVERLAY,
            &SAG_IO_CELLS,
            &SAG_SCREEN_SLOTS,
            SAG_SCREEN_INVENTORY_Y,
        );
        check_io_screen(
            ALLOY_IO_BUTTON,
            ALLOY_IO_OVERLAY,
            &ALLOY_IO_CELLS,
            &ALLOY_SCREEN_SLOTS,
            ALLOY_SCREEN_INVENTORY_Y,
        );
        check_io_screen(
            STIRLING_IO_BUTTON,
            STIRLING_IO_OVERLAY,
            &STIRLING_IO_CELLS,
            &STIRLING_SCREEN_SLOTS,
            STIRLING_SCREEN_INVENTORY_Y,
        );
        assert_eq!(io_cell_at(&SAG_IO_CELLS, [0.0, 0.0]), None);
    }

    #[test]
    fn the_alloy_menu_data_carries_the_io_config_and_the_overlay_flag() {
        let io = MachineIOConfig::new()
            .with_mode(NORTH, MachineIOMode::Pull)
            .with_mode(EAST, MachineIOMode::Disabled);
        let menu = AlloyMenuData {
            progress: 800,
            total: 1_600,
            energy: 32_000,
            mode: AlloySmelterMode::All,
            control: RedstoneControl::NeverActive,
            io,
            io_open: true,
            states: 0,
        };
        let mut data = Vec::new();
        assert!(alloy_write_data(&mut data, &menu));
        assert_eq!(data.len(), ALLOY_DATA_SLOTS);
        assert_eq!(ALLOY_DATA_SLOTS, 9);
        assert_eq!(data[ALLOY_DATA_IO_A], io.saved_a());
        assert_eq!(data[ALLOY_DATA_IO_B], io.saved_b());
        assert_eq!(data[ALLOY_DATA_IO_OPEN], 1);
        assert_eq!(alloy_io_config(&data), io);
        assert!(alloy_io_open(&data));
        // A second write of the same values changes nothing.
        assert!(!alloy_write_data(&mut data, &menu));
        // The flag is off by default and a short snapshot reads defaults.
        let closed = AlloyMenuData {
            io_open: false,
            ..menu
        };
        assert!(alloy_write_data(&mut data, &closed));
        assert!(!alloy_io_open(&data));
        assert!(!alloy_io_open(&[]));
        assert_eq!(alloy_io_config(&[]), MachineIOConfig::new());
    }

    #[test]
    fn the_stirling_menu_data_carries_the_io_config_and_the_overlay_flag() {
        let io = MachineIOConfig::new()
            .with_mode(SOUTH, MachineIOMode::Push)
            .with_mode(UP, MachineIOMode::Both);
        let menu = StirlingMenuData {
            burn_time: 480,
            burn_duration: 480,
            energy: 32_000,
            capacity: STIRLING_GENERATOR_CAPACITY,
            control: RedstoneControl::AlwaysActive,
            io,
            io_open: true,
            states: machine_state_mask(&[MachineState::Active]),
        };
        let mut data = Vec::new();
        assert!(stirling_write_data(&mut data, &menu));
        assert_eq!(data.len(), STIRLING_DATA_SLOTS);
        assert_eq!(STIRLING_DATA_SLOTS, 8);
        assert_eq!(data[STIRLING_DATA_IO_A], io.saved_a());
        assert_eq!(data[STIRLING_DATA_IO_B], io.saved_b());
        assert_eq!(data[STIRLING_DATA_IO_OPEN], 1);
        assert_eq!(stirling_io_config(&data), io);
        assert!(stirling_io_open(&data));
        // A second write of the same values changes nothing.
        assert!(!stirling_write_data(&mut data, &menu));
        // The flag is off by default and a short snapshot reads defaults.
        let closed = StirlingMenuData {
            io_open: false,
            ..menu
        };
        assert!(stirling_write_data(&mut data, &closed));
        assert!(!stirling_io_open(&data));
        assert!(!stirling_io_open(&[]));
        assert_eq!(stirling_io_config(&[]), MachineIOConfig::new());
    }

    #[test]
    fn the_machine_slot_policy_is_each_machines_upstream_layout() {
        let inserts = |kind: MachineKind| -> Vec<usize> {
            (0..kind.slots())
                .filter(|&slot| kind.slot_inserts(slot))
                .collect()
        };
        let extracts = |kind: MachineKind| -> Vec<usize> {
            (0..kind.slots())
                .filter(|&slot| kind.slot_extracts(slot))
                .collect()
        };
        // The smelter: three inputs insert, the output extracts, the
        // capacitor neither.
        assert_eq!(inserts(MachineKind::AlloySmelter), [0, 1, 2]);
        assert_eq!(extracts(MachineKind::AlloySmelter), [3]);
        // The mill: input and ball insert, the four outputs extract.
        assert_eq!(
            inserts(MachineKind::SagMill),
            [SAG_INPUT_SLOT, SAG_GRINDING_BALL_SLOT]
        );
        assert_eq!(extracts(MachineKind::SagMill), [1, 2, 3, 4]);
        // The generator: the fuel inserts, nothing extracts (the capacitor
        // is the player's).
        assert_eq!(
            inserts(MachineKind::StirlingGenerator),
            [STIRLING_FUEL_SLOT]
        );
        assert!(extracts(MachineKind::StirlingGenerator).is_empty());
        // The binder: the soul storage and the ingredient insert, the two
        // outputs extract, the capacitor neither.
        assert_eq!(
            inserts(MachineKind::SoulBinder),
            [BINDER_SOUL_SLOT, BINDER_INPUT_SLOT]
        );
        assert_eq!(
            extracts(MachineKind::SoulBinder),
            [BINDER_OUTPUT_FIRST, BINDER_OUTPUT_FIRST + 1]
        );
        for kind in MachineKind::ALL {
            assert!(
                !kind.slot_inserts(kind.slots()),
                "no slot past the container"
            );
            assert!(!kind.slot_extracts(kind.slots()));
        }
    }

    /// One soul-binding recipe literal, in the carried infested_cobblestone
    /// shape: a silverfish soul and cobblestone make infested cobblestone.
    fn infested_cobblestone() -> SoulBindingRecipe {
        SoulBindingRecipe {
            id: "enderio:soulbinding/infested_cobblestone".into(),
            energy: 10_000,
            experience: 0,
            entity_type: Some("minecraft:silverfish".into()),
            mob_category: None,
            soul_data: None,
            input: vec!["minecraft:cobblestone".into()],
            output: "minecraft:infested_cobblestone".into(),
            output_count: 1,
            copy_input_components: false,
        }
    }

    #[test]
    fn the_soul_binding_recipe_matches_its_entity_type_and_input() {
        let recipe = infested_cobblestone();
        let silverfish = StoredSoul::of("minecraft:silverfish");
        let zombie = StoredSoul::of("minecraft:zombie");
        assert!(soul_binding_matches(
            &recipe,
            Some(&silverfish),
            "minecraft:cobblestone"
        ));
        // The wrong stored entity: upstream's entity_type check.
        assert!(!soul_binding_matches(
            &recipe,
            Some(&zombie),
            "minecraft:cobblestone"
        ));
        // The wrong ingredient.
        assert!(!soul_binding_matches(
            &recipe,
            Some(&silverfish),
            "minecraft:stone"
        ));
        // No soul at all: an empty vial never binds.
        assert!(!soul_binding_matches(
            &recipe,
            None,
            "minecraft:cobblestone"
        ));
        // An entity-type-less soul is empty, not a wildcard.
        let empty = StoredSoul::of("");
        assert!(!soul_binding_matches(
            &recipe,
            Some(&empty),
            "minecraft:cobblestone"
        ));
    }

    #[test]
    fn a_soul_recipe_without_a_selector_takes_any_soul() {
        // The carried broken_spawner recipe names no entity_type, mob_category
        // or soul_data: upstream binds any soul.
        let recipe = SoulBindingRecipe {
            id: "enderio:soulbinding/broken_spawner".into(),
            energy: 288_000,
            experience: 8,
            entity_type: None,
            mob_category: None,
            soul_data: None,
            input: vec!["enderio:broken_spawner".into()],
            output: "enderio:broken_spawner".into(),
            output_count: 1,
            copy_input_components: false,
        };
        assert!(soul_binding_matches(
            &recipe,
            Some(&StoredSoul::of("minecraft:cow")),
            "enderio:broken_spawner"
        ));
        assert!(soul_binding_matches(
            &recipe,
            Some(&StoredSoul::of("minecraft:zombie")),
            "enderio:broken_spawner"
        ));
        assert!(!soul_binding_matches(
            &recipe,
            None,
            "enderio:broken_spawner"
        ));
    }

    #[test]
    fn the_mob_category_and_soul_data_forms_are_not_guessed() {
        // animal_token names mob_category=creature, farming_station
        // soul_data=farm. Without the category table and the soul data
        // reload listener the port cannot judge them, so they never match
        // rather than binding the wrong soul.
        let mut recipe = infested_cobblestone();
        recipe.entity_type = None;
        recipe.mob_category = Some("creature".into());
        assert!(!soul_binding_matches(
            &recipe,
            Some(&StoredSoul::of("minecraft:cow")),
            "minecraft:cobblestone"
        ));
        recipe.mob_category = None;
        recipe.soul_data = Some("farm".into());
        assert!(!soul_binding_matches(
            &recipe,
            Some(&StoredSoul::of("minecraft:villager")),
            "minecraft:cobblestone"
        ));
    }

    #[test]
    fn the_binder_spends_exactly_the_recipes_energy() {
        // 64,000 FE in the buffer, the infested_cobblestone recipe's 10,000 FE
        // at 60 FE/t: the craft takes 167 ticks and spends exactly 10,000,
        // never a tick past the recipe's total.
        let mut progress = 0;
        let mut energy = 64_000;
        let mut ticks = 0;
        loop {
            let step = machine_tick(progress, energy, 10_000, 60);
            progress = step.progress;
            energy = step.energy;
            ticks += 1;
            if step.made {
                break;
            }
            assert!(ticks < 1_000, "the craft must finish");
        }
        assert_eq!(ticks, 167);
        assert_eq!(energy, 54_000);
        // No FE, no progress (the no-energy control).
        let idle = machine_tick(0, 0, 10_000, 60);
        assert_eq!(
            idle,
            MachineTick {
                progress: 0,
                energy: 0,
                made: false
            }
        );
    }

    #[test]
    fn the_binder_output_needs_room_for_the_bound_item_and_the_empty_vial() {
        let craft = SoulBindingCraft {
            output: "minecraft:infested_cobblestone".into(),
            output_count: 1,
        };
        let slot = |item: &str, count: u32| MachineSlot {
            item: item.into(),
            count,
        };
        // Both empty.
        assert!(binder_output_fits(None, None, &craft));
        // The same bound item with room, the vial slot empty.
        assert!(binder_output_fits(
            Some(&slot("minecraft:infested_cobblestone", 63)),
            None,
            &craft
        ));
        // A full bound stack, an occupied vial slot (its limit is one) and
        // another item in each.
        assert!(!binder_output_fits(
            Some(&slot("minecraft:infested_cobblestone", 64)),
            None,
            &craft
        ));
        assert!(!binder_output_fits(None, Some(&slot(SOUL_VIAL, 1)), &craft));
        assert!(!binder_output_fits(
            Some(&slot("minecraft:dirt", 1)),
            None,
            &craft
        ));
        assert!(!binder_output_fits(
            None,
            Some(&slot("enderio:dark_steel_ingot", 1)),
            &craft
        ));
    }

    #[test]
    fn the_binder_menu_data_is_upstreams_four_values() {
        let mut data = Vec::new();
        let menu = BinderMenuData {
            progress: 500,
            total: 10_000,
            energy: 64_000,
            states: 0,
        };
        assert!(binder_write_data(&mut data, &menu));
        assert_eq!(data, [500, 10_000, 500, 0]);
        // A second identical write changes nothing.
        assert!(!binder_write_data(&mut data, &menu));
        // The arrow's fraction reads the first two.
        assert_eq!(binder_progress_fraction(500, 10_000), 0.05);
        assert_eq!(binder_progress_fraction(0, 0), 0.0);
    }

    /// The carried `enderio:shaped_entity_storage` recipe's pattern and key
    /// (`data/enderio/recipe/powered_spawner.json`, upstream's only one).
    fn powered_spawner_recipe() -> ShapedEntityStorageRecipe {
        ShapedEntityStorageRecipe::new(
            vec!["IBI".into(), "ICI".into(), "VZV".into()],
            vec![
                ('I', ShapedIngredient::Tag("c:ingots/soularium".into())),
                ('B', ShapedIngredient::Item("enderio:broken_spawner".into())),
                ('C', ShapedIngredient::Item("enderio:ensouled_chassis".into())),
                ('V', ShapedIngredient::Tag("c:gems/vibrant_crystal".into())),
                ('Z', ShapedIngredient::Item("enderio:z_logic_controller".into())),
            ],
            "enderio:powered_spawner",
            1,
        )
        .expect("the jar pattern is valid")
    }

    fn the_powered_spawner_grid() -> Vec<Option<String>> {
        let cell = |id: &str| Some(id.to_owned());
        vec![
            cell("enderio:soularium_ingot"),
            cell("enderio:broken_spawner"),
            cell("enderio:soularium_ingot"),
            cell("enderio:soularium_ingot"),
            cell("enderio:ensouled_chassis"),
            cell("enderio:soularium_ingot"),
            cell("enderio:vibrant_crystal"),
            cell("enderio:z_logic_controller"),
            cell("enderio:vibrant_crystal"),
        ]
    }

    fn carried_tags(item: &str, tag: &str) -> bool {
        (item == "enderio:soularium_ingot" && tag == "c:ingots/soularium")
            || (item == "enderio:vibrant_crystal" && tag == "c:gems/vibrant_crystal")
    }

    #[test]
    fn the_shaped_entity_storage_recipe_matches_the_jars_powered_spawner_shape() {
        let recipe = powered_spawner_recipe();
        assert_eq!(recipe.width(), 3);
        assert_eq!(recipe.height(), 3);
        let cells = the_powered_spawner_grid();
        assert!(shaped_pattern_matches(&recipe, 3, 3, &cells, &carried_tags));
        // The wrong item at B (the broken spawner slot).
        let mut wrong = cells.clone();
        wrong[1] = Some("enderio:ensouled_chassis".into());
        assert!(!shaped_pattern_matches(&recipe, 3, 3, &wrong, &carried_tags));
        // A missing ingredient.
        let mut missing = cells.clone();
        missing[4] = None;
        assert!(!shaped_pattern_matches(&recipe, 3, 3, &missing, &carried_tags));
        // An item that is not in its tag.
        let mut off_tag = cells.clone();
        off_tag[0] = Some("enderio:dark_steel_ingot".into());
        assert!(!shaped_pattern_matches(&recipe, 3, 3, &off_tag, &carried_tags));
        // A different grid shape cannot carry a 3x3 pattern.
        assert!(!shaped_pattern_matches(&recipe, 2, 2, &cells[..4], &carried_tags));
    }

    #[test]
    fn the_shaped_entity_storage_recipe_requires_a_soul_storage_with_a_soul() {
        // Upstream's own test recipe: soul vial + sand -> broken spawner.
        let recipe = ShapedEntityStorageRecipe::new(
            vec!["AP".into()],
            vec![
                ('A', ShapedIngredient::Item("enderio:soul_vial".into())),
                ('P', ShapedIngredient::Item("minecraft:sand".into())),
            ],
            "enderio:broken_spawner",
            1,
        )
        .expect("the unit-test shape");
        let mut cells: Vec<Option<String>> = vec![None; 9];
        cells[0] = Some("enderio:soul_vial".into());
        cells[1] = Some("minecraft:sand".into());
        // A filled soul vial in the grid: the source cell is the vial's.
        let filled = |index: usize| index == 0;
        assert_eq!(
            shaped_entity_storage_matches(&recipe, 3, 3, &cells, &|_, _| false, &filled),
            Some(0)
        );
        // The same grid with an empty vial: no soul storage with a soul, so
        // the recipe matches nothing (the counterfactual).
        assert_eq!(
            shaped_entity_storage_matches(&recipe, 3, 3, &cells, &|_, _| false, &|_| false),
            None
        );
        // A soul-bearing item that is not a soul storage does not count.
        let mut button = cells.clone();
        button[0] = Some("minecraft:oak_button".into());
        assert_eq!(
            shaped_entity_storage_matches(&recipe, 3, 3, &button, &|_, _| false, &|_| true),
            None
        );
        // A wrong ingredient fails even with a filled vial.
        let mut wrong = cells.clone();
        wrong[1] = Some("minecraft:dirt".into());
        assert_eq!(
            shaped_entity_storage_matches(&recipe, 3, 3, &wrong, &|_, _| false, &filled),
            None
        );
    }

    #[test]
    fn the_shaped_entity_storage_binds_only_writable_soul_targets() {
        assert!(soul_storage_item("enderio:soul_vial"));
        assert!(soul_storage_item("enderio:broken_spawner"));
        assert!(soul_storage_item("enderio:powered_spawner"));
        assert!(!soul_storage_item("minecraft:oak_button"));
        // Upstream's read-only vial never receives the soul; the writable
        // bindable items do; anything else cannot bind at all.
        assert!(!soul_bindable_target("enderio:soul_vial"));
        assert!(soul_bindable_target("enderio:broken_spawner"));
        assert!(soul_bindable_target("enderio:powered_spawner"));
        assert!(!soul_bindable_target("minecraft:oak_button"));
    }

    #[test]
    fn the_shaped_pattern_shrinks_vanillas_border_rows_and_columns() {
        let rows = |list: &[&str]| list.iter().map(|r| r.to_string()).collect::<Vec<_>>();
        assert_eq!(
            shrink_shaped_pattern(&rows(&[" A ", " B "])).unwrap(),
            ["A", "B"]
        );
        assert_eq!(
            shrink_shaped_pattern(&rows(&["  ", " A ", "  "])).unwrap(),
            ["A"]
        );
        assert_eq!(
            shrink_shaped_pattern(&rows(&["AB ", "CD "])).unwrap(),
            ["AB", "CD"]
        );
        // An all-space pattern shrinks to no rows and matches nothing.
        assert_eq!(
            shrink_shaped_pattern(&rows(&["   "])).unwrap(),
            Vec::<String>::new()
        );
        // Vanilla's refusals.
        assert!(shrink_shaped_pattern(&rows(&["A", "A", "A", "A"])).is_err());
        assert!(shrink_shaped_pattern(&rows(&["ABCD"])).is_err());
        assert!(shrink_shaped_pattern(&rows(&["AB", "A"])).is_err());
    }

    #[test]
    fn the_shaped_entity_storage_recipe_refuses_a_bad_shape_or_count() {
        let key = vec![('A', ShapedIngredient::Item("minecraft:sand".into()))];
        assert!(
            ShapedEntityStorageRecipe::new(vec!["A".into()], key.clone(), "x:y", 1).is_ok()
        );
        // A symbol no key names.
        assert!(
            ShapedEntityStorageRecipe::new(vec!["B".into()], key.clone(), "x:y", 1).is_err()
        );
        // An empty pattern.
        assert!(ShapedEntityStorageRecipe::new(Vec::new(), key.clone(), "x:y", 1).is_err());
        // A count outside 1..=99.
        assert!(
            ShapedEntityStorageRecipe::new(vec!["A".into()], key.clone(), "x:y", 0).is_err()
        );
        assert!(
            ShapedEntityStorageRecipe::new(vec!["A".into()], key.clone(), "x:y", 100).is_err()
        );
        // A ragged pattern.
        assert!(
            ShapedEntityStorageRecipe::new(vec!["A".into(), "AA".into()], key, "x:y", 1).is_err()
        );
    }
}
