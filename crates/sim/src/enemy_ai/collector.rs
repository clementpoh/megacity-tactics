//! A Tallyman takes someone away (ADR 0053). Losing them costs the squad nothing in the
//! fight, so the choice to go after the collector is about the person.
use super::guards::way_out;
use super::*;
use crate::civilians::CivilianId;
use crate::turn::UnitId;

/// The longest walk to somebody worth starting, in path cost (24 AP on open floor).
const ERRAND: u32 = 96;

/// The next order for whoever is taking a person away. `None` leaves the turn to the usual
/// rules, because there is nobody to take or an agent is close enough to deal with first.
pub(super) fn next_order(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    if battle.held_by(id).is_some() {
        return Some(match way_out(grid, battle, id) {
            None => Command::EndTurn,
            Some(steps) => {
                steps
                    .first()
                    .map_or(Command::Extract { unit: id }, |&to| Command::Move {
                        unit: id,
                        to,
                    })
            }
        });
    }
    let side = battle.unit(id)?.side();
    if !battle.collecting(id) || adjacent_enemy(grid, battle, id, side).is_some() {
        return None;
    }
    let (civilian, steps) = nearest_debtor(grid, battle, id)?;
    Some(
        steps
            .first()
            .map_or(Command::CarryCivilian { unit: id, civilian }, |&to| {
                Command::Move { unit: id, to }
            }),
    )
}

/// The cheapest walk to stand beside someone who can be taken. They came with a name and an
/// address, so they need not see the person first.
fn nearest_debtor(
    grid: &TileGrid,
    battle: &Battle,
    id: UnitId,
) -> Option<(CivilianId, Vec<GridPos>)> {
    let me = battle.unit(id)?;
    let beside = |from: GridPos, at: GridPos| {
        from.z == at.z && in_melee_reach(grid, from, at) && grid.rail_to(from, at).is_none()
    };
    battle
        .crowd()
        .present()
        .iter()
        .filter(|c| battle.collectable(c))
        .filter_map(|c| {
            if beside(me.pos(), c.pos()) {
                return Some((0, c.id(), Vec::new()));
            }
            let path = find_path_weighted(
                grid,
                me.pos(),
                c.pos(),
                |p| p != c.pos() && !battle.grid_free(p),
                |p| {
                    if is_hazard(grid, battle, me, p) {
                        HAZARD_DETOUR
                    } else {
                        0
                    }
                },
            )?;
            let mut steps = path.steps;
            let stop = steps.iter().position(|&p| beside(p, c.pos()))?;
            steps.truncate(stop + 1);
            (path.cost <= ERRAND).then_some((path.cost, c.id(), steps))
        })
        .min_by_key(|(cost, id, _)| (*cost, *id))
        .map(|(_, id, steps)| (id, steps))
}
