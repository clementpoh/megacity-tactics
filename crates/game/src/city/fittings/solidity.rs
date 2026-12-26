//! A wall that is drawn must also be a wall on the map. Movement and sight read
//! the grid alone, so a model with sides on a walkable cell can be walked and
//! seen through. This check measures the finished models of every map.
//!
//! Each model is probed from the middle of its cell towards the four edges with
//! a sheet of rays the width of an agent, from the hip to the crown. An edge is
//! solid when most of the sheet is stopped. Posts, bars and open grilles pass.
//! Doors are checked standing open, and every map again with its walls broken.
//!
//! Props are left out. They stop movement and give cover, and sight passes over
//! them by rule (ADR 0007).
use super::*;
use crate::{battle_view::BattleSim, part_look, view::Storey};
use bevy::ecs::world::CommandQueue;
use sim::{grid::PartKind, path::is_standable, sites::Building};

/// Offsets across the body, in tiles. Agents are drawn about this wide.
const ACROSS: [f32; 5] = [-0.2, -0.1, 0., 0.1, 0.2];
/// Heights above the cell origin. The deck surface is at 0.165.
const HEIGHTS: [f32; 4] = [0.55, 0.7, 0.85, 1.];
/// Rays out of 20 that must be stopped before an edge reads as a wall.
const SOLID: u32 = 15;

const EDGES: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];
/// One bit per ray for each edge in `EDGES`.
type Shade4 = [u32; 4];

fn probe(mesh: &Mesh, pose: &Transform) -> Shade4 {
    let triangles = measure::triangles(mesh, pose);
    let mut out = [0; 4];
    for (edge, mask) in EDGES.iter().zip(&mut out) {
        let toward = Vec3::new(edge.0 as f32, 0., edge.1 as f32);
        let side = Vec3::new(-toward.z, 0., toward.x);
        for &[a, b, c] in &triangles {
            let mut bit = 0;
            for across in ACROSS {
                for height in HEIGHTS {
                    let from = side * across + Vec3::Y * height;
                    if hits(from, toward * 0.5, a, b, c) {
                        *mask |= 1 << bit;
                    }
                    bit += 1;
                }
            }
        }
    }
    out
}

/// Two-sided segment and triangle intersection.
fn hits(from: Vec3, along: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let (ab, ac) = (b - a, c - a);
    let p = along.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-9 {
        return false;
    }
    let s = from - a;
    let u = s.dot(p) / det;
    let q = s.cross(ab);
    let v = along.dot(q) / det;
    let t = ac.dot(q) / det;
    u >= 0. && v >= 0. && u + v <= 1. && (0. ..=1.).contains(&t)
}

/// Whether the map lets someone walk or see from `p` over this edge.
fn open(grid: &TileGrid, p: GridPos, edge: (i32, i32)) -> bool {
    let (Some(x), Some(y)) = (
        p.x.checked_add_signed(edge.0 as i16),
        p.y.checked_add_signed(edge.1 as i16),
    ) else {
        return false;
    };
    let q = GridPos { x, y, ..p };
    grid.in_bounds(q)
        && grid
            .get(q)
            .is_none_or(|part| part.kind != PartKind::Wall || grid.walk_door(q))
}

/// The triangles of an authored model, read straight from its file.
pub(super) fn authored(name: &str) -> Vec<(Mesh, Transform)> {
    use bevy::{
        asset::RenderAssetUsages,
        mesh::{Indices, PrimitiveTopology},
    };
    use serde_json::Value;
    let path = format!("{}/assets/models/{name}.glb", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let json: Value = serde_json::from_slice(&bytes[20..20 + word(12)]).unwrap();
    let buffer = &bytes[28 + word(12)..];
    let int = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    // Every authored model uses tightly packed buffers.
    let read = |accessor: &Value| {
        let a = &json["accessors"][int(accessor)];
        let view = &json["bufferViews"][int(&a["bufferView"])];
        assert!(
            view["byteStride"].is_null(),
            "{name} interleaves its vertices"
        );
        let start = int(&view["byteOffset"]) + int(&a["byteOffset"]);
        (&buffer[start..], int(&a["count"]), int(&a["componentType"]))
    };
    let floats = |v: &Value| -> Option<Vec<f32>> {
        Some(
            v.as_array()?
                .iter()
                .map(|f| f.as_f64().unwrap() as f32)
                .collect(),
        )
    };
    let mut out = Vec::new();
    let mut pending: Vec<_> = json["scenes"][int(&json["scene"])]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| (int(n), Transform::IDENTITY))
        .collect();
    while let Some((id, parent)) = pending.pop() {
        let node = &json["nodes"][id];
        let mut local = Transform::IDENTITY;
        if let Some(m) = floats(&node["matrix"]) {
            local = Transform::from_matrix(Mat4::from_cols_slice(&m));
        }
        if let Some(t) = floats(&node["translation"]) {
            local.translation = Vec3::from_slice(&t);
        }
        if let Some(r) = floats(&node["rotation"]) {
            local.rotation = Quat::from_slice(&r);
        }
        if let Some(s) = floats(&node["scale"]) {
            local.scale = Vec3::from_slice(&s);
        }
        let pose = parent * local;
        for child in node["children"].as_array().into_iter().flatten() {
            pending.push((int(child), pose));
        }
        if node["mesh"].is_null() {
            continue;
        }
        let primitives = json["meshes"][int(&node["mesh"])]["primitives"].as_array();
        for part in primitives.unwrap() {
            let (data, count, _) = read(&part["attributes"]["POSITION"]);
            let points: Vec<[f32; 3]> = (0..count)
                .map(|i| {
                    [0, 4, 8].map(|k| {
                        let at = i * 12 + k;
                        f32::from_le_bytes(data[at..at + 4].try_into().unwrap())
                    })
                })
                .collect();
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
            if !part["indices"].is_null() {
                let (data, count, kind) = read(&part["indices"]);
                let size = if kind == 5125 { 4 } else { 2 };
                let index = (0..count)
                    .map(|i| {
                        let mut word = [0; 4];
                        word[..size].copy_from_slice(&data[i * size..(i + 1) * size]);
                        u32::from_le_bytes(word)
                    })
                    .collect();
                mesh.insert_indices(Indices::U32(index));
            }
            out.push((mesh, pose));
        }
    }
    assert!(!out.is_empty(), "{name} has no geometry");
    out
}

struct Inspector {
    world: World,
    meshes: Assets<Mesh>,
    fittings: Fittings,
    kit: orchard::Kit,
    probed: std::collections::HashMap<(AssetId<Mesh>, [u32; 7]), Shade4>,
    scenes: BTreeMap<(crate::Scenery, [u32; 4]), Shade4>,
}

impl Inspector {
    fn new() -> Self {
        let mut meshes = Assets::default();
        let fittings = Fittings::new(&mut meshes, &mut Assets::default(), None, None);
        Self {
            world: World::new(),
            meshes,
            fittings,
            kit: default(),
            probed: default(),
            scenes: default(),
        }
    }

    /// Edges of the model that read as walls.
    fn solid(&mut self, plan: &Plan<'_>, pos: GridPos, visual: Visual) -> [bool; 4] {
        let fit = match visual.model {
            Model::Built(fit) => fit,
            Model::Scene(scene) => {
                // Finishes repaint a base model without changing its shape.
                let turn = visual.rotation.to_array().map(f32::to_bits);
                let mask = self.scenes.entry((scene, turn)).or_insert_with(|| {
                    let root = Transform::from_rotation(visual.rotation);
                    let mut all = [0; 4];
                    for (mesh, pose) in authored(scene.base().name()) {
                        for (all, one) in all.iter_mut().zip(probe(&mesh, &(root * pose))) {
                            *all |= one;
                        }
                    }
                    all
                });
                return mask.map(|rays| rays.count_ones() >= SOLID);
            }
        };
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &self.world);
        let mut entity = commands.spawn(Transform::from_rotation(visual.rotation));
        plan.install(
            &self.fittings,
            &mut self.kit,
            &mut self.meshes,
            &mut entity,
            pos,
            fit,
            visual.detail,
        );
        let root = entity.id();
        queue.apply(&mut self.world);
        let mut mask = [0; 4];
        let mut pending = vec![(root, Transform::IDENTITY)];
        while let Some((id, parent)) = pending.pop() {
            let entity = self.world.entity(id);
            let pose = parent * entity.get::<Transform>().copied().unwrap_or_default();
            if let Some(mesh) = entity.get::<Mesh3d>() {
                let r = pose.rotation.to_array().map(f32::to_bits);
                let t = pose.translation.to_array().map(f32::to_bits);
                let scaled = pose.scale != Vec3::ONE;
                let key = [r[0], r[1], r[2], r[3], t[0], t[1], t[2]];
                let model = self.meshes.get(mesh).expect("installed mesh");
                // Scaled badges are rare and never share a cache entry.
                let shade = if scaled {
                    probe(model, &pose)
                } else {
                    *self
                        .probed
                        .entry((mesh.id(), key))
                        .or_insert_with(|| probe(model, &pose))
                };
                for (all, one) in mask.iter_mut().zip(shade) {
                    *all |= one;
                }
            }
            if let Some(children) = entity.get::<Children>() {
                pending.extend(children.iter().map(|child| (child, pose)));
            }
        }
        self.world.entity_mut(root).despawn();
        mask.map(|rays| rays.count_ones() >= SOLID)
    }

    /// Every edge of a walkable cell that is drawn shut and left open by the rules.
    /// `plan` picks the models and `grid` decides what they allow.
    fn faults(&mut self, plan: Plan<'_>, grid: &TileGrid) -> Vec<String> {
        let mut out = Vec::new();
        for (p, part) in grid.iter() {
            let Some(part) = part else { continue };
            let (shape, shade) = part_look(part);
            let Some(mut visual) =
                plan.fit_out(p, Look::Part(shape, shade), || Detail::observe(grid, p))
            else {
                continue;
            };
            if !is_standable(grid, p) {
                // A door is a wall until someone opens it. Check the doorway.
                let Some(open) = visual.detail.opened() else {
                    continue;
                };
                visual.detail = open;
            }
            let solid = self.solid(&plan, p, visual);
            for (edge, _) in EDGES.iter().zip(solid).filter(|(_, solid)| *solid) {
                if open(grid, p, *edge) {
                    out.push(format!("{} at {p:?} towards {edge:?}", visual.name()));
                }
            }
        }
        out
    }
}

fn check(label: &str, eye: &mut Inspector, plan: Plan<'_>) {
    let mut faults = eye.faults(plan, plan.original);
    // Then with every wall and prop broken, since rubble can be walked over.
    let mut ruined = plan.original.clone();
    for (p, part) in plan.original.iter() {
        if part.is_some_and(sim::grid::MapPart::blocks) {
            ruined.damage(p, u16::MAX);
        }
    }
    faults.extend(eye.faults(plan, &ruined));
    assert!(
        faults.is_empty(),
        "{label}: these models have a wall that the map lets people walk or see through. \
         Make the cell a wall in the sim, or draw it open.\n{}",
        faults.join("\n")
    );
}

/// The models the game picks for the mission it is running.
fn staged(sim: &BattleSim) -> Plan<'_> {
    Plan {
        site: sim.location(),
        orchard: sim.is_orchard(),
        early_ward: sim.battle().is_some_and(|b| b.early_ward().is_some()),
        office: sim.battle().is_some_and(|b| b.raid().is_some()),
        storey: sim.storey(),
        original: sim.start().grid(),
    }
}

#[test]
fn no_generated_section_draws_a_wall_you_can_walk_or_see_through() {
    let sites: Vec<_> = Building::all().flat_map(Building::locations).collect();
    assert_eq!(sites.len(), 958);
    std::thread::scope(|scope| {
        for batch in sites.chunks(sites.len().div_ceil(4)) {
            scope.spawn(move || {
                let mut eye = Inspector::new();
                for &site in batch {
                    let owner = site.building().owner(sim::prototype_map::DISTRICT_OWNER);
                    // The campaign seed deals out the rooms.
                    for seed in [sim::city::PROTOTYPE_SEED, 7, u64::MAX] {
                        let task = sim::objectives::Task::Combat;
                        let state = site.operation_in(seed, owner, 0, 17, task, None);
                        let plan = Plan {
                            site: Some(site),
                            orchard: false,
                            early_ward: false,
                            office: false,
                            storey: Storey::for_area(site.area()),
                            original: state.grid(),
                        };
                        check(&format!("{site:?}, seed {seed}"), &mut eye, plan);
                    }
                }
            });
        }
    });
}

/// Beds and sofas must burn (ADR 0055), so what is drawn as one must be wood on the map.
fn check_beds(label: &str, plan: Plan<'_>) -> usize {
    let mut beds = 0;
    for (p, part) in plan.original.iter() {
        let Some(part) = part.filter(|part| part.kind == PartKind::Prop) else {
            continue;
        };
        let (shape, shade) = part_look(part);
        let visual = plan.fit_out(p, Look::Part(shape, shade), || {
            Detail::observe(plan.original, p)
        });
        if let Some(Visual {
            model: Model::Built(Fitting::Furniture(kind @ (Ward | Cot | Sofa))),
            ..
        }) = visual
        {
            beds += 1;
            assert_eq!(
                part.material,
                sim::grid::Material::Wood,
                "{label}: {kind:?} at {p:?}"
            );
        }
    }
    beds
}

#[test]
fn beds_and_sofas_are_wood_wherever_they_are_drawn() {
    let mut beds = 0;
    for site in Building::all().flat_map(Building::locations) {
        let owner = site.building().owner(sim::prototype_map::DISTRICT_OWNER);
        for seed in [sim::city::PROTOTYPE_SEED, 7] {
            let task = sim::objectives::Task::Combat;
            let state = site.operation_in(seed, owner, 0, 17, task, None);
            let plan = Plan {
                site: Some(site),
                orchard: false,
                early_ward: false,
                office: false,
                storey: Storey::for_area(site.area()),
                original: state.grid(),
            };
            beds += check_beds(&format!("{site:?}, seed {seed}"), plan);
        }
    }
    for (label, game) in authored_missions() {
        beds += check_beds(&label, staged(&game));
    }
    assert!(beds > 100, "{beds}");
}

/// Every mission with a map of its own. Add new ones here for all the map checks.
pub(super) fn authored_missions() -> Vec<(String, BattleSim)> {
    use crate::playtest::{Study, early_ward, third_shift, two_taps};
    use sim::battle::trial::TrialKind::*;
    // The original Pump Street mission is the default battle.
    let fresh = || {
        BattleSim::new(sim::prototype_map::prototype_mission(
            sim::prototype_map::DISTRICT_OWNER,
            0,
            17,
        ))
    };
    let mut out = vec![("Pump Street".to_string(), fresh())];
    for study in Study::ALL {
        let mut game = fresh();
        game.launch_study(study);
        out.push((format!("{study:?}"), game));
    }
    for plan in [two_taps(), third_shift(), early_ward()] {
        let mut game = fresh();
        game.launch(plan);
        out.push((plan.location.key(), game));
    }
    for kind in [EastWard, LastTram, DryLedger] {
        let mut game = fresh();
        game.launch_trial(kind, None).unwrap();
        out.push((format!("{kind:?}"), game));
    }
    out
}

#[test]
fn no_authored_mission_draws_a_wall_you_can_walk_or_see_through() {
    let mut eye = Inspector::new();
    for (label, game) in authored_missions() {
        check(&label, &mut eye, staged(&game));
    }
}

/// The original fault: the lift had sides on screen and bare floor on the map.
#[test]
fn the_check_catches_the_old_walk_through_lift() {
    let mut shut = BattleSim::new(sim::orchard::search(sim::orchard::Party::Four));
    shut.launch_study(crate::playtest::Study::OrchardSearch);
    let bare = sim::orchard::unguarded_search();
    let faults = Inspector::new().faults(staged(&shut), bare.grid());
    // All four sides on both floors.
    assert_eq!(faults.len(), 8, "{faults:#?}");
    assert!(faults.iter().all(|f| f.starts_with("Shutter at")));
}

#[test]
fn city_ornaments_stay_in_their_batches() {
    let [centre, rim] = crate::models::CITY_ORNAMENTS;
    for (name, budget, sites) in [
        (
            centre,
            2200,
            &[
                (-1.94, 0.63),
                (0., -1.7),
                (1.89, 0.34),
                (-10.4, -2.02),
                (10.5, -2.1),
                (-17.1, -4.9),
                (19.82, -5.36),
            ][..],
        ),
        (rim, 1600, &[(0., -52.)][..]),
    ] {
        let models = authored(name);
        assert_eq!(models.len(), 1);
        let (mesh, pose) = &models[0];
        assert_eq!(*pose, Transform::IDENTITY);
        let count = super::measure::triangles(mesh, pose).len();
        assert!(count > 0 && count <= budget);
        for &(x, z) in sites {
            assert!(
                super::measure::vertices(mesh)
                    .any(|p| (p.x - x).abs() < 2.6 && (p.z - z).abs() < 2.6)
            );
        }
        if name == rim {
            for hall in [true, false] {
                assert!(super::measure::vertices(mesh).any(|p| (p.y < 0.) == hall));
            }
        }
    }
}
