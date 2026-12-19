//! Fog of war on the battle map (ADR 0013): what the player sees of the map.
//!
//! The squad's view comes from the sim (`sim::fog::squad_view`). The game keeps a memory of
//! every cell the squad has seen, so terrain stays drawn once seen. This is presentation
//! state only: it never changes the battle, and it can be rebuilt from the replay.

use std::collections::BTreeSet;

use bevy::prelude::*;
use sim::battle::Side;
use sim::fog::squad_view;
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

/// Every cell the squad has ever seen.
#[derive(Resource, Clone, Debug, Default, Eq)]
pub struct FogMemory {
    // Keep this with the explored cells. Installing a save replaces both,
    // even if the city preview already had a different battle generation.
    generation: Option<u64>,
    seen: BTreeSet<GridPos>,
    // Share this frame's sight with terrain, tint and transient effects.
    pub(crate) visible: BTreeSet<GridPos>,
}

// Restarting or loading creates a different session. The player's
// knowledge is the same whenever both sets of cells agree.
impl PartialEq for FogMemory {
    fn eq(&self, other: &Self) -> bool {
        self.seen == other.seen && self.visible == other.visible
    }
}
impl FogMemory {
    /// Add the cells in view now to the memory. The memory only grows.
    pub fn update(&mut self, view: &BTreeSet<GridPos>) {
        self.seen.extend(view.iter().copied());
    }

    /// Whether the squad has ever seen `p`.
    pub(crate) fn known(&self) -> impl Iterator<Item = GridPos> + '_ {
        self.seen.iter().copied()
    }
    pub fn knows(&self, p: GridPos) -> bool {
        self.seen.contains(&p)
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
    mut units: FogUnits,
    mut civilians: Query<
        (&CivilianMarker, &mut Visibility, Option<&WalkMotion>),
        Without<UnitMarker>,
    >,
) {
    // On first update a saved mission may already have explored terrain.
    if memory
        .generation
        .replace(sim.generation())
        .is_some_and(|old| old != sim.generation())
    {
        memory.seen.clear();
    }
    let Some(battle) = sim.battle() else { return };
    let grid = sim.state().grid();
    let squad = squad_view(grid, battle);
    memory.update(&squad);
    let shown = |position: GridPos, is_squad, motion: Option<&WalkMotion>| {
        let cell_shown = |p: GridPos| {
            shown_with_level(
                on_viewed_level(&view, p),
                fog_look(&memory, &squad, p),
                is_squad,
            )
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
    for (marker, mut visibility, motion, fallen) in &mut units {
        let is_squad = battle.unit(marker.0).map_or_else(
            || fallen.is_some_and(|fall| fall.squad),
            |u| u.side() == Side::Squad,
        );
        set_visibility(&mut visibility, shown(marker.1, is_squad, motion));
    }
    for (marker, mut visibility, motion) in &mut civilians {
        set_visibility(&mut visibility, shown(marker.1, false, motion));
    }
    memory.visible = squad;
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
    let squad = &memory.visible;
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
        let tinted = fog_tint(fog_look(&memory, squad, pos.0)) > 0.0;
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
    let squad = &memory.visible;
    for (cell, mut ambient) in &mut atmosphere {
        ambient.live = squad.contains(&cell.0);
    }
    for (cell, mut visibility, utility) in &mut cells {
        let look = fog_look(&memory, squad, cell.0);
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
