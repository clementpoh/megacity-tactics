//! Shared abilities are earned by two particular people. Pending credit belongs to
//! this attempt and is filed only if both agents return (ADR 0037).
use super::*;
use crate::soldiers::FIELD_SIZE;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(super) struct PartnerState {
    deeds: BTreeMap<(UnitId, UnitId), [u8; 5]>,
    assisting: BTreeSet<(UnitId, UnitId)>,
    exchanged: BTreeSet<UnitId>,
    acted: BTreeSet<UnitId>,
    round: u32,
}
impl Battle {
    pub(super) fn encode_pairs(&self, h: &mut crate::replay::Fnv1a) {
        h.write_u64(self.partners.round.into());
        for set in [&self.partners.exchanged, &self.partners.acted] {
            h.write_u64(set.len() as u64);
            for id in set {
                h.write_u64(id.0.into());
            }
        }
        h.write_u64(self.partners.assisting.len() as u64);
        for (a, b) in &self.partners.assisting {
            h.write_u64(a.0.into());
            h.write_u64(b.0.into());
        }
        h.write_u64(self.partners.deeds.len() as u64);
        for ((a, b), row) in &self.partners.deeds {
            h.write_u64(a.0.into());
            h.write_u64(b.0.into());
            for n in row {
                h.write_u64((*n).into());
            }
        }
    }
    pub(crate) fn pair_report(&self, a: UnitId) -> [[u8; 5]; FIELD_SIZE] {
        std::array::from_fn(|i| {
            let b = UnitId(i as u16 + 1);
            let mut row = self
                .partners
                .deeds
                .get(&(a, b))
                .copied()
                .unwrap_or_default();
            row[1] = 1;
            row[4] = u8::from(
                self.objective.task() == crate::objectives::Task::Infiltration
                    && self.outcome() == Some(Outcome::SquadWon),
            );
            row
        })
    }
    pub(super) fn credit_pairs(
        &mut self,
        grid: &TileGrid,
        e: &ActionEffects,
        cmd: Command,
        initial: Option<UnitId>,
    ) {
        if self.partners.round != self.round_number {
            self.partners.round = self.round_number;
            self.partners.acted.clear();
            self.partners.exchanged.clear();
        }
        if let Some(a) = initial.filter(|_| self.active() == initial) {
            self.partners.acted.insert(a);
        }
        for &event in &e.events {
            match event {
                Event::Stabilised { unit, target } if unit != target => {
                    self.partners.deeds.entry((unit, target)).or_default()[2] = 1;
                }
                Event::Restrained { unit, target } => {
                    let Some(pos) = self.unit(target).map(Unit::pos) else {
                        continue;
                    };
                    let helpers: Vec<_> = self
                        .units()
                        .filter(|p| {
                            p.id != unit
                                && p.side == Side::Squad
                                && p.down.is_none()
                                && in_melee_reach(grid, p.pos, pos)
                        })
                        .map(Unit::id)
                        .collect();
                    for b in helpers {
                        self.joint_deed(unit, b, 3);
                    }
                }
                Event::Moved { unit, .. }
                    if matches!(cmd,Command::Move{unit:id,..} if id==unit)
                        && self.unit(unit).is_some_and(|u| u.side == Side::Squad) =>
                {
                    let guards: Vec<_> = self
                        .units()
                        .filter(|p| p.id != unit && p.side == Side::Squad && p.watching())
                        .map(Unit::id)
                        .collect();
                    for b in guards {
                        self.joint_deed(unit, b, 0);
                    }
                }
                _ => {}
            }
        }
    }
    fn joint_deed(&mut self, a: UnitId, b: UnitId, n: usize) {
        let row = self.partners.deeds.entry((a.min(b), a.max(b))).or_default();
        row[n] = row[n].saturating_add(1);
    }
    pub fn paired(&self, a: UnitId, b: UnitId, k: Knack) -> bool {
        self.lineup.is_some_and(|l| l.partners(a, b, k))
    }

    /// A standing order for this deployment. The partner may cancel it on their turn.
    pub fn assisting(&self, helper: UnitId, patient: UnitId) -> bool {
        self.partners.assisting.contains(&(helper, patient))
    }

    pub(super) fn pair_order(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        k: Knack,
        at: GridPos,
        choice: u8,
    ) -> Result<(), BattleError> {
        let partner = UnitId(choice.into());
        if !self.paired(id, partner, k) {
            return Err(BattleError::Untrained);
        }
        let ally = self
            .unit(partner)
            .filter(|p| p.down.is_none() && !self.is_knocked_down(partner))
            .ok_or(BattleError::Unavailable)?;
        let from = self.unit(id).ok_or(BattleError::UnknownUnit)?.pos;
        match k {
            Knack::IOweYou if ally.pos == at => {
                if !self.partners.assisting.remove(&(id, partner)) {
                    self.partners.assisting.insert((id, partner));
                }
                Ok(())
            }
            Knack::OldRoutine
                if ally.pos == at
                    && !self.partners.acted.contains(&id)
                    && !self.partners.exchanged.contains(&id)
                    && !self.partners.exchanged.contains(&partner) =>
            {
                self.round
                    .exchange(id, partner)
                    .map_err(|_| BattleError::CannotDelay)?;
                self.partners.round = self.round_number;
                self.partners.exchanged.extend([id, partner]);
                self.advance_turn(grid, e);
                Ok(())
            }
            Knack::WithoutAWord
                if !self.carrying(partner)
                    && !matches!(grid.fixture(at), Some(crate::grid::Fixture::Lift)) =>
            {
                self.operate_for(grid, e, partner, at)
            }
            Knack::DoubleAct => {
                let target = self.grappling(partner).ok_or(BattleError::Unavailable)?;
                let captive = self.unit(target).ok_or(BattleError::UnknownUnit)?;
                if captive.pos != at
                    || captive.down.is_some()
                    || captive.side != Side::Enemy
                    || !in_melee_reach(grid, ally.pos, at)
                    || self
                        .unit(id)
                        .and_then(|p| p.contact(grid, captive))
                        .is_none()
                {
                    return Err(BattleError::Unavailable);
                }
                self.terrain_actor(id, crate::soldiers::RESTRAIN_AP * UNITS_PER_AP)?;
                self.knock_out(target, e);
                self.restrain(grid, e, id, target)
            }
            Knack::Leapfrog
                if from.z == at.z
                    && ally.pos.z == from.z
                    && in_melee_reach(grid, from, ally.pos)
                    && in_melee_reach(grid, ally.pos, at)
                    && from.x.abs_diff(at.x).max(from.y.abs_diff(at.y)) == 2
                    && crate::path::is_standable(grid, at)
                    && !self.occupied(at) =>
            {
                let cost = self
                    .movement_cost(grid, id, from, ally.pos)
                    .ok_or(BattleError::Blocked)?
                    + self
                        .movement_cost(grid, id, ally.pos, at)
                        .ok_or(BattleError::Blocked)?
                    + self.rise_units(id);
                self.partner_step(grid, e, id, at, cost)
            }
            _ => Err(BattleError::Unavailable),
        }
    }
    fn partner_step(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
        cost: u16,
    ) -> Result<(), BattleError> {
        let left = self.ap_of(id).spend(cost).ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, left);
        let (u, _) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id)
            .ok_or(BattleError::UnknownUnit)?;
        u.clear_kneel();
        u.pos = to;
        self.follow_passengers(id, to);
        e.events.push(Event::Moved { unit: id, to });
        self.step_onto_surface(grid, e, id);
        Ok(())
    }

    // The movement joins the ordinary reaction queue, including when a
    // reaction itself downed the partner. Each bleeding event is handled once.
    pub(super) fn help_fallen_partner(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        b: UnitId,
    ) {
        if self.partners.assisting.is_empty() {
            return;
        }
        let Some(goal) = self.unit(b).map(Unit::pos) else {
            return;
        };
        let helpers: Vec<_> = self
            .units()
            .filter(|p| {
                self.assisting(p.id, b)
                    && p.down.is_none()
                    && !self.carrying(p.id)
                    && !self.grappled(p.id)
                    && !self.is_knocked_down(p.id)
                    && !in_melee_reach(grid, p.pos, goal)
            })
            .map(|p| (p.id, p.pos))
            .collect();
        for (id, from) in helpers {
            let best = step_cells(from)
                .into_iter()
                .filter_map(|to| {
                    if to.z != from.z
                        || !grid.in_bounds(to)
                        || !in_melee_reach(grid, from, to)
                        || !crate::path::is_standable(grid, to)
                        || self.occupied(to)
                        || manhattan(to, goal) >= manhattan(from, goal)
                    {
                        return None;
                    }
                    let mut probe = self.unit(id)?.clone();
                    probe.pos = to;
                    if probe.floor_status(grid).is_some() {
                        return None;
                    }
                    let cost = self.movement_cost(grid, id, from, to)? + self.rise_units(id);
                    self.ap_of(id).spend(cost)?;
                    Some((manhattan(to, goal), cost, to))
                })
                .min_by_key(|&(distance, cost, _)| (distance, cost));
            if let Some((_, cost, to)) = best {
                let _ = self.partner_step(grid, e, id, to, cost);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Fixture, Material, TileGridBuilder};
    use crate::prototype_map::part;
    use crate::soldiers::{Down, Knacks, Lineup, Soldier};

    const A: UnitId = UnitId(1);
    const B: UnitId = UnitId(2);
    const E: UnitId = UnitId(10);
    fn p(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }
    fn pair() -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(6, 5, 1);
        for x in 0..6 {
            for y in 0..5 {
                map.place(p(x, y), part(PartKind::Floor, Material::Concrete, None, 0));
            }
        }
        map.place(p(3, 2), part(PartKind::Prop, Material::Concrete, None, 0));
        map.install(p(3, 2), Fixture::Vent);
        let grid = map.build();
        let mut second = Soldier::green(2);
        second.knacks = Knacks::checked(Knack::ALL.map(|k| {
            if k == Knack::Wrestler {
                k.threshold()
            } else {
                0
            }
        }))
        .unwrap();
        let mut flags = [0; 15];
        flags[0] = 31;
        let lineup = Lineup::checked([Some(Soldier::green(1)), Some(second)])
            .unwrap()
            .with_pairs(flags)
            .unwrap();
        let battle = Battle::new(vec![
            Unit::new(A, Side::Squad, p(1, 1), 10, 10),
            Unit::new(B, Side::Squad, p(2, 1), 10, 9),
            Unit::new(E, Side::Enemy, p(2, 2), 10, 7),
        ])
        .with_lineup(lineup);
        (battle, grid)
    }
    fn order(knack: Knack, at: GridPos) -> Command {
        Command::Talent {
            unit: A,
            knack,
            at,
            choice: 2,
        }
    }
    #[test]
    fn leapfrog_crosses_a_partner_and_only_pays_for_the_two_steps() {
        let (mut b, mut g) = pair();
        let step = order(Knack::Leapfrog, p(3, 1));
        assert!(b.check(&g, order(Knack::Leapfrog, p(4, 1))).is_err());
        b.apply(&mut g, step).unwrap();
        assert_eq!(b.unit(A).unwrap().pos, p(3, 1));
        assert_eq!(b.unit(B).unwrap().pos, p(2, 1));
        assert_eq!(b.ap(A), 2);
        assert!(b.check(&g, order(Knack::OldRoutine, p(2, 1))).is_err());
    }
    #[test]
    fn old_routine_does_not_grant_an_extra_turn_and_a_signal_charges_the_partner() {
        let (mut b, mut g) = pair();
        b.apply(&mut g, order(Knack::OldRoutine, p(2, 1))).unwrap();
        assert_eq!(b.active(), Some(B));
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert_eq!(b.active(), Some(A));
        assert_eq!(b.ap(A), 4);
        b.apply(&mut g, order(Knack::WithoutAWord, p(3, 2)))
            .unwrap();
        assert_eq!((b.ap(A), b.ap(B)), (4, 3));
        assert!(g.cloud(p(3, 1)).is_some());
    }
    #[test]
    fn double_act_needs_the_partner_to_hold_the_target() {
        let (mut b, mut g) = pair();
        let hold = order(Knack::DoubleAct, p(2, 2));
        assert!(b.check(&g, hold).is_err());
        b.apply(&mut g, order(Knack::OldRoutine, p(2, 1))).unwrap();
        b.apply(
            &mut g,
            Command::Talent {
                unit: B,
                knack: Knack::Wrestler,
                at: p(2, 2),
                choice: 0,
            },
        )
        .unwrap();
        b.apply(&mut g, Command::EndTurn).unwrap();
        b.apply(&mut g, hold).unwrap();
        assert_eq!(b.unit(E).unwrap().down, Some(Down::Restrained));
        assert_eq!(b.ap(A), 3);
        assert_eq!(b.pair_report(A)[1][3], 1);
    }
    #[test]
    fn a_fallen_partner_draws_one_step_from_banked_points() {
        let (mut b, mut g) = pair();
        b.apply(
            &mut g,
            Command::Move {
                unit: A,
                to: p(0, 1),
            },
        )
        .unwrap();
        let toggle = order(Knack::IOweYou, p(2, 1));
        assert!(!b.assisting(A, B));
        b.apply(&mut g, toggle).unwrap();
        assert!(b.assisting(A, B));
        b.apply(&mut g, toggle).unwrap();
        assert!(!b.assisting(A, B));
        b.apply(&mut g, toggle).unwrap();
        let mut e = ActionEffects::default();
        b.lethal(B, &mut e);
        b.help_fallen_partner(&mut g, &mut e, B);
        assert_eq!(b.unit(A).unwrap().pos, p(1, 1));
        assert_eq!(b.ap(A), 2);
    }
}
