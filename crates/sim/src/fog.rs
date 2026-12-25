//! Fog of war and enemy sight (ADR 0013, provisional).
//!
//! A unit sees a cell when the cell is within `SIGHT_RADIUS` steps on the same level (the
//! greater of the x and y distance, so a diagonal counts as one step) and the sight line is
//! clear (`los::has_line_of_sight`, ADR 0007 and ADR 0010). The squad's view is the union of
//! its units' views. Civilians witness by the same rule (ADR 0008, review). Visibility is derived from positions and walls, so it is not part of
//! the replay state and never changes the state hash.

use std::collections::BTreeSet;

use crate::battle::{Battle, Side};
use crate::grid::{GridPos, TileGrid};
use crate::los::has_line_of_sight;

/// How far anyone sees, in steps: squad, enemies and civilians alike (ADR 0013,
/// provisional; 8 for the first playtest).
pub const SIGHT_RADIUS: u16 = 8;

/// Which way a unit faces (ADR 0019). `All` is the default: all-round sight, so units made
/// without a facing see as they always did. The eight others are the compass directions,
/// with `x` east and `y` south.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    All,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

/// The eight directions in clockwise order from north, for turning one step at a time.
const RING: [Facing; 8] = [
    Facing::North,
    Facing::NorthEast,
    Facing::East,
    Facing::SouthEast,
    Facing::South,
    Facing::SouthWest,
    Facing::West,
    Facing::NorthWest,
];

impl Facing {
    /// The facing one step clockwise (to the right). From `All`, which has no direction, it
    /// is north-east: one step right of north, the reference for a unit with no facing.
    pub fn turned_right(self) -> Facing {
        match RING.iter().position(|f| *f == self) {
            Some(i) => RING[(i + 1) % RING.len()],
            None => Facing::NorthEast,
        }
    }

    /// The facing one step anticlockwise (to the left). From `All` it is north-west.
    pub fn turned_left(self) -> Facing {
        match RING.iter().position(|f| *f == self) {
            Some(i) => RING[(i + RING.len() - 1) % RING.len()],
            None => Facing::NorthWest,
        }
    }

    /// The facing for a unit step `(dx, dy)`, or `None` unless it is one of the eight.
    pub fn from_step(dx: i32, dy: i32) -> Option<Facing> {
        RING.iter().copied().find(|f| f.step() == Some((dx, dy)))
    }

    /// The unit step this facing points along, or `None` for `All`.
    pub fn step(self) -> Option<(i32, i32)> {
        match self {
            Facing::All => None,
            Facing::North => Some((0, -1)),
            Facing::NorthEast => Some((1, -1)),
            Facing::East => Some((1, 0)),
            Facing::SouthEast => Some((1, 1)),
            Facing::South => Some((0, 1)),
            Facing::SouthWest => Some((-1, 1)),
            Facing::West => Some((-1, 0)),
            Facing::NorthWest => Some((-1, -1)),
        }
    }
}

/// Whether `to` lies in the front arc of a unit at `from` facing `facing` (ADR 0019): the
/// facing's own direction, the two beside it and the two beyond those, five of the eight
/// directions. `All` has no front and sees everything. A cell in the same spot is in front.
pub fn in_front_arc(from: GridPos, to: GridPos, facing: Facing) -> bool {
    let Some((fx, fy)) = facing.step() else {
        return true;
    };
    let dx = i32::from(to.x) - i32::from(from.x);
    let dy = i32::from(to.y) - i32::from(from.y);
    if dx == 0 && dy == 0 {
        return true;
    }
    // The front arc is the directions whose dot product with the facing is not negative:
    // the facing (1), its two neighbours (1 each), and the two beside them on the axis
    // (0 each). That is five of the eight directions, and it is symmetric about the facing.
    // The three directions behind (dot -1) are excluded.
    fx * dx + fy * dy >= 0
}

/// Whether a unit at `from` facing `facing` sees the cell `to`: the same radius and line of
/// sight as `sees`, restricted to the front arc for a unit with a facing (ADR 0019).
pub fn sees_from_facing(grid: &TileGrid, from: GridPos, to: GridPos, facing: Facing) -> bool {
    in_front_arc(from, to, facing) && sees(grid, from, to)
}

/// Whether a unit standing at `from` sees the cell `to`.
pub fn sees(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) <= SIGHT_RADIUS
        && has_line_of_sight(grid, from, to)
}

/// Every cell the squad can see: the union of what each living squad unit and each drone sees.
pub fn squad_view(grid: &TileGrid, battle: &Battle) -> BTreeSet<GridPos> {
    let mut seen = BTreeSet::new();
    for unit in battle
        .units()
        .filter(|u| u.side() == Side::Squad && u.down().is_none())
    {
        for (cell, _) in grid.iter() {
            if sees_from_facing(grid, unit.pos(), cell, unit.facing()) {
                seen.insert(cell);
            }
        }
    }
    // A spotter drone looks every way at once.
    for (_, at) in battle.drones() {
        seen.extend(grid.iter().map(|(p, _)| p).filter(|&p| sees(grid, at, p)));
    }
    seen
}
