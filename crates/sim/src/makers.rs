//! Who makes each item and what it costs (ADR 0022). The maker is also the seller. `Campaign::buy` is the order.
use crate::equipment::{Armour, Backpack, Belt, Item, MainWeapon, Pouch, Secondary};
use crate::grid::FactionId;
use crate::prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY};
use crate::sites::{CAISSON, PANORAMA, PAX, RESERVE, SENATE, SKYWARD};

/// Funds for one scarce weapon or suit: cheaper than the research that ends the shortage.
/// The one item that each faction sells to anybody costs the same (ADR 0058).
pub const PRICE: i32 = 15;
/// Funds for the same thing from the Ferrymen, who never refuse anyone (ADR 0053).
pub const MARKET_PRICE: i32 = 25;
/// Funds for restricted goods from the Ferrymen: the same markup on what a maker asks.
pub const RESTRICTED_PRICE: i32 = 50;
/// The first day on which the Ferrymen have restricted goods, after two full weeks.
pub const RESTRICTED_DAY: u64 = 15;
/// What their one restricted item can be, a different one each week. Factions make all of
/// these, and each keeps one of them for its friends (ADR 0058). Nothing the Bureau invents and nothing made from a creature belongs here.
pub const RESTRICTED: [Item; 15] = [
    Item::Armour(Armour::SealedSuit),
    Item::Secondary(Secondary::RiotShield),
    Item::Belt(Pouch::First, Belt::WardingChalk),
    Item::Main(MainWeapon::CellCarbine),
    Item::Belt(Pouch::First, Belt::GasCanister),
    Item::Secondary(Secondary::SedativePistol),
    Item::Belt(Pouch::First, Belt::BreachingCharge),
    Item::Backpack(Backpack::SpotterDrone),
    Item::Belt(Pouch::First, Belt::GagOrder),
    Item::Backpack(Backpack::Jammer),
    Item::Belt(Pouch::First, Belt::WaterCanister),
    Item::Main(MainWeapon::HeavyGun),
    Item::Belt(Pouch::First, Belt::FieldStim),
    Item::Belt(Pouch::First, Belt::ShapedCharge),
    Item::Backpack(Backpack::MedicalPack),
];
/// Funds for the better item that each faction keeps for its friends (ADR 0058).
pub const FRIENDS_PRICE: i32 = 30;
/// Funds for one more breaching charge, which comes back after use.
pub const CHARGE_PRICE: i32 = 30;
/// Funds for a cell carbine. Its price includes the licence to charge it.
pub const CELL_PRICE: i32 = 30;
/// Funds for one more field stim, which comes back after use.
pub const STIM_PRICE: i32 = 30;
/// Funds for one more backpack. Its uses come back for each mission.
pub const PACK_PRICE: i32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    Greaves,
    Pax,
    Caisson,
    Conservancy,
    Amarant,
    Panorama,
    Senate,
    Wellspring,
    Skyward,
    /// The Bureau's own workshop, which sells to nobody.
    Bureau,
}

impl Maker {
    pub fn name(self) -> &'static str {
        match self {
            Self::Greaves => "Greaves Ordnance",
            Self::Pax => "Pax Mutual",
            Self::Caisson => "Caisson Syndicate",
            Self::Conservancy => "Watershed Conservancy",
            Self::Amarant => "House Amarant",
            Self::Panorama => "Panorama",
            Self::Senate => "The Senate",
            Self::Wellspring => "Wellspring Authority",
            Self::Skyward => "Skyward",
            Self::Bureau => "Bureau workshop",
        }
    }

    /// Goes in front of the item's name, as in "Greaves carbine".
    pub fn label(self) -> &'static str {
        match self {
            Self::Greaves => "Greaves",
            Self::Pax => "Pax",
            Self::Caisson => "Caisson",
            Self::Conservancy => "Conservancy",
            Self::Amarant => "Amarant",
            Self::Panorama => "Panorama",
            Self::Senate => "Senate",
            Self::Wellspring => "Wellspring",
            Self::Skyward => "Skyward",
            Self::Bureau => "Bureau",
        }
    }

    /// The faction whose standing decides whether this maker sells. Greaves Ordnance is a
    /// minor organisation and follows its patron, the Founders' Reserve.
    pub fn faction(self) -> Option<FactionId> {
        match self {
            Self::Greaves => Some(RESERVE),
            Self::Pax => Some(PAX),
            Self::Caisson => Some(CAISSON),
            Self::Conservancy => Some(WATER_MONOPOLY),
            Self::Amarant => Some(BIOTECH_HOUSE),
            Self::Panorama => Some(PANORAMA),
            Self::Senate => Some(SENATE),
            Self::Wellspring => Some(POWER_UTILITY),
            Self::Skyward => Some(SKYWARD),
            Self::Bureau => None,
        }
    }
}

/// Who made the one in the Bureau's stores, or `None` for an empty slot.
pub fn maker(item: Item) -> Option<Maker> {
    Some(match item {
        Item::Main(
            MainWeapon::Carbine
            | MainWeapon::MarksmanRifle
            | MainWeapon::Shotgun
            | MainWeapon::HeavyGun,
        )
        | Item::Secondary(Secondary::Pistol)
        | Item::Armour(Armour::Vest) => Maker::Greaves,
        Item::Main(MainWeapon::CellCarbine)
        | Item::Secondary(Secondary::SuppressedPistol | Secondary::Baton | Secondary::RiotShield)
        | Item::Belt(_, Belt::FlashCanister) => Maker::Pax,
        Item::Secondary(Secondary::SedativePistol)
        | Item::Belt(_, Belt::FieldStim | Belt::Tonic)
        | Item::Backpack(Backpack::MedicalPack) => Maker::Amarant,
        Item::Backpack(Backpack::Jammer | Backpack::SpotterDrone)
        | Item::Belt(_, Belt::DecoySpeaker) => Maker::Panorama,
        Item::Secondary(Secondary::Loudhailer) | Item::Belt(_, Belt::GagOrder) => Maker::Senate,
        Item::Belt(_, Belt::SpareCell | Belt::GasCanister) => Maker::Wellspring,
        Item::Belt(_, Belt::FoamCanister | Belt::WaterCanister) => Maker::Conservancy,
        Item::Armour(Armour::WatchersCoat) | Item::Belt(_, Belt::WardingChalk) => Maker::Skyward,
        Item::Secondary(Secondary::Knife | Secondary::Hammer)
        | Item::Armour(Armour::Plate)
        | Item::Belt(_, Belt::BreachingCharge | Belt::ShapedCharge) => Maker::Caisson,
        Item::Armour(Armour::Composite | Armour::SealedSuit | Armour::BulwarkPlate)
        | Item::Belt(_, Belt::SteamCanister) => Maker::Bureau,
        Item::Armour(Armour::None) | Item::Belt(_, Belt::None) | Item::Backpack(Backpack::None) => {
            return None;
        }
    })
}

/// Who made the one a patrol carries. Its sealed suits are the Conservancy's, because the
/// Bureau has to invent its own.
pub fn patrol_maker(item: Item) -> Option<Maker> {
    match item {
        Item::Armour(Armour::SealedSuit) => Some(Maker::Conservancy),
        _ => maker(item),
    }
}

/// Funds for one more, or `None` if nobody sells it: basic issue is free and the Bureau
/// makes its own patterns. Some of it only goes to friends (`Campaign::price`).
pub fn price(item: Item) -> Option<i32> {
    let sold = maker(item)? != Maker::Bureau;
    let price = match item {
        _ if item.is_open_range() => PRICE,
        _ if item.is_for_friends() => FRIENDS_PRICE,
        Item::Belt(_, Belt::FieldStim) => STIM_PRICE,
        Item::Belt(..) => CHARGE_PRICE,
        Item::Backpack(_) => PACK_PRICE,
        Item::Main(MainWeapon::CellCarbine) => CELL_PRICE,
        _ => PRICE,
    };
    (sold && item.stock().is_some()).then_some(price)
}

/// Funds for one more from the Ferrymen, who deal in scarce guns and plate, or `None` for
/// anything else.
pub fn market_price(item: Item) -> Option<i32> {
    matches!(
        item,
        Item::Main(MainWeapon::MarksmanRifle | MainWeapon::Shotgun)
            | Item::Secondary(Secondary::SuppressedPistol)
            | Item::Armour(Armour::Plate)
    )
    .then_some(MARKET_PRICE)
}
