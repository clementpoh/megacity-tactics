//! The Stoker's heat organ and the standalone field study.
use super::*;
use crate::fog::Facing;
use crate::grid::{MapPart, Material, TileGridBuilder};

pub const STOKER_HP: u16 = 20;
pub const STOKER_REGEN: u16 = 4;
/// Agents who must see the creature at once to expose its heat organ.
pub const ORGAN_OBSERVERS: usize = 2;
/// Rounds from one steam release to the next, starting with the first round.
pub const VENT_INTERVAL: u32 = 2;
pub const STUDY_SEED: u64 = 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatOrgan {
    Unknown,
    Exposed,
    Disabled,
}

impl Unit {
    /// Called by previews and voluntary direct hits. Guard and strays have no mode.
    pub fn targets_heat_organ(&self, victim: &Unit, mode: ShotMode) -> bool {
        victim.kind == UnitKind::Stoker(HeatOrgan::Exposed)
            && (mode == ShotMode::Aimed
                || (mode == ShotMode::Standard && self.has_knack(Knack::Anatomist)))
    }
}

impl Battle {
    /// Keep the section's patrol, initiative and spawn clearance. Install the
    /// creature before witnesses and district conditions are evaluated.
    pub(crate) fn field_stoker(&mut self, intel: crate::city::StokerIntel) {
        if let Some((unit, _)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.side == Side::Enemy && u.kind == UnitKind::Standard)
        {
            unit.kind = UnitKind::Stoker(match intel {
                crate::city::StokerIntel::Unstudied => HeatOrgan::Unknown,
                crate::city::StokerIntel::Catalogued => HeatOrgan::Exposed,
            });
            unit.hp = STOKER_HP;
        }
    }

    /// Two simultaneous, independent observations reveal the organ for
    /// the rest of the encounter, even when the observers move away.
    pub(crate) fn observe_organ(&mut self, grid: &TileGrid) {
        for i in 0..self.units.len() {
            let monster = &self.units[i].0;
            if monster.kind != UnitKind::Stoker(HeatOrgan::Unknown) {
                continue;
            }
            let exposed = self
                .units()
                .filter(|u| u.side == Side::Squad && u.down.is_none() && u.sees_unit(grid, monster))
                .count()
                >= ORGAN_OBSERVERS;
            if exposed {
                self.units[i].0.kind = UnitKind::Stoker(HeatOrgan::Exposed);
            }
        }
    }

    pub(super) fn pulse(&mut self, grid: &mut TileGrid, events: &mut Vec<Event>) {
        self.uncanny.vents.clear();
        let track = self.lineup.is_some_and(|l| l.tracks_talents());
        for (u, _) in &mut self.units {
            // An unconscious creature neither heals nor vents (ADR 0027).
            if u.down.is_some() {
                continue;
            }
            if !matches!(
                u.kind,
                UnitKind::Stoker(HeatOrgan::Unknown | HeatOrgan::Exposed)
            ) || u.cells().any(|p| {
                matches!(
                    grid.surface(p),
                    Some(Surface::Water | Surface::ElectrifiedWater { .. })
                )
            }) {
                continue;
            }
            u.hp = u.hp.saturating_add(STOKER_REGEN).min(STOKER_HP);
            // Alternating vents leave a clear round between releases.
            if self.round_number % VENT_INTERVAL == 1 {
                events.push(Event::Vented { unit: u.id });
                for p in u
                    .cells()
                    .flat_map(crate::grid::neighbours_on_level)
                    .filter(|&p| !u.occupies(p))
                {
                    let clear = grid.cloud(p).is_none();
                    grid.vent_steam(p);
                    if track && clear && grid.cloud(p).is_some() {
                        self.uncanny.vents.push((u.id, p));
                    }
                }
            }
        }
    }
}

/// Standalone deterministic scenario. The two agents never join a campaign.
pub fn stoker_study() -> crate::replay::SimState {
    study(false)
}

pub fn large_stoker_study() -> crate::replay::SimState {
    study(true)
}

fn study(large: bool) -> crate::replay::SimState {
    let at = |x, y| GridPos { x, y, z: 0 };
    let mut floor = TileGridBuilder::new(13, 11, 1);
    for y in 0..11 {
        for x in 0..13 {
            let tank = (x, y) == (9, 3);
            let kind = match (x, y) {
                (8, 1..=4 | 6..=9) if large => PartKind::Wall,
                (0 | 12, _) | (_, 0 | 10) | (5 | 8, 2 | 8) => PartKind::Wall,
                (3 | 9, 3) | (3 | 9, 7) => PartKind::Prop,
                _ => PartKind::Floor,
            };
            floor.place(
                at(x, y),
                MapPart {
                    kind,
                    hp: if tank || (large && (x, y) == (8, 6)) {
                        4
                    } else {
                        12
                    },
                    material: if kind == PartKind::Prop || y == 5 || x == 6 {
                        Material::Metal
                    } else {
                        Material::Concrete
                    },
                    owner: None,
                    value: 0,
                    embedded: tank.then_some(crate::grid::Embedded {
                        system: EmbeddedSystem::WaterTank,
                        owner: None,
                        value: 0,
                    }),
                },
            );
        }
    }
    let mut battle = Battle::new(vec![
        Unit::with_facing(UnitId(1), Side::Squad, at(3, 5), 10, 10, Facing::East)
            .with_weapon(crate::ranged::CARBINE),
        Unit::with_facing(
            UnitId(2),
            Side::Squad,
            at(4, if large { 6 } else { 7 }),
            10,
            9,
            Facing::South,
        )
        .with_weapon(crate::ranged::CARBINE),
        Unit::new(UnitId(10), Side::Enemy, at(9, 5), STOKER_HP, 5)
            .with_kind(UnitKind::Stoker(HeatOrgan::Unknown)),
    ]);
    battle.deploy(crate::soldiers::Lineup::study());
    let grid = floor.build();
    if large {
        battle.expand_stoker(&grid);
    }
    crate::replay::SimState::mission(grid, STUDY_SEED, battle, 0)
}
