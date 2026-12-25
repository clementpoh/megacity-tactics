//! VIGIL, a cutaway through the inherited office. Each bay shares its floor and
//! walls across all stages. The campaign alone determines what is inside it.
pub(super) mod activity;
mod building;
mod damage;
mod details;
mod dig;
mod lamps;
mod rooms;
mod services;
use super::{
    CityLayer,
    geometry::*,
    hud::{OfficePage, Screen, Selection},
    texture::Finish,
};
use crate::symbols::{Crest, Mark, Symbol};
use bevy::{post_process::bloom::Bloom, prelude::*};
use sim::{
    city::Campaign,
    headquarters::{BAYS, LEVELS, Level, Order, Room, RoomStatus},
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CENTRE: Vec3 = Vec3::new(0., 0., -185.);
const IRON: Paint = Paint(Finish::Steel, 0x243b42);
const OAK: Paint = Paint(Finish::Oak, 0xbd723e);
const DARK: Paint = Paint(Finish::Oak, 0x693b2a);
const TEAL: Paint = Paint(Finish::Enamel, 0x15575a);
const TILE: Paint = Paint(Finish::Porcelain, 0x49847c);
const RED: Paint = Paint(Finish::Enamel, 0xc23723);
const LINEN: Paint = Paint(Finish::Canvas, 0xf1ddba);
const PLASTER: Paint = Paint(Finish::Concrete, 0xffebc6);
const GOLD: Paint = BRASS.tint(0xffce76);
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

// The tour follows the cutaway left to right. Only the four work orders
// have a Room in the simulation and change their fittings over time.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    Dispatch,
    Briefing,
    Caretaker,
    Project(Room),
    Infirmary,
    Evidence,
}

const PLAN: [Space; 9] = [
    Space::Dispatch,
    Space::Briefing,
    Space::Caretaker,
    Space::Project(Room::Quarters),
    Space::Infirmary,
    Space::Project(Room::Workshop),
    Space::Project(Room::Laboratory),
    Space::Evidence,
    Space::Project(Room::Containment),
];
const HOUSE_VIEWS: usize = 1 + PLAN.len();

pub(super) fn views(c: &Campaign) -> usize {
    HOUSE_VIEWS + dig::stops(c.headquarters().depth()).count()
}

const HALF_WIDTH: f32 = 8.4;
const BAY_WIDTH: f32 = HALF_WIDTH * 2. / 3.;
const EXTENT: Vec2 = Vec2::new(18., 11.4);
const MID_HEIGHT: f32 = 0.3;

fn bay_height(i: usize) -> f32 {
    if i < 3 { 3.56 } else { 3. }
}

fn bay(i: usize) -> Vec3 {
    v(
        ((i % 3) as f32 - 1.) * BAY_WIDTH,
        1.5 - 3. * (i / 3) as f32,
        0.,
    )
}

/// The picture beside a stop's caption. The first stop is the whole building.
pub(super) fn mark(c: &Campaign, index: usize) -> Mark {
    if let Some(stop) = dig::stop(c.headquarters().depth(), index) {
        return stop.mark(c);
    }
    let Some(space) = index.checked_sub(1).and_then(|i| PLAN.get(i)) else {
        return Mark::Crest(Crest::Vigil);
    };
    Mark::Symbol(match *space {
        Space::Dispatch => Symbol::DispatchRoom,
        Space::Briefing => Symbol::BriefingRoom,
        Space::Caretaker => Symbol::ArchiveRoom,
        Space::Project(room) => Symbol::room(room),
        Space::Infirmary => Symbol::InfirmaryRoom,
        Space::Evidence => Symbol::EvidenceRoom,
    })
}

// A visit opens an existing desk. No tour key orders work or advances time.
pub(super) enum Desk {
    Captives,
    Mail,
    Staff,
    Restoration,
    Lab,
    Board,
    Catalogue,
}
fn room_link(room: Room, holding: bool) -> (Desk, &'static str) {
    match room {
        Room::Quarters => (Desk::Staff, "Staff files"),
        Room::Workshop => (Desk::Restoration, "Work orders"),
        Room::Laboratory => (Desk::Lab, "Evidence"),
        Room::Containment if holding => (Desk::Captives, "Captives"),
        Room::Containment => (Desk::Catalogue, "Daybook"),
    }
}

pub(super) fn desk(c: &Campaign, index: usize) -> (String, Option<(Desk, &'static str)>) {
    if let Some(stop) = dig::stop(c.headquarters().depth(), index) {
        return stop.desk(c);
    }
    let Some(&space) = index.checked_sub(1).and_then(|i| PLAN.get(i)) else {
        return ("Headquarters".into(), None);
    };
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    let caption = match space {
        Space::Dispatch => return ("Dispatch".into(), Some((Desk::Mail, "Mail"))),
        Space::Briefing => {
            let n = c
                .districts()
                .iter()
                .filter(|d| c.incident(d.id).is_some())
                .count();
            format!(
                "Briefing room   ·   {n} district{} with active incidents",
                plural(n)
            )
        }
        Space::Caretaker => {
            let hq = c.headquarters();
            let levels = sim::headquarters::LEVELS.len();
            match hq.depth() {
                0 => "Caretaker’s office   ·   The archive lies below".into(),
                _ if hq.archive_reached() => "Caretaker’s office   ·   Archive door reached".into(),
                n => format!("Caretaker’s office   ·   {n} of {levels} levels dug"),
            }
        }
        Space::Infirmary => {
            let n = c
                .roster()
                .members()
                .iter()
                .filter(|m| m.ready_day > c.day())
                .count();
            format!("Infirmary   ·   {n} agent{} recovering", plural(n))
        }
        Space::Evidence => {
            let n = c
                .catalogue()
                .iter()
                .filter(|entry| entry.file.is_some())
                .count();
            let caption = format!("Evidence office   ·   {n} creature file{}", plural(n));
            return (caption, Some((Desk::Board, "Case board")));
        }
        Space::Project(room) => {
            let holding = !c.captives().is_empty();
            let detail = match c.headquarters().status(room, c.day()) {
                RoomStatus::Available => "Awaiting restoration".into(),
                RoomStatus::Restoring(days) if c.headquarters().wrecked(room) => {
                    format!("Repairs   ·   {} left", super::days_text(days))
                }
                RoomStatus::Restoring(days) => {
                    format!("Work in progress   ·   {} left", super::days_text(days))
                }
                RoomStatus::Sealed(r) => format!("Needs {}", r.name()),
                RoomStatus::Wrecked => "Wrecked in the raid   ·   Closed".into(),
                RoomStatus::Open if room == Room::Quarters && lost_tomas(c) => {
                    "Tomas’s bunk is empty".into()
                }
                RoomStatus::Open if holding && room == Room::Containment => {
                    let (used, places) = c.containment();
                    format!("{used} of {places} places in use")
                }
                RoomStatus::Open => "Open".into(),
            };
            return (
                format!("{}   ·   {detail}", room.name()),
                Some(room_link(room, holding)),
            );
        }
    };
    (caption, None)
}

/// Campaigns begun before ADR 0054 keep Tomas's empty bunk.
fn lost_tomas(c: &Campaign) -> bool {
    c.opening_file().is_some() && c.changed() == sim::city::Changed::Tomas
}

pub(super) fn ledger_width(size: Vec2) -> f32 {
    (size.x * 0.31).clamp(265., 372.)
}
pub(super) fn staff_width(size: Vec2, knacks: bool, margin: f32) -> f32 {
    if knacks {
        (size.x * 0.4)
            .clamp(360., 506.)
            .min((size.x - ledger_width(size) - 3. * margin).max(0.))
    } else {
        (size.x * 0.32).clamp(278., 352.)
    }
}

// Fit the nearest face, including the cornice, inside the space between the two sheets.
// A tour puts its controls below the model and frames one bay at a time.
// Dug levels extend the whole-building views downward.
pub(super) fn camera(size: Vec2, page: OfficePage, below: u8) -> Transform {
    let margin = if size.x < 985. || size.y < 625. {
        8.
    } else {
        16.
    };
    let focal = 0.5 * size.y.max(1.) / (PerspectiveProjection::default().fov * 0.5).tan();
    let extra = if below == 0 {
        0.
    } else {
        dig::LEVEL_HEIGHT * f32::from(below) + 0.4
    };
    let centre = up(MID_HEIGHT - extra * 0.5);
    let full = EXTENT + Vec2::new(0.24, 0.24 + extra);
    let (width, height, shift, origin, span) = match page {
        OfficePage::Rooms(n) => {
            let (origin, span) = if let Some(stop) = dig::stop(below, n) {
                (
                    stop.centre(),
                    Vec2::new(BAY_WIDTH + 0.18, dig::LEVEL_HEIGHT + 0.3),
                )
            } else if n == 0 || n >= HOUSE_VIEWS {
                (centre, full)
            } else {
                let h = bay_height(n - 1);
                (
                    bay(n - 1) + up(h * 0.5),
                    Vec2::new(BAY_WIDTH + 0.18, h + 0.3),
                )
            };
            (
                size.x - 2. * margin,
                size.y - 108.,
                Vec2::new(0., -42.),
                origin,
                span,
            )
        }
        _ => {
            let left = ledger_width(size) + 2. * margin;
            let right = staff_width(size, page.knacks().is_some(), margin) + 2. * margin;
            (
                size.x - left - right,
                size.y - 2. * margin,
                Vec2::new((left - right) * 0.5, 0.),
                centre,
                full,
            )
        }
    };
    // Cap the pullback when the two sheets touch at very narrow widths.
    let distance = ((span.x / width.max(1.)).max(span.y / height.max(1.)) * focal + 1.98).min(106.);
    let offset = v(-shift.x, shift.y, 0.) * (distance / focal);
    let aim = CENTRE + origin + offset;
    let tilt = if matches!(page, OfficePage::Rooms(1..)) {
        0.105
    } else {
        0.026
    };
    Transform::from_translation(aim + v(0., tilt, 1.) * distance).looking_at(aim, Vec3::Y)
}

/// How many dug levels the office view shows, counting one being dug.
pub(super) fn below(c: &Campaign) -> u8 {
    let hq = c.headquarters();
    match hq.order(c.day()) {
        Some((Order::Dig(depth), _)) => depth,
        _ => hq.depth(),
    }
}

#[derive(Component, Clone, Copy)]
pub(super) enum Layer {
    Building,
    Packed(Room),
    Wrecked(Room),
    Repairs(Room),
    Open(Room),
    Keepsake,
    /// A level below the house, counted from 1. Digging starts in the
    /// centre bay, so its earth goes first.
    Undug(u8),
    Uncut(u8),
    Digging(u8),
    Dug(u8),
    /// A bay on a dug level: empty, being built, or holding a room.
    Bay(u8, u8, Option<Room>),
    BayWork(u8, u8),
}

impl Layer {
    fn visible(self, c: &Campaign, screen: Screen) -> bool {
        let hq = c.headquarters();
        let status = |r| hq.status(r, c.day());
        let order = hq.order(c.day()).map(|(o, _)| o);
        let building =
            |d, b| matches!(order, Some(Order::Build { depth, bay, .. }) if (depth, bay) == (d, b));
        match self {
            Self::Building => screen == Screen::Office,
            Self::Packed(r) => !hq.wrecked(r) && status(r) != RoomStatus::Open,
            Self::Wrecked(r) => hq.wrecked(r),
            Self::Repairs(r) => matches!(status(r), RoomStatus::Restoring(_)),
            Self::Open(r) => status(r) == RoomStatus::Open,
            Self::Keepsake => lost_tomas(c) && status(Room::Quarters) == RoomStatus::Open,
            Self::Undug(d) => hq.depth() < d,
            Self::Uncut(d) => hq.depth() < d && order != Some(Order::Dig(d)),
            Self::Digging(d) => order == Some(Order::Dig(d)),
            Self::Dug(d) => hq.depth() >= d,
            Self::Bay(d, b, room) => hq.depth() >= d && hq.bay(d, b) == room && !building(d, b),
            Self::BayWork(d, b) => building(d, b),
        }
    }
}

// This camera also shows the streets and missions. Only remove the glow we own.
#[derive(Component)]
pub(super) struct OfficeGlow;

pub(super) fn update(
    city: Res<CityLayer>,
    selection: Res<Selection>,
    mut layers: Query<(&Layer, &mut Visibility)>,
    mut commands: Commands,
    cameras: Query<(Entity, Has<Bloom>, Has<OfficeGlow>), With<Camera3d>>,
) {
    if selection.is_changed() {
        for (camera, bloom, ours) in &cameras {
            if selection.screen == Screen::Office && !bloom {
                commands.entity(camera).insert((
                    OfficeGlow,
                    Bloom {
                        intensity: 0.085,
                        low_frequency_boost: 0.37,
                        ..Bloom::OLD_SCHOOL
                    },
                ));
            } else if selection.screen != Screen::Office && ours {
                commands.entity(camera).remove::<(OfficeGlow, Bloom)>();
            }
        }
    }
    if city.is_changed() || selection.is_changed() {
        for (&layer, mut vis) in &mut layers {
            vis.set_if_neq(if layer.visible(&city.campaign, selection.screen) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

pub(super) fn build(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    mut material: impl FnMut(Finish) -> Handle<StandardMaterial>,
    mist: Handle<StandardMaterial>,
) {
    let building = commands
        .spawn((
            ChildOf(root),
            Layer::Building,
            Transform::from_translation(CENTRE),
            Visibility::Hidden,
        ))
        .id();
    let mut mount = |at: Vec3, mut batch: Batch, layer: Option<Layer>, lighting: &[lamps::Lamp]| {
        if at != Vec3::ZERO {
            // Recess the fittings into the same shadow as the surrounding masonry.
            batch.shade_vertices(building::recess);
        }
        let mut group = commands.spawn((
            ChildOf(building),
            Transform::from_translation(at),
            Visibility::Inherited,
        ));
        if let Some(layer) = layer {
            group.insert((layer, Visibility::Hidden));
        }
        group.with_children(|p| {
            for (finish, mesh) in batch.surfaces() {
                p.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material(finish))));
            }
            for light in lighting {
                p.spawn(light.bundle());
            }
        });
        group.id()
    };
    mount(Vec3::ZERO, building::frame(), None, &[]);
    let mut fittings = Vec::new();
    for (i, space) in PLAN.into_iter().enumerate() {
        let p = bay(i);
        mount(p, building::interior(i), None, &[]);
        let group = match space {
            Space::Dispatch => mount(p, rooms::dispatch(), None, lamps::DISPATCH),
            Space::Briefing => mount(p, services::briefing(), None, lamps::BRIEFING),
            Space::Caretaker => mount(p, rooms::caretaker(), None, lamps::CARETAKER),
            Space::Infirmary => mount(p, services::infirmary(), None, lamps::INFIRMARY),
            Space::Evidence => mount(p, services::evidence(), None, lamps::EVIDENCE),
            Space::Project(room) => {
                mount(p, building::packed(i), Some(Layer::Packed(room)), &[]);
                mount(
                    p,
                    damage::wrecked(room),
                    Some(Layer::Wrecked(room)),
                    lamps::WRECKED,
                );
                mount(
                    p,
                    building::repairs(),
                    Some(Layer::Repairs(room)),
                    lamps::WORK,
                );
                if room == Room::Quarters {
                    mount(p, rooms::keepsake(), Some(Layer::Keepsake), &[]);
                }
                mount(
                    p,
                    rooms::furnish(room),
                    Some(Layer::Open(room)),
                    lamps::restored(room),
                )
            }
        };
        fittings.push((space, group));
    }
    mount(Vec3::ZERO, dig::ground(), None, &[]);
    for (depth, level) in (1..).zip(LEVELS) {
        mount(
            Vec3::ZERO,
            dig::fill(depth, false),
            Some(Layer::Undug(depth)),
            &[],
        );
        mount(
            Vec3::ZERO,
            dig::fill(depth, true),
            Some(Layer::Uncut(depth)),
            &[],
        );
        mount(
            dig::bay(depth, 1),
            dig::digging(),
            Some(Layer::Digging(depth)),
            lamps::WORK,
        );
        for b in 0..BAYS {
            let p = dig::bay(depth, b);
            mount(p, dig::shell(level), Some(Layer::Dug(depth)), lamps::DUG);
            match level {
                Level::Bays => {
                    mount(p, dig::empty(), Some(Layer::Bay(depth, b, None)), &[]);
                    mount(
                        p,
                        building::repairs(),
                        Some(Layer::BayWork(depth, b)),
                        lamps::WORK,
                    );
                    for room in Room::ALL {
                        let group = mount(
                            p,
                            rooms::furnish(room),
                            Some(Layer::Bay(depth, b, Some(room))),
                            lamps::restored(room),
                        );
                        fittings.push((Space::Project(room), group));
                    }
                }
                Level::RecordsStack => {
                    mount(p, dig::records(), Some(Layer::Dug(depth)), &[]);
                }
                Level::Archive if b == 1 => {
                    mount(
                        p,
                        rooms::archive_door(),
                        Some(Layer::Dug(depth)),
                        lamps::ARCHIVE,
                    );
                }
                Level::Archive => {}
            }
        }
    }
    // Moving parts inherit the same visibility as the fixture they belong to.
    activity::install(commands, meshes, material(Finish::Enamel), mist, &fittings);
}

// Raised roundels face the front of the cutaway.
fn round(m: &mut Batch, p: Vec3, r: f32, paint: Paint) {
    let point = |i: usize| {
        let a = i as f32 * TAU / 32.;
        p + v(a.cos(), a.sin(), 0.) * r
    };
    for i in 0..32 {
        m.quad([p, point(i), point(i + 1), p], paint);
    }
}
fn pendant(m: &mut Batch, x: f32, y: f32, paint: Paint) {
    let p = v(x, y, -0.16);
    m.disk(p, 0.022, 2.88 - y, BRASS);
    m.drum(p, 0.24, 0.068, 0.16, 16, paint);
    m.disk(p - up(0.03), 0.235, 0.036, GOLD);
    m.drum(p - up(0.104), 0.072, 0.156, 0.076, 12, LIGHT);
}
fn crate_box(m: &mut Batch, p: Vec3, w: f32) {
    m.block(p + up(0.32), v(w, 0.62, 0.7), 0., OAK);
    for sign in [-1., 1.] {
        m.block(
            p + v(0., 0.32 + 0.26 * sign, 0.37),
            v(w, 0.075, 0.07),
            0.,
            DARK,
        );
        m.block(
            p + v((w * 0.5 - 0.06) * sign, 0.32, 0.375),
            v(0.09, 0.6, 0.08),
            0.,
            DARK,
        );
    }
    m.beam(
        p + v(-w * 0.42, 0.08, 0.39),
        p + v(w * 0.42, 0.56, 0.39),
        0.08,
        DARK,
    );
    m.block(
        p + v(w * 0.23, 0.24, 0.373),
        v(0.18, 0.14, 0.036),
        0.,
        IVORY,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaving_headquarters_removes_only_the_glow_added_by_the_office() {
        let mut app = App::new();
        app.insert_resource(CityLayer::prototype())
            .init_resource::<Selection>()
            .add_systems(Update, update);
        let shared = app.world_mut().spawn(Camera3d::default()).id();
        let already_lit = app
            .world_mut()
            .spawn((Camera3d::default(), Bloom::NATURAL))
            .id();

        app.world_mut().resource_mut::<Selection>().screen = Screen::Office;
        app.update();
        assert!(app.world().entity(shared).contains::<Bloom>());
        assert!(!app.world().entity(already_lit).contains::<OfficeGlow>());

        app.world_mut().resource_mut::<Selection>().screen = Screen::Map;
        app.update();
        assert!(!app.world().entity(shared).contains::<Bloom>());
        assert!(!app.world().entity(shared).contains::<OfficeGlow>());
        assert!(app.world().entity(already_lit).contains::<Bloom>());
    }

    #[test]
    fn work_order_changes_the_furniture_only_when_the_crew_finishes() {
        let (mut c, _) = Campaign::prototype();
        let room = Room::Quarters;
        let visible = |c: &Campaign| {
            [
                Layer::Packed(room),
                Layer::Repairs(room),
                Layer::Open(room),
                Layer::Keepsake,
            ]
            .map(|layer| layer.visible(c, Screen::Office))
        };
        assert_eq!(visible(&c), [true, false, false, false]);
        c.restore(room).unwrap();
        assert_eq!(visible(&c), [true, true, false, false]);
        c.wait().unwrap();
        assert_eq!(visible(&c), [false, false, true, false]);
        assert!(!desk(&c, 4).0.contains("Tomas"));
        assert!(!Layer::Building.visible(&c, Screen::Map));

        let mut opening = Campaign::opening_without_tomas(sim::city::PROTOTYPE_SEED);
        let plan = opening.mission().unwrap();
        let mut state = opening.start_operation(plan);
        let withdraw = sim::battle::Command::Abandon {
            unit: sim::turn::UnitId(1),
        };
        sim::replay::apply(&mut state, &sim::replay::Command::Battle(withdraw)).unwrap();
        opening
            .debrief(&sim::results::mission_report(&state, plan.context))
            .unwrap();
        opening.restore(room).unwrap();
        assert_eq!(visible(&opening), [true, true, false, false]);
        opening.wait().unwrap();
        assert_eq!(visible(&opening), [false, false, true, true]);
        assert!(desk(&opening, 4).0.contains("Tomas"));
    }

    #[test]
    fn raid_damage_stays_visible_until_repairs_finish() {
        use sim::{projects::Project, soldiers::Service};
        let (mut c, _) = Campaign::prototype();
        let room = Room::Workshop;
        c.restore(Room::Quarters).unwrap();
        c.wait().unwrap();
        c.restore(room).unwrap();
        for _ in 0..60 {
            if c.raid_today().is_some() {
                break;
            }
            for project in [Project::GunPattern, Project::PlatePattern] {
                if c.can_research(project).is_ok() {
                    c.research(project).unwrap();
                    break;
                }
            }
            c.wait().unwrap();
        }
        let plan = c.launch(sim::heat::DistrictId(0)).unwrap();
        assert!(plan.raid.is_some());
        let mut report = sim::results::mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(sim::battle::Outcome::SquadWon);
        report.field = None;
        report.soldiers = plan
            .lineup
            .unwrap()
            .members()
            .map(|agent| Service::returned(agent, 0, false))
            .collect();
        report.raid = Some(sim::office::Aftermath {
            wrecked: vec![room],
            ..Default::default()
        });
        c.debrief(&report).unwrap();

        let visible = |c: &Campaign| {
            [
                Layer::Packed(room),
                Layer::Wrecked(room),
                Layer::Repairs(room),
                Layer::Open(room),
            ]
            .map(|layer| layer.visible(c, Screen::Office))
        };
        assert_eq!(visible(&c), [false, true, false, false]);
        assert!(desk(&c, 6).0.contains("Wrecked in the raid"));
        c.restore(room).unwrap();
        assert_eq!(visible(&c), [false, true, true, false]);
        assert!(desk(&c, 6).0.contains("Repairs   ·   1 day left"));
        c.wait().unwrap();
        assert_eq!(visible(&c), [false, false, false, true]);
        assert!(desk(&c, 6).0.ends_with("Open"));
    }

    #[test]
    fn the_dig_appears_below_the_house_as_the_crew_works() {
        let (mut c, _) = Campaign::prototype();
        let shown = |c: &Campaign, layer: Layer| layer.visible(c, Screen::Office);
        let afford = |c: &mut Campaign, price: i32| {
            while c.funding() < price {
                c.wait().unwrap();
            }
        };
        let finish = |c: &mut Campaign| {
            while c.headquarters().busy() {
                c.wait().unwrap();
            }
        };
        assert!(shown(&c, Layer::Undug(1)) && !shown(&c, Layer::Dug(1)));
        assert_eq!(below(&c), 0);
        assert_eq!(views(&c), 10);
        assert!(desk(&c, 3).0.contains("The archive lies below"));

        afford(&mut c, Order::Dig(1).price());
        c.dig().unwrap();
        assert!(shown(&c, Layer::Digging(1)) && !shown(&c, Layer::Uncut(1)));
        assert!(shown(&c, Layer::Undug(1)), "the side bays wait for the dig");
        assert_eq!(below(&c), 1, "the camera shows the level being dug");
        assert_eq!(views(&c), 10, "only completed levels can be toured");
        finish(&mut c);
        assert_eq!(views(&c), 13);
        for bay in 1..=3 {
            let (title, link) = desk(&c, 9 + bay);
            assert_eq!(title, format!("Level 1   ·   Bay {bay}   ·   Empty"));
            assert!(link.is_none());
            assert_eq!(mark(&c, 9 + bay), Mark::Crest(Crest::Vigil));
        }
        assert!(shown(&c, Layer::Dug(1)) && !shown(&c, Layer::Digging(1)));
        assert!(!shown(&c, Layer::Undug(1)));
        assert!(shown(&c, Layer::Bay(1, 0, None)) && shown(&c, Layer::Undug(2)));

        let room = Room::Quarters;
        afford(&mut c, room.price());
        c.restore(room).unwrap();
        finish(&mut c);
        afford(&mut c, room.price());
        c.build(1, room).unwrap();
        assert!(shown(&c, Layer::BayWork(1, 0)) && !shown(&c, Layer::Bay(1, 0, None)));
        let (title, link) = desk(&c, 10);
        assert!(title.contains("Building Quarters") && title.ends_with("left"));
        assert!(link.is_none());
        assert_eq!(mark(&c, 10), Mark::Symbol(Symbol::room(room)));
        finish(&mut c);
        assert!(matches!(desk(&c, 10).1, Some((Desk::Staff, _))));
        assert!(shown(&c, Layer::Bay(1, 0, Some(room))));
        assert!(!shown(&c, Layer::Bay(1, 0, Some(Room::Workshop))));
        assert!(shown(&c, Layer::Bay(1, 1, None)));
        assert!(desk(&c, 3).0.contains("1 of 4 levels dug"));

        for (depth, count) in [(2, 14), (3, 17), (4, 18)] {
            afford(&mut c, Order::Dig(depth).price());
            c.dig().unwrap();
            assert!(!desk(&c, 17).0.contains("Archive"));
            finish(&mut c);
            assert_eq!(views(&c), count);
        }
        for (index, name) in [(13, "Founding records stack"), (17, "Seal intact")] {
            let (title, link) = desk(&c, index);
            assert!(title.contains(name) && link.is_none());
        }
        for (index, (level, col)) in (10..).zip([
            (1, 0),
            (1, 1),
            (1, 2),
            (2, 1),
            (3, 0),
            (3, 1),
            (3, 2),
            (4, 1),
        ]) {
            let size = Vec2::new(800., 600.);
            let view = camera(size, OfficePage::Rooms(index), below(&c))
                .to_matrix()
                .inverse();
            let centre = CENTRE + dig::bay(level, col) + up(dig::LEVEL_HEIGHT * 0.5);
            let p = view.transform_point3(centre);
            let focal = size.y * 0.5 / (PerspectiveProjection::default().fov * 0.5).tan();
            assert!(p.x.abs() < 0.001);
            assert!((p.y * focal / p.z + 42.).abs() < 1., "stop {index}");
        }
    }

    #[test]
    fn the_centre_rooms_follow_the_live_campaign() {
        use sim::soldiers::{RECOVERY_DAYS, Service};
        let mut districts = sim::city::prototype_districts();
        districts.truncate(1);
        let (mut c, _) = Campaign::new(districts, sim::city::PROTOTYPE_SEED);
        assert_eq!(
            desk(&c, 2).0,
            "Briefing room   ·   1 district with active incidents"
        );
        let plan = c.launch(c.districts()[0].id).unwrap();
        let mut report = sim::results::mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(sim::battle::Outcome::SquadWon);
        report.field = None;
        report.soldiers = plan
            .lineup
            .unwrap()
            .members()
            .enumerate()
            .map(|(i, s)| Service::returned(s, 0, i == 0))
            .collect();
        c.debrief(&report).unwrap();
        assert_eq!(desk(&c, 5).0, "Infirmary   ·   1 agent recovering");
        for _ in 0..RECOVERY_DAYS {
            c.wait().unwrap();
        }
        assert_eq!(desk(&c, 5).0, "Infirmary   ·   0 agents recovering");
    }

    #[test]
    fn each_floor_divides_the_original_span_into_equal_thirds() {
        for floor in 0..3 {
            let [left, centre, right] = [0, 1, 2].map(|col| bay(floor * 3 + col).x);
            let edges = [-8.4, (left + centre) / 2., (centre + right) / 2., 8.4];
            for pair in edges.windows(2) {
                assert!((pair[1] - pair[0] - 5.6).abs() < 0.001);
            }
        }
    }

    #[test]
    fn cutaway_clears_staff_panels_and_tour_controls() {
        // Only the canvas backdrop and ground continue off-screen.
        let points = |batch: Batch, at: Vec3| {
            let mut found = Vec::new();
            for (finish, mesh) in batch.surfaces() {
                if finish != Finish::Canvas {
                    let positions = mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap();
                    found.extend(positions.iter().map(|&p| at + Vec3::from(p)));
                }
            }
            found
        };
        let house = points(building::frame(), Vec3::ZERO);
        let vertices = &house;
        let low = vertices.iter().copied().fold(Vec3::MAX, Vec3::min);
        let high = vertices.iter().copied().fold(Vec3::MIN, Vec3::max);
        let ratio = (high.x - low.x) / (high.y - low.y);
        // The restored study spans roughly 1050 by 664 pixels from eaves to feet.
        assert!((1.54..1.62).contains(&ratio), "cutaway proportions {ratio}");
        let mut dug = house.clone();
        for (depth, level) in (1..).zip(LEVELS) {
            for b in 0..BAYS {
                dug.extend(points(dig::shell(level), dig::bay(depth, b)));
            }
        }
        for (below, vertices) in [(0, &house), (4, &dug)] {
            for (w, h) in [
                (800., 600.),
                (960., 540.),
                (1024., 768.),
                (1280., 720.),
                (1440., 810.),
                (1920., 1080.),
            ] {
                let size = Vec2::new(w, h);
                let margin = if w < 985. { 8. } else { 16. };
                for page in [
                    OfficePage::Roster,
                    OfficePage::Knacks,
                    OfficePage::Fieldwork,
                    OfficePage::Rooms(0),
                ] {
                    let view = camera(size, page, below).to_matrix().inverse();
                    let focal = h * 0.5 / (PerspectiveProjection::default().fov * 0.5).tan();
                    let (left, right, bottom) = if page == OfficePage::Rooms(0) {
                        (margin, w - margin, h - 84.)
                    } else {
                        (
                            ledger_width(size) + margin,
                            w - staff_width(size, page.knacks().is_some(), margin) - margin,
                            h,
                        )
                    };
                    for &vertex in vertices {
                        let p = view.transform_point3(CENTRE + vertex);
                        let px = w * 0.5 - p.x * focal / p.z;
                        let py = h * 0.5 + p.y * focal / p.z;
                        assert!(
                            (left..right).contains(&px),
                            "{w}x{h} at {px}, expected {left} to {right}"
                        );
                        assert!(
                            (0.0..bottom).contains(&py),
                            "{w}x{h} at {py}, expected above {bottom}"
                        );
                    }
                }
            }
        }
    }
}
