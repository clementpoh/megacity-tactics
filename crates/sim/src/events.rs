//! What a command caused (ADR 0006, amended 2026-12-15). The sim reports its own changes as a
//! list of values, for the log and callouts to read. Events are not state: they are not stored
//! on `SimState` and are not part of the state hash. Wording is the game's (decision 4).

use crate::battle::Battle;
use crate::grid::GridPos;
use crate::replay::{Command, SimState, StepError, apply_recording_effects};
use crate::turn::UnitId;

/// One thing a command caused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A unit stepped to `to`.
    Moved { unit: UnitId, to: GridPos },
    /// An attack landed on `target` for `damage`. A kill is reported as well.
    Hit {
        attacker: UnitId,
        target: UnitId,
        damage: u16,
    },
    /// A unit left the battle with no hit points.
    Killed { unit: UnitId },
    /// The unit fell, even if this command also spent the turn it skips.
    KnockedDown { unit: UnitId },
    /// An attack was made and the roll missed: the AP was spent and nothing was dealt.
    Missed { attacker: UnitId, target: UnitId },
}

/// Apply `command` and return the events it caused, in the order they happened. A refused
/// command returns its error and no events, and leaves the state as it was.
pub fn apply_with_events(state: &mut SimState, command: &Command) -> Result<Vec<Event>, StepError> {
    apply_events(state, command, None)
}

/// `apply_with_events` with the melee roll given, for tests that need a known miss. The state
/// is changed as the real command would change it only when the roll is a hit; a miss leaves
/// the target alone. Events are the same as `apply_with_events` would report for that roll.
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
    let (decided, knockdowns) = apply_recording_effects(state, command, roll)?;
    let after = snapshot(state.battle());
    let mut events = diff(&before, &after, command, decided);
    events.extend(
        knockdowns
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
) -> Vec<Event> {
    let mut events = Vec::new();
    let Command::Battle(battle_cmd) = command else {
        return events;
    };
    // A shot reports like an attack (ADR 0023). A miss is a Missed; a hit is the damage the
    // target lost, and a killing shot is the hit points it had left, not a melee constant.
    if let crate::battle::Command::Shoot { unit, target } = battle_cmd {
        if decided == Some(false) {
            events.push(Event::Missed {
                attacker: *unit,
                target: *target,
            });
            return events;
        }
        let lost = hp_lost(before, after, *target);
        let damage = match lost {
            Some(d) => d,
            // The target left the battle: the shot dealt what it had left.
            None => before
                .units
                .iter()
                .find(|(id, _, _)| id == target)
                .map_or(0, |(_, _, hp)| *hp),
        };
        if damage > 0 {
            events.push(Event::Hit {
                attacker: *unit,
                target: *target,
                damage,
            });
        }
    }
    if let crate::battle::Command::Attack { unit, target } = battle_cmd {
        if decided == Some(false) {
            events.push(Event::Missed {
                attacker: *unit,
                target: *target,
            });
            return events;
        }
        // An attack is a hit whether or not the target survives: it spent the AP and dealt damage.
        if let Some(damage) = hp_lost(before, after, *target).filter(|d| *d > 0) {
            events.push(Event::Hit {
                attacker: *unit,
                target: *target,
                damage,
            });
        } else if hp_lost(before, after, *target).is_none() {
            // The target left the battle: the hit that killed it dealt its remaining hit points.
            let remaining = before
                .units
                .iter()
                .find(|(id, _, _)| id == target)
                .map_or(0, |(_, _, hp)| *hp);
            events.push(Event::Hit {
                attacker: *unit,
                target: *target,
                damage: remaining,
            });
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
