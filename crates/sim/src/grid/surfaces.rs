//! Surfaces and clouds: how elements act on the grid (ADR 0010, provisional).
//!
//! `TileGrid::hit` sets out what an element does to a cell. A flood then shares any
//! remaining charge across the water it connects. Sources are embedded city systems
//! (`release`), and the environment phase ticks everything once per round
//! (`tick_surfaces`).

use std::collections::VecDeque;

use super::{
    Cloud, Damage, EmbeddedSystem, FLOOD_RADIUS, FOAM_ROUNDS, GAS_TANK_BLAST, GridPos,
    OIL_BARREL_RADIUS, OIL_LINE_RADIUS, PartKind, Surface, TANK_FLOOD_RADIUS, TileGrid,
    neighbours_on_level,
};

/// Rounds electrified water stays live before it goes back to water.
pub const ELECTRIFIED_ROUNDS: u8 = 1;
/// Rounds a fire burns.
pub const FIRE_ROUNDS: u8 = 3;
/// Rounds steam hangs before it clears.
pub const STEAM_ROUNDS: u8 = 2;
/// Rounds steam from a Stoker hangs before it clears.
pub const VENT_STEAM_ROUNDS: u8 = 1;
/// Damage a fire deals each round to flammable parts in its cell and next to it.
pub const FIRE_PART_DAMAGE: u16 = 5;

/// How far across a big room a mains key reaches, in steps.
pub const KEY_RADIUS: u16 = 8;

/// Which way a mains key is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Flood,
    Drain,
}

/// What acts on a cell's surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Water,
    Electricity,
    Fire,
    Oil,
    Foam,
}

impl TileGrid {
    /// Fill the open cells within `radius` steps of `at` with steam. Walls and props stop it.
    /// Returns the cells it filled.
    pub fn release_steam(&mut self, at: GridPos, radius: u16) -> Vec<GridPos> {
        let (area, _) = self.blast_reach(at, radius);
        for &p in &area {
            if let Some(i) = self.index(p) {
                self.clouds[i] = Some(Cloud::Steam {
                    rounds: STEAM_ROUNDS,
                });
            }
        }
        area
    }

    pub(crate) fn vent_steam(&mut self, p: GridPos) {
        if let Some(i) = self.index(p)
            && self.holds_surface(i)
            && self.clouds[i].is_none()
        {
            self.clouds[i] = Some(Cloud::Steam {
                rounds: VENT_STEAM_ROUNDS,
            });
        }
    }

    /// Apply `element` to the cell at `p`, following ADR 0010's table:
    ///
    /// | Element     | Water / electrified water          | Fire                  | Nothing                  |
    /// | ----------- | ---------------------------------- | --------------------- | ------------------------ |
    /// | Electricity | the whole connected body electrifies | no change           | fire if flammable (spark) |
    /// | Fire        | water clears, steam rises          | refreshes it          | fire if flammable        |
    /// | Water       | no change                          | fire out, steam rises | water                    |
    ///
    /// Fire or a spark on oil lights the whole slick, and on gas sets off the whole cloud.
    /// Oil floats clear of water, joins a fire and slides off foam. Water leaves oil alone.
    /// Foam replaces whatever is there, and nothing but foam changes foam.
    ///
    /// Only cells that hold a surface (a floor, rubble or stairs, not a wall, prop or
    /// empty cell) take one. Steam can rise from any of them.
    pub(crate) fn hit(&mut self, p: GridPos, element: Element) {
        let Some(i) = self.index(p) else { return };
        if !self.holds_surface(i) {
            return;
        }
        let flammable = self.cells[i]
            .as_ref()
            .is_some_and(|part| part.material.flammable());
        let fire = Some(Surface::Fire {
            rounds: FIRE_ROUNDS,
        });
        if matches!(element, Element::Electricity | Element::Fire) {
            self.spark(p);
        }
        match (element, self.surfaces[i]) {
            (Element::Foam, _) => {
                self.surfaces[i] = Some(Surface::Foam {
                    rounds: FOAM_ROUNDS,
                });
            }
            (
                Element::Electricity | Element::Fire,
                Some(Surface::Oil | Surface::BurningOil { .. }),
            )
            | (Element::Oil, Some(Surface::Fire { .. })) => {
                self.surfaces[i] = Some(Surface::Oil);
                self.light_slick(p);
            }
            (Element::Oil, None) => self.surfaces[i] = Some(Surface::Oil),
            (Element::Electricity, Some(Surface::Water | Surface::ElectrifiedWater { .. })) => {
                self.electrify_body(p);
            }
            (Element::Fire, Some(Surface::Water | Surface::ElectrifiedWater { .. }))
            | (Element::Water, Some(Surface::Fire { .. })) => {
                self.surfaces[i] = None;
                self.clouds[i] = Some(Cloud::Steam {
                    rounds: STEAM_ROUNDS,
                });
            }
            (Element::Fire, Some(Surface::Fire { .. })) => self.surfaces[i] = fire,
            (Element::Electricity | Element::Fire, None) if flammable => {
                self.surfaces[i] = fire;
            }
            (Element::Water, None) => self.surfaces[i] = Some(Surface::Water),
            _ => {}
        }
    }

    /// Current from a cell carbine striking whatever stands at `p`: the water it touches
    /// goes live. For a wall or prop, that is the water beside it. Unlike a cut conduit, it
    /// lights nothing. Returns how many cells are live because of it.
    pub(crate) fn discharge(&mut self, p: GridPos) -> usize {
        let pool = self.pool_at(p);
        for &q in &self.wet_beside(p) {
            self.hit(q, Element::Electricity);
        }
        pool.len()
    }

    /// The connected water that `discharge` would make live.
    pub(crate) fn pool_at(&self, p: GridPos) -> Vec<GridPos> {
        let mut pool = self.wet_beside(p);
        let mut next = 0;
        while let Some(&at) = pool.get(next) {
            next += 1;
            for q in neighbours_on_level(at) {
                if crate::silt::is_water(self, q) && !pool.contains(&q) {
                    pool.push(q);
                }
            }
        }
        pool
    }

    fn wet_beside(&self, p: GridPos) -> Vec<GridPos> {
        let solid = self.get(p).is_some_and(|part| part.blocks());
        std::iter::once(p)
            .chain(neighbours_on_level(p).filter(|_| solid))
            .filter(|&q| crate::silt::is_water(self, q))
            .collect()
    }

    pub(crate) fn shut_mains(&mut self) {
        self.terrain.mains_off = true;
    }

    /// Whether a broken water main runs dry here.
    pub fn mains_off(&self) -> bool {
        self.terrain.mains_off
    }

    /// What a released city system does to the area around `p`. A gas tank's blast is
    /// reported in `out`, with everything it breaks.
    pub(crate) fn release(&mut self, p: GridPos, system: EmbeddedSystem, out: &mut Damage) {
        match system {
            EmbeddedSystem::WaterMain if self.mains_off() => {}
            EmbeddedSystem::WaterMain => self.flood(p, FLOOD_RADIUS),
            EmbeddedSystem::WaterTank => self.flood(p, TANK_FLOOD_RADIUS),
            EmbeddedSystem::GasTank => self.explode_into(p, GAS_TANK_BLAST, out),
            // A cut conduit electrifies any water it touches. With none, it sparks in
            // its own cell, which only catches if that cell is flammable.
            EmbeddedSystem::PowerConduit => {
                let wet: Vec<GridPos> = std::iter::once(p)
                    .chain(neighbours_on_level(p))
                    .filter(|q| {
                        matches!(
                            self.surface(*q),
                            Some(Surface::Water | Surface::ElectrifiedWater { .. })
                        )
                    })
                    .collect();
                if wet.is_empty() {
                    self.hit(p, Element::Electricity);
                }
                for q in wet {
                    self.hit(q, Element::Electricity);
                }
                // The spark reaches gas in the cell and oil or gas beside it.
                self.spark(p);
                for q in neighbours_on_level(p) {
                    self.spark(q);
                    if self.surface(q) == Some(Surface::Oil) {
                        self.light_slick(q);
                    }
                }
            }
            // Gas burns whatever it is under: fire on the cell and its neighbours,
            // flammable or not, except where water turns it to steam.
            EmbeddedSystem::GasLine => {
                for q in std::iter::once(p).chain(neighbours_on_level(p)) {
                    self.ignite_gas(q);
                }
            }
            EmbeddedSystem::OilLine => self.spill_oil(p, OIL_LINE_RADIUS),
            EmbeddedSystem::OilBarrel => self.spill_oil(p, OIL_BARREL_RADIUS),
            EmbeddedSystem::Sprinkler => self.spray_foam(p),
        }
    }

    /// The environment phase (ADR 0010): fires damage flammable parts and cook gas tanks
    /// (ADR 0026), timed surfaces and clouds count down, then fires spread one step to
    /// flammable neighbours. Returns every damage dealt and every explosion, so the caller
    /// can tally what was destroyed and who was caught.
    pub fn tick_surfaces(&mut self) -> Damage {
        let mut out = Damage::default();
        let leaks: Vec<GridPos> = self.terrain.leaks.keys().copied().collect();
        self.trip_sprinklers(&mut out);
        let fires: Vec<GridPos> = self
            .iter()
            .map(|(p, _)| p)
            .filter(|p| self.surface(*p).is_some_and(Surface::burns))
            .collect();
        // A gas tank or oil barrel cooks once a round however many fires touch it, so it always takes
        // two rounds (ADR 0026). Flammable parts burn once per fire beside them, as before.
        let mut cooked: Vec<GridPos> = Vec::new();
        for &f in &fires {
            for q in std::iter::once(f).chain(neighbours_on_level(f)) {
                let Some(part) = self.get(q) else { continue };
                let tank = part.embedded.is_some_and(|e| {
                    matches!(
                        e.system,
                        EmbeddedSystem::GasTank | EmbeddedSystem::OilBarrel
                    )
                });
                let burns = part.material.flammable() && part.kind != PartKind::Rubble;
                if tank && !cooked.contains(&q) {
                    cooked.push(q);
                    self.damage_into(q, FIRE_PART_DAMAGE, true, &mut out);
                } else if burns && !tank {
                    self.damage_into(q, FIRE_PART_DAMAGE, true, &mut out);
                }
            }
        }
        self.count_down();
        for &f in &fires {
            for q in neighbours_on_level(f) {
                if matches!(self.surface(q), None | Some(Surface::Oil)) {
                    self.hit(q, Element::Fire);
                }
            }
        }
        self.feed_leaks(leaks, &mut out);
        self.settle(&mut out);
        out
    }

    fn count_down(&mut self) {
        for surface in &mut self.surfaces {
            *surface = match *surface {
                Some(Surface::ElectrifiedWater { rounds }) if rounds > 1 => {
                    Some(Surface::ElectrifiedWater { rounds: rounds - 1 })
                }
                Some(Surface::ElectrifiedWater { .. }) => Some(Surface::Water),
                Some(Surface::Fire { rounds }) if rounds > 1 => {
                    Some(Surface::Fire { rounds: rounds - 1 })
                }
                Some(Surface::Fire { .. }) => None,
                Some(Surface::BurningOil { rounds }) => {
                    (rounds > 1).then(|| Surface::BurningOil { rounds: rounds - 1 })
                }
                Some(Surface::Foam { rounds }) => {
                    (rounds > 1).then(|| Surface::Foam { rounds: rounds - 1 })
                }
                other => other,
            };
        }
        for cloud in &mut self.clouds {
            *cloud = match *cloud {
                Some(Cloud::Steam { rounds }) if rounds > 1 => {
                    Some(Cloud::Steam { rounds: rounds - 1 })
                }
                Some(Cloud::Gas { rounds }) if rounds > 1 => {
                    Some(Cloud::Gas { rounds: rounds - 1 })
                }
                _ => None,
            };
        }
    }

    pub(super) fn ignite_gas(&mut self, p: GridPos) {
        let Some(i) = self.index(p) else { return };
        if !self.holds_surface(i) {
            return;
        }
        match self.surfaces[i] {
            Some(
                Surface::Water
                | Surface::ElectrifiedWater { .. }
                | Surface::Oil
                | Surface::BurningOil { .. }
                | Surface::Foam { .. },
            ) => self.hit(p, Element::Fire),
            _ => {
                self.surfaces[i] = Some(Surface::Fire {
                    rounds: FIRE_ROUNDS,
                });
                self.spark(p);
            }
        }
    }

    /// Flood through floor, stairs and rubble within `radius` steps on the same level.
    pub(crate) fn flood(&mut self, origin: GridPos, radius: u16) {
        let mut seen = vec![false; self.cells.len()];
        let mut frontier = VecDeque::from([(origin, 0u16)]);
        let mut wet = Vec::new();
        while let Some((p, distance)) = frontier.pop_front() {
            let Some(i) = self.index(p) else { continue };
            if seen[i] || !self.holds_surface(i) {
                continue;
            }
            seen[i] = true;
            wet.push(p);
            if distance < radius {
                frontier.extend(neighbours_on_level(p).map(|next| (next, distance + 1)));
            }
        }

        self.soak(&wet);
    }

    /// Pour water over `cells`.
    fn soak(&mut self, cells: &[GridPos]) {
        let mut added = Vec::new();
        for &p in cells {
            if self.surface(p).is_none() {
                added.push(p);
            }
            self.hit(p, Element::Water);
        }

        // Check the completed flood. A newly wet tile can bridge two pools and carry
        // a remaining charge beyond the flood's radius into pre-existing water.
        let mut seen = vec![false; self.cells.len()];
        for p in added {
            let body = self.water_body(p, &mut seen);
            let rounds = body
                .iter()
                .filter_map(|&i| match self.surfaces[i] {
                    Some(Surface::ElectrifiedWater { rounds }) => Some(rounds),
                    _ => None,
                })
                .max()
                .unwrap_or(0);
            if rounds > 0 {
                self.set_charge(body, rounds);
            }
        }
    }

    /// The open floor of the room around `from`: up to `KEY_RADIUS` steps, stopped by walls,
    /// furniture and doorways.
    pub fn room(&self, from: GridPos) -> Vec<GridPos> {
        let mut found = vec![from];
        let (mut start, mut steps) = (0, 0);
        while start < found.len() && steps < KEY_RADIUS {
            let ring = found.get(start..).unwrap_or_default().to_vec();
            start = found.len();
            steps += 1;
            for q in ring.into_iter().flat_map(neighbours_on_level) {
                let open = self.index(q).is_some_and(|i| self.holds_surface(i));
                if open && !self.is_doorway(q) && !found.contains(&q) {
                    found.push(q);
                }
            }
        }
        found
    }

    /// Whether a water main runs through the part at `p`.
    pub fn has_main(&self, p: GridPos) -> bool {
        self.get(p)
            .and_then(|part| part.embedded)
            .is_some_and(|e| e.system == EmbeddedSystem::WaterMain)
    }

    /// The cells of the room around `from` that a mains key would change.
    pub fn key_reach(&self, from: GridPos, flow: Flow) -> Vec<GridPos> {
        let mut cells = self.room(from);
        cells.retain(|&p| match flow {
            // Water does nothing to foam, oil or a floor that is wet already.
            Flow::Flood => matches!(self.surface(p), None | Some(Surface::Fire { .. })),
            Flow::Drain => crate::silt::is_water(self, p) && !self.permanent_pool(p),
        });
        cells
    }

    /// Turn a mains key. Returns the cells it changed.
    pub(crate) fn turn_key(&mut self, from: GridPos, flow: Flow) -> Vec<GridPos> {
        let cells = self.key_reach(from, flow);
        match flow {
            Flow::Flood => self.soak(&cells),
            Flow::Drain => {
                for i in cells
                    .iter()
                    .filter_map(|&p| self.index(p))
                    .collect::<Vec<_>>()
                {
                    self.surfaces[i] = None;
                }
            }
        }
        cells
    }

    /// A fresh electricity hit gives the whole connected body a full charge.
    fn electrify_body(&mut self, origin: GridPos) {
        let mut seen = vec![false; self.cells.len()];
        let body = self.water_body(origin, &mut seen);
        self.set_charge(body, ELECTRIFIED_ROUNDS);
    }

    fn set_charge(&mut self, body: Vec<usize>, rounds: u8) {
        for i in body {
            self.surfaces[i] = Some(Surface::ElectrifiedWater { rounds });
            self.spark(self.position(i));
        }
    }

    pub(super) fn water_body(&self, origin: GridPos, seen: &mut [bool]) -> Vec<usize> {
        let mut body = Vec::new();
        let mut frontier = VecDeque::from([origin]);
        while let Some(p) = frontier.pop_front() {
            let Some(i) = self.index(p) else { continue };
            if seen[i] {
                continue;
            }
            seen[i] = true;
            if !matches!(
                self.surfaces[i],
                Some(Surface::Water | Surface::ElectrifiedWater { .. })
            ) {
                continue;
            }
            body.push(i);
            frontier.extend(neighbours_on_level(p));
        }
        body
    }

    pub(super) fn holds_surface(&self, i: usize) -> bool {
        self.cells[i].as_ref().is_some_and(|part| !part.blocks())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{MapPart, Material, TileGridBuilder};

    const P: GridPos = GridPos { x: 1, y: 0, z: 0 };

    /// A 3 x 1 strip of floor of `material`, with `start` on the middle cell.
    fn cell(material: Material, start: Option<Surface>) -> TileGrid {
        let mut b = TileGridBuilder::new(3, 1, 1);
        for x in 0..3 {
            b.place(
                GridPos { x, y: 0, z: 0 },
                MapPart {
                    kind: PartKind::Floor,
                    material,
                    owner: None,
                    value: 0,
                    hp: 1,
                    embedded: None,
                },
            );
        }
        let mut g = b.build();
        if let Some(i) = g.index(P) {
            g.surfaces[i] = start;
        }
        g
    }

    /// ADR 0010's table, every row and column, on a flammable and a fireproof floor.
    #[test]
    fn the_interaction_table() {
        let fire = Some(Surface::Fire {
            rounds: FIRE_ROUNDS,
        });
        let live = Some(Surface::ElectrifiedWater {
            rounds: ELECTRIFIED_ROUNDS,
        });
        let steam = Some(Cloud::Steam {
            rounds: STEAM_ROUNDS,
        });
        let stale_fire = Some(Surface::Fire { rounds: 1 });
        let stale_live = Some(Surface::ElectrifiedWater { rounds: 0 });
        let water = Some(Surface::Water);
        use Element::*;
        use Material::{Concrete, Wood};
        // (element, floor, surface before) -> (surface after, cloud after)
        let cases = [
            (Electricity, Wood, water, live, None),
            (Electricity, Wood, stale_live, live, None),
            (Electricity, Wood, stale_fire, stale_fire, None),
            (Electricity, Wood, None, fire, None),
            (Electricity, Concrete, None, None, None),
            (Fire, Concrete, water, None, steam),
            (Fire, Concrete, stale_live, None, steam),
            (Fire, Wood, stale_fire, fire, None),
            (Fire, Wood, None, fire, None),
            (Fire, Concrete, None, None, None),
            (Water, Concrete, water, water, None),
            (Water, Concrete, stale_live, stale_live, None),
            (Water, Wood, stale_fire, None, steam),
            (Water, Concrete, None, water, None),
        ];
        for (element, material, before, after, cloud) in cases {
            let mut g = cell(material, before);
            g.hit(P, element);
            let got = (g.surface(P), g.cloud(P));
            assert_eq!(
                got,
                (after, cloud),
                "{element:?} on {before:?} over {material:?}"
            );
        }
    }

    #[test]
    fn walls_and_empty_cells_take_no_surface() {
        let mut b = TileGridBuilder::new(2, 1, 1);
        b.place(
            GridPos { x: 0, y: 0, z: 0 },
            MapPart {
                kind: PartKind::Wall,
                material: Material::Wood,
                owner: None,
                value: 0,
                hp: 1,
                embedded: None,
            },
        );
        let mut g = b.build();
        for x in 0..2 {
            let p = GridPos { x, y: 0, z: 0 };
            for e in [Element::Water, Element::Electricity, Element::Fire] {
                g.hit(p, e);
            }
            assert_eq!((g.surface(p), g.cloud(p)), (None, None));
        }
    }

    #[test]
    fn a_flood_joining_live_pools_inherits_the_longest_remaining_charge() {
        let mut grid = cell(Material::Concrete, None);
        let left = grid.index(GridPos { x: 0, ..P }).unwrap();
        let right = grid.index(GridPos { x: 2, ..P }).unwrap();
        grid.surfaces[left] = Some(Surface::ElectrifiedWater { rounds: 1 });
        grid.surfaces[right] = Some(Surface::ElectrifiedWater { rounds: 3 });

        grid.flood(P, FLOOD_RADIUS);
        for x in 0..3 {
            assert_eq!(
                grid.surface(GridPos { x, ..P }),
                Some(Surface::ElectrifiedWater { rounds: 3 })
            );
        }
        for _ in 0..3 {
            grid.tick_surfaces();
        }
        for x in 0..3 {
            assert_eq!(grid.surface(GridPos { x, ..P }), Some(Surface::Water));
        }
    }

    #[test]
    fn a_mains_key_spreads_a_charge_and_drains_live_water() {
        let mut g = cell(Material::Concrete, Some(Surface::Water));
        g.hit(P, Element::Electricity);
        let end = GridPos { x: 0, ..P };
        assert_eq!(g.key_reach(end, Flow::Drain), [P]);
        assert_eq!(g.turn_key(end, Flow::Flood).len(), 2);
        let live = |g: &TileGrid| {
            g.iter()
                .filter(|&(p, _)| crate::silt::is_live(g, p))
                .count()
        };
        assert_eq!(live(&g), 3);
        assert_eq!(g.turn_key(end, Flow::Drain).len(), 3);
        assert!(g.key_reach(end, Flow::Drain).is_empty());
    }
}
