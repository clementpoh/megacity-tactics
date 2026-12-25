//! Windows: people the sleeper sees through (ADR 0021, provisional; roster in
//! `docs/design/enemies.md`).
//!
//! - A Window starts as an ordinary-looking civilian (`civilians::Nature::Window`). It
//!   witnesses, flees and evacuates like anyone else.
//! - At the start of the civilian phase after it first witnesses a horror, if it is still
//!   on the map, it leaves the crowd and becomes an enemy unit of kind `Window` on its
//!   cell, joining the next round. Blocking its view (steam, walls) or getting it off the
//!   map first stops it turning.
//! - Shared sight: while a conscious Window sees a squad unit (`fog::sees`), every enemy
//!   knows where that unit is and may approach it. ADR 0038 also lets nearby standard
//!   enemies report a location, which alone never grants sight.
//!
//! - A turned Window keeps the gun it carried. It takes `WINDOW_AIM_PENALTY` off every shot,
//!   and never looks for cover or goes on Guard (`enemy_ai`).
//! - Some patrol members have already turned when the squad arrives (`issue::Grade::turned`).
//!
//! The numbers are named constants, to be tuned by playtesting.

use crate::battle::{Battle, Side, Unit, UnitKind};
use crate::civilians::Civilian;
use crate::fog::sees;
use crate::grid::{GridPos, TileGrid};
use crate::turn::UnitId;

/// A turned Window's hit points.
pub const WINDOW_HP: u16 = 8;
/// A turned Window's initiative.
pub const WINDOW_INITIATIVE: u8 = 5;
/// Accuracy a turned Window loses with any gun: the sleeper drives a body it does not
/// understand.
pub const WINDOW_AIM_PENALTY: u8 = 30;
/// A turned Window's unit id is this plus its civilian id, clear of the ids a map hands out
/// and of the press's civilian ids.
pub const WINDOW_UNIT_BASE: u16 = 2000;

/// The enemy a Window civilian turns into, on its cell, still holding what it carried.
pub fn turned(c: &Civilian) -> Unit {
    let unit = Unit::new(
        UnitId(WINDOW_UNIT_BASE.saturating_add(c.id().0)),
        Side::Enemy,
        c.pos(),
        WINDOW_HP,
        WINDOW_INITIATIVE,
    )
    .with_kind(UnitKind::Window);
    match c.weapon() {
        Some(gun) => unit.with_weapon(gun),
        None => unit,
    }
}

/// Whether any conscious Window sees the cell `p`, so every enemy knows what stands there.
pub fn window_sees(grid: &TileGrid, battle: &Battle, p: GridPos) -> bool {
    window_within(grid, battle, p, crate::fog::SIGHT_RADIUS)
}

/// Whether any conscious Window has noticed `unit`. A Watcher's coat hides it from afar.
pub(crate) fn window_notices(grid: &TileGrid, battle: &Battle, unit: &Unit) -> bool {
    window_within(grid, battle, unit.pos(), unit.notice_radius())
}

fn window_within(grid: &TileGrid, battle: &Battle, p: GridPos, radius: u16) -> bool {
    battle
        .unit_ids()
        .into_iter()
        .filter_map(|id| battle.unit(id))
        .filter(|u| u.kind() == UnitKind::Window && u.down().is_none())
        .any(|u| crate::ranged::distance(u.pos(), p) <= radius && sees(grid, u.pos(), p))
}
