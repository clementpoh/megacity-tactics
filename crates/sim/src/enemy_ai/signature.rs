//! What somebody does with the item their employer sent (ADR 0022): a hammer opens a shorter
//! way, and a tonic buys the AP to reach someone this turn. Guards keep to their post.
use super::digger::{HAMMER, closed, way};
use super::draft::Draft;
use super::gunner::walks;
use super::*;
use crate::battle::{DOSE_AP, DOSE_HP};

/// `None` leaves the turn to the usual rules.
pub(super) fn next_order(draft: &Draft) -> Option<Command> {
    // The map after the orders so far, because a blow opens a way for the next step.
    let (grid, battle, id) = (&draft.board, &draft.work, draft.id);
    let me = battle.unit(id)?;
    if me.kind() != UnitKind::Standard
        || me.side() != Side::Enemy
        || battle.guard_post(id).is_some()
        || battle.minds_its_business(id)
        || battle.errand(id).is_some_and(|(_, hurry)| hurry)
    {
        return None;
    }
    let broke = (draft.orders.iter()).any(|c| matches!(c, Command::AttackPart { .. }));
    if let Some(target) = adjacent_enemy(grid, battle, id) {
        // The usual rules read the map as the turn began, with the wall still in the way.
        let blow = Command::Attack { unit: id, target };
        return broke.then(|| battle.check(grid, blow).map_or(Command::EndTurn, |()| blow));
    }
    if me.has_hammer() {
        break_through(grid, battle, me, broke)
    } else {
        drink(grid, battle, me)
    }
}

/// The next blow or step on a way that goes through something. The other ways are walked as
/// anyone else would. Whoever brings the hammer keeps it off pipes and cables.
fn break_through(grid: &TileGrid, battle: &Battle, me: &Unit, broke: bool) -> Option<Command> {
    let unit = me.id();
    let goal = nearest_enemy(grid, battle, unit).or_else(|| battle.lead(unit))?;
    let path = way(grid, battle, me, goal, Some(HAMMER))?;
    if !broke && !path.steps.iter().any(|&p| closed(grid, p)) {
        return None;
    }
    let to = path.steps.first().copied();
    let order = match to {
        Some(at) if closed(grid, at) => Command::AttackPart { unit, at },
        Some(to) => Command::Move { unit, to },
        None => Command::EndTurn,
    };
    // Without the AP for it, wait beside the wall instead of wandering off again.
    Some(
        battle
            .check(grid, order)
            .map_or(Command::EndTurn, |()| order),
    )
}

/// Drink when the extra AP is what it takes to reach someone and strike this turn.
fn drink(grid: &TileGrid, battle: &Battle, me: &Unit) -> Option<Command> {
    let unit = me.id();
    if !battle.has_dose(unit) || me.hp() <= DOSE_HP {
        return None;
    }
    let order = Command::Dose { unit };
    battle.check(grid, order).ok()?;
    let have = battle.ap_units(unit);
    let dosed = have + DOSE_AP * UNITS_PER_AP;
    let targets: Vec<GridPos> = (visible_enemies(grid, battle, unit).map(Unit::pos)).collect();
    let needed = walks(grid, battle, me, dosed)
        .into_iter()
        .filter(|(at, _)| targets.iter().any(|&t| in_melee_reach(grid, *at, t)))
        .map(|(_, (cost, _))| cost + BLOW_UNITS)
        .min()?;
    (needed > have && needed <= dosed).then_some(order)
}
