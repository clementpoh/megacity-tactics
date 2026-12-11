//! Civilians and witnesses (design doc, "Witnesses, collateral and civilians").
//!
//! Civilians are not in the initiative round. They act together in one civilian phase
//! at the end of each round (ADR 0003), so a long crowd never drags the turn order.
//! A civilian becomes a witness on line of sight to a horror event. In the prototype
//! the only horror event is an enemy unit being in view; horror tech and rule-breaking
//! effects come later. Ordinary gunfire never makes a witness.
//!
//! Prototype rules, provisional until playtesting:
//! - A civilian who is not evacuating stays where it is.
//! - An evacuating civilian walks up to `CIVILIAN_STEPS` tiles per civilian phase
//!   toward the nearest map edge, in a straight line, and leaves the map from an edge
//!   tile. A wall, a prop or anyone in the way stops it for that phase. Real paths
//!   arrive with pathfinding.
//! - Witnessing is permanent: leaving the map does not unsee anything.
//! - Civilians cannot be attacked yet. Civilian harm (design doc, "Civilian harm") needs
//!   area damage, which does not exist yet.

use crate::grid::{FactionId, GridPos, PartKind, TileGrid};

/// Tiles an evacuating civilian walks in one civilian phase.
pub const CIVILIAN_STEPS: u8 = 2;
/// AP a squad unit spends to order an adjacent civilian to evacuate.
pub const EVACUATE_AP: u8 = 1;

/// Identifies one civilian. Separate from `UnitId`, so a civilian can never be the
/// target of a unit command such as an attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilianId(pub u16);

/// Who a witness reports to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Affiliation {
    /// An ordinary citizen: what they see lowers citywide secrecy.
    Public,
    /// Faction personnel: they report to their faction, which learns part of the truth.
    Faction(FactionId),
}

/// Whether a civilian has seen a horror event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Awareness {
    Unaware,
    Witness,
}

/// What a civilian does in the civilian phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Staying,
    Evacuating,
}

/// One civilian. Fields are private: a civilian starts unaware and staying, and only
/// battle commands and the civilian phase change it (ADR 0006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Civilian {
    id: CivilianId,
    pos: GridPos,
    affiliation: Affiliation,
    awareness: Awareness,
    movement: Movement,
}

impl Civilian {
    pub fn new(id: CivilianId, pos: GridPos, affiliation: Affiliation) -> Self {
        Self {
            id,
            pos,
            affiliation,
            awareness: Awareness::Unaware,
            movement: Movement::Staying,
        }
    }

    pub fn id(&self) -> CivilianId {
        self.id
    }

    pub fn pos(&self) -> GridPos {
        self.pos
    }

    pub fn affiliation(&self) -> Affiliation {
        self.affiliation
    }

    pub fn awareness(&self) -> Awareness {
        self.awareness
    }

    pub fn movement(&self) -> Movement {
        self.movement
    }
}

/// Why an evacuation order was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvacuateError {
    /// No civilian with that id is on the map (unknown, or already evacuated).
    NotPresent,
    AlreadyEvacuating,
}

/// Every civilian in a battle: those still on the map, and those who have left it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crowd {
    /// On the map, sorted by id so every phase processes them in the same order.
    present: Vec<Civilian>,
    /// Left the map by evacuating, in the order they left.
    evacuated: Vec<Civilian>,
}

impl Crowd {
    /// A crowd from a starting list. Duplicate ids and civilians sharing a tile with an
    /// earlier civilian keep the first one, so the crowd starts in a state the rules can
    /// reach.
    pub fn new(civilians: impl IntoIterator<Item = Civilian>) -> Self {
        let mut present: Vec<Civilian> = Vec::new();
        for c in civilians {
            if !present.iter().any(|p| p.id == c.id || p.pos == c.pos) {
                present.push(c);
            }
        }
        present.sort_by_key(|c| c.id);
        Self {
            present,
            evacuated: Vec::new(),
        }
    }

    /// Civilians still on the map, in id order.
    pub fn present(&self) -> &[Civilian] {
        &self.present
    }

    /// Civilians who have left the map, in the order they left.
    pub fn evacuated(&self) -> &[Civilian] {
        &self.evacuated
    }

    /// Every civilian, on the map or not, who has seen a horror event.
    pub fn witnesses(&self) -> impl Iterator<Item = &Civilian> + '_ {
        self.present
            .iter()
            .chain(&self.evacuated)
            .filter(|c| c.awareness == Awareness::Witness)
    }

    pub fn get(&self, id: CivilianId) -> Option<&Civilian> {
        self.present.iter().find(|c| c.id == id)
    }

    pub(crate) fn occupies(&self, pos: GridPos) -> bool {
        self.present.iter().any(|c| c.pos == pos)
    }

    pub(crate) fn order_evacuation(&mut self, id: CivilianId) -> Result<(), EvacuateError> {
        let c = self
            .present
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or(EvacuateError::NotPresent)?;
        if c.movement == Movement::Evacuating {
            return Err(EvacuateError::AlreadyEvacuating);
        }
        c.movement = Movement::Evacuating;
        Ok(())
    }

    /// Every civilian on the map who can see a horror event becomes a witness.
    pub(crate) fn notice(&mut self, grid: &TileGrid, horrors: &[GridPos]) {
        for c in &mut self.present {
            if c.awareness == Awareness::Unaware
                && horrors.iter().any(|h| has_line_of_sight(grid, c.pos, *h))
            {
                c.awareness = Awareness::Witness;
            }
        }
    }

    /// The civilian phase: evacuating civilians walk toward the nearest edge and leave
    /// from it. `unit_at` says whether a unit stands on a tile.
    pub(crate) fn civilian_phase(&mut self, grid: &TileGrid, unit_at: impl Fn(GridPos) -> bool) {
        let ids: Vec<CivilianId> = self
            .present
            .iter()
            .filter(|c| c.movement == Movement::Evacuating)
            .map(|c| c.id)
            .collect();
        for id in ids {
            for _ in 0..CIVILIAN_STEPS {
                let Some(i) = self.present.iter().position(|c| c.id == id) else {
                    break;
                };
                let pos = self.present[i].pos;
                match exit_step(grid, pos) {
                    Step::Leave => {
                        let c = self.present.remove(i);
                        self.evacuated.push(c);
                        break;
                    }
                    Step::To(next) => {
                        let free = !walls_off(grid, next) && !unit_at(next) && !self.occupies(next);
                        if !free {
                            break;
                        }
                        self.present[i].pos = next;
                    }
                }
            }
        }
    }
}

enum Step {
    Leave,
    To(GridPos),
}

/// The next step toward the nearest map edge on the civilian's level. Ties between
/// edges break in a fixed order: west, east, north, south.
fn exit_step(grid: &TileGrid, p: GridPos) -> Step {
    let (w, d, _) = grid.dims();
    let west = p.x;
    let east = w.saturating_sub(1).saturating_sub(p.x);
    let north = p.y;
    let south = d.saturating_sub(1).saturating_sub(p.y);
    let nearest = west.min(east).min(north).min(south);
    if nearest == 0 {
        return Step::Leave;
    }
    let mut next = p;
    if nearest == west {
        next.x -= 1;
    } else if nearest == east {
        next.x += 1;
    } else if nearest == north {
        next.y -= 1;
    } else {
        next.y += 1;
    }
    Step::To(next)
}

/// Whether a part on this tile stops a civilian walking onto it.
fn walls_off(grid: &TileGrid, p: GridPos) -> bool {
    matches!(
        grid.get(p).map(|part| part.kind),
        Some(PartKind::Wall | PartKind::Prop)
    )
}

/// Placeholder line of sight until `sim::los::has_line_of_sight` lands from the line of
/// sight work, with the same signature and the same rules for one level: symmetric,
/// endpoints never block, walls block, props and rubble do not. Lines between levels are
/// treated as blocked by the floor. Replace this with the real one when it merges.
fn has_line_of_sight(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    if !grid.in_bounds(from) || !grid.in_bounds(to) {
        return false;
    }
    if from.z != to.z {
        return false;
    }
    // Walk the line from the lower endpoint, so a sees b exactly when b sees a.
    let (a, b) = if (from.x, from.y) <= (to.x, to.y) {
        (from, to)
    } else {
        (to, from)
    };
    line(a, b)
        .into_iter()
        .filter(|p| *p != a && *p != b)
        .all(|p| grid.get(p).map(|part| part.kind) != Some(PartKind::Wall))
}

/// Integer Bresenham line from `a` to `b` on one level, both ends included.
fn line(a: GridPos, b: GridPos) -> Vec<GridPos> {
    let (x0, y0) = (i32::from(a.x), i32::from(a.y));
    let (x1, y1) = (i32::from(b.x), i32::from(b.y));
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    let mut out = Vec::new();
    loop {
        if let (Ok(px), Ok(py)) = (u16::try_from(x), u16::try_from(y)) {
            out.push(GridPos {
                x: px,
                y: py,
                z: a.z,
            });
        }
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{MapPart, Material, TileGridBuilder};

    fn wall() -> MapPart {
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: None,
            value: 0,
            hp: 5,
            embedded: None,
        }
    }

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    #[test]
    fn sight_is_blocked_by_a_wall_between_but_not_at_the_ends() {
        let mut b = TileGridBuilder::new(5, 1, 1);
        b.place(at(2, 0), wall());
        let g = b.build();
        assert!(!has_line_of_sight(&g, at(0, 0), at(4, 0)));
        assert!(has_line_of_sight(&g, at(0, 0), at(1, 0)));
        assert!(has_line_of_sight(&g, at(2, 0), at(4, 0)));
    }

    #[test]
    fn sight_is_symmetric_on_a_diagonal() {
        let mut b = TileGridBuilder::new(6, 6, 1);
        b.place(at(2, 1), wall());
        let g = b.build();
        for (p, q) in [(at(0, 0), at(5, 3)), (at(0, 3), at(5, 0))] {
            assert_eq!(has_line_of_sight(&g, p, q), has_line_of_sight(&g, q, p));
        }
    }

    #[test]
    fn the_nearest_edge_wins_and_an_edge_tile_leaves() {
        let g = TileGrid::new(5, 5, 1);
        assert!(matches!(exit_step(&g, at(1, 2)), Step::To(p) if p == at(0, 2)));
        assert!(matches!(exit_step(&g, at(2, 3)), Step::To(p) if p == at(2, 4)));
        assert!(matches!(exit_step(&g, at(0, 2)), Step::Leave));
    }
}
