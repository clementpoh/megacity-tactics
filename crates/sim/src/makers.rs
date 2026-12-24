//! Who makes each item and what it costs (ADR 0022). The maker is also the seller. `Campaign::buy` is the order.
use crate::equipment::{Armour, Item, MainWeapon, Secondary};
use crate::grid::FactionId;
use crate::prototype_map::WATER_MONOPOLY;
use crate::sites::{CAISSON, PAX, RESERVE};

/// Funds for one scarce item: cheaper than the research that ends the shortage.
pub const PRICE: i32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    Greaves,
    Pax,
    Caisson,
    Conservancy,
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
            Self::Bureau => None,
        }
    }
}

/// Who made the one in the Bureau's stores, or `None` for no armour.
pub fn maker(item: Item) -> Option<Maker> {
    Some(match item {
        Item::Main(MainWeapon::Carbine | MainWeapon::MarksmanRifle)
        | Item::Secondary(Secondary::Pistol)
        | Item::Armour(Armour::Vest) => Maker::Greaves,
        Item::Secondary(Secondary::SuppressedPistol | Secondary::Baton) => Maker::Pax,
        Item::Secondary(Secondary::Knife) | Item::Armour(Armour::Plate) => Maker::Caisson,
        Item::Armour(Armour::Composite | Armour::SealedSuit | Armour::BulwarkPlate) => {
            Maker::Bureau
        }
        Item::Armour(Armour::None) => return None,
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
/// makes its own patterns.
pub fn price(item: Item) -> Option<i32> {
    let sold = maker(item)? != Maker::Bureau;
    (sold && item.stock().is_some()).then_some(PRICE)
}
