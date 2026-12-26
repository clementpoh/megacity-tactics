//! What an agent carries into a mission (ADR 0024): one main weapon, one secondary, one suit
//! of armour, two belt items, one backpack and one helmet.
use crate::fog::{Arc, SIGHT_RADIUS};
use crate::ranged::{
    CARBINE, CELL_CARBINE, GARRISON_RIFLE, HEAVY_GUN, MARKSMAN_RIFLE, PISTOL, SEDATIVE_PISTOL,
    SHOTGUN, SUPPRESSED_PISTOL, Weapon,
};

/// Melee damage without a knife. Non-lethal (ADR 0027).
pub const UNARMED_DAMAGE: u16 = 2;
/// What one blow of a breaching hammer does to a wall, door or prop.
pub const HAMMER_DAMAGE: u16 = 10;
pub const VEST_POINTS: u16 = 3;
pub const PLATE_POINTS: u16 = 6;
/// The Bureau's own weave (research S3), and the sealed suit made from it (H9).
pub const COMPOSITE_POINTS: u16 = 4;
/// As strong as plate, without its bulk (H11).
pub const BULWARK_POINTS: u16 = 6;
pub const COAT_POINTS: u16 = 2;
/// How much closer a horror has to be before it notices a Watcher's coat, in tiles.
pub const COAT_HIDES: u16 = 2;
/// Extra quarter-points per step in plate or with a heavy gun, before rubble doubles them.
/// Two bulky items add up.
pub const BULK_STEP: u16 = 1;
/// Treatments in a field medical pack, for each mission.
pub const PACK_USES: u8 = 2;
/// Leaps in a flight harness, for each mission.
pub const HARNESS_USES: u8 = 3;
/// Points of aim that shooting round a riot shield costs.
pub const SHIELD_AIM: u8 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum MainWeapon {
    #[default]
    Carbine,
    MarksmanRifle,
    CellCarbine,
    Shotgun,
    HeavyGun,
    GarrisonRifle,
}

/// A sidearm or a melee weapon, never both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Secondary {
    #[default]
    Knife,
    Baton,
    Pistol,
    SuppressedPistol,
    /// Breaks walls, and kills like a knife.
    Hammer,
    /// Sends everyone in earshot to an exit (`battle/gadgets.rs`).
    Loudhailer,
    /// Full cover from the front that moves with its bearer (`Unit::shielded_from`).
    RiotShield,
    SedativePistol,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Armour {
    None,
    #[default]
    Vest,
    Plate,
    Composite,
    SealedSuit,
    BulwarkPlate,
    WatchersCoat,
}

impl MainWeapon {
    pub const ALL: [Self; 6] = [
        Self::Carbine,
        Self::MarksmanRifle,
        Self::CellCarbine,
        Self::Shotgun,
        Self::HeavyGun,
        Self::GarrisonRifle,
    ];

    pub fn weapon(self) -> Weapon {
        match self {
            Self::Carbine => CARBINE,
            Self::MarksmanRifle => MARKSMAN_RIFLE,
            Self::CellCarbine => CELL_CARBINE,
            Self::Shotgun => SHOTGUN,
            Self::HeavyGun => HEAVY_GUN,
            Self::GarrisonRifle => GARRISON_RIFLE,
        }
    }

    /// Too big to leave room in the second belt slot.
    pub fn fills_belt(self) -> bool {
        self.weapon().heavy
    }

    /// Extra quarter-points for each step.
    pub fn bulk(self) -> u16 {
        if self.weapon().heavy { BULK_STEP } else { 0 }
    }
}

impl Secondary {
    pub const ALL: [Self; 8] = [
        Self::Knife,
        Self::Baton,
        Self::Pistol,
        Self::SuppressedPistol,
        Self::Hammer,
        Self::Loudhailer,
        Self::RiotShield,
        Self::SedativePistol,
    ];

    pub fn sidearm(self) -> Option<Weapon> {
        match self {
            Self::Knife | Self::Baton | Self::Hammer | Self::Loudhailer | Self::RiotShield => None,
            Self::Pistol => Some(PISTOL),
            Self::SuppressedPistol => Some(SUPPRESSED_PISTOL),
            Self::SedativePistol => Some(SEDATIVE_PISTOL),
        }
    }
}

impl Armour {
    pub const ALL: [Self; 7] = [
        Self::None,
        Self::Vest,
        Self::Plate,
        Self::Composite,
        Self::SealedSuit,
        Self::BulwarkPlate,
        Self::WatchersCoat,
    ];

    pub fn points(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Vest => VEST_POINTS,
            Self::Plate => PLATE_POINTS,
            Self::Composite | Self::SealedSuit => COMPOSITE_POINTS,
            Self::BulwarkPlate => BULWARK_POINTS,
            Self::WatchersCoat => COAT_POINTS,
        }
    }

    /// Extra quarter-points for each step.
    pub fn bulk(self) -> u16 {
        if self == Self::Plate { BULK_STEP } else { 0 }
    }

    /// Too heavy to shove or throw as far.
    pub fn is_heavy(self) -> bool {
        matches!(self, Self::Plate | Self::BulwarkPlate)
    }

    /// Live water does not knock the wearer down.
    pub fn is_sealed(self) -> bool {
        self == Self::SealedSuit
    }
}

/// A single-use item on the belt. `battle/belt.rs` and `battle/gadgets.rs` hold what each
/// one does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Belt {
    #[default]
    None,
    SteamCanister,
    BreachingCharge,
    FieldStim,
    FoamCanister,
    FlashCanister,
    DecoySpeaker,
    SpareCell,
    Tonic,
    GagOrder,
    GasCanister,
    WaterCanister,
    ShapedCharge,
    WardingChalk,
    CrowdStunner,
    MainsKey,
    KeystoneCharge,
    MasterSeal,
    DaylightLamp,
    StandInProjector,
    Litany,
    HomeCharge,
    LastStand,
}

impl Belt {
    pub const ALL: [Self; 23] = [
        Self::None,
        Self::SteamCanister,
        Self::BreachingCharge,
        Self::FieldStim,
        Self::FoamCanister,
        Self::FlashCanister,
        Self::DecoySpeaker,
        Self::SpareCell,
        Self::Tonic,
        Self::GagOrder,
        Self::GasCanister,
        Self::WaterCanister,
        Self::ShapedCharge,
        Self::WardingChalk,
        Self::CrowdStunner,
        Self::MainsKey,
        Self::KeystoneCharge,
        Self::MasterSeal,
        Self::DaylightLamp,
        Self::StandInProjector,
        Self::Litany,
        Self::HomeCharge,
        Self::LastStand,
    ];

    /// Gone once it is used. The rest come back filled between missions.
    pub fn is_spent(self) -> bool {
        self == Self::GagOrder
    }
}

/// One piece of equipment worn on the back. `battle/pack.rs` holds what each one does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Backpack {
    #[default]
    None,
    MedicalPack,
    Jammer,
    SpotterDrone,
    CuttingRig,
    FlightHarness,
}

impl Backpack {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::MedicalPack,
        Self::Jammer,
        Self::SpotterDrone,
        Self::CuttingRig,
        Self::FlightHarness,
    ];

    /// Times it can be used in one mission. A drone flies as often as its owner likes, and has
    /// one until it is shot down. Zero for a pack that never runs out.
    pub fn uses(self) -> u8 {
        match self {
            Self::MedicalPack => PACK_USES,
            Self::SpotterDrone => 1,
            Self::FlightHarness => HARNESS_USES,
            Self::None | Self::Jammer | Self::CuttingRig => 0,
        }
    }
}

/// Changes what its wearer senses, and never stops damage. `battle/helmet.rs` holds what each
/// one does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Helmet {
    #[default]
    Standard,
    RangeVisor,
    TunnelHelmet,
    FlashVisor,
    ListeningHeadset,
    ThermalVisor,
}

impl Helmet {
    pub const ALL: [Self; 6] = [
        Self::Standard,
        Self::RangeVisor,
        Self::TunnelHelmet,
        Self::FlashVisor,
        Self::ListeningHeadset,
        Self::ThermalVisor,
    ];

    /// How far the wearer sees, in tiles.
    pub fn sight(self) -> u16 {
        match self {
            Self::Standard | Self::ListeningHeadset => SIGHT_RADIUS,
            Self::RangeVisor => 10,
            Self::TunnelHelmet => 5,
            Self::FlashVisor | Self::ThermalVisor => 6,
        }
    }

    pub fn arc(self) -> Arc {
        match self {
            Self::RangeVisor => Arc::Ahead,
            Self::TunnelHelmet => Arc::All,
            Self::Standard | Self::FlashVisor | Self::ListeningHeadset | Self::ThermalVisor => {
                Arc::Front
            }
        }
    }
}

/// The two belt slots work the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pouch {
    First,
    Second,
}

impl Pouch {
    pub const ALL: [Self; 2] = [Self::First, Self::Second];
}

/// Where an item goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slot {
    #[default]
    Main,
    Secondary,
    Armour,
    Belt(Pouch),
    Backpack,
    Helmet,
}

impl Slot {
    /// In the order that recordings name them.
    pub const ALL: [Self; 7] = [
        Self::Main,
        Self::Secondary,
        Self::Armour,
        Self::Belt(Pouch::First),
        Self::Belt(Pouch::Second),
        Self::Backpack,
        Self::Helmet,
    ];
}

/// One item in the Bureau's stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Item {
    Main(MainWeapon),
    Secondary(Secondary),
    Armour(Armour),
    /// A belt item names its slot, so an order says which one it fills.
    Belt(Pouch, Belt),
    Backpack(Backpack),
    Helmet(Helmet),
}

impl Item {
    pub fn all() -> impl Iterator<Item = Self> {
        let main = MainWeapon::ALL.into_iter().map(Self::Main);
        let secondary = Secondary::ALL.into_iter().map(Self::Secondary);
        let armour = Armour::ALL.into_iter().map(Self::Armour);
        let belt = Pouch::ALL
            .into_iter()
            .flat_map(|pouch| Belt::ALL.map(|item| Self::Belt(pouch, item)));
        let backpack = Backpack::ALL.into_iter().map(Self::Backpack);
        main.chain(secondary)
            .chain(armour)
            .chain(belt)
            .chain(backpack)
            .chain(Helmet::ALL.into_iter().map(Self::Helmet))
    }

    pub fn slot(self) -> Slot {
        match self {
            Self::Main(_) => Slot::Main,
            Self::Secondary(_) => Slot::Secondary,
            Self::Armour(_) => Slot::Armour,
            Self::Belt(pouch, _) => Slot::Belt(pouch),
            Self::Backpack(_) => Slot::Backpack,
            Self::Helmet(_) => Slot::Helmet,
        }
    }

    /// An empty slot, not a thing.
    pub fn is_empty(self) -> bool {
        matches!(
            self,
            Self::Armour(Armour::None) | Self::Belt(_, Belt::None) | Self::Backpack(Backpack::None)
        )
    }

    /// Whether it can lie on the floor or be missed at headquarters. Nobody bends down for a
    /// standard helmet.
    pub fn is_dropped(self) -> bool {
        !self.is_empty() && self != Self::Helmet(Helmet::Standard)
    }

    /// The same item as the stores count it: either belt slot draws on one shelf.
    pub fn stored(self) -> Self {
        match self {
            Self::Belt(_, kind) => Self::Belt(Pouch::First, kind),
            _ => self,
        }
    }

    pub fn weapon(self) -> Option<Weapon> {
        match self {
            Self::Main(main) => Some(main.weapon()),
            Self::Secondary(secondary) => secondary.sidearm(),
            Self::Armour(_) | Self::Belt(..) | Self::Backpack(_) | Self::Helmet(_) => None,
        }
    }

    /// The item an enemy with this gun drops.
    pub fn of_weapon(weapon: Weapon) -> Option<Self> {
        Self::all().find(|item| item.weapon() == Some(weapon))
    }

    /// What fills a slot when the stores run short: ordinary issue, or nothing on
    /// the belt or back.
    pub fn plain(slot: Slot) -> Self {
        Loadout::default().without_belt().item(slot)
    }

    /// Fixed for the replay hash, like `Loadout::code`.
    pub(crate) fn code(self) -> u64 {
        match self {
            Self::Main(i) => i as u64,
            Self::Secondary(i) => 1 << 8 | i as u64,
            Self::Armour(i) => 2 << 8 | i as u64,
            Self::Belt(pouch, i) => (3 + pouch as u64) << 8 | i as u64,
            Self::Backpack(i) => 5 << 8 | i as u64,
            Self::Helmet(i) => 6 << 8 | i as u64,
        }
    }

    /// The name used in campaign journals and recordings. Never change one.
    pub fn key(self) -> &'static str {
        match self {
            Self::Main(MainWeapon::Carbine) => "carbine",
            Self::Main(MainWeapon::MarksmanRifle) => "marksman-rifle",
            Self::Main(MainWeapon::CellCarbine) => "cell-carbine",
            Self::Main(MainWeapon::Shotgun) => "shotgun",
            Self::Main(MainWeapon::HeavyGun) => "heavy-gun",
            Self::Main(MainWeapon::GarrisonRifle) => "garrison-rifle",
            Self::Secondary(Secondary::Knife) => "knife",
            Self::Secondary(Secondary::Baton) => "baton",
            Self::Secondary(Secondary::Pistol) => "pistol",
            Self::Secondary(Secondary::SuppressedPistol) => "suppressed-pistol",
            Self::Secondary(Secondary::Hammer) => "hammer",
            Self::Secondary(Secondary::Loudhailer) => "loudhailer",
            Self::Secondary(Secondary::RiotShield) => "riot-shield",
            Self::Secondary(Secondary::SedativePistol) => "sedative-pistol",
            Self::Armour(Armour::None) => "no-armour",
            Self::Armour(Armour::Vest) => "vest",
            Self::Armour(Armour::Plate) => "plate",
            Self::Armour(Armour::Composite) => "composite",
            Self::Armour(Armour::SealedSuit) => "sealed-suit",
            Self::Armour(Armour::BulwarkPlate) => "bulwark-plate",
            Self::Armour(Armour::WatchersCoat) => "watchers-coat",
            Self::Belt(Pouch::First, Belt::None) => "belt-1-empty",
            Self::Belt(Pouch::First, Belt::SteamCanister) => "belt-1-steam-canister",
            Self::Belt(Pouch::First, Belt::BreachingCharge) => "belt-1-breaching-charge",
            Self::Belt(Pouch::First, Belt::FieldStim) => "belt-1-field-stim",
            Self::Belt(Pouch::First, Belt::FoamCanister) => "belt-1-foam-canister",
            Self::Belt(Pouch::First, Belt::FlashCanister) => "belt-1-flash-canister",
            Self::Belt(Pouch::First, Belt::DecoySpeaker) => "belt-1-decoy-speaker",
            Self::Belt(Pouch::First, Belt::SpareCell) => "belt-1-spare-cell",
            Self::Belt(Pouch::First, Belt::Tonic) => "belt-1-tonic",
            Self::Belt(Pouch::First, Belt::GagOrder) => "belt-1-gag-order",
            Self::Belt(Pouch::First, Belt::GasCanister) => "belt-1-gas-canister",
            Self::Belt(Pouch::First, Belt::WaterCanister) => "belt-1-water-canister",
            Self::Belt(Pouch::First, Belt::ShapedCharge) => "belt-1-shaped-charge",
            Self::Belt(Pouch::First, Belt::WardingChalk) => "belt-1-warding-chalk",
            Self::Belt(Pouch::First, Belt::CrowdStunner) => "belt-1-crowd-stunner",
            Self::Belt(Pouch::First, Belt::MainsKey) => "belt-1-mains-key",
            Self::Belt(Pouch::First, Belt::KeystoneCharge) => "belt-1-keystone-charge",
            Self::Belt(Pouch::First, Belt::MasterSeal) => "belt-1-master-seal",
            Self::Belt(Pouch::First, Belt::DaylightLamp) => "belt-1-daylight-lamp",
            Self::Belt(Pouch::First, Belt::StandInProjector) => "belt-1-stand-in-projector",
            Self::Belt(Pouch::First, Belt::Litany) => "belt-1-litany",
            Self::Belt(Pouch::First, Belt::HomeCharge) => "belt-1-home-charge",
            Self::Belt(Pouch::First, Belt::LastStand) => "belt-1-last-stand",
            Self::Belt(Pouch::Second, Belt::None) => "belt-2-empty",
            Self::Belt(Pouch::Second, Belt::SteamCanister) => "belt-2-steam-canister",
            Self::Belt(Pouch::Second, Belt::BreachingCharge) => "belt-2-breaching-charge",
            Self::Belt(Pouch::Second, Belt::FieldStim) => "belt-2-field-stim",
            Self::Belt(Pouch::Second, Belt::FoamCanister) => "belt-2-foam-canister",
            Self::Belt(Pouch::Second, Belt::FlashCanister) => "belt-2-flash-canister",
            Self::Belt(Pouch::Second, Belt::DecoySpeaker) => "belt-2-decoy-speaker",
            Self::Belt(Pouch::Second, Belt::SpareCell) => "belt-2-spare-cell",
            Self::Belt(Pouch::Second, Belt::Tonic) => "belt-2-tonic",
            Self::Belt(Pouch::Second, Belt::GagOrder) => "belt-2-gag-order",
            Self::Belt(Pouch::Second, Belt::GasCanister) => "belt-2-gas-canister",
            Self::Belt(Pouch::Second, Belt::WaterCanister) => "belt-2-water-canister",
            Self::Belt(Pouch::Second, Belt::ShapedCharge) => "belt-2-shaped-charge",
            Self::Belt(Pouch::Second, Belt::WardingChalk) => "belt-2-warding-chalk",
            Self::Belt(Pouch::Second, Belt::CrowdStunner) => "belt-2-crowd-stunner",
            Self::Belt(Pouch::Second, Belt::MainsKey) => "belt-2-mains-key",
            Self::Belt(Pouch::Second, Belt::KeystoneCharge) => "belt-2-keystone-charge",
            Self::Belt(Pouch::Second, Belt::MasterSeal) => "belt-2-master-seal",
            Self::Belt(Pouch::Second, Belt::DaylightLamp) => "belt-2-daylight-lamp",
            Self::Belt(Pouch::Second, Belt::StandInProjector) => "belt-2-stand-in-projector",
            Self::Belt(Pouch::Second, Belt::Litany) => "belt-2-litany",
            Self::Belt(Pouch::Second, Belt::HomeCharge) => "belt-2-home-charge",
            Self::Belt(Pouch::Second, Belt::LastStand) => "belt-2-last-stand",
            Self::Backpack(Backpack::None) => "no-backpack",
            Self::Backpack(Backpack::MedicalPack) => "medical-pack",
            Self::Backpack(Backpack::Jammer) => "jammer",
            Self::Backpack(Backpack::SpotterDrone) => "spotter-drone",
            Self::Backpack(Backpack::CuttingRig) => "cutting-rig",
            Self::Backpack(Backpack::FlightHarness) => "flight-harness",
            Self::Helmet(Helmet::Standard) => "standard-helmet",
            Self::Helmet(Helmet::RangeVisor) => "range-visor",
            Self::Helmet(Helmet::TunnelHelmet) => "tunnel-helmet",
            Self::Helmet(Helmet::FlashVisor) => "flash-visor",
            Self::Helmet(Helmet::ListeningHeadset) => "listening-headset",
            Self::Helmet(Helmet::ThermalVisor) => "thermal-visor",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::all().find(|item| item.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loadout {
    pub main: MainWeapon,
    pub secondary: Secondary,
    pub armour: Armour,
    pub belt: [Belt; 2],
    pub backpack: Backpack,
    pub helmet: Helmet,
}

/// What a new agent is issued.
impl Default for Loadout {
    fn default() -> Self {
        Self {
            main: MainWeapon::default(),
            secondary: Secondary::default(),
            armour: Armour::default(),
            belt: [Belt::SteamCanister, Belt::None],
            backpack: Backpack::None,
            helmet: Helmet::Standard,
        }
    }
}

impl Loadout {
    /// The same loadout with nothing on the belt, as every agent had before belts.
    pub fn without_belt(self) -> Self {
        Self {
            belt: [Belt::None; 2],
            ..self
        }
    }

    pub fn items(self) -> [Item; 7] {
        Slot::ALL.map(|slot| self.item(slot))
    }

    pub fn item(self, slot: Slot) -> Item {
        match slot {
            Slot::Main => Item::Main(self.main),
            Slot::Secondary => Item::Secondary(self.secondary),
            Slot::Armour => Item::Armour(self.armour),
            Slot::Belt(pouch) => Item::Belt(pouch, self.belt[pouch as usize]),
            Slot::Backpack => Item::Backpack(self.backpack),
            Slot::Helmet => Item::Helmet(self.helmet),
        }
    }

    /// `None` unless `items` fill the slots in order. A recording from before belts names
    /// only the first three, one from before backpacks the first five and one from before helmets
    /// the first six. The rest are empty, and the helmet is the standard one.
    pub fn from_items(items: &[Item]) -> Option<Self> {
        let empty = Self::default().without_belt();
        let loadout = items.iter().copied().fold(empty, Self::with);
        let all = loadout.items();
        let named = [3, 5, 6, all.len()].contains(&items.len());
        (named && all.starts_with(items)).then_some(loadout)
    }

    pub fn carries(self, item: Item) -> bool {
        match item {
            Item::Main(i) => self.main == i,
            Item::Secondary(i) => self.secondary == i,
            Item::Armour(i) => self.armour == i,
            Item::Belt(pouch, i) => self.belt[pouch as usize] == i,
            Item::Backpack(i) => self.backpack == i,
            Item::Helmet(i) => self.helmet == i,
        }
    }

    /// Whether `item` has a slot to go in. A heavy gun leaves no room in the second belt slot,
    /// and nobody carries two gag orders.
    pub fn has_room(self, item: Item) -> bool {
        let Item::Belt(pouch, kind) = item else {
            return true;
        };
        let other = self.belt[(pouch == Pouch::First) as usize];
        let filled = self.main.fills_belt() && pouch == Pouch::Second && kind != Belt::None;
        let second_order = kind == Belt::GagOrder && other == kind;
        !(filled || second_order)
    }

    /// The same loadout with `item` in its slot, if there is room for it. A heavy gun takes the
    /// place of the second belt item.
    pub fn with(mut self, item: Item) -> Self {
        if !self.has_room(item) {
            return self;
        }
        match item {
            Item::Main(i) => {
                self.main = i;
                if i.fills_belt() {
                    self.belt[Pouch::Second as usize] = Belt::None;
                }
            }
            Item::Secondary(i) => self.secondary = i,
            Item::Armour(i) => self.armour = i,
            Item::Belt(pouch, i) => self.belt[pouch as usize] = i,
            Item::Backpack(i) => self.backpack = i,
            Item::Helmet(i) => self.helmet = i,
        }
        self
    }

    /// Fixed for the replay hash. Append new items to keep existing codes stable. The belt is
    /// hashed as what is left of it, with the unit.
    pub(crate) fn code(self) -> u64 {
        self.main as u64
            | (self.secondary as u64) << 8
            | (self.armour as u64) << 16
            | (self.backpack as u64) << 24
            | (self.helmet as u64) << 32
    }
}
