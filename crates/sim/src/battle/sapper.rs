//! One of the Old Garrison brings a breaching charge (ADR 0053). The charge follows the
//! ordinary rules, so everyone has until its owner's next turn to get clear.
use super::*;
use crate::crews::Crew;
use crate::equipment::Belt;
use crate::grid::CHARGE_BLAST;

impl Battle {
    /// Give the charge to someone without a gun. Call it once everyone is in place.
    pub(crate) fn issue_charge(&mut self) {
        if !self.crew.is_some_and(Crew::breaches_walls) {
            return;
        }
        let Some(id) = self.errand_runner() else {
            return;
        };
        if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.belt = [Belt::BreachingCharge, Belt::None];
        }
    }

    /// The same battle with the charge handed out, for staged scenes and tests.
    pub fn with_charge(mut self) -> Self {
        self.issue_charge();
        self
    }

    /// Whether this one still has a charge to set. A turned one has forgotten what it is for.
    pub fn sapping(&self, id: UnitId) -> bool {
        self.unit(id).is_some_and(|u| {
            u.side == Side::Enemy
                && u.kind == UnitKind::Standard
                && u.down.is_none()
                && u.holds(Belt::BreachingCharge)
        })
    }

    /// Whether a charge set by this person's own side would catch them at `p`. A charge
    /// reaches the cells beside it. Nobody warns them about the squad's charges.
    pub(crate) fn in_our_blast(&self, me: &Unit, p: GridPos) -> bool {
        me.side == Side::Enemy
            && me.kind == UnitKind::Standard
            && self.charges.iter().any(|c| {
                c.theirs
                    && c.at.z == p.z
                    && c.at.x.abs_diff(p.x) + c.at.y.abs_diff(p.y) <= CHARGE_BLAST.radius
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        civilians::{Affiliation, Civilian, CivilianId},
        enemy_ai::plan_turn,
        fog::Facing,
        grid::{FactionId, Material, TileGridBuilder},
        prototype_map::part,
        replay::{self, Command as Order, SimState},
    };

    const SAPPER: UnitId = UnitId(1);
    const GUNMAN: UnitId = UnitId(2);
    const AGENT: UnitId = UnitId(9);
    const HOST: FactionId = FactionId(1);
    const WALL: GridPos = GridPos { x: 5, y: 3, z: 0 };

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    /// A stub of wall in an open hall, with an agent behind it and the patrol in front.
    fn hall(crew: Crew, agent: GridPos) -> SimState {
        let mut map = TileGridBuilder::new(13, 7, 1);
        for x in 0..13 {
            for y in 0..7 {
                map.place(at(x, y), part(PartKind::Floor, Material::Metal, None, 9));
            }
        }
        for y in 2..5 {
            let wall = part(PartKind::Wall, Material::Concrete, Some(HOST), 10);
            map.place(at(5, y), wall);
        }
        let grid = map.build();
        let mut b = Battle::new(vec![
            Unit::with_facing(SAPPER, Side::Enemy, at(7, 3), 8, 20, Facing::West),
            Unit::with_facing(GUNMAN, Side::Enemy, at(4, 0), 8, 2, Facing::All)
                .with_weapon(crate::ranged::PISTOL),
            Unit::new(AGENT, Side::Squad, agent, 10, 1),
        ])
        .with_crew(crew)
        .with_salvage();
        b.issue_charge();
        b.pressure = Some(Default::default());
        b.observe(&grid);
        SimState::mission(grid, 5, b, 0)
    }

    /// Play the patrol's turns until `done`. The agent does nothing.
    fn play(state: &mut SimState, mut done: impl FnMut(&Battle) -> bool) -> bool {
        for _ in 0..12 {
            let b = state.battle().unwrap();
            if done(b) {
                return true;
            }
            let orders = if b.active() == Some(AGENT) {
                vec![Command::EndTurn]
            } else {
                plan_turn(state.grid(), b)
            };
            for order in orders {
                replay::apply(state, &Order::Battle(order)).unwrap();
            }
        }
        false
    }

    fn set(b: &Battle) -> bool {
        !b.charges().is_empty()
    }

    fn hp(state: &SimState, id: UnitId) -> u16 {
        state.battle().unwrap().unit(id).unwrap().hp()
    }

    #[test]
    fn a_sapper_blows_up_the_wall_an_agent_hides_behind() {
        let mut state = hall(Crew::OldGarrison, at(4, 3));
        assert!(play(&mut state, set));
        let b = state.battle().unwrap();
        assert_eq!(b.charges()[0].at, WALL);
        // The rest of the squad has a turn before it goes off, and so has the agent.
        assert_eq!(b.active(), Some(GUNMAN));
        let sapper = b.unit(SAPPER).unwrap();
        assert!(!b.in_our_blast(sapper, sapper.pos()), "they get clear");
        assert!(!b.sapping(SAPPER), "they bring one");
        let before = hp(&state, SAPPER);
        while state.battle().unwrap().active() != Some(AGENT) {
            replay::apply(&mut state, &Order::Battle(Command::EndTurn)).unwrap();
        }
        let whole = hp(&state, AGENT);
        replay::apply(&mut state, &Order::Battle(Command::EndTurn)).unwrap();
        assert_eq!(state.grid().get(WALL).unwrap().kind, PartKind::Rubble);
        assert_eq!(hp(&state, AGENT), whole - CHARGE_BLAST.unit_damage);
        assert_eq!(hp(&state, SAPPER), before);
    }

    #[test]
    fn an_agent_who_moves_is_safe_and_the_bureau_does_not_pay() {
        let mut state = hall(Crew::OldGarrison, at(4, 3));
        assert!(play(&mut state, set));
        while state.battle().unwrap().active() != Some(AGENT) {
            replay::apply(&mut state, &Order::Battle(Command::EndTurn)).unwrap();
        }
        let whole = hp(&state, AGENT);
        for order in [
            Command::Move {
                unit: AGENT,
                to: at(3, 3),
            },
            Command::EndTurn,
        ] {
            replay::apply(&mut state, &Order::Battle(order)).unwrap();
        }
        assert_eq!(hp(&state, AGENT), whole);
        assert_eq!(state.sabotage().get(&HOST), Some(&10));
        assert!(state.collateral().is_empty());
        // It is as loud as any other explosion.
        assert!(state.event_scrutiny() >= crate::scrutiny::EXPLOSION_ROUND);
    }

    #[test]
    fn only_the_old_garrison_brings_one_and_it_goes_to_someone_without_a_gun() {
        for crew in Crew::ALL {
            let state = hall(crew, at(4, 3));
            let b = state.battle().unwrap();
            assert_eq!(b.sapping(SAPPER), crew == Crew::OldGarrison);
            assert!(!b.sapping(GUNMAN) && !b.sapping(AGENT));
        }
    }

    #[test]
    fn nobody_sets_one_beside_a_bystander_or_an_agent_in_the_open() {
        let mut state = hall(Crew::OldGarrison, at(2, 3));
        assert!(!play(&mut state, set), "nothing to blow up beside them");
        // Someone waiting on the near side of the wall.
        let state = hall(Crew::OldGarrison, at(4, 3));
        let mut b = state.battle().unwrap().clone();
        let places = |b: &Battle| {
            let orders = plan_turn(state.grid(), b);
            orders
                .iter()
                .any(|c| matches!(c, Command::PlaceCharge { .. }))
        };
        assert!(places(&b));
        let person = Civilian::new(CivilianId(1), at(6, 3), Affiliation::Public);
        b.crowd = Battle::with_civilians(vec![], vec![person]).crowd;
        assert!(!places(&b));
    }

    #[test]
    fn a_dead_sapper_leaves_the_charge_for_whoever_wants_it() {
        let state = hall(Crew::OldGarrison, at(4, 3));
        let mut b = state.battle().unwrap().clone();
        b.drop_gear(SAPPER, &mut ActionEffects::default());
        let held: Vec<_> = b.dropped().iter().map(|d| d.item).collect();
        assert_eq!(
            held,
            [crate::equipment::Item::Belt(
                crate::equipment::Pouch::First,
                Belt::BreachingCharge
            )]
        );
    }
}
