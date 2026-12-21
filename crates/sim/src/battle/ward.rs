//! The missing night shift. Only the standalone East Ward dispatch opts in.
use super::*;
use crate::{
    grid::FactionId, objectives::STAFF, prototype_map::BIOTECH_HOUSE, replay::Fnv1a,
    results::Disclosure, sites::PANORAMA,
};

pub const TERMINAL: GridPos = GridPos { x: 12, y: 2, z: 0 };
pub const CHUTE: GridPos = GridPos { x: 11, y: 10, z: 1 };
pub const ARCHIVE: GridPos = GridPos { x: 10, y: 11, z: 2 };
pub const FAVOUR: i32 = 2;
pub const START_HEAT: u32 = 5;
const SPILL: GridPos = GridPos { x: 6, y: 12, z: 0 };
pub const REGISTER_AP: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WardOrder {
    Collect,
    Return,
    Transmit,
    Extract,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register {
    OnFloor(GridPos),
    Carried(UnitId),
    Returned,
    Secured,
}

#[derive(Clone, Debug)]
pub struct Ward {
    register: Register,
    copied: bool,
    signatures: bool,
    escaped: std::collections::BTreeSet<UnitId>,
    filing: Option<Disclosure>,
}
impl Ward {
    pub fn register(&self) -> Register {
        self.register
    }
    pub fn copied(&self) -> bool {
        self.copied
    }
    pub fn signatures(&self) -> bool {
        self.signatures
    }
    pub fn escaped(&self) -> &std::collections::BTreeSet<UnitId> {
        &self.escaped
    }
    pub fn filing(&self) -> Option<Disclosure> {
        self.filing
    }
    pub fn recipient(&self) -> Option<FactionId> {
        if self.copied {
            Some(PANORAMA)
        } else if self.register == Register::Returned {
            Some(BIOTECH_HOUSE)
        } else {
            None
        }
    }
    pub fn actions(&self, grid: &TileGrid, actor: &Unit) -> impl Iterator<Item = WardOrder> {
        let leave =
            (actor.side() == Side::Squad && actor.down().is_none() && grid.is_exit(actor.pos()))
                .then_some(WardOrder::Extract);
        self.register_order(actor).into_iter().chain(leave)
    }
    fn register_order(&self, actor: &Unit) -> Option<WardOrder> {
        if actor.side() != Side::Squad || actor.down().is_some() {
            return None;
        }
        let at = actor.pos();
        match self.register {
            Register::OnFloor(p) if p == at => Some(WardOrder::Collect),
            Register::Carried(id) if id == actor.id() && !self.copied && at == CHUTE => {
                Some(WardOrder::Return)
            }
            Register::Carried(id) if id == actor.id() && !self.copied && at == TERMINAL => {
                Some(WardOrder::Transmit)
            }
            _ => None,
        }
    }
    pub fn nurse_safe(b: &Battle) -> bool {
        b.crowd().evacuated().iter().any(|c| c.id() == STAFF)
    }

    pub(crate) fn markers(&self, b: &Battle) -> Vec<GridPos> {
        let mut points = Vec::new();
        if let Some(nurse) = b.crowd().get(STAFF) {
            points.push(nurse.pos())
        }
        if let Register::OnFloor(p) = self.register {
            points.push(p)
        }
        if self.recipient().is_none() && self.register != Register::Secured {
            points.extend([CHUTE, TERMINAL]);
        } else if !self.signatures {
            points.push(TERMINAL)
        }
        points.extend(crate::prototype_map::EXITS);
        points
    }

    pub(super) fn encode(&self, h: &mut Fnv1a) {
        h.write_u64(0x57415244);
        match self.register {
            Register::OnFloor(p) => {
                h.write_u64(0);
                h.write_u64(u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32);
            }
            Register::Carried(id) => {
                h.write_u64(1);
                h.write_u64(u64::from(id.0));
            }
            Register::Returned => h.write_u64(2),
            Register::Secured => h.write_u64(3),
        }
        h.write_u64(self.copied.into());
        h.write_u64(self.signatures.into());
        h.write_u64(self.escaped.len() as u64);
        for id in &self.escaped {
            h.write_u64(id.0.into())
        }
        h.write_u64(self.filing.map_or(0, |d| d as u64 + 1));
    }
}

impl Battle {
    pub fn ward(&self) -> Option<&Ward> {
        self.ward.as_ref()
    }
    /// Silt in a leaking pipe by the public aisle gives witnesses something
    /// to report even if the player never fires a shot.
    pub(crate) fn start_ward(&mut self, grid: &mut TileGrid) -> Option<()> {
        let spill_id = UnitId(13);
        if self.unit(spill_id).is_some() || self.units().any(|u| u.pos() == SPILL) {
            return None;
        }
        grid.hit(SPILL, crate::grid::Element::Water);
        self.units
            .push((crate::silt::silt(spill_id, SPILL, 3), Ap::empty()));
        self.round = Round::new(self.units().map(|u| Entry {
            unit: u.id(),
            initiative: u.initiative(),
        }));
        self.notice_horrors(grid);
        self.observe(grid);
        self.open_ward();
        Some(())
    }

    fn open_ward(&mut self) {
        self.ward = Some(Ward {
            register: Register::OnFloor(ARCHIVE),
            copied: false,
            signatures: false,
            escaped: Default::default(),
            filing: None,
        });
    }
    pub(super) fn ward_order(
        &mut self,
        grid: &TileGrid,
        unit: UnitId,
        order: WardOrder,
    ) -> Result<(), BattleError> {
        self.require_active(unit)?;
        let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
        if !self
            .ward()
            .is_some_and(|w| w.actions(grid, actor).any(|action| action == order))
        {
            return Err(BattleError::Unavailable);
        }
        let cost = if order == WardOrder::Extract {
            0
        } else {
            REGISTER_AP * UNITS_PER_AP
        };
        let left = self
            .ap_of(unit)
            .spend(cost)
            .ok_or(BattleError::NotEnoughAp)?;
        let ward = self.ward.as_mut().ok_or(BattleError::Unavailable)?;
        match order {
            WardOrder::Collect => ward.register = Register::Carried(unit),
            WardOrder::Return => ward.register = Register::Returned,
            WardOrder::Transmit => ward.copied = true,
            WardOrder::Extract => {
                if ward.register == Register::Carried(unit) {
                    ward.register = Register::Secured;
                }
                ward.escaped.insert(unit);
                self.units.retain(|(u, _)| u.id != unit);
                self.round.remove(unit);
                return Ok(());
            }
        }
        self.set_ap(unit, left);
        Ok(())
    }

    pub(super) fn visit_reception(&mut self, at: GridPos) {
        if at == TERMINAL
            && let Some(w) = &mut self.ward
        {
            w.signatures = true
        }
    }

    pub(super) fn drop_register(&mut self, id: UnitId) {
        if let Some(p) = self.unit(id).map(Unit::pos)
            && let Some(w) = &mut self.ward
            && w.register == Register::Carried(id)
        {
            w.register = Register::OnFloor(p);
        }
    }
    pub(super) fn file_ward(&mut self, choice: Disclosure) -> Result<(), BattleError> {
        if self.outcome().is_none()
            || (choice != Disclosure::Suppress
                && self.crowd.witnesses().next().is_none()
                && self.crowd.harm_scrutiny() == 0)
        {
            return Err(BattleError::Unavailable);
        }
        let w = self
            .ward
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
        city::Campaign,
        grid::{Material, PartKind, TileGridBuilder},
        replay::{Command as SimCommand, SimState, apply},
        results::mission_report,
    };
    const FIRST: UnitId = UnitId(1);
    const SECOND: UnitId = UnitId(2);
    fn case() -> (Battle, TileGrid) {
        let mut grid = TileGridBuilder::new(24, 24, 3);
        for p in [ARCHIVE, TERMINAL, CHUTE, crate::objectives::EXIT] {
            grid.place(
                p,
                crate::prototype_map::part(PartKind::Floor, Material::Concrete, None, 0),
            );
        }
        grid.exit(crate::objectives::EXIT);
        let grid = grid.build();
        let mut b = Battle::new(vec![
            Unit::new(FIRST, Side::Squad, ARCHIVE, 5, 9),
            Unit::new(SECOND, Side::Squad, CHUTE, 5, 7),
        ]);
        b.set_objective(&grid, crate::objectives::Task::Rescue, None);
        b.open_ward();
        (b, grid)
    }

    #[test]
    fn nurse_death_keeps_extraction_open_and_prevents_a_rescue_win() {
        let (mut b, mut g) = case();
        b.crowd = Crowd::new([Civilian::new(
            STAFF,
            TERMINAL,
            crate::civilians::Affiliation::Public,
        )]);
        for _ in 0..2 {
            b.crowd.injure(&[TERMINAL], TERMINAL, 4);
        }
        assert!(crate::objectives::Objective::staff_dead(&b));
        assert!(!Ward::nurse_safe(&b));
        assert_eq!(b.outcome(), None);
        for id in [FIRST, SECOND] {
            b.units.iter_mut().find(|(u, _)| u.id == id).unwrap().0.pos = crate::objectives::EXIT;
            assert!(
                b.apply(
                    &mut g,
                    Command::Ward {
                        unit: id,
                        order: WardOrder::Extract
                    }
                )
                .is_ok()
            );
        }
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
    }

    #[test]
    fn ward_orders_require_the_carrier_station_and_ap() {
        let (mut b, mut g) = case();
        let order = |order| Command::Ward { unit: FIRST, order };
        let before = b.ap_units(FIRST);
        assert!(b.check(&g, order(WardOrder::Collect)).is_ok());
        assert_eq!(b.ward().unwrap().register(), Register::OnFloor(ARCHIVE));
        assert!(b.apply(&mut g, order(WardOrder::Extract)).is_err());
        assert!(b.apply(&mut g, order(WardOrder::Collect)).is_ok());
        assert!(b.apply(&mut g, order(WardOrder::Collect)).is_err());
        assert!(b.apply(&mut g, order(WardOrder::Return)).is_err());
        assert_eq!(b.ap_units(FIRST), before - REGISTER_AP * UNITS_PER_AP);
        b.units[0].0.pos = TERMINAL;
        b.set_ap(FIRST, Ap::empty());
        assert_eq!(
            b.apply(&mut g, order(WardOrder::Transmit)),
            Err(BattleError::NotEnoughAp)
        );
        assert!(b.apply(&mut g, Command::EndTurn).is_ok());
        assert!(
            b.apply(
                &mut g,
                Command::Ward {
                    unit: SECOND,
                    order: WardOrder::Return
                }
            )
            .is_err()
        );
        assert_eq!(b.ward().unwrap().recipient(), None);
    }

    #[test]
    fn a_lost_carrier_drops_the_open_original_and_the_receipt_survives_defeat() {
        let (mut b, mut g) = case();
        let order = |unit, order| Command::Ward { unit, order };
        assert!(b.apply(&mut g, order(FIRST, WardOrder::Collect)).is_ok());
        b.units[0].0.pos = TERMINAL;
        let before = b.ap_units(FIRST);
        assert!(b.apply(&mut g, order(FIRST, WardOrder::Transmit)).is_ok());
        assert_eq!(b.ap_units(FIRST), before - REGISTER_AP * UNITS_PER_AP);
        assert!(b.apply(&mut g, order(FIRST, WardOrder::Transmit)).is_err());
        b.remove(FIRST, &mut ActionEffects::default());
        assert_eq!(b.ward().unwrap().register(), Register::OnFloor(TERMINAL));
        b.units[0].0.pos = TERMINAL;
        b.set_ap(SECOND, Ap::empty().begin_turn());
        assert!(b.apply(&mut g, order(SECOND, WardOrder::Collect)).is_ok());
        b.units[0].0.pos = CHUTE;
        assert!(b.apply(&mut g, order(SECOND, WardOrder::Return)).is_err());
        b.remove(SECOND, &mut ActionEffects::default());
        assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
        let mut state = SimState::mission(g, 17, b, 0);
        let ctx = crate::city::east_ward_plan().unwrap().context;
        let report = mission_report(&state, ctx);
        assert_eq!(report.cover_up_cost, 0);
        assert!(
            apply(
                &mut state,
                &SimCommand::Battle(Command::FileWard(Disclosure::Publish))
            )
            .is_err()
        );
        assert!(
            apply(
                &mut state,
                &SimCommand::Battle(Command::FileWard(Disclosure::Suppress))
            )
            .is_ok()
        );
        let city = Campaign::ward_morning(&state, Disclosure::Suppress).unwrap();
        assert_eq!(city.standing(PANORAMA), FAVOUR);
        assert_eq!(city.standing(BIOTECH_HOUSE), report.standing.total());
        assert_eq!(
            city.funding(),
            crate::city::START_FUNDING + crate::city::DAILY_GRANT
        );
    }
}
