//! Small, rigid accessories in the shared figure's joint space. All geometry
//! inherits the figure's visibility. Worn pouches follow live inventory.
mod profile;
use super::{BattleSim, GunVisual, UnitAssets, UnitId};
use Profile::*;
use bevy::prelude::*;
pub(super) use profile::Profile;
use sim::equipment::{Armour, Backpack, Belt, MainWeapon, Pouch, Secondary};

#[derive(Clone, Copy)]
enum Finish {
    Midnight,
    Porcelain,
    Brass,
    Jade,
    Ember,
    Glass,
    Plum,
}
use Finish::*;

pub(super) struct Parts {
    block: Handle<Mesh>,
    profiles: [Handle<Mesh>; 5],
    round: Handle<Mesh>,
    finishes: [Handle<StandardMaterial>; 7],
}

impl Parts {
    pub(super) fn new(server: &AssetServer) -> Self {
        let finishes = [
            0x203340u32,
            0xf2e8cd,
            0xe6b355,
            0x27a69e,
            0xdb5738,
            0x6ac6ed,
            0x974468,
        ]
        .map(|rgb| {
            server.add(StandardMaterial {
                base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
                metallic: 0.28,
                perceptual_roughness: 0.44,
                ..default()
            })
        });
        Self {
            block: server.add(Cuboid::default().into()),
            round: server.add(Cylinder::new(0.5, 1.).into()),
            finishes,
            profiles: Profile::ALL.map(|shape| server.add(shape.mesh())),
        }
    }

    fn piece(
        &self,
        commands: &mut Commands,
        parent: Entity,
        label: &'static str,
        finish: Finish,
        at: Vec3,
        size: Vec3,
    ) {
        let mesh = if size.x == size.z {
            &self.round
        } else {
            &self.block
        };
        self.attach(commands, parent, (label, finish), mesh, at, size);
    }

    pub(super) fn mesh(&self, shape: Profile) -> &Handle<Mesh> {
        &self.profiles[shape as usize]
    }

    fn trim(
        &self,
        commands: &mut Commands,
        parent: Entity,
        name: &'static str,
        style: (Finish, Profile),
        at: Vec3,
        size: Vec3,
    ) {
        self.attach(
            commands,
            parent,
            (name, style.0),
            self.mesh(style.1),
            at,
            size,
        );
    }

    fn attach(
        &self,
        commands: &mut Commands,
        parent: Entity,
        (label, finish): (&'static str, Finish),
        mesh: &Handle<Mesh>,
        at: Vec3,
        size: Vec3,
    ) {
        commands.spawn((
            ChildOf(parent),
            Name::new(label),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(self.finishes[finish as usize].clone()),
            Transform::from_translation(at).with_scale(size),
        ));
    }
}

#[derive(Component)]
pub(super) struct Sidearm;

#[derive(Component)]
pub(super) enum Prop {
    Cell(UnitId),
    Drone(UnitId),
    Tool(UnitId),
}

pub(super) fn tool_visible(playback: &super::CombatPlayback, id: UnitId) -> bool {
    playback
        .melee_phase(id)
        .is_some_and(|t| (0.07..0.9).contains(&t))
}

pub(super) fn held_props(
    sim: Res<BattleSim>,
    playback: Res<super::CombatPlayback>,
    mut props: Query<(&Prop, &mut Visibility)>,
) {
    let Some(battle) = sim.battle() else { return };
    for (prop, mut visibility) in &mut props {
        let showing = match *prop {
            Prop::Cell(id) => playback.gesture(id).is_some_and(|(g, t)| {
                g.task == super::hands::Task::Reload && (0.25..0.69).contains(&t)
            }),
            Prop::Drone(id) => {
                battle.unit(id).is_some_and(|u| u.pack_uses() > 0)
                    && !battle.drones().any(|(owner, _)| owner == id)
            }
            Prop::Tool(id) => tool_visible(&playback, id),
        };
        visibility.set_if_neq(if showing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
#[derive(Component)]
pub(super) struct BeltMount {
    unit: UnitId,
    worn: [Belt; 2],
}

use Vec3 as V;

pub(super) fn suit(
    commands: &mut Commands,
    kit: &Parts,
    id: UnitId,
    bones: impl Fn(&str) -> Option<Entity>,
    dress: &super::FieldDress,
) {
    if dress.main == MainWeapon::CellCarbine
        && let Some(arm) = bones("forearm_L")
    {
        let cell = commands
            .spawn((
                ChildOf(arm),
                Visibility::Hidden,
                Transform::from_xyz(0., 0.144, 0.),
                Prop::Cell(id),
            ))
            .id();
        kit.trim(
            commands,
            cell,
            "Fresh cell",
            (Glass, Case),
            V::ZERO,
            V::new(0.065, 0.092, 0.066),
        );
        kit.trim(
            commands,
            cell,
            "Cell cap",
            (Brass, Case),
            V::Y * 0.031,
            V::new(0.07, 0.018, 0.072),
        );
    }
    let Some(hips) = bones("pelvis") else { return };
    commands.spawn((
        ChildOf(hips),
        Transform::IDENTITY,
        Visibility::Inherited,
        BeltMount {
            unit: id,
            worn: [Belt::None; 2],
        },
    ));
    let Some(chest) = bones("chest") else { return };
    let mut trim = |name, finish, at, size| kit.piece(commands, chest, name, finish, at, size);
    use Armour::*;
    match dress.armour {
        None | Vest => {}
        Plate | BulwarkPlate => {
            let heavy = dress.armour == BulwarkPlate;
            let span = if heavy { 0.145 } else { 0.12 };
            for side in [-span, span] {
                trim(
                    "Shoulder guard",
                    Midnight,
                    V::new(0., 0.046, side),
                    V::new(0.121, 0.064, 0.068),
                );
                trim(
                    "Guard enamel",
                    if heavy { Brass } else { Porcelain },
                    V::new(0., 0.08, side),
                    V::new(0.105, 0.009, 0.057),
                );
            }
        }
        Composite => {
            for side in [-0.097, 0.097] {
                trim(
                    "Laminate",
                    Jade,
                    V::new(0., 0.063, side),
                    V::new(0.116, 0.03, 0.043),
                );
            }
        }
        SealedSuit => trim(
            "Pressure collar",
            Porcelain,
            V::new(0., 0.076, 0.),
            V::new(0.192, 0.031, 0.192),
        ),
        WatchersCoat => {
            trim(
                "Watcher mantle",
                Jade,
                V::new(-0.024, 0.048, 0.),
                V::new(0.14, 0.064, 0.29),
            );
            for side in [-0.064, 0.064] {
                kit.piece(
                    commands,
                    hips,
                    "Coat skirt",
                    Jade,
                    V::new(-0.065, -0.038, side),
                    V::new(0.062, 0.17, 0.111),
                );
            }
        }
    }
    if dress.pack == Backpack::SpotterDrone {
        let dock = commands
            .spawn((
                ChildOf(chest),
                Visibility::Inherited,
                Transform::IDENTITY,
                Prop::Drone(id),
            ))
            .id();
        for side in [-0.09, 0.09] {
            kit.piece(
                commands,
                dock,
                "Spotter shroud",
                Midnight,
                V::new(-0.148, 0.083, side),
                V::new(0.12, 0.045, 0.12),
            );
            kit.piece(
                commands,
                dock,
                "Spotter eye",
                Glass,
                V::new(-0.148, 0.107, side),
                V::new(0.061, 0.011, 0.061),
            );
        }
    }
    if let Some(hand) = bones("forearm_R")
        && matches!(
            dress.secondary,
            Secondary::Baton | Secondary::Hammer | Secondary::Knife
        )
    {
        let grip = commands
            .spawn((
                ChildOf(hand),
                Visibility::Hidden,
                Transform::from_xyz(0., 0.15, 0.),
                Prop::Tool(id),
            ))
            .id();
        kit.piece(
            commands,
            grip,
            "Hand tool",
            Midnight,
            V::new(0., 0.04, 0.),
            V::new(0.025, 0.12, 0.025),
        );
        let (cap, finish) = match dress.secondary {
            Secondary::Hammer => (V::new(0.094, 0.049, 0.044), Brass),
            Secondary::Baton => (V::new(0.029, 0.107, 0.029), Jade),
            _ => (V::new(0.027, 0.084, 0.014), Porcelain),
        };
        let surface = match dress.secondary {
            Secondary::Knife => Leaf,
            Secondary::Hammer => Crest,
            _ => Case,
        };
        kit.trim(
            commands,
            grip,
            "Tool enamel",
            (finish, surface),
            V::Y * 0.111,
            cap,
        );
    }
    let (label, ink, w, h, d) = match dress.secondary {
        Secondary::RiotShield => ("Shield", Midnight, 0.056, 0.326, 0.232),
        Secondary::Loudhailer => ("Horn", Porcelain, 0.09, 0.106, 0.09),
        Secondary::Hammer => ("Hammer", Brass, 0.073, 0.149, 0.049),
        Secondary::Baton => ("Baton", Midnight, 0.034, 0.186, 0.034),
        Secondary::Knife => ("Sheath", Midnight, 0.036, 0.117, 0.027),
        Secondary::Pistol => ("Holster", Midnight, 0.058, 0.103, 0.036),
        Secondary::SuppressedPistol => ("Long holster", Midnight, 0.055, 0.14, 0.036),
        Secondary::SedativePistol => ("Medical holster", Porcelain, 0.058, 0.103, 0.036),
    };
    if dress.secondary == Secondary::RiotShield {
        kit.trim(
            commands,
            chest,
            label,
            (ink, Case),
            V::new(0., -0.041, 0.192),
            V::new(d, h, w),
        );
        kit.trim(
            commands,
            chest,
            "Shield band",
            (Brass, Stream),
            V::new(0., 0.013, 0.221),
            V::new(d, 0.035, 0.008),
        );
    } else {
        kit.trim(
            commands,
            hips,
            label,
            (ink, Case),
            V::new(-0.022, -0.036, -0.109),
            V::new(w, h, d),
        );
        kit.trim(
            commands,
            hips,
            "Retainer",
            (Brass, Case),
            V::new(-0.022, 0.006, -0.109),
            V::new(w + 0.005, 0.016, d + 0.005),
        );
    }
}

pub(super) fn held(
    commands: &mut Commands,
    assets: &UnitAssets,
    socket: Entity,
    id: UnitId,
    dress: &super::FieldDress,
) {
    use MainWeapon::*;
    let (scale, trim) = match dress.main {
        Carbine => (V::ONE, None),
        MarksmanRifle => (
            V::new(0.91, 1., 1.32),
            Some((
                "Survey glass",
                Brass,
                Stream,
                Glass,
                0.079,
                0.054,
                V::new(0.042, 0.039, 0.141),
            )),
        ),
        CellCarbine => (
            V::ONE,
            Some((
                "Cell jacket",
                Glass,
                Crest,
                Brass,
                0.074,
                0.091,
                V::new(0.079, 0.04, 0.115),
            )),
        ),
        Shotgun => (
            V::new(1.4, 1.12, 0.86),
            Some((
                "Twin casing",
                Ember,
                Crest,
                Porcelain,
                0.057,
                0.107,
                V::new(0.065, 0.037, 0.17),
            )),
        ),
        HeavyGun => (
            V::new(1.52, 1.31, 1.16),
            Some((
                "Heavy cowl",
                Midnight,
                Stream,
                Ember,
                0.066,
                0.103,
                V::new(0.103, 0.053, 0.193),
            )),
        ),
        GarrisonRifle => (
            V::new(1.24, 1.16, 1.4),
            Some((
                "Garrison action",
                Brass,
                Wing,
                Midnight,
                0.077,
                0.085,
                V::new(0.082, 0.045, 0.16),
            )),
        ),
    };
    let root = commands
        .spawn((
            ChildOf(socket),
            GunVisual(id, V::new(0., 0.047, 0.245)),
            WorldAssetRoot(assets.carbine.clone()),
            Transform::from_scale(scale),
            Visibility::Inherited,
        ))
        .id();
    if let Some((label, finish, shape, stripe, y, z, size)) = trim {
        let at = V::new(0., y, z);
        assets
            .parts
            .trim(commands, root, label, (finish, shape), at, size);
        assets.parts.trim(
            commands,
            root,
            "Index stripe",
            (stripe, Wing),
            at + V::new(0., -0.004, 0.006),
            V::new(size.x * 1.1, size.y * 0.43, size.z * 0.87),
        );
    }
    if dress.secondary.sidearm().is_some() {
        let length = if dress.secondary == Secondary::SuppressedPistol {
            1.44
        } else {
            1.
        };
        let root = commands
            .spawn((
                ChildOf(socket),
                Sidearm,
                GunVisual(id, super::PISTOL.muzzle),
                Transform::from_scale(V::new(1., 1., length)),
                Visibility::Hidden,
            ))
            .id();
        super::PISTOL.spawn(commands, assets, root, Transform::IDENTITY);
        let accent = if dress.secondary == Secondary::SedativePistol {
            Jade
        } else {
            Brass
        };
        assets.parts.trim(
            commands,
            root,
            "Sidearm enamel",
            (accent, Wing),
            V::new(0., 0.04, 0.048),
            V::new(0.032, 0.017, 0.086),
        );
    }
}

fn pouch(item: Belt) -> Option<(Finish, Vec3)> {
    use Belt::*;
    let tube = V::new(0.047, 0.084, 0.047);
    let vial = V::new(0.031, 0.076, 0.031);
    let case = V::new(0.056, 0.063, 0.042);
    Some(match item {
        None => return Option::None,
        SteamCanister => (Porcelain, tube),
        FoamCanister => (Jade, tube),
        FlashCanister => (Brass, tube),
        GasCanister => (Plum, tube),
        WaterCanister => (Glass, tube),
        FieldStim => (Ember, vial),
        Tonic => (Jade, vial),
        WardingChalk => (Porcelain, vial),
        GagOrder => (Plum, case),
        BreachingCharge => (Brass, case),
        ShapedCharge => (Ember, case),
        DecoySpeaker => (Midnight, case),
        SpareCell => (Glass, case),
        CrowdStunner => (Ember, tube),
        MainsKey => (Brass, vial),
        KeystoneCharge => (Porcelain, case),
        MasterSeal => (Jade, case),
        DaylightLamp => (Midnight, tube),
        StandInProjector => (Glass, vial),
        Litany => (Plum, vial),
        HomeCharge => (Plum, V::new(0.06, 0.071, 0.045)),
        LastStand => (Porcelain, V::new(0.026, 0.084, 0.05)),
    })
}

pub(super) fn belts(
    mut commands: Commands,
    sim: Res<BattleSim>,
    assets: Option<Res<UnitAssets>>,
    mut belts: Query<(Entity, &mut BeltMount)>,
) {
    let (Some(battle), Some(assets)) = (sim.battle(), assets) else {
        return;
    };
    for (entity, mut belt) in &mut belts {
        let Some(unit) = battle.unit(belt.unit) else {
            continue;
        };
        let worn = [Pouch::First, Pouch::Second].map(|slot| unit.belt_slot(slot));
        if worn == belt.worn {
            continue;
        }
        belt.worn = worn;
        commands.entity(entity).despawn_related::<Children>();
        for (item, side) in worn.into_iter().zip([-1., 1.]) {
            let Some((ink, size)) = pouch(item) else {
                continue;
            };
            let pos = V::new(0.069, 0.005, side * 0.079);
            assets
                .parts
                .piece(&mut commands, entity, "Belt item", ink, pos, size);
            assets.parts.piece(
                &mut commands,
                entity,
                "Belt clasp",
                Midnight,
                pos + V::Y * 0.014,
                V::new(size.x + 0.004, 0.011, size.z + 0.004),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_filled_pouch_has_a_distinct_shape_and_finish() {
        let mut badges = std::collections::BTreeSet::new();
        for item in Belt::ALL {
            let badge = pouch(item);
            assert_eq!(badge.is_none(), item == Belt::None);
            if let Some((finish, size)) = badge {
                assert!(badges.insert((finish as usize, size.to_array().map(f32::to_bits))));
            }
        }
    }
}
