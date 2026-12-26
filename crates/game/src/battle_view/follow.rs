//! The camera follows the turn: to each agent as their turn starts, and to what an enemy does
//! in sight of the squad. An enemy out of sight moves nothing, so the camera gives away no more
//! than the fog does.
use super::*;
use crate::camera::CameraTarget;
use crate::settings::Settings;
use sim::battle::Unit;
use sim::events::Event;

/// An action this near the middle of the view is already easy to see.
const NEAR: f32 = 2.5;

/// The cell to look at, and the other end of a watch shot when both ends are in sight.
/// `seen` is what the squad saw before the command, and `events` holds only what it could see.
pub(super) fn watched_ends(
    before: &feedback::Before,
    after: &SimState,
    enemy: UnitId,
    command: Command,
    events: &[Event],
    seen: &BTreeSet<GridPos>,
) -> Option<(GridPos, Option<GridPos>)> {
    if command == Command::EndTurn {
        return None;
    }
    let battle = after.battle()?;
    // A Guard shot is the news. Look at the shooter, then the target.
    if let Some((unit, at)) = events.iter().rev().find_map(|e| match e {
        Event::Reaction { unit, at, .. } => Some((*unit, *at)),
        _ => None,
    }) {
        let shooter = battle
            .unit(unit)
            .map(Unit::pos)
            .filter(|p| sim::fog::squad_view(after.grid(), battle).contains(p));
        return Some(match shooter {
            Some(from) if from != at => (from, Some(at)),
            _ => (at, None),
        });
    }
    watched_rest(before, after, enemy, events, seen).map(|at| (at, None))
}

fn watched_rest(
    before: &feedback::Before,
    after: &SimState,
    enemy: UnitId,
    events: &[Event],
    seen: &BTreeSet<GridPos>,
) -> Option<GridPos> {
    let battle = after.battle()?;
    let now = sim::fog::squad_view(after.grid(), battle);
    battle
        .unit(enemy)
        .and_then(|u| u.cells().find(|p| now.contains(p)))
        .or_else(|| {
            // Struck by something unseen: look at who was hit.
            let target = events.iter().find_map(|e| match e {
                Event::Hit { target, .. } | Event::Missed { target, .. } => Some(*target),
                _ => None,
            })?;
            let at = battle.unit(target)?.pos();
            now.contains(&at).then_some(at)
        })
        .or_else(|| {
            // Last seen as it slipped out of view.
            let unit = before.units.iter().find(|u| u.id() == enemy)?;
            unit.cells().find(|p| seen.contains(p))
        })
}

#[derive(Default)]
pub(super) struct Turn {
    generation: Option<u64>,
    active: Option<(u32, UnitId)>,
    /// Seconds left looking at the shooter before the camera moves to the target.
    hold: f32,
}

/// How long a watch shot stays on the shooter before the target.
const WATCH_HOLD: f32 = 0.55;

#[allow(clippy::too_many_arguments)]
pub(super) fn follow(
    mut sim: ResMut<BattleSim>,
    settings: Option<Res<Settings>>,
    menu: Res<Menu>,
    paused: Option<Res<BattlePaused>>,
    mut turn: Local<Turn>,
    target: Option<ResMut<CameraTarget>>,
    view: Option<ResMut<View>>,
    time: Res<Time>,
) {
    if turn.hold > 0. {
        turn.hold = (turn.hold - time.delta_secs()).max(0.);
    }
    let action = if turn.hold > 0. {
        None
    } else {
        sim.pending
            .action
            .take()
            .inspect(|_| {
                if sim.pending.follow_next.is_some() {
                    turn.hold = WATCH_HOLD;
                }
            })
            .or_else(|| sim.pending.follow_next.take())
    };
    let active = sim
        .battle()
        .filter(|b| b.outcome().is_none())
        .and_then(|b| Some((b.round_number(), b.active()?)));
    let opening = turn.generation.replace(sim.generation) != Some(sim.generation);
    let began = std::mem::replace(&mut turn.active, active) != active;
    let wanted = settings.is_none_or(|s| s.camera_follow);
    // The opening shot of a mission is its own, and a menu or a cursor holds the camera still.
    if opening || !wanted || paused.is_some() || menu.active() {
        return;
    }
    let Some(mut target) = target else { return };
    let start = began
        .then(|| squad_active(&sim).and_then(|id| Some(sim.battle()?.unit(id)?.pos())))
        .flatten();
    let middle = |p: GridPos| (f32::from(p.x) + 0.5, f32::from(p.y) + 0.5);
    let at = start.or_else(|| {
        action.filter(|&p| {
            let gap = Vec2::from(middle(p)) - Vec2::from(target.focus);
            gap.length() > NEAR || view.as_ref().is_some_and(|v| !v.0.shows(p.z))
        })
    });
    let Some(at) = at else { return };
    target.focus = middle(at);
    target.rig.frame_level(sim.storey(), at.z);
    // The automatic view already cuts away what hides an agent. A chosen floor follows.
    if let Some(mut view) = view
        && view.0.focused_level().is_some_and(|z| z != at.z)
    {
        view.0 = view.0.at(at.z);
    }
}
