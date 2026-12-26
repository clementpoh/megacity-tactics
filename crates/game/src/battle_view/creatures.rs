//! Creature models inherit movement, visibility and defeat from the unit marker.
mod action;
mod flock;
mod gait;
use super::*;
use bevy::gltf::GltfMaterialName;
pub(super) use flock::fly;
pub(super) use gait::stride;
use sim::battle::HeatOrgan;

/// Let the last eighth-turn overlap the windup. Even the slower Bulwark
/// can finish that much rotation before the strike reaches contact.
pub(super) fn pivoting(unit: &sim::battle::Unit, rotation: Quat) -> bool {
    if !has_creature_rig(unit.kind()) {
        return false;
    }
    unit.facing().step().is_some_and(|(x, z)| {
        let target = Vec3::new(x as f32, 0., z as f32).normalize();
        (rotation * Vec3::Z).dot(target) < std::f32::consts::FRAC_1_SQRT_2 - 0.0001
    })
}

// Scale about the floor and put the pivot at the centre of the occupied square.
pub(super) fn body(mut pose: Transform, unit: &sim::battle::Unit) -> Transform {
    if unit.footprint() == sim::battle::Footprint::Square {
        pose.scale *= 1.65;
        pose.translation += Vec3::new(0.5, 0.26, 0.5);
    } else if matches!(unit.kind(), UnitKind::Stoker(_)) {
        // The same 1.15-wide stance also appears in single-cell encounters.
        pose.scale *= 0.86;
        pose.translation.y -= 0.4 * (1. - 0.86);
    }
    pose
}

pub(super) fn under_cursor(ray: Ray3d, centre: Vec3, unit: &sim::battle::Unit) -> bool {
    let pose = body(Transform::from_translation(centre), unit);
    let scale = pose.scale.x;
    [(0.20, 0.43), (0.61, 0.31)].into_iter().any(|(y, r)| {
        let offset = pose.translation + Vec3::Y * y * scale - ray.origin;
        let depth = offset.dot(*ray.direction);
        depth > 0. && (offset - *ray.direction * depth).length_squared() <= (r * scale).powi(2)
    })
}

#[derive(Component)]
pub(super) struct Bellows(Entity);

#[derive(Component)]
pub(super) struct Organ(Entity);

#[derive(Component)]
pub(super) struct Plate {
    root: Entity,
    gold: Handle<StandardMaterial>,
}

pub(super) fn flash(
    playback: Res<CombatPlayback>,
    actors: Query<&UnitMarker>,
    mut plates: Query<(&Plate, &mut MeshMaterial3d<StandardMaterial>)>,
    mut gleam: Local<Option<Handle<StandardMaterial>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    for (plate, mut material) in &mut plates {
        let Ok(marker) = actors.get(plate.root) else {
            continue;
        };
        let source = if matches!(playback.impact(marker.0), Some((t,true)) if t < 0.36) {
            if gleam.is_none() {
                let Some(mut finish) = materials.get(&plate.gold).cloned() else {
                    continue;
                };
                finish.emissive = LinearRgba::rgb(2.4, 1.24, 0.22);
                finish.emissive_texture = finish.base_color_texture.clone();
                *gleam = Some(materials.add(finish));
            }
            gleam.as_ref().unwrap_or(&plate.gold)
        } else {
            &plate.gold
        };
        if material.0 != *source {
            material.0 = source.clone();
        }
    }
}

pub(super) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    actors: Query<&ActorLook>,
    children: Query<&Children>,
    names: Query<&Name>,
    materials: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
) {
    let root = event.entity;
    let Ok(ActorLook(
        Actor::Stoker
        | Actor::Bulwark
        | Actor::Vatborn
        | Actor::Borer
        | Actor::Husk
        | Actor::HuskShell
        | Actor::Murmuration,
        _,
    )) = actors.get(root)
    else {
        return;
    };
    let mut parts = HashMap::new();
    for child in children.iter_descendants(root) {
        if let Ok((name, material)) = materials.get(child) {
            match name.0.as_str() {
                "heat organ" => {
                    commands.entity(child).insert(Organ(root));
                }
                "honey scute" => {
                    commands.entity(child).insert(Plate {
                        root,
                        gold: material.0.clone(),
                    });
                }
                _ => {}
            }
        }
        let Ok(name) = names.get(child) else { continue };
        parts.insert(name.as_str(), child);
        if name.as_str() == "bellows" {
            commands.entity(child).insert(Bellows(root));
        }
    }
    if let Some(birds) = flock::Birds::bind(&parts) {
        commands.entity(root).insert(birds);
    }
    if let Some(rig) = gait::Rig::bind(&parts) {
        commands.entity(root).insert(rig);
    }
}

#[derive(Default)]
pub(super) struct Finishes {
    hot: Option<Handle<StandardMaterial>>,
    exposed: Option<Handle<StandardMaterial>>,
    cold: Option<Handle<StandardMaterial>>,
}

impl Finishes {
    fn material(
        &mut self,
        state: HeatOrgan,
        assets: &mut Assets<StandardMaterial>,
        current: &Handle<StandardMaterial>,
    ) -> Option<&Handle<StandardMaterial>> {
        let (slot, base_color, emissive) = match state {
            HeatOrgan::Unknown => (
                &mut self.hot,
                Color::srgb(1., 0.24, 0.04),
                LinearRgba::rgb(1.5, 0.13, 0.01),
            ),
            HeatOrgan::Exposed => (
                &mut self.exposed,
                Color::srgb(1., 0.87, 0.26),
                LinearRgba::rgb(4., 1.6, 0.1),
            ),
            HeatOrgan::Disabled => (
                &mut self.cold,
                Color::srgb(0.19, 0.5, 0.51),
                LinearRgba::BLACK,
            ),
        };
        if slot.is_none() {
            // The GLB's surface can arrive after its nodes. Preserve the
            // membrane pattern across state changes and share each finish.
            let mut finish = assets.get(current)?.clone();
            finish.base_color = base_color;
            finish.emissive = emissive;
            finish.emissive_texture = finish.base_color_texture.clone();
            finish.perceptual_roughness = 0.43;
            *slot = Some(assets.add(finish));
        }
        slot.as_ref()
    }
}

pub(super) fn animate_organ(
    (time, playback): (Res<Time>, Res<CombatPlayback>),
    sim: Res<BattleSim>,
    roots: Query<&UnitMarker>,
    mut bellows: Query<(&Bellows, &mut Transform)>,
    mut organs: Query<(&Organ, &mut MeshMaterial3d<StandardMaterial>)>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut finishes: Local<Finishes>,
) {
    let Some(battle) = sim.battle() else { return };
    let state = |root| {
        let marker = roots.get(root).ok()?;
        if playback.defeat_time(marker.0).is_some() {
            return Some(HeatOrgan::Disabled);
        }
        if let Some(organ) = playback.organ_before_impact(marker.0) {
            return Some(organ);
        }
        match battle.unit(marker.0)?.kind() {
            UnitKind::Stoker(organ) => Some(organ),
            _ => None,
        }
    };
    for (bellows, mut pose) in &mut bellows {
        let t = time.elapsed_secs();
        let scale = match state(bellows.0) {
            Some(HeatOrgan::Unknown) => 0.96 + 0.035 * (t * 4.).sin(),
            Some(HeatOrgan::Exposed) => 1.02 + 0.045 * (t * 6.).sin(),
            Some(HeatOrgan::Disabled) => {
                // Deflate from the live pulse rather than snapping to a smaller shape.
                let remaining = (pose.scale.x - 0.76) * (-14. * time.delta_secs()).exp();
                if remaining.abs() < 0.0001 {
                    0.76
                } else {
                    0.76 + remaining
                }
            }
            None => continue,
        };
        let pivot = Vec3::Y * 0.17;
        pose.scale = Vec3::new(scale, scale, 1.);
        pose.translation = pivot - pose.scale * pivot;
    }
    let Some(mut materials) = materials else {
        return;
    };
    for (organ, mut material) in &mut organs {
        if let Some(heat) = state(organ.0)
            && let Some(handle) = finishes.material(heat, &mut materials, &material.0)
            && material.0 != *handle
        {
            material.0 = handle.clone();
        }
    }
}
