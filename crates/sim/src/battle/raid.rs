//! A raid on the office (ADR 0017). The raiders want one thing. One of them has to finish a
//! turn beside it, then carry it out to the street, so there is always a chance to stop them.
use super::*;
use crate::{
    grid::{Material, PartKind},
    replay::Fnv1a,
};

/// Glass walls this close to the shelf are broken by whoever takes the prize off it.
const BREAK_IN_REACH: u16 = 2;

/// What the raiders came for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prize {
    /// Their colleague in Containment.
    Captive,
    /// The papers on a copied design, in the Evidence office.
    Papers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Custody {
    /// Where the Bureau keeps it.
    Kept(GridPos),
    Taken {
        by: UnitId,
        at: GridPos,
    },
    /// Whoever had it went down here.
    Dropped(GridPos),
    /// An agent has it back. The raiders give up and leave.
    Recovered,
    /// It left the building.
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raid {
    prize: Prize,
    custody: Custody,
    way_out: GridPos,
}

impl Raid {
    pub(crate) fn new(prize: Prize, shelf: GridPos, way_out: GridPos) -> Self {
        Self {
            prize,
            custody: Custody::Kept(shelf),
            way_out,
        }
    }
    pub fn prize(self) -> Prize {
        self.prize
    }
    pub fn custody(self) -> Custody {
        self.custody
    }
    /// Clear of the building: on the way out or right beside it, so one raider standing there
    /// does not hold up the rest.
    fn outside(self, p: GridPos) -> bool {
        p.z == self.way_out.z
            && p.x.abs_diff(self.way_out.x) <= 1
            && p.y.abs_diff(self.way_out.y) <= 1
    }
    pub fn way_out(self) -> GridPos {
        self.way_out
    }
    /// Where it is now, or the way out for whoever is carrying it.
    pub(crate) fn markers(self) -> Vec<GridPos> {
        match self.custody {
            Custody::Kept(p) | Custody::Dropped(p) => vec![p],
            Custody::Taken { at, .. } => vec![at, self.way_out],
            Custody::Recovered | Custody::Lost => vec![],
        }
    }
    pub(crate) fn result(self, b: &Battle) -> Option<Outcome> {
        if b.living(Side::Squad) == 0 || self.custody == Custody::Lost {
            Some(Outcome::EnemyWon)
        } else {
            (b.living(Side::Enemy) == 0).then_some(Outcome::SquadWon)
        }
    }
    pub(super) fn encode(self, h: &mut Fnv1a) {
        h.write_u64(0x5241_4944);
        h.write_u64(self.prize as u64);
        let (state, unit, p) = match self.custody {
            Custody::Kept(p) => (0, u64::MAX, p),
            Custody::Taken { by, at } => (1, by.0.into(), at),
            Custody::Dropped(p) => (2, u64::MAX, p),
            Custody::Recovered => (3, u64::MAX, self.way_out),
            Custody::Lost => (4, u64::MAX, self.way_out),
        };
        h.write_u64(state);
        h.write_u64(unit);
        for n in [p.x, p.y, p.z.into()] {
            h.write_u64(n.into());
        }
    }
}

impl Battle {
    pub(crate) fn begin_raid(&mut self, raid: Raid) {
        self.raid = Some(raid);
    }

    pub fn raid(&self) -> Option<Raid> {
        self.raid
    }

    /// Where a raider is trying to get to, and whether it goes even with an agent in sight.
    pub(crate) fn errand(&self, id: UnitId) -> Option<(GridPos, bool)> {
        if let Some(at) = self.robbed_by(id) {
            return Some((at, false));
        }
        let raid = self.raid.filter(|_| {
            self.unit(id)
                .is_some_and(|u| u.side == Side::Enemy && !u.kind.is_horror())
        })?;
        match raid.custody {
            Custody::Kept(p) | Custody::Dropped(p) => Some((p, false)),
            // The others go ahead of whoever has it. Crowding round would block the way.
            Custody::Taken { by, .. } => Some((raid.way_out, by == id)),
            Custody::Recovered => Some((raid.way_out, false)),
            Custody::Lost => None,
        }
    }

    /// Settle who has the prize after a command. `finished` is whose turn a command ended.
    pub(super) fn advance_raid(
        &mut self,
        grid: &mut TileGrid,
        finished: Option<UnitId>,
        effects: &mut ActionEffects,
    ) {
        let Some(mut raid) = self.raid else { return };
        let before = raid.custody;
        if let Custody::Taken { by, at } = raid.custody {
            raid.custody = match self.unit(by).filter(|u| u.down.is_none()) {
                Some(u) => Custody::Taken { by, at: u.pos },
                None => Custody::Dropped(at),
            };
        }
        let beside = |u: &Unit, p| u.pos == p || in_melee_reach(grid, u.pos, p);
        let standing = |side| {
            self.units()
                .filter(move |u| u.side == side && u.down.is_none())
        };
        match raid.custody {
            Custody::Kept(p) | Custody::Dropped(p) => {
                // Loose goods go to the first agent beside them. On the shelf they are safe
                // enough until a raider has had a whole turn there.
                let agent = matches!(raid.custody, Custody::Dropped(_))
                    .then(|| standing(Side::Squad).find(|u| beside(u, p)))
                    .flatten();
                let raider = standing(Side::Enemy)
                    .find(|u| Some(u.id) == finished && !u.kind.is_horror() && beside(u, p));
                if agent.is_some() {
                    raid.custody = Custody::Recovered;
                } else if let Some(u) = raider {
                    raid.custody = Custody::Taken {
                        by: u.id,
                        at: u.pos,
                    };
                }
            }
            Custody::Taken { at, .. } if raid.outside(at) => raid.custody = Custody::Lost,
            _ => {}
        }
        self.raid = Some(raid);
        if let (Custody::Kept(shelf), Custody::Taken { at, .. }) = (before, raid.custody) {
            break_in(grid, shelf, at, self.round_number, effects);
            self.resolve_hazards(grid, effects);
        }
        let changed = std::mem::discriminant(&before) != std::mem::discriminant(&raid.custody);
        if changed {
            effects.events.push(Event::Prize {
                prize: raid.prize,
                custody: raid.custody,
            });
        }
        // With nothing left to steal, raiders who reach the street are gone.
        if raid.custody == Custody::Recovered {
            // One still acting leaves when its turn ends, so the round stays in step.
            let active = self.active();
            let gone: Vec<_> = self
                .units()
                .filter(|u| u.side == Side::Enemy && raid.outside(u.pos) && Some(u.id) != active)
                .map(Unit::id)
                .collect();
            for id in gone {
                self.units.retain(|(u, _)| u.id != id);
                self.round.remove(id);
                effects.events.push(Event::RaiderLeft { unit: id });
            }
        }
    }
}

/// Getting a captive out means breaking the cells, so Containment has to be repaired even if
/// the squad wins them back.
fn break_in(
    grid: &mut TileGrid,
    shelf: GridPos,
    by: GridPos,
    round: u32,
    effects: &mut ActionEffects,
) {
    let cells: Vec<_> = grid
        .iter()
        .filter(|(p, part)| {
            p.z == shelf.z
                && p.x.abs_diff(shelf.x) <= BREAK_IN_REACH
                && p.y.abs_diff(shelf.y) <= BREAK_IN_REACH
                && part.is_some_and(|part| {
                    (part.kind, part.material) == (PartKind::Wall, Material::Glass)
                })
        })
        .map(|(p, _)| p)
        .collect();
    for cell in cells {
        effects.record(round, Some(by), grid.damage_chain(cell, u16::MAX));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy_ai::plan_turn,
        grid::{Material, PartKind, TileGridBuilder},
        prototype_map::part,
    };

    const SHELF: GridPos = cell(8);
    const DOOR: GridPos = cell(0);
    const AGENT: UnitId = UnitId(1);
    const RAIDER: UnitId = UnitId(10);

    const fn cell(x: u16) -> GridPos {
        GridPos { x, y: 1, z: 0 }
    }

    /// An agent behind a wall, and one raider in the corridor.
    fn corridor(agent: GridPos, raiders: &[u16]) -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(12, 3, 1);
        for y in 0..2 {
            for x in 0..12 {
                let kind = if y == 0 && x < 10 {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                let p = GridPos { x, y, z: 0 };
                map.place(p, part(kind, Material::Concrete, None, 0));
            }
        }
        let mut units = vec![Unit::new(AGENT, Side::Squad, agent, 10, 1)];
        units.extend((0..).zip(raiders).map(|(i, &x)| {
            Unit::new(UnitId(RAIDER.0 + i), Side::Enemy, cell(x), 8, 9).facing_west()
        }));
        let mut b = Battle::new(units);
        b.begin_raid(Raid::new(Prize::Papers, SHELF, DOOR));
        (b, map.build())
    }

    impl Unit {
        fn facing_west(mut self) -> Self {
            self.facing = crate::fog::Facing::West;
            self
        }
    }

    fn enemy_turn(b: &mut Battle, g: &mut TileGrid) {
        for order in plan_turn(g, b) {
            b.apply(g, order).unwrap();
        }
    }

    #[test]
    fn a_raider_needs_a_whole_turn_at_the_shelf_and_then_runs() {
        let (mut b, mut g) = corridor(GridPos { x: 11, y: 0, z: 0 }, &[6]);
        let step = Command::Move {
            unit: RAIDER,
            to: cell(7),
        };
        b.apply(&mut g, step).unwrap();
        assert_eq!(b.raid().unwrap().custody(), Custody::Kept(SHELF));
        b.apply(&mut g, Command::EndTurn).unwrap();
        let taken = Custody::Taken {
            by: RAIDER,
            at: cell(7),
        };
        assert_eq!(b.raid().unwrap().custody(), taken);
        assert_eq!(b.objective().markers(&b), vec![cell(7), DOOR]);
        for _ in 0..4 {
            if b.outcome().is_some() {
                break;
            }
            if b.active() == Some(RAIDER) {
                enemy_turn(&mut b, &mut g);
            } else {
                b.apply(&mut g, Command::EndTurn).unwrap();
            }
        }
        assert_eq!(b.raid().unwrap().custody(), Custody::Lost);
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
    }

    #[test]
    fn dropping_the_carrier_lets_an_agent_take_it_back_and_the_rest_leave() {
        let (mut b, mut g) = corridor(cell(9), &[7, 2]);
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert!(matches!(
            b.raid().unwrap().custody(),
            Custody::Taken { by: RAIDER, .. }
        ));
        let mut effects = ActionEffects::default();
        b.remove(RAIDER, &mut effects);
        b.advance_raid(&mut g, None, &mut effects);
        assert_eq!(b.raid().unwrap().custody(), Custody::Dropped(cell(7)));
        while b.active() != Some(AGENT) {
            b.apply(&mut g, Command::EndTurn).unwrap();
        }
        let step = Command::Move {
            unit: AGENT,
            to: cell(8),
        };
        b.apply(&mut g, step).unwrap();
        assert_eq!(b.raid().unwrap().custody(), Custody::Recovered);
        assert_eq!(b.outcome(), None, "one is still inside");
        for _ in 0..6 {
            if b.outcome().is_some() {
                break;
            }
            if b.active() == Some(AGENT) {
                b.apply(&mut g, Command::EndTurn).unwrap();
            } else {
                enemy_turn(&mut b, &mut g);
            }
        }
        assert_eq!(b.living(Side::Enemy), 0);
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    }
}
