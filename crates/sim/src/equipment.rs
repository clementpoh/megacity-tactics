//! What an agent carries into a mission (ADR 0024): one main weapon, one secondary and one
//! suit of armour. Belt items, backpacks and dropped gear are not built.
use crate::ranged::{CARBINE, MARKSMAN_RIFLE, PISTOL, SUPPRESSED_PISTOL, Weapon};

/// Melee damage without a knife. Non-lethal (ADR 0027).
pub const UNARMED_DAMAGE: u16 = 2;
pub const VEST_POINTS: u16 = 3;
pub const PLATE_POINTS: u16 = 6;
/// Extra quarter-points per step in plate, before rubble doubles it.
pub const BULK_STEP: u16 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MainWeapon {
    #[default]
    Carbine,
    MarksmanRifle,
}

/// A sidearm or a melee weapon, never both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Secondary {
    #[default]
    Knife,
    Baton,
    Pistol,
    SuppressedPistol,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Armour {
    None,
    #[default]
    Vest,
    Plate,
}

impl MainWeapon {
    pub const ALL: [Self; 2] = [Self::Carbine, Self::MarksmanRifle];

    pub fn weapon(self) -> Weapon {
        match self {
            Self::Carbine => CARBINE,
            Self::MarksmanRifle => MARKSMAN_RIFLE,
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
    pub const ALL: [Self; 3] = [Self::None, Self::Vest, Self::Plate];

    pub fn points(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Vest => VEST_POINTS,
            Self::Plate => PLATE_POINTS,
        }
    }
}

/// One item in the Bureau's stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Main(MainWeapon),
    Secondary(Secondary),
    Armour(Armour),
}

impl Item {
    pub fn all() -> impl Iterator<Item = Self> {
        let main = MainWeapon::ALL.into_iter().map(Self::Main);
        let secondary = Secondary::ALL.into_iter().map(Self::Secondary);
        let armour = Armour::ALL.into_iter().map(Self::Armour);
        main.chain(secondary).chain(armour)
    }

    /// The name used in campaign journals and recordings. Never change one.
    pub fn key(self) -> &'static str {
        match self {
            Self::Main(MainWeapon::Carbine) => "carbine",
            Self::Main(MainWeapon::MarksmanRifle) => "marksman-rifle",
            Self::Secondary(Secondary::Knife) => "knife",
            Self::Secondary(Secondary::Baton) => "baton",
            Self::Secondary(Secondary::Pistol) => "pistol",
            Self::Secondary(Secondary::SuppressedPistol) => "suppressed-pistol",
            Self::Armour(Armour::None) => "no-armour",
            Self::Armour(Armour::Vest) => "vest",
            Self::Armour(Armour::Plate) => "plate",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::all().find(|item| item.key() == key)
    }

    /// How many the Bureau owns, or `None` for ordinary issue that never runs short.
    pub fn stock(self) -> Option<usize> {
        match self {
            Self::Main(MainWeapon::MarksmanRifle)
            | Self::Secondary(Secondary::SuppressedPistol) => Some(2),
            Self::Armour(Armour::Plate) => Some(1),
            Self::Main(MainWeapon::Carbine)
            | Self::Secondary(Secondary::Knife | Secondary::Baton | Secondary::Pistol)
            | Self::Armour(Armour::None | Armour::Vest) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    pub main: MainWeapon,
    pub secondary: Secondary,
    pub armour: Armour,
}

impl Loadout {
    pub fn items(self) -> [Item; 3] {
        [
            Item::Main(self.main),
            Item::Secondary(self.secondary),
            Item::Armour(self.armour),
        ]
    }

    /// `None` unless `items` fill the three slots, one each.
    pub fn from_items(items: [Item; 3]) -> Option<Self> {
        let loadout = items.into_iter().fold(Self::default(), Self::with);
        (loadout.items() == items).then_some(loadout)
    }

    pub fn carries(self, item: Item) -> bool {
        match item {
            Item::Main(i) => self.main == i,
            Item::Secondary(i) => self.secondary == i,
            Item::Armour(i) => self.armour == i,
        }
    }

    /// The same loadout with `item` in its slot.
    pub fn with(mut self, item: Item) -> Self {
        match item {
            Item::Main(i) => self.main = i,
            Item::Secondary(i) => self.secondary = i,
            Item::Armour(i) => self.armour = i,
        }
        self
    }

    /// Fixed for the replay hash. Append new items to keep existing codes stable.
    pub(crate) fn code(self) -> u64 {
        self.main as u64 | (self.secondary as u64) << 8 | (self.armour as u64) << 16
    }
}
