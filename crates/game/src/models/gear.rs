//! Visual equipment for the prototype squad.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;
use sim::turn::UnitId;

pub(crate) const HELMET_SOCKET: &str = "helmet_socket";

#[derive(Clone, Copy, Component, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Helmet {
    Patrol,
    Recon,
}

#[derive(Component)]
pub(crate) struct MountedHelmet {
    pub(crate) helmet: Helmet,
    root: Entity,
}

pub(crate) fn mount_helmet(
    world: &mut World,
    socket: Entity,
    helmet: Helmet,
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
        error!("Failed to mount {}: {error}", helmet.name());
        for &entity in entities.values() {
            if let Ok(entity) = world.get_entity_mut(entity) {
                entity.despawn();
            }
        }
        return;
    }
    let root = world
        .spawn((Transform::IDENTITY, Visibility::Inherited, ChildOf(socket)))
        .id();
    for &entity in entities.values() {
        if world.get::<ChildOf>(entity).is_none() {
            world.entity_mut(entity).insert(ChildOf(root));
        }
    }
    if let Some(previous) = world.get::<MountedHelmet>(socket).map(|mount| mount.root) {
        world.despawn(previous);
    }
    world
        .entity_mut(socket)
        .insert(MountedHelmet { helmet, root });
}

impl Helmet {
    pub(crate) const ALL: [Self; 2] = [Self::Patrol, Self::Recon];

    // Give the prototype squad a mix of helmets before the player changes one.
    pub(crate) fn for_unit(unit: UnitId) -> Self {
        if unit.0.is_multiple_of(2) {
            Self::Recon
        } else {
            Self::Patrol
        }
    }

    pub(crate) fn other(self) -> Self {
        match self {
            Self::Patrol => Self::Recon,
            Self::Recon => Self::Patrol,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Patrol => "helmet-patrol",
            Self::Recon => "helmet-recon",
        }
    }

    pub(crate) fn load(self, server: &AssetServer) -> Handle<WorldAsset> {
        super::scene(server, self.name())
    }
}
