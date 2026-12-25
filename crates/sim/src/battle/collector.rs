//! A Tallyman takes hold of a member of the public and walks them off the map (ADR 0053).
//! Whoever is held stays in the crowd and shares the collector's cell, like a patient.
use super::*;
use crate::crews::Crew;

impl Battle {
    /// Who this enemy has hold of.
    pub fn held_by(&self, id: UnitId) -> Option<&Civilian> {
        self.unit(id).filter(|u| u.side == Side::Enemy)?;
        self.crowd.passenger(id)
    }

    /// Whether this one would take somebody now. One person is enough for a patrol, so
    /// nobody goes again.
    pub fn collecting(&self, id: UnitId) -> bool {
        self.crew.is_some_and(Crew::takes_people)
            && self.crowd.taken().is_empty()
            && self.errand_runner() == Some(id)
    }

    /// The one member of a patrol who does what the group came for, while the rest fight. It
    /// is never the one with the gun, and nobody does it on an office raid.
    pub(super) fn errand_runner(&self) -> Option<UnitId> {
        self.units()
            .filter(|u| {
                self.raid.is_none()
                    && u.side == Side::Enemy
                    && u.kind == UnitKind::Standard
                    && u.down.is_none()
                    && u.weapon().is_none()
            })
            .min_by_key(|u| (self.held_by(u.id).is_none(), u.id))
            .map(|u| u.id)
    }

    /// Someone a collector would take. They leave staff, visitors and the press alone, and
    /// anyone armed. They never call on a Window, which none of them can explain.
    pub fn collectable(&self, person: &Civilian) -> bool {
        use crate::civilians::{Affiliation, Nature, Role};
        person.role() == Role::Bystander
            && person.affiliation() == Affiliation::Public
            && person.nature() == Nature::Human
            && person.weapon().is_none()
            && person.down().is_none()
            && person.carrier().is_none()
            && person.id() != crate::objectives::STAFF
            && !crate::factions::CREW.contains(&person.id())
    }

    /// How many people are in a gang's hands right now.
    pub fn being_taken(&self) -> usize {
        let held = |c: &&Civilian| c.carrier().is_some_and(|id| self.held_by(id).is_some());
        self.crowd.present().iter().filter(held).count()
    }

    /// How many people a gang has walked off with. Once the mission is over, that includes
    /// anyone still held, because the squad left them there.
    pub fn missing(&self) -> usize {
        let left = if self.outcome().is_some() {
            self.being_taken()
        } else {
            0
        };
        self.crowd.taken().len() + left
    }

    fn collector_at(&self, id: UnitId) -> Result<GridPos, BattleError> {
        self.require_active(id)?;
        self.require_up(id)?;
        self.unit(id).map(Unit::pos).ok_or(BattleError::UnknownUnit)
    }

    pub(super) fn take_hold(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        let from = self.collector_at(id)?;
        let left = self
            .ap_of(id)
            .spend(rescue::PICK_UP_AP * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        let person = self
            .crowd
            .get(civilian)
            .ok_or(BattleError::UnknownCivilian)?;
        if !self.collecting(id) || self.held_by(id).is_some() || !self.collectable(person) {
            return Err(BattleError::Unavailable);
        }
        let at = person.pos();
        if from.z != at.z || !in_melee_reach(grid, from, at) || grid.rail_to(from, at).is_some() {
            return Err(BattleError::NotAdjacent);
        }
        face_target(&mut self.units, id, from, at);
        self.crowd.place_patient(civilian, Some(id), from);
        self.set_watch(id, 0);
        self.set_ap(id, left);
        e.acts.push(Act {
            at,
            noise: Noise::Quiet,
            seen: vec![from, at],
        });
        e.events.push(Event::TookHold { unit: id, at: from });
        Ok(())
    }

    /// The collector and whoever they hold are gone. That is not a death, and nobody has
    /// found the person yet.
    pub(super) fn take_away(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let at = self.collector_at(id)?;
        if self.held_by(id).is_none() || !grid.is_exit(at) {
            return Err(BattleError::Unavailable);
        }
        self.crowd.take(id);
        self.leave(id);
        e.events.push(Event::TakenAway { unit: id });
        Ok(())
    }

    /// Let go of people whose collector can no longer hold them. They run from the spot.
    pub(super) fn free_the_held(&mut self, grid: &TileGrid, e: &mut ActionEffects) {
        // A knockdown on their own turn is over by the end of the command.
        let fell = |unit| e.events.contains(&Event::KnockedDown { unit });
        let loose: Vec<(CivilianId, UnitId, GridPos)> = self
            .crowd
            .present()
            .iter()
            .filter_map(|c| {
                let holder = self.unit(c.carrier()?)?;
                let lost = holder.down.is_some()
                    || fell(holder.id)
                    || self.is_knocked_down(holder.id)
                    || self.has_status(holder.id, Status::Prone)
                    || c.down().is_some();
                (holder.side == Side::Enemy && lost).then_some((c.id(), holder.id, c.pos()))
            })
            .collect();
        for (person, holder, at) in loose {
            let beside = crate::path::reachable(grid, at, LET_GO_SEARCH, |_| false);
            let to = beside
                .into_iter()
                .filter(|(p, _)| self.grid_free(*p) && Self::surface_status(grid, *p).is_none())
                .min_by_key(|(p, cost)| (*cost, *p))
                .map_or(at, |(p, _)| p);
            self.crowd.unload(holder, to, false);
            self.crowd.frighten(person, at);
            e.events.push(Event::Freed { at: to });
        }
    }
}

/// How far, in path cost, to look for a free cell beside a fallen collector.
const LET_GO_SEARCH: u32 = 24;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        civilians::{Affiliation, Movement},
        enemy_ai::plan_turn,
        grid::{Material, TileGridBuilder},
        objectives::{STAFF, Task},
        prototype_map::part,
        ranged::PISTOL,
        soldiers::Down,
    };

    const COLLECTOR: UnitId = UnitId(1);
    const GUNMAN: UnitId = UnitId(2);
    const AGENT: UnitId = UnitId(9);
    const DEBTOR: CivilianId = CivilianId(4);

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    fn hall() -> TileGrid {
        let mut map = TileGridBuilder::new(16, 7, 1);
        for x in 0..16 {
            for y in 0..7 {
                map.place(at(x, y), part(PartKind::Floor, Material::Metal, None, 9));
            }
        }
        map.exit(at(0, 0));
        map.build()
    }

    /// A collector two steps from `person`, a gunman behind, and an agent far off.
    fn call_on(person: Civilian) -> (Battle, TileGrid) {
        let b = Battle::with_civilians(
            vec![
                Unit::new(COLLECTOR, Side::Enemy, at(6, 3), 8, 20),
                Unit::new(GUNMAN, Side::Enemy, at(6, 5), 8, 2).with_weapon(PISTOL),
                Unit::new(AGENT, Side::Squad, at(15, 6), 10, 1),
            ],
            vec![person],
        )
        .with_crew(Crew::Tallymen);
        (b, hall())
    }

    fn debtor() -> Civilian {
        Civilian::new(DEBTOR, at(4, 3), Affiliation::Public)
    }

    fn send(b: &mut Battle, g: &mut TileGrid, order: Command) -> Vec<Event> {
        b.apply_recording_effects(g, order, AttackRoll::Hit, |_, _, _, _, _| AttackRoll::Hit)
            .unwrap()
            .events
    }

    /// The collector beside the debtor and holding them.
    fn held() -> (Battle, TileGrid) {
        let (mut b, mut g) = call_on(debtor());
        for order in [
            Command::Move {
                unit: COLLECTOR,
                to: at(5, 3),
            },
            Command::CarryCivilian {
                unit: COLLECTOR,
                civilian: DEBTOR,
            },
        ] {
            send(&mut b, &mut g, order);
        }
        assert_eq!(b.held_by(COLLECTOR).map(Civilian::id), Some(DEBTOR));
        (b, g)
    }

    #[test]
    fn a_collector_walks_someone_off_the_map_and_they_are_missing_not_dead() {
        let (mut b, mut g) = call_on(debtor());
        let mut events = Vec::new();
        for _ in 0..60 {
            if b.unit(COLLECTOR).is_none() {
                break;
            }
            let orders = if b.active() == Some(COLLECTOR) {
                plan_turn(&g, &b)
            } else {
                vec![Command::EndTurn]
            };
            for order in orders {
                events.extend(send(&mut b, &mut g, order));
            }
        }
        assert!(events.contains(&Event::TakenAway { unit: COLLECTOR }));
        assert!(!events.contains(&Event::Killed { unit: COLLECTOR }));
        assert_eq!(b.crowd().taken().len(), 1);
        assert!(b.crowd().present().is_empty() && b.crowd().dead().is_empty());
        assert!(b.crowd().evacuated().is_empty());
        assert_eq!(b.missing(), 1);
        // One is enough. The rest of the patrol has other business.
        assert!(!b.collecting(GUNMAN));
    }

    #[test]
    fn a_held_civilian_goes_where_the_collector_goes_at_half_the_pace() {
        let (mut b, mut g) = held();
        assert_eq!(b.crowd().get(DEBTOR).unwrap().pos(), at(5, 3));
        let left = b.ap_units(COLLECTOR);
        let step = Command::Move {
            unit: COLLECTOR,
            to: at(4, 3),
        };
        send(&mut b, &mut g, step);
        assert_eq!(b.crowd().get(DEBTOR).unwrap().pos(), at(4, 3));
        assert_eq!(left - b.ap_units(COLLECTOR), 2 * STRAIGHT_STEP_UNITS);
        // Both hands are full, and the squad cannot simply send the person out.
        let hit = Command::Attack {
            unit: COLLECTOR,
            target: AGENT,
        };
        assert_eq!(b.check(&g, hit), Err(BattleError::HandsFull));
        assert!(b.crowd.order_evacuation(DEBTOR).is_err());
        // The rest of the round passes and they are still held.
        for _ in 0..3 {
            send(&mut b, &mut g, Command::EndTurn);
        }
        let person = b.crowd().get(DEBTOR).unwrap();
        assert_eq!(
            (person.pos(), person.carrier()),
            (at(4, 3), Some(COLLECTOR))
        );
    }

    #[test]
    fn whoever_stops_the_collector_frees_the_person() {
        for down in [Some(Down::Unconscious(9)), None] {
            let (mut b, g) = held();
            let mut e = ActionEffects::default();
            if down.is_some() {
                b.units[0].0.down = down;
                b.free_the_held(&g, &mut e);
            } else {
                b.remove(COLLECTOR, &mut e);
            }
            let person = b.crowd().get(DEBTOR).unwrap();
            assert_eq!(person.carrier(), None);
            assert_eq!(person.movement(), Movement::Fleeing);
            assert!(b.occupant(person.pos()).is_none(), "{down:?}");
            assert!(e.events.contains(&Event::Freed { at: person.pos() }));
            assert_eq!(b.missing(), 0);
        }
        // Knocking them over is enough.
        let (mut b, mut g) = held();
        send(&mut b, &mut g, Command::KnockDown { unit: COLLECTOR });
        assert!(b.held_by(COLLECTOR).is_none());
    }

    #[test]
    fn collectors_leave_alone_everyone_they_were_not_sent_for() {
        let window = debtor().with_nature(crate::civilians::Nature::Window);
        for (person, taken) in [
            (debtor(), true),
            (Civilian::press(DEBTOR, at(4, 3)), false),
            (Civilian::new(STAFF, at(4, 3), Affiliation::Public), false),
            (debtor().with_pistol(), false),
            (window, false),
        ] {
            let (b, g) = call_on(person);
            let grabs = |b: &Battle| {
                let orders = plan_turn(&g, b);
                orders
                    .iter()
                    .any(|c| matches!(c, Command::CarryCivilian { .. }))
            };
            assert_eq!(b.collectable(&person), taken);
            assert_eq!(grabs(&b), taken, "{person:?}");
            // No other group does this.
            assert!(!grabs(&b.with_crew(Crew::Ferrymen)));
        }
    }

    #[test]
    fn a_collector_deals_with_an_agent_beside_it_first() {
        let (mut b, g) = call_on(debtor());
        b.units[2].0.pos = at(7, 3);
        let orders = plan_turn(&g, &b);
        assert!(
            matches!(orders.first(), Some(Command::Attack { .. })),
            "{orders:?}"
        );
        assert!(!b.collecting(GUNMAN), "the gun stays free");
    }

    #[test]
    fn leaving_while_someone_is_held_leaves_them_missing() {
        let (mut b, g) = held();
        b.set_objective(&g, Task::Combat, None);
        assert_eq!(
            (b.missing(), b.being_taken()),
            (0, 1),
            "there is still time"
        );
        b.units.retain(|(u, _)| u.side != Side::Squad);
        assert!(b.outcome().is_some());
        assert_eq!(b.missing(), 1);
    }
}
