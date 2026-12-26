//! The tactical map grid.
//!
//! The grid is the authoritative map state (see `docs/decisions/0004`).
//! Pathfinding, line of sight and destruction read and write it; rendering follows it.
//! Nothing in this module depends on rendering, so it can be unit-tested headless.

/// The recorded room template, independent of its orientation and socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    Studio,
    Maisonette,
    Shared,
    Produce,
    Bakery,
    Textiles,
    Ward,
    Pharmacy,
    Theatre,
    Winding,
    Stamping,
    Packing,
    Records,
    Clerks,
    Registry,
    Switchgear,
    Metering,
    Distribution,
}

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
    /// A store of gas in a prop (ADR 0026). Explodes when destroyed (`GAS_TANK_BLAST`), and
    /// fire next to it cooks it off.
    GasTank,
    /// A store of water in a prop (ADR 0026). Floods `TANK_FLOOD_RADIUS` when destroyed.
    WaterTank,
    /// Machine oil behind the Caisson's plant. Spills a slick when it breaks (ADR 0010).
    OilLine,
    /// Watershed foam in a wall. Fire beside it, its control or a break sets it off.
    Sprinkler,
    /// Oil in a prop. Spills when it breaks, and bursts in a fireball if fire breaks it.
    OilBarrel,
}

impl EmbeddedSystem {
    /// Whether this is a stored system that only a prop can hold (ADR 0026).
    pub fn is_tank(self) -> bool {
        matches!(
            self,
            EmbeddedSystem::GasTank | EmbeddedSystem::WaterTank | EmbeddedSystem::OilBarrel
        )
    }
}

/// A tank's hit points: the same as a system wall, so two hits break one (ADR 0026).
pub const TANK_HP: u16 = 8;
/// How far a burst water tank floods, one step further than a main (ADR 0026).
pub const TANK_FLOOD_RADIUS: u16 = 3;

/// What an explosion does (ADR 0026): one shared blast rule, with numbers per source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlastProfile {
    /// Steps the blast spreads across its level through open cells.
    pub radius: u16,
    /// Damage to a wall or prop at the source (a placed charge's target).
    pub source_damage: u16,
    /// Damage to every wall or prop the blast reaches.
    pub area_damage: u16,
    /// Damage to every unit in the blast area. The grid never touches units: `Battle` deals it.
    pub unit_damage: u16,
    /// Whether the blast sets fire to its whole area.
    pub fire: bool,
}

/// A gas tank's explosion (ADR 0026).
pub const GAS_TANK_BLAST: BlastProfile = BlastProfile {
    radius: 2,
    source_damage: 0,
    area_damage: 10,
    unit_damage: 6,
    fire: true,
};

pub const GAS_BARREL_BLAST: BlastProfile = BlastProfile {
    radius: 1,
    area_damage: 6,
    unit_damage: 4,
    ..GAS_TANK_BLAST
};

/// A breaching charge on a wall or prop (ADR 0024, 0026).
pub const CHARGE_BLAST: BlastProfile = BlastProfile {
    radius: 1,
    source_damage: 20,
    area_damage: 0,
    unit_damage: 4,
    fire: false,
};

/// The Bureau's own charge (research S5): as strong, but it shakes whatever is around it.
pub const HOME_CHARGE_BLAST: BlastProfile = BlastProfile {
    radius: 2,
    area_damage: 6,
    ..CHARGE_BLAST
};

/// One explosion that happened: where, with which profile, and the open cells it filled.
/// Units and civilians standing in `area` are caught in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blast {
    pub source: GridPos,
    pub profile: BlastProfile,
    pub area: Vec<GridPos>,
}

/// Everything one hit on the map did: every part damaged, in order (the part hit first,
/// then whatever its release broke), and every explosion. Chains are reported in full, so
/// collateral and scrutiny can count each part once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Damage {
    /// Isolated utilities still have an owner and repair cost but no burst.
    pub isolated: Vec<Embedded>,
    pub outcomes: Vec<(GridPos, DamageOutcome)>,
    pub blasts: Vec<Blast>,
    /// Raised floors broken through. Their debris is still in the air.
    pub fallen: Vec<Fallen>,
    /// Gas lines and containers that started to leak.
    pub leaks: Vec<GridPos>,
    /// Sprinklers that fire set off.
    pub sprinklers: Vec<GridPos>,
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

mod encoding;
mod fixtures;
mod terrain;
pub use terrain::{DOOR_STEP_UNITS, Device, HYDRANT_FLOOD_RADIUS, Latch, RAIL_HP};
mod surfaces;
pub use fixtures::Fixture;

pub use surfaces::{
    ELECTRIFIED_ROUNDS, Element, FIRE_PART_DAMAGE, FIRE_ROUNDS, Flow, KEY_RADIUS, STEAM_ROUNDS,
    VENT_STEAM_ROUNDS,
};

mod blast;
mod spills;
pub use spills::{
    FOAM_RADIUS, FOAM_ROUNDS, GAS_CLOUD_RADIUS, GAS_FLASH, GAS_LEAK_ROUNDS, GAS_ROUNDS,
    OIL_BARREL_RADIUS, OIL_FACTOR, OIL_FIRE_ROUNDS, OIL_FIREBALL, OIL_LINE_RADIUS,
};
mod collapse;
pub use collapse::{DECK_HP, Fallen, GLASS_HP, KEYSTONE_RADIUS, PROP_HP, Storey, WOOD_PROP_HP};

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
    /// Slippery fuel. It stays until it burns or foam covers it.
    Oil,
    /// Water does not put it out. Foam does.
    BurningOil {
        rounds: u8,
    },
    Foam {
        rounds: u8,
    },
}

impl Surface {
    pub fn burns(self) -> bool {
        matches!(self, Surface::Fire { .. } | Surface::BurningOil { .. })
    }
    pub fn live(self) -> bool {
        matches!(self, Surface::ElectrifiedWater { .. })
    }
}

/// What hangs in a cell's air (ADR 0010). Steam acts like smoke and blocks sight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cloud {
    Steam {
        rounds: u8,
    },
    /// Leaking gas. It hides nobody, and goes off all at once when lit.
    Gas {
        rounds: u8,
    },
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
    /// ignored, and so is a tank in anything but a prop (ADR 0026).
    pub fn place(&mut self, p: GridPos, part: MapPart) -> &mut Self {
        let tank_misplaced =
            part.kind != PartKind::Prop && part.embedded.is_some_and(|e| e.system.is_tank());
        let reachable = part.kind != PartKind::Rubble && part.hp > 0 && !tank_misplaced;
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

    pub(crate) fn rooms(&mut self, rooms: Option<crate::assembly::Assembly>) {
        self.grid.rooms = rooms;
    }
    /// The finished map. Raised floors can fall from here on (`collapse`).
    pub fn build(mut self) -> TileGrid {
        self.grid.terrain.collapses = true;
        self.grid.terrain.spills = true;
        self.grid.hang(|_| true);
        self.grid
    }
}

/// The map: one optional part and one optional surface per cell, stored flat.
#[derive(Clone, Debug)]
pub struct TileGrid {
    width: u16,
    depth: u16,
    levels: u8,
    rooms: Option<crate::assembly::Assembly>,
    fixtures: Vec<(GridPos, Fixture)>,
    terrain: terrain::Terrain,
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
            rooms: None,
            fixtures: Vec::new(),
            terrain: terrain::Terrain::default(),
            cells: vec![None; len],
            surfaces: vec![None; len],
            clouds: vec![None; len],
            exits: Vec::new(),
        }
    }

    pub(crate) fn has_rooms(&self) -> bool {
        self.rooms.is_some()
    }
    /// Look up the original template even after a room's furniture is damaged.
    pub fn room_at(&self, site: crate::sites::Location, p: GridPos) -> Option<RoomKind> {
        let (x, y) = site.plan_position(p)?;
        self.rooms?.kind(x, y)
    }
    pub fn rooms(&self) -> Option<[String; 4]> {
        self.rooms.map(|r| r.manifest())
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

    /// The cell stored at `i`, the inverse of `index`.
    fn position(&self, i: usize) -> GridPos {
        let (w, d) = (usize::from(self.width), usize::from(self.depth));
        GridPos {
            x: (i % w) as u16,
            y: (i / w % d) as u16,
            z: (i / w / d) as u8,
        }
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

    /// Copy only observed terrain for an impact forecast. Unknown cells
    /// cannot propagate effects or set off hidden systems in a preview.
    pub fn observed_terrain(&self, visible: impl IntoIterator<Item = GridPos>) -> Self {
        let mut scratch = Self::new(self.width, self.depth, self.levels);
        scratch.terrain.enabled = self.terrain.enabled;
        let visible: std::collections::BTreeSet<GridPos> = visible.into_iter().collect();
        scratch.remember(self, visible.iter().copied());
        scratch.terrain.collapses = self.terrain.collapses;
        scratch.terrain.spills = self.terrain.spills;
        scratch.terrain.leaks = self
            .terrain
            .leaks
            .iter()
            .filter(|(p, _)| visible.contains(p))
            .map(|(&p, &rounds)| (p, rounds))
            .collect();
        scratch.terrain.hung = self.terrain.hung.intersection(&visible).copied().collect();
        scratch.terrain.folded = self
            .terrain
            .folded
            .iter()
            .filter(|(p, _)| visible.contains(p))
            .map(|(p, slab)| (*p, slab.clone()))
            .collect();
        // Whoever sees a floor sees where it ends.
        scratch.hang(|p| visible.contains(&p) || (self.get(p).is_none() && !self.folded(p)));
        scratch
    }

    /// Refresh only visible terrain in an observer's private map. Unseen changes stay hidden.
    pub fn remember(&mut self, source: &Self, visible: impl IntoIterator<Item = GridPos>) {
        for p in visible {
            if let (Some(i), Some(j)) = (self.index(p), source.index(p)) {
                if self.fixture(p) != source.fixture(p) {
                    self.fixtures.retain(|(q, _)| *q != p);
                    if let Some(f) = source.fixture(p) {
                        self.fixtures.push((p, f));
                    }
                }
                if self.switched(p) != source.switched(p) {
                    self.flip(p);
                }
                if source.sealed(p) {
                    self.terrain.sealed.insert(p);
                }
                if source.permanent_pool(p) {
                    self.terrain.pools.insert(p);
                }
                if self.fitted() && p.z > 0 {
                    for q in neighbours_on_level(p) {
                        if source.rail_hp(p, q) < RAIL_HP && source.get(q).is_none() {
                            self.terrain.rails.insert((p, q), source.rail_hp(p, q));
                        }
                    }
                }
                self.cells[i] = source.cells[j].clone();
                self.surfaces[i] = source.surfaces[j];
                self.clouds[i] = source.clouds[j];
            }
        }
    }

    /// Apply damage to the part at `p` and return what happened to that part. Whatever its
    /// release broke in turn (a tank's blast, ADR 0026) happens too, but only `damage_chain`
    /// reports it: use that wherever collateral is counted.
    pub fn damage(&mut self, p: GridPos, amount: u16) -> DamageOutcome {
        self.damage_chain(p, amount)
            .outcomes
            .into_iter()
            .next()
            .map_or(DamageOutcome::NoPart, |(_, outcome)| outcome)
    }

    /// Apply damage to the part at `p`. A destroyed part turns into rubble that stays
    /// on the map, and reports who owned it, its value and any released city system.
    /// A released city system acts on the area around `p` (ADR 0010, ADR 0026): a water
    /// main or tank floods, a power conduit electrifies water, a gas line lights fire, and a
    /// gas tank explodes. Every part damaged on the way is reported, the part at `p` first.
    pub fn damage_chain(&mut self, p: GridPos, amount: u16) -> Damage {
        let mut out = Damage::default();
        self.damage_into(p, amount, false, &mut out);
        self.settle(&mut out);
        out
    }

    /// `fire` is whether fire dealt the damage, which bursts an oil barrel instead of
    /// spilling it.
    fn damage_into(&mut self, p: GridPos, amount: u16, fire: bool, out: &mut Damage) {
        let barrel = self.device(p) == Some(Device::Barrel);
        let broken_floor = self.get(p).is_some_and(|c| c.kind == PartKind::Floor);
        let mut outcome = self.damage_part(p, amount);
        if let DamageOutcome::Destroyed { released, .. } = &mut outcome {
            if self.switched(p)
                && let Some(line) = released.take()
            {
                out.isolated.push(line);
            }
            if released.is_some_and(|e| e.system == EmbeddedSystem::PowerConduit) && self.fitted() {
                self.terrain.tripped.insert(p);
            }
        }
        match outcome {
            DamageOutcome::Damaged { .. } => self.begin_leak(p, out),
            DamageOutcome::Destroyed { .. } => {
                self.terrain.leaks.remove(&p);
            }
            DamageOutcome::NoPart => {}
        }
        let released = match &outcome {
            DamageOutcome::Destroyed {
                released: Some(e), ..
            } => Some(e.system),
            _ => None,
        };
        if self.collapses()
            && p.z > 0
            && broken_floor
            && matches!(outcome, DamageOutcome::Destroyed { .. })
        {
            out.fallen.extend(self.open_hole(p));
        }
        out.outcomes.push((p, outcome));
        if let Some(system) = released {
            if barrel && system == EmbeddedSystem::GasTank {
                self.explode_into(p, GAS_BARREL_BLAST, out);
            } else {
                if fire && system == EmbeddedSystem::OilBarrel {
                    self.explode_into(p, OIL_FIREBALL, out);
                }
                self.release(p, system, out);
            }
        }
    }

    /// Damage one part, turning it to rubble if destroyed. Releases nothing.
    /// Restore old breaches without billing their owner or releasing a utility twice.
    pub(crate) fn old_breach(&mut self, p: GridPos) {
        if self.fixture(p).is_none() && self.get(p).is_some_and(MapPart::blocks) {
            self.damage_part(p, u16::MAX);
        }
    }
    fn damage_part(&mut self, p: GridPos, amount: u16) -> DamageOutcome {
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
}

/// The four cells next to `p` on its level, in a fixed order. Positions off the low
/// edge are left out; positions off the high edge are refused later by `index`.
pub fn neighbours_on_level(p: GridPos) -> impl Iterator<Item = GridPos> {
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
