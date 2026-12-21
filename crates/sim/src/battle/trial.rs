//! Shared departure, receipt and filing rules for standalone political missions.
use super::ward::{REGISTER_AP, Register, Ward};
use super::*;
use crate::{
    grid::FactionId,
    replay::Fnv1a,
    results::Disclosure,
    sites::{CAISSON, SENATE},
};
pub const FAVOUR: i32 = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialKind {
    EastWard,
    LastTram,
}

#[derive(Clone, Debug)]
pub enum Case {
    EastWard(Ward),
    LastTram(Tram),
}

#[derive(Clone, Debug)]
pub struct Trial {
    case: Case,
    escaped: std::collections::BTreeSet<UnitId>,
    filing: Option<Disclosure>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialOrder {
    Collect,
    Return,
    Transmit,
    Extract,
}

impl TrialOrder {
    pub fn ap_units(self) -> u16 {
        match self {
            Self::Extract => 0,
            Self::Collect | Self::Return | Self::Transmit => REGISTER_AP * UNITS_PER_AP,
        }
    }
}

impl Trial {
    pub(super) fn new(case: Case) -> Self {
        Self {
            case,
            escaped: Default::default(),
            filing: None,
        }
    }
    pub fn case(&self) -> &Case {
        &self.case
    }
    pub fn kind(&self) -> TrialKind {
        match self.case {
            Case::EastWard(_) => TrialKind::EastWard,
            Case::LastTram(_) => TrialKind::LastTram,
        }
    }
    pub(super) fn ward(&self) -> Option<&Ward> {
        match &self.case {
            Case::EastWard(w) => Some(w),
            _ => None,
        }
    }
    pub(super) fn ward_mut(&mut self) -> Option<&mut Ward> {
        match &mut self.case {
            Case::EastWard(w) => Some(w),
            _ => None,
        }
    }
    pub fn complete(&self, b: &Battle) -> bool {
        match self.case {
            Case::EastWard(_) => Ward::nurse_safe(b),
            Case::LastTram(_) => crate::objectives::Objective::evacuated(b) >= TRAM_GOAL,
        }
    }
    pub fn recipients(&self) -> impl Iterator<Item = FactionId> {
        match &self.case {
            Case::EastWard(w) => [w.recipient(), None],
            Case::LastTram(t) => [
                (t.worker == Request::Earned).then_some(CAISSON),
                (t.senate == Request::Earned).then_some(SENATE),
            ],
        }
        .into_iter()
        .flatten()
    }
    pub fn escaped(&self) -> &std::collections::BTreeSet<UnitId> {
        &self.escaped
    }
    pub fn filing(&self) -> Option<Disclosure> {
        self.filing
    }
    pub fn actions(&self, grid: &TileGrid, actor: &Unit) -> impl Iterator<Item = TrialOrder> {
        let leave =
            (actor.side() == Side::Squad && actor.down().is_none() && grid.is_exit(actor.pos()))
                .then_some(TrialOrder::Extract);
        self.ward()
            .and_then(|w| w.register_order(actor))
            .into_iter()
            .chain(leave)
    }

    pub(crate) fn markers(&self, b: &Battle) -> Vec<GridPos> {
        match &self.case {
            Case::EastWard(w) => w.markers(b),
            Case::LastTram(t) => t
                .worker_pos(b)
                .into_iter()
                .chain(crate::prototype_map::EXITS)
                .collect(),
        }
    }
    pub(super) fn encode(&self, h: &mut Fnv1a) {
        match &self.case {
            Case::EastWard(w) => w.encode(h),
            Case::LastTram(t) => {
                h.write_u64(0x5452414d);
                h.write_u64(t.worker as u64);
                h.write_u64(t.senate as u64);
            }
        }
        h.write_u64(self.escaped.len() as u64);
        for id in &self.escaped {
            h.write_u64(id.0.into())
        }
        h.write_u64(self.filing.map_or(0, |d| d as u64 + 1));
    }
}

pub const TRAM_GOAL: usize = 3;
pub const TRAM_HEAT: u32 = 2;
pub const WORKER: CivilianId = CivilianId(20);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Absent,
    Open,
    Earned,
    Missed,
}
#[derive(Clone, Debug)]
pub struct Tram {
    worker: Request,
    senate: Request,
}
impl Tram {
    pub fn worker(&self) -> Request {
        self.worker
    }
    pub fn senate(&self) -> Request {
        self.senate
    }
    pub fn worker_pos(&self, b: &Battle) -> Option<GridPos> {
        b.crowd().get(WORKER).map(Civilian::pos)
    }
}

impl Battle {
    pub fn trial(&self) -> Option<&Trial> {
        self.trial.as_ref()
    }
    pub(crate) fn start_tram(&mut self) {
        self.trial = Some(Trial::new(Case::LastTram(Tram {
            worker: if self.crowd.get(WORKER).is_some() {
                Request::Open
            } else {
                Request::Absent
            },
            senate: if self.crowd.has_press() {
                Request::Absent
            } else {
                Request::Open
            },
        })));
    }
    // Settle at the civilian phase, before a crew due at the new round
    // can enter. An order alone never earns a receipt.
    pub(super) fn tram_departures(&mut self) {
        let Some(Trial {
            case: Case::LastTram(t),
            ..
        }) = &mut self.trial
        else {
            return;
        };
        if t.worker == Request::Open && self.crowd.evacuated().iter().any(|c| c.id() == WORKER) {
            t.worker = Request::Earned;
        }
        if t.senate == Request::Open && self.crowd.bystanders_safe() >= TRAM_GOAL {
            t.senate = Request::Earned;
        }
    }
    // A casualty can also occur between civilian phases.
    pub(super) fn tram_casualties(&mut self) {
        if let Some(Trial {
            case: Case::LastTram(t),
            ..
        }) = &mut self.trial
            && t.worker == Request::Open
            && self.crowd.dead().iter().any(|c| c.id() == WORKER)
        {
            t.worker = Request::Missed;
        }
    }
    pub(super) fn tram_press_arrived(&mut self) {
        if let Some(Trial {
            case: Case::LastTram(t),
            ..
        }) = &mut self.trial
            && t.senate == Request::Open
        {
            t.senate = Request::Missed;
        }
    }
    pub(super) fn trial_order(
        &mut self,
        grid: &TileGrid,
        unit: UnitId,
        order: TrialOrder,
    ) -> Result<(), BattleError> {
        self.require_active(unit)?;
        let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
        if !self
            .trial()
            .is_some_and(|w| w.actions(grid, actor).any(|action| action == order))
        {
            return Err(BattleError::Unavailable);
        }
        let left = self
            .ap_of(unit)
            .spend(order.ap_units())
            .ok_or(BattleError::NotEnoughAp)?;
        if order == TrialOrder::Extract {
            self.deliver_passenger(unit, actor.pos());
        }
        let trial = self.trial.as_mut().ok_or(BattleError::Unavailable)?;
        match order {
            TrialOrder::Extract => {
                if let Some(w) = trial.ward_mut()
                    && w.register == Register::Carried(unit)
                {
                    w.register = Register::Secured;
                }
                trial.escaped.insert(unit);
                self.units.retain(|(u, _)| u.id != unit);
                self.round.remove(unit);
                return Ok(());
            }
            TrialOrder::Collect => {
                trial.ward_mut().ok_or(BattleError::Unavailable)?.register = Register::Carried(unit)
            }
            TrialOrder::Return => {
                trial.ward_mut().ok_or(BattleError::Unavailable)?.register = Register::Returned
            }
            TrialOrder::Transmit => trial.ward_mut().ok_or(BattleError::Unavailable)?.copied = true,
        }
        self.set_ap(unit, left);
        Ok(())
    }
    pub(super) fn file_trial(&mut self, choice: Disclosure) -> Result<(), BattleError> {
        if self.outcome().is_none()
            || (choice != Disclosure::Suppress
                && self.crowd.witnesses().next().is_none()
                && self.crowd.harm_scrutiny() == 0)
        {
            return Err(BattleError::Unavailable);
        }
        let w = self
            .trial
            .as_mut()
            .filter(|w| w.filing.is_none())
            .ok_or(BattleError::Unavailable)?;
        w.filing = Some(choice);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        civilians::Affiliation,
        grid::{Material, PartKind, TileGridBuilder},
        objectives::{Objective, Task},
        prototype_map::part,
        replay::{Command as Input, SimState, apply},
    };

    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }

    fn platform(ids: &[CivilianId]) -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(5, 1, 1);
        for x in 0..5 {
            map.place(at(x), part(PartKind::Floor, Material::Concrete, None, 0));
            if x < 3 || x == 4 {
                map.exit(at(x));
            }
        }
        let grid = map.build();
        let mut b = Battle::with_civilians(
            vec![Unit::new(UnitId(1), Side::Squad, at(4), 5, 9)],
            ids.iter()
                .zip(0..)
                .map(|(&id, x)| Civilian::new(id, at(x), Affiliation::Public))
                .collect(),
        );
        b.set_objective(&grid, Task::Evacuation, None);
        for &id in ids {
            b.crowd.order_evacuation(id).unwrap();
        }
        (b, grid)
    }

    #[test]
    fn third_departure_precedes_press_admission_even_when_travel_is_over() {
        let (mut b, g) = platform(&[CivilianId(1), CivilianId(2), WORKER]);
        b.start_tram();
        // Every entrance is occupied. A due crew actually arrives only
        // after the civilian phase, when all three exits become free.
        let mut state = SimState::mission(g, 17, b, crate::scrutiny::PRESS_ARRIVES);
        assert!(state.press_due().is_some());
        let b = state.battle().unwrap();
        assert!(!b.crowd().has_press());
        assert_eq!(b.trial().unwrap().recipients().count(), 0);
        apply(&mut state, &Input::Battle(Command::EndTurn)).unwrap();
        let b = state.battle().unwrap();
        assert!(b.crowd().has_press());
        assert_eq!(Objective::evacuated(b), TRAM_GOAL);
        assert_eq!(
            b.trial().unwrap().recipients().collect::<Vec<_>>(),
            [CAISSON, SENATE]
        );
        assert_eq!(b.outcome(), None);
    }

    #[test]
    fn missing_worker_and_press_at_deployment_remove_their_requests() {
        let (mut b, g) = platform(&[CivilianId(1)]);
        // Seed the crew before the trial opens. The one-person fixture
        // cannot meet the ordinary evacuation target.
        assert!(b.crowd.admit_press(&g, &[at(4)], None) > 0);
        b.start_tram();
        let Case::LastTram(t) = b.trial().unwrap().case() else {
            unreachable!()
        };
        assert_eq!(t.worker(), Request::Absent);
        assert_eq!(t.senate(), Request::Absent);
        assert_eq!(t.worker_pos(&b), None);
    }

    #[test]
    fn carrying_mira_through_extraction_earns_caisson_once() {
        let (mut b, mut g) = platform(&[CivilianId(1), CivilianId(2), CivilianId(3), WORKER]);
        b.start_tram();
        b.crowd.injure(&[at(3)], at(3), 4);
        let unit = UnitId(1);
        b.apply(
            &mut g,
            Command::CarryCivilian {
                unit,
                civilian: WORKER,
            },
        )
        .unwrap();
        assert_eq!(b.trial().unwrap().recipients().count(), 0);
        b.apply(
            &mut g,
            Command::Trial {
                unit,
                order: TrialOrder::Extract,
            },
        )
        .unwrap();
        assert_eq!(b.crowd.evacuated().len(), 1);
        assert_eq!(
            b.trial().unwrap().recipients().collect::<Vec<_>>(),
            [CAISSON]
        );
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
    }

    #[test]
    fn losing_mira_closes_only_the_caisson_request_and_allows_withdrawal() {
        let (mut b, mut g) = platform(&[WORKER, CivilianId(1), CivilianId(2), CivilianId(3)]);
        b.start_tram();
        for _ in 0..2 {
            b.crowd.injure(&[at(0)], at(0), 4);
        }
        b.apply(&mut g, Command::EndTurn).unwrap();
        let Case::LastTram(t) = b.trial().unwrap().case() else {
            unreachable!()
        };
        assert_eq!(t.worker(), Request::Missed);
        assert_eq!(b.outcome(), None);
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert_eq!(
            b.trial().unwrap().recipients().collect::<Vec<_>>(),
            [SENATE]
        );
        b.apply(
            &mut g,
            Command::Trial {
                unit: UnitId(1),
                order: TrialOrder::Extract,
            },
        )
        .unwrap();
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    }

    #[test]
    fn saving_only_the_worker_pays_caisson_even_after_a_failed_evacuation() {
        let (mut b, g) = platform(&[WORKER]);
        b.start_tram();
        let mut state = SimState::mission(g, 17, b, TRAM_HEAT);
        let unit = UnitId(1);
        let collect = Input::Battle(Command::Trial {
            unit,
            order: TrialOrder::Collect,
        });
        assert!(apply(&mut state, &collect).is_err());
        apply(&mut state, &Input::Battle(Command::EndTurn)).unwrap();
        apply(
            &mut state,
            &Input::Battle(Command::Trial {
                unit,
                order: TrialOrder::Extract,
            }),
        )
        .unwrap();
        assert_eq!(state.battle().unwrap().outcome(), Some(Outcome::EnemyWon));
        let city = crate::city::Campaign::trial_morning(&state, Disclosure::Suppress).unwrap();
        assert_eq!(city.standing(CAISSON), FAVOUR);
        assert_eq!(city.standing(SENATE), 0);
    }
}
