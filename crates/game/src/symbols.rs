//! Symbols, ribbons and faction crests shared by the city and the battle (ADR 0030). The shape
//! behind a symbol says what kind of thing it is. `scripts/export_icons.py` writes the
//! sheets from the vectors in `art/ui`, and `scripts/cut_equipment.py` cuts the equipment
//! from the paintings in `art/equipment`.
use crate::battle_view::icons::Icon;
use bevy::prelude::*;
use sim::{
    crews::Crew,
    equipment::{Armour, Backpack, Belt, Helmet, Item, Loadout, MainWeapon, Secondary},
    grid::FactionId,
    headquarters::Room,
    makers::Maker,
    objectives::Task,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    results::Disclosure,
    sites::*,
};

macro_rules! sheet {
    ($(#[$doc:meta])* $sheet:ident { $($name:ident),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $sheet { $($name),+ }

        impl $sheet {
            pub const ALL: &[Self] = &[$(Self::$name),+];
        }
    };
}

sheet! {
    /// Row-major order in `art/ui/symbols.svg`, one white mask that the interface tints.
    Symbol {
        Suppress,
        Selective,
        Publish,
        Guarding,
        Burning,
        Bleeding,
        Unconscious,
        KnockedDown,
        Prone,
        Marked,
        Drying,
        Fire,
        Water,
        Electrified,
        Steam,
        Combat,
        Rescue,
        Investigation,
        Containment,
        Infiltration,
        Evacuation,
        Window,
        Silt,
        Stoker,
        Bulwark,
        Vatborn,
        Funds,
        Standing,
        Secrecy,
        Heat,
        Spread,
        Scrutiny,
        Witness,
        Press,
        Aim,
        Reflex,
        Toughness,
        Strength,
        Resolve,
        DispatchRoom,
        BriefingRoom,
        ArchiveRoom,
        QuartersRoom,
        InfirmaryRoom,
        WorkshopRoom,
        LaboratoryRoom,
        EvidenceRoom,
        ContainmentRoom,
        Restrained,
        Kneeling,
        Dazzled,
        Tonic,
        Footsteps,
        Digging,
    }
}

sheet! {
    /// Row-major order in `art/ui/crests.svg`, in full colour.
    Crest {
        Senate,
        Pax,
        Wellspring,
        Conservancy,
        Caisson,
        Amarant,
        Panorama,
        Skyward,
        Reserve,
        Vigil,
        Bureau,
    }
}

sheet! {
    /// The three full-colour service ribbons in `art/ui/commendations.svg`.
    Ribbon { FirstResponder, Lifesaver, Veteran }
}

impl Ribbon {
    fn rect(self) -> Rect {
        cell(self as usize, 3, 64.)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::FirstResponder => "First Responder",
            Self::Lifesaver => "Lifesaver",
            Self::Veteran => "Veteran",
        }
    }
}

impl From<sim::city::Distinction> for Ribbon {
    fn from(distinction: sim::city::Distinction) -> Self {
        use sim::city::Distinction::*;
        match distinction {
            FirstResponder => Self::FirstResponder,
            Lifesaver(_) => Self::Lifesaver,
            Veteran => Self::Veteran,
        }
    }
}

sheet! {
    /// Row-major order in `scripts/cut_equipment.py`, in full colour.
    Gear {
        Carbine,
        MarksmanRifle,
        CellCarbine,
        Shotgun,
        HeavyGun,
        GarrisonRifle,
        Knife,
        Baton,
        Pistol,
        SuppressedPistol,
        Hammer,
        Loudhailer,
        RiotShield,
        SedativePistol,
        NoArmour,
        Vest,
        Plate,
        Composite,
        SealedSuit,
        BulwarkPlate,
        WatchersCoat,
        EmptyBelt,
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
        EmptyBackpack,
        MedicalPack,
        Jammer,
        SpotterDrone,
        CuttingRig,
        FlightHarness,
        StandardHelmet,
        RangeVisor,
        TunnelHelmet,
        FlashVisor,
        ListeningHeadset,
        ThermalVisor,
    }
}

impl From<Item> for Gear {
    fn from(item: Item) -> Self {
        match item {
            Item::Main(MainWeapon::Carbine) => Self::Carbine,
            Item::Main(MainWeapon::MarksmanRifle) => Self::MarksmanRifle,
            Item::Main(MainWeapon::CellCarbine) => Self::CellCarbine,
            Item::Main(MainWeapon::Shotgun) => Self::Shotgun,
            Item::Main(MainWeapon::HeavyGun) => Self::HeavyGun,
            Item::Main(MainWeapon::GarrisonRifle) => Self::GarrisonRifle,
            Item::Secondary(Secondary::Knife) => Self::Knife,
            Item::Secondary(Secondary::Baton) => Self::Baton,
            Item::Secondary(Secondary::Pistol) => Self::Pistol,
            Item::Secondary(Secondary::SuppressedPistol) => Self::SuppressedPistol,
            Item::Secondary(Secondary::Hammer) => Self::Hammer,
            Item::Secondary(Secondary::Loudhailer) => Self::Loudhailer,
            Item::Secondary(Secondary::RiotShield) => Self::RiotShield,
            Item::Secondary(Secondary::SedativePistol) => Self::SedativePistol,
            Item::Armour(Armour::None) => Self::NoArmour,
            Item::Armour(Armour::Vest) => Self::Vest,
            Item::Armour(Armour::Plate) => Self::Plate,
            Item::Armour(Armour::Composite) => Self::Composite,
            Item::Armour(Armour::SealedSuit) => Self::SealedSuit,
            Item::Armour(Armour::BulwarkPlate) => Self::BulwarkPlate,
            Item::Armour(Armour::WatchersCoat) => Self::WatchersCoat,
            Item::Belt(_, Belt::None) => Self::EmptyBelt,
            Item::Belt(_, Belt::SteamCanister) => Self::SteamCanister,
            Item::Belt(_, Belt::BreachingCharge) => Self::BreachingCharge,
            Item::Belt(_, Belt::FieldStim) => Self::FieldStim,
            Item::Belt(_, Belt::FoamCanister) => Self::FoamCanister,
            Item::Belt(_, Belt::FlashCanister) => Self::FlashCanister,
            Item::Belt(_, Belt::DecoySpeaker) => Self::DecoySpeaker,
            Item::Belt(_, Belt::SpareCell) => Self::SpareCell,
            Item::Belt(_, Belt::Tonic) => Self::Tonic,
            Item::Belt(_, Belt::GagOrder) => Self::GagOrder,
            Item::Belt(_, Belt::GasCanister) => Self::GasCanister,
            Item::Belt(_, Belt::WaterCanister) => Self::WaterCanister,
            Item::Belt(_, Belt::ShapedCharge) => Self::ShapedCharge,
            Item::Belt(_, Belt::WardingChalk) => Self::WardingChalk,
            Item::Belt(_, Belt::CrowdStunner) => Self::CrowdStunner,
            Item::Belt(_, Belt::MainsKey) => Self::MainsKey,
            Item::Belt(_, Belt::KeystoneCharge) => Self::KeystoneCharge,
            Item::Belt(_, Belt::MasterSeal) => Self::MasterSeal,
            Item::Belt(_, Belt::DaylightLamp) => Self::DaylightLamp,
            Item::Belt(_, Belt::StandInProjector) => Self::StandInProjector,
            Item::Belt(_, Belt::Litany) => Self::Litany,
            Item::Belt(_, Belt::HomeCharge) => Self::HomeCharge,
            Item::Belt(_, Belt::LastStand) => Self::LastStand,
            Item::Backpack(Backpack::None) => Self::EmptyBackpack,
            Item::Backpack(Backpack::MedicalPack) => Self::MedicalPack,
            Item::Backpack(Backpack::Jammer) => Self::Jammer,
            Item::Backpack(Backpack::SpotterDrone) => Self::SpotterDrone,
            Item::Backpack(Backpack::CuttingRig) => Self::CuttingRig,
            Item::Backpack(Backpack::FlightHarness) => Self::FlightHarness,
            Item::Helmet(Helmet::Standard) => Self::StandardHelmet,
            Item::Helmet(Helmet::RangeVisor) => Self::RangeVisor,
            Item::Helmet(Helmet::TunnelHelmet) => Self::TunnelHelmet,
            Item::Helmet(Helmet::FlashVisor) => Self::FlashVisor,
            Item::Helmet(Helmet::ListeningHeadset) => Self::ListeningHeadset,
            Item::Helmet(Helmet::ThermalVisor) => Self::ThermalVisor,
        }
    }
}

impl Gear {
    pub(crate) const SIZE: Vec2 = Vec2::new(256., 192.);
    /// The same pictures again for a list, where the big ones would shimmer.
    pub(crate) const SMALL: Vec2 = Vec2::new(64., 48.);

    pub(crate) fn rect(self, size: Vec2) -> Rect {
        grid_cell(self as usize, 4, size)
    }
}

/// The agent in full, from `ui/figure.png`: a column for each armour and a row for each main
/// weapon. The secondary is too small to show.
pub(crate) struct Figure;

impl Figure {
    pub(crate) const SIZE: Vec2 = Vec2::new(208., 384.);

    fn rect(armour: Armour, main: MainWeapon) -> Rect {
        let columns = Armour::ALL.len();
        // The Garrison rifle has no figure of its own yet. It is as long as the marksman rifle.
        let row = match main {
            MainWeapon::GarrisonRifle => MainWeapon::MarksmanRifle,
            painted => painted,
        } as usize;
        grid_cell(row * columns + armour as usize, columns, Self::SIZE)
    }
}

/// A helmet for the figure's head, from `ui/helmets.png`. The figures are painted in the standard
/// one, which is not in the sheet.
pub(crate) struct Head;

impl Head {
    const SIZE: Vec2 = Vec2::new(88., 80.);
    /// Its top left corner on the figure. The headset's crest stands above the painted helmet.
    const AT: Vec2 = Vec2::new(60.7, -8.);

    fn rect(helmet: Helmet) -> Option<Rect> {
        let index = (helmet as usize).checked_sub(1)?;
        Some(grid_cell(index, Helmet::ALL.len() - 1, Self::SIZE))
    }
}

fn cell(index: usize, columns: usize, size: f32) -> Rect {
    grid_cell(index, columns, Vec2::splat(size))
}

fn grid_cell(index: usize, columns: usize, size: Vec2) -> Rect {
    // Two clear pixels around each cell.
    let at = Vec2::new((index % columns) as f32, (index / columns) as f32);
    let min = at * (size + 4.) + 2.;
    Rect::from_corners(min, min + size)
}

impl Symbol {
    fn rect(self) -> Rect {
        cell(self as usize, 8, 40.)
    }

    pub fn contract(task: Task) -> Self {
        match task {
            Task::Combat => Self::Combat,
            Task::Rescue => Self::Rescue,
            Task::Investigation => Self::Investigation,
            Task::Containment => Self::Containment,
            Task::Infiltration => Self::Infiltration,
            Task::Evacuation => Self::Evacuation,
        }
    }

    pub fn room(room: Room) -> Self {
        match room {
            Room::Quarters => Self::QuartersRoom,
            Room::Workshop => Self::WorkshopRoom,
            Room::Laboratory => Self::LaboratoryRoom,
            Room::Containment => Self::ContainmentRoom,
        }
    }

    pub fn filing(choice: Disclosure) -> Self {
        match choice {
            Disclosure::Suppress => Self::Suppress,
            Disclosure::Selective => Self::Selective,
            Disclosure::Publish => Self::Publish,
        }
    }
}

impl Crest {
    pub(crate) fn rect(self) -> Rect {
        cell(self as usize, 5, 64.)
    }

    /// The market owner has no name yet, so it has no crest either.
    pub fn of(faction: FactionId) -> Option<Self> {
        Some(match faction {
            SENATE => Self::Senate,
            PAX => Self::Pax,
            POWER_UTILITY => Self::Wellspring,
            WATER_MONOPOLY => Self::Conservancy,
            CAISSON => Self::Caisson,
            BIOTECH_HOUSE => Self::Amarant,
            PANORAMA => Self::Panorama,
            SKYWARD => Self::Skyward,
            RESERVE => Self::Reserve,
            _ => return None,
        })
    }
}

/// A gang or private force wears a cloth patch, where a faction has a seal (ADR 0053).
/// The patches are in `Crew::ALL` order in `art/ui/crews.svg`, in full colour.
pub(crate) fn patch_rect(crew: Crew) -> Rect {
    cell(crew as usize, Crew::ALL.len(), 64.)
}

pub(crate) const PATCH_SHEET: &str = "ui/crews.png";
pub(crate) const PATCH_SHEET_SIZE: Vec2 = Vec2::new(340., 68.);

/// A picture beside a label or inside a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Symbol(Symbol),
    Crest(Crest),
    Patch(Crew),
    /// A battle order, drawn as it is on the action bar.
    Order(Icon),
}

impl Mark {
    pub fn of(faction: FactionId) -> Option<Self> {
        Crest::of(faction).map(Self::Crest)
    }

    /// The institution someone works for. A shop or flat on a street has a landlord,
    /// and that is not the same thing.
    pub fn employer(site: Building) -> Option<Self> {
        if matches!(site, Building::Street(_)) {
            return None;
        }
        Self::of(site.owner(sim::prototype_map::DISTRICT_OWNER))
    }
}

/// What an item is called, everywhere.
pub fn item_name(item: Item) -> &'static str {
    match item {
        Item::Main(MainWeapon::Carbine) => "Carbine",
        Item::Main(MainWeapon::MarksmanRifle) => "Marksman rifle",
        Item::Main(MainWeapon::CellCarbine) => "Cell carbine",
        Item::Main(MainWeapon::Shotgun) => "Shotgun",
        Item::Main(MainWeapon::HeavyGun) => "Heavy gun",
        Item::Main(MainWeapon::GarrisonRifle) => "Garrison rifle",
        Item::Secondary(Secondary::Knife) => "Knife",
        Item::Secondary(Secondary::Baton) => "Stun baton",
        Item::Secondary(Secondary::Pistol) => "Pistol",
        Item::Secondary(Secondary::SuppressedPistol) => "Suppressed pistol",
        Item::Secondary(Secondary::Hammer) => "Breaching hammer",
        Item::Secondary(Secondary::Loudhailer) => "Loudhailer",
        Item::Secondary(Secondary::RiotShield) => "Riot shield",
        Item::Secondary(Secondary::SedativePistol) => "Sedative pistol",
        Item::Armour(Armour::None) => "No armour",
        Item::Armour(Armour::Vest) => "Vest",
        Item::Armour(Armour::Plate) => "Plate armour",
        Item::Armour(Armour::Composite) => "Composite vest",
        Item::Armour(Armour::SealedSuit) => "Sealed suit",
        Item::Armour(Armour::BulwarkPlate) => "Bulwark plate",
        Item::Armour(Armour::WatchersCoat) => "Watcher’s coat",
        Item::Belt(_, belt) => belt_name(belt),
        Item::Backpack(Backpack::None) => "Empty",
        Item::Backpack(Backpack::MedicalPack) => "Medical pack",
        Item::Backpack(Backpack::Jammer) => "Jammer",
        Item::Backpack(Backpack::SpotterDrone) => "Spotter drone",
        Item::Backpack(Backpack::CuttingRig) => "Cutting rig",
        Item::Backpack(Backpack::FlightHarness) => "Flight harness",
        Item::Helmet(Helmet::Standard) => "Standard helmet",
        Item::Helmet(Helmet::RangeVisor) => "Range visor",
        Item::Helmet(Helmet::TunnelHelmet) => "Tunnel helmet",
        Item::Helmet(Helmet::FlashVisor) => "Flash visor",
        Item::Helmet(Helmet::ListeningHeadset) => "Listening headset",
        Item::Helmet(Helmet::ThermalVisor) => "Thermal visor",
    }
}

pub(crate) fn belt_name(item: Belt) -> &'static str {
    match item {
        Belt::None => "Empty",
        Belt::SteamCanister => "Steam canister",
        Belt::BreachingCharge => "Breaching charge",
        Belt::FieldStim => "Field stim",
        Belt::FoamCanister => "Foam canister",
        Belt::FlashCanister => "Flash canister",
        Belt::DecoySpeaker => "Decoy speaker",
        Belt::SpareCell => "Spare cell",
        Belt::Tonic => "Tonic",
        Belt::GagOrder => "Gag order",
        Belt::GasCanister => "Gas canister",
        Belt::WaterCanister => "Water canister",
        Belt::ShapedCharge => "Shaped charge",
        Belt::WardingChalk => "Warding chalk",
        Belt::CrowdStunner => "Crowd stunner",
        Belt::MainsKey => "Mains key",
        Belt::KeystoneCharge => "Keystone charge",
        Belt::MasterSeal => "Master seal",
        Belt::DaylightLamp => "Daylight lamp",
        Belt::StandInProjector => "Stand-in projector",
        Belt::Litany => "Litany",
        Belt::HomeCharge => "Home-made charge",
        Belt::LastStand => "Last stand",
    }
}

/// An item with its maker in front, as in "Greaves carbine". An empty slot has no maker.
pub(crate) fn made_name(item: Item, maker: Option<Maker>) -> String {
    let name = item_name(item);
    let Some(maker) = maker else {
        return name.to_owned();
    };
    // A Bulwark is a creature, so its name keeps the capital.
    let name = match item {
        Item::Armour(Armour::BulwarkPlate) => name.to_owned(),
        _ => name.to_lowercase(),
    };
    format!("{} {name}", maker.label())
}

#[derive(Resource, Clone)]
pub struct Symbols {
    symbols: Handle<Image>,
    crests: Handle<Image>,
    patches: Handle<Image>,
    ribbons: Handle<Image>,
    orders: Handle<Image>,
    gear: Handle<Image>,
    small_gear: Handle<Image>,
    figure: Handle<Image>,
    helmets: Handle<Image>,
}

impl FromWorld for Symbols {
    fn from_world(world: &mut World) -> Self {
        let assets = world
            .get_resource::<AssetServer>()
            .filter(|_| world.contains_resource::<Assets<Image>>());
        let load = |path: &'static str| assets.map(|s| s.load(path)).unwrap_or_default();
        Self {
            symbols: load("ui/symbols.png"),
            crests: load("ui/crests.png"),
            patches: load(PATCH_SHEET),
            ribbons: load("ui/commendations.png"),
            orders: load("ui/tactical.png"),
            gear: load("ui/equipment.png"),
            small_gear: load("ui/equipment-small.png"),
            figure: load("ui/figure.png"),
            helmets: load("ui/helmets.png"),
        }
    }
}

impl Symbols {
    /// A crest or patch keeps its own colours, so only a symbol takes the tint.
    pub(crate) fn mark(&self, p: &mut ChildSpawnerCommands, mark: Mark, size: f32, color: Color) {
        match mark {
            Mark::Symbol(s) => p.spawn(self.symbol(s, size, color)),
            Mark::Crest(c) => p.spawn(self.crest(c, size)),
            Mark::Patch(c) => p.spawn(self.patch(c, size)),
            Mark::Order(o) => p.spawn((
                Name::new(format!("{o:?} order")),
                draw(self.orders.clone(), o.rect(), size, color),
            )),
        };
    }

    pub fn symbol(&self, symbol: Symbol, size: f32, color: Color) -> impl Bundle + use<> {
        let image = self.symbols.clone();
        (
            Name::new(format!("{symbol:?}")),
            draw(image, symbol.rect(), size, color),
        )
    }

    /// The sheet that `Gear::rect` reads, for pictures on the map.
    pub(crate) fn small_gear_sheet(&self) -> Handle<Image> {
        self.small_gear.clone()
    }

    /// The one picture of an item, wherever it is shown.
    pub fn gear(&self, item: Item, width: f32) -> impl Bundle + use<> {
        let gear = Gear::from(item);
        let (sheet, cell) = if width <= Gear::SMALL.x {
            (&self.small_gear, Gear::SMALL)
        } else {
            (&self.gear, Gear::SIZE)
        };
        let size = Gear::SIZE * (width / Gear::SIZE.x);
        (
            Name::new(format!("{gear:?} picture")),
            frame(sheet.clone(), gear.rect(cell), size, Color::WHITE),
        )
    }

    /// An agent in what they carry.
    pub(crate) fn figure(&self, p: &mut ChildSpawnerCommands, kit: Loadout, height: f32) {
        let scale = height / Figure::SIZE.y;
        let rect = Figure::rect(kit.armour, kit.main);
        let (armour, main, helmet) = (kit.armour, kit.main, kit.helmet);
        let mut body = p.spawn((
            Name::new(format!("{armour:?}, {main:?} and {helmet:?} figure")),
            frame(
                self.figure.clone(),
                rect,
                Figure::SIZE * scale,
                Color::WHITE,
            ),
        ));
        if let Some(rect) = Head::rect(helmet) {
            let size = Head::SIZE * scale;
            body.with_child((
                Name::new(format!("{helmet:?} on the figure")),
                ImageNode {
                    image: self.helmets.clone(),
                    rect: Some(rect),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(Head::AT.x * scale),
                    top: px(Head::AT.y * scale),
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                },
            ));
        }
    }

    pub fn ribbon(&self, ribbon: Ribbon, size: f32) -> impl Bundle + use<> {
        (
            Name::new(format!("{} ribbon", ribbon.title())),
            draw(self.ribbons.clone(), ribbon.rect(), size, Color::WHITE),
        )
    }

    pub fn patch(&self, crew: Crew, size: f32) -> impl Bundle + use<> {
        (
            Name::new(format!("{crew:?} patch")),
            draw(self.patches.clone(), patch_rect(crew), size, Color::WHITE),
        )
    }

    pub fn crest(&self, crest: Crest, size: f32) -> impl Bundle + use<> {
        let image = self.crests.clone();
        (
            Name::new(format!("{crest:?} crest")),
            draw(image, crest.rect(), size, Color::WHITE),
        )
    }
}

fn draw(image: Handle<Image>, rect: Rect, size: f32, color: Color) -> impl Bundle {
    frame(image, rect, Vec2::splat(size), color)
}

fn frame(image: Handle<Image>, rect: Rect, size: Vec2, color: Color) -> impl Bundle {
    (
        ImageNode {
            image,
            rect: Some(rect),
            color,
            ..default()
        },
        Node {
            width: px(size.x),
            height: px(size.y),
            flex_shrink: 0.,
            ..default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{CompressedImageFormats, ImageType};
    use sim::equipment::Pouch;

    fn check(png: &[u8], svg: &str, size: UVec2, cells: &[(String, Rect)]) {
        assert_eq!(svg.matches("<g id=").count(), cells.len());
        for (name, rect) in cells {
            let min = rect.min.as_uvec2();
            assert!(svg.contains(&format!(
                r#"<g id="{name}" transform="translate({} {}) "#,
                min.x, min.y
            )));
        }
        check_cells(png, size, cells);
    }

    /// Every cell has a picture in it, and nothing is drawn between them.
    fn check_cells(png: &[u8], size: UVec2, cells: &[(String, Rect)]) {
        let image = Image::from_buffer(
            png,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            default(),
            default(),
        )
        .unwrap();
        assert_eq!(image.size(), size);
        let pixels = image.data.as_ref().unwrap();
        let mut inside = vec![false; (size.x * size.y) as usize];
        for (name, rect) in cells {
            let (min, max) = (rect.min.as_uvec2(), rect.max.as_uvec2());
            let mut visible = false;
            for y in min.y..max.y {
                for x in min.x..max.x {
                    let i = (y * size.x + x) as usize;
                    inside[i] = true;
                    visible |= pixels[i * 4 + 3] > 128;
                }
            }
            assert!(visible, "{name} is empty");
        }
        for (i, inside) in inside.into_iter().enumerate() {
            assert!(
                inside || pixels[i * 4 + 3] == 0,
                "ink in the gutter at {}, {}",
                i as u32 % size.x,
                i as u32 / size.x
            );
        }
    }

    #[test]
    fn the_sheets_match_their_vectors_and_have_clear_gutters() {
        let cells: Vec<_> = Symbol::ALL
            .iter()
            .map(|s| (format!("{s:?}"), s.rect()))
            .collect();
        check(
            include_bytes!("../assets/ui/symbols.png"),
            include_str!("../../../art/ui/symbols.svg"),
            UVec2::new(352, 308),
            &cells,
        );
        let cells: Vec<_> = Ribbon::ALL
            .iter()
            .map(|r| (format!("{r:?}"), r.rect()))
            .collect();
        check(
            include_bytes!("../assets/ui/commendations.png"),
            include_str!("../../../art/ui/commendations.svg"),
            UVec2::new(204, 68),
            &cells,
        );
        let cells: Vec<_> = Crest::ALL
            .iter()
            .map(|c| (format!("{c:?}"), c.rect()))
            .collect();
        check(
            include_bytes!("../assets/ui/crests.png"),
            include_str!("../../../art/ui/crests.svg"),
            UVec2::new(340, 204),
            &cells,
        );
        let cells = Crew::ALL.map(|c| (format!("{c:?}"), patch_rect(c)));
        check(
            include_bytes!("../assets/ui/crews.png"),
            include_str!("../../../art/ui/crews.svg"),
            PATCH_SHEET_SIZE.as_uvec2(),
            &cells,
        );
    }

    #[test]
    fn the_equipment_sheets_have_a_picture_in_every_cell() {
        for (png, cell, size) in [
            (
                &include_bytes!("../assets/ui/equipment.png")[..],
                Gear::SIZE,
                UVec2::new(1040, 2744),
            ),
            (
                &include_bytes!("../assets/ui/equipment-small.png")[..],
                Gear::SMALL,
                UVec2::new(272, 728),
            ),
        ] {
            let named = |g: &Gear| (format!("{g:?}"), g.rect(cell));
            check_cells(png, size, &Gear::ALL.iter().map(named).collect::<Vec<_>>());
        }
        let figures = MainWeapon::ALL.into_iter().flat_map(|main| {
            Armour::ALL.map(|a| (format!("{a:?} and {main:?}"), Figure::rect(a, main)))
        });
        check_cells(
            include_bytes!("../assets/ui/figure.png"),
            UVec2::new(1484, 1940),
            &figures.collect::<Vec<_>>(),
        );
        let heads = Helmet::ALL
            .into_iter()
            .filter_map(|h| Some((format!("{h:?}"), Head::rect(h)?)));
        check_cells(
            include_bytes!("../assets/ui/helmets.png"),
            UVec2::new(460, 84),
            &heads.collect::<Vec<_>>(),
        );
    }

    #[test]
    fn every_item_has_its_own_picture() {
        // An item looks the same in either belt slot.
        let second = |item: &Item| matches!(item, Item::Belt(Pouch::Second, _));
        let pictures: Vec<_> = Item::all()
            .filter(|item| !second(item))
            .map(Gear::from)
            .collect();
        assert_eq!(pictures, Gear::ALL);
    }

    #[test]
    fn every_named_owner_of_a_landmark_has_its_own_crest() {
        let mut seen = Vec::new();
        for site in Building::LANDMARKS {
            let owner = site.owner(sim::prototype_map::DISTRICT_OWNER);
            if let Some(crest) = Crest::of(owner) {
                seen.push((owner, crest));
            } else {
                assert_eq!(owner, sim::prototype_map::DISTRICT_OWNER);
            }
        }
        for (owner, crest) in &seen {
            assert!(seen.iter().all(|(o, c)| (o == owner) == (c == crest)));
        }
    }
}
