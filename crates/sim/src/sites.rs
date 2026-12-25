//! The campaign owns the street plan. Presentation places the numbered lots on
//! concentric boulevards. A building persists while individual incidents come and go.
use crate::{
    grid::FactionId,
    heat::DistrictId,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
};
pub const SENATE: FactionId = FactionId(5);
pub const RESERVE: FactionId = FactionId(6);
pub const PAX: FactionId = FactionId(7);
pub const PANORAMA: FactionId = FactionId(8);
pub const SKYWARD: FactionId = FactionId(9);
pub const CAISSON: FactionId = FactionId(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Building {
    Senate,
    Wellspring,
    Reserve,
    Palace,
    Amarant,
    Pax,
    Panorama,
    Skyward,
    Caisson,
    Plaza,
    /// The Bureau's own.
    Office,
    Market,
    Street(Lot),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lot {
    ring: u8,
    plot: u8,
}
pub const RINGS: [u8; 10] = [32, 43, 56, 61, 63, 80, 91, 102, 113, 124];
// Plots taken by the main avenues, the Hub's neighbours and their grounds.
const RESERVED: [&[u8]; 5] = [
    &[1, 2, 5, 6, 7, 8, 10, 11, 21, 22, 23, 24, 25, 26, 30, 31],
    &[
        1, 2, 8, 10, 11, 12, 13, 14, 29, 30, 31, 32, 33, 34, 35, 41, 42,
    ],
    &[37, 38, 39, 40, 41, 42],
    &[17, 19, 41, 42, 43, 44],
    &[],
];
pub fn lots() -> impl Iterator<Item = Lot> {
    RINGS.into_iter().enumerate().flat_map(|(ring, count)| {
        (0..count)
            // The outer crescents leave the foreground and cathedral court open.
            .filter(move |&i| match ring {
                5 => matches!(i, 16..=64),
                6 => matches!(i, 19..=72),
                7 => matches!(i, 22..=47 | 55..=80),
                8 => matches!(i, 25..=52 | 61..=88),
                9 => matches!(i, 28..=58 | 66..=96),
                _ => !i.is_multiple_of(9) && !RESERVED[ring].contains(&i),
            })
            .map(move |plot| Lot {
                ring: ring as u8,
                plot,
            })
    })
}
impl Lot {
    pub fn ring(self) -> usize {
        usize::from(self.ring)
    }
    pub fn plot(self) -> usize {
        usize::from(self.plot)
    }
    pub fn outer(self) -> bool {
        self.ring() >= RESERVED.len()
    }
    pub fn style(self) -> usize {
        if self.outer() {
            return (self.plot() * 53 + (self.ring() - RESERVED.len()) * 141) % 73;
        }
        (self.plot() * 31 + self.ring() * 421) % 79
    }
    fn ward(self) -> u8 {
        let n = usize::from(RINGS[self.ring()]);
        match (self.plot() * 8 + n) / (2 * n) % 4 {
            0 => 3,
            1 => 2,
            2 => 0,
            _ => 1,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    Assembly,
    Concourse,
    Archives,
    Observatory,
    Control,
    Substation,
    Banking,
    Offices,
    Vault,
    Reservoir,
    Treatment,
    Aqueduct,
    Glasshouse,
    Laboratory,
    Beds,
    Security,
    Detention,
    Studio,
    Transmission,
    Nave,
    Access,
    Halls,
    Tunnels,
    Excavation,
    Plaza,
    Market,
    Residence,
    Factory,
    Hospital,
    Shop,
}
use Area::*;
/// The use of a space determines both its circulation and its furnishings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Architecture {
    Civic,
    Garden,
    Works,
    Residential,
    Arcade,
}
impl Area {
    pub fn architecture(self) -> Architecture {
        use Architecture::*;
        match self {
            Assembly | Concourse | Archives | Banking | Offices | Nave | Security | Detention
            | Observatory | Studio => Civic,
            Glasshouse | Beds | Laboratory | Hospital => Garden,
            Reservoir | Treatment | Control | Substation | Vault | Transmission | Halls
            | Tunnels | Excavation | Factory => Works,
            Residence => Residential,
            Plaza | Market | Shop | Aqueduct | Access => Arcade,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Assembly => "Assembly chamber",
            Concourse => "Public concourse",
            Archives => "Archives",
            Observatory => "Crown observatory",
            Control => "Control hall",
            Substation => "Underground substation",
            Banking => "Banking hall",
            Offices => "Administrative floor",
            Vault => "Vaults",
            Reservoir => "Reservoir",
            Treatment => "Treatment works",
            Aqueduct => "Aqueduct",
            Glasshouse => "Glasshouse",
            Laboratory => "Research laboratory",
            Beds => "Cultivation terraces",
            Security => "Security offices",
            Detention => "Detention centre",
            Studio => "Broadcast studio",
            Transmission => "Transmission deck",
            Nave => "Cathedral nave",
            Access => "Canopy access gallery",
            Halls => "Assembly halls",
            Tunnels => "Maintenance tunnels",
            Excavation => "Excavation site",
            Plaza => "Civic plaza",
            Market => "Pump Street",
            Residence => "Residential tower",
            Factory => "Factory",
            Hospital => "Hospital",
            Shop => "Shop arcade",
        }
    }
}
impl Building {
    pub const LANDMARKS: [Self; 9] = [
        Self::Senate,
        Self::Wellspring,
        Self::Reserve,
        Self::Palace,
        Self::Amarant,
        Self::Pax,
        Self::Panorama,
        Self::Skyward,
        Self::Caisson,
    ];
    pub fn all() -> impl Iterator<Item = Self> {
        Self::LANDMARKS
            .into_iter()
            .chain([Self::Plaza, Self::Market])
            .chain(lots().map(Self::Street))
    }
    pub fn district(self) -> DistrictId {
        DistrictId(match self {
            Self::Senate | Self::Wellspring | Self::Reserve | Self::Plaza | Self::Office => 0,
            Self::Palace | Self::Pax => 1,
            Self::Amarant | Self::Panorama => 2,
            Self::Market | Self::Skyward | Self::Caisson => 3,
            Self::Street(l) => l.ward(),
        })
    }
    pub fn owner(self, ward_owner: FactionId) -> FactionId {
        match self {
            Self::Senate => SENATE,
            Self::Wellspring => POWER_UTILITY,
            Self::Reserve => RESERVE,
            Self::Palace => WATER_MONOPOLY,
            Self::Amarant => BIOTECH_HOUSE,
            Self::Pax => PAX,
            Self::Panorama => PANORAMA,
            Self::Skyward => SKYWARD,
            Self::Caisson => CAISSON,
            Self::Street(l) => match l.style() % 4 {
                1 => CAISSON,
                2 => BIOTECH_HOUSE,
                _ => ward_owner,
            },
            Self::Plaza | Self::Market | Self::Office => ward_owner,
        }
    }
    pub fn name(self) -> String {
        match self {
            Self::Senate => "Senate of Daymark",
            Self::Wellspring => "Wellspring Authority",
            Self::Reserve => "Founders' Reserve",
            Self::Palace => "Watershed Conservancy",
            Self::Amarant => "House Amarant",
            Self::Pax => "Pax Mutual",
            Self::Panorama => "Panorama",
            Self::Skyward => "Skyward",
            Self::Caisson => "Caisson Syndicate",
            Self::Office => "The Bureau’s office",
            Self::Plaza => "Hub plaza",
            Self::Market => "Market hall",
            Self::Street(l) => {
                return format!(
                    "{} {}-{:02}",
                    self.areas()[0].name(),
                    l.ring() + 1,
                    l.plot() + 1
                );
            }
        }
        .to_owned()
    }
    pub fn areas(self) -> &'static [Area] {
        match self {
            Self::Senate => &[Assembly, Concourse, Archives],
            Self::Wellspring => &[Observatory, Control, Substation],
            Self::Reserve => &[Banking, Offices, Vault],
            Self::Office => &[Offices],
            Self::Palace => &[Reservoir, Treatment, Aqueduct],
            Self::Amarant => &[Glasshouse, Laboratory, Beds],
            Self::Pax => &[Security, Detention],
            Self::Panorama => &[Studio, Transmission],
            Self::Skyward => &[Nave, Access],
            Self::Caisson => &[Halls, Tunnels, Excavation],
            Self::Plaza => &[Plaza],
            Self::Market => &[Market],
            Self::Street(l) => match l.style() % 4 {
                0 => &[Residence],
                1 => &[Factory],
                2 => &[Hospital],
                _ => &[Shop],
            },
        }
    }
    pub fn locations(self) -> impl Iterator<Item = Location> {
        self.areas().iter().flat_map(move |&area| {
            [Wing::Front, Wing::Service].map(|wing| Location {
                building: self,
                area,
                wing,
            })
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wing {
    Front,
    Service,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    wing: Wing,
    building: Building,
    area: Area,
}
impl Location {
    /// The Bureau's own building, which is no case until somebody raids it. Its map is
    /// `office::house`, and `Building::all` leaves it out.
    pub const OFFICE: Self = Self {
        building: Building::Office,
        area: Area::Offices,
        wing: Wing::Front,
    };
    pub const B42: Self = Self {
        building: Building::Caisson,
        area: Area::Excavation,
        wing: Wing::Front,
    };
    /// Public address shared by ordinary calls and the authored Two Taps floor.
    pub const CONCOURSE: Self = Self {
        building: Building::Caisson,
        area: Area::Tunnels,
        wing: Wing::Service,
    };
    pub const PACKING_BAY: Self = Self {
        building: Building::Amarant,
        area: Area::Glasshouse,
        wing: Wing::Service,
    };
    pub const EAST_WARD: Self = Self {
        building: Building::Amarant,
        area: Area::Laboratory,
        wing: Wing::Front,
    };
    pub const ISOLATION_WING: Self = Self {
        building: Building::Amarant,
        area: Area::Laboratory,
        wing: Wing::Service,
    };
    pub(crate) const ORCHARD: Self = Self {
        building: Building::Amarant,
        area: Area::Glasshouse,
        wing: Wing::Front,
    };
    pub fn building(self) -> Building {
        self.building
    }
    pub fn area(self) -> Area {
        self.area
    }
    pub fn wing(self) -> Wing {
        self.wing
    }
    pub fn neighbourhood(self) -> &'static str {
        use Building::*;
        match self.building {
            Senate | Reserve | Wellspring | Building::Plaza | Building::Office => "Crown Circle",
            Palace => "North Intake",
            Pax => "Charter Steps",
            Amarant => "Orchard Row",
            Panorama => "Signal Heights",
            Skyward => "Canopy Gate",
            Caisson => "Foundation Cut",
            Building::Market => "Pump Street",
            Street(l) => match (l.ward(), l.outer()) {
                (0, false) => "Charter Row",
                (0, true) => "Founders’ Walk",
                (1, false) => "North Intake",
                (1, true) => "Spillway Heights",
                (2, false) => "Orchard Row",
                (2, true) => "High Gardens",
                (_, false) => "Market Steps",
                (_, true) => "Rim Exchange",
            },
        }
    }
    /// The reception desk carries a story clue and must stay in place.
    pub fn reception(self) -> crate::grid::GridPos {
        use crate::grid::GridPos;
        if self.area() == Area::Market && self.wing() == Wing::Front {
            let (x, y) = crate::prototype_map::STALLS[0];
            return GridPos { x, y, z: 0 };
        }
        GridPos {
            x: self.entrance() - 1,
            y: 2,
            z: 0,
        }
    }
    /// North threshold. The lift/platform centre is one tile past the west jamb.
    pub fn entrance(self) -> u16 {
        use Architecture::*;
        if self.area == Market && self.wing == Wing::Front {
            return 2;
        }
        let x = match self.area.architecture() {
            Civic => 2,
            Garden => 5,
            Works => 8,
            Residential => 15,
            Arcade => 18,
        };
        if self.wing == Wing::Front { x } else { 22 - x }
    }
    pub fn outdoor(self) -> bool {
        matches!(self.area, Plaza | Market | Beds | Aqueduct | Access)
    }
    /// Playable floors in the front and service sections respectively.
    /// Floor count is independent of both storey height and campaign seed.
    fn floor_counts(self) -> [u8; 2] {
        match self.area {
            Shop | Market => [2, 1],
            Security | Detention | Plaza => [2, 2],
            Concourse | Archives | Banking | Offices | Residence | Hospital | Laboratory
            | Glasshouse | Beds | Studio | Control | Vault => [3, 2],
            Substation | Treatment | Halls | Transmission => [3, 3],
            Aqueduct | Access | Observatory => [4, 2],
            Assembly | Nave | Factory | Reservoir | Tunnels => [4, 3],
            Excavation => [5, 4],
        }
    }

    pub fn levels(self) -> u8 {
        self.floor_counts()[usize::from(self.wing == Wing::Service)]
    }

    /// Local grid z=0 maps to this city floor. Negative numbers denote basements.
    pub fn floor(self) -> i16 {
        let base = match self.area {
            Assembly => 67,
            Concourse => 12,
            Archives => -6,
            Observatory => 179,
            Control => 87,
            Substation => -12,
            Banking => 15,
            Offices => 62,
            Vault => -9,
            Reservoir => 24,
            Treatment => 47,
            Aqueduct => 8,
            Glasshouse => 53,
            Laboratory => 42,
            Beds => 21,
            Security => 35,
            Detention => -4,
            Studio => 64,
            Transmission => 115,
            Nave => 83,
            Access => 121,
            Halls => -18,
            Tunnels => -26,
            Excavation => -42,
            Plaza | Market | Shop => 1,
            Factory => 5,
            Hospital => 17,
            Residence => 32,
        };
        let offset = match self.building {
            Building::Street(l) if self.area != Shop => (l.style() % 17) as i16 * 2,
            _ => 0,
        };
        base + offset
            + if self.wing == Wing::Service && !self.outdoor() {
                // A basement service section ends just below the front.
                if base < 0 {
                    -i16::from(self.levels())
                } else {
                    i16::from(self.floor_counts()[0])
                }
            } else {
                0
            }
    }
    pub fn section(self) -> &'static str {
        let names = match self.area {
            Assembly => ["Delegates’ aisle", "Clerks’ passage"],
            Concourse | Banking => ["East counters", "Cashier lobby"],
            Archives | Vault => ["Index stacks", "Transfer lobby"],
            Observatory | Transmission => ["Instrument bay", "Relay corridor"],
            Control | Substation => ["Switching aisle", "Cable gallery"],
            Reservoir | Treatment => ["East filtration gallery", "Valve hall"],
            Aqueduct | Access => ["Bridge approach", "West landing"],
            Offices | Security => ["Records wing", "Intake corridor"],
            Detention => ["Visiting bay", "Staff corridor"],
            Glasshouse | Beds => ["Seedling walk", "Packing bay"],
            Laboratory | Hospital => ["East ward", "Isolation wing"],
            Studio => ["Sound stage", "Editing suite"],
            Nave | Halls => ["North transept", "Choir stairs"],
            Tunnels | Excavation => ["Lift junction", "Survey drift"],
            Plaza => ["Fountain steps", "Tram stop"],
            Market => ["Pump junction", "Delivery lane"],
            Residence => ["East apartments", "Laundry wing"],
            Factory => ["Assembly line", "Loading bay"],
            Shop => ["South arcade", "Stock corridor"],
        };
        names[usize::from(self.wing == Wing::Service)]
    }
    pub fn floor_label(self, level: u8) -> String {
        if self.building == Building::Office {
            return crate::office::floor_name(level);
        }
        let floor = self.floor() + i16::from(level);
        if floor < 0 {
            format!("B{}", floor.abs())
        } else {
            format!("F{floor}")
        }
    }
    pub fn floor_range(self) -> String {
        if self.building == Building::Office {
            return "Street floor and two basements".into();
        }
        let mut floors = self.floor_label(0);
        let last = self.levels() - 1;
        if last > 0 {
            let high = self.floor_label(last);
            floors.push('–');
            floors.push_str(high.strip_prefix('F').unwrap_or(&high));
        }
        floors
    }
    pub fn address(self) -> String {
        if self.building == Building::Office {
            return format!("{} · {}", self.neighbourhood(), self.floor_range());
        }
        format!(
            "{} · {} · {}",
            self.neighbourhood(),
            self.floor_range(),
            self.section()
        )
    }
    pub fn title(self) -> String {
        if matches!(self.building, Building::Street(_) | Building::Office) {
            self.building.name()
        } else {
            format!("{} / {}", self.building.name(), self.area.name())
        }
    }
    // Stable enum identifiers and lot coordinates, independent of localized names.
    pub fn key(self) -> String {
        let mut key = match self.building {
            Building::Office => "Bureau".into(),
            Building::Street(l) => format!("lot-{}-{}-{:?}", l.ring, l.plot, self.area),
            _ => format!("{:?}", self.area),
        };
        if self.wing == Wing::Service {
            key.push_str("-service");
        }
        key
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Building::all()
            .flat_map(Building::locations)
            .chain([Self::OFFICE])
            .find(|loc| loc.key() == key)
    }
    pub(crate) fn choose(district: DistrictId, roll: u64) -> Option<Self> {
        // Give civic sites and numbered lots separate draws so the larger street
        // registry doesn't crowd out the landmarks. No additional campaign RNG draws.
        let buildings: Vec<_> = Building::all()
            .filter(|b| {
                b.district() == district
                    && matches!(b, Building::Street(_)) == roll.is_multiple_of(3)
            })
            .collect();
        let index = |n: usize, bits: u64| (bits % n.max(1) as u64) as usize;
        let building = buildings.get(index(buildings.len(), roll >> 8)).copied()?;
        let areas = building.areas();
        Some(Self {
            building,
            area: areas[index(areas.len(), roll >> 32)],
            wing: if roll & 8 == 0 {
                Wing::Front
            } else {
                Wing::Service
            },
        })
    }
}
