//! Where the squad stands when a mission starts: in pairs, whoever acts first at the
//! front, with a gap between everyone (ADR 0037).
use super::*;
use crate::fog::Facing;
use crate::path::{is_standable, reachable};

/// Cells from one pair to the pair behind it, so one tile stays empty between them.
const RANK_GAP: i32 = 2;
/// Each pair stands one cell out from the entrance's two columns.
const PAIR: [i32; 2] = [-1, 2];
/// How far from the entrance anyone may start, in ground walked.
const MUSTER_WALK: u32 = 8 * crate::path::STEP_COST;

/// The way into the site: away from the nearest edge of the map.
fn inward(grid: &TileGrid, at: GridPos, facing: Facing) -> (i32, i32) {
    let (width, depth, _) = grid.dims();
    let (fx, fy) = facing.step().unwrap_or_default();
    // An equal distance goes to the side the squad already looks towards.
    [
        (at.y, (0, 1)),
        (at.x, (1, 0)),
        (depth.saturating_sub(at.y + 1), (0, -1)),
        (width.saturating_sub(at.x + 1), (-1, 0)),
    ]
    .into_iter()
    .min_by_key(|&(edge, (dx, dy))| (edge, dx * fx + dy * fy != 1))
    .map_or((0, 1), |(_, way)| way)
}

fn gap(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

impl Battle {
    /// Move the squad from the map's packed block into pairs. Nobody starts on an exit, in
    /// a hazard, on an objective or where an enemy already looks. A site with no such room
    /// keeps the block.
    pub(crate) fn spread_squad(&mut self, grid: &TileGrid) {
        let mut squad: Vec<&Unit> = self.units().filter(|u| u.side == Side::Squad).collect();
        // The turn order's own rule, so the front of the line is the front of the queue.
        squad.sort_by_key(|u| (std::cmp::Reverse(u.initiative), u.id));
        let Some(lead) = squad.iter().min_by_key(|u| u.id) else {
            return;
        };
        let (anchor, ahead) = (lead.pos, lead.facing);
        // One agent may be set to watch the entrance. That falls to whoever is last.
        let rear = squad
            .iter()
            .map(|u| u.facing)
            .find(|&f| f != ahead)
            .unwrap_or(ahead);
        let way = inward(grid, anchor, ahead);
        let place = |p: GridPos| {
            let (dx, dy) = (
                i32::from(p.x) - i32::from(anchor.x),
                i32::from(p.y) - i32::from(anchor.y),
            );
            // Depth into the site, then distance along the entrance's own columns.
            (dx * way.0 + dy * way.1, dx * way.1.abs() + dy * way.0.abs())
        };
        let markers = self.objective.markers(self);
        let open: Vec<GridPos> = reachable(grid, anchor, MUSTER_WALK, |p| p.z != anchor.z)
            .into_keys()
            .chain([anchor])
            .filter(|&p| {
                p.z == anchor.z
                    && is_standable(grid, p)
                    && grid.get(p).is_some_and(|part| part.kind == PartKind::Floor)
                    && grid.surface(p).is_none()
                    && grid.fixture(p).is_none()
                    && !grid.is_exit(p)
                    && !markers.contains(&p)
                    && !crate::factions::ARRIVAL.contains(&p)
                    && !self.crowd.occupies(p)
                    && self.units().filter(|u| u.side != Side::Squad).all(|u| {
                        !u.cells()
                            .any(|c| c == p || crate::fog::sees_from_facing(grid, c, p, u.facing))
                    })
            })
            .collect();
        let ranks = (squad.len() as i32 + 1) / 2;
        let mut posts: Vec<(UnitId, GridPos)> = Vec::new();
        let mut limit = i32::MAX;
        for (i, unit) in squad.iter().enumerate() {
            let rank = i as i32 / 2;
            // Three pairs use the row behind the entrance too.
            let depth = (ranks - 1 - rank) * RANK_GAP - i32::from(ranks > 2);
            // An odd one out brings up the rear alone.
            let along = if i + 1 == squad.len() && i % 2 == 0 {
                0
            } else {
                PAIR[i % 2]
            };
            let post = open
                .iter()
                .copied()
                .filter(|&p| place(p).0 <= limit && posts.iter().all(|&(_, q)| p != q))
                .min_by_key(|&p| {
                    let (d, a) = place(p);
                    let crowded = posts.iter().any(|&(_, q)| gap(p, q) < 2);
                    let off = (d - depth).abs();
                    (crowded, off + (a - along).abs(), off, p)
                });
            let Some(post) = post else {
                return;
            };
            limit = place(post).0;
            posts.push((unit.id, post));
        }
        let last = posts.last().map(|&(id, _)| id);
        for (id, post) in posts {
            if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
                unit.pos = post;
                unit.facing = if Some(id) == last { rear } else { ahead };
            }
        }
    }
}
