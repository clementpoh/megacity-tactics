//! An open edge on an upper deck must have ground drawn below it. Floor that nobody
//! has seen is hidden, so without this the drop looks like the end of the map. The
//! check builds the scenery around every map with upper decks and looks straight down
//! through each opening with none of the map itself drawn.
use super::*;
use crate::{battle_view::BattleSim, view::LevelView};
use bevy::ecs::system::RunSystemOnce;
use sim::sites::Building;

/// Ground lies between these heights. The Orchard Row floor clears a pool basin.
const DEPTH: std::ops::Range<f32> = -0.6..0.;

fn world() -> World {
    let mut world = World::new();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.init_resource::<crate::camera::CameraRig>();
    world.run_system_once(crate::map_assets).unwrap();
    world
}

/// Heights in half cells from the corner of the map.
type Ground = BTreeMap<(u16, u16), f32>;

/// Heights of the highest ground at each cell centre and corner, looking from
/// `level`. Only visible, level surfaces count.
fn heights(world: &mut World, game: BattleSim, level: u8) -> Ground {
    let (width, depth, levels) = game.start().grid().dims();
    // Nothing collects unused assets here, so free the last map's meshes by hand.
    let old: Vec<_> = world
        .query::<(Entity, &Mesh3d)>()
        .iter(world)
        .map(|(id, mesh)| (id, mesh.id()))
        .collect();
    for (id, mesh) in old {
        world.despawn(id);
        world.resource_mut::<Assets<Mesh>>().remove(mesh);
    }
    world.insert_resource(game);
    world.insert_resource(crate::View(LevelView::new(levels).at(level)));
    world.run_system_once(show_surround).unwrap();
    world.run_system_once(orchard::backdrop).unwrap();
    let meshes = world.resource::<Assets<Mesh>>();
    let drawn: Vec<_> = world
        .try_query::<(&Mesh3d, &Transform, Option<&Visibility>)>()
        .unwrap()
        .iter(world)
        .filter(|(_, _, visibility)| *visibility != Some(&Visibility::Hidden))
        .map(|(mesh, pose, _)| (meshes.get(mesh).unwrap(), *pose))
        .collect();
    let mut out = BTreeMap::new();
    for (mesh, pose) in drawn {
        let points: Vec<Vec3> = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .unwrap()
            .iter()
            .map(|p| pose.transform_point(Vec3::from(*p)))
            .collect();
        let index: Vec<usize> = mesh
            .indices()
            .map_or_else(|| (0..points.len()).collect(), |i| i.iter().collect());
        for tri in index.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| points[i]);
            if !DEPTH.contains(&a.y) || (a.y - b.y).abs().max((a.y - c.y).abs()) > 1e-4 {
                continue;
            }
            let (low, high) = (a.min(b).min(c), a.max(b).max(c));
            // Half cells within the map that the triangle could cover.
            let span = |low: f32, high: f32, size: u16| {
                (0..=size * 2).filter(move |i| (low * 2. ..=high * 2.).contains(&f32::from(*i)))
            };
            for x in span(low.x, high.x, width) {
                for z in span(low.z, high.z, depth) {
                    let p = Vec2::new(f32::from(x), f32::from(z)) / 2.;
                    if inside(p, a.xz(), b.xz(), c.xz()) {
                        let top = out.entry((x, z)).or_insert(f32::MIN);
                        *top = a.y.max(*top);
                    }
                }
            }
        }
    }
    out
}

fn inside(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let side = |from: Vec2, to: Vec2| (to - from).perp_dot(p - from);
    let sides = [side(a, b), side(b, c), side(c, a)];
    sides.iter().all(|s| *s >= -1e-4) || sides.iter().all(|s| *s <= 1e-4)
}

/// Openings that show nothing below, or a blank sheet with no paving to give it scale.
fn faults(grid: &TileGrid, ground: &Ground) -> Vec<String> {
    let mut out = Vec::new();
    for (p, part) in grid.iter() {
        if p.z == 0 || part.is_some() {
            continue;
        }
        let Some(middle) = ground.get(&(p.x * 2 + 1, p.y * 2 + 1)) else {
            out.push(format!("nothing below {p:?}"));
            continue;
        };
        // Joints stand a little proud of the slabs, where four cells meet.
        let corner = ground.get(&(p.x * 2, p.y * 2));
        if corner.is_none_or(|corner| *corner <= middle + 0.001) {
            out.push(format!("no paving joint below {p:?}"));
        }
    }
    out
}

fn check(label: &str, world: &mut World, game: BattleSim) {
    let grid = game.start().grid().clone();
    let faults = faults(&grid, &heights(world, game, u8::MAX));
    assert!(
        faults.is_empty(),
        "{label}: these openings in an upper deck look like the end of the map. \
         Draw a paved floor below them in the scenery around it.\n{}",
        faults.join("\n")
    );
}

#[test]
fn every_section_draws_ground_below_its_open_edges() {
    let sites: Vec<_> = Building::all()
        .flat_map(Building::locations)
        .filter(|site| site.levels() > 1)
        .collect();
    assert!(!sites.is_empty());
    std::thread::scope(|scope| {
        for batch in sites.chunks(sites.len().div_ceil(4)) {
            scope.spawn(move || {
                let mut world = world();
                let any = crate::playtest::areas().next().unwrap();
                for &location in batch {
                    let mut game = BattleSim::new(sim::prototype_map::prototype_state());
                    game.launch(sim::city::MissionPlan { location, ..any });
                    check(&format!("{location:?}"), &mut world, game);
                }
            });
        }
    });
}

#[test]
fn every_authored_mission_draws_ground_below_its_open_edges() {
    let mut world = world();
    for (label, game) in solidity::authored_missions() {
        check(&label, &mut world, game);
    }
}

/// The original fault: past the concourse there was only a black void.
#[test]
fn the_check_catches_a_void_and_a_blank_sheet() {
    let mut world = world();
    let mut row = BattleSim::new(sim::orchard::search(sim::orchard::Party::Four));
    row.launch_study(crate::playtest::Study::OrchardSearch);
    let grid = row.start().grid().clone();
    // The gallery floor is left out when the concourse is out of view.
    let bare = heights(&mut world, row, 0);
    let found = faults(&grid, &bare);
    assert!(found.iter().any(|f| f.starts_with("nothing below")));

    // Sections on one level have the plain sheet that every section used to have.
    let plan = |levels: std::ops::RangeInclusive<u8>| {
        let any = crate::playtest::areas().next().unwrap();
        let location = Building::all()
            .flat_map(Building::locations)
            .find(|site| levels.contains(&site.levels()))
            .unwrap();
        let mut game = BattleSim::new(sim::prototype_map::prototype_state());
        game.launch(sim::city::MissionPlan { location, ..any });
        game
    };
    let grid = plan(2..=5).start().grid().clone();
    let blank = heights(&mut world, plan(1..=1), 0);
    let found = faults(&grid, &blank);
    assert!(!found.is_empty());
    assert!(
        found.iter().all(|f| f.starts_with("no paving joint")),
        "{found:#?}"
    );
}
