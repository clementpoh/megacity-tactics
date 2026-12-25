//! Visual equipment for the prototype squad.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;

use sim::equipment::{Armour, Backpack};

pub(crate) const SERVICE_NUMBERS: [&str; sim::soldiers::FIELD_SIZE] = [
    "number-01",
    "number-02",
    "number-03",
    "number-04",
    "number-05",
    "number-06",
];

pub(crate) const SQUAD_GEAR: [&str; 10] = [
    "helmet-patrol",
    "helmet-recon",
    "helmet-ember",
    "helmet-iris",
    "pack-patrol",
    "pack-recon",
    "pack-ember",
    "pack-iris",
    "pack-clinic",
    "pack-relay",
];

/// A helmet and soft kit describe the suit. A specialist pack always takes
/// the back socket, leaving the helmet and shoulder silhouette intact.
pub(crate) fn uniform(armour: Armour, backpack: Backpack) -> (&'static str, &'static str) {
    let (helmet, pack) = match armour {
        Armour::None => ("helmet-patrol", "pack-iris"),
        Armour::Vest => ("helmet-patrol", "pack-patrol"),
        Armour::Plate => ("helmet-ember", "pack-patrol"),
        Armour::Composite => ("helmet-recon", "pack-patrol"),
        Armour::SealedSuit => ("helmet-iris", "pack-ember"),
        Armour::BulwarkPlate => ("helmet-ember", "pack-ember"),
        Armour::WatchersCoat => ("helmet-recon", "pack-recon"),
    };
    (
        helmet,
        match backpack {
            Backpack::None => pack,
            Backpack::MedicalPack => "pack-clinic",
            Backpack::Jammer => "pack-relay",
            Backpack::SpotterDrone => "pack-recon",
        },
    )
}

/// These are the names of plates on the suit, never the status bands or
/// vest socket. Keep the service number on the underlayer.
pub(crate) fn omit(armour: Armour, part: &str) -> bool {
    let shoulder = matches!(
        part,
        "left_plate" | "right_plate" | "left_plate_rivet" | "right_plate_rivet"
    );
    let greave = matches!(part, "left_shin" | "right_shin");
    match armour {
        Armour::None => {
            shoulder || greave || matches!(part, "abdomen" | "yoke" | "left_knee" | "right_knee")
        }
        Armour::WatchersCoat => shoulder || greave,
        Armour::Composite => greave,
        Armour::Vest | Armour::Plate | Armour::BulwarkPlate | Armour::SealedSuit => false,
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seat_and_uniform_resolves_to_loaded_parts() {
        for (i, part) in SERVICE_NUMBERS.iter().enumerate() {
            assert_eq!(*part, format!("number-{:02}", i + 1));
        }
        let mut mounted = std::collections::BTreeSet::new();
        for suit in Armour::ALL {
            for bag in Backpack::ALL {
                let (helmet, pack) = uniform(suit, bag);
                assert!(helmet.starts_with("helmet-") && pack.starts_with("pack-"));
                mounted.extend([helmet, pack]);
                if bag != Backpack::None {
                    assert_eq!(pack, uniform(Armour::None, bag).1);
                }
            }
        }
        assert_eq!(mounted, SQUAD_GEAR.into_iter().collect());
    }
}
