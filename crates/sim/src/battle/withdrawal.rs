//! Keep mission seats until settlement. A safe unit no longer occupies a cell,
//! observes the field or takes a turn, but still owns its practice and wounds.
use super::*;
use crate::soldiers::{Down, SoldierId};
use std::collections::BTreeMap;

pub const SURVIVOR: UnitId = UnitId(90);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Extracted,
    Recovered,
    Missing,
    Dead,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldReport {
    pub early_ward: Option<super::early_ward::Report>,
    pub shift: Option<super::shift::Report>,
    pub taps: Option<super::taps::Encounter>,
    pub search: Option<crate::orchard::Search>,
    pub primary_complete: bool,
    pub agents: Vec<(UnitId, Fate)>,
    pub survivor: Option<(SoldierId, Fate)>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Withdrawal {
    pub seats: Vec<UnitId>,
    pub safe: BTreeMap<UnitId, Unit>,
    pub survivor: Option<SoldierId>,
    pub closed: bool,
}

impl Unit {
    pub fn carrier(&self) -> Option<UnitId> {
        self.carrier
    }
}

impl Battle {
    pub(crate) fn enable_extraction(&mut self, grid: &TileGrid, survivor: Option<SoldierId>) {
        if self.withdrawal.is_some() {
            return;
        }
        let mut seats: Vec<_> = self
            .units()
            .filter(|u| u.side == Side::Squad && !u.auxiliary())
            .map(Unit::id)
            .collect();
        seats.sort_unstable();
        self.withdrawal = Some(Withdrawal {
            seats,
            ..Default::default()
        });
        self.evacuation_exits = grid.exits().to_vec();
        // A linked colleague becomes hostile on the second search. Their badge remains in withdrawal.
        if let Some(person) = survivor
            && self.unit(SURVIVOR).is_none()
            && let Some(start) = self
                .units
                .iter()
                .find(|(u, _)| u.side == Side::Squad)
                .map(|(u, _)| u.pos)
        {
            let points = self.objective.points;
            let paths = crate::path::reachable(grid, start, 10000, |_| false);
            if let Some(pos) = paths
                .keys()
                .copied()
                .filter(|&p| {
                    self.grid_free(p)
                        && !grid.is_exit(p)
                        && grid.surface(p).is_none()
                        && !points.contains(&Some(p))
                        && grid.fixture(p).is_none()
                        && crate::path::is_standable(grid, p)
                })
                .min_by_key(|p| {
                    let (width, depth, _) = grid.dims();
                    (
                        crate::path::neighbours(grid, *p).len() < 3,
                        p.x.abs_diff(width / 2) + p.y.abs_diff(depth / 2),
                    )
                })
            {
                let mut patient = Unit::new(SURVIVOR, Side::Squad, pos, 0, 0);
                patient.down = Some(Down::Unconscious(1));
                patient.wounded = true;
                if self.charter & charter::LINKED != 0 {
                    patient = Unit::new(SURVIVOR, Side::Enemy, pos, 5, 4);
                }
                self.units.push((patient, Ap::empty()));
                if let Some(w) = &mut self.withdrawal {
                    w.survivor = Some(person);
                }
            }
        }
    }
    pub fn extraction_enabled(&self) -> bool {
        self.withdrawal.is_some()
    }
    pub fn survivor(&self) -> Option<SoldierId> {
        self.withdrawal.as_ref()?.survivor
    }
    pub fn safe_agent(&self, id: UnitId) -> Option<&Unit> {
        self.withdrawal.as_ref()?.safe.get(&id)
    }
    pub fn safe_count(&self) -> usize {
        self.withdrawal.as_ref().map_or(0, |w| w.safe.len())
    }
    pub fn holds_field(&self) -> bool {
        self.living(Side::Enemy) == 0
            && (self.living(Side::Squad) > 0 || self.withdrawal.as_ref().is_some_and(|w| w.closed))
    }
    pub fn primary_complete(&self) -> bool {
        self.trial()
            .map_or_else(|| self.objective.complete(self), |t| t.complete(self))
    }
    pub fn fate(&self, id: UnitId) -> Fate {
        if self.safe_agent(id).is_some() {
            Fate::Extracted
        } else if self.unit(id).is_none() {
            Fate::Dead
        } else if self.holds_field() {
            Fate::Recovered
        } else {
            Fate::Missing
        }
    }
    pub fn field_report(&self) -> Option<FieldReport> {
        let w = self.withdrawal.as_ref()?;
        self.outcome()?;
        Some(FieldReport {
            early_ward: self.ward_report(),
            shift: self.shift_report(),
            taps: self.two_taps(),
            search: self.objective().search(),
            primary_complete: self.primary_complete(),
            agents: w.seats.iter().map(|&id| (id, self.fate(id))).collect(),
            survivor: w.survivor.map(|id| (id, self.fate(SURVIVOR))),
        })
    }
    pub(super) fn withdrawal_result(&self, w: &Withdrawal) -> Option<Outcome> {
        if !w.closed && self.living(Side::Squad) > 0 {
            return None;
        }
        let home = self.holds_field() || w.seats.iter().any(|id| w.safe.contains_key(id));
        Some(if self.primary_complete() && home {
            Outcome::SquadWon
        } else {
            Outcome::EnemyWon
        })
    }
    pub fn agent_passenger(&self, unit: UnitId) -> Option<&Unit> {
        self.units().find(|u| u.carrier == Some(unit))
    }
    /// Whether both hands are full, with a person or a crate.
    pub fn carrying(&self, unit: UnitId) -> bool {
        self.crowd.passenger(unit).is_some()
            || self.agent_passenger(unit).is_some()
            || self.has_goods(unit)
    }
    pub(super) fn follow_passengers(&mut self, unit: UnitId, to: GridPos) {
        self.crowd.follow(unit, to);
        for (u, _) in &mut self.units {
            if u.carrier == Some(unit) {
                u.pos = to;
            }
        }
    }
    pub(super) fn drop_agent(&mut self, id: UnitId) {
        for (u, _) in &mut self.units {
            if u.carrier == Some(id) {
                u.carrier = None;
            }
        }
    }
    pub(super) fn carry_agent(
        &mut self,
        g: &TileGrid,
        unit: UnitId,
        target: UnitId,
    ) -> Result<(), BattleError> {
        self.pick_agent(g, unit, target, rescue::PICK_UP_AP)
    }

    pub(super) fn pick_agent(
        &mut self,
        g: &TileGrid,
        unit: UnitId,
        target: UnitId,
        cost: u16,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(unit, cost * UNITS_PER_AP)?;
        let patient = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if !self.extraction_enabled()
            || patient.side != Side::Squad
            || patient.down.is_none()
            || patient.carrier.is_some()
            || self.carrying(target)
        {
            return Err(BattleError::Unavailable);
        }
        let at = patient.pos;
        if at.z != from.z || !in_melee_reach(g, from, at) || g.rail_to(from, at).is_some() {
            return Err(BattleError::NotAdjacent);
        }
        if Self::surface_status(g, from).is_some() {
            return Err(BattleError::Blocked);
        }
        let (patient, _) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == target)
            .ok_or(BattleError::UnknownUnit)?;
        patient.carrier = Some(unit);
        patient.pos = from;
        self.set_watch(unit, 0);
        self.set_ap(unit, left);
        Ok(())
    }
    pub(super) fn lower_agent(
        &mut self,
        g: &TileGrid,
        unit: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(unit, rescue::SET_DOWN_AP * UNITS_PER_AP)?;
        self.safe_landing(g, from, to)?;
        let (patient, _) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.carrier == Some(unit))
            .ok_or(BattleError::Unavailable)?;
        patient.carrier = None;
        patient.pos = to;
        self.set_ap(unit, left);
        Ok(())
    }
    pub(super) fn depart(&mut self, unit: UnitId, at: GridPos) {
        if self.holds_field()
            && self.living(Side::Squad) == 1
            && let Some(w) = &mut self.withdrawal
        {
            w.closed = true;
        }
        self.deliver_passenger(unit, at);
        self.take_goods_out(unit, goods::Place::Secured);
        let passenger = self.agent_passenger(unit).map(Unit::id);
        if passenger.is_some() {
            self.credit_transport(unit, Knack::FiremansLift);
        }
        for id in [Some(unit), passenger].into_iter().flatten() {
            if self.objective.courier() == Some(id) {
                self.objective.visit(id, at);
            }
            if let Some(i) = self.units.iter().position(|(u, _)| u.id == id) {
                let (mut u, _) = self.units.remove(i);
                u.carrier = None;
                if let Some(w) = &mut self.withdrawal {
                    w.safe.insert(id, u);
                }
                if let Some(t) = &mut self.trial {
                    t.record_exit(id);
                }
                self.round.remove(id);
            }
        }
    }
    pub(super) fn extract(
        &mut self,
        g: &TileGrid,
        e: &mut ActionEffects,
        unit: UnitId,
    ) -> Result<(), BattleError> {
        if self.unit(unit).is_some_and(|u| u.side == Side::Enemy) {
            return if self.held_by(unit).is_some() {
                self.take_away(g, e, unit)
            } else if self.has_goods(unit) {
                self.ship_goods(g, e, unit)
            } else {
                self.walk_out(g, e, unit)
            };
        }
        let (from, _) = self.terrain_actor(unit, 0)?;
        if !self.extraction_enabled() || self.trial.is_some() || !g.is_exit(from) {
            return Err(BattleError::Unavailable);
        }
        self.depart(unit, from);
        Ok(())
    }
    pub(super) fn close_operation(
        &mut self,
        unit: UnitId,
        secure: bool,
    ) -> Result<(), BattleError> {
        self.terrain_actor(unit, 0)?;
        if self.holds_field() != secure {
            return Err(BattleError::Unavailable);
        }
        let w = self.withdrawal.as_mut().ok_or(BattleError::Unavailable)?;
        w.closed = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grid::{Material, TileGridBuilder},
        objectives::Task,
        prototype_map::part,
        replay::{self, SimState, state_hash},
    };
    const A: UnitId = UnitId(1);
    const B: UnitId = UnitId(2);
    const PICK: Command = Command::CarryAgent { unit: A, target: B };
    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }
    fn scene(tram: bool) -> (Battle, TileGrid) {
        let mut builder = TileGridBuilder::new(8, 1, 1);
        for x in 0..8 {
            builder.place(at(x), part(PartKind::Floor, Material::Wood, None, 0));
        }
        builder.exit(at(0));
        let g = builder.build();
        let mut b = Battle::new(vec![
            Unit::new(A, Side::Squad, at(1), 10, 10),
            Unit::new(B, Side::Squad, at(2), 10, 9),
            Unit::new(UnitId(10), Side::Enemy, at(7), 10, 1),
        ]);
        if tram {
            b.set_objective(&g, Task::Evacuation, None);
            b.start_tram();
        }
        b.enable_extraction(&g, None);
        b.lethal(B, &mut ActionEffects::default());
        (b, g)
    }
    #[test]
    fn tram_patient_exits_once_with_carrier_and_replays_without_a_death() {
        let (b, g) = scene(true);
        let start = SimState::mission(g, 42, b, 0);
        let mut s = start.clone();
        let log = [
            PICK,
            Command::Move { unit: A, to: at(0) },
            Command::Trial {
                unit: A,
                order: trial::TrialOrder::Extract,
            },
        ]
        .map(replay::Command::Battle);
        for cmd in &log[..2] {
            replay::apply(&mut s, cmd).unwrap();
        }
        let b = s.battle().unwrap();
        assert_eq!(b.ap(A), 1);
        assert_eq!(b.unit(B).unwrap().pos(), at(0));
        assert_eq!(b.unit(B).unwrap().down(), Some(Down::Bleeding(3)));
        assert_eq!(b.outcome(), None);
        replay::apply(&mut s, &log[2]).unwrap();
        let b = s.battle().unwrap();
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
        assert_eq!(b.trial().unwrap().escaped().len(), 2);
        assert_eq!(b.safe_count(), 2);
        assert!(b.unit(B).is_none() && !b.queue_ids().any(|id| id == B || id == A));
        assert_eq!(b.fate(B), Fate::Extracted);
        assert_eq!(b.round_number(), 1);
        assert_eq!(state_hash(&s), state_hash(&replay::replay(start, &log)));
    }
    #[test]
    fn carrier_interruption_drops_patient_and_a_living_patient_can_be_lifted_again() {
        let (mut b, mut g) = scene(true);
        b.apply(&mut g, PICK).unwrap();
        assert_eq!(
            b.check(&g, Command::Watch { unit: A }),
            Err(BattleError::HandsFull)
        );
        b.record_knockdown(&mut ActionEffects::default(), A)
            .unwrap();
        assert!(b.agent_passenger(A).is_none());
        assert_eq!(b.unit(B).unwrap().pos(), at(1));
        b.tick_knockdown(A);
        b.apply(&mut g, Command::Move { unit: A, to: at(0) })
            .unwrap();
        b.apply(&mut g, PICK).unwrap();
        b.lethal(A, &mut ActionEffects::default());
        assert_eq!(b.unit(B).unwrap().carrier(), None);
        assert_eq!(b.unit(B).unwrap().pos(), at(0));
        assert_eq!(b.fate(B), Fate::Missing);
    }
    #[test]
    fn completed_contract_waits_for_close_and_secure_field_recovers_the_wounded() {
        let (mut b, mut g) = scene(false);
        assert!(b.check(&g, Command::Secure { unit: A }).is_err());
        b.remove(UnitId(10), &mut ActionEffects::default());
        assert!(b.primary_complete());
        assert_eq!(b.outcome(), None);
        assert!(b.check(&g, Command::Abandon { unit: A }).is_err());
        b.apply(&mut g, Command::Secure { unit: A }).unwrap();
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
        assert_eq!(b.fate(B), Fate::Recovered);
        assert_eq!(b.round_number(), 1);
        assert!(b.apply(&mut g, Command::Secure { unit: A }).is_err());
    }

    #[test]
    fn collision_with_a_carrier_drops_the_patient_and_hits_the_standing_agent() {
        let (mut b, mut g) = scene(false);
        b.apply(&mut g, PICK).unwrap();
        // A passenger can come first in the unit list.
        b.units.reverse();
        let enemy = UnitId(10);
        b.units
            .iter_mut()
            .find(|(u, _)| u.id == enemy)
            .unwrap()
            .0
            .pos = at(2);
        b.fling(&mut g, &mut ActionEffects::default(), at(3), enemy, 1);
        assert!(b.has_status(A, Status::Prone));
        assert_eq!(b.unit(A).unwrap().hp(), 10 - terrain::SLAM_DAMAGE);
        assert!(!b.carrying(A));
        assert_eq!(b.unit(B).unwrap().pos(), at(1));
        assert_eq!(b.unit(B).unwrap().down(), Some(Down::Bleeding(3)));
    }

    #[test]
    fn a_shared_cell_takes_one_blast_hit_per_person() {
        let (mut b, mut g) = scene(false);
        b.apply(&mut g, PICK).unwrap();
        let mut effects = ActionEffects::default();
        effects.blasts.push(crate::grid::Blast {
            source: at(1),
            profile: crate::grid::GAS_BARREL_BLAST,
            area: vec![at(1)],
        });
        b.resolve_hazards(&mut g, &mut effects);
        assert_eq!(
            b.unit(A).unwrap().hp(),
            10 - crate::grid::GAS_BARREL_BLAST.unit_damage
        );
        assert_eq!(b.fate(B), Fate::Dead);
        assert!(!b.carrying(A));
    }

    #[test]
    fn carrying_does_not_stop_bleeding_and_only_living_passengers_arrive() {
        let (mut b, mut g) = scene(false);
        b.apply(&mut g, PICK).unwrap();
        for _ in 0..3 {
            b.apply(&mut g, Command::EndTurn).unwrap();
            b.apply(&mut g, Command::EndTurn).unwrap();
        }
        assert!(!b.carrying(A));
        assert_eq!(b.fate(B), Fate::Dead);
        b.apply(&mut g, Command::Move { unit: A, to: at(0) })
            .unwrap();
        b.apply(&mut g, Command::Extract { unit: A }).unwrap();
        assert_eq!(b.safe_count(), 1);
        assert_eq!(
            b.field_report().unwrap().agents,
            [(A, Fate::Extracted), (B, Fate::Dead)]
        );
    }

    #[test]
    fn a_carried_patient_can_be_stabilised_but_wakes_only_after_set_down() {
        let (mut b, mut g) = scene(false);
        b.apply(&mut g, PICK).unwrap();
        b.apply(&mut g, Command::Stabilise { unit: A, target: B })
            .unwrap();
        for _ in 0..3 {
            b.apply(&mut g, Command::EndTurn).unwrap();
            b.apply(&mut g, Command::EndTurn).unwrap();
        }
        assert_eq!(b.unit(B).unwrap().down(), Some(Down::Unconscious(1)));
        b.apply(&mut g, Command::SetDownAgent { unit: A, to: at(2) })
            .unwrap();
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert!(b.unit(B).unwrap().down().is_none());
        assert_eq!(b.unit(B).unwrap().pos(), at(2));
    }

    #[test]
    fn last_exit_recovers_a_held_field_even_when_the_contract_failed() {
        let (mut b, mut g) = scene(false);
        b.objective.task = Task::Investigation;
        b.remove(UnitId(10), &mut ActionEffects::default());
        b.apply(&mut g, Command::Move { unit: A, to: at(0) })
            .unwrap();
        b.apply(&mut g, Command::Extract { unit: A }).unwrap();
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
        assert_eq!(b.fate(B), Fate::Recovered);
    }

    #[test]
    fn a_wrong_exit_redirects_the_remaining_squad_without_ending_their_turns() {
        let (_, mut grid) = scene(false);
        let mut b = Battle::new(vec![
            Unit::new(A, Side::Squad, at(0), 10, 10),
            Unit::new(B, Side::Squad, at(1), 10, 9),
            Unit::new(UnitId(10), Side::Enemy, at(7), 10, 1),
        ]);
        b.objective.task = Task::Infiltration;
        b.objective.courier = Some(A);
        b.enable_extraction(&grid, None);
        assert!(!b.objective().unattainable(&b));
        b.apply(&mut grid, Command::Extract { unit: A }).unwrap();
        assert_eq!(b.active(), Some(B));
        assert_eq!(b.outcome(), None);
        assert!(b.objective().unattainable(&b));
        assert_eq!(b.objective().markers(&b), grid.exits());
        b.apply(&mut grid, Command::Move { unit: B, to: at(0) })
            .unwrap();
        b.apply(&mut grid, Command::Extract { unit: B }).unwrap();
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
        assert_eq!(b.safe_count(), 2);
    }

    #[test]
    fn a_finished_contract_needs_someone_home_and_a_wrong_exit_loses_the_courier_task() {
        let (mut b, mut g) = scene(false);
        b.objective.task = Task::Infiltration;
        b.objective.courier = Some(A);
        b.apply(&mut g, Command::Move { unit: A, to: at(0) })
            .unwrap();
        let mut wrong = b.clone();
        wrong.apply(&mut g, Command::Extract { unit: A }).unwrap();
        assert_eq!(wrong.outcome(), Some(Outcome::EnemyWon));
        assert_eq!(wrong.fate(A), Fate::Extracted);
        b.objective.progress = 1;
        let mut wipe = b.clone();
        wipe.lethal(A, &mut ActionEffects::default());
        assert_eq!(wipe.outcome(), Some(Outcome::EnemyWon));
        b.apply(&mut g, Command::Extract { unit: A }).unwrap();
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
        assert_eq!(b.fate(B), Fate::Missing);
        assert!(!b.objective().unattainable(&b));
    }
}
