//! A Sumper goes for the water mains (ADR 0053).
use super::*;

/// The next order for whoever is breaking the pipes. `None` leaves the turn to the usual
/// rules, because there is nothing to break or an agent is close enough to deal with first.
pub(super) fn next_order(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    let me = battle.unit(id)?;
    if !battle.wrecking(id) || adjacent_enemy(grid, battle, id).is_some() {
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
    (-1..=1)
        .flat_map(|dx| (-1..=1).filter_map(move |dy| offset(main, dx, dy)))
        .filter(|&p| p != main && in_melee_reach(grid, p, main) && battle.grid_free(p))
        .filter_map(|p| {
            let path = walk_to(grid, battle, me, p)?;
            Some((path.cost, *path.steps.first()?))
        })
        .min()
}
