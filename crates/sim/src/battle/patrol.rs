//! Equip the people on a section's patrol, and turn the ones the sleeper already has
//! (ADR 0021, 0022).
use super::*;
use crate::crews::Crew;
use crate::equipment::Armour;
use crate::issue::{Gifts, Grade, Issue, Kit};
use crate::pressure::Conditions;
use crate::projects::Project;
use crate::ranged::{MARKSMAN_RIFLE, PISTOL};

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

    /// Points this unit loses with any gun. The sleeper cannot aim a body (ADR 0021).
    pub fn aim_penalty(&self) -> u8 {
        if self.kind == UnitKind::Window {
            crate::windows::WINDOW_AIM_PENALTY
        } else {
            0
        }
    }
}

impl Battle {
    /// The gang or private force on this patrol. Unlike its employer, anyone can see it.
    pub fn crew(&self) -> Option<Crew> {
        self.crew
    }

    /// The same battle with its patrol sent by `crew`, for staged scenes and tests.
    pub fn with_crew(mut self, crew: Crew) -> Self {
        self.crew = Some(crew);
        self
    }

    pub(crate) fn name_patrol(&mut self, crew: Option<Crew>) {
        self.crew = crew;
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
        let mut people: Vec<&mut Unit> = self
            .units
            .iter_mut()
            .map(|(unit, _)| unit)
            .filter(|u| u.side == Side::Enemy && u.kind == UnitKind::Standard)
            .collect();
        people.sort_unstable_by_key(|u| std::cmp::Reverse(u.id));
        for (i, unit) in people.into_iter().enumerate() {
            let person = unit.clone();
            *unit = match kit {
                Some((kit, grade)) if i < ARMED_PATROL => person.with_kit(kit, grade),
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
        let mut people: Vec<&mut Unit> = self
            .units
            .iter_mut()
            .map(|(unit, _)| unit)
            .filter(|u| u.side == Side::Enemy && u.kind == UnitKind::Standard)
            .collect();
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
}
