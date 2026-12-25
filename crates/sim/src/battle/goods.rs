//! The crate the Ferrymen came for (ADR 0053). They want it and nothing else, so they leave
//! the squad alone until someone gets in the way, and go home once it is out of reach.
use super::*;
use crate::crews::Crew;
use crate::replay::Fnv1a;

/// AP to pick the crate up or put it down.
pub const LIFT_AP: u16 = 1;
/// How close an agent has to come before a Ferryman takes it as being in the way.
pub const ELBOW_ROOM: u16 = 3;
/// How short a walk to the crate can be for either side, in quarter-points (8 AP).
const FAIR_WALK: u32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Floor(GridPos),
    /// In someone's arms, on either side.
    Carried(UnitId),
    /// The Ferrymen have left with it.
    Shipped,
    /// An agent has left with it.
    Secured,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goods {
    place: Place,
    /// Where it is, or was last.
    at: GridPos,
    /// The squad attacked the Ferrymen or took the crate, so it is a fight now.
    roused: bool,
}

/// What the Ferrymen had before a command.
#[derive(Clone, Copy, Debug)]
pub(super) struct Before {
    threatened: bool,
    points: u32,
    up: usize,
}

impl Goods {
    pub fn place(self) -> Place {
        self.place
    }

    /// Where it is now. `None` once it has left the map.
    pub fn at(self) -> Option<GridPos> {
        matches!(self.place, Place::Floor(_) | Place::Carried(_)).then_some(self.at)
    }

    pub(super) fn encode(self, h: &mut Fnv1a) {
        h.write_u64(0x474f_4f44);
        let (state, unit) = match self.place {
            Place::Floor(_) => (0, u64::MAX),
            Place::Carried(id) => (1, id.0.into()),
            Place::Shipped => (2, u64::MAX),
            Place::Secured => (3, u64::MAX),
        };
        let GridPos { x, y, z } = self.at;
        for n in [
            state,
            unit,
            x.into(),
            y.into(),
            z.into(),
            self.roused.into(),
        ] {
            h.write_u64(n);
        }
    }
}

impl Battle {
    pub fn goods(&self) -> Option<Goods> {
        self.goods
    }

    pub fn has_goods(&self, id: UnitId) -> bool {
        self.goods.is_some_and(|g| g.place == Place::Carried(id))
    }

    /// Whether the crate is the Bureau's. An agent carried it out, or the squad held the
    /// field at the end and nobody else had left with it.
    pub fn goods_secured(&self) -> bool {
        self.goods.is_some_and(|g| match g.place {
            Place::Secured => true,
            Place::Shipped => false,
            Place::Floor(_) | Place::Carried(_) => self.outcome().is_some() && self.holds_field(),
        })
    }

    /// Put the crate about as far from the squad as from the Ferrymen, so both can get there
    /// first. Call it once everyone is in place. Without a fair place there is no crate.
    pub(crate) fn place_goods(&mut self, grid: &TileGrid) {
        if !self.crew.is_some_and(Crew::fetches_goods) || self.raid.is_some() {
            return;
        }
        let Some(runner) = self.porter().and_then(|id| self.unit(id)).map(Unit::pos) else {
            return;
        };
        let agents = self.units().filter(|u| u.side == Side::Squad);
        let Some(lead) = agents.min_by_key(|u| u.id).map(Unit::pos) else {
            return;
        };
        let walks = |from| crate::path::reachable(grid, from, u32::MAX, |_| false);
        let theirs = walks(runner);
        let marked = self.objective.markers(self);
        let place = walks(lead)
            .into_iter()
            .filter_map(|(p, ours)| Some((p, ours, *theirs.get(&p)?)))
            .filter(|&(p, ours, theirs)| {
                ours.min(theirs) >= FAIR_WALK
                    && !marked.contains(&p)
                    && !grid.is_exit(p)
                    && grid.surface(p).is_none()
                    && self.grid_free(p)
            })
            .min_by_key(|&(p, ours, theirs)| (ours.abs_diff(theirs), ours, p));
        self.goods = place.map(|(at, _, _)| Goods {
            place: Place::Floor(at),
            at,
            roused: false,
        });
    }

    /// The one who does the carrying. Someone without a gun if there is anyone, so the
    /// other can cover them.
    fn porter(&self) -> Option<UnitId> {
        self.units()
            .filter(|u| self.ferries(u.id) && u.down.is_none())
            .min_by_key(|u| (!self.has_goods(u.id), u.weapon().is_some(), u.id))
            .map(|u| u.id)
    }

    /// Whether this one is a Ferryman. A turned one has forgotten about the crate.
    fn ferries(&self, id: UnitId) -> bool {
        self.crew.is_some_and(Crew::fetches_goods)
            && self
                .unit(id)
                .is_some_and(|u| u.side == Side::Enemy && u.kind == UnitKind::Standard)
    }

    /// Where this one goes to pick the crate up, if that is its job.
    pub fn fetching(&self, id: UnitId) -> Option<GridPos> {
        match self.goods?.place {
            Place::Floor(at) if self.porter() == Some(id) => Some(at),
            _ => None,
        }
    }

    /// The agent this one has to get the crate back from.
    pub(crate) fn robbed_by(&self, id: UnitId) -> Option<GridPos> {
        let goods = self.goods.filter(|_| self.ferries(id))?;
        let Place::Carried(by) = goods.place else {
            return None;
        };
        self.unit(by)
            .filter(|u| u.side != Side::Enemy)
            .map(Unit::pos)
    }

    /// Whether this one still has no quarrel with the squad.
    pub fn minds_its_business(&self, id: UnitId) -> bool {
        self.goods.is_some_and(|g| !g.roused) && self.ferries(id)
    }

    /// With the crate off the map, there is nothing to stay for.
    pub(super) fn shipped_out(&self, id: UnitId) -> bool {
        self.goods.is_some_and(|g| g.at().is_none()) && self.ferries(id)
    }

    /// Whether `unit` can reach the crate from where it stands.
    pub fn beside_goods(&self, grid: &TileGrid, unit: UnitId) -> bool {
        let Some((from, Place::Floor(at))) = self
            .unit(unit)
            .map(Unit::pos)
            .zip(self.goods.map(Goods::place))
        else {
            return false;
        };
        from == at
            || (from.z == at.z
                && in_melee_reach(grid, from, at)
                && grid.rail_to(from, at).is_none())
    }

    pub(super) fn lift_goods(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let side = self.unit(id).ok_or(BattleError::UnknownUnit)?.side;
        self.require_active(id)?;
        self.require_up(id)?;
        let from = self.unit(id).ok_or(BattleError::UnknownUnit)?.pos;
        let left = self
            .ap_of(id)
            .spend(LIFT_AP * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        if side != Side::Squad && !self.ferries(id) {
            return Err(BattleError::Unavailable);
        }
        let mut goods = self
            .goods
            .filter(|g| matches!(g.place, Place::Floor(_)))
            .ok_or(BattleError::Unavailable)?;
        if !self.beside_goods(grid, id) {
            return Err(BattleError::NotAdjacent);
        }
        face_target(&mut self.units, id, from, goods.at);
        goods.place = Place::Carried(id);
        goods.at = from;
        goods.roused |= side == Side::Squad;
        self.goods = Some(goods);
        self.set_watch(id, 0);
        self.set_ap(id, left);
        e.events.push(Event::LiftedGoods { unit: id, at: from });
        Ok(())
    }

    pub(super) fn lower_goods(
        &mut self,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let (at, left) = self.terrain_actor(id, LIFT_AP * UNITS_PER_AP)?;
        if !self.has_goods(id) {
            return Err(BattleError::Unavailable);
        }
        self.set_ap(id, left);
        self.leave_goods(at, e);
        Ok(())
    }

    fn leave_goods(&mut self, at: GridPos, e: &mut ActionEffects) {
        if let Some(goods) = &mut self.goods {
            goods.place = Place::Floor(at);
            goods.at = at;
            e.events.push(Event::LeftGoods { at });
        }
    }

    /// A Ferryman reaches an exit with the crate.
    pub(super) fn ship_goods(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_up(id)?;
        let at = self.unit(id).ok_or(BattleError::UnknownUnit)?.pos;
        if !grid.is_exit(at) {
            return Err(BattleError::Unavailable);
        }
        self.take_goods_out(id, Place::Shipped);
        self.leave(id);
        e.events.push(Event::ShippedGoods { unit: id });
        Ok(())
    }

    /// Whoever leaves the map takes what they hold with them.
    pub(super) fn take_goods_out(&mut self, id: UnitId, place: Place) {
        if self.has_goods(id)
            && let Some(goods) = &mut self.goods
        {
            goods.place = place;
        }
    }

    /// How the Ferrymen stand before `command`, to tell afterwards whether it started a
    /// fight.
    pub(super) fn ferry_state(&self, command: Command) -> Option<Before> {
        self.goods?;
        let threatened = match command {
            Command::Attack { target, .. }
            | Command::Subdue { target, .. }
            | Command::Shoot { target, .. }
            | Command::QuickShot { target, .. }
            | Command::AimedShot { target, .. }
            | Command::SidearmShot { target, .. }
            | Command::LegacyShoot { target, .. } => self.ferries(target),
            Command::Shove { at, .. } | Command::Judo { at, .. } => {
                self.occupant(at).is_some_and(|u| self.ferries(u.id))
            }
            _ => false,
        };
        let (points, up) = self.ferry_strength();
        Some(Before {
            threatened,
            points,
            up,
        })
    }

    /// Hit points and armour left on the Ferrymen, and how many can still act.
    fn ferry_strength(&self) -> (u32, usize) {
        let men = || self.units().filter(|u| self.ferries(u.id));
        let points = men().map(|u| u32::from(u.hp) + u32::from(u.armour)).sum();
        (points, men().filter(|u| u.down.is_none()).count())
    }

    /// Keep the crate with whoever has it, let it fall with them, and notice a quarrel.
    /// `actor` is whose turn it was.
    pub(super) fn settle_goods(
        &mut self,
        grid: &TileGrid,
        actor: Option<UnitId>,
        before: Option<Before>,
        e: &mut ActionEffects,
    ) {
        let Some(mut goods) = self.goods else { return };
        let ours = |id: UnitId| self.unit(id).is_some_and(|u| u.side == Side::Squad);
        let shot_at = (e.events.iter())
            .any(|event| matches!(event, Event::Reaction { unit, .. } if ours(*unit)));
        let (points, up) = self.ferry_strength();
        let hurt = before.is_some_and(|b| points < b.points || up < b.up);
        let threatened = before.is_some_and(|b| b.threatened);
        let mine = actor.is_some_and(ours);
        let dazzled = (e.events.iter())
            .any(|event| matches!(event, Event::Dazzled { unit } if self.ferries(*unit)));
        goods.roused |= (mine && (threatened || dazzled)) || (hurt && (mine || shot_at));
        if let Place::Carried(id) = goods.place {
            let fell = e.events.contains(&Event::KnockedDown { unit: id });
            let holder = self.unit(id);
            if let Some(u) = holder {
                goods.at = u.pos;
            }
            let lost = holder.is_none_or(|u| u.down.is_some())
                || fell
                || self.is_knocked_down(id)
                || self.has_status(id, Status::Prone);
            self.goods = Some(goods);
            if lost {
                self.leave_goods(goods.at, e);
            }
        } else {
            self.goods = Some(goods);
        }
        // It falls with the floor it stands on.
        if let Some(goods) = &mut self.goods
            && matches!(goods.place, Place::Floor(_))
        {
            while goods.at.z > 0 && grid.get(goods.at).is_none() {
                goods.at.z -= 1;
            }
            goods.place = Place::Floor(goods.at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy_ai::plan_turn,
        grid::{Material, TileGridBuilder},
        objectives::Task,
        prototype_map::part,
        ranged::PISTOL,
    };

    const RUNNER: UnitId = UnitId(10);
    const GUNMAN: UnitId = UnitId(11);
    const AGENT: UnitId = UnitId(1);

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    const DOOR: GridPos = GridPos { x: 0, y: 0, z: 0 };

    /// An open hall with a door in one corner, two Ferrymen, a crate two steps from the
    /// first of them, and an agent.
    fn hall(agent: GridPos) -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(24, 7, 1);
        for x in 0..24 {
            for y in 0..7 {
                map.place(at(x, y), part(PartKind::Floor, Material::Metal, None, 9));
            }
        }
        map.exit(DOOR);
        let grid = map.build();
        let mut b = Battle::new(vec![
            Unit::new(AGENT, Side::Squad, agent, 20, 1).with_weapon(PISTOL),
            Unit::new(RUNNER, Side::Enemy, at(6, 3), 8, 20),
            Unit::new(GUNMAN, Side::Enemy, at(6, 5), 8, 9).with_weapon(PISTOL),
        ])
        .with_crew(Crew::Ferrymen);
        b.set_objective(&grid, Task::Combat, None);
        b.enable_extraction(&grid, None);
        b.goods = Some(Goods {
            place: Place::Floor(at(8, 3)),
            at: at(8, 3),
            roused: false,
        });
        (b, grid)
    }

    fn send(b: &mut Battle, g: &mut TileGrid, order: Command) -> Vec<Event> {
        b.apply_recording_effects(g, order, AttackRoll::Hit, |_, _, _, _, _| {
            AttackRoll::Miss { cover: None }
        })
        .unwrap()
        .events
    }

    /// Play until `done`, with the agent standing still.
    fn wait(b: &mut Battle, g: &mut TileGrid, done: impl Fn(&Battle) -> bool) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..60 {
            if done(b) || b.outcome().is_some() {
                return events;
            }
            let orders = if b.active() == Some(AGENT) {
                vec![Command::EndTurn]
            } else {
                plan_turn(g, b)
            };
            for order in orders {
                events.extend(send(b, g, order));
            }
        }
        panic!("it never happened: {:?}", b.goods());
    }

    fn agents_turn(b: &mut Battle, g: &mut TileGrid) {
        wait(b, g, |b| b.active() == Some(AGENT));
    }

    #[test]
    fn left_alone_they_take_the_crate_and_go_without_a_shot() {
        // In plain sight, and out of the way.
        let (mut b, mut g) = hall(at(16, 3));
        let events = wait(&mut b, &mut g, |b| b.living(Side::Enemy) == 0);
        assert_eq!(b.goods().unwrap().place(), Place::Shipped);
        assert!(events.contains(&Event::ShippedGoods { unit: RUNNER }));
        assert!(events.contains(&Event::WalkedOut { unit: GUNMAN }));
        assert_eq!(b.unit(AGENT).unwrap().hp(), 20);
        agents_turn(&mut b, &mut g);
        send(&mut b, &mut g, Command::Secure { unit: AGENT });
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
        assert!(!b.goods_secured());
    }

    #[test]
    fn they_fight_whoever_is_in_the_way_or_starts_it() {
        let shoots = |b: &Battle, g: &TileGrid| {
            let mut b = b.clone();
            let mut g = g.clone();
            wait(&mut b, &mut g, |b| b.active() == Some(GUNMAN));
            plan_turn(&g, &b)
                .iter()
                .any(|c| matches!(c, Command::Shoot { .. }))
        };
        let (b, g) = hall(at(12, 5));
        assert!(!shoots(&b, &g));
        let (near, g) = hall(at(6 + ELBOW_ROOM, 5));
        assert!(shoots(&near, &g));

        // A shot rouses them, even one that misses.
        let (mut b, mut g) = hall(at(12, 5));
        b.goods = None;
        assert!(shoots(&b, &g), "without a crate they fight like anyone");
        let (mut b2, _) = hall(at(12, 5));
        agents_turn(&mut b2, &mut g);
        assert!(b2.minds_its_business(GUNMAN));
        let shot = Command::Shoot {
            unit: AGENT,
            target: GUNMAN,
        };
        b2.apply_recording_effects(
            &mut g,
            shot,
            AttackRoll::Miss { cover: None },
            |_, _, _, _, _| AttackRoll::Miss { cover: None },
        )
        .unwrap();
        assert!(!b2.minds_its_business(GUNMAN));
    }

    #[test]
    fn a_flash_rouses_them_and_a_decoy_does_not() {
        use crate::equipment::{Belt, Item, Loadout, Pouch};
        for (item, calm) in [(Belt::FlashCanister, false), (Belt::DecoySpeaker, true)] {
            let (mut b, mut g) = hall(at(12, 5));
            agents_turn(&mut b, &mut g);
            let kit = Loadout::default().with(Item::Belt(Pouch::First, item));
            b.units[0].0 = b.units[0].0.clone().with_loadout(kit);
            let spot = b.unit(GUNMAN).unwrap().pos();
            let toss = Command::Toss {
                unit: AGENT,
                at: spot,
                item,
            };
            send(&mut b, &mut g, toss);
            assert_eq!(b.minds_its_business(GUNMAN), calm, "{item:?}");
        }
    }

    #[test]
    fn an_agent_can_take_it_first_and_they_come_after_it() {
        let (mut b, mut g) = hall(at(9, 3));
        // The Ferrymen are held up elsewhere.
        for (unit, _) in &mut b.units {
            if unit.side == Side::Enemy {
                unit.pos.x = if unit.id == RUNNER { 22 } else { 23 };
                unit.pos.y = 6;
            }
        }
        agents_turn(&mut b, &mut g);
        let lift = Command::LiftGoods { unit: AGENT };
        let before = b.ap_units(AGENT);
        assert!(send(&mut b, &mut g, lift).contains(&Event::LiftedGoods {
            unit: AGENT,
            at: b.unit(AGENT).unwrap().pos(),
        }));
        assert_eq!(before - b.ap_units(AGENT), LIFT_AP * UNITS_PER_AP);
        assert!(!b.minds_its_business(GUNMAN));
        assert_eq!(b.robbed_by(GUNMAN), Some(b.unit(AGENT).unwrap().pos()));
        assert_eq!(b.fetching(RUNNER), None);
        // Both hands are full, but it does not slow anyone down.
        let shot = Command::Shoot {
            unit: AGENT,
            target: GUNMAN,
        };
        assert_eq!(b.check(&g, shot), Err(BattleError::HandsFull));
        let cost = b.movement_cost(&g, AGENT, at(9, 3), at(8, 3));
        assert_eq!(cost, Some(STRAIGHT_STEP_UNITS));
        let mut down = b.clone();
        send(&mut down, &mut g, Command::LowerGoods { unit: AGENT });
        assert_eq!(down.goods().unwrap().place(), Place::Floor(at(9, 3)));

        // Out of the door with it.
        b.units[0].0.pos = at(1, 0);
        send(
            &mut b,
            &mut g,
            Command::Move {
                unit: AGENT,
                to: DOOR,
            },
        );
        assert_eq!(b.goods().unwrap().at(), Some(DOOR));
        send(&mut b, &mut g, Command::Extract { unit: AGENT });
        assert_eq!(b.goods().unwrap().place(), Place::Secured);
        assert!(b.goods_secured());
        assert!(b.walking_out(GUNMAN), "nothing left to stay for");
    }

    #[test]
    fn whoever_goes_down_with_it_leaves_it_there() {
        let (b, mut g) = hall(at(16, 3));
        let mut b = b;
        wait(&mut b, &mut g, |b| b.has_goods(RUNNER));
        let from = b.unit(RUNNER).unwrap().pos();
        for kill in [true, false] {
            let mut b = b.clone();
            let mut e = ActionEffects::default();
            if kill {
                b.remove(RUNNER, &mut e);
            } else {
                b.topple(&mut e, RUNNER);
            }
            b.settle_goods(&g, None, None, &mut e);
            assert_eq!(b.goods().unwrap().place(), Place::Floor(from));
            assert!(e.events.contains(&Event::LeftGoods { at: from }));
            // The other one takes over, gun or no gun.
            assert_eq!(b.fetching(GUNMAN).is_some(), kill);
        }
    }

    #[test]
    fn beating_them_all_leaves_the_crate_with_the_bureau() {
        let (mut b, mut g) = hall(at(16, 3));
        for id in [RUNNER, GUNMAN] {
            b.remove(id, &mut ActionEffects::default());
        }
        agents_turn(&mut b, &mut g);
        assert!(!b.goods_secured(), "not until somebody takes charge of it");
        send(&mut b, &mut g, Command::Secure { unit: AGENT });
        assert!(b.goods_secured());
    }

    #[test]
    fn only_ferrymen_bring_a_crate_and_it_is_a_fair_race() {
        let (mut b, g) = hall(at(22, 3));
        b.goods = None;
        b.place_goods(&g);
        let place = b.goods().unwrap().at().unwrap();
        let walk = |from| crate::path::reachable(&g, from, u32::MAX, |_| false)[&place];
        assert!(walk(at(22, 3)).abs_diff(walk(at(6, 3))) <= 4, "{place:?}");
        assert!(walk(at(6, 3)) >= FAIR_WALK);
        for crew in Crew::ALL.into_iter().filter(|&c| c != Crew::Ferrymen) {
            let mut b = b.clone().with_crew(crew);
            b.goods = None;
            b.place_goods(&g);
            assert_eq!(b.goods(), None, "{crew:?}");
        }
    }
}
