//! Health on the map: a row of pips over each unit in sight, or its countdown while it is down
//! (docs/design/interface/tactical-ux.md, "Health on the unit"). Presentation only.
use super::{callouts::Covered, hud::HudAssets, *};
use crate::symbols::Symbols;
use sim::{
    civilians::CIVILIAN_HP,
    soldiers::{BLEED_OUT_TURNS, Down, WAKE_TURNS},
};

const PIP: Vec2 = Vec2::new(4., 7.);
const PIPS_PER_ROW: u16 = 10;
const SPENT: Color = Color::srgb(0.2, 0.28, 0.31);
const ARMOUR: Color = Color::srgb(0.72, 0.85, 1.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    Squad,
    Enemy,
    Other,
    /// Turns left to stabilise them.
    Bleeding,
    /// Turns until they wake.
    Waking,
}

impl Row {
    fn ink(self) -> Color {
        match self {
            Row::Squad => hud::MINT,
            Row::Enemy => hud::CORAL,
            Row::Other => hud::WHITE,
            Row::Bleeding => Color::srgb(1., 0.23, 0.2),
            Row::Waking => Color::srgb(0.66, 0.72, 0.75),
        }
    }
}

/// What the pips over one person say. Redrawn only when it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Vitals {
    row: Row,
    full: u16,
    of: u16,
    symbols: Vec<(Symbol, Option<u8>)>,
    /// Armour left, and what it was at its best.
    armour: (u16, u16),
    /// Pips fire is about to take off a down unit.
    flash: u16,
}

impl Vitals {
    fn new(row: Row, full: u16, of: u16) -> Self {
        Self {
            row,
            full: full.min(of),
            of,
            symbols: vec![],
            armour: (0, 0),
            flash: 0,
        }
    }

    /// The countdown that replaces health while someone is down.
    fn down(state: Down) -> Self {
        match state {
            Down::Bleeding(n) => Self::new(Row::Bleeding, n.into(), BLEED_OUT_TURNS.into()),
            Down::Unconscious(n) => Self::new(Row::Waking, n.into(), WAKE_TURNS.into()),
            // Nobody is counting. The restraint symbol says it alone.
            Down::Restrained => Self::new(Row::Waking, 0, 0),
        }
    }
}

/// `hp` is the health on show, which trails the battle while a shot is still in the air.
fn unit_vitals(
    battle: &Battle,
    grid: &TileGrid,
    u: &sim::battle::Unit,
    hp: u16,
    most: u16,
    armour: (u16, u16),
) -> Vitals {
    let row = match u.side() {
        Side::Squad => Row::Squad,
        Side::Enemy => Row::Enemy,
        Side::Faction(_) if battle.is_lent(u.id()) => Row::Squad,
        Side::Faction(_) => Row::Other,
    };
    if hp > u.hp() {
        return Vitals {
            armour,
            ..Vitals::new(row, hp, most)
        };
    }
    let mut vitals = battle.care_deadline(grid, u.id()).map_or_else(
        || Vitals {
            armour,
            ..Vitals::new(row, hp, most)
        },
        Vitals::down,
    );
    vitals.symbols = unit_symbols(battle, u);
    // The pips already count these two down.
    vitals
        .symbols
        .retain(|(s, _)| !matches!(s, Symbol::Bleeding | Symbol::Unconscious));
    if let (Some(sim::soldiers::Down::Bleeding(raw)), Some(sim::soldiers::Down::Bleeding(shown))) =
        (u.down(), battle.care_deadline(grid, u.id()))
    {
        vitals.flash = raw.saturating_sub(shown).into();
    }
    vitals
}

/// A civilian in good health shows nothing, so a calm crowd stays easy to read.
fn civilian_vitals(c: &Civilian, grid: &TileGrid) -> Option<Vitals> {
    let burning = c.threatened_by_fire(grid);
    let mut vitals = match c.care_deadline(grid) {
        Some(state) => Vitals::down(state),
        None if c.hp() < CIVILIAN_HP || burning => Vitals::new(Row::Other, c.hp(), CIVILIAN_HP),
        None => return None,
    };
    if c.down() == Some(Down::Restrained) {
        vitals.symbols.push((Symbol::Restrained, None));
    }
    if burning {
        vitals.symbols.push((Symbol::Burning, None));
    }
    Some(vitals)
}

/// The laboratory has taught the squad to pick this out.
fn tell(symbol: Symbol) -> Vitals {
    let mut vitals = Vitals::new(Row::Other, 0, 0);
    vitals.symbols.push((symbol, None));
    vitals
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Who {
    Unit(UnitId),
    Civilian(CivilianId),
    /// Water where a Silt waits out of sight (research U5).
    Pool(GridPos),
    /// An enemy out of sight, while a Window watches a Borrowed Eyes agent.
    Glimpse(GridPos),
    /// A Borer, however many walls are in the way (research U7).
    Digger(GridPos),
    /// Somebody that a listening headset heard, wherever they stand now.
    Footstep(GridPos),
}

#[derive(Component)]
pub(super) struct Pips {
    who: Who,
    vitals: Vitals,
}

/// The most health each unit has had this mission, for the empty pips. A Window that turns
/// arrives after the start, so the starting roster is not enough.
#[derive(Default)]
pub(super) struct Most {
    generation: u64,
    hp: BTreeMap<UnitId, u16>,
    /// Armour on show, and the most there has been.
    armour: BTreeMap<UnitId, (u16, u16)>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    mut commands: Commands,
    sim: Res<BattleSim>,
    playback: Res<CombatPlayback>,
    (assets, symbols): (Res<HudAssets>, Res<Symbols>),
    covered: Covered,
    (view, cut): (Option<Res<View>>, Option<Res<crate::cutaway::Cutaway>>),
    mut most: Local<Most>,
    cameras: Query<(&Camera, &Transform), With<Camera3d>>,
    units: Query<(&UnitMarker, &Transform, &UnitFall, &Visibility)>,
    civilians: Query<(&CivilianMarker, &Transform, &UnitFall, &Visibility)>,
    mut pips: Query<(Entity, &mut Pips, &mut Node)>,
) {
    let mut wanted: BTreeMap<Who, (Option<Vitals>, Vec2)> = BTreeMap::new();
    if let (Some(battle), Ok((camera, eye)), false) =
        (sim.battle(), cameras.single(), covered.get())
    {
        if most.generation != sim.generation {
            *most = Most {
                generation: sim.generation,
                hp: default(),
                armour: default(),
            };
        }
        let start = sim.start().battle();
        for u in start.into_iter().chain([battle]).flat_map(Battle::units) {
            let hp = most.hp.entry(u.id()).or_default();
            *hp = u.hp().max(*hp);
            let (shown, best) = most.armour.entry(u.id()).or_default();
            *best = u.armour().max(*best);
            // Like the pips below it, armour waits for the shot to land.
            if !playback.awaiting_contact() {
                *shown = u.armour();
            }
        }
        let face = Face::of(eye);
        let eye = GlobalTransform::from(*eye);
        let place = |body: &Transform, fall: &UnitFall, lift: f32| {
            let lift = if fall.is_occupied() { 0.4 } else { lift };
            let head = body.translation + Vec3::Y * lift * body.scale.y;
            camera.world_to_viewport(&eye, head).ok()
        };
        for (marker, body, fall, visibility) in &units {
            // A squad agent wears a chevron or a guard's eye there already.
            let unit = battle.unit(marker.0);
            if unit.is_some_and(|u| u.carrier().is_some()) {
                continue;
            }
            let lift = if unit.is_some_and(|u| u.side() == Side::Squad) {
                0.88
            } else {
                0.74
            };
            let hp = playback.displayed_hp(marker.0, unit.map_or(0, |u| u.hp()));
            if *visibility == Visibility::Hidden || (unit.is_none() && hp == 0) {
                continue;
            }
            if let Some(at) = place(body, fall, lift) {
                let armour = most.armour.get(&marker.0).copied().unwrap_or_default();
                let most = most.hp.get(&marker.0).copied().unwrap_or(hp);
                // The killing shot has not landed yet: leave the pips as they were.
                let vitals =
                    unit.map(|u| unit_vitals(battle, sim.state().grid(), u, hp, most, armour));
                wanted.insert(Who::Unit(marker.0), (vitals, at));
            }
        }
        let grid = sim.state().grid();
        let windows = battle.window_tells(grid);
        for (marker, body, fall, visibility) in &civilians {
            let Some(c) = battle.crowd().get(marker.0) else {
                continue;
            };
            let mut vitals = (sim.state().civilian_health())
                .then(|| civilian_vitals(c, grid))
                .flatten();
            if windows.contains(&marker.0) {
                let shown = vitals.get_or_insert_with(|| Vitals::new(Row::Other, 0, 0));
                shown.symbols.push((Symbol::Window, None));
            }
            if *visibility == Visibility::Hidden || vitals.is_none() {
                continue;
            }
            let at = if c.down().is_some() {
                let carried = c.carrier().and_then(|id| {
                    units
                        .iter()
                        .find(|(m, _, _, v)| m.0 == id && **v != Visibility::Hidden)
                        .map(|(_, carrier, ..)| carrier.translation)
                });
                let badge = patient_badge(face, sim.storey(), c.pos(), carried);
                camera.world_to_viewport(&eye, face.at(badge, 0., 0.2)).ok()
            } else {
                place(body, fall, 0.74)
            };
            if let Some(at) = at {
                wanted.insert(Who::Civilian(marker.0), (vitals, at));
            }
        }
        let pools = battle.silt_pools(grid).into_iter();
        let pools = pools.map(|p| (p, Who::Pool(p), Symbol::Silt));
        let diggers = battle.borer_digs().into_iter();
        let diggers = diggers.map(|p| (p, Who::Digger(p), Symbol::Digging));
        let glimpses = battle.borrowed_eyes(grid).into_iter();
        let glimpses = glimpses.map(|p| (p, Who::Glimpse(p), Symbol::Marked));
        let steps = battle.footsteps().iter();
        let steps = steps.map(|&p| (p, Who::Footstep(p), Symbol::Footsteps));
        for (p, who, symbol) in pools.chain(diggers).chain(glimpses).chain(steps) {
            let seen = units.iter().any(|(marker, .., visibility)| {
                *visibility != Visibility::Hidden
                    && battle.unit(marker.0).is_some_and(|u| u.pos() == p)
            });
            if seen
                || view.as_ref().is_some_and(|v| !v.0.shows(p.z))
                || cut.as_ref().is_some_and(|c| c.hides(p))
            {
                continue;
            }
            if let Ok(at) = camera.world_to_viewport(&eye, sim.storey().centre(p)) {
                wanted.insert(who, (Some(tell(symbol)), at));
            }
        }
    }
    let put = |node: &mut Node, at: Vec2| {
        (node.left, node.top) = (px(at.x), px(at.y));
    };
    for (entity, mut shown, mut node) in &mut pips {
        let Some((vitals, at)) = wanted.remove(&shown.who) else {
            commands.entity(entity).despawn();
            continue;
        };
        put(&mut node, at);
        if let Some(vitals) = vitals
            && vitals != shown.vitals
        {
            commands
                .entity(entity)
                .despawn_related::<Children>()
                .with_children(|p| draw(p, &vitals, &assets, &symbols));
            shown.vitals = vitals;
        }
    }
    for (who, (vitals, at)) in wanted {
        let Some(vitals) = vitals else { continue };
        let mut node = Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(1),
            ..default()
        };
        put(&mut node, at);
        commands
            .spawn((
                Name::new("Pips"),
                node,
                UiTransform::from_translation(Val2::percent(-50., -100.)),
                GlobalZIndex(-2),
            ))
            .with_children(|p| draw(p, &vitals, &assets, &symbols))
            .insert(Pips { who, vitals });
    }
}

fn draw(p: &mut ChildSpawnerCommands, v: &Vitals, assets: &HudAssets, symbols: &Symbols) {
    let plate = |direction| Node {
        flex_direction: direction,
        align_items: AlignItems::Center,
        padding: UiRect::all(px(2)),
        column_gap: px(1),
        row_gap: px(1),
        border_radius: BorderRadius::all(px(2)),
        ..default()
    };
    let back = BackgroundColor(hud::INK.with_alpha(0.86));
    if !v.symbols.is_empty() {
        p.spawn((plate(FlexDirection::Row), back))
            .with_children(|p| {
                for &(symbol, count) in &v.symbols {
                    p.spawn(symbols.symbol(symbol, 14., hud::GOLD));
                    if let Some(n) = count {
                        p.spawn(assets.label(n.to_string(), 11., hud::GOLD, true));
                    }
                }
            });
    }
    if v.of == 0 {
        return;
    }
    let mut column = plate(FlexDirection::Column);
    column.align_items = AlignItems::FlexStart;
    p.spawn((column, back)).with_children(|p| {
        // Armour goes before health, so it sits on top. Its pips are open squares: the shape
        // tells the two rows apart without the colour.
        if v.armour.1 > 0 {
            p.spawn(Node {
                column_gap: px(1),
                ..default()
            })
            .with_children(|p| {
                for i in 0..v.armour.1.min(PIPS_PER_ROW) {
                    let left = i < v.armour.0;
                    let ink = if left { ARMOUR } else { SPENT };
                    p.spawn((
                        Node {
                            width: px(PIP.x),
                            height: px(PIP.x),
                            border: UiRect::all(px(1)),
                            ..default()
                        },
                        BorderColor::all(ink),
                    ));
                }
            });
        }
        for first in (0..v.of).step_by(usize::from(PIPS_PER_ROW)) {
            p.spawn(Node {
                column_gap: px(1),
                ..default()
            })
            .with_children(|p| {
                for i in first..v.of.min(first + PIPS_PER_ROW) {
                    let doomed = v.flash > 0 && i >= v.full.saturating_sub(v.flash) && i < v.full;
                    let ink = if doomed {
                        hud::GOLD
                    } else if i < v.full {
                        v.row.ink()
                    } else {
                        SPENT
                    };
                    p.spawn((
                        Node {
                            width: px(PIP.x),
                            height: px(PIP.y),
                            ..default()
                        },
                        BackgroundColor(ink),
                    ));
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::battle::Unit;
    use sim::grid::{MapPart, Material, TileGridBuilder};

    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }

    fn game() -> BattleSim {
        let mut b = TileGridBuilder::new(8, 1, 1);
        for x in 0..8 {
            b.place(
                at(x),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 4,
                    embedded: None,
                },
            );
        }
        let units = vec![
            Unit::new(UnitId(1), Side::Squad, at(1), 12, 9),
            Unit::new(UnitId(2), Side::Enemy, at(2), 5, 5),
            Unit::new(UnitId(3), Side::Enemy, at(7), 5, 1),
        ];
        BattleSim::new(SimState::mission(b.build(), 1, Battle::new(units), 0))
    }

    fn enemy(sim: &BattleSim, hp: Option<u16>) -> Vitals {
        let battle = sim.battle().unwrap();
        let u = battle.unit(UnitId(2)).unwrap();
        unit_vitals(
            battle,
            sim.state().grid(),
            u,
            hp.unwrap_or(u.hp()),
            5,
            (0, 0),
        )
    }

    #[test]
    fn pips_count_health_then_the_turns_until_someone_wakes() {
        let mut sim = game();
        let (unit, target) = (UnitId(1), UnitId(2));
        assert_eq!(enemy(&sim, None), Vitals::new(Row::Enemy, 5, 5));
        sim.send(Command::Subdue { unit, target });
        assert_eq!(enemy(&sim, None).row, Row::Enemy);
        assert!(enemy(&sim, None).full < 5);
        sim.send(Command::Subdue { unit, target });
        let wake = u16::from(WAKE_TURNS);
        assert_eq!(enemy(&sim, None), Vitals::new(Row::Waking, wake, wake));
        // The baton is still swinging: the pips wait for it.
        assert_eq!(enemy(&sim, Some(2)), Vitals::new(Row::Enemy, 2, 5));
    }

    #[test]
    fn armour_has_its_own_pips_and_a_body_on_the_floor_shows_none() {
        let mut sim = game();
        let (unit, target) = (UnitId(1), UnitId(2));
        let vitals = |sim: &BattleSim, hp: Option<u16>| {
            let battle = sim.battle().unwrap();
            let u = battle.unit(target).unwrap();
            unit_vitals(
                battle,
                sim.state().grid(),
                u,
                hp.unwrap_or(u.hp()),
                5,
                (2, 3),
            )
        };
        assert_eq!(vitals(&sim, None).armour, (2, 3));
        sim.send(Command::Subdue { unit, target });
        sim.send(Command::Subdue { unit, target });
        assert_eq!(vitals(&sim, Some(2)).armour, (2, 3), "still swinging");
        assert_eq!(vitals(&sim, None).armour, (0, 0));
    }

    #[test]
    fn a_restrained_body_shows_the_symbol_and_no_countdown() {
        let vitals = Vitals::down(Down::Restrained);
        assert_eq!((vitals.full, vitals.of), (0, 0));
        let bleeding = Vitals::down(Down::Bleeding(1));
        let most = u16::from(BLEED_OUT_TURNS);
        assert_eq!(
            (bleeding.row, bleeding.full, bleeding.of),
            (Row::Bleeding, 1, most)
        );
    }

    #[test]
    fn a_calm_healthy_civilian_has_no_pips() {
        let sim = game();
        let c = Civilian::new(CivilianId(1), at(4), Affiliation::Public);
        assert_eq!(civilian_vitals(&c, sim.state().grid()), None);
    }
}
