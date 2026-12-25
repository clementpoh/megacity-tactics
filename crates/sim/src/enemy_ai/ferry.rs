//! A Ferryman fetches the crate and leaves with it (ADR 0053). The squad can let them.
use super::guards::way_out;
use super::*;
use crate::battle::goods::ELBOW_ROOM;
use crate::turn::UnitId;

/// The next order for whoever moves the crate. `None` leaves the turn to the usual rules,
/// because somebody else has the job or an agent is close enough to deal with first.
pub(super) fn next_order(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Command> {
    if battle.has_goods(id) {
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
    let me = battle.unit(id)?;
    let at = battle.fetching(id)?;
    if adjacent_enemy(grid, battle, id, me.side()).is_some() {
        return None;
    }
    if battle.beside_goods(grid, id) {
        return Some(Command::LiftGoods { unit: id });
    }
    let path = find_path_weighted(
        grid,
        me.pos(),
        at,
        |p| p != at && !battle.grid_free(p),
        |p| {
            if is_hazard(grid, battle, me, p) {
                HAZARD_DETOUR
            } else {
                0
            }
        },
    )?;
    let &to = path.steps.first()?;
    battle
        .grid_free(to)
        .then_some(Command::Move { unit: id, to })
}

/// Whether `me` lets `other` be: nobody has started a fight, and there is room to pass.
pub(super) fn ignores(battle: &Battle, me: &Unit, other: &Unit) -> bool {
    battle.minds_its_business(me.id())
        && (me.pos().z != other.pos().z || distance(me.pos(), other.pos()) > ELBOW_ROOM)
}
