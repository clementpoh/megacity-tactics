//! A Sumper goes for the water mains (ADR 0053).
use super::*;
use crate::turn::UnitId;

/// The longest walk to a main worth starting, in path cost (24 AP on open floor).
const ERRAND: u32 = 96;

/// The next order for whoever is breaking the pipes. `None` leaves the turn to the usual
/// rules, because there is nothing to break or an agent is close enough to deal with first.
pub(super) fn next_order(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    let me = battle.unit(id)?;
    if !battle.wrecking(id) || adjacent_enemy(grid, battle, id, me.side()).is_some() {
        return None;
    }
    let mains = grid
        .iter()
        .map(|(at, _)| at)
        .filter(|&at| Battle::worth_breaking(grid, at));
    mains
        .filter_map(|main| {
            if in_melee_reach(grid, me.pos(), main) {
                return Some((0, main, Command::AttackPart { unit: id, at: main }));
            }
            let (cost, to) = walk(grid, battle, me, main)?;
            (cost <= ERRAND).then_some((cost, main, Command::Move { unit: id, to }))
        })
        .min_by_key(|(cost, main, _)| (*cost, *main))
        .map(|(_, _, order)| order)
}

/// The cost of the way to stand beside `main`, and its first step.
fn walk(grid: &TileGrid, battle: &Battle, me: &Unit, main: GridPos) -> Option<(u32, GridPos)> {
    let at = |dx: i32, dy: i32| {
        Some(GridPos {
            x: main.x.checked_add_signed(i16::try_from(dx).ok()?)?,
            y: main.y.checked_add_signed(i16::try_from(dy).ok()?)?,
            z: main.z,
        })
    };
    (-1..=1)
        .flat_map(|dx| (-1..=1).filter_map(move |dy| at(dx, dy)))
        .filter(|&p| p != main && in_melee_reach(grid, p, main) && battle.grid_free(p))
        .filter_map(|p| {
            let path = find_path_weighted(
                grid,
                me.pos(),
                p,
                |q| !battle.grid_free(q),
                |q| {
                    if is_hazard(grid, battle, me, q) {
                        HAZARD_DETOUR
                    } else {
                        0
                    }
                },
            )?;
            Some((path.cost, *path.steps.first()?))
        })
        .min()
}
