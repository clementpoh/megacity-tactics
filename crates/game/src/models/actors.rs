//! Per-instance status accents and wear on shared figures.
use super::motion::Stance;

use std::collections::{HashMap, hash_map::Entry};

use bevy::gltf::{Gltf, GltfMaterialName};
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Actor {
    Squad,
    Enemy,
    Silt,
    Bulwark,
    Vatborn,
    Stoker,
    Window,
    Public,
    Staff,
    Press,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Accent {
    Normal,
    Uniform(sim::grid::FactionId),
    Active,
    Burning,
    Leaving,
    Afraid,
    Witness,
}

/// Grafts and Stokers have planted joints driven by the tactical view.
pub(crate) fn has_creature_rig(kind: sim::battle::UnitKind) -> bool {
    use sim::battle::UnitKind::*;
    matches!(kind, Stoker(_) | Bulwark | Vatborn)
}

impl Actor {
    pub(crate) const ALL: [Self; 10] = [
        Self::Squad,
        Self::Enemy,
        Self::Silt,
        Self::Bulwark,
        Self::Vatborn,
        Self::Stoker,
        Self::Window,
        Self::Public,
        Self::Staff,
        Self::Press,
    ];

    pub(crate) fn load(self, server: &AssetServer) -> Handle<Gltf> {
        server.load(format!("models/{}.glb", self.name()))
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Squad => "squad",
            Self::Enemy => "enemy",
            Self::Silt => "silt",
            Self::Bulwark => "bulwark",
            Self::Vatborn => "vatborn",
            Self::Stoker => "stoker",
            Self::Window => "window",
            Self::Public => "public",
            Self::Staff => "staff",
            Self::Press => "press",
        }
    }

    fn accent_material(self) -> &'static str {
        match self {
            Self::Squad => "armor enamel",
            Self::Silt => "carapace vents",
            _ => "role and status",
        }
    }
}

impl Accent {
    fn color(self) -> Option<Color> {
        Some(match self {
            Self::Normal => return None,
            Self::Uniform(id) => crate::city::fittings::uniform(id),
            Self::Active => Color::srgb(0.98, 0.78, 0.28),
            Self::Burning => Color::srgb(0.95, 0.33, 0.16),
            Self::Leaving => Color::srgb(0.47, 0.90, 0.45),
            Self::Afraid => Color::srgb(1., 0.55, 0.12),
            Self::Witness => Color::srgb(0.71, 0.40, 0.91),
        })
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActorLook(pub(crate) Actor, pub(crate) Accent);

#[derive(Component)]
pub(crate) struct FinishPart {
    surface: SurfaceFinish,
    actor: Entity,
    original: Handle<StandardMaterial>,
}

enum SurfaceFinish {
    Accent,
    Wear(f32),
    SiltHide,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Finish {
    Drying(u8),
    Tint(Accent),
    Worn,
}

type Finishes = HashMap<(AssetId<StandardMaterial>, Finish), Handle<StandardMaterial>>;

/// Match every mesh with this material name. Sculta can emit several materials of the same name.
pub(crate) fn bind_actor_finishes(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    actors: Query<&ActorLook>,
    children: Query<&Children>,
    parts: Query<(
        &GltfMaterialName,
        &MeshMaterial3d<StandardMaterial>,
        &ChildOf,
    )>,
    names: Query<&Name>,
) {
    let actor = event.entity;
    let Ok(look) = actors.get(actor) else { return };
    for entity in children.iter_descendants(actor) {
        let Ok((name, material, parent)) = parts.get(entity) else {
            continue;
        };
        let surface = if name.0 == look.0.accent_material() {
            SurfaceFinish::Accent
        } else if look.0 == Actor::Silt
            && matches!(
                name.0.as_str(),
                "silt-stained hide" | "sand-colored folds" | "overlapping olive shell"
            )
        {
            SurfaceFinish::SiltHide
        } else if matches!(look.0, Actor::Squad | Actor::Enemy) {
            // Start on one side. Avoid the role/status patches entirely.
            let Ok(mesh) = names.get(parent.parent()) else {
                continue;
            };
            SurfaceFinish::Wear(match mesh.as_str() {
                "left_sleeve" | "left_plate" | "left_shin" => 0.01,
                "chest" | "outer_coat" => 0.45,
                "right_plate" if look.0 == Actor::Enemy => 0.45,
                _ => continue,
            })
        } else {
            continue;
        };
        commands.entity(entity).insert(FinishPart {
            actor,
            surface,
            original: material.0.clone(),
        });
    }
}

/// Reuse a colored material across instances while preserving each model's authored finish.
pub(crate) fn apply_actor_finishes(
    server: Option<Res<AssetServer>>,
    sim: Option<Res<crate::battle_view::BattleSim>>,
    actors: Query<(
        &ActorLook,
        Option<&Stance>,
        Option<&crate::battle_view::UnitMarker>,
    )>,
    mut parts: Query<(&FinishPart, &mut MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut variants: Local<Finishes>,
) {
    for (part, mut material) in &mut parts {
        let Ok((look, stance, marker)) = actors.get(part.actor) else {
            continue;
        };
        let finish = match part.surface {
            SurfaceFinish::Wear(threshold) => stance
                .filter(|s| s.injury() >= threshold)
                .map(|_| Finish::Worn),
            SurfaceFinish::Accent => look.1.color().map(|_| Finish::Tint(look.1)),
            SurfaceFinish::SiltHide => sim.as_ref().and_then(|sim| {
                let unit = sim.battle()?.unit(marker?.0)?;
                (sim.state().amphibious_silt()
                    && !sim::silt::is_water(sim.state().grid(), unit.pos()))
                .then_some(Finish::Drying(unit.dry_turns()))
            }),
        };
        let want = if let Some(finish) = finish {
            let key = (part.original.id(), finish);
            match variants.entry(key) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    // The scene and its material dependencies can become ready on different frames.
                    let Some(base) = materials.get(&part.original) else {
                        continue;
                    };
                    let mut variant = base.clone();
                    match finish {
                        Finish::Tint(accent) => {
                            if let Some(color) = accent.color() {
                                variant.base_color = color;
                            }
                        }
                        Finish::Drying(turns) => {
                            variant.perceptual_roughness = if turns == 0 { 0.74 } else { 0.98 };
                            variant.reflectance = if turns == 0 { 0.32 } else { 0.12 };
                        }
                        Finish::Worn => {
                            let Some(server) = &server else { continue };
                            variant.base_color_texture =
                                Some(server.load(format!("models/{}-worn.png", look.0.name())));
                            variant.perceptual_roughness = 0.96;
                        }
                    }
                    entry.insert(materials.add(variant))
                }
            }
        } else {
            &part.original
        };
        if material.0 != *want {
            material.0 = want.clone();
        }
    }
}
