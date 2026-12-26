//! What happens when a raised floor breaks or loses its support (ADR 0055). Debris lands
//! first and hurts whoever is below, then everyone and everything that stood on it follows
//! under the one falling rule in `terrain.rs`.
use super::*;
use crate::grid::Fallen;
use crate::path::is_standable;

impl Battle {
    /// Bring down broken floors, and floors with nothing left to hold them, until the map
    /// stands again.
    pub(super) fn bring_down(&mut self, g: &mut TileGrid, e: &mut ActionEffects) {
        if !g.collapses() || g.dims().2 < 2 {
            return;
        }
        loop {
            if let Some(fallen) = e.fallen.get(e.fallen_resolved).cloned() {
                e.fallen_resolved += 1;
                self.land(g, e, &fallen);
                continue;
            }
            let loose = g.loose();
            if loose.is_empty() {
                break;
            }
            for p in loose {
                e.fallen.extend(g.open_hole(p));
            }
        }
        self.drop_bodies(g, e);
        self.drop_things(g);
    }

    /// One piece hits the first thing below it.
    fn land(&mut self, g: &mut TileGrid, e: &mut ActionEffects, fallen: &Fallen) {
        let Some(to) = below(g, fallen.at) else {
            return;
        };
        let damage = fall_damage(fallen.at.z - to.z, false, false);
        e.events.push(Event::Collapsed {
            at: fallen.at,
            to,
            kind: fallen.part.kind,
        });
        e.acts.push(Act {
            at: to,
            noise: Noise::Crash,
            seen: Vec::new(),
        });
        self.hurt_at(e, to, damage);
        let part = &fallen.part;
        let whole = part.kind == PartKind::Prop
            && part.hp > damage
            && !self.occupied(to)
            && g.set_down(fallen, to, part.hp - damage);
        if whole {
            return;
        }
        // A floor broken by a blow was counted when it broke, and is rubble by now.
        if part.kind != PartKind::Rubble {
            e.part_damage(
                fallen.at,
                None,
                DamageOutcome::Destroyed {
                    owner: part.owner,
                    value: part.value,
                    released: part.embedded,
                },
            );
            e.record(self.round_number, None, g.spill(fallen, to));
        }
        let Some(hit) = g.get(to).map(|c| c.kind) else {
            return;
        };
        match hit {
            PartKind::Wall | PartKind::Prop => {
                e.record(self.round_number, None, g.damage_chain(to, damage));
            }
            PartKind::Floor if to.z > 0 => {
                e.record(self.round_number, None, g.damage_chain(to, damage));
            }
            PartKind::Floor => g.litter(to, part.material),
            PartKind::Rubble | PartKind::Stairs => {}
        }
    }

    fn drop_bodies(&mut self, g: &mut TileGrid, e: &mut ActionEffects) {
        let falling: Vec<UnitId> = self
            .units()
            .filter(|u| u.carrier.is_none() && u.cells().any(|p| g.get(p).is_none()))
            .map(Unit::id)
            .collect();
        for id in falling {
            let Some(unit) = self.unit(id) else { continue };
            // Birds follow the floor down without falling.
            let flies = unit.flies();
            let (from, large, down) = (
                unit.pos,
                unit.footprint == Footprint::Square,
                unit.down.is_some(),
            );
            let Some(hole) = unit.cells().find(|&p| g.get(p).is_none()) else {
                continue;
            };
            let Some(mut land) = self.landing(g, Some(id), hole, false, |q| is_standable(g, q))
            else {
                continue;
            };
            if flies {
                land = Landing {
                    levels: 0,
                    effective_levels: 0,
                    damage: 0,
                    ..land
                };
            }
            if large {
                let fits = |p: GridPos| {
                    Footprint::Square
                        .cells(p)
                        .all(|q| is_standable(g, q) && !self.occupied(q))
                };
                let room = g.iter().map(|(p, _)| p);
                let Some(at) = room
                    .filter(|&p| p.z == land.impact.z && fits(p))
                    .min_by_key(|&p| (manhattan(p, land.impact), p))
                else {
                    continue;
                };
                land.at = at;
            }
            if down {
                e.events.push(Event::Displaced {
                    from,
                    to: land.at,
                    damage: land.damage,
                });
                if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
                    u.pos = land.at;
                }
                self.lethal(id, e);
            } else {
                self.relocate(g, e, from, land);
            }
        }
        let people: Vec<GridPos> = self
            .crowd
            .present()
            .iter()
            .filter(|c| c.carrier().is_none() && g.get(c.pos()).is_none())
            .map(Civilian::pos)
            .collect();
        for from in people {
            if let Some(land) = self.landing(g, None, from, false, |q| is_standable(g, q)) {
                self.relocate(g, e, from, land);
            }
        }
    }

    /// Bodies, dropped gear, evidence and charges come to rest below.
    fn drop_things(&mut self, g: &TileGrid) {
        let rest = |p: &mut GridPos| {
            if g.get(*p).is_some() {
                return;
            }
            let Some(to) = below(g, *p) else { return };
            let floor = g.iter().map(|(q, _)| q);
            *p = floor
                .filter(|&q| q.z == to.z && is_standable(g, q))
                .min_by_key(|&q| (manhattan(q, to), q))
                .unwrap_or(to);
        };
        self.fallen.iter_mut().for_each(|u| rest(&mut u.pos));
        self.charges.iter_mut().for_each(|c| rest(&mut c.at));
        self.objective.points.iter_mut().flatten().for_each(rest);
        self.gear_on_floor().for_each(|d| rest(&mut d.at));
    }
}

/// The first part under a hole.
fn below(g: &TileGrid, hole: GridPos) -> Option<GridPos> {
    (0..hole.z)
        .rev()
        .map(|z| GridPos { z, ..hole })
        .find(|&p| g.get(p).is_some())
}

#[cfg(test)]
#[path = "collapse_tests.rs"]
mod tests;
