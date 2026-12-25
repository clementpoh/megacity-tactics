//! Search over the anchor of a square body, not paths for four independent feet.
use super::*;
use crate::battle::{ATTACK_DAMAGE, Footprint::Square};
use crate::turn::UnitId;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

pub(super) fn plan(grid: &TileGrid, battle: &Battle, id: UnitId) -> Vec<Command> {
    let mut work = battle.clone();
    let mut board = grid.clone();
    let mut orders = vec![];
    let round = work.round_number();
    while work.same_turn(round, id) && work.outcome().is_none() {
        let Some(actor) = work.unit(id) else { break };
        let seen = nearest_enemy(&board, &work, id, actor.side());
        let goal = seen.or_else(|| work.lead(id));
        let order = if let Some(target) = adjacent_enemy(&board, &work, id, actor.side()) {
            Command::Attack { unit: id, target }
        } else if let Some(at) = goal {
            if actor
                .cells()
                .any(|p| p == at || in_melee_reach(&board, p, at))
            {
                // A remembered cell never permits an attack.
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

// Lexicographic costs prefer any open route before damaging property. Only return
// the first action. Re-plan after each change, including partial wall damage.
fn route(
    grid: &TileGrid,
    battle: &Battle,
    actor: &Unit,
    goal: GridPos,
    pursue: bool,
) -> Option<Command> {
    if actor.pos().z != goal.z {
        return None;
    }
    let start = actor.pos();
    let unit = actor.id();
    let mut open = BinaryHeap::from([Reverse((0u32, 0u32, start))]);
    let mut best = BTreeMap::from([(start, ((0, 0), None))]);
    while let Some(Reverse((hits, cost, from))) = open.pop() {
        let &(score, first) = best.get(&from)?;
        if score != (hits, cost) {
            continue;
        }
        if from == goal || (pursue && Square.cells(from).any(|p| in_melee_reach(grid, p, goal))) {
            return first;
        }
        for to in crate::grid::neighbours_on_level(from) {
            let mut breaks = 0;
            let mut obstacle = None;
            let mut step = 0;
            let mut hazard = false;
            let possible = Square.cells(to).all(|q| {
                let Some(part) = grid.get(q) else {
                    return false;
                };
                if !actor.occupies(q) && (!battle.grid_free(q) || battle.bars(actor, q)) {
                    return false;
                }
                if Square.cells(from).any(|p| p == q) {
                    return true;
                }
                hazard |= is_hazard(grid, battle, actor, q);
                if part.blocks() {
                    if !pursue || !grid.targetable(q) {
                        return false;
                    }
                    breaks += u32::from(part.hp.div_ceil(ATTACK_DAMAGE));
                    obstacle.get_or_insert(q);
                    step = step.max(crate::path::STEP_COST * crate::path::RUBBLE_FACTOR);
                } else if let Some(c) = crate::path::entry_cost(grid, q) {
                    step = step.max(c);
                } else {
                    return false;
                }
                true
            });
            if !possible {
                continue;
            }
            let next = (
                hits + breaks,
                cost + step + if hazard { HAZARD_DETOUR } else { 0 },
            );
            if best.get(&to).is_some_and(|(prior, _)| *prior <= next) {
                continue;
            }
            let cmd = first.unwrap_or_else(|| {
                obstacle.map_or(Command::Move { unit, to }, |at| Command::AttackPart {
                    unit,
                    at,
                })
            });
            best.insert(to, (next, Some(cmd)));
            open.push(Reverse((next.0, next.1, to)));
        }
    }
    None
}
