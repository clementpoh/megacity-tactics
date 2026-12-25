//! A scripted agent shoots back at a standing enemy it can see before following its route.
use sim::{
    battle::{Battle, Command},
    grid::TileGrid,
    turn::UnitId,
};

pub(super) fn shot(grid: &TileGrid, b: &Battle, unit: UnitId) -> Option<Command> {
    let side = b.unit(unit)?.side();
    b.units()
        .filter(|u| u.side().hostile_to(side) && u.down().is_none())
        .map(|u| Command::Shoot {
            unit,
            target: u.id(),
        })
        .find(|&c| b.check(grid, c).is_ok())
}
