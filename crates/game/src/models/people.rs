//! Wardrobe and head details sit on the shared civilian rig. Identity only
//! uses the public id and occupation, including before a Window turns.
use std::collections::HashMap;

use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use super::actors::{Actor, ActorLook};
use super::motion::{Bystander, rig};
use crate::battle_view::{CivilianMarker, UnitMarker, civilian_look};

#[derive(Clone, Copy)]
enum Hair {
    Waves,
    Knot,
    Crop,
    Bob,
    Curls,
    Brim,
    Cap,
}

struct Profile {
    height: f32,
    width: f32,
    face: f32,
    skin: u32,
    hair: u32,
    coat: u32,
    pants: u32,
    style: Hair,
    glasses: bool,
    scarf: bool,
}

impl Profile {
    fn for_person(marker: &CivilianMarker) -> Self {
        use Hair::*;
        let id = marker.0.0;
        if marker.2.staff {
            return if id.is_multiple_of(2) {
                Self {
                    height: 1.03,
                    width: 1.03,
                    face: 1.02,
                    skin: 0x89583e,
                    hair: 0x282022,
                    coat: 0,
                    pants: 0,
                    style: Cap,
                    glasses: false,
                    scarf: false,
                }
            } else {
                Self {
                    height: 0.94,
                    width: 0.95,
                    face: 0.92,
                    skin: 0xd6a27e,
                    hair: 0x968580,
                    coat: 0,
                    pants: 0,
                    style: Cap,
                    glasses: true,
                    scarf: false,
                }
            };
        }
        match id.wrapping_sub(1) % 6 {
            0 => Self {
                height: 1.03,
                width: 1.04,
                face: 1.02,
                skin: 0xbf8868,
                hair: 0x442e24,
                coat: 0x627e73,
                pants: 0xb29a76,
                style: Waves,
                glasses: false,
                scarf: false,
            },
            1 => Self {
                height: 0.93,
                width: 1.08,
                face: 1.10,
                skin: 0x90553a,
                hair: 0x291e20,
                coat: 0xc38048,
                pants: 0x3e4953,
                style: Curls,
                glasses: false,
                scarf: true,
            },
            2 => Self {
                height: 0.97,
                width: 0.91,
                face: 0.93,
                skin: 0xe6b996,
                hair: 0xb3aaa2,
                coat: 0x586d88,
                pants: 0x66504c,
                style: Knot,
                glasses: true,
                scarf: false,
            },
            3 => Self {
                height: 1.06,
                width: 1.13,
                face: 1.12,
                skin: 0x7b4832,
                hair: 0x251b18,
                coat: 0x825957,
                pants: 0x4a5758,
                style: Crop,
                glasses: true,
                scarf: false,
            },
            4 => Self {
                height: 0.96,
                width: 0.94,
                face: 0.96,
                skin: 0xc68559,
                hair: 0x6c3926,
                coat: 0x78895c,
                pants: 0x5d4841,
                style: Bob,
                glasses: false,
                scarf: true,
            },
            _ => Self {
                height: 1.,
                width: 1.02,
                face: 1.,
                skin: 0xe0ac86,
                hair: 0x59453e,
                coat: 0x456a74,
                pants: 0x99886a,
                style: Brim,
                glasses: false,
                scarf: false,
            },
        }
    }
}

fn color(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

#[derive(Component)]
pub(crate) struct Dye(u32);

type Finishes = HashMap<(AssetId<StandardMaterial>, u32), Handle<StandardMaterial>>;

// Retain the fabric weave and roughness maps. The scene may arrive before
// the original material, so retry until it can be copied.
pub(crate) fn dye(
    mut commands: Commands,
    mut parts: Query<(Entity, &Dye, &mut MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: Local<Finishes>,
) {
    for (entity, dye, mut handle) in &mut parts {
        let key = (handle.id(), dye.0);
        handle.0 = match cache.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.get().clone(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let Some(mut variant) = materials.get(&handle.0).cloned() else {
                    continue;
                };
                variant.base_color = color(dye.0);
                entry.insert(materials.add(variant)).clone()
            }
        };
        commands.entity(entity).remove::<Dye>();
    }
}

#[derive(Default)]
pub(crate) struct Accessories {
    shapes: Option<[Handle<Mesh>; 3]>,
    colors: HashMap<u32, Handle<StandardMaterial>>,
}

pub(crate) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    (people, sim): (
        Query<&CivilianMarker>,
        Option<Res<crate::battle_view::BattleSim>>,
    ),
    units: Query<(&ActorLook, &UnitMarker)>,
    (children, names): (Query<&Children>, Query<&Name>),
    surfaces: Query<(&GltfMaterialName, &ChildOf)>,
    (mut meshes, mut materials, mut shared): (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        Local<Accessories>,
    ),
) {
    let actor = event.entity;
    // A turned unit is gone from the live crowd. Recover its public
    // wardrobe from the initial roster, even if its scene loads late.
    let turned = units
        .get(actor)
        .ok()
        .filter(|(look, _)| look.0 == Actor::Window);
    let responder = units.get(actor).ok().and_then(|(_, marker)| {
        let unit = sim.as_ref()?.start().battle()?.unit(marker.0)?;
        let sim::battle::Side::Faction(f) = unit.side() else {
            return None;
        };
        Some((f, *marker))
    });
    let Some(marker) = people.get(actor).copied().ok().or_else(|| {
        if let Some((_, u)) = responder {
            return Some(CivilianMarker(
                sim::civilians::CivilianId(u.0.0),
                u.1,
                crate::battle_view::CivilianLook {
                    staff: true,
                    press: false,
                    state: crate::battle_view::CivilianState::Calm,
                },
            ));
        }
        let (_, unit) = turned?;
        let id = sim::civilians::CivilianId(unit.0.0.checked_sub(sim::windows::WINDOW_UNIT_BASE)?);
        let person = sim.as_ref()?.start().battle()?.crowd().get(id)?;
        Some(CivilianMarker(id, person.pos(), civilian_look(person)))
    }) else {
        return;
    };
    if marker.2.press {
        return;
    }
    let mut p = Profile::for_person(&marker);
    let marshal = sim.as_ref().and_then(|s| s.battle()).and_then(|b| {
        let officer = match responder {
            Some((f, _)) => f == sim::sites::PAX,
            None => b.team()?.is_pax_officer(marker.0),
        };
        officer.then_some(b.protection()?.tier)
    });
    let orchard = sim.is_some_and(|s| s.is_orchard());
    let supervisor = orchard && marker.2.staff;
    if orchard && !marker.2.staff {
        // Wardrobe follows public roles only. A commuter's nature is private.
        match marker.0.0 {
            2 => {
                p.coat = 0xd99234;
                p.pants = 0x306c62;
            }
            3 => {
                p.coat = 0x803e55;
                p.hair = 0xc6b6a4;
            }
            4 => {
                p.coat = 0xb5593c;
                p.hair = 0xa09385;
            }
            5 => p.coat = 0x899066,
            6 => {
                p.coat = 0x324764;
                p.pants = 0x384155;
            }
            _ => {}
        }
    }
    let free_hand = matches!(p.style, Hair::Curls | Hair::Crop | Hair::Brim);
    let (root, face, chest, scale) = if turned.is_some() {
        let part = |label: &str| {
            children
                .iter_descendants(actor)
                .find(|&e| names.get(e).is_ok_and(|n| n.as_str() == label))
        };
        let (Some(root), Some(head), Some(chest)) =
            (part("window_cast"), part("human_face"), part("window_body"))
        else {
            return;
        };
        if !matches!(p.style, Hair::Waves | Hair::Bob)
            && let Some(lock) = part("forelock")
        {
            commands.entity(lock).insert(Visibility::Hidden);
        }
        // Accessories are in BoneDry's +X-forward joint space. The rigid
        // Window rig uses +Z forward and shares a single bind space.
        let mut socket = |parent, height| {
            commands
                .spawn((
                    ChildOf(parent),
                    Visibility::Inherited,
                    Transform::from_xyz(0., height, -0.012)
                        .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
                ))
                .id()
        };
        (
            root,
            socket(head, 0.254),
            socket(chest, 0.181),
            Vec3::new(p.width, p.height, 1.),
        )
    } else {
        let Some((root, bones)) = rig(actor, &children, &names) else {
            return;
        };
        Bystander::bind(&mut commands, actor, root, bones, &names, free_hand);
        let joint = |label: &str| {
            bones
                .iter()
                .find(|&b| names.get(b).is_ok_and(|n| n.as_str() == label))
        };
        let (Some(head), Some(chest)) = (joint("head"), joint("chest")) else {
            return;
        };
        // Scale the face about the neck without touching the head's keyed transform.
        let face = commands
            .spawn((
                ChildOf(head),
                Name::new("Face proportions"),
                Visibility::Inherited,
                Transform::from_scale(Vec3::new(p.face.sqrt(), 1., p.face / p.width)),
            ))
            .id();
        if let Ok(parts) = children.get(head) {
            for node in parts.iter() {
                commands.entity(node).insert(ChildOf(face));
                if let Ok(name) = names.get(node) {
                    let hide = match name.as_str() {
                        "forelock" => !matches!(p.style, Hair::Waves | Hair::Bob),
                        "bun" => marker.2.staff && !p.glasses,
                        _ => false,
                    };
                    if hide {
                        commands.entity(node).insert(Visibility::Hidden);
                    }
                }
            }
        }
        (root, face, chest, Vec3::new(1., p.height, p.width))
    };
    commands
        .entity(root)
        .insert(Transform::from_scale(scale).with_translation(Vec3::Y * (0.4 * (p.height - 1.))));
    for node in children.iter_descendants(root) {
        if free_hand
            && names.get(node).is_ok_and(|n| {
                matches!(
                    n.as_str(),
                    "satchel" | "satchel_flap" | "satchel_clasp" | "strap"
                )
            })
        {
            commands.entity(node).insert(Visibility::Hidden);
        }
        let Ok((material, parent)) = surfaces.get(node) else {
            continue;
        };
        let name = names.get(parent.parent()).map_or("", |n| n.as_str());
        let pigment = match material.0.as_str() {
            "skin" => p.skin,
            "lips" => u32::from_be_bytes(color(p.skin).darker(0.12).to_srgba().to_u8_array()) >> 8,
            "hair" if !name.ends_with("_eye") && !name.ends_with("_lid") => p.hair,
            "uniform" if marshal.is_some() => 0x18374d,
            "uniform" if responder.is_some() => 0x61355b,
            "trousers" if responder.is_some() => 0x322337,
            "trousers" if marshal.is_some() => 0x122838,
            "uniform" if supervisor => 0xc88930,
            "trousers" if supervisor => 0x95632e,
            "uniform" if !marker.2.staff => p.coat,
            "trousers" if !marker.2.staff => p.pants,
            _ => continue,
        };
        commands.entity(node).insert(Dye(pigment));
    }
    let [oval, ring, disc] = shared
        .shapes
        .get_or_insert_with(|| {
            [
                meshes.add(Sphere::new(1.).mesh().uv(16, 10)),
                meshes.add(Torus::new(0.84, 1.)),
                meshes.add(Cylinder::new(1., 2.)),
            ]
        })
        .clone();
    let mut add = |parent, label: &'static str, shape: &Handle<Mesh>, tint, at, size, rotation| {
        let mat = shared
            .colors
            .entry(tint)
            .or_insert_with(|| materials.add(color(tint)))
            .clone();
        commands.spawn((
            ChildOf(parent),
            Name::new(label),
            Mesh3d(shape.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(at)
                .with_scale(size)
                .with_rotation(rotation),
        ));
    };
    let v = Vec3::new;
    let straight = Quat::IDENTITY;
    if let Some(tier) = marshal {
        let stripe = crate::city::fittings::ribbon(tier);
        add(
            face,
            "Pax service band",
            &disc,
            stripe,
            v(0., 0.114, 0.),
            v(0.082, 0.013, 0.079),
            straight,
        );
        for side in [-1., 1.] {
            add(
                chest,
                "Pax epaulette",
                &oval,
                stripe,
                v(0., 0.098, side * 0.107),
                v(0.061, 0.021, 0.047),
                straight,
            );
        }
    }
    if supervisor {
        add(
            face,
            "Helmet brim",
            &oval,
            0xe6a329,
            v(0.006, 0.13, 0.),
            v(0.099, 0.009, 0.084),
            straight,
        );
        add(
            face,
            "Hard hat",
            &oval,
            0xf8bc38,
            v(0., 0.135, 0.),
            v(0.073, 0.049, 0.067),
            straight,
        );
        add(
            chest,
            "Lift key bow",
            &ring,
            0xffb32d,
            v(0.069, 0.059, 0.042),
            v(0.017, 0.015, 0.017),
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        );
        add(
            chest,
            "Lift key",
            &disc,
            0xffb32d,
            v(0.069, 0.026, 0.042),
            v(0.005, 0.026, 0.005),
            straight,
        );
    }
    match p.style {
        Hair::Curls => {
            for i in 0..11 {
                let a = i as f32 * 2.4;
                add(
                    face,
                    "Curls",
                    &oval,
                    p.hair,
                    v(
                        -0.002 + 0.04 * a.cos(),
                        0.13 + 0.008 * (2. * a).sin(),
                        0.037 * a.sin(),
                    ),
                    v(0.026, 0.028, 0.024),
                    straight,
                );
            }
            add(
                face,
                "Crown",
                &oval,
                p.hair,
                v(0., 0.145, 0.),
                v(0.041, 0.027, 0.04),
                straight,
            );
        }
        Hair::Knot => {
            add(
                face,
                "Chignon",
                &oval,
                p.hair,
                v(-0.057, 0.12, 0.),
                v(0.033, 0.036, 0.031),
                straight,
            );
            add(
                face,
                "Hair pin",
                &disc,
                0xd3a451,
                v(-0.059, 0.122, 0.),
                v(0.003, 0.042, 0.003),
                Quat::from_rotation_x(1.1),
            );
        }
        Hair::Brim => {
            add(
                face,
                "Sun hat",
                &oval,
                0xc3975d,
                v(0., 0.128, 0.),
                v(0.098, 0.008, 0.087),
                straight,
            );
            add(
                face,
                "Hat crown",
                &oval,
                0xedca8a,
                v(-0.002, 0.139, 0.),
                v(0.065, 0.036, 0.056),
                straight,
            );
            add(
                face,
                "Hat band",
                &disc,
                0x724632,
                v(0., 0.137, 0.),
                v(0.066, 0.005, 0.057),
                straight,
            );
        }
        Hair::Bob => {
            for side in [-1., 1.] {
                add(
                    face,
                    "Bob",
                    &oval,
                    p.hair,
                    v(-0.011, 0.085, side * 0.039),
                    v(0.043, 0.052, 0.016),
                    Quat::from_rotation_z(-0.16),
                );
            }
        }
        Hair::Crop => add(
            face,
            "Short beard",
            &oval,
            p.hair,
            v(0.031, 0.044, 0.),
            v(0.025, 0.017, 0.029),
            straight,
        ),
        Hair::Cap | Hair::Waves => {}
    }
    if p.glasses {
        for side in [-1., 1.] {
            add(
                face,
                "Spectacles",
                &ring,
                0x453832,
                v(0.059, 0.09, side * 0.018),
                v(0.014, 0.012, 0.016),
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            );
        }
        add(
            face,
            "Bridge",
            &oval,
            0x453832,
            v(0.061, 0.091, 0.),
            v(0.002, 0.002, 0.008),
            straight,
        );
    }
    if p.scarf {
        add(
            chest,
            "Scarf",
            &ring,
            0xf0cc91,
            v(0.008, 0.062, 0.),
            v(0.057, 0.12, 0.066),
            Quat::from_rotation_z(-0.18),
        );
        add(
            chest,
            "Scarf tail",
            &oval,
            0xe5ae64,
            v(0.073, 0.023, -0.025),
            v(0.01, 0.064, 0.02),
            Quat::from_rotation_z(0.18),
        );
    }
}
