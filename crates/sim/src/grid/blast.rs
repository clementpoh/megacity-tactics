//! Explosions (ADR 0026): one blast rule for every source, with a profile of numbers.
//!
//! A blast walks out from its source through open cells on its level, the way a flood does,
//! up to its radius. Walls and props stop it, and every one it reaches takes the area damage,
//! so a wall shields what is behind it and cracks doing so. A profile that lights fire sets
//! fire to the whole area, flammable or not, except that water there turns to steam. Parts
//! the blast destroys release their own systems in a fixed order (nearest first, then the
//! lowest cell), within the same call, so tanks chain. Each part releases once, because a
//! destroyed part is rubble. Units are not the grid's business: the caller reads `Blast::area`.

use std::collections::VecDeque;

use super::{Blast, BlastProfile, Damage, GridPos, PartKind, TileGrid, neighbours_on_level};

impl TileGrid {
    /// Set off an explosion at `source` with `profile`, and report everything it did,
    /// chains included. For a thrown or placed item; a gas tank sets off its own when it
    /// is destroyed.
    pub fn explode(&mut self, source: GridPos, profile: BlastProfile) -> Damage {
        let mut out = Damage::default();
        self.explode_into(source, profile, &mut out);
        self.settle(&mut out);
        out
    }

    /// A shaped charge at `source`: the part it is on takes the damage and nothing around it
    /// does. Whatever that part releases or holds up still follows.
    pub fn breach(&mut self, source: GridPos, profile: BlastProfile) -> Damage {
        let mut out = Damage::default();
        self.strike_source(source, profile, &mut out);
        out
    }

    /// Cut straight through the part at `source`, however strong it is. Whatever it releases or
    /// holds up still follows.
    pub fn cut(&mut self, source: GridPos) -> Damage {
        let through = BlastProfile {
            radius: 0,
            source_damage: u16::MAX,
            area_damage: 0,
            unit_damage: 0,
            fire: false,
        };
        self.breach(source, through)
    }

    /// A charge stuck to a wall, a prop or a raised floor hits it first.
    fn strike_source(&mut self, source: GridPos, profile: BlastProfile, out: &mut Damage) {
        let Some(origin) = self.index(source) else {
            return;
        };
        if profile.source_damage > 0 {
            if self.breaks_through(source) {
                self.blow_through(source, profile.source_damage, out);
            } else if !self.holds_surface(origin) {
                self.damage_into(source, profile.source_damage, profile.fire, out);
            }
        }
    }

    pub(super) fn explode_into(
        &mut self,
        source: GridPos,
        profile: BlastProfile,
        out: &mut Damage,
    ) {
        if self.index(source).is_none() {
            return;
        }
        self.strike_source(source, profile, out);
        let (area, edge) = self.blast_reach(source, profile.radius);
        for &p in &area {
            self.spark(p);
        }
        if profile.fire {
            for &p in &area {
                self.ignite_gas(p);
            }
        }
        out.blasts.push(Blast {
            source,
            profile,
            area: area.clone(),
        });
        if profile.area_damage > 0 {
            for (_, p) in edge {
                self.damage_into(p, profile.area_damage, profile.fire, out);
            }
            for p in area {
                if self.breaks_through(p) {
                    self.blow_through(p, profile.area_damage, out);
                }
            }
        }
    }

    /// Damage a raised floor. One already covered in rubble gives way at once.
    fn blow_through(&mut self, p: GridPos, damage: u16, out: &mut Damage) {
        if self.get(p).is_some_and(|c| c.kind == PartKind::Rubble) {
            out.fallen.extend(self.open_hole(p));
        } else {
            self.damage_into(p, damage, false, out);
        }
    }

    /// The open cells within `radius` steps of `source` on its level, walking through open
    /// cells only, and the walls and props the walk reached, each with its distance, nearest
    /// first and then by cell. A source that is itself a wall or prop starts the walk from
    /// its open neighbours.
    pub(super) fn blast_reach(
        &self,
        source: GridPos,
        radius: u16,
    ) -> (Vec<GridPos>, Vec<(u16, GridPos)>) {
        let mut seen = vec![false; self.cells.len()];
        let mut area = Vec::new();
        let mut edge: Vec<(u16, GridPos)> = Vec::new();
        let mut frontier = VecDeque::new();
        if let Some(i) = self.index(source) {
            seen[i] = true;
            // A wall or prop at the source is not a cell anyone stands in: the walk starts
            // from it but it is not part of the area.
            if self.holds_surface(i) {
                area.push(source);
            }
            frontier.push_back((source, 0u16));
        }
        while let Some((p, distance)) = frontier.pop_front() {
            if distance >= radius {
                continue;
            }
            for next in neighbours_on_level(p) {
                let Some(i) = self.index(next) else { continue };
                if seen[i] {
                    continue;
                }
                seen[i] = true;
                match self.cells[i].as_ref() {
                    Some(part) if part.blocks() => edge.push((distance + 1, next)),
                    Some(_) => {
                        area.push(next);
                        frontier.push_back((next, distance + 1));
                    }
                    None => {}
                }
            }
        }
        edge.sort_by_key(|(d, p)| (*d, p.z, p.y, p.x));
        area.sort_by_key(|p| (p.z, p.y, p.x));
        (area, edge)
    }
}
