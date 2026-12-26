//! Visual equipment for the squad.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;
use sim::equipment::{Armour, Backpack, Helmet};

pub(crate) const SERVICE_NUMBERS: [&str; sim::soldiers::FIELD_SIZE] = [
    "number-01",
    "number-02",
    "number-03",
    "number-04",
    "number-05",
    "number-06",
];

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

/// Soft kit describes the suit. A specialist pack always takes the back socket, whose shell
/// carries the chest's inverse bind. The helmet tells what its wearer senses, so no suit
/// changes it.
pub(crate) fn pack(armour: Armour, backpack: Backpack) -> &'static [&'static str] {
    match (backpack, armour) {
        (Backpack::MedicalPack, _) => &["pack-clinic"],
        (Backpack::Jammer, _) => &["pack-relay"],
        (Backpack::CuttingRig, _) => &["pack-ember"],
        (Backpack::SpotterDrone | Backpack::FlightHarness, _) | (_, Armour::WatchersCoat) => {
            &["pack-recon"]
        }
        (_, Armour::None) => &["pack-iris"],
        (_, Armour::Vest | Armour::Plate | Armour::Composite) => &["pack-patrol"],
        (_, Armour::SealedSuit | Armour::BulwarkPlate) => &["pack-ember"],
    }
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

/// Every model that the squad can put on during a mission. Some come up more than once.
pub(crate) fn worn_models() -> impl Iterator<Item = &'static str> {
    let helmets = Helmet::ALL.into_iter().flat_map(helmet_parts);
    let packs = Armour::ALL.into_iter().flat_map(|suit| {
        Backpack::ALL
            .into_iter()
            .flat_map(move |bag| pack(suit, bag))
    });
    helmets.chain(packs).copied().chain(SERVICE_NUMBERS)
}

/// Models waiting to be put on a socket.
#[derive(Component)]
pub(crate) struct KitMount(pub(crate) &'static [&'static str]);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seat_and_uniform_resolves_to_loaded_parts() {
        for (i, part) in SERVICE_NUMBERS.iter().enumerate() {
            assert_eq!(*part, format!("number-{:02}", i + 1));
        }
        for bag in Backpack::ALL.into_iter().filter(|&b| b != Backpack::None) {
            for suit in Armour::ALL {
                assert_eq!(pack(suit, bag), pack(Armour::None, bag));
            }
        }
        for (i, helmet) in Helmet::ALL.into_iter().enumerate() {
            let mut others = Helmet::ALL.into_iter().skip(i + 1);
            assert!(others.all(|other| helmet_parts(other) != helmet_parts(helmet)));
        }
    }
}
