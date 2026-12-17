//! What a command caused (ADR 0006, amended 2026-12-15). The sim reports its own changes as a
//! list of values, for the log and callouts to read. Events are not state: they are not stored
//! on `SimState` and are not part of the state hash. Wording is the game's (decision 4).

use crate::battle::{Battle, CoverImpact};
use crate::grid::GridPos;
use crate::replay::{Command, SimState, StepError, apply_recording_effects};
use crate::turn::UnitId;

/// One thing a command caused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A unit stepped to `to`.
    Moved {
        unit: UnitId,
        to: GridPos,
    },
    /// An attack landed on `target` for `damage`. A kill is reported as well.
    Hit {
        attacker: UnitId,
        target: UnitId,
        damage: u16,
    },
    /// A unit left the battle with no hit points.
    Killed {
        unit: UnitId,
    },
    /// The unit fell, even if this command also spent the turn it skips.
    KnockedDown {
        unit: UnitId,
    },
    /// The attack missed its intended target. A cover impact may follow.
    Missed {
        attacker: UnitId,
        target: UnitId,
    },
    HitCover(CoverImpact),
}

/// Apply `command` and return the events it caused, in the order they happened. A refused
/// command returns its error and no events, and leaves the state as it was.
pub fn apply_with_events(state: &mut SimState, command: &Command) -> Result<Vec<Event>, StepError> {
    apply_events(state, command, None)
}

/// Apply a known attack roll for tests, including any effects of hitting cover.
pub fn apply_with_events_decided(
    state: &mut SimState,
    command: &Command,
    hits: bool,
) -> Result<Vec<Event>, StepError> {
    apply_events(state, command, Some(hits))
}

fn apply_events(
    state: &mut SimState,
    command: &Command,
    roll: Option<bool>,
) -> Result<Vec<Event>, StepError> {
    let before = snapshot(state.battle());
    let (decided, effects) = apply_recording_effects(state, command, roll)?;
    let after = snapshot(state.battle());
    let mut events = diff(&before, &after, command, decided, effects.cover);
    events.extend(
        effects
            .knockdowns
            .into_iter()
            .map(|unit| Event::KnockedDown { unit }),
    );
    Ok(events)
}

/// The units a diff needs, by id: position, hit points and whether the unit is still there.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
    units: Vec<(UnitId, GridPos, u16)>,
}

fn snapshot(battle: Option<&Battle>) -> Snapshot {
    let units = battle
        .map(|b| {
            b.unit_ids()
                .into_iter()
                .filter_map(|id| b.unit(id).map(|u| (id, u.pos(), u.hp())))
                .collect()
        })
        .unwrap_or_default();
    Snapshot { units }
}

fn diff(
    before: &Snapshot,
    after: &Snapshot,
    command: &Command,
    decided: Option<bool>,
    cover: Option<CoverImpact>,
) -> Vec<Event> {
    let mut events = Vec::new();
    let Command::Battle(battle_cmd) = command else {
        return events;
    };
    if let crate::battle::Command::Shoot { unit, target }
    | crate::battle::Command::Attack { unit, target } = battle_cmd
    {
        if decided == Some(false) {
            events.push(Event::Missed {
                attacker: *unit,
                target: *target,
            });
            events.extend(cover.map(Event::HitCover));
            // A released utility can still kill a unit, even the missed target.
        } else {
            let damage = hp_lost(before, after, *target).unwrap_or_else(|| {
                // A killing hit dealt the target's remaining hit points.
                before
                    .units
                    .iter()
                    .find(|(id, _, _)| id == target)
                    .map_or(0, |(_, _, hp)| *hp)
            });
            if damage > 0 {
                events.push(Event::Hit {
                    attacker: *unit,
                    target: *target,
                    damage,
                });
            }
        }
    }
    for (id, _, hp) in &before.units {
        let still_there = after.units.iter().find(|(a, _, _)| a == id);
        match still_there {
            None if *hp > 0 => events.push(Event::Killed { unit: *id }),
            Some((_, pos, _)) => {
                let moved = before
                    .units
                    .iter()
                    .find(|(b, _, _)| b == id)
                    .is_some_and(|(_, old, _)| old != pos);
                if moved {
                    events.push(Event::Moved {
                        unit: *id,
                        to: *pos,
                    });
                }
            }
            None => {}
        }
    }
    events
}

/// Hit points a unit lost, or `None` if it is no longer in the battle.
fn hp_lost(before: &Snapshot, after: &Snapshot, id: UnitId) -> Option<u16> {
    let old = before.units.iter().find(|(b, _, _)| *b == id)?.2;
    let new = after
        .units
        .iter()
        .find(|(a, _, _)| *a == id)
        .map(|(_, _, hp)| *hp)?;
    Some(old.saturating_sub(new))
}
