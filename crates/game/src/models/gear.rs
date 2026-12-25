//! Visual equipment for the squad.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;
use sim::{equipment::Helmet, turn::UnitId};

pub(crate) const SERVICE_NUMBERS: [&str; 4] = ["number-01", "number-02", "number-03", "number-04"];

pub(crate) const HELMET_SOCKET: &str = "helmet_socket";

/// The models that make up a helmet. A visor fits over the shell in front of it, and
/// `scripts/build_visors.py` builds the visors (ADR 0024).
pub(crate) fn helmet_parts(helmet: Helmet) -> &'static [&'static str] {
    match helmet {
        Helmet::Standard => &["helmet-patrol"],
        Helmet::RangeVisor => &["helmet-recon"],
        Helmet::TunnelHelmet => &["helmet-ember", "visor-mirrors"],
        Helmet::FlashVisor => &["helmet-patrol", "visor-flash"],
        Helmet::ListeningHeadset => &["helmet-iris"],
        Helmet::ThermalVisor => &["helmet-patrol", "visor-thermal"],
    }
}

/// The backpack shell carries the chest's inverse bind, so its children use the same Sculta
/// coordinates as the original jacket.
pub(crate) const PACK_SOCKET: &str = "backpack";
/// Only the first is worn. The others stay in the catalog for future loadouts.
pub(crate) const PACKS: [&str; 4] = ["pack-patrol", "pack-recon", "pack-ember", "pack-iris"];

/// Every model that the squad can put on during a mission.
pub(crate) fn worn_models() -> impl Iterator<Item = &'static str> {
    let helmets = Helmet::ALL.into_iter().flat_map(helmet_parts).copied();
    helmets.chain([PACKS[0]]).chain(SERVICE_NUMBERS)
}

/// Models waiting to be put on a socket.
#[derive(Component)]
pub(crate) struct KitMount(pub(crate) &'static [&'static str]);

/// Whose head a socket is on, and the helmet it shows.
#[derive(Component)]
pub(crate) struct HelmetSocket(pub(crate) UnitId, pub(crate) Helmet);

pub(crate) fn mount_kit_part(
    world: &mut World,
    socket: Entity,
    parts: Vec<(&'static str, AssetId<WorldAsset>)>,
) {
    if world.get_entity(socket).is_err() {
        return;
    }
    for (part, asset) in parts {
        if !mount(world, socket, part, asset) {
            return;
        }
    }
    world.entity_mut(socket).remove::<KitMount>();
}

/// Returns whether the model is on.
fn mount(
    world: &mut World,
    socket: Entity,
    part: &'static str,
    asset: AssetId<WorldAsset>,
) -> bool {
    let registry = world.resource::<AppTypeRegistry>().clone();
    let mut entities = EntityHashMap::default();
    // Instantiate immediately. A queued child scene can outlive the socket if Bevy
    // replaces the figure in the same scene-spawn pass.
    let result = world.resource_scope(|world, assets: Mut<Assets<WorldAsset>>| {
        assets
            .get(asset)
            .map(|scene| scene.write_to_world_with(world, &mut entities, &registry))
    });
    let Some(result) = result else { return false };
    if let Err(error) = result {
        error!("Failed to mount {part}: {error}");
        for &entity in entities.values() {
            if let Ok(entity) = world.get_entity_mut(entity) {
                entity.despawn();
            }
        }
        return false;
    }
    for &entity in entities.values() {
        if world.get::<ChildOf>(entity).is_none() {
            world.entity_mut(entity).insert(ChildOf(socket));
        }
    }
    true
}
