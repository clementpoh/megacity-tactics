//! What an agent carries into a mission (ADR 0024): one main weapon, one secondary, one suit
//! of armour, two belt items and one backpack.
use crate::projects::Project;
use crate::ranged::{CARBINE, CELL_CARBINE, MARKSMAN_RIFLE, PISTOL, SUPPRESSED_PISTOL, Weapon};

/// Melee damage without a knife. Non-lethal (ADR 0027).
pub const UNARMED_DAMAGE: u16 = 2;
pub const VEST_POINTS: u16 = 3;
pub const PLATE_POINTS: u16 = 6;
/// The Bureau's own weave (research S3), and the sealed suit made from it (H9).
pub const COMPOSITE_POINTS: u16 = 4;
/// As strong as plate, without its bulk (H11).
pub const BULWARK_POINTS: u16 = 6;
/// Extra quarter-points per step in plate, before rubble doubles it.
pub const BULK_STEP: u16 = 1;
/// Treatments in a field medical pack, for each mission.
pub const PACK_USES: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum MainWeapon {
    #[default]
    Carbine,
    MarksmanRifle,
    CellCarbine,
}

/// A sidearm or a melee weapon, never both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Secondary {
    #[default]
    Knife,
    Baton,
    Pistol,
    SuppressedPistol,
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
}

impl MainWeapon {
    pub const ALL: [Self; 3] = [Self::Carbine, Self::MarksmanRifle, Self::CellCarbine];

    pub fn weapon(self) -> Weapon {
        match self {
            Self::Carbine => CARBINE,
            Self::MarksmanRifle => MARKSMAN_RIFLE,
            Self::CellCarbine => CELL_CARBINE,
        }
    }
}

impl Secondary {
    pub const ALL: [Self; 4] = [
        Self::Knife,
        Self::Baton,
        Self::Pistol,
        Self::SuppressedPistol,
    ];

    pub fn sidearm(self) -> Option<Weapon> {
        match self {
            Self::Knife | Self::Baton => None,
            Self::Pistol => Some(PISTOL),
            Self::SuppressedPistol => Some(SUPPRESSED_PISTOL),
        }
    }
}

impl Armour {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Vest,
        Self::Plate,
        Self::Composite,
        Self::SealedSuit,
        Self::BulwarkPlate,
    ];

    pub fn points(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Vest => VEST_POINTS,
            Self::Plate => PLATE_POINTS,
            Self::Composite | Self::SealedSuit => COMPOSITE_POINTS,
            Self::BulwarkPlate => BULWARK_POINTS,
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

/// A single-use item on the belt. `battle/belt.rs` holds what each one does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Belt {
    #[default]
    None,
    SteamCanister,
    BreachingCharge,
    FieldStim,
}

impl Belt {
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::SteamCanister,
        Self::BreachingCharge,
        Self::FieldStim,
    ];
}

/// One piece of equipment worn on the back. `battle/pack.rs` holds what each one does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Backpack {
    #[default]
    None,
    MedicalPack,
    Jammer,
}

impl Backpack {
    pub const ALL: [Self; 3] = [Self::None, Self::MedicalPack, Self::Jammer];

    /// Times it can be used in one mission. Zero for a pack that works by itself.
    pub fn uses(self) -> u8 {
        match self {
            Self::MedicalPack => PACK_USES,
            Self::None | Self::Jammer => 0,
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
}

impl Slot {
    pub const ALL: [Self; 6] = [
        Self::Main,
        Self::Secondary,
        Self::Armour,
        Self::Belt(Pouch::First),
        Self::Belt(Pouch::Second),
        Self::Backpack,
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
    }

    pub fn slot(self) -> Slot {
        match self {
            Self::Main(_) => Slot::Main,
            Self::Secondary(_) => Slot::Secondary,
            Self::Armour(_) => Slot::Armour,
            Self::Belt(pouch, _) => Slot::Belt(pouch),
            Self::Backpack(_) => Slot::Backpack,
        }
    }

    /// An empty slot, not a thing.
    pub fn is_empty(self) -> bool {
        matches!(
            self,
            Self::Armour(Armour::None) | Self::Belt(_, Belt::None) | Self::Backpack(Backpack::None)
        )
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
            Self::Armour(_) | Self::Belt(..) | Self::Backpack(_) => None,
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
        }
    }

    /// The name used in campaign journals and recordings. Never change one.
    pub fn key(self) -> &'static str {
        match self {
            Self::Main(MainWeapon::Carbine) => "carbine",
            Self::Main(MainWeapon::MarksmanRifle) => "marksman-rifle",
            Self::Main(MainWeapon::CellCarbine) => "cell-carbine",
            Self::Secondary(Secondary::Knife) => "knife",
            Self::Secondary(Secondary::Baton) => "baton",
            Self::Secondary(Secondary::Pistol) => "pistol",
            Self::Secondary(Secondary::SuppressedPistol) => "suppressed-pistol",
            Self::Armour(Armour::None) => "no-armour",
            Self::Armour(Armour::Vest) => "vest",
            Self::Armour(Armour::Plate) => "plate",
            Self::Armour(Armour::Composite) => "composite",
            Self::Armour(Armour::SealedSuit) => "sealed-suit",
            Self::Armour(Armour::BulwarkPlate) => "bulwark-plate",
            Self::Belt(Pouch::First, Belt::None) => "belt-1-empty",
            Self::Belt(Pouch::First, Belt::SteamCanister) => "belt-1-steam-canister",
            Self::Belt(Pouch::First, Belt::BreachingCharge) => "belt-1-breaching-charge",
            Self::Belt(Pouch::First, Belt::FieldStim) => "belt-1-field-stim",
            Self::Belt(Pouch::Second, Belt::None) => "belt-2-empty",
            Self::Belt(Pouch::Second, Belt::SteamCanister) => "belt-2-steam-canister",
            Self::Belt(Pouch::Second, Belt::BreachingCharge) => "belt-2-breaching-charge",
            Self::Belt(Pouch::Second, Belt::FieldStim) => "belt-2-field-stim",
            Self::Backpack(Backpack::None) => "no-backpack",
            Self::Backpack(Backpack::MedicalPack) => "medical-pack",
            Self::Backpack(Backpack::Jammer) => "jammer",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::all().find(|item| item.key() == key)
    }

    /// The project that has to be finished before the item exists.
    pub fn invention(self) -> Option<Project> {
        match self {
            Self::Armour(Armour::Composite) => Some(Project::Composites),
            Self::Armour(Armour::SealedSuit) => Some(Project::SealedSuit),
            Self::Armour(Armour::BulwarkPlate) => Some(Project::BulwarkPlate),
            _ => None,
        }
    }

    /// The project that lets the Bureau make as many as it needs.
    pub fn pattern(self) -> Option<Project> {
        match self {
            Self::Main(MainWeapon::MarksmanRifle) => Some(Project::GunPattern),
            Self::Secondary(Secondary::SuppressedPistol) => Some(Project::QuietRounds),
            Self::Armour(Armour::Plate) => Some(Project::PlatePattern),
            Self::Main(MainWeapon::CellCarbine) => Some(Project::CellCarbine),
            Self::Belt(_, Belt::FieldStim) => Some(Project::FieldStims),
            _ => None,
        }
    }

    /// How many the Bureau owns before research or buying adds more (`Campaign::supply`), or
    /// `None` for ordinary issue that never runs short. Steam canisters are also counted:
    /// the campaign keeps one for each agent.
    pub fn stock(self) -> Option<usize> {
        match self {
            // Sold to the Bureau, but it starts with none.
            Self::Main(MainWeapon::CellCarbine) | Self::Belt(_, Belt::FieldStim) => Some(0),
            Self::Main(MainWeapon::MarksmanRifle)
            | Self::Secondary(Secondary::SuppressedPistol) => Some(2),
            Self::Armour(Armour::Plate) => Some(1),
            Self::Armour(Armour::Composite) => Some(3),
            Self::Armour(Armour::SealedSuit | Armour::BulwarkPlate)
            | Self::Belt(_, Belt::BreachingCharge)
            | Self::Backpack(Backpack::MedicalPack | Backpack::Jammer) => Some(2),
            Self::Main(MainWeapon::Carbine)
            | Self::Secondary(Secondary::Knife | Secondary::Baton | Secondary::Pistol)
            | Self::Armour(Armour::None | Armour::Vest)
            | Self::Belt(_, Belt::None | Belt::SteamCanister)
            | Self::Backpack(Backpack::None) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loadout {
    pub main: MainWeapon,
    pub secondary: Secondary,
    pub armour: Armour,
    pub belt: [Belt; 2],
    pub backpack: Backpack,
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

    pub fn items(self) -> [Item; 6] {
        Slot::ALL.map(|slot| self.item(slot))
    }

    pub fn item(self, slot: Slot) -> Item {
        match slot {
            Slot::Main => Item::Main(self.main),
            Slot::Secondary => Item::Secondary(self.secondary),
            Slot::Armour => Item::Armour(self.armour),
            Slot::Belt(pouch) => Item::Belt(pouch, self.belt[pouch as usize]),
            Slot::Backpack => Item::Backpack(self.backpack),
        }
    }

    /// `None` unless `items` fill the slots in order. A recording from before belts names
    /// only the first three, and one from before backpacks the first five. The rest are empty.
    pub fn from_items(items: &[Item]) -> Option<Self> {
        let empty = Self::default().without_belt();
        let loadout = items.iter().copied().fold(empty, Self::with);
        let all = loadout.items();
        let named = [3, 5, all.len()].contains(&items.len());
        (named && all.starts_with(items)).then_some(loadout)
    }

    pub fn carries(self, item: Item) -> bool {
        match item {
            Item::Main(i) => self.main == i,
            Item::Secondary(i) => self.secondary == i,
            Item::Armour(i) => self.armour == i,
            Item::Belt(pouch, i) => self.belt[pouch as usize] == i,
            Item::Backpack(i) => self.backpack == i,
        }
    }

    /// The same loadout with `item` in its slot.
    pub fn with(mut self, item: Item) -> Self {
        match item {
            Item::Main(i) => self.main = i,
            Item::Secondary(i) => self.secondary = i,
            Item::Armour(i) => self.armour = i,
            Item::Belt(pouch, i) => self.belt[pouch as usize] = i,
            Item::Backpack(i) => self.backpack = i,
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
    }
}
