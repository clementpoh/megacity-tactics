//! Use the building's permanent approaches, independent of the current
//! contract, patrols, fog or deployed squad. A return visit keeps its wiring.
use super::*;
use crate::{
    path::{self, is_standable},
    sites::Location,
};

pub(super) struct Routes {
    traffic: BTreeMap<GridPos, u16>,
    goals: BTreeSet<GridPos>,
    water: Vec<GridPos>,
}

fn distance(p: GridPos, q: GridPos) -> u16 {
    p.x.abs_diff(q.x) + p.y.abs_diff(q.y)
}

impl Routes {
    pub(super) fn new(g: &TileGrid, site: Location) -> Self {
        let start = GridPos {
            x: site.entrance(),
            y: 1,
            z: 0,
        };
        let mut costs = path::reachable(g, start, u32::MAX, |_| false);
        costs.insert(start, 0);
        let mut traffic = BTreeMap::new();
        let mut goals = BTreeSet::new();
        for (x, y, z) in crate::objectives::anchors(site) {
            let point = GridPos { x, y, z };
            if let Some(p) = costs
                .keys()
                .copied()
                .filter(|&p| {
                    p.z == z && is_standable(g, p) && g.surface(p).is_none() && !g.is_exit(p)
                })
                .min_by_key(|&p| (distance(point, p), p))
            {
                goals.insert(p);
            }
        }
        let stairs = g
            .iter()
            .filter_map(|(p, c)| (c?.kind == PartKind::Stairs).then_some(p));
        // Follow decreasing AP costs, breaking ties in the grid's stable
        // neighbour order. Count objective approaches twice, circulation once.
        for (mut p, weight) in goals
            .iter()
            .copied()
            .map(|p| (p, 2))
            .chain(stairs.chain(g.exits().iter().copied()).map(|p| (p, 1)))
        {
            while let Some(&cost) = costs.get(&p) {
                if p == start {
                    break;
                }
                *traffic.entry(p).or_default() += weight;
                let Some(prev) = path::neighbours(g, p).into_iter().find(|&q| {
                    !path::corner_blocked(g, q, p)
                        && costs.get(&q).is_some_and(|&c| {
                            path::step_cost(g, q, p).is_some_and(|step| c + step == cost)
                        })
                }) else {
                    break;
                };
                p = prev;
            }
        }
        let water = g
            .iter()
            .filter_map(|(p, c)| {
                (g.permanent_pool(p)
                    || c?.embedded.is_some_and(|e| {
                        matches!(
                            e.system,
                            EmbeddedSystem::WaterMain | EmbeddedSystem::WaterTank
                        )
                    }))
                .then_some(p)
            })
            .collect();
        Self {
            traffic,
            goals,
            water,
        }
    }

    pub(super) fn goals(self) -> BTreeSet<GridPos> {
        self.goals
    }

    fn flow(&self, p: GridPos) -> u16 {
        self.traffic.get(&p).copied().unwrap_or_default()
    }

    // Prefer narrow crossings actually used by an approach. Keep a control
    // beside the moving part, never on the moving part or on a stair landing.
    fn crossing(&self, g: &TileGrid, p: GridPos) -> (bool, u16, u16) {
        let width = neighbours_on_level(p)
            .filter(|&q| is_standable(g, q))
            .count() as u16;
        (self.flow(p) > 0, 4 - width, self.flow(p))
    }

    pub(super) fn score(&self, g: &TileGrid, p: GridPos, near: GridPos, d: Device) -> i32 {
        let flow = i32::from(self.flow(p).min(5));
        let distance_to = |q| i32::from(distance(p, q));
        let gap = distance_to(near);
        let narrow = neighbours_on_level(p)
            .filter(|&q| !is_standable(g, q))
            .count() as i32;
        match d {
            Device::Address => 3 * flow - 6 * gap,
            Device::Curtain => 5 * flow + 4 * narrow - 2 * gap,
            Device::Drain | Device::Hydrant => {
                let wet = self
                    .water
                    .iter()
                    .copied()
                    .map(distance_to)
                    .min()
                    .unwrap_or(gap);
                3 * flow - 3 * wet - gap
            }
            Device::Keypad(door) => 3 * flow - 2 * distance_to(door) - gap,
            _ => -gap,
        }
    }

    pub(super) fn wall(&self, p: GridPos) -> u16 {
        neighbours_on_level(p).map(|q| self.flow(q)).sum()
    }

    pub(super) fn pair(
        &self,
        g: &TileGrid,
        site: Location,
        near: GridPos,
        kind: PartKind,
    ) -> Option<(GridPos, GridPos)> {
        g.iter()
            .filter_map(|(p, _)| {
                if p.z != near.z || !g.socket_free(site, p, kind) {
                    return None;
                }
                let q = neighbours_on_level(p)
                    .filter(|&q| {
                        !self.goals.contains(&q)
                            && g.socket_free(site, q, PartKind::Floor)
                            && (q.z == 0
                                || g.get(GridPos { z: q.z - 1, ..q })
                                    .is_some_and(|c| c.kind == PartKind::Floor))
                    })
                    .max_by_key(|&q| self.crossing(g, q))?;
                Some((p, q))
            })
            .max_by_key(|&(p, q)| {
                (
                    self.crossing(g, q),
                    self.flow(p),
                    std::cmp::Reverse(distance(near, p)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        city::PROTOTYPE_SEED,
        objectives::Task,
        sites::{Building, Wing},
    };

    #[test]
    fn movable_bays_and_crossings_reach_more_approaches_in_both_wings() {
        let mut seen = BTreeSet::new();
        let mut stats = [[(0, 0); 2]; 2];
        for site in Building::all().flat_map(Building::locations) {
            let wing = usize::from(site.wing() == Wing::Service);
            if !seen.insert((site.area(), wing)) {
                continue;
            }
            let base = site.unfitted(PROTOTYPE_SEED, FactionId(1), 0, 17, Task::Combat, None);
            let routes = Routes::new(base.grid(), site);
            let mut ordinary_door = None;
            for (index, routed) in [false, true].into_iter().enumerate() {
                let mut grid = base.grid().clone();
                grid.furnish(site, routed);
                let door = grid.fixtures().iter().find_map(|&(p, fixture)| {
                    (fixture == Fixture::Device(Device::Door)).then_some(p)
                });
                assert_eq!(*ordinary_door.get_or_insert(door), door, "{}", site.key());
                let (on_route, total) = &mut stats[wing][index];
                for &(p, fixture) in grid.fixtures() {
                    if let Fixture::Device(
                        Device::Bridge(q) | Device::Hatch(q) | Device::Shelf(q),
                    ) = fixture
                    {
                        assert_eq!(distance(p, q), 1);
                        assert!(grid.fixture(q).is_none() && !grid.is_exit(q));
                        assert!(!routed || !routes.goals.contains(&q));
                        *total += 1;
                        *on_route += usize::from(routes.flow(q) > 0);
                    }
                }
            }
        }
        println!(
            "{} area/wing samples. On route and total for layouts 2 and 3: {stats:?}",
            seen.len()
        );
        for [(old, n), (new, m)] in stats {
            assert!(m >= n && new * n > old * m);
        }
    }
}
