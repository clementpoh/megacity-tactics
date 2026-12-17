//! Visual equipment for the prototype squad.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;

pub(crate) const SERVICE_NUMBERS: [&str; 4] = ["number-01", "number-02", "number-03", "number-04"];

/// Only standard issue is loaded for the prototype. The other meshes stay
/// in the catalog so future loadouts can select each slot independently.
pub(crate) struct GearSlot {
    pub(crate) socket: &'static str,
    pub(crate) standard: &'static str,
    pub(crate) alternatives: &'static [&'static str],
}

pub(crate) const SQUAD_GEAR: [GearSlot; 2] = [
    GearSlot {
        socket: "helmet_socket",
        standard: "helmet-patrol",
        alternatives: &["helmet-recon", "helmet-ember", "helmet-iris"],
    },
    // The backpack shell carries the chest's inverse bind, so its children
    // use the same Sculta coordinates as the original jacket.
    GearSlot {
        socket: "backpack",
        standard: "pack-patrol",
        alternatives: &["pack-recon", "pack-ember", "pack-iris"],
    },
];

#[derive(Component)]
pub(crate) struct KitMount(pub(crate) &'static str);

pub(crate) fn mount_kit_part(
    world: &mut World,
    socket: Entity,
    part: &'static str,
    asset: AssetId<WorldAsset>,
) {
    if world.get_entity(socket).is_err() {
        return;
    }
    let registry = world.resource::<AppTypeRegistry>().clone();
    let mut entities = EntityHashMap::default();
    // Instantiate immediately. A queued child scene can outlive the socket if Bevy
    // replaces the figure in the same scene-spawn pass.
    let result = world.resource_scope(|world, assets: Mut<Assets<WorldAsset>>| {
        assets
            .get(asset)
            .map(|scene| scene.write_to_world_with(world, &mut entities, &registry))
    });
    let Some(result) = result else { return };
    if let Err(error) = result {
        error!("Failed to mount {part}: {error}");
        for &entity in entities.values() {
            if let Ok(entity) = world.get_entity_mut(entity) {
                entity.despawn();
            }
        }
        return;
    }
    for &entity in entities.values() {
        if world.get::<ChildOf>(entity).is_none() {
            world.entity_mut(entity).insert(ChildOf(socket));
        }
    }
    world.entity_mut(socket).remove::<KitMount>();
}
