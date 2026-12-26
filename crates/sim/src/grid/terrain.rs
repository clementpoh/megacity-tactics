//! Interactive fittings live on existing parts. A folded deck retains the
//! exact slab so closing the hatch cannot heal it or change its ownership.
mod placement;
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub const MOUNT_HP: u16 = 4;
pub const BARREL_HP: u16 = 4;
pub const RAIL_HP: u16 = 4;
pub const HYDRANT_FLOOD_RADIUS: u16 = 1;
pub const DOOR_STEP_UNITS: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Door,
    Locked,
    Keypad(GridPos),
    Shutoff(GridPos),
    Hydrant,
    Hatch(GridPos),
    Bridge(GridPos),
    Load(GridPos),
    Cart,
    Barrel,
    Curtain,
    Shelf(GridPos),
    Drain,
    Address,
    /// Sets off the sprinkler in the linked wall.
    Sprinkler(GridPos),
}
/// What the master seal does to a door (ADR 0057).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Latch {
    Lock,
    Unlock,
}
impl Device {
    pub fn link(self) -> Option<GridPos> {
        use Device::*;
        match self {
            Keypad(p) | Shutoff(p) | Hatch(p) | Bridge(p) | Load(p) | Shelf(p) | Sprinkler(p) => {
                Some(p)
            }
            _ => None,
        }
    }
    pub(crate) fn code(self) -> u64 {
        use Device::*;
        match self {
            Door => 5,
            Locked => 6,
            Keypad(_) => 7,
            Shutoff(_) => 8,
            Hydrant => 9,
            Hatch(_) => 10,
            Bridge(_) => 11,
            Load(_) => 12,
            Cart => 13,
            Curtain => 14,
            Shelf(_) => 15,
            Drain => 16,
            Address => 17,
            Barrel => 18,
            Sprinkler(_) => 19,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Terrain {
    pub enabled: bool,
    pub legacy: bool,
    routed: bool,
    pub pools: BTreeSet<GridPos>,
    pub folded: BTreeMap<GridPos, MapPart>,
    pub switches: BTreeSet<GridPos>,
    pub outages: BTreeSet<GridPos>,
    pub tripped: BTreeSet<GridPos>,
    pub rails: BTreeMap<(GridPos, GridPos), u16>,
    /// Raised floors can break and fall (`collapse`).
    pub collapses: bool,
    /// Raised cells held up from above. Fixed by the starting map, so not part of the hash.
    pub hung: BTreeSet<GridPos>,
    /// Material and hit points from before `soften`, for older recordings.
    pub before: BTreeMap<GridPos, (Material, u16)>,
    /// Oil, gas leaks and foam are in play (`spills`).
    pub spills: bool,
    /// The Conservancy has shut the mains, so a broken one runs dry (ADR 0057).
    pub mains_off: bool,
    /// Ordinary doors that the Senate's master seal has locked (ADR 0057).
    pub sealed: BTreeSet<GridPos>,
    /// Leaking gas lines and containers, with the rounds of gas they have left.
    pub leaks: BTreeMap<GridPos, u8>,
    /// Lit gas that has yet to go off. Always empty between commands.
    pub sparks: Vec<GridPos>,
    /// What stood where `plumb` put its lines, barrels and controls.
    pub before_spills: BTreeMap<GridPos, MapPart>,
    pub spill_controls: Vec<GridPos>,
}
impl TileGridBuilder {
    pub fn device(&mut self, at: GridPos, d: Device) -> &mut Self {
        if self.grid.get(at).is_some()
            && self.grid.fixture(at).is_none()
            && d.link().is_none_or(|p| self.grid.in_bounds(p))
        {
            self.grid.terrain.enabled = true;
            self.install(at, Fixture::Device(d));
        }
        self
    }
    pub fn pool(&mut self, p: GridPos) -> &mut Self {
        self.water(p);
        if self.grid.surface(p) == Some(Surface::Water) {
            self.grid.terrain.pools.insert(p);
        }
        self
    }
    pub fn railings(&mut self) -> &mut Self {
        self.grid.terrain.enabled = true;
        self
    }
}

impl TileGrid {
    pub(crate) fn legacy_terrain(&mut self) {
        self.terrain.legacy = true;
    }
    pub(crate) fn uses_legacy_terrain(&self) -> bool {
        self.terrain.legacy
    }
    pub fn fitted(&self) -> bool {
        self.terrain.enabled
    }
    pub fn permanent_pool(&self, p: GridPos) -> bool {
        self.terrain.pools.contains(&p)
    }
    pub fn device(&self, p: GridPos) -> Option<Device> {
        match self.fixture(p)? {
            Fixture::Device(d) => Some(d),
            _ => None,
        }
    }
    pub fn switched(&self, p: GridPos) -> bool {
        self.terrain.switches.contains(&p)
    }
    pub fn folded(&self, p: GridPos) -> bool {
        self.terrain.folded.contains_key(&p)
    }
    /// Floor controls remain destructible. Ordinary slabs are never targets.
    pub fn targetable(&self, p: GridPos) -> bool {
        self.get(p).is_some_and(|part| part.blocks()) || self.device(p).is_some()
    }
    pub fn walk_door(&self, p: GridPos) -> bool {
        self.get(p).is_some_and(|v| v.kind == PartKind::Wall)
            && self.device(p) == Some(Device::Door)
            && !self.sealed(p)
    }
    /// Whether the master seal has locked the ordinary door at `p`.
    pub fn sealed(&self, p: GridPos) -> bool {
        self.terrain.sealed.contains(&p) && self.get(p).is_some_and(MapPart::blocks)
    }
    pub fn sealed_doors(&self) -> impl Iterator<Item = GridPos> + '_ {
        self.terrain
            .sealed
            .iter()
            .copied()
            .filter(|&p| self.sealed(p))
    }
    /// What the master seal would do to the door or shutter at `p`, or `None` if there is none
    /// or it is sealed already.
    pub fn latch(&self, p: GridPos) -> Option<Latch> {
        let door = self.fixtures.iter().find(|(at, _)| *at == p)?.1;
        let shut = match self.get(p)?.kind {
            PartKind::Wall => true,
            PartKind::Floor => false,
            _ => return None,
        };
        match door {
            Fixture::Device(Device::Door) => (!self.sealed(p)).then_some(Latch::Lock),
            Fixture::Door | Fixture::Device(Device::Locked) if shut => Some(Latch::Unlock),
            Fixture::Door | Fixture::Device(Device::Locked) => Some(Latch::Lock),
            _ => None,
        }
    }
    /// Do what `latch` says.
    pub(crate) fn turn_latch(&mut self, p: GridPos) -> bool {
        let Some(latch) = self.latch(p) else {
            return false;
        };
        let shut = self.get(p).is_some_and(MapPart::blocks);
        if shut != (latch == Latch::Lock) && !self.swing(p) {
            return false;
        }
        if self.device(p) == Some(Device::Door) {
            self.terrain.sealed.insert(p);
        }
        true
    }
    /// Every cell from which somebody on foot can get to an exit.
    pub(crate) fn ways_out(&self) -> BTreeSet<GridPos> {
        let mut seen: BTreeSet<GridPos> = self
            .iter()
            .map(|(p, _)| p)
            .filter(|&p| {
                self.is_exit(p) && (crate::path::is_standable(self, p) || self.walk_door(p))
            })
            .collect();
        let mut open: Vec<GridPos> = seen.iter().copied().collect();
        while let Some(p) = open.pop() {
            for q in crate::path::neighbours(self, p) {
                if !crate::path::corner_blocked(self, p, q) && seen.insert(q) {
                    open.push(q);
                }
            }
        }
        seen
    }
    /// Whether `p` is a way through a wall: a door, open or shut, or an open cell with a wall
    /// on two opposite sides.
    pub fn is_doorway(&self, p: GridPos) -> bool {
        let wall = |x: Option<u16>, y: Option<u16>| {
            let (Some(x), Some(y)) = (x, y) else {
                return false;
            };
            self.get(GridPos { x, y, ..p })
                .is_some_and(|part| part.kind == PartKind::Wall)
        };
        let framed = (wall(p.x.checked_sub(1), Some(p.y)) && wall(p.x.checked_add(1), Some(p.y)))
            || (wall(Some(p.x), p.y.checked_sub(1)) && wall(Some(p.x), p.y.checked_add(1)));
        let door = self.fixture(p) == Some(Fixture::Door)
            || matches!(self.device(p), Some(Device::Door | Device::Locked));
        door || (framed && crate::path::is_standable(self, p))
    }
    pub fn screened(&self, p: GridPos) -> bool {
        self.switched(p) && self.device(p) == Some(Device::Curtain)
    }
    pub(crate) fn change_door(&mut self, p: GridPos) -> bool {
        matches!(self.device(p), Some(Device::Door | Device::Locked))
            && !self.sealed(p)
            && self.swing(p)
    }
    /// Shut an open door, or open a shut one.
    fn swing(&mut self, p: GridPos) -> bool {
        let Some(i) = self.index(p) else { return false };
        let Some(part) = self.cells[i].as_mut() else {
            return false;
        };
        part.kind = match part.kind {
            PartKind::Wall => PartKind::Floor,
            PartKind::Floor => PartKind::Wall,
            _ => return false,
        };
        if part.blocks() {
            self.surfaces[i] = None;
            if matches!(self.clouds[i], Some(Cloud::Gas { .. })) {
                self.clouds[i] = None;
            }
        }
        true
    }
    pub(crate) fn flip(&mut self, p: GridPos) -> bool {
        if self.terrain.switches.remove(&p) {
            false
        } else {
            self.terrain.switches.insert(p);
            true
        }
    }
    pub(crate) fn switch_line(&mut self, line: GridPos) -> bool {
        if !self.flip(line) {
            return false;
        }
        let mut seen = vec![false; self.cells.len()];
        if self.terrain.tripped.remove(&line) {
            for q in std::iter::once(line).chain(neighbours_on_level(line)) {
                for i in self.water_body(q, &mut seen) {
                    self.surfaces[i] = Some(Surface::Water);
                }
            }
        }
        self.terrain.outages.insert(line)
    }
    /// Project water and steam on a disposable, sight-limited grid. A hidden
    /// connection cannot carry water or current into a forecast.
    pub fn affected_surfaces(&self, at: GridPos, visible: &BTreeSet<GridPos>) -> Vec<GridPos> {
        if !visible.contains(&at) {
            return Vec::new();
        }
        let mut view = self.observed_terrain(visible.iter().copied());
        match view.fixture(at) {
            Some(Fixture::Device(Device::Drain)) => view.drain(at),
            Some(Fixture::Device(Device::Hydrant)) if view.mains_off() => return Vec::new(),
            Some(Fixture::Device(Device::Hydrant)) => view.flood(at, HYDRANT_FLOOD_RADIUS),
            Some(Fixture::Device(Device::Sprinkler(q))) => {
                view.sprinkle(q);
            }
            Some(Fixture::Vent) => view.vent(at),
            _ => return Vec::new(),
        }
        visible
            .iter()
            .copied()
            .filter(|&p| self.surface(p) != view.surface(p) || self.cloud(p) != view.cloud(p))
            .collect()
    }
    pub fn outage_recorded(&self, at: GridPos) -> bool {
        self.terrain.outages.contains(&at)
    }
    pub(crate) fn drain(&mut self, at: GridPos) {
        let mut seen = vec![false; self.cells.len()];
        for p in std::iter::once(at).chain(neighbours_on_level(at)) {
            for i in self.water_body(p, &mut seen) {
                if !self.terrain.pools.iter().any(|q| self.index(*q) == Some(i)) {
                    self.surfaces[i] = None;
                }
            }
        }
    }
    pub(crate) fn fold(&mut self, p: GridPos) -> bool {
        let Some(i) = self.index(p) else { return false };
        if let Some(slab) = self.terrain.folded.remove(&p) {
            self.cells[i] = Some(slab);
            return true;
        }
        if self.is_exit(p)
            || self
                .get(p)
                .is_none_or(|part| part.kind != PartKind::Floor || part.embedded.is_some())
            || self.permanent_pool(p)
            || self.fixture(p).is_some()
        {
            return false;
        }
        if let Some(part) = self.cells[i].take() {
            self.terrain.folded.insert(p, part);
        }
        self.surfaces[i] = None;
        self.clouds[i] = None;
        true
    }
    pub fn rail_hp(&self, from: GridPos, to: GridPos) -> u16 {
        if !self.fitted()
            || from.z == 0
            || from.z != to.z
            || self.get(from).is_none()
            || self.get(to).is_some()
            || !self.in_bounds(to)
            || self.folded(to)
            || from.x.abs_diff(to.x).saturating_add(from.y.abs_diff(to.y)) != 1
        {
            return 0;
        }
        self.terrain
            .rails
            .get(&(from, to))
            .copied()
            .unwrap_or(RAIL_HP)
    }
    /// A diagonal may cross either of the two edge segments at the corner.
    pub fn rail_to(&self, from: GridPos, to: GridPos) -> Option<GridPos> {
        [GridPos { x: to.x, ..from }, GridPos { y: to.y, ..from }]
            .into_iter()
            .find(|q| self.rail_hp(from, *q) > 0)
    }
    pub(crate) fn strike_rail(&mut self, from: GridPos, to: GridPos, amount: u16) -> DamageOutcome {
        let hp = self.rail_hp(from, to);
        if hp == 0 {
            return DamageOutcome::NoPart;
        }
        let left = hp.saturating_sub(amount);
        self.terrain.rails.insert((from, to), left);
        if left == 0 {
            DamageOutcome::Destroyed {
                owner: self.get(from).and_then(|p| p.owner),
                value: 5,
                released: None,
            }
        } else {
            DamageOutcome::Damaged { remaining_hp: left }
        }
    }
    pub(crate) fn can_hold_prop(&self, to: GridPos) -> bool {
        self.get(to).is_some_and(|p| {
            matches!(p.kind, PartKind::Floor | PartKind::Rubble) && p.embedded.is_none()
        }) && self.fixture(to).is_none()
            && !self.is_exit(to)
            && self.surface(to).is_none()
            && (to.z == 0 || !crate::path::stairs_link(self, to, GridPos { z: to.z - 1, ..to }))
    }
    pub(crate) fn slide(&mut self, at: GridPos, to: GridPos) -> bool {
        let (Some(a), Some(b)) = (self.index(at), self.index(to)) else {
            return false;
        };
        if !self.can_hold_prop(to) {
            return false;
        }
        if self.get(at).is_none_or(|p| p.kind != PartKind::Prop) {
            return false;
        }
        if self.device(at).is_none() {
            return false;
        }
        self.fixtures.retain(|(q, _)| *q != to);
        self.terrain.switches.remove(&to);
        let Some((p, fixture)) = self.fixtures.iter_mut().find(|(p, _)| *p == at) else {
            return false;
        };
        if matches!(fixture, Fixture::Device(Device::Shelf(_))) {
            *fixture = Fixture::Device(Device::Shelf(at));
        }
        *p = to;
        self.cells.swap(a, b);
        if let Some(rounds) = self.terrain.leaks.remove(&at) {
            self.terrain.leaks.insert(to, rounds);
        }
        true
    }
}

/// Where contracts send the squad, which stay clear of controls.
pub(super) fn objective_cells(g: &TileGrid, site: crate::sites::Location) -> BTreeSet<GridPos> {
    placement::Routes::new(g, site).goals()
}

// Use existing sockets and empty walls so the initial footprints, escape
// routes, room layouts and patrols remain exactly as the planner chose.
impl TileGrid {
    fn socket(&mut self, p: GridPos, d: Device) {
        self.fixtures.push((p, Fixture::Device(d)));
    }
    pub(super) fn socket_free(
        &self,
        site: crate::sites::Location,
        p: GridPos,
        kind: PartKind,
    ) -> bool {
        let Some(part) = self.get(p) else {
            return false;
        };
        p != site.reception()
            && (p.z == 0
                || self
                    .get(GridPos { z: p.z - 1, ..p })
                    .is_none_or(|b| b.kind != PartKind::Stairs))
            && part.kind == kind
            && part.embedded.is_none()
            && self.surface(p).is_none()
            && !self.is_exit(p)
            && self.fixture(p).is_none()
            && neighbours_on_level(p).any(|q| crate::path::is_standable(self, q))
            && self
                .fixtures
                .iter()
                .all(|(_, f)| !matches!(f,Fixture::Device(device) if device.link()==Some(p)))
    }
    pub(super) fn nearest(
        &self,
        site: crate::sites::Location,
        near: GridPos,
        kind: PartKind,
    ) -> Option<GridPos> {
        self.iter()
            .map(|(p, _)| p)
            .filter(|&p| p.z == near.z && self.socket_free(site, p, kind))
            .min_by_key(|p| p.x.abs_diff(near.x) + p.y.abs_diff(near.y))
    }
    /// Generation metadata only. Replay hashes encode the actual fixtures.
    pub fn layout_version(&self) -> u8 {
        if self.terrain.routed {
            3
        } else if self.fitted() {
            2
        } else {
            1
        }
    }
    pub(crate) fn furnish(&mut self, site: crate::sites::Location, routed: bool) {
        use crate::sites::Area::*;
        use Device::*;
        let at = |x, y| GridPos { x, y, z: 0 };
        self.terrain.legacy = false;
        self.terrain.enabled = true;
        self.terrain.pools = self
            .iter()
            .filter_map(|(p, part)| {
                let built = site.area() != Market && site.plan_position(p).is_some()
                    || site.building().district().0 == 1;
                (built && part?.kind == PartKind::Floor && self.surface(p) == Some(Surface::Water))
                    .then_some(p)
            })
            .collect();
        self.terrain.routed = routed;
        let routes = routed.then(|| placement::Routes::new(self, site));
        let choose = |grid: &Self, near: GridPos, d| {
            if let Some(paths) = &routes {
                grid.iter()
                    .map(|(p, _)| p)
                    .filter(|&p| {
                        p.z == near.z && p.y >= 3 && grid.socket_free(site, p, PartKind::Floor)
                    })
                    .max_by_key(|&p| paths.score(grid, p, near, d))
            } else {
                grid.nearest(site, near, PartKind::Floor)
            }
        };
        let mut place = |near, d| {
            if let Some(p) = choose(self, near, d) {
                self.socket(p, d);
            }
        };
        place(at(site.entrance(), 3), Address);
        match site.area() {
            Beds | Hospital | Laboratory | Residence | Studio | Detention | Glasshouse => {
                place(at(11, 9), Curtain)
            }
            Aqueduct | Treatment | Reservoir | Tunnels | Excavation | Factory | Market
            | Substation => {
                place(at(12, 6), Drain);
                place(at(14, 7), Hydrant);
            }
            _ => {}
        }
        let lines: Vec<_> = self
            .iter()
            .filter_map(|(p, c)| c?.embedded.filter(|e| !e.system.is_tank()).map(|_| p))
            .collect();
        for line in lines {
            if let Some(q) = self.nearest(site, line, PartKind::Floor) {
                self.socket(q, Shutoff(line));
            }
        }
        let wall = |g: &Self, x: u16, traffic: Option<&placement::Routes>| {
            g.iter()
                .filter_map(|(p, c)| {
                    (p.z == 0
                        && p.y >= 4
                        && c?.kind == PartKind::Wall
                        && c?.embedded.is_none()
                        && g.fixture(p).is_none()
                        && [(1, 0), (0, 1)].into_iter().any(|(a, b)| {
                            [-1, 1].into_iter().all(|s| {
                                crate::path::is_standable(
                                    g,
                                    GridPos {
                                        x: p.x.wrapping_add_signed(a * s),
                                        y: p.y.wrapping_add_signed(b * s),
                                        ..p
                                    },
                                )
                            })
                        }))
                    .then_some(p)
                })
                .min_by_key(|p| {
                    let gap = i32::from(p.x.abs_diff(x) + p.y.abs_diff(5));
                    gap - traffic.map_or(0, |r| 3 * i32::from(r.wall(*p)))
                })
        };
        // An ordinary door is traversable from the start. Preserve existing
        // shortcuts and rank only the optional locked passage by traffic.
        if let Some(p) = wall(self, 11, None) {
            self.socket(p, Door);
        }
        if matches!(
            site.area(),
            Vault | Detention | Archives | Laboratory | Security | Control | Offices
        ) && let Some(p) = wall(self, 18, routes.as_ref())
            && let Some(q) = choose(self, at(15, 3), Keypad(p))
        {
            self.socket(p, Locked);
            self.socket(q, Keypad(p));
        }
        let pair = |grid: &Self, near, kind| {
            if let Some(paths) = &routes {
                return paths.pair(grid, site, near, kind);
            }
            // Layout 2 chose a control first, then the first free neighbour.
            let p = grid.nearest(site, near, kind)?;
            let q = neighbours_on_level(p).find(|&q| {
                grid.nearest(site, q, PartKind::Floor) == Some(q)
                    && (q.z == 0
                        || grid
                            .get(GridPos { z: q.z - 1, ..q })
                            .is_some_and(|s| s.kind == PartKind::Floor))
            })?;
            Some((p, q))
        };
        if matches!(
            site.area(),
            Archives | Offices | Banking | Shop | Vault | Laboratory
        ) && let Some((p, q)) = pair(self, at(13, 12), PartKind::Prop)
        {
            self.socket(p, Shelf(q));
        }
        if let Some(p) = self.nearest(site, at(9, 14), PartKind::Prop) {
            self.socket(p, Cart);
        }
        if matches!(
            site.area(),
            Factory | Tunnels | Excavation | Treatment | Substation
        ) {
            let near = GridPos {
                x: 14,
                y: 12,
                z: self.levels - 1,
            };
            if let Some(p) = self
                .nearest(site, near, PartKind::Prop)
                .or_else(|| self.nearest(site, at(14, 12), PartKind::Prop))
                && let Some(i) = self.index(p)
                && let Some(part) = &mut self.cells[i]
            {
                part.hp = BARREL_HP;
                part.material = Material::Metal;
                part.embedded = Some(Embedded {
                    system: EmbeddedSystem::GasTank,
                    owner: part.owner,
                    value: 0,
                });
                self.socket(p, Barrel);
            }
        }
        if self.levels > 1 {
            for z in 1..self.levels {
                let bridge = matches!(
                    site.area(),
                    Aqueduct
                        | Factory
                        | Glasshouse
                        | Market
                        | Concourse
                        | Halls
                        | Excavation
                        | Tunnels
                        | Plaza
                );
                let site_at = GridPos {
                    x: 12,
                    y: if bridge { 11 } else { 6 },
                    z,
                };
                if let Some((control, p)) = pair(self, site_at, PartKind::Floor) {
                    self.socket(control, if bridge { Bridge(p) } else { Hatch(p) });
                }
            }
            if let Some(mount) = self.nearest(site, at(16, 12), PartKind::Prop)
                && let Some(q) = neighbours_on_level(mount).find(|&q| {
                    (1..self.levels).all(|z| self.get(GridPos { z, ..q }).is_none())
                        && self.nearest(site, q, PartKind::Floor) == Some(q)
                })
            {
                self.socket(mount, Load(q));
                if let Some(i) = self.index(mount)
                    && let Some(p) = &mut self.cells[i]
                {
                    p.hp = MOUNT_HP;
                }
            }
        }
    }
}
