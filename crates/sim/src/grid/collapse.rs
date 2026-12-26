//! What holds a raised floor up, and what each part can take (ADR 0004, 0055).
//!
//! A raised cell stays up while it joins, through neighbouring cells on its level, onto one
//! with a wall or stairs directly below it. Cells that nothing held up when the map was
//! built hang from the building above, so a map never falls down on its own. The ground
//! never falls. Who and what falls with a floor is the battle's business
//! (`battle/collapse.rs`).
use super::*;
use std::collections::BTreeSet;

/// Hit points of what breaks easily: furniture by material, and a pane of glass.
pub const GLASS_HP: u16 = 4;
pub const WOOD_PROP_HP: u16 = 6;
pub const PROP_HP: u16 = 8;
/// A metal walkway. A gas tank going off on one blows a hole in it.
pub const DECK_HP: u16 = 10;

/// Steps from its pillar that a keystone charge brings the floor down.
pub const KEYSTONE_RADIUS: u16 = 2;

/// Which floor a keystone charge drops: the one that its pillar holds up, or the one that
/// the pillar stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storey {
    Above,
    Below,
}

/// A part that dropped out of the grid, and the control that was on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fallen {
    pub at: GridPos,
    pub part: MapPart,
    pub(crate) device: Option<Device>,
}

/// What a part of a real map can take. Concrete, wooden walls, ordinary floors and stairs
/// keep the numbers they were built with.
fn toughness(part: &MapPart, raised: bool) -> u16 {
    let most = match (part.kind, part.material) {
        (PartKind::Wall | PartKind::Prop, Material::Glass) => GLASS_HP,
        (PartKind::Prop, Material::Wood) => WOOD_PROP_HP,
        (PartKind::Prop, _) => PROP_HP,
        (PartKind::Floor, Material::Metal) if raised => DECK_HP,
        _ => return part.hp,
    };
    part.hp.min(most)
}

impl TileGridBuilder {
    /// Give the furniture, glass and walkways placed so far their hit points, and make
    /// `beds` of wood and cloth. What stood there before is kept for older recordings.
    pub(crate) fn soften(&mut self, beds: impl Fn(GridPos) -> bool) {
        let cells: Vec<GridPos> = self.grid.iter().map(|(p, _)| p).collect();
        for p in cells {
            let fitted = self.grid.fixture(p).is_some();
            let Some(part) = self.grid.index(p).and_then(|i| self.grid.cells[i].as_mut()) else {
                continue;
            };
            if part.embedded.is_some() {
                continue;
            }
            let old = (part.material, part.hp);
            if part.kind == PartKind::Prop && !fitted && beds(p) {
                part.material = Material::Wood;
            }
            part.hp = toughness(part, p.z > 0);
            if old != (part.material, part.hp) {
                self.grid.terrain.before.insert(p, old);
            }
        }
    }
}

impl TileGrid {
    /// Whether raised floors can break and fall. Off for recordings from before the rule.
    pub fn collapses(&self) -> bool {
        self.terrain.collapses
    }

    /// Put back the hit points and solid floors of a map from before this rule.
    pub(crate) fn forget_collapse(&mut self) {
        // Every map from before this rule is older than spills too.
        self.forget_spills();
        self.terrain.collapses = false;
        for (p, (material, hp)) in std::mem::take(&mut self.terrain.before) {
            let device = self.device(p);
            if device == Some(Device::Barrel) {
                continue;
            }
            if let Some(part) = self.index(p).and_then(|i| self.cells[i].as_mut()) {
                part.material = material;
                if !matches!(device, Some(Device::Load(_))) {
                    part.hp = hp;
                }
            }
        }
    }

    /// How many raised cells hang from above for want of a wall or stairs below.
    #[cfg(test)]
    pub(crate) fn hanging(&self) -> usize {
        self.terrain.hung.len()
    }

    /// A floor, or what is left on one, that an explosion can blow through.
    pub fn breaks_through(&self, p: GridPos) -> bool {
        self.collapses()
            && p.z > 0
            && self
                .get(p)
                .is_some_and(|c| matches!(c.kind, PartKind::Floor | PartKind::Rubble))
    }

    /// The cells that a keystone charge on the wall at `pillar` would bring down. Other walls
    /// and stairs stay. Empty if there is no such floor.
    pub fn keystone_drop(&self, pillar: GridPos, storey: Storey) -> Vec<GridPos> {
        let z = match storey {
            Storey::Above => pillar.z.saturating_add(1),
            Storey::Below => pillar.z,
        };
        if !self.collapses() || z == 0 {
            return Vec::new();
        }
        let start = GridPos { z, ..pillar };
        let falls = |p: GridPos| {
            self.get(p).is_some_and(|part| {
                matches!(
                    part.kind,
                    PartKind::Floor | PartKind::Rubble | PartKind::Prop
                )
            })
        };
        let mut seen = BTreeSet::from([start]);
        let mut frontier = vec![start];
        for _ in 0..KEYSTONE_RADIUS {
            let near = frontier.iter().flat_map(|&p| neighbours_on_level(p));
            frontier = near.filter(|&q| falls(q) && seen.insert(q)).collect();
        }
        if seen.len() == 1 && !falls(start) {
            return Vec::new();
        }
        // A wall on the pillar stands or falls by what still joins it. The pillar goes with
        // the floor under it.
        seen.into_iter()
            .filter(|&p| falls(p) || p == pillar)
            .collect()
    }

    /// Set off a keystone charge. The caller brings down what was cut loose.
    pub(crate) fn drop_keystone(
        &mut self,
        pillar: GridPos,
        storey: Storey,
        profile: BlastProfile,
    ) -> Damage {
        let cut = self.keystone_drop(pillar, storey);
        let mut out = match storey {
            Storey::Above => self.breach(pillar, profile),
            Storey::Below => Damage::default(),
        };
        for p in cut {
            out.fallen.extend(self.open_hole(p));
        }
        out
    }

    /// Hang every raised cell that nothing holds up yet. For a finished map, or for what an
    /// observer can see of one: `known` is false for a cell they cannot see, which may be
    /// holding its neighbours.
    pub(super) fn hang(&mut self, known: impl Fn(GridPos) -> bool) {
        if self.levels < 2 {
            return;
        }
        let edge: Vec<GridPos> = self
            .iter()
            .filter(|(p, part)| {
                p.z > 0
                    && part.is_some()
                    && neighbours_on_level(*p).any(|q| self.index(q).is_some() && !known(q))
            })
            .map(|(p, _)| p)
            .collect();
        self.terrain.hung.extend(edge);
        for z in 1..self.levels {
            let loose = self.loose_on(z);
            self.terrain.hung.extend(loose);
        }
    }

    /// The raised cells that nothing holds up, on the lowest level that has any. Whatever
    /// stands on them comes down before the level above is judged.
    pub fn loose(&self) -> Vec<GridPos> {
        if !self.collapses() {
            return Vec::new();
        }
        (1..self.levels)
            .map(|z| self.loose_on(z))
            .find(|cells| !cells.is_empty())
            .unwrap_or_default()
    }

    fn loose_on(&self, z: u8) -> Vec<GridPos> {
        let level = (0..self.depth)
            .flat_map(|y| (0..self.width).map(move |x| GridPos { x, y, z }))
            .filter(|&p| self.get(p).is_some());
        // A folded bridge or hatch still joins its two sides.
        let joins = |p: GridPos| self.get(p).is_some() || self.folded(p);
        let mut held: BTreeSet<GridPos> = level
            .clone()
            .filter(|&p| self.terrain.hung.contains(&p) || self.bears(GridPos { z: z - 1, ..p }))
            .collect();
        let mut frontier: Vec<GridPos> = held.iter().copied().collect();
        while let Some(p) = frontier.pop() {
            for q in neighbours_on_level(p) {
                if joins(q) && held.insert(q) {
                    frontier.push(q);
                }
            }
        }
        level.filter(|p| !held.contains(p)).collect()
    }

    /// The walls, stairs and doorways that hold up a raised floor, and whether that floor
    /// would come down without them.
    pub fn supports(&self) -> Vec<(GridPos, bool)> {
        if !self.collapses() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for z in 1..self.levels {
            let mut seen = BTreeSet::new();
            for p in (0..self.depth).flat_map(|y| (0..self.width).map(move |x| (x, y))) {
                let start = GridPos { x: p.0, y: p.1, z };
                if self.get(start).is_none() || !seen.insert(start) {
                    continue;
                }
                // Everything joined together stands or falls together.
                let (mut slab, mut next) = (vec![start], 0);
                while let Some(&p) = slab.get(next) {
                    next += 1;
                    for q in neighbours_on_level(p) {
                        if (self.get(q).is_some() || self.folded(q)) && seen.insert(q) {
                            slab.push(q);
                        }
                    }
                }
                let hangs = slab.iter().any(|p| self.terrain.hung.contains(p));
                let solid = slab.iter().filter(|p| self.get(**p).is_some());
                let below = solid.map(|&p| GridPos { z: z - 1, ..p });
                let below: Vec<GridPos> = below.filter(|&p| self.bears(p)).collect();
                let alone = !hangs && below.len() == 1;
                found.extend(below.into_iter().map(|p| (p, alone)));
            }
        }
        found
    }

    /// Walls and stairs carry the floor above. A doorway does too, open or shut.
    fn bears(&self, p: GridPos) -> bool {
        let Some(part) = self.get(p) else {
            return false;
        };
        let doorway = || {
            self.fixtures.iter().any(|&(q, f)| {
                q == p
                    && matches!(
                        f,
                        Fixture::Door | Fixture::Device(Device::Door | Device::Locked)
                    )
            })
        };
        match part.kind {
            PartKind::Wall | PartKind::Stairs => true,
            PartKind::Floor => doorway(),
            PartKind::Prop | PartKind::Rubble => false,
        }
    }

    /// Take the part at `p` out of the map, leaving a hole with no rail around it.
    pub(crate) fn open_hole(&mut self, p: GridPos) -> Option<Fallen> {
        let i = self.index(p)?;
        let device = self.device(p);
        let part = self.cells[i].take()?;
        self.surfaces[i] = None;
        self.clouds[i] = None;
        self.terrain.leaks.remove(&p);
        self.terrain.rails.retain(|&(from, _), _| from != p);
        for q in neighbours_on_level(p) {
            if self.get(q).is_some() {
                self.terrain.rails.insert((q, p), 0);
            }
        }
        Some(Fallen {
            at: p,
            part,
            device,
        })
    }

    /// Set a fallen crate, cart or barrel down whole. False if there is no room.
    pub(crate) fn set_down(&mut self, fallen: &Fallen, to: GridPos, hp: u16) -> bool {
        if !self.can_hold_prop(to) {
            return false;
        }
        let Some(i) = self.index(to) else {
            return false;
        };
        self.cells[i] = Some(MapPart {
            hp,
            ..fallen.part.clone()
        });
        if let Some(device @ (Device::Cart | Device::Barrel)) = fallen.device {
            self.fixtures
                .retain(|&(q, f)| !(q == fallen.at && f == Fixture::Device(device)));
            self.fixtures.push((to, Fixture::Device(device)));
        }
        true
    }

    /// What a tank or barrel lets out when it smashes at `to`.
    pub(crate) fn spill(&mut self, fallen: &Fallen, to: GridPos) -> Damage {
        let mut out = Damage::default();
        if let Some(line) = fallen.part.embedded {
            if fallen.device == Some(Device::Barrel) && line.system == EmbeddedSystem::GasTank {
                self.explode_into(to, GAS_BARREL_BLAST, &mut out);
            } else {
                self.release(to, line.system, &mut out);
            }
        }
        self.settle(&mut out);
        out
    }

    /// Debris covers bare ground. Controls, exits, stairs and standing water stay usable.
    pub(crate) fn litter(&mut self, p: GridPos, material: Material) {
        if self.is_exit(p) || self.fixture(p).is_some() || self.surface(p).is_some() {
            return;
        }
        if let Some(part) = self.index(p).and_then(|i| self.cells[i].as_mut())
            && part.kind == PartKind::Floor
            && part.embedded.is_none()
        {
            part.kind = PartKind::Rubble;
            part.material = material;
            part.value = 0;
            part.hp = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::prototype_map::part;

    fn at(x: u16, z: u8) -> GridPos {
        GridPos { x, y: 0, z }
    }
    /// A walkway over open ground with a wall under each end.
    fn bridge() -> TileGridBuilder {
        let mut map = TileGridBuilder::new(7, 1, 3);
        for x in 0..7 {
            let kind = if x == 0 || x == 6 {
                PartKind::Wall
            } else {
                PartKind::Floor
            };
            map.place(at(x, 0), part(kind, Material::Concrete, None, 0));
            map.place(at(x, 1), part(PartKind::Floor, Material::Metal, None, 8));
        }
        map.exit(at(0, 0));
        map
    }

    #[test]
    fn a_walkway_stands_until_both_ways_to_a_wall_are_cut() {
        let mut g = bridge().build();
        assert!(g.loose().is_empty());
        g.open_hole(at(1, 1)).expect("a span");
        assert!(g.loose().is_empty(), "the far wall still holds it");
        g.open_hole(at(5, 1)).expect("a span");
        assert_eq!(g.loose(), [at(2, 1), at(3, 1), at(4, 1)]);
    }

    #[test]
    fn losing_the_last_wall_brings_the_whole_walkway_down() {
        let mut g = bridge().build();
        g.damage(at(0, 0), 20);
        assert!(g.loose().is_empty());
        g.damage(at(6, 0), 20);
        assert_eq!(g.loose().len(), 7);
        g.forget_collapse();
        assert!(g.loose().is_empty());
    }

    #[test]
    fn a_folded_span_and_an_open_doorway_still_carry_the_floor() {
        let mut g = bridge().build();
        g.fixtures.push((at(6, 0), Fixture::Device(Device::Door)));
        g.damage(at(0, 0), 20);
        assert!(g.change_door(at(6, 0)) && g.fold(at(3, 1)));
        assert!(g.loose().is_empty());
    }

    #[test]
    fn floors_that_start_with_nothing_below_hang_from_the_building() {
        let mut map = bridge();
        map.place(at(3, 2), part(PartKind::Floor, Material::Metal, None, 8));
        let g = map.build();
        assert!(g.loose().is_empty());
    }

    #[test]
    fn softening_can_be_undone_exactly() {
        let mut map = bridge();
        map.place(at(2, 1), part(PartKind::Prop, Material::Glass, None, 8));
        map.place(at(3, 0), part(PartKind::Wall, Material::Glass, None, 8));
        let old = map.grid.cells.clone();
        map.soften(|p| p == at(2, 1));
        let mut g = map.build();
        let bed = g.get(at(2, 1)).expect("a bed");
        assert_eq!((bed.material, bed.hp), (Material::Wood, WOOD_PROP_HP));
        assert_eq!(g.get(at(3, 0)).expect("glass").hp, GLASS_HP);
        assert_eq!(g.get(at(0, 0)).expect("concrete").hp, 20);
        assert_eq!(g.get(at(1, 1)).expect("a deck").hp, DECK_HP);
        g.forget_collapse();
        assert_eq!(g.cells, old);
    }
}
