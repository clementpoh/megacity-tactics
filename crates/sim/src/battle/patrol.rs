//! Equip the people on a section's patrol, and turn the ones the sleeper already has
//! (ADR 0021, 0022).
use super::*;
use crate::crews::Crew;
use crate::equipment::Armour;
use crate::issue::{Gifts, Grade, Issue, Kit};
use crate::pressure::Conditions;
use crate::projects::Project;
use crate::ranged::{MARKSMAN_RIFLE, PISTOL};

/// How far from the thing it guards a post can be, in quarter-points of walking.
const POST_SEARCH: u32 = 24;

impl Unit {
    /// An enemy's own equipment. Agents carry a `Loadout` instead.
    pub fn with_kit(mut self, kit: Kit, grade: Grade) -> Self {
        self.weapon = Some(kit.weapon());
        self.drilled = kit == Kit::Drilled;
        self.dressed(kit.armour(grade))
    }

    /// Better equipped than its employer could manage alone, thanks to the Bureau (ADR 0016).
    fn taught(mut self, gifts: Gifts) -> Self {
        if gifts.has(Project::GunPattern) {
            self.weapon = Some(MARKSMAN_RIFLE);
        }
        self.drilled |= gifts.has(Project::Training);
        match gifts.suit() {
            Some(suit) if suit.points() > self.armour => self.dressed(suit),
            _ => self,
        }
    }

    fn dressed(mut self, armour: Armour) -> Self {
        self.worn = armour;
        self.armour = armour.points();
        self.heavy_armour = armour.is_heavy();
        self
    }

    /// Trained to hold a lane on Guard. A turned Window keeps the gun and loses the habit.
    pub fn is_drilled(&self) -> bool {
        self.drilled && self.kind == UnitKind::Standard
    }

    /// Points this unit loses with any gun. The sleeper cannot aim a body (ADR 0021), and a
    /// riot shield is in the way.
    pub fn aim_penalty(&self) -> u8 {
        if self.kind == UnitKind::Window {
            crate::windows::WINDOW_AIM_PENALTY
        } else if self.has_shield() {
            crate::equipment::SHIELD_AIM
        } else {
            0
        }
    }
}

/// The human members of the patrol.
fn people(units: &mut [(Unit, Ap)]) -> Vec<&mut Unit> {
    units
        .iter_mut()
        .map(|(unit, _)| unit)
        .filter(|u| u.side == Side::Enemy && u.kind == UnitKind::Standard)
        .collect()
}

impl Battle {
    /// The gang or private force on this patrol. Unlike its employer, anyone can see it.
    pub fn crew(&self) -> Option<Crew> {
        self.crew
    }

    /// The same battle with its patrol sent by `crew`, for staged scenes and tests.
    pub fn with_crew(mut self, crew: Crew) -> Self {
        self.crew = Some(crew);
        self.posts = self.stations().collect();
        self
    }

    /// Call it once everyone on the patrol is in place, turned members included.
    pub(crate) fn name_patrol(&mut self, grid: &TileGrid, crew: Option<Crew>) {
        self.crew = crew;
        self.posts = self.stations().collect();
        if !crew.is_some_and(Crew::holds_ground) {
            return;
        }
        use crate::objectives::Task;
        // One of them keeps whatever the squad came for. A fight or an evacuation has no such
        // place. More than one there made these the hardest missions by far.
        let kept = match self.objective.task() {
            Task::Combat | Task::Evacuation => return,
            Task::Rescue | Task::Investigation | Task::Containment | Task::Infiltration => {
                self.objective.markers(self)
            }
        };
        let Some(&at) = kept.first() else { return };
        let near = crate::path::reachable(grid, at, POST_SEARCH, |_| false);
        let spare = near.into_keys().filter(|p| {
            p.z == at.z
                && !kept.contains(p)
                && !grid.is_exit(*p)
                && grid.surface(*p).is_none()
                && crate::path::is_standable(grid, *p)
        });
        // Two steps off, so that nobody blocks the thing itself.
        let gap = |p: &GridPos| (p.x.abs_diff(at.x) + p.y.abs_diff(at.y)).abs_diff(2);
        // The last person on a patrol is the one with the gun.
        if let Some(p) = spare.min_by_key(|p| (gap(p), *p))
            && let Some(mut last) = self.posts.last_entry()
        {
            last.insert(p);
        }
    }

    fn stations(&self) -> impl Iterator<Item = (UnitId, GridPos)> {
        self.units()
            .filter(|u| u.side == Side::Enemy && u.kind == UnitKind::Standard)
            .map(|u| (u.id, u.pos))
    }

    /// Where this unit stands guard, if its group holds a place instead of hunting. Nobody
    /// does on a raid, because they came to take something away.
    pub fn guard_post(&self, id: UnitId) -> Option<GridPos> {
        let holds = self.crew.is_some_and(Crew::holds_ground) && self.raid.is_none();
        let standard = |u: &Unit| u.side == Side::Enemy && u.kind == UnitKind::Standard;
        self.posts
            .get(&id)
            .copied()
            .filter(|_| holds && self.unit(id).is_some_and(standard))
    }

    /// Whether this unit has had enough. Hired guards leave once at least half of the people
    /// who came are dead, out or already gone (ADR 0053). Ferrymen leave after their crate.
    pub fn walking_out(&self, id: UnitId) -> bool {
        if self.shipped_out(id) {
            return true;
        }
        let up = |id: &&UnitId| self.unit(**id).is_some_and(|u| u.down.is_none());
        self.guard_post(id).is_some()
            && self.posts.len() > 1
            && self.posts.keys().filter(up).count() * 2 <= self.posts.len()
    }

    pub(super) fn walk_out(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_up(id)?;
        let unit = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if !self.walking_out(id) || !grid.is_exit(unit.pos) {
            return Err(BattleError::Unavailable);
        }
        self.leave(id);
        e.events.push(Event::WalkedOut { unit: id });
        Ok(())
    }

    /// Off the map alive. Nobody saw anyone die.
    pub(super) fn leave(&mut self, id: UnitId) {
        self.units.retain(|(u, _)| u.id != id);
        self.round.remove(id);
        self.leads.remove(&id);
        self.walked_out.push(id);
    }

    /// Who hired the patrol and how well it is equipped. The player is not told who.
    pub fn issue(&self) -> Option<Issue> {
        self.issue
    }

    /// Give the last person on patrol a gun, and dress the rest once the employer pays for
    /// it. A creature never carries one, and the first patrol member can be replaced by one.
    /// Without an issue it is one pistol.
    pub(crate) fn arm_patrol(&mut self, issue: Option<Issue>) {
        self.issue = issue;
        let kit = issue.and_then(|i| Some((i.kit()?, i.grade)));
        let gifts = issue.map(|i| i.gifts).unwrap_or_default();
        let mut people = people(&mut self.units);
        people.sort_unstable_by_key(|u| std::cmp::Reverse(u.id));
        for (i, unit) in people.into_iter().enumerate() {
            let person = unit.clone();
            *unit = match kit {
                Some((kit, grade)) if i < ARMED_PATROL => {
                    let person = person.with_kit(kit, grade);
                    match issue.and_then(|i| i.signature?.gun()) {
                        Some(gun) => person.with_weapon(gun),
                        None => person,
                    }
                }
                Some((kit, Grade::Full)) => person.dressed(kit.armour(Grade::Full)),
                None if i < ARMED_PATROL => person.with_weapon(PISTOL),
                _ => person,
            };
            if i < ARMED_PATROL {
                *unit = unit.clone().taught(gifts);
            }
        }
    }

    /// Residents with pistols of their own, and patrol members who turned before the squad
    /// came. Both keep what they carry.
    pub(crate) fn field_turned(
        &mut self,
        grid: &TileGrid,
        issue: Issue,
        conditions: Conditions,
        seed: u64,
    ) {
        self.crowd
            .arm_residents(issue.grade.armed_residents(), seed);
        let turned = issue.grade.turned(conditions);
        if turned == 0 {
            return;
        }
        let mut people = people(&mut self.units);
        // The seed picks who, so the one with the gun is sometimes among them.
        let Some(first) = seed
            .checked_rem(people.len() as u64)
            .and_then(|n| usize::try_from(n).ok())
        else {
            return;
        };
        people.rotate_left(first);
        for unit in people.into_iter().take(turned) {
            unit.kind = UnitKind::Window;
            unit.hp = crate::windows::WINDOW_HP;
            unit.initiative = crate::windows::WINDOW_INITIATIVE;
            unit.facing = crate::fog::Facing::All;
        }
        self.round = Round::new(self.units().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
        self.notice_horrors(grid);
        self.observe(grid);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        civilians::Noise, enemy_ai::plan_turn, fog::Facing, grid::TileGridBuilder,
        prototype_map::part,
    };

    const GUNMAN: UnitId = UnitId(1);

    /// Someone breaks something round the corner to the south of a patrol facing east.
    fn alerted(gunman: Unit) -> Vec<Command> {
        let at = |x, y| GridPos { x, y, z: 0 };
        let mut map = TileGridBuilder::new(9, 9, 1);
        for x in 0..9 {
            for y in 0..9 {
                let kind = if y == 4 && x < 8 {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                map.place(at(x, y), part(kind, crate::grid::Material::Metal, None, 9));
            }
        }
        let grid = map.build();
        let mut b = Battle::new(vec![
            gunman,
            Unit::new(UnitId(2), Side::Squad, at(2, 7), 10, 5),
        ]);
        b.pressure = Some(Conditions::default());
        b.hear(&[Act {
            at: at(2, 7),
            noise: Noise::Gunfire,
            seen: vec![],
        }]);
        assert!(b.lead(GUNMAN).is_some());
        plan_turn(&grid, &b)
    }

    #[test]
    fn a_drilled_gunman_holds_its_lane_when_it_only_hears_the_squad() {
        let post = GridPos { x: 2, y: 2, z: 0 };
        let person = Unit::with_facing(GUNMAN, Side::Enemy, post, 8, 9, Facing::East);
        let orders = alerted(person.clone().with_kit(Kit::Drilled, Grade::House));
        assert_eq!(orders.last(), Some(&Command::Watch { unit: GUNMAN }));
        assert!(
            orders
                .iter()
                .all(|c| matches!(c, Command::Turn { .. } | Command::Watch { .. })),
            "{orders:?}"
        );
        let orders = alerted(person.with_kit(Kit::LongGun, Grade::House));
        assert!(matches!(orders[0], Command::Move { .. }), "{orders:?}");
    }

    #[test]
    fn a_sealed_patrol_keeps_its_feet_in_live_water() {
        let at = GridPos { x: 1, y: 1, z: 0 };
        for (sealed, falls) in [(false, true), (true, false)] {
            let mut map = TileGridBuilder::new(4, 4, 1);
            for x in 0..4 {
                for y in 0..4 {
                    let p = GridPos { x, y, z: 0 };
                    map.place(
                        p,
                        part(PartKind::Floor, crate::grid::Material::Metal, None, 9),
                    );
                }
            }
            let mut grid = map.build();
            grid.hit(at, crate::grid::Element::Water);
            grid.hit(at, crate::grid::Element::Electricity);
            let person = Unit::new(GUNMAN, Side::Enemy, at, 8, 9);
            let person = if sealed {
                person.with_kit(Kit::Sealed, Grade::House)
            } else {
                person
            };
            assert_eq!(
                person.floor_status(&grid) == Some(Status::KnockedDown),
                falls
            );
        }
    }

    const POST: GridPos = GridPos { x: 8, y: 4, z: 0 };

    /// Three guards in a hall with an exit in each corner, and an agent who can see them.
    fn hall(agent: GridPos) -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(20, 9, 1);
        for x in 0..20 {
            for y in 0..9 {
                let at = GridPos { x, y, z: 0 };
                map.place(
                    at,
                    part(PartKind::Floor, crate::grid::Material::Metal, None, 9),
                );
            }
        }
        for (x, y) in [(0, 0), (19, 8)] {
            map.exit(GridPos { x, y, z: 0 });
        }
        let guard = |id, y, initiative| {
            let at = GridPos { y, ..POST };
            Unit::with_facing(UnitId(id), Side::Enemy, at, 8, initiative, Facing::West)
        };
        let mut b = Battle::new(vec![
            guard(1, 4, 20),
            guard(2, 2, 3),
            guard(3, 6, 2),
            Unit::with_facing(UnitId(9), Side::Squad, agent, 10, 1, Facing::East),
        ])
        .with_crew(Crew::QuietHours);
        b.pressure = Some(Conditions::default());
        (b, map.build())
    }

    fn ends_at(orders: &[Command], start: GridPos) -> GridPos {
        let moves = orders.iter().rev().find_map(|c| match c {
            Command::Move { to, .. } => Some(*to),
            _ => None,
        });
        moves.unwrap_or(start)
    }

    #[test]
    fn a_hired_guard_goes_for_whoever_comes_close_and_never_follows() {
        let apart = |p: GridPos| p.x.abs_diff(POST.x) + p.y.abs_diff(POST.y);
        let far = GridPos { x: 1, y: 4, z: 0 };
        let (b, grid) = hall(far);
        assert!(apart(ends_at(&plan_turn(&grid, &b), POST)) <= crate::enemy_ai::ROOM);
        // Any other group walks at them.
        let other = b.clone().with_crew(Crew::Tallymen);
        assert!(apart(ends_at(&plan_turn(&grid, &other), POST)) > crate::enemy_ai::ROOM);

        let (b, grid) = hall(GridPos { x: 5, y: 4, z: 0 });
        let orders = plan_turn(&grid, &b);
        assert!(
            orders.iter().any(|c| matches!(c, Command::Attack { .. })),
            "{orders:?}"
        );
    }

    #[test]
    fn a_hired_guard_with_one_shot_keeps_it_for_guard() {
        let (mut b, grid) = hall(GridPos { x: 3, y: 4, z: 0 });
        b.units[0].0 = b.units[0].0.clone().with_weapon(PISTOL);
        let orders = plan_turn(&grid, &b);
        assert!(
            orders.contains(&Command::Watch { unit: GUNMAN }),
            "{orders:?}"
        );
    }

    #[test]
    fn the_last_guard_keeps_whatever_the_squad_came_for() {
        use crate::objectives::Task;
        for (task, keeps) in [(Task::Containment, true), (Task::Combat, false)] {
            let (mut b, grid) = hall(GridPos { x: 1, y: 4, z: 0 });
            b.set_objective(&grid, task, None);
            b.name_patrol(&grid, Some(Crew::QuietHours));
            let post = b.guard_post(UnitId(3)).unwrap();
            let own = b.unit(UnitId(3)).unwrap().pos;
            assert_eq!(b.guard_post(GUNMAN), Some(POST), "{task:?}");
            assert_eq!(post != own, keeps, "{task:?}");
            if let Some(at) = b.objective().markers(&b).first().filter(|_| keeps) {
                assert_eq!(post.x.abs_diff(at.x) + post.y.abs_diff(at.y), 2);
            }
        }
    }

    #[test]
    fn hired_guards_walk_out_once_half_are_down_and_nobody_mourns_them() {
        let (mut b, mut grid) = hall(GridPos { x: 1, y: 1, z: 0 });
        let leave = Command::Extract { unit: GUNMAN };
        b.units.retain(|(u, _)| u.id != UnitId(2));
        assert!(!b.walking_out(GUNMAN), "one of three is not enough");
        assert!(b.check(&grid, leave).is_err());
        // Out cold counts as well as dead.
        b.units[1].0.down = Some(crate::soldiers::Down::Unconscious(9));
        assert!(b.walking_out(GUNMAN));
        assert!(b.check(&grid, leave).is_err(), "not at an exit yet");
        assert!(!b.clone().with_crew(Crew::Tallymen).walking_out(GUNMAN));

        let mut events = Vec::new();
        let mut trail = vec![POST];
        for _ in 0..40 {
            if b.unit(GUNMAN).is_none() {
                break;
            }
            let orders = if b.active() == Some(GUNMAN) {
                plan_turn(&grid, &b)
            } else {
                vec![Command::EndTurn]
            };
            for order in orders {
                assert!(!matches!(order, Command::Attack { .. }));
                if let Command::Move { to, .. } = order {
                    trail.push(to);
                }
                let effects = b
                    .apply_recording_effects(&mut grid, order, AttackRoll::Hit, |_, _, _, _, _| {
                        AttackRoll::Hit
                    })
                    .unwrap();
                events.extend(effects.events);
                if b.unit(GUNMAN).is_none() {
                    assert!(effects.acts.iter().all(|a| a.seen.is_empty()));
                }
            }
        }
        // The nearer exit is beside the agent.
        assert_eq!(trail.last(), Some(&GridPos { x: 19, y: 8, z: 0 }));
        assert!(events.contains(&Event::WalkedOut { unit: GUNMAN }));
        assert!(!events.contains(&Event::Killed { unit: GUNMAN }));
        assert!(b.fallen().iter().all(|u| u.id != GUNMAN));
        assert_eq!(b.living(Side::Enemy), 0);
    }
}
