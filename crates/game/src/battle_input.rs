//! What a click on a grid cell means for the active squad unit.
//!
//! This is the pure half of battle input: no window, no Bevy types. The other half turns
//! the cursor into a cell. Keeping them apart lets the rule be tested headless.

use sim::battle::{Battle, Command, Side, in_melee_reach};
use sim::grid::{GridPos, TileGrid};

/// The single command a click on `cell` issues for the active unit, or `None` if the
/// click is not a one-command action. Only squad units take clicks; enemies act through
/// the AI.
///
/// - An enemy within melee reach: attack it, or restrain it once it is unconscious. A legal shot is the default at range.
/// - A neighbouring control: use it. A lift pad is walkable.
/// - A wall or prop within melee reach: attack it (it may carry a city system).
/// - An orthogonal neighbour with a civilian: tell them to evacuate.
/// - An adjacent empty cell on the map: move there.
/// - Anything else (far cells, friendly units, off the map, an enemy's turn): nothing.
///   `commands_for_click` turns a far click into a walk.
pub fn command_for_click(grid: &TileGrid, battle: &Battle, cell: GridPos) -> Option<Command> {
    let me = battle.unit(battle.active()?)?;
    if me.side() != Side::Squad || !grid.in_bounds(cell) {
        return None;
    }
    // The same reach the battle checks for attacks: a diagonal past a sealed corner is
    // out, so a click never issues a command the battle would refuse for its corner.
    if !in_melee_reach(grid, me.pos(), cell) {
        return shot_for_cell(grid, battle, cell)
            .filter(|_| battle.occupant(cell).is_none_or(|u| u.down().is_none()))
            .filter(|command| battle.check(grid, *command).is_ok());
    }
    // The caller can still request a walk to remembered terrain. A click
    // must never select a hidden occupant or operate an unseen fixture.
    if let Some(patient) = battle
        .units()
        .find(|u| u.occupies(cell) && matches!(u.down(), Some(sim::soldiers::Down::Bleeding(_))))
    {
        return Some(Command::Stabilise {
            unit: me.id(),
            target: patient.id(),
        });
    }
    if !squad_sees(grid, battle, cell) {
        return None;
    }
    let orthogonal = distance(me.pos(), cell) == 1;
    let occupant = battle.occupant(cell);
    if let Some(u) = occupant {
        // A plain click never kills someone who can be taken alive (ADR 0027).
        if let Some(down) = u.down().filter(|_| u.side() == Side::Enemy) {
            return matches!(down, sim::soldiers::Down::Unconscious(_)).then_some(
                Command::Restrain {
                    unit: me.id(),
                    target: u.id(),
                },
            );
        }
        return u.side().hostile_to(me.side()).then_some(Command::Attack {
            unit: me.id(),
            target: u.id(),
        });
    }
    if let Some(c) = battle.crowd().present().iter().find(|c| c.pos() == cell) {
        if let Some(down) = c.down() {
            return matches!(down, sim::soldiers::Down::Bleeding(_)).then_some(
                Command::StabiliseCivilian {
                    unit: me.id(),
                    civilian: c.id(),
                },
            );
        }
        // Evacuation orders still need an orthogonal neighbour.
        return orthogonal.then_some(Command::Evacuate {
            unit: me.id(),
            civilian: c.id(),
        });
    }
    // A plain click must never break a control. Walk over floor controls
    // and through ordinary doors. Operate blocking controls where possible.
    if let Some(fixture) = grid.fixture(cell)
        && !grid.walk_door(cell)
        && !sim::path::is_standable(grid, cell)
    {
        use sim::grid::{Device, Fixture};
        return match fixture {
            Fixture::Device(Device::Cart | Device::Barrel | Device::Locked) => None,
            _ => Some(Command::Interact {
                unit: me.id(),
                at: cell,
            }),
        };
    }
    if !grid.walk_door(cell) && grid.get(cell).is_some_and(|part| part.blocks()) {
        return Some(Command::AttackPart {
            unit: me.id(),
            at: cell,
        });
    }
    Some(Command::Move {
        unit: me.id(),
        to: cell,
    })
}

pub(crate) fn squad_sees(grid: &TileGrid, battle: &Battle, cell: GridPos) -> bool {
    battle.units().any(|unit| {
        unit.side() == Side::Squad
            && unit.down().is_none()
            && sim::fog::sees_from_facing(grid, unit.pos(), cell, unit.facing())
    })
}

/// An armed agent can select a visible enemy. The sim decides whether that agent
/// has the line of sight, range and AP to shoot from its own cell.
pub(crate) fn shot_for_cell(grid: &TileGrid, battle: &Battle, cell: GridPos) -> Option<Command> {
    let me = battle.unit(battle.active()?)?;
    if me.side() != Side::Squad
        || me.weapon().is_none()
        || battle.outcome().is_some()
        || battle.carrying(me.id())
    {
        return None;
    }
    let target = battle
        .units()
        .find(|unit| unit.side() == Side::Enemy && unit.occupies(cell))?;
    squad_sees(grid, battle, cell).then_some(Command::Shoot {
        unit: me.id(),
        target: target.id(),
    })
}

/// Every command a click on `cell` issues, in order: the single command from
/// `command_for_click` if there is one, otherwise one `Move` per step of the cheapest
/// route to a cell in the unit's reach (`Battle::route`). Empty if the click means
/// nothing.
pub fn commands_for_click(grid: &TileGrid, battle: &Battle, cell: GridPos) -> Vec<Command> {
    if let Some(c) = command_for_click(grid, battle, cell) {
        return vec![c];
    }
    let Some(me) = battle.active().and_then(|id| battle.unit(id)) else {
        return Vec::new();
    };
    if me.side() != Side::Squad {
        return Vec::new();
    }
    battle
        .route(grid, cell)
        .unwrap_or_default()
        .into_iter()
        .map(|to| Command::Move { unit: me.id(), to })
        .collect()
}

fn distance(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + u16::from(a.z.abs_diff(b.z))
}
