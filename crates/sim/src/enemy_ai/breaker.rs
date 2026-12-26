//! The turn of a creature that breaks its way through: play each order on a private copy of
//! the map, because the next one depends on what the last one broke.
use super::*;
use crate::turn::UnitId;

/// The next step or blow toward a goal. Only a creature in pursuit breaks anything.
pub(super) type Route = fn(&TileGrid, &Battle, &Unit, GridPos, bool) -> Option<Command>;

pub(super) fn plan(grid: &TileGrid, battle: &Battle, id: UnitId, route: Route) -> Vec<Command> {
    let mut work = battle.clone();
    let mut board = grid.clone();
    let mut orders = vec![];
    let round = work.round_number();
    while work.same_turn(round, id) && work.outcome().is_none() {
        let Some(actor) = work.unit(id) else { break };
        let side = actor.side();
        let seen = nearest_enemy(&board, &work, id, side);
        let goal = seen.or_else(|| work.lead(id));
        let order = if let Some(target) = adjacent_enemy(&board, &work, id, side) {
            Command::Attack { unit: id, target }
        } else if let Some(at) = goal {
            if actor
                .cells()
                .any(|p| p == at || in_melee_reach(&board, p, at))
            {
                // A remembered cell never permits an attack.
                if actor.kind() != UnitKind::Borer {
                    break;
                }
                let facing = actor.facing().turned_right().turned_right();
                let look = Command::Turn { unit: id, facing };
                if work.apply(&mut board, look).is_ok() {
                    orders.push(look);
                    if nearest_enemy(&board, &work, id, side).is_some() {
                        continue;
                    }
                }
                break;
            }
            let Some(cmd) = route(&board, &work, actor, at, true) else {
                break;
            };
            cmd
        } else {
            let Some(cmd) = work
                .patrol_of(id)
                .and_then(|patrol| patrol.target())
                .and_then(|at| route(&board, &work, actor, at, false))
            else {
                break;
            };
            cmd
        };
        if work.apply(&mut board, order).is_err() {
            break;
        }
        orders.push(order);
        if goal.is_none() || matches!(order, Command::Attack { .. }) {
            break;
        }
    }
    if work.same_turn(round, id) && work.outcome().is_none() {
        orders.push(Command::EndTurn);
    }
    orders
}
