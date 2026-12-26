//! What the third set of knacks lets an agent do, and the deeds that earn them (ADR 0037).
use super::*;
use crate::civilians::Role;
use crate::path::is_standable;

/// What changing places with a teammate costs, in AP.
pub const SWAP_AP: u16 = 1;
/// What climbing onto the floor above costs, in AP.
pub const CLIMB_AP: u16 = 2;
/// What telling a civilian to take shelter costs, in AP.
pub const SHELTER_AP: u16 = 1;
/// What asking a news crew to come along costs, in AP.
pub const BRIEF_PRESS_AP: u16 = 1;

/// Where everything a command can credit stood before it.
pub(super) struct Before {
    actor: Option<UnitId>,
    delayed: bool,
    steps: usize,
}

impl Battle {
    fn require_knack(&self, id: UnitId, k: Knack) -> Result<(), BattleError> {
        if self.trained(id, k) {
            Ok(())
        } else {
            Err(BattleError::Untrained)
        }
    }

    // --- After You ---

    /// Step back in the queue to act straight after `after`, instead of last.
    pub(super) fn delay_after(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        after: UnitId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_knack(id, Knack::AfterYou)?;
        self.round
            .delay_after(id, after)
            .map_err(|_| BattleError::CannotDelay)?;
        self.advance_turn(grid, effects);
        Ok(())
    }

    /// How far the mission's task has come.
    fn objective_steps(&self) -> usize {
        use crate::civilians::Movement;
        use crate::objectives::{STAFF, Task};
        let o = self.objective;
        let sent = |c: &&Civilian| {
            c.role() == Role::Bystander
                && c.movement() == Movement::Evacuating
                && (o.task() == Task::Evacuation || c.id() == STAFF)
        };
        match o.task() {
            Task::Combat => self.fallen_enemies(),
            Task::Rescue | Task::Evacuation => {
                self.crowd.bystanders_safe() + self.crowd.present().iter().filter(sent).count()
            }
            Task::Investigation | Task::Containment | Task::Infiltration => {
                usize::from(o.progress) + usize::from(o.courier.is_some())
            }
        }
    }

    /// Enemies dead or out of the fight.
    fn fallen_enemies(&self) -> usize {
        let dead = self.fallen.iter().filter(|u| u.side == Side::Enemy);
        let down = self
            .units()
            .filter(|u| u.side == Side::Enemy && u.down.is_some());
        dead.count() + down.count()
    }

    pub(super) fn before(&self) -> Before {
        let actor = self.active();
        Before {
            actor,
            delayed: actor.is_some_and(|id| self.round.has_delayed(id)),
            steps: self.objective_steps(),
        }
    }

    /// Credit what everyone saw or did during a command that has settled.
    /// `own` is false for ending a turn, since what follows is somebody else's doing.
    pub(super) fn credit_streetcraft(
        &mut self,
        grid: &TileGrid,
        effects: &ActionEffects,
        before: &Before,
        own: bool,
    ) {
        if !self.lineup.is_some_and(|l| l.tracks_streetcraft()) {
            return;
        }
        if own
            && before.delayed
            && let Some(id) = before.actor
            && self.objective_steps() > before.steps
        {
            self.practise(id, Knack::AfterYou);
        }
        let fell: Vec<GridPos> = effects
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Collapsed { at, to, .. } => Some([*at, *to]),
                _ => None,
            })
            .flatten()
            .collect();
        let squad: Vec<_> = self
            .units()
            .filter(|u| u.side == Side::Squad && u.down.is_none())
            .map(|u| (u.id, u.pos, u.facing))
            .collect();
        for (id, pos, facing) in squad {
            let saw = |&at: &GridPos| crate::fog::sees_from_facing(grid, pos, at, facing);
            if fell.iter().any(saw) {
                self.practise(id, Knack::LoadBearer);
            }
            // Once a mission, however long it watched.
            let new = self.unit(id).is_some_and(|u| {
                u.soldier.is_some_and(|s| {
                    s.knacks.count(Knack::BorrowedEyes)
                        == u.pending_knacks().count(Knack::BorrowedEyes)
                })
            });
            if new && crate::windows::window_sees(grid, self, pos) {
                self.practise(id, Knack::BorrowedEyes);
            }
        }
    }

    // End Turn and Guard finish an activation voluntarily. Delay, forced
    // skips and a crew walking past during its own phase do not count.
    pub(super) fn note_press_contact(&mut self, grid: &TileGrid) {
        if !self.lineup.is_some_and(|l| l.tracks_press_contact()) {
            return;
        }
        let Some(id) = self.active() else { return };
        let Some(agent) = self.unit(id) else { return };
        if agent.side != Side::Squad
            || agent.contacted_press
            || agent.down.is_some()
            || self.require_up(id).is_err()
        {
            return;
        }
        if self.crowd.present().iter().any(|c| {
            c.role() == Role::Press && !c.is_hurt() && self.in_order_reach(grid, agent.pos, c.pos())
        }) && let Some((agent, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
        {
            agent.contacted_press = true;
        }
    }

    /// Deeds that only count once the mission is won and this agent returns.
    pub(crate) fn closing_deeds(&self, agent: &Unit) -> Vec<Knack> {
        let Some(lineup) = self.lineup.filter(|l| l.tracks_streetcraft()) else {
            return Vec::new();
        };
        if self.outcome() != Some(Outcome::SquadWon) {
            return Vec::new();
        }
        let unseen = self.crowd.onlookers().next().is_none()
            && self.responders().iter().all(|t| t.witnesses(self) == 0);
        let discreet = unseen && !self.encounters.is_empty();
        let crowd = &self.crowd;
        let mut press = crowd
            .present()
            .iter()
            .chain(crowd.evacuated())
            .chain(crowd.dead())
            .filter(|c| c.role() == Role::Press)
            .peekable();
        let contact = agent.contacted_press || !lineup.tracks_press_contact();
        let unharmed = press.peek().is_some() && press.all(|c| !c.is_hurt());
        [
            (Knack::Discretion, discreet),
            (Knack::PressLiaison, contact && unharmed),
        ]
        .into_iter()
        .filter_map(|(k, done)| done.then_some(k))
        .collect()
    }

    // --- Borrowed Eyes ---

    /// Where every standing enemy is, while a turned Window watches an agent who has learned
    /// to look back. It gives no sight, and nobody can shoot by it.
    pub fn borrowed_eyes(&self, grid: &TileGrid) -> Vec<GridPos> {
        let watched = self.units().any(|u| {
            u.side == Side::Squad
                && u.down.is_none()
                && u.has_knack(Knack::BorrowedEyes)
                && crate::windows::window_sees(grid, self, u.pos)
        });
        if !watched {
            return Vec::new();
        }
        self.units()
            .filter(|u| u.side == Side::Enemy && u.down.is_none())
            .map(Unit::pos)
            .collect()
    }

    // --- Guardian ---

    /// Whether an enemy on their feet sees any of `cells`.
    pub(super) fn under_watch(&self, grid: &TileGrid, cells: [GridPos; 2]) -> bool {
        self.units().any(|u| {
            u.side == Side::Enemy
                && u.down.is_none()
                && cells.iter().any(|&p| {
                    u.cells()
                        .any(|at| crate::fog::sees_from_facing(grid, at, p, u.facing))
                })
        })
    }

    pub(super) fn credit_guardian(&mut self, grid: &TileGrid, id: UnitId, patient: UnitId) {
        if let (Some(a), Some(b)) = (self.unit(id), self.unit(patient))
            && self.under_watch(grid, [a.pos, b.pos])
        {
            self.practise(id, Knack::Guardian);
        }
    }

    /// Change places with a teammate beside `id`, whether or not they have acted.
    pub(super) fn swap(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
    ) -> Result<(), BattleError> {
        let (from, ap) = self.terrain_actor(id, SWAP_AP * UNITS_PER_AP)?;
        self.require_knack(id, Knack::Guardian)?;
        let mate = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if mate.side != Side::Squad || target == id {
            return Err(BattleError::NotSquad);
        }
        let to = mate.pos;
        if mate.down.is_some() {
            return Err(BattleError::Unavailable);
        }
        if self.is_knocked_down(target) {
            return Err(BattleError::KnockedDown);
        }
        if from.z != to.z || !in_melee_reach(grid, from, to) {
            return Err(BattleError::NotAdjacent);
        }
        self.set_ap(id, ap);
        self.clear_kneel(target);
        for (who, at) in [(id, to), (target, from)] {
            if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == who) {
                u.pos = at;
            }
            self.follow_passengers(who, at);
        }
        face_target(&mut self.units, id, from, to);
        effects.events.push(Event::Swapped { unit: id, target });
        for (who, at) in [(id, to), (target, from)] {
            effects.events.push(Event::Moved { unit: who, to: at });
        }
        // The teammate first: a shock under the actor hands the turn on.
        for who in [target, id] {
            self.step_onto_surface(grid, effects, who);
        }
        Ok(())
    }

    // --- Judo ---

    /// Where a Judo shove can send whatever stands at `at`: to either side or aslant, but
    /// never back towards the agent. The straight push is an ordinary shove.
    pub fn throws(from: GridPos, at: GridPos) -> Vec<GridPos> {
        let step = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum();
        let push = (step(from.x, at.x), step(from.y, at.y));
        let mut cells: Vec<GridPos> = step_cells(at)
            .into_iter()
            .filter(|q| {
                let way = (step(at.x, q.x), step(at.y, q.y));
                q.z == at.z && way != push && way.0 * push.0 + way.1 * push.1 >= 0
            })
            .collect();
        cells.sort_unstable();
        cells
    }

    pub(super) fn judo(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        (at, to): (GridPos, GridPos),
        hit: bool,
    ) -> Result<(), BattleError> {
        let (from, _) = self.terrain_actor(id, 0)?;
        self.require_knack(id, Knack::Judo)?;
        if !Self::throws(from, at).contains(&to) {
            return Err(BattleError::OutOfRange);
        }
        self.shove(grid, effects, id, (at, Some(to)), hit)
    }

    // --- Scrambler ---

    /// Pull up onto a floor one level above, beside the agent. A rail is something to hold.
    pub(super) fn climb(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, ap) = self.terrain_actor(id, CLIMB_AP * UNITS_PER_AP)?;
        self.require_knack(id, Knack::Scrambler)?;
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        let head = GridPos {
            z: from.z.saturating_add(1),
            ..from
        };
        if manhattan(head, to) != 1 || head.z != to.z {
            return Err(BattleError::NotAdjacent);
        }
        if grid.get(head).is_some() || !is_standable(grid, to) {
            return Err(BattleError::Blocked);
        }
        if self.occupied(to) {
            return Err(BattleError::Occupied);
        }
        self.set_ap(id, ap);
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.pos = to;
        }
        face_target(&mut self.units, id, head, to);
        effects.events.push(Event::Climbed { unit: id, to });
        effects.events.push(Event::Moved { unit: id, to });
        self.step_onto_surface(grid, effects, id);
        Ok(())
    }

    // --- Discretion and Press Liaison ---

    /// Who an order from `id` for `cost` would reach, and the AP it leaves.
    fn spoken_to(
        &self,
        grid: &TileGrid,
        id: UnitId,
        civilian: CivilianId,
        cost: u16,
    ) -> Result<(GridPos, GridPos, Ap), BattleError> {
        let (from, ap) = self.terrain_actor(id, cost * UNITS_PER_AP)?;
        let person = self
            .crowd
            .get(civilian)
            .ok_or(BattleError::UnknownCivilian)?;
        if !self.in_order_reach(grid, from, person.pos()) {
            return Err(BattleError::OutOfRange);
        }
        Ok((from, person.pos(), ap))
    }

    /// Send a civilian behind something that hides them from the nearest enemy the squad can
    /// see, or have them keep still where they are if there is none.
    pub(super) fn shelter(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_knack(id, Knack::Discretion)?;
        let (from, at, ap) = self.spoken_to(grid, id, civilian, SHELTER_AP)?;
        let threat = self
            .units()
            .filter(|u| u.side == Side::Enemy && u.down.is_none())
            .filter(|enemy| {
                self.units()
                    .any(|u| u.side == Side::Squad && u.down.is_none() && u.sees_unit(grid, enemy))
            })
            .flat_map(Unit::cells)
            .min_by_key(|&p| (crate::civilians::noise_distance(p, at), p));
        self.crowd
            .order_shelter(civilian, threat)
            .map_err(|e| match e {
                EvacuateError::NotPresent => BattleError::UnknownCivilian,
                EvacuateError::AlreadyEvacuating => BattleError::AlreadyEvacuating,
                EvacuateError::Down => BattleError::Unavailable,
                EvacuateError::Press => BattleError::Press,
            })?;
        self.set_ap(id, ap);
        face_target(&mut self.units, id, from, at);
        effects.events.push(Event::Sheltering { unit: id, at });
        Ok(())
    }

    /// Ask a news crew to come along until the next civilian phase has passed.
    pub(super) fn lead_press(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_knack(id, Knack::PressLiaison)?;
        let (from, at, ap) = self.spoken_to(grid, id, civilian, BRIEF_PRESS_AP)?;
        let able = self
            .crowd
            .get(civilian)
            .is_some_and(|c| c.role() == Role::Press && c.down().is_none());
        if !able || self.crowd.led_by() == Some(id) {
            return Err(BattleError::Unavailable);
        }
        self.crowd.follow_agent(Some(id));
        self.set_ap(id, ap);
        face_target(&mut self.units, id, from, at);
        effects.events.push(Event::PressFollows { unit: id, at });
        Ok(())
    }

    /// Where the news crew's guide is, if it has one who can still lead it.
    pub(super) fn press_guide(&mut self) -> Option<GridPos> {
        let id = self.crowd.led_by()?;
        self.crowd.follow_agent(None);
        self.unit(id).filter(|u| u.down.is_none()).map(|u| u.pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        grid::TileGridBuilder,
        soldiers::{Lineup, Soldier, report},
    };

    #[test]
    fn press_contact_is_personal_and_conditional_on_the_whole_crew() {
        let run = |legacy: bool, injured: bool| {
            let at = |x| GridPos { x, y: 1, z: 0 };
            let mut grid = TileGridBuilder::new(9, 3, 1).build();
            let lineup =
                Lineup::checked([Some(Soldier::green(1)), Some(Soldier::green(2))]).unwrap();
            let mut b = Battle::with_civilians(
                vec![
                    Unit::new(UnitId(1), Side::Squad, at(1), 10, 9),
                    Unit::new(UnitId(2), Side::Squad, at(4), 10, 8),
                    Unit::new(UnitId(10), Side::Enemy, at(5), 1, 2),
                ],
                vec![
                    Civilian::press(CivilianId(1000), at(0)),
                    Civilian::press(CivilianId(1001), at(2)),
                ],
            )
            .with_lineup(if legacy {
                lineup.pre_press_contact()
            } else {
                lineup
            });
            b.apply(&mut grid, Command::EndTurn).unwrap();
            assert!(report(&b).is_empty());
            assert_eq!(b.unit(UnitId(1)).unwrap().contacted_press, !legacy);
            if injured {
                b.crowd.injure(&[at(2)], at(5), 1);
            }
            b.apply(
                &mut grid,
                Command::Attack {
                    unit: UnitId(2),
                    target: UnitId(10),
                },
            )
            .unwrap();
            assert_eq!(b.outcome(), Some(Outcome::SquadWon));
            report(&b)
                .iter()
                .map(|s| s.after().unwrap().knacks.count(Knack::PressLiaison))
                .collect::<Vec<_>>()
        };
        // Two reporters still give one deed and only to the agent who met them.
        assert_eq!(run(false, false), [1, 0]);
        assert_eq!(run(false, true), [0, 0]);
        assert_eq!(run(true, false), [1, 1]);
        assert_eq!(run(true, true), [0, 0]);
    }
}
