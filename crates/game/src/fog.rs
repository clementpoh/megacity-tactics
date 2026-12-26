//! Fog of war on the battle map (ADR 0013): what the player sees of the map.
//!
//! The squad's view comes from the sim (`sim::fog::squad_view`). The game keeps a memory of
//! every cell the squad has seen, so terrain stays drawn once seen. This is presentation
//! state only: it never changes the battle, and it can be rebuilt from the replay.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use sim::battle::{Battle, Side};
use sim::fog::{overlooked, squad_view};
use sim::grid::GridPos;

use crate::battle_view::{BattleSim, CivilianMarker, UnitMarker};
use crate::models::fall::UnitFall;
use crate::models::motion::WalkMotion;
use crate::utilities::UtilityEffect;

/// What the player is shown of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogLook {
    /// In view now: everything on the cell is drawn, units and civilians included.
    Visible,
    /// Seen before, not now: terrain and surfaces are drawn as last seen; no units.
    Remembered,
    /// Never seen: nothing is drawn on the cell.
    Unseen,
}

/// Someone who died on the map.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub(crate) enum Body {
    Unit(u16),
    Civilian(u16),
}

/// Store only what the player saw, independent of live simulation data.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Observation {
    cell: (u16, u16, u8),
    layers: Vec<(crate::Layer, crate::Look)>,
    hp: Option<u16>,
    #[serde(default)]
    detail: crate::city::fittings::Detail,
    /// Gear on the floor, by its fixed name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    gear: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bodies: Vec<Body>,
}

/// Every cell the squad has ever seen.
#[derive(Resource, Clone, Debug, Default, Eq)]
pub struct FogMemory {
    // Keep this with the explored cells. Installing a save replaces both,
    // even if the city preview already had a different battle generation.
    generation: Option<u64>,
    revision: Option<u64>,
    seen: BTreeSet<GridPos>,
    terrain: BTreeMap<GridPos, Observation>,
    // Share this frame's sight with terrain, tint and transient effects.
    pub(crate) visible: BTreeSet<GridPos>,
    /// Cells with a Silt that a thermal visor misses. They are drawn like any other floor in
    /// view, because a dark tile there would give the Silt away.
    overlooked: BTreeSet<GridPos>,
}

// Restarting or loading creates a different session. The player's
// knowledge is the same whenever both sets of cells agree.
impl PartialEq for FogMemory {
    fn eq(&self, other: &Self) -> bool {
        self.seen == other.seen && self.visible == other.visible && self.terrain == other.terrain
    }
}
impl FogMemory {
    /// Add the cells in view now to the memory. The memory only grows.
    pub fn update(&mut self, view: &BTreeSet<GridPos>) {
        self.seen.extend(view.iter().copied());
    }

    pub(crate) fn revision(&self) -> Option<u64> {
        self.revision
    }

    pub(crate) fn snapshot(&self) -> Vec<Observation> {
        self.terrain.values().cloned().collect()
    }

    pub(crate) fn restore(observations: Vec<Observation>) -> Self {
        let mut memory = Self::default();
        for observation in observations {
            let (x, y, z) = observation.cell;
            let p = GridPos { x, y, z };
            memory.seen.insert(p);
            memory.terrain.insert(p, observation);
        }
        memory
    }

    fn remember(&mut self, grid: &sim::grid::TileGrid, battle: &Battle, p: GridPos) {
        let units = battle.fallen().iter().filter(|u| u.cells().any(|c| c == p));
        let people = battle.crowd().dead().iter().filter(|c| c.pos() == p);
        let gear = battle.dropped().iter().filter(|d| d.at == p);
        self.seen.insert(p);
        self.terrain.insert(
            p,
            Observation {
                cell: (p.x, p.y, p.z),
                layers: crate::cell_looks(grid, p),
                detail: crate::city::fittings::Detail::observe(grid, p),
                hp: grid.get(p).map(|part| part.hp),
                gear: gear.map(|d| d.item.key().to_owned()).collect(),
                bodies: units
                    .map(|u| Body::Unit(u.id().0))
                    .chain(people.map(|c| Body::Civilian(c.id().0)))
                    .collect(),
            },
        );
    }

    pub(crate) fn recover(&mut self, state: &sim::replay::SimState, known: &BTreeSet<GridPos>) {
        if let Some(battle) = state.battle() {
            for &p in squad_view(state.grid(), battle).intersection(known) {
                self.remember(state.grid(), battle, p);
            }
        }
    }

    /// Gear on the floor as last seen. Out of sight it stays drawn, like the terrain.
    pub(crate) fn gear(&self) -> impl Iterator<Item = (GridPos, sim::equipment::Item)> {
        self.terrain.iter().flat_map(|(&p, seen)| {
            let items = seen.gear.iter();
            items.filter_map(move |key| Some((p, sim::equipment::Item::from_key(key)?)))
        })
    }

    /// Every body the player has seen.
    fn bodies(&self) -> BTreeSet<Body> {
        let cells = self.terrain.values();
        cells.flat_map(|o| o.bodies.iter().copied()).collect()
    }

    pub(crate) fn detail(&self, p: GridPos) -> Option<crate::city::fittings::Detail> {
        self.terrain.get(&p).map(|o| o.detail)
    }
    pub(crate) fn layers(&self, p: GridPos) -> Option<&[(crate::Layer, crate::Look)]> {
        self.terrain.get(&p).map(|o| o.layers.as_slice())
    }

    pub(crate) fn remembered_hp(&self, p: GridPos) -> Option<u16> {
        self.terrain.get(&p)?.hp
    }

    pub(crate) fn refresh(&mut self, sim: &BattleSim) {
        if self.generation.is_some_and(|old| old != sim.generation()) {
            *self = Self::default();
        }
        // The squad knows its own office before the raid begins.
        if self.generation != Some(sim.generation())
            && let Some(battle) = sim.start().battle().filter(|b| b.raid().is_some())
        {
            let grid = sim.start().grid();
            for (cell, _) in grid.iter() {
                self.remember(grid, battle, cell);
            }
        }
        self.generation = Some(sim.generation());
        if self.revision.replace(sim.version()) == Some(sim.version()) {
            return;
        }
        let Some(battle) = sim.battle() else { return };
        let grid = sim.state().grid();
        let visible = squad_view(grid, battle);
        self.overlooked = overlooked(grid, battle);
        for &cell in visible.union(&self.overlooked.clone()) {
            self.remember(grid, battle, cell);
        }
        self.visible = visible;
    }

    pub(crate) fn nearest_deck(&self, ceiling: u8, focus: Vec2) -> Option<GridPos> {
        // A sight cone can include empty air. Frame only previously observed
        // parts, preferring the selected deck, then the nearest deck below it.
        let distance = |p: GridPos| {
            Vec2::new(f32::from(p.x) + 0.5, f32::from(p.y) + 0.5).distance_squared(focus)
        };
        self.terrain
            .iter()
            .filter(|(p, o)| {
                p.z <= ceiling && o.layers.iter().any(|(l, _)| *l == crate::Layer::Part)
            })
            .map(|(&p, _)| p)
            .min_by(|a, b| {
                b.z.cmp(&a.z)
                    .then_with(|| distance(*a).total_cmp(&distance(*b)))
            })
    }

    pub fn knows(&self, p: GridPos) -> bool {
        self.seen.contains(&p)
    }

    /// How the ground at `p` is drawn. Who stands on it goes by `visible` alone.
    fn ground(&self, p: GridPos) -> FogLook {
        if self.overlooked.contains(&p) {
            FogLook::Visible
        } else {
            fog_look(self, &self.visible, p)
        }
    }
}

/// The look of cell `p`, given the memory and the cells in view now.
pub fn fog_look(memory: &FogMemory, view: &BTreeSet<GridPos>, p: GridPos) -> FogLook {
    if view.contains(&p) {
        FogLook::Visible
    } else if memory.knows(p) {
        FogLook::Remembered
    } else {
        FogLook::Unseen
    }
}

/// Units and civilians are drawn only on visible cells.
pub fn shows_units(look: FogLook) -> bool {
    look == FogLook::Visible
}

/// Whether the marker of a unit on `p` is drawn: squad units always are (they see their own
/// cells), and anything else only on a visible cell. Enemies out of the squad's view are
/// hidden rather than drawn in the dark.
pub fn marker_shown(look: FogLook, is_squad: bool) -> bool {
    is_squad || shows_units(look)
}

/// Apply fog of war to the enemy and civilian markers (ADR 0013). Recomputes the squad's
/// view when the battle changes, grows the memory with it, then shows or hides each marker
/// by `marker_shown`. Squad markers are never hidden. Presentation only: nothing here
/// changes the battle.
type FogUnits<'w, 's> = Query<
    'w,
    's,
    (
        &'static UnitMarker,
        &'static mut Visibility,
        Option<&'static WalkMotion>,
        Option<&'static UnitFall>,
    ),
    Without<CivilianMarker>,
>;

pub fn apply_fog(
    sim: Res<BattleSim>,
    view: Option<Res<crate::View>>,
    mut memory: ResMut<FogMemory>,
    playback: Option<Res<crate::models::motion::CombatPlayback>>,
    mut units: FogUnits,
    mut civilians: Query<
        (&CivilianMarker, &mut Visibility, Option<&WalkMotion>),
        Without<UnitMarker>,
    >,
) {
    let Some(battle) = sim.battle() else { return };
    if !sim.waiting_for_impact(playback.as_deref()) {
        memory.refresh(&sim);
    }
    let bodies = memory.bodies();
    let squad = &memory.visible;
    let shown = |position: GridPos,
                 is_squad,
                 motion: Option<&WalkMotion>,
                 footprint: sim::battle::Footprint| {
        let cell_shown = |p: GridPos| {
            footprint.cells(p).any(|cell| {
                shown_with_level(
                    on_viewed_level(&view, cell),
                    fog_look(&memory, squad, cell),
                    is_squad,
                )
            })
        };
        // A model can still be on an earlier segment when the battle already has it at
        // its destination. Don't draw any part of that walk across a hidden cell.
        cell_shown(position)
            && motion.and_then(WalkMotion::segment).is_none_or(|segment| {
                // The camera follows a descending agent to the lower floor.
                // Keep that agent visible through the cut, without relaxing
                // either visibility check for enemies or bystanders.
                (is_squad && segment[0].z > segment[1].z && cell_shown(segment[1]))
                    || segment.into_iter().all(cell_shown)
            })
    };
    // A body stays where the player last saw it.
    let seen_body = |body, at| {
        let dead = match body {
            Body::Unit(id) => battle.body(sim::turn::UnitId(id)).is_some(),
            Body::Civilian(id) => battle.crowd().dead().iter().any(|c| c.id().0 == id),
        };
        dead && bodies.contains(&body) && on_viewed_level(&view, at)
    };
    for (marker, mut visibility, motion, fallen) in &mut units {
        let is_squad = battle.unit(marker.0).map_or_else(
            || fallen.is_some_and(|fall| fall.squad),
            |u| u.side() == Side::Squad,
        );
        set_visibility(
            &mut visibility,
            seen_body(Body::Unit(marker.0.0), marker.1)
                || shown(
                    marker.1,
                    is_squad,
                    motion,
                    battle
                        .unit(marker.0)
                        .or_else(|| sim.start().battle()?.unit(marker.0))
                        .map(|u| u.footprint())
                        .unwrap_or_default(),
                ),
        );
    }
    for (marker, mut visibility, motion) in &mut civilians {
        set_visibility(
            &mut visibility,
            seen_body(Body::Civilian(marker.0.0), marker.1)
                || shown(marker.1, false, motion, sim::battle::Footprint::Single),
        );
    }
}

fn set_visibility(visibility: &mut Visibility, shown: bool) {
    let want = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *visibility != want {
        *visibility = want;
    }
}

/// Whether `p` is on a level the player is viewing. With no view resource, everything is.
fn on_viewed_level(view: &Option<Res<crate::View>>, p: GridPos) -> bool {
    view.as_ref().is_none_or(|v| v.0.shows(p.z))
}

/// Whether an entity with a level is shown: its level must be in view (the level rule,
/// `view::LevelView`) and fog must allow it (`marker_shown`). Both systems write the same
/// `Visibility`, so the result is combined here rather than let one overwrite the other.
pub fn shown_with_level(on_viewed_level: bool, look: FogLook, is_squad: bool) -> bool {
    on_viewed_level && marker_shown(look, is_squad)
}

/// How strongly a cell is shaded grey, from 0 (clear) to 1 (solid). Remembered ground is
/// tinted so it reads as "seen before, not now"; ground in view is clear; unseen ground is
/// hidden, so it needs no tint (ADR 0013, presentation). One number to tune in play.
pub fn fog_tint(look: FogLook) -> f32 {
    match look {
        FogLook::Visible | FogLook::Unseen => 0.0,
        FogLook::Remembered => FOG_TINT_STRENGTH,
    }
}

/// How dark a remembered cell is drawn, as a translucent grey over the terrain.
pub const FOG_TINT_STRENGTH: f32 = 0.5;

/// Whether a map cell's terrain is drawn (ADR 0013): visible and remembered cells keep
/// their terrain, so the map stays readable; only cells never seen are hidden.
pub fn terrain_shown(look: FogLook) -> bool {
    look != FogLook::Unseen
}

/// A grey plate laid over a cell the squad has seen but cannot see now (ADR 0013). The plate is
/// a child of its cell, so the cell's visibility hides it with the terrain.
#[derive(Component)]
pub struct FogTint;

/// The grey plate's material: a translucent dark grey, so the terrain shows through faintly.
pub fn tint_colour() -> Color {
    Color::srgba(0.35, 0.38, 0.42, FOG_TINT_STRENGTH)
}

/// Lay a grey plate over each remembered cell and clear it from every other cell. A cell gets
/// one plate, created the first time it is needed and then shown or hidden, so nothing is
/// rebuilt each frame. Runs after `apply_fog`, which updates the memory.
pub fn apply_fog_tint(
    mut commands: Commands,
    sim: Res<BattleSim>,
    memory: Res<FogMemory>,
    cells: Query<(Entity, &crate::CellPos, Option<&Children>), Without<UtilityEffect>>,
    mut plates: Query<&mut Visibility, With<FogTint>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut shared: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
) {
    if sim.battle().is_none() {
        return;
    }
    let (mesh, material) = shared
        .get_or_insert_with(|| {
            (
                meshes.add(Cuboid::new(
                    crate::TILE * 0.98,
                    crate::TILE * 0.02,
                    crate::TILE * 0.98,
                )),
                materials.add(StandardMaterial {
                    base_color: tint_colour(),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    ..default()
                }),
            )
        })
        .clone();
    for (cell, pos, children) in &cells {
        let tinted = fog_tint(memory.ground(pos.0)) > 0.0;
        let existing = children
            .into_iter()
            .flatten()
            .copied()
            .find(|child| plates.contains(*child));
        match existing {
            Some(plate) => {
                if let Ok(mut visibility) = plates.get_mut(plate) {
                    let want = if tinted {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                    if *visibility != want {
                        *visibility = want;
                    }
                }
            }
            None if tinted => {
                // The plate sits just above the top of the terrain model.
                let plate = commands
                    .spawn((
                        FogTint,
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_xyz(0.0, crate::TILE * 0.55, 0.0),
                        Visibility::Inherited,
                    ))
                    .id();
                commands.entity(cell).add_child(plate);
            }
            None => {}
        }
    }
}

/// Hide the map cells the squad has never seen, and show the rest (ADR 0013). Terrain that
/// has been seen stays drawn. Combined with the level rule like the markers are, so the
/// two systems never overwrite each other. Run after `apply_fog`, which updates the memory.
pub fn apply_terrain_fog(
    cut: Option<Res<crate::cutaway::Cutaway>>,
    sim: Res<BattleSim>,
    view: Option<Res<crate::View>>,
    memory: Res<FogMemory>,
    mut cells: Query<(&crate::CellPos, &mut Visibility, Has<UtilityEffect>)>,
    mut atmosphere: Query<(&crate::CellPos, &mut crate::atmosphere::AmbientCell)>,
) {
    if sim.battle().is_none() {
        return;
    }
    for (cell, mut ambient) in &mut atmosphere {
        ambient.live = memory.ground(cell.0) == FogLook::Visible;
    }
    for (cell, mut visibility, utility) in &mut cells {
        let look = memory.ground(cell.0);
        let visible = if utility {
            look == FogLook::Visible
        } else {
            terrain_shown(look)
        };
        let shown = on_viewed_level(&view, cell.0)
            && visible
            && !cut.as_ref().is_some_and(|c| c.hides(cell.0));
        set_visibility(&mut visibility, shown);
    }
}

#[cfg(test)]
mod left_behind {
    use super::*;
    use sim::{
        battle::{Command, Unit},
        equipment::{Item, Loadout, MainWeapon},
        fog::Facing,
        grid::{MapPart, Material, PartKind, TileGridBuilder},
        replay::SimState,
        turn::UnitId,
    };

    #[test]
    fn bodies_and_dropped_gear_stay_where_they_were_last_seen() {
        let at = |x| GridPos { x, y: 0, z: 0 };
        let mut map = TileGridBuilder::new(7, 1, 1);
        for x in 0..7 {
            let floor = MapPart {
                kind: PartKind::Floor,
                material: Material::Concrete,
                hp: 20,
                owner: None,
                value: 0,
                embedded: None,
            };
            map.place(at(x), floor);
        }
        let enemy = |id, x| {
            Unit::with_facing(UnitId(id), Side::Enemy, at(x), 4, 1, Facing::West)
                .with_weapon(sim::ranged::MARKSMAN_RIFLE)
        };
        let agent = Unit::with_facing(UnitId(1), Side::Squad, at(3), 10, 9, Facing::East)
            .with_loadout(Loadout::default());
        let battle = Battle::new(vec![agent, enemy(2, 4), enemy(3, 0)]).with_salvage();
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let mut memory = FogMemory::default();
        let strike = |target| Command::Attack {
            unit: UnitId(1),
            target: UnitId(target),
        };
        sim.send(strike(2));
        // Not seen yet, so nothing gives the death away.
        assert!(memory.gear().next().is_none() && memory.bodies().is_empty());
        memory.refresh(&sim);
        let rifle = Item::Main(MainWeapon::MarksmanRifle);
        let left = [(at(4), rifle)];
        assert_eq!(memory.gear().collect::<Vec<_>>(), left);
        assert_eq!(memory.bodies(), [Body::Unit(2)].into());

        sim.send(Command::Turn {
            unit: UnitId(1),
            facing: Facing::West,
        });
        memory.refresh(&sim);
        assert!(!memory.visible.contains(&at(4)));
        assert_eq!(memory.gear().collect::<Vec<_>>(), left);
        // The memory is saved with the campaign.
        let saved = serde_json::to_string(&memory.snapshot()).unwrap();
        let loaded = FogMemory::restore(serde_json::from_str(&saved).unwrap());
        assert_eq!(loaded.gear().collect::<Vec<_>>(), left);
        assert_eq!(loaded.bodies(), [Body::Unit(2)].into());
    }

    #[test]
    fn floor_with_a_missed_silt_on_it_looks_like_floor_in_view() {
        use sim::{battle::UnitKind, equipment::Helmet};
        let at = |x, y| GridPos { x, y, z: 0 };
        let mut map = TileGridBuilder::new(7, 3, 1);
        for (x, y) in (0..7).flat_map(|x| (0..3).map(move |y| (x, y))) {
            let floor = MapPart {
                kind: PartKind::Floor,
                material: Material::Concrete,
                hp: 20,
                owner: None,
                value: 0,
                embedded: None,
            };
            map.place(at(x, y), floor);
        }
        let agent = Unit::with_facing(UnitId(1), Side::Squad, at(1, 1), 10, 9, Facing::East)
            .with_loadout(Loadout {
                helmet: Helmet::ThermalVisor,
                ..Loadout::default()
            });
        let silt = Unit::new(UnitId(2), Side::Enemy, at(4, 1), 6, 1).with_kind(UnitKind::Silt);
        let battle = Battle::new(vec![agent, silt]);
        let sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        assert_eq!(memory.ground(at(4, 1)), FogLook::Visible);
        assert_eq!(memory.ground(at(4, 2)), FogLook::Visible);
        // The Silt itself is not drawn there.
        assert!(!memory.visible.contains(&at(4, 1)));
    }
}
