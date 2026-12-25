//! Oil, leaking gas and sprinkler foam (ADR 0010 and 0026, amended 2026-12-25).
//!
//! Oil slows whoever crosses it, and any fire or spark on a slick lights all of it. A gas
//! line or tank that is damaged but whole leaks a cloud that goes off as one blast. Foam puts
//! fire out, smothers oil and covers live water. Older recordings start without any of it.
use super::*;
use crate::prototype_map::{BIOTECH_HOUSE, SYSTEM_HP, WATER_MONOPOLY};
use crate::sites::{Area, CAISSON, Location};
use std::collections::BTreeSet;

pub const OIL_LINE_RADIUS: u16 = 2;
pub const OIL_BARREL_RADIUS: u16 = 1;
/// Rounds a lit slick burns.
pub const OIL_FIRE_ROUNDS: u8 = 5;
/// How many times the usual cost a step onto oil costs.
pub const OIL_FACTOR: u32 = 2;
pub const FOAM_RADIUS: u16 = 2;
pub const FOAM_ROUNDS: u8 = 3;
/// Rounds a damaged gas container leaks before it is empty.
pub const GAS_LEAK_ROUNDS: u8 = 3;
/// How far a leak spreads, one step further each round.
pub const GAS_CLOUD_RADIUS: u16 = 2;
/// Rounds gas hangs after it stops being fed.
pub const GAS_ROUNDS: u8 = 2;

/// Leaking gas going off. The cloud is its area, and it breaks no walls.
pub const GAS_FLASH: BlastProfile = BlastProfile {
    radius: 0,
    source_damage: 0,
    area_damage: 0,
    unit_damage: 3,
    fire: true,
};

/// An oil barrel that fire broke open.
pub const OIL_FIREBALL: BlastProfile = BlastProfile {
    radius: 1,
    source_damage: 0,
    area_damage: 4,
    unit_damage: 3,
    fire: true,
};

impl TileGrid {
    /// Whether oil, leaks and foam are in play. Off for recordings from before the rule.
    pub fn spills(&self) -> bool {
        self.terrain.spills
    }

    /// Put back a map from before this rule. Only for a starting map.
    pub(crate) fn forget_spills(&mut self) {
        self.terrain.spills = false;
        self.terrain.leaks.clear();
        for p in std::mem::take(&mut self.terrain.spill_controls) {
            self.fixtures.retain(|(q, _)| *q != p);
        }
        for (p, part) in std::mem::take(&mut self.terrain.before_spills) {
            if let Some(i) = self.index(p) {
                self.cells[i] = Some(part);
            }
        }
    }

    /// Rounds of gas left in the leaking line or container at `p`.
    pub fn leaking(&self, p: GridPos) -> Option<u8> {
        self.terrain.leaks.get(&p).copied()
    }

    /// Whether the sprinkler at `p` still holds foam.
    pub fn sprinkler_ready(&self, p: GridPos) -> bool {
        self.get(p)
            .and_then(|part| part.embedded)
            .is_some_and(|e| e.system == EmbeddedSystem::Sprinkler)
    }

    pub(super) fn begin_leak(&mut self, p: GridPos, out: &mut Damage) {
        let gas = self
            .get(p)
            .and_then(|part| part.embedded)
            .is_some_and(|e| matches!(e.system, EmbeddedSystem::GasLine | EmbeddedSystem::GasTank));
        if gas && self.spills() && !self.switched(p) && self.leaking(p).is_none() {
            self.terrain.leaks.insert(p, GAS_LEAK_ROUNDS);
            out.leaks.push(p);
        }
    }

    /// Let the gas out of every line and container in `sources`, one step further each round.
    pub(super) fn feed_leaks(&mut self, sources: Vec<GridPos>, out: &mut Damage) {
        for p in sources {
            // Something broke it this round, or its valve is shut.
            let Some(rounds) = self.leaking(p).filter(|_| !self.switched(p)) else {
                continue;
            };
            let step = u16::from(GAS_LEAK_ROUNDS.saturating_sub(rounds)) + 1;
            let (area, _) = self.blast_reach(p, step.min(GAS_CLOUD_RADIUS));
            for q in area {
                self.fill_with_gas(q);
            }
            if rounds > 1 {
                self.terrain.leaks.insert(p, rounds - 1);
                continue;
            }
            self.terrain.leaks.remove(&p);
            if let Some(line) = self
                .index(p)
                .and_then(|i| self.cells[i].as_mut())
                .and_then(|part| part.embedded.take())
            {
                out.isolated.push(line);
            }
        }
    }

    /// Fire, a spark or a blast reached `p`: any gas there goes off when the hit is settled.
    pub(super) fn spark(&mut self, p: GridPos) {
        if matches!(self.cloud(p), Some(Cloud::Gas { .. })) {
            self.terrain.sparks.push(p);
        }
    }

    /// Whether gas has been lit and not gone off yet.
    pub(crate) fn sparked(&self) -> bool {
        !self.terrain.sparks.is_empty()
    }

    /// Set off every cloud of gas that was lit. A flash can light oil that reaches another
    /// cloud, so this goes on until nothing is left to catch.
    pub(crate) fn settle(&mut self, out: &mut Damage) {
        while let Some(source) = self.terrain.sparks.pop() {
            let area = self.connected(source, |g, i| {
                matches!(g.clouds[i], Some(Cloud::Gas { .. }))
            });
            if area.is_empty() {
                continue;
            }
            for &p in &area {
                if let Some(i) = self.index(p) {
                    self.clouds[i] = None;
                }
            }
            for &p in &area {
                self.ignite_gas(p);
            }
            out.blasts.push(Blast {
                source,
                profile: GAS_FLASH,
                area,
            });
        }
    }

    /// The cells joined to `p` on its level that satisfy `member`, sorted.
    fn connected(&self, p: GridPos, member: impl Fn(&Self, usize) -> bool) -> Vec<GridPos> {
        let mut found = BTreeSet::new();
        let mut frontier = vec![p];
        while let Some(q) = frontier.pop() {
            if self.index(q).is_some_and(|i| member(self, i)) && found.insert(q) {
                frontier.extend(neighbours_on_level(q));
            }
        }
        found.into_iter().collect()
    }

    /// Set the whole slick that `p` is part of burning.
    pub(super) fn light_slick(&mut self, p: GridPos) {
        let slick = self.connected(p, |g, i| {
            matches!(
                g.surfaces[i],
                Some(Surface::Oil | Surface::BurningOil { .. })
            )
        });
        for q in slick {
            if let Some(i) = self.index(q) {
                self.surfaces[i] = Some(Surface::BurningOil {
                    rounds: OIL_FIRE_ROUNDS,
                });
            }
            self.spark(q);
        }
    }

    /// Spread oil from `at`. Oil that lands on fire, or joins a burning slick, lights it all.
    pub(super) fn spill_oil(&mut self, at: GridPos, radius: u16) {
        let (area, _) = self.blast_reach(at, radius);
        for &p in &area {
            self.hit(p, Element::Oil);
        }
        let lit = area.into_iter().find(|p| {
            std::iter::once(*p)
                .chain(neighbours_on_level(*p))
                .any(|q| matches!(self.surface(q), Some(Surface::BurningOil { .. })))
        });
        if let Some(p) = lit {
            self.light_slick(p);
        }
    }

    pub(super) fn spray_foam(&mut self, at: GridPos) {
        self.release_foam(at, FOAM_RADIUS);
    }

    /// Cover the cells within `radius` steps of `at` with foam, stopped by walls. Returns them.
    pub(crate) fn release_foam(&mut self, at: GridPos, radius: u16) -> Vec<GridPos> {
        let area = self.foam_reach(at, radius);
        for &p in &area {
            self.hit(p, Element::Foam);
        }
        area
    }

    /// Fill the open cells within `radius` steps of `at` with gas, as a leak does. Gas that
    /// reaches fire or live water goes off when the hit is settled.
    pub(crate) fn release_gas(&mut self, at: GridPos, radius: u16) {
        for p in self.foam_reach(at, radius) {
            self.fill_with_gas(p);
        }
    }

    fn fill_with_gas(&mut self, p: GridPos) {
        let Some(i) = self.index(p) else { return };
        if matches!(self.clouds[i], Some(Cloud::Steam { .. })) {
            return;
        }
        self.clouds[i] = Some(Cloud::Gas { rounds: GAS_ROUNDS });
        if self.surfaces[i].is_some_and(|s| s.burns() || s.live()) {
            self.terrain.sparks.push(p);
        }
    }

    /// The gas that would go off at once if a canister of it broke at `at`. Empty if nothing
    /// there would light it.
    pub fn gas_burst(&self, at: GridPos, radius: u16) -> Vec<GridPos> {
        let mut after = self.clone();
        let mut damage = Damage::default();
        after.release_gas(at, radius);
        after.settle(&mut damage);
        damage.blasts.into_iter().flat_map(|b| b.area).collect()
    }

    /// Where foam or gas released at `at` would go.
    pub fn foam_reach(&self, at: GridPos, radius: u16) -> Vec<GridPos> {
        self.blast_reach(at, radius).0
    }

    /// Empty the sprinkler at `p` over the cells around it. False if it is already spent.
    pub(crate) fn sprinkle(&mut self, p: GridPos) -> bool {
        if !self.sprinkler_ready(p) {
            return false;
        }
        if let Some(part) = self.index(p).and_then(|i| self.cells[i].as_mut()) {
            part.embedded = None;
        }
        self.spray_foam(p);
        true
    }

    /// Fire beside a sprinkler sets it off.
    pub(super) fn trip_sprinklers(&mut self, out: &mut Damage) {
        let hot: Vec<GridPos> = self
            .iter()
            .map(|(p, _)| p)
            .filter(|&p| {
                self.sprinkler_ready(p)
                    && neighbours_on_level(p).any(|q| self.surface(q).is_some_and(Surface::burns))
            })
            .collect();
        for p in hot {
            if self.sprinkle(p) {
                out.sprinklers.push(p);
            }
        }
    }

    /// Fit a generated section with the oil and sprinklers its use calls for. Only existing
    /// walls and furniture change, so every route stays open.
    pub(crate) fn plumb(&mut self, site: Location) {
        use Area::*;
        if !self.spills() {
            return;
        }
        let at = |x, y, z| GridPos { x, y, z };
        let works = matches!(
            site.area(),
            Factory | Tunnels | Excavation | Treatment | Substation
        );
        let kitchen = matches!(site.area(), Market | Shop | Halls);
        let outdoors = matches!(
            site.area(),
            Tunnels | Excavation | Aqueduct | Reservoir | Plaza
        );
        if works {
            self.fit_line(site, at(9, 8, 0), EmbeddedSystem::OilLine, CAISSON, 100);
        }
        if works || kitchen {
            let owner = if works { CAISSON } else { BIOTECH_HOUSE };
            if let Some(p) = self.nearest(site, at(17, 9, 0), PartKind::Prop) {
                self.refit(p, |part| {
                    part.hp = terrain::BARREL_HP;
                    part.material = Material::Metal;
                    part.embedded = Some(Embedded {
                        system: EmbeddedSystem::OilBarrel,
                        owner: Some(owner),
                        value: 60,
                    });
                });
                self.control(p, Device::Barrel);
            }
        }
        if !outdoors {
            for z in 0..self.levels.min(2) {
                self.fit_line(
                    site,
                    at(12, 12, z),
                    EmbeddedSystem::Sprinkler,
                    WATER_MONOPOLY,
                    80,
                );
            }
        }
    }

    /// Run `system` through the ordinary wall nearest `near`, with its control on the floor.
    fn fit_line(
        &mut self,
        site: Location,
        near: GridPos,
        system: EmbeddedSystem,
        owner: FactionId,
        value: u32,
    ) {
        let wall = self
            .iter()
            .filter(|(p, part)| {
                p.z == near.z
                    && part.is_some_and(|c| c.material == Material::Concrete)
                    && self.socket_free(site, *p, PartKind::Wall)
            })
            .map(|(p, _)| p)
            .min_by_key(|p| p.x.abs_diff(near.x) + p.y.abs_diff(near.y));
        let Some(wall) = wall else { return };
        self.refit(wall, |part| {
            part.hp = part.hp.min(SYSTEM_HP);
            part.embedded = Some(Embedded {
                system,
                owner: Some(owner),
                value,
            });
        });
        let goals = terrain::objective_cells(self, site);
        let socket = self
            .iter()
            .map(|(p, _)| p)
            .filter(|&p| {
                p.z == near.z
                    && p.y >= 3
                    && !goals.contains(&p)
                    && self.socket_free(site, p, PartKind::Floor)
            })
            .min_by_key(|p| p.x.abs_diff(wall.x) + p.y.abs_diff(wall.y));
        if let Some(p) = socket {
            self.control(
                p,
                if system == EmbeddedSystem::Sprinkler {
                    Device::Sprinkler(wall)
                } else {
                    Device::Shutoff(wall)
                },
            );
        }
    }

    fn refit(&mut self, p: GridPos, change: impl FnOnce(&mut MapPart)) {
        if let Some(part) = self.index(p).and_then(|i| self.cells[i].as_mut()) {
            self.terrain.before_spills.insert(p, part.clone());
            change(part);
        }
    }

    fn control(&mut self, p: GridPos, device: Device) {
        self.fixtures.push((p, Fixture::Device(device)));
        self.terrain.spill_controls.push(p);
    }
}
