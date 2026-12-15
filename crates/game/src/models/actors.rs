//! One model per figure. Only its authored accent changes with battle status.

use std::collections::{HashMap, hash_map::Entry};

use bevy::gltf::{Gltf, GltfMaterialName};
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Actor {
    Squad,
    Enemy,
    Silt,
    Window,
    Public,
    Staff,
    Press,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Accent {
    Normal,
    Active,
    Burning,
    Leaving,
    Witness,
}

impl Actor {
    pub(crate) const ALL: [Self; 7] = [
        Self::Squad,
        Self::Enemy,
        Self::Silt,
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
            Self::Active => Color::srgb(0.98, 0.78, 0.28),
            Self::Burning => Color::srgb(0.95, 0.33, 0.16),
            Self::Leaving => Color::srgb(0.47, 0.90, 0.45),
            Self::Witness => Color::srgb(0.71, 0.40, 0.91),
        })
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActorLook(pub(crate) Actor, pub(crate) Accent);

#[derive(Component)]
pub(crate) struct AccentPart {
    actor: Entity,
    original: Handle<StandardMaterial>,
}

type AccentMaterials = HashMap<(AssetId<StandardMaterial>, Accent), Handle<StandardMaterial>>;

/// Match every mesh with this material name. Sculta can emit several materials of the same name.
pub(crate) fn bind_actor_accents(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    actors: Query<&ActorLook>,
    children: Query<&Children>,
    parts: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
) {
    let actor = event.entity;
    let Ok(look) = actors.get(actor) else { return };
    for entity in children.iter_descendants(actor) {
        if let Ok((name, material)) = parts.get(entity)
            && name.0 == look.0.accent_material()
        {
            commands.entity(entity).insert(AccentPart {
                actor,
                original: material.0.clone(),
            });
        }
    }
}

/// Reuse a colored material across instances while preserving each model's authored finish.
pub(crate) fn apply_actor_accents(
    actors: Query<&ActorLook>,
    mut parts: Query<(&AccentPart, &mut MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut variants: Local<AccentMaterials>,
) {
    for (part, mut material) in &mut parts {
        let Ok(look) = actors.get(part.actor) else {
            continue;
        };
        let want = if let Some(color) = look.1.color() {
            let key = (part.original.id(), look.1);
            match variants.entry(key) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    // The scene and its material dependencies can become ready on different frames.
                    let Some(base) = materials.get(&part.original) else {
                        continue;
                    };
                    let mut variant = base.clone();
                    variant.base_color = color;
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
