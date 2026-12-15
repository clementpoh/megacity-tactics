//! The tactical map grid.
//!
//! The grid is the authoritative map state (see `docs/decisions/0004`).
//! Pathfinding, line of sight and destruction read and write it; rendering follows it.
//! Nothing in this module depends on rendering, so it can be unit-tested headless.

/// A cell position. `z` is the level (0 = ground level of the map).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridPos {
    pub x: u16,
    pub y: u16,
    pub z: u8,
}

/// Placeholder faction id until the faction roster lives in data files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactionId(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Concrete,
    Metal,
    Wood,
    Glass,
}

impl Material {
    /// Whether fire can start on, spread over and damage this material (ADR 0010).
    pub fn flammable(self) -> bool {
        self == Material::Wood
    }
}

/// A city system running through a map part. Breaking the part breaks the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbeddedSystem {
    WaterMain,
    PowerConduit,
    GasLine,
}

/// A city system embedded in a part, with its own owner and value. The system's owner
/// is often not the part's owner (a water monopoly's main inside a district's wall), so
/// breaking one part can damage two factions' property (design doc, "Environment").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Embedded {
    pub system: EmbeddedSystem,
    pub owner: Option<FactionId>,
    /// Value used for the collateral tally, counted separately from the part's value.
    pub value: u32,
}

mod surfaces;

pub use surfaces::{ELECTRIFIED_ROUNDS, Element, FIRE_PART_DAMAGE, FIRE_ROUNDS, STEAM_ROUNDS};

/// What covers a cell's floor (ADR 0010). Timed surfaces carry the rounds they have left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Water,
    /// Water carrying current. Goes back to plain water when its rounds run out.
    ElectrifiedWater {
        rounds: u8,
    },
    Fire {
        rounds: u8,
    },
}

/// What hangs in a cell's air (ADR 0010). Steam acts like smoke and blocks sight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cloud {
    Steam { rounds: u8 },
}

/// How far a burst water main floods, in steps across the level. Provisional.
pub const FLOOD_RADIUS: u16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Floor,
    Wall,
    Prop,
    /// What a destroyed part leaves behind: rough terrain or low cover.
    Rubble,
    /// A way between levels: a unit on stairs can step straight up to the cell above,
    /// and down from that cell. Standable, and open to sight between the two levels.
    Stairs,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapPart {
    pub kind: PartKind,
    pub material: Material,
    pub owner: Option<FactionId>,
    /// Value used for the collateral tally.
    pub value: u32,
    pub hp: u16,
    pub embedded: Option<Embedded>,
}

impl MapPart {
    /// Walls and props stop units and water; floors and rubble do not.
    pub fn blocks(&self) -> bool {
        matches!(self.kind, PartKind::Wall | PartKind::Prop)
    }
}

/// What happened when a part took damage.
#[derive(Clone, Debug, PartialEq)]
pub enum DamageOutcome {
    NoPart,
    Damaged {
        remaining_hp: u16,
    },
    Destroyed {
        owner: Option<FactionId>,
        value: u32,
        /// The city system that broke with the part, if any. A water main floods the
        /// area around the part as it breaks.
        released: Option<Embedded>,
    },
}

/// Builds a map before any simulation runs. Placing parts here is the only way to
/// write cells directly. A part that `damage` would never leave on the map (rubble, or
/// zero hit points) is refused, so a map can only start in a state the rules can reach
/// (ADR 0006).
#[derive(Clone, Debug)]
pub struct TileGridBuilder {
    grid: TileGrid,
}

impl TileGridBuilder {
    pub fn new(width: u16, depth: u16, levels: u8) -> Self {
        Self {
            grid: TileGrid::new(width, depth, levels),
        }
    }

    /// Place a part at `p`. Off-map positions and parts `damage` could never produce are
    /// ignored.
    pub fn place(&mut self, p: GridPos, part: MapPart) -> &mut Self {
        let reachable = part.kind != PartKind::Rubble && part.hp > 0;
        if let Some(i) = self.grid.index(p).filter(|_| reachable) {
            if part.blocks() {
                self.grid.surfaces[i] = None;
            }
            self.grid.cells[i] = Some(part);
        }
        self
    }

    /// Mark `p` as an exit: civilians leave the mission from exit tiles (ADR 0008,
    /// amended). Off-map positions are ignored.
    pub fn exit(&mut self, p: GridPos) -> &mut Self {
        if self.grid.in_bounds(p) && !self.grid.exits.contains(&p) {
            self.grid.exits.push(p);
            self.grid.exits.sort();
        }
        self
    }

    /// Place standing water on a cell that already has a supporting part. Uses the
    /// same surface rule as a flood, so water cannot occupy a wall or empty space.
    pub fn water(&mut self, p: GridPos) -> &mut Self {
        self.grid.hit(p, Element::Water);
        self
    }

    pub fn build(self) -> TileGrid {
        self.grid
    }
}

/// The map: one optional part and one optional surface per cell, stored flat.
#[derive(Clone, Debug)]
pub struct TileGrid {
    width: u16,
    depth: u16,
    levels: u8,
    cells: Vec<Option<MapPart>>,
    surfaces: Vec<Option<Surface>>,
    clouds: Vec<Option<Cloud>>,
    /// Exit tiles, sorted. Empty means every edge tile is an exit.
    exits: Vec<GridPos>,
}

impl TileGrid {
    pub fn new(width: u16, depth: u16, levels: u8) -> Self {
        let len = width as usize * depth as usize * levels as usize;
        Self {
            width,
            depth,
            levels,
            cells: vec![None; len],
            surfaces: vec![None; len],
            clouds: vec![None; len],
            exits: Vec::new(),
        }
    }

    pub fn dims(&self) -> (u16, u16, u8) {
        (self.width, self.depth, self.levels)
    }

    pub fn in_bounds(&self, p: GridPos) -> bool {
        p.x < self.width && p.y < self.depth && p.z < self.levels
    }

    /// Every cell in a fixed order (level, then row, then column), with its part if any.
    pub fn iter(&self) -> impl Iterator<Item = (GridPos, Option<&MapPart>)> + '_ {
        (0..self.levels).flat_map(move |z| {
            (0..self.depth).flat_map(move |y| {
                (0..self.width).map(move |x| {
                    let p = GridPos { x, y, z };
                    (p, self.get(p))
                })
            })
        })
    }

    fn index(&self, p: GridPos) -> Option<usize> {
        self.in_bounds(p).then(|| {
            (p.z as usize * self.depth as usize + p.y as usize) * self.width as usize + p.x as usize
        })
    }

    pub fn get(&self, p: GridPos) -> Option<&MapPart> {
        self.index(p).and_then(|i| self.cells[i].as_ref())
    }

    /// The surface covering the cell at `p`, if any.
    pub fn surface(&self, p: GridPos) -> Option<Surface> {
        self.index(p).and_then(|i| self.surfaces[i])
    }

    /// The exit tiles the map lists, sorted. Empty if it lists none.
    pub fn exits(&self) -> &[GridPos] {
        &self.exits
    }

    /// Whether civilians can leave the mission from `p`. A map that lists no exits
    /// treats every tile on its outer edge as one, as civilians did before exits existed.
    pub fn is_exit(&self, p: GridPos) -> bool {
        if !self.in_bounds(p) {
            return false;
        }
        if self.exits.is_empty() {
            let (w, d, _) = self.dims();
            p.x == 0 || p.y == 0 || p.x + 1 == w || p.y + 1 == d
        } else {
            self.exits.binary_search(&p).is_ok()
        }
    }

    /// The cloud in the cell at `p`, if any.
    pub fn cloud(&self, p: GridPos) -> Option<Cloud> {
        self.index(p).and_then(|i| self.clouds[i])
    }

    /// Apply damage to the part at `p`. A destroyed part turns into rubble that stays
    /// on the map, and reports who owned it, its value and any released city system.
    /// A released city system acts on the area around `p` (ADR 0010): a water main
    /// floods, a power conduit electrifies water, a gas line lights fire.
    pub fn damage(&mut self, p: GridPos, amount: u16) -> DamageOutcome {
        let Some(i) = self.index(p) else {
            return DamageOutcome::NoPart;
        };
        let Some(part) = self.cells[i].as_mut() else {
            return DamageOutcome::NoPart;
        };
        if part.kind == PartKind::Rubble {
            return DamageOutcome::NoPart;
        }
        part.hp = part.hp.saturating_sub(amount);
        if part.hp > 0 {
            return DamageOutcome::Damaged {
                remaining_hp: part.hp,
            };
        }
        let outcome = DamageOutcome::Destroyed {
            owner: part.owner,
            value: part.value,
            released: part.embedded,
        };
        *part = MapPart {
            kind: PartKind::Rubble,
            material: part.material,
            owner: part.owner,
            value: 0,
            hp: 0,
            embedded: None,
        };
        if let DamageOutcome::Destroyed {
            released: Some(e), ..
        } = &outcome
        {
            self.release(p, e.system);
        }
        debug_assert!(
            self.cells[i].as_ref().is_some_and(|part| {
                part.kind == PartKind::Rubble
                    && part.hp == 0
                    && part.value == 0
                    && part.embedded.is_none()
            }),
            "a destroyed part must leave non-targetable rubble without collateral or a city system"
        );
        outcome
    }

    /// Cover cells around `origin` with water: every cell on the same level reachable
    /// in at most `FLOOD_RADIUS` steps (no diagonals) through cells that hold water,
    /// meaning cells with a floor or rubble. Walls and props stop it, and so does an
    /// empty cell; water does not fall to lower levels yet. Provisional rules.
    fn flood(&mut self, origin: GridPos) {
        let mut seen = vec![false; self.cells.len()];
        let mut frontier = std::collections::VecDeque::from([(origin, 0u16)]);
        while let Some((p, dist)) = frontier.pop_front() {
            let Some(i) = self.index(p) else { continue };
            if seen[i] {
                continue;
            }
            seen[i] = true;
            let holds_water = self.cells[i].as_ref().is_some_and(|part| !part.blocks());
            if !holds_water {
                continue;
            }
            self.hit(p, Element::Water);
            if dist < FLOOD_RADIUS {
                for n in neighbours_on_level(p) {
                    frontier.push_back((n, dist + 1));
                }
            }
        }
    }
}

/// The four cells next to `p` on its level, in a fixed order. Positions off the low
/// edge are left out; positions off the high edge are refused later by `index`.
pub(crate) fn neighbours_on_level(p: GridPos) -> impl Iterator<Item = GridPos> {
    let GridPos { x, y, z } = p;
    [
        y.checked_sub(1).map(|y| GridPos { x, y, z }),
        x.checked_sub(1).map(|x| GridPos { x, y, z }),
        x.checked_add(1).map(|x| GridPos { x, y, z }),
        y.checked_add(1).map(|y| GridPos { x, y, z }),
    ]
    .into_iter()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(owner: u8, hp: u16, embedded: Option<Embedded>) -> MapPart {
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: Some(FactionId(owner)),
            value: 100,
            hp,
            embedded,
        }
    }

    const P: GridPos = GridPos { x: 2, y: 3, z: 1 };

    const MAIN: Embedded = Embedded {
        system: EmbeddedSystem::WaterMain,
        owner: Some(FactionId(5)),
        value: 50,
    };

    #[test]
    fn out_of_bounds_is_ignored() {
        let mut b = TileGridBuilder::new(4, 4, 2);
        let far = GridPos { x: 9, y: 0, z: 0 };
        b.place(far, wall(1, 10, None));
        let mut g = b.build();
        assert_eq!(g.get(far), None);
        assert_eq!(g.damage(far, 5), DamageOutcome::NoPart);
    }

    #[test]
    fn damage_reduces_hp() {
        let mut b = TileGridBuilder::new(4, 4, 2);
        b.place(P, wall(1, 10, None));
        let mut g = b.build();
        assert_eq!(g.damage(P, 4), DamageOutcome::Damaged { remaining_hp: 6 });
    }

    #[test]
    fn standing_water_stays_on_cells_that_can_hold_it() {
        let mut b = TileGridBuilder::new(4, 4, 2);
        let floor = MapPart {
            kind: PartKind::Floor,
            ..wall(1, 10, None)
        };
        let wet = GridPos { x: 1, ..P };
        let empty = GridPos { x: 0, ..P };
        b.place(P, floor.clone())
            .water(P)
            .place(P, wall(1, 10, None));
        b.place(wet, floor).water(wet).water(empty);
        let g = b.build();
        assert_eq!(g.surface(P), None);
        assert_eq!(g.surface(wet), Some(Surface::Water));
        assert_eq!(g.surface(empty), None);
    }

    #[test]
    fn destroyed_part_leaves_rubble_and_reports_collateral() {
        let mut b = TileGridBuilder::new(4, 4, 2);
        b.place(P, wall(3, 10, Some(MAIN)));
        let mut g = b.build();
        assert_eq!(
            g.damage(P, 25),
            DamageOutcome::Destroyed {
                owner: Some(FactionId(3)),
                value: 100,
                released: Some(MAIN),
            }
        );
        assert_eq!(g.get(P).map(|p| p.kind), Some(PartKind::Rubble));
        // Rubble cannot be destroyed again, so collateral is never double-counted.
        assert_eq!(g.damage(P, 25), DamageOutcome::NoPart);
    }
}
