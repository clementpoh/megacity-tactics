//! Surfaces and clouds: how elements act on the grid (ADR 0010, provisional).
//!
//! Every change goes through `TileGrid::hit`, one fixed table of what an element does
//! to a cell, so a replay always gives the same result. Sources are the embedded city
//! systems (`release`), and the environment phase ticks everything once per round
//! (`tick_surfaces`). Numbers are named constants, to be tuned by playtesting.

use std::collections::VecDeque;

use super::{
    Cloud, DamageOutcome, EmbeddedSystem, GridPos, PartKind, Surface, TileGrid, neighbours_on_level,
};

/// Rounds electrified water stays live before it goes back to water.
pub const ELECTRIFIED_ROUNDS: u8 = 1;
/// Rounds a fire burns.
pub const FIRE_ROUNDS: u8 = 3;
/// Rounds steam hangs before it clears.
pub const STEAM_ROUNDS: u8 = 2;
/// Damage a fire deals each round to flammable parts in its cell and next to it.
pub const FIRE_PART_DAMAGE: u16 = 5;

/// What acts on a cell's surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Water,
    Electricity,
    Fire,
}

impl TileGrid {
    /// Apply `element` to the cell at `p`, following ADR 0010's table:
    ///
    /// | Element     | Water / electrified water          | Fire                  | Nothing                  |
    /// | ----------- | ---------------------------------- | --------------------- | ------------------------ |
    /// | Electricity | the whole connected body electrifies | no change           | fire if flammable (spark) |
    /// | Fire        | water clears, steam rises          | refreshes it          | fire if flammable        |
    /// | Water       | no change                          | fire out, steam rises | water                    |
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
        match (element, self.surfaces[i]) {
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

    /// What a released city system does to the area around `p`.
    pub(crate) fn release(&mut self, p: GridPos, system: EmbeddedSystem) {
        match system {
            EmbeddedSystem::WaterMain => self.flood(p),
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
            }
            // Gas burns whatever it is under: fire on the cell and its neighbours,
            // flammable or not, except where water turns it to steam.
            EmbeddedSystem::GasLine => {
                for q in std::iter::once(p).chain(neighbours_on_level(p)) {
                    self.ignite_gas(q);
                }
            }
        }
    }

    /// The environment phase (ADR 0010): fires damage flammable parts, timed surfaces
    /// and clouds count down, then fires spread one step to flammable neighbours.
    /// Returns every damage dealt, so the caller can tally what was destroyed.
    pub fn tick_surfaces(&mut self) -> Vec<(GridPos, DamageOutcome)> {
        let fires: Vec<GridPos> = self
            .iter()
            .map(|(p, _)| p)
            .filter(|p| matches!(self.surface(*p), Some(Surface::Fire { .. })))
            .collect();
        let mut outcomes = Vec::new();
        for &f in &fires {
            for q in std::iter::once(f).chain(neighbours_on_level(f)) {
                let burns = self
                    .get(q)
                    .is_some_and(|part| part.material.flammable() && part.kind != PartKind::Rubble);
                if burns {
                    outcomes.push((q, self.damage(q, FIRE_PART_DAMAGE)));
                }
            }
        }
        self.count_down();
        for &f in &fires {
            for q in neighbours_on_level(f) {
                if self.surface(q).is_none() {
                    self.hit(q, Element::Fire);
                }
            }
        }
        outcomes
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
                other => other,
            };
        }
        for cloud in &mut self.clouds {
            *cloud = match *cloud {
                Some(Cloud::Steam { rounds }) if rounds > 1 => {
                    Some(Cloud::Steam { rounds: rounds - 1 })
                }
                _ => None,
            };
        }
    }

    fn ignite_gas(&mut self, p: GridPos) {
        let Some(i) = self.index(p) else { return };
        if !self.holds_surface(i) {
            return;
        }
        match self.surfaces[i] {
            Some(Surface::Water | Surface::ElectrifiedWater { .. }) => self.hit(p, Element::Fire),
            _ => {
                self.surfaces[i] = Some(Surface::Fire {
                    rounds: FIRE_ROUNDS,
                });
            }
        }
    }

    /// Electrify every cell of the body of water connected to `origin` on its level.
    fn electrify_body(&mut self, origin: GridPos) {
        let mut seen = vec![false; self.cells.len()];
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
            self.surfaces[i] = Some(Surface::ElectrifiedWater {
                rounds: ELECTRIFIED_ROUNDS,
            });
            frontier.extend(neighbours_on_level(p));
        }
    }

    fn holds_surface(&self, i: usize) -> bool {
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
}
