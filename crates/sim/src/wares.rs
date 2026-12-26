//! What the campaign knows about each item: who makes it, how many the Bureau starts with,
//! what one more costs and which project changes that (ADR 0022, 0024, 0058). One row for
//! each item, in `Item::ware`. `Campaign::price` and `Campaign::supply` apply the campaign's
//! own state to it.
use crate::equipment::{Armour, Backpack, Belt, Helmet, Item, MainWeapon, Secondary};
use crate::makers::{
    CELL_PRICE, CHARGE_PRICE, FRIENDS_PRICE, Maker, PACK_PRICE, PRICE, SECRET_PRICE, STIM_PRICE,
};
use crate::projects::Project;

/// Built only by the functions below, so a price always comes with an outside maker and a
/// stock that can run short.
#[derive(Clone, Copy)]
struct Ware {
    maker: Option<Maker>,
    stock: Option<usize>,
    price: Option<i32>,
    range: Range,
    research: Option<Research>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Range {
    Ordinary,
    Open,
    Friends,
    Secret,
}

#[derive(Clone, Copy)]
enum Research {
    /// Lets the Bureau make as many as it needs.
    Pattern(Project),
    /// Has to be finished before the item exists.
    Invention(Project),
}

/// An empty slot.
const NOTHING: Ware = Ware {
    maker: None,
    stock: None,
    price: None,
    range: Range::Ordinary,
    research: None,
};

/// Ordinary issue, which is free and never runs short.
const fn issue(maker: Maker) -> Ware {
    Ware {
        maker: Some(maker),
        ..NOTHING
    }
}

/// The Bureau starts with `stock`, and its maker sells more at `price`.
const fn sold(maker: Maker, stock: usize, price: i32) -> Ware {
    Ware {
        stock: Some(stock),
        price: Some(price),
        ..issue(maker)
    }
}

/// What a faction sells to anybody: one item each, and four of them a helmet as well.
const fn open(maker: Maker) -> Ware {
    Ware {
        range: Range::Open,
        ..sold(maker, 0, PRICE)
    }
}

/// What a faction sells to its friends alone: one better item each, and Wellspring a helmet.
const fn for_friends(maker: Maker) -> Ware {
    Ware {
        range: Range::Friends,
        ..sold(maker, 0, FRIENDS_PRICE)
    }
}

/// The secret piece that a faction lends to an ally alone.
const fn lent(maker: Maker) -> Ware {
    Ware {
        range: Range::Secret,
        ..sold(maker, 0, SECRET_PRICE)
    }
}

/// The Bureau's own, which is not for sale. `project` comes with `stock` of them.
const fn invented(stock: usize, project: Project) -> Ware {
    Ware {
        stock: Some(stock),
        research: Some(Research::Invention(project)),
        ..issue(Maker::Bureau)
    }
}

/// The Bureau's own, and simple enough to make as many as it needs once `project` is done.
const fn homemade(project: Project) -> Ware {
    Ware {
        research: Some(Research::Invention(project)),
        ..issue(Maker::Bureau)
    }
}

impl Ware {
    const fn with_pattern(self, project: Project) -> Self {
        Self {
            research: Some(Research::Pattern(project)),
            ..self
        }
    }
}

impl Item {
    fn ware(self) -> Ware {
        use Maker::{
            Amarant, Bureau, Caisson, Conservancy, Greaves, Panorama, Pax, Senate, Skyward,
            Wellspring,
        };
        match self {
            Self::Main(main) => match main {
                MainWeapon::Carbine => issue(Greaves),
                MainWeapon::MarksmanRifle => {
                    sold(Greaves, 2, PRICE).with_pattern(Project::GunPattern)
                }
                MainWeapon::CellCarbine => {
                    sold(Pax, 0, CELL_PRICE).with_pattern(Project::CellCarbine)
                }
                MainWeapon::Shotgun => open(Greaves),
                MainWeapon::HeavyGun => for_friends(Greaves),
                MainWeapon::GarrisonRifle => lent(Greaves),
            },
            Self::Secondary(secondary) => match secondary {
                Secondary::Knife => issue(Caisson),
                Secondary::Baton => issue(Pax),
                Secondary::Pistol => issue(Greaves),
                Secondary::SuppressedPistol => {
                    sold(Pax, 2, PRICE).with_pattern(Project::QuietRounds)
                }
                Secondary::Hammer => open(Caisson),
                Secondary::Loudhailer => open(Senate),
                Secondary::RiotShield => for_friends(Pax),
                Secondary::SedativePistol => {
                    for_friends(Amarant).with_pattern(Project::SedativeDarts)
                }
            },
            Self::Armour(armour) => match armour {
                Armour::None => NOTHING,
                Armour::Vest => issue(Greaves),
                Armour::Plate => sold(Caisson, 1, PRICE).with_pattern(Project::PlatePattern),
                Armour::Composite => invented(3, Project::Composites),
                // Patrols and the Conservancy's friends have another (`patrol_maker`,
                // `Campaign::price`).
                Armour::SealedSuit => invented(2, Project::SealedSuit),
                Armour::BulwarkPlate => invented(2, Project::BulwarkPlate),
                Armour::WatchersCoat => open(Skyward),
            },
            Self::Belt(_, belt) => match belt {
                Belt::None => NOTHING,
                // The campaign keeps one for each agent (`Campaign::supply`).
                Belt::SteamCanister => issue(Bureau),
                Belt::BreachingCharge => sold(Caisson, 2, CHARGE_PRICE),
                Belt::FieldStim => sold(Amarant, 0, STIM_PRICE).with_pattern(Project::FieldStims),
                Belt::FoamCanister => open(Conservancy),
                Belt::FlashCanister => open(Pax),
                Belt::DecoySpeaker => open(Panorama),
                Belt::SpareCell => open(Wellspring),
                Belt::Tonic => open(Amarant),
                Belt::GagOrder => for_friends(Senate),
                Belt::GasCanister => for_friends(Wellspring),
                Belt::WaterCanister => for_friends(Conservancy),
                Belt::ShapedCharge => for_friends(Caisson),
                Belt::WardingChalk => for_friends(Skyward),
                Belt::CrowdStunner => lent(Pax),
                Belt::MainsKey => lent(Conservancy),
                Belt::KeystoneCharge => lent(Caisson),
                Belt::MasterSeal => lent(Senate),
                Belt::DaylightLamp => lent(Wellspring),
                Belt::StandInProjector => lent(Panorama),
                Belt::Litany => lent(Skyward),
                Belt::HomeCharge => homemade(Project::HomeCharges),
                Belt::LastStand => invented(2, Project::LastStand),
            },
            Self::Backpack(backpack) => match backpack {
                Backpack::None => NOTHING,
                Backpack::MedicalPack => sold(Amarant, 2, PACK_PRICE),
                Backpack::Jammer => sold(Panorama, 2, PACK_PRICE),
                Backpack::SpotterDrone => for_friends(Panorama).with_pattern(Project::SpotterDrone),
                Backpack::CuttingRig => invented(2, Project::CuttingRig),
                Backpack::FlightHarness => invented(2, Project::FlightHarness),
            },
            Self::Helmet(helmet) => match helmet {
                Helmet::Standard => issue(Greaves),
                Helmet::RangeVisor => open(Greaves),
                Helmet::TunnelHelmet => open(Caisson),
                Helmet::FlashVisor => open(Pax),
                Helmet::ListeningHeadset => open(Panorama),
                Helmet::ThermalVisor => for_friends(Wellspring),
            },
        }
    }

    /// What factions sell to anybody, and the Bureau starts without
    /// (ADR 0058, `docs/design/gear-range.md`).
    pub fn is_open_range(self) -> bool {
        self.ware().range == Range::Open
    }

    /// What factions sell to their friends alone (ADR 0058).
    pub fn is_for_friends(self) -> bool {
        self.ware().range == Range::Friends
    }

    /// Secret technology: one piece on loan from each ally, and nobody else has heard of it
    /// (ADR 0057).
    pub fn is_secret(self) -> bool {
        self.ware().range == Range::Secret
    }

    /// The project that has to be finished before the item exists.
    pub fn invention(self) -> Option<Project> {
        match self.ware().research? {
            Research::Invention(project) => Some(project),
            Research::Pattern(_) => None,
        }
    }

    /// The project that lets the Bureau make as many as it needs.
    pub fn pattern(self) -> Option<Project> {
        match self.ware().research? {
            Research::Pattern(project) => Some(project),
            Research::Invention(_) => None,
        }
    }

    /// How many the Bureau owns before research or buying adds more (`Campaign::supply`), or
    /// `None` for ordinary issue that never runs short. Steam canisters are also counted:
    /// the campaign keeps one for each agent.
    pub fn stock(self) -> Option<usize> {
        self.ware().stock
    }
}

/// Who made the one in the Bureau's stores, or `None` for an empty slot.
pub(crate) fn maker(item: Item) -> Option<Maker> {
    item.ware().maker
}

/// Funds for one more, or `None` if nobody sells it.
pub(crate) fn price(item: Item) -> Option<i32> {
    item.ware().price
}
