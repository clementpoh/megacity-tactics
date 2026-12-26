//! What each gang and private force wears (ADR 0053). The clothes, headgear and patches sit
//! on the shared gunman, so every group keeps the same rig and animations. The outline differs
//! as well as the colour, because colour alone fails for some players.
use bevy::gltf::GltfMaterialName;
use bevy::mesh::VertexAttributeValues;

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use sim::crews::Crew;
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::FRAC_PI_2;

use super::actors::{Actor, ActorLook};
use super::people::{Dye, color};
use crate::symbols::{PATCH_SHEET, PATCH_SHEET_SIZE, patch_rect};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Shape {
    Ball,
    Ring,
    Disc,
    Box,
}

/// One thing worn over the figure. Joints point +X forward and +Z to the figure's left.
struct Piece {
    joint: &'static str,
    shape: Shape,
    tint: u32,
    at: [f32; 3],
    size: [f32; 3],
    /// Turns about X, then Y, then Z.
    turn: [f32; 3],
}

const fn piece(
    joint: &'static str,
    shape: Shape,
    tint: u32,
    at: [f32; 3],
    size: [f32; 3],
) -> Piece {
    Piece {
        joint,
        shape,
        tint,
        at,
        size,
        turn: [0.; 3],
    }
}

const fn turned(piece: Piece, turn: [f32; 3]) -> Piece {
    Piece { turn, ..piece }
}

struct Outfit {
    coat: u32,
    trousers: u32,
    hood: u32,
    scarf: u32,
    /// The sling, wrist wraps and pouches.
    webbing: u32,
    /// Parts of the gunman this group does without.
    without: &'static [&'static str],
    pieces: &'static [Piece],
    /// Exposed face of the carrier in chest space, including its lateral offset.
    back: [f32; 3],
}

use Shape::{Ball, Box as Block, Disc, Ring};

const STRAW: u32 = 0xe0c078;
const BRASS: u32 = 0xc79a3e;
const STEEL: u32 = 0x8b9388;
const SILVER: u32 = 0xc9ccd8;

/// A bowler, a cream scarf and the ledger: a collector dressed for a visit. The wide hat band
/// separates this dark outfit from Quiet Hours without colour.
const TALLYMEN: Outfit = Outfit {
    coat: 0x6e2b2b,
    trousers: 0x2f2a2e,
    hood: 0x2a2426,
    scarf: 0xe2cfa0,
    webbing: 0x4a3226,
    without: &["right_plate", "pack", "left_knee", "right_knee"],
    pieces: &[
        piece(
            "head",
            Ball,
            0x1c1719,
            [0., 0.140, 0.],
            [0.110, 0.009, 0.098],
        ),
        piece(
            "head",
            Ball,
            0x1c1719,
            [0., 0.150, 0.],
            [0.073, 0.078, 0.069],
        ),
        piece(
            "head",
            Disc,
            0xe2cfa0,
            [0., 0.157, 0.],
            [0.075, 0.013, 0.075],
        ),
        piece(
            "chest",
            Block,
            0x4a3226,
            [-0.041, -0.083, 0.],
            [0.033, 0.084, 0.055],
        ),
        piece(
            "chest",
            Block,
            0x7a3f2a,
            [-0.063, -0.124, 0.],
            [0.030, 0.080, 0.110],
        ),
        piece(
            "chest",
            Block,
            0xe9dcbc,
            [-0.063, -0.127, 0.],
            [0.020, 0.080, 0.104],
        ),
    ],
    back: [-0.060, -0.025, 0.],
};

/// Yellow oilskins, rubber waders and a coil of stolen hose.
const SUMPERS: Outfit = Outfit {
    coat: 0xd9ab35,
    trousers: 0x33464a,
    hood: 0xd9ab35,
    scarf: 0x33464a,
    webbing: 0x33464a,
    without: &["right_plate", "pack"],
    pieces: &[
        // A sou'wester, low at the back to keep the drips off.
        turned(
            piece(
                "head",
                Ball,
                0xe8bd45,
                [-0.029, 0.128, 0.],
                [0.126, 0.012, 0.099],
            ),
            [0., 0., 0.28],
        ),
        piece(
            "head",
            Ball,
            0xe8bd45,
            [0., 0.140, 0.],
            [0.070, 0.052, 0.072],
        ),
        // The coil has an open centre. Catch both loops on a canvas crosspiece.
        piece(
            "chest",
            Block,
            0x33464a,
            [-0.049, -0.037, 0.],
            [0.044, 0.023, 0.15],
        ),
        turned(
            piece(
                "chest",
                Ring,
                0xa8472c,
                [-0.060, -0.037, 0.],
                [0.082, 0.120, 0.082],
            ),
            [0., 0., FRAC_PI_2],
        ),
        turned(
            piece(
                "chest",
                Ring,
                0xbd5535,
                [-0.074, -0.037, 0.],
                [0.078, 0.120, 0.078],
            ),
            [0., 0., FRAC_PI_2],
        ),
    ],
    back: [-0.075, -0.037, 0.],
};

/// A wide straw hat, an orange float vest and somebody else's crate.
const FERRYMEN: Outfit = Outfit {
    coat: 0x2d6470,
    trousers: 0x8c7c5e,
    hood: 0x27474f,
    scarf: 0xd9682f,
    webbing: 0xd9682f,
    without: &["right_plate", "pack"],
    pieces: &[
        piece("head", Ball, STRAW, [0., 0.140, 0.], [0.137, 0.012, 0.129]),
        piece(
            "head",
            Disc,
            0xead096,
            [0., 0.158, 0.],
            [0.068, 0.026, 0.068],
        ),
        piece(
            "head",
            Disc,
            0x2d6470,
            [0., 0.146, 0.],
            [0.070, 0.007, 0.070],
        ),
        piece(
            "chest",
            Block,
            0xa9794a,
            [-0.091, -0.030, 0.],
            [0.080, 0.150, 0.165],
        ),
        piece(
            "chest",
            Block,
            0x6b4526,
            [-0.091, 0.020, 0.],
            [0.086, 0.016, 0.171],
        ),
        piece(
            "chest",
            Block,
            0x6b4526,
            [-0.091, -0.080, 0.],
            [0.086, 0.016, 0.171],
        ),
    ],
    back: [-0.132, -0.030, 0.],
};

/// A smooth helmet, silver shoulders and nothing that rattles. The silver is large enough to
/// separate this dark outfit from the Tallymen without colour.
const QUIET_HOURS: Outfit = Outfit {
    coat: 0x2f2e4e,
    trousers: 0x232238,
    hood: 0x232238,
    scarf: SILVER,
    webbing: 0x55537a,
    without: &[
        "pack",
        "left_filter",
        "right_filter",
        "intake",
        "right_plate",
    ],
    pieces: &[
        piece(
            "head",
            Ball,
            0x33325a,
            [-0.004, 0.118, 0.],
            [0.076, 0.076, 0.077],
        ),
        piece(
            "head",
            Ball,
            SILVER,
            [-0.004, 0.140, 0.],
            [0.074, 0.062, 0.016],
        ),
        turned(
            piece(
                "chest",
                Ball,
                SILVER,
                [-0.004, 0.064, 0.092],
                [0.055, 0.022, 0.059],
            ),
            [0.5, 0., 0.],
        ),
        turned(
            piece(
                "chest",
                Ball,
                SILVER,
                [-0.004, 0.064, -0.092],
                [0.055, 0.022, 0.059],
            ),
            [-0.5, 0., 0.],
        ),
    ],
    back: [-0.060, -0.025, 0.],
};

/// A founders' era kettle helmet with a red crest, cross-belts and a blanket roll.
const OLD_GARRISON: Outfit = Outfit {
    coat: 0x77713f,
    trousers: 0x4c432f,
    hood: 0x4c432f,
    scarf: 0xa33a2c,
    webbing: 0xe6dcc0,
    without: &[],
    pieces: &[
        piece("head", Ball, STEEL, [0., 0.134, 0.], [0.100, 0.012, 0.094]),
        piece("head", Ball, STEEL, [0., 0.140, 0.], [0.072, 0.060, 0.072]),
        piece(
            "head",
            Ball,
            0xb33a2a,
            [-0.010, 0.204, 0.],
            [0.062, 0.026, 0.012],
        ),
        turned(
            piece(
                "chest",
                Ball,
                BRASS,
                [-0.004, 0.066, 0.092],
                [0.034, 0.011, 0.038],
            ),
            [0.5, 0., 0.],
        ),
        turned(
            piece(
                "chest",
                Disc,
                0xa99b78,
                [-0.063, 0.047, 0.],
                [0.039, 0.128, 0.039],
            ),
            [FRAC_PI_2, 0., 0.],
        ),
    ],
    back: [-0.089, -0.041, 0.031],
};

fn outfit(crew: Crew) -> &'static Outfit {
    match crew {
        Crew::Tallymen => &TALLYMEN,
        Crew::Sumpers => &SUMPERS,
        Crew::Ferrymen => &FERRYMEN,
        Crew::QuietHours => &QUIET_HOURS,
        Crew::OldGarrison => &OLD_GARRISON,
    }
}

// The coat sits about 0.052 behind the chest at the shoulder blades.
// Sink the inner edge into the fabric, including when the spine bends.
const SEAT: f32 = -0.031;
const BREAST: Vec3 = Vec3::new(0.076, 0.004, -0.036);
const PATCH_LIFT: f32 = 0.001;

impl Outfit {
    fn mounts(&self) -> [Piece; 2] {
        let [face, y, z] = self.back;
        let depth = SEAT - face;
        // A cloth badge base bridges the curved coat and the flat patch.
        // The larger carriers also seat the ledger, coil, crate and blanket.
        [
            turned(
                piece(
                    "chest",
                    Disc,
                    self.webbing,
                    [face + depth * 0.5, y, z],
                    [0.047, depth * 0.5, 0.047],
                ),
                [0., 0., FRAC_PI_2],
            ),
            turned(
                piece(
                    "chest",
                    Disc,
                    self.coat,
                    [BREAST.x - 0.016, BREAST.y, BREAST.z],
                    [0.024, 0.016, 0.024],
                ),
                [0., 0., FRAC_PI_2],
            ),
        ]
    }

    /// The dye for a part, or `None` where the group keeps the gunman's own.
    fn dye(&self, part: &str, material: &str) -> Option<u32> {
        Some(match (part, material) {
            ("hood" | "cowl", _) => self.hood,
            ("scarf", _) => self.scarf,
            (_, "uniform") => self.coat,
            (_, "trousers") => self.trousers,
            (_, "canvas webbing") => self.webbing,
            _ => return None,
        })
    }
}

/// Meshes and materials shared by everyone in a patrol.
#[derive(Default)]
pub(crate) struct Wardrobe {
    shapes: HashMap<Shape, Handle<Mesh>>,
    colors: HashMap<u32, Handle<StandardMaterial>>,
    patches: BTreeMap<Crew, Handle<Mesh>>,
    cloth: Option<Handle<StandardMaterial>>,
}

/// A square of the patch sheet, one unit wide and facing +Z.
fn patch(crew: Crew) -> Mesh {
    let mut mesh = Rectangle::new(1., 1.).mesh().build();
    let rect = patch_rect(crew);
    if let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        for uv in uvs {
            *uv = ((rect.min + rect.size() * Vec2::from(*uv)) / PATCH_SHEET_SIZE).into();
        }
    }
    mesh
}

pub(crate) fn bind(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    (sim, server): (
        Option<Res<crate::battle_view::BattleSim>>,
        Option<Res<AssetServer>>,
    ),
    looks: Query<&ActorLook>,
    (children, names): (Query<&Children>, Query<&Name>),
    surfaces: Query<(&GltfMaterialName, &ChildOf)>,
    (mut meshes, mut materials, mut shared): (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        Local<Wardrobe>,
    ),
) {
    let actor = event.entity;
    if !looks.get(actor).is_ok_and(|look| look.0 == Actor::Enemy) {
        return;
    }
    let Some(crew) = sim.and_then(|s| s.battle()?.crew()) else {
        return;
    };
    let outfit = outfit(crew);
    let named = |e: Entity| names.get(e).map_or("", |n| n.as_str());
    for node in children.iter_descendants(actor) {
        if outfit.without.contains(&named(node)) {
            commands.entity(node).insert(Visibility::Hidden);
        }
        if let Ok((material, parent)) = surfaces.get(node)
            && let Some(dye) = outfit.dye(named(parent.parent()), &material.0)
        {
            commands.entity(node).insert(Dye(dye));
        }
    }
    let joint = |label: &str| {
        children
            .iter_descendants(actor)
            .find(|&e| named(e) == label)
    };
    for piece in outfit.pieces.iter().chain(&outfit.mounts()) {
        let Some(joint) = joint(piece.joint) else {
            continue;
        };
        let mesh = shared.shapes.entry(piece.shape).or_insert_with(|| {
            meshes.add(match piece.shape {
                Ball => Sphere::new(1.).mesh().uv(20, 12),
                Ring => Torus::new(0.84, 1.).into(),
                Disc => Cylinder::new(1., 2.).into(),
                Block => Cuboid::from_length(1.).into(),
            })
        });
        let mesh = mesh.clone();
        let material = shared.colors.entry(piece.tint).or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: color(piece.tint),
                perceptual_roughness: 0.7,
                ..default()
            })
        });
        let [x, y, z] = piece.turn;
        commands.spawn((
            ChildOf(joint),
            Name::new(format!("{crew:?} kit")),
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(piece.at.into())
                .with_scale(piece.size.into())
                .with_rotation(Quat::from_euler(EulerRot::ZYX, z, y, x)),
        ));
    }
    let (Some(server), Some(chest)) = (server, joint("chest")) else {
        return;
    };
    let mesh = (shared.patches.entry(crew))
        .or_insert_with(|| meshes.add(patch(crew)))
        .clone();
    let cloth = shared.cloth.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            base_color_texture: Some(server.load(PATCH_SHEET)),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.9,
            ..default()
        })
    });
    // One on the back, where the player sees it from the usual camera, and one on the breast.
    for (at, size, heading) in [
        (
            Vec3::from(outfit.back) - Vec3::X * PATCH_LIFT,
            0.100,
            -FRAC_PI_2,
        ),
        (BREAST + Vec3::X * PATCH_LIFT, 0.050, FRAC_PI_2),
    ] {
        commands.spawn((
            ChildOf(chest),
            Name::new(format!("{crew:?} patch")),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(cloth.clone()),
            Transform::from_translation(at)
                .with_scale(Vec3::splat(size))
                .with_rotation(Quat::from_rotation_y(heading)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_bases_reach_the_coat_and_end_at_the_badge() {
        for crew in Crew::ALL {
            let outfit = outfit(crew);
            let [back, front] = outfit.mounts();
            for (mount, face, direction) in
                [(back, outfit.back, -1.), (front, BREAST.to_array(), 1.)]
            {
                let [x, y, z] = mount.at;
                assert_eq!([y, z], [face[1], face[2]]);
                assert!((x + direction * mount.size[1] - face[0]).abs() < 1e-6);
                assert!((x - direction * mount.size[1]).abs() < 0.05, "{crew:?}");
            }
        }
    }

    #[test]
    fn every_outfit_fits_the_gunman_and_shows_its_own_patch() {
        let glb = include_bytes!("../../assets/models/enemy.glb");
        let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let doc: serde_json::Value = serde_json::from_slice(&glb[20..20 + n]).unwrap();
        let nodes = doc["nodes"].as_array().unwrap();
        let known = |part: &str| nodes.iter().any(|node| node["name"] == part);
        for crew in Crew::ALL {
            let outfit = outfit(crew);
            for part in outfit.without {
                assert!(known(part), "{crew:?} hides a missing {part}");
                assert!(
                    !matches!(
                        *part,
                        "head" | "mask" | "hood" | "outer_coat" | "left_armband"
                    ),
                    "{crew:?} must keep {part}"
                );
            }
            let mut hat = false;
            for piece in outfit.pieces {
                assert!(known(piece.joint), "{crew:?} hangs kit on {}", piece.joint);
                if piece.joint == "head" {
                    hat = true;
                    // The lowest ceiling leaves 1.286 tiles, and the head joint is at 0.654.
                    assert!(0.654 + piece.at[1] + piece.size[1] < 1., "{crew:?}");
                }
            }
            assert!(hat, "{crew:?} needs its own outline from above");
            let mesh = patch(crew);
            let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("a patch without texture coordinates");
            };
            let rect = patch_rect(crew);
            for uv in uvs {
                let at = Vec2::from(*uv) * PATCH_SHEET_SIZE;
                assert!(rect.inflate(0.01).contains(at), "{crew:?}");
            }
        }
        let coats: std::collections::BTreeSet<_> =
            Crew::ALL.into_iter().map(|c| outfit(c).coat).collect();
        assert_eq!(coats.len(), Crew::ALL.len());
    }
}
