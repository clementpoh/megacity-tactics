//! The turn of a creature that breaks its way through: play each order on a private copy of
//! the map, because the next one depends on what the last one broke.
use super::*;

/// The next step or blow toward a goal. Only a creature in pursuit breaks anything.
pub(super) type Route = fn(&TileGrid, &Battle, &Unit, GridPos, bool) -> Option<Command>;

pub(super) fn plan(mut draft: Draft, route: Route) -> Vec<Command> {
    while next(&mut draft, route).is_some() {}
    draft.finish()
}

/// Take the next order. `None` once there is nothing more to do this turn.
fn next(draft: &mut Draft, route: Route) -> Option<()> {
    let id = draft.id;
    if let Some(target) = adjacent_enemy(&draft.board, &draft.work, id) {
        draft.take(Command::Attack { unit: id, target });
        return None;
    }
    let me = draft.work.unit(id)?;
    let goal = nearest_enemy(&draft.board, &draft.work, id).or_else(|| draft.work.lead(id));
    let Some(at) = goal else {
        let beat = draft.work.patrol_of(id)?.target()?;
        let order = route(&draft.board, &draft.work, me, beat, false)?;
        draft.take(order);
        return None;
    };
    // A remembered cell never permits an attack.
    if me
        .cells()
        .any(|p| p == at || in_melee_reach(&draft.board, p, at))
    {
        if me.kind() != UnitKind::Borer {
            return None;
        }
        let facing = me.facing().turned_right().turned_right();
        draft.take(Command::Turn { unit: id, facing })?;
        return nearest_enemy(&draft.board, &draft.work, id).map(|_| ());
    }
    let order = route(&draft.board, &draft.work, me, at, true)?;
    draft.take(order)
}
