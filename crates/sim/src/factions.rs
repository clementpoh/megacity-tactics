//! Unanswered cases draw outside interest on the daily clock.
use crate::{
    grid::FactionId,
    objectives::Task,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    sites::*,
};
use std::collections::BTreeMap;

/// A reserved team honours its own obligations but declines discretionary help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cooperation {
    Open,
    Reserved,
}

impl Cooperation {
    pub fn from_standing(standing: i32) -> Self {
        if standing <= crate::city::HOSTILE {
            Self::Reserved
        } else {
            Self::Open
        }
    }
}

pub const TEAMS: [FactionId; 9] = [
    SENATE,
    POWER_UTILITY,
    RESERVE,
    WATER_MONOPOLY,
    BIOTECH_HOUSE,
    PAX,
    PANORAMA,
    SKYWARD,
    CAISSON,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deployment {
    pub faction: FactionId,
    pub host: FactionId,
    pub location: Location,
    pub relation: i8,
}
pub fn assignment(f: FactionId) -> &'static str {
    match f {
        SENATE => "inspectors reviewing the response",
        POWER_UTILITY => "engineers checking the grid",
        RESERVE => "auditors assessing claims",
        WATER_MONOPOLY => "bailiffs inspecting supply",
        BIOTECH_HOUSE => "medics collecting samples",
        PAX => "marshals establishing a cordon",
        PANORAMA => "correspondents interviewing witnesses",
        SKYWARD => "volunteers recruiting residents",
        CAISSON => "stewards escorting workers",
        _ => "local staff",
    }
}
fn interest(f: FactionId) -> Task {
    match f {
        SENATE | RESERVE => Task::Investigation,
        POWER_UTILITY | WATER_MONOPOLY => Task::Containment,
        BIOTECH_HOUSE => Task::Rescue,
        PAX => Task::Combat,
        PANORAMA => Task::Infiltration,
        _ => Task::Evacuation,
    }
}
fn pair(a: FactionId, b: FactionId) -> (FactionId, FactionId) {
    (a.min(b), a.max(b))
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Politics {
    ties: BTreeMap<(FactionId, FactionId), i8>,
    available: BTreeMap<FactionId, u64>,
}
impl Politics {
    pub fn relation(&self, a: FactionId, b: FactionId) -> i8 {
        self.ties.get(&pair(a, b)).copied().unwrap_or(0)
    }
    // Teams choose cases by remit and proximity. Only one crew per faction,
    // one outside team per case. A crew needs a day to return to base.
    pub fn respond(
        &mut self,
        day: u64,
        location: Location,
        host: FactionId,
        task: Task,
        tiered_policing: bool,
        public_attention: bool,
    ) -> Option<Deployment> {
        let faction = TEAMS
            .into_iter()
            .filter(|&f| f != host && self.available.get(&f).copied().unwrap_or(0) <= day)
            .max_by_key(|&f| {
                let local = Building::LANDMARKS
                    .iter()
                    .any(|b| b.owner(host) == f && b.district() == location.building().district());
                let publicity = public_attention && matches!(f, PANORAMA | PAX);
                let cover = if tiered_policing && f == PAX {
                    location.area().protection().priority()
                } else {
                    0
                };
                let score = cover
                    + 8 * i16::from(interest(f) == task)
                    + 4 * i16::from(local)
                    + 7 * i16::from(publicity)
                    + i16::from(self.relation(f, host));
                (score, (day + u64::from(f.0)) % 10)
            })?;
        self.available.insert(faction, day.saturating_add(2));
        let change = if matches!(faction, PANORAMA | RESERVE | SKYWARD) {
            -1
        } else {
            1
        };
        let tie = self.ties.entry(pair(faction, host)).or_default();
        *tie = (*tie + change).clamp(-4, 4);
        Some(Deployment {
            faction,
            host,
            location,
            relation: *tie,
        })
    }
}

use crate::{
    civilians::{Affiliation, Awareness, CivilianId, Crowd, Movement, Role, noise_distance},
    grid::{Fixture, GridPos, PartKind, Surface, TileGrid},
};
pub(crate) const ARRIVAL: [GridPos; 2] =
    [GridPos { x: 1, y: 8, z: 0 }, GridPos { x: 1, y: 10, z: 0 }];
pub(crate) const CREW: [CivilianId; 2] = [CivilianId(90), CivilianId(91)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Assigned,
    Supporting,
    Investigating,
    Assisted,
    Opened,
    Filed,
    StoodDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldTeam {
    pub faction: FactionId,
    pub progress: Progress,
}
enum Job {
    Guide(CivilianId),
    Release(GridPos),
    Observe,
    Watch,
}

impl FieldTeam {
    pub fn status(self) -> &'static str {
        use Progress::*;
        match self.progress {
            Assigned => assignment(self.faction),
            Supporting => "helping with the evacuation",
            Investigating => "checking a damage claim",
            Assisted => "escorted a civilian",
            Opened => "opened the east shutter",
            Filed => "filed a field report",
            StoodDown => "off duty",
        }
    }
    pub(crate) fn acknowledge_order(&mut self) {
        if self.progress == Progress::Assigned
            && matches!(
                self.faction,
                SENATE | PAX | SKYWARD | BIOTECH_HOUSE | CAISSON
            )
        {
            self.progress = Progress::Supporting;
        }
    }
    pub fn is_pax_officer(self, id: CivilianId) -> bool {
        self.faction == PAX && CREW.contains(&id)
    }

    fn on_duty(crowd: &Crowd) -> Option<GridPos> {
        CREW.into_iter()
            .filter_map(|id| crowd.get(id))
            .find(|c| {
                c.down().is_none()
                    && c.movement() == Movement::Staying
                    && c.role() == Role::Bystander
            })
            .map(|c| c.pos())
    }

    /// Read the next escort plan, including historical civilian crews. Callers must check
    /// current visibility before identifying the target to the player.
    pub fn pax_target(self, grid: &TileGrid, battle: &crate::battle::Battle) -> Option<CivilianId> {
        if self.faction != PAX || self.progress != Progress::Supporting {
            return None;
        }
        if let Some(team) = battle.responders().iter().find(|t| t.faction == PAX) {
            return team.target(grid, battle);
        }
        let crowd = battle.crowd();
        let origin = Self::on_duty(crowd)?;
        match self
            .plan(grid, crowd, origin, origin, battle.protection())
            .1
        {
            Job::Guide(id) => Some(id),
            _ => None,
        }
    }

    fn plan(
        self,
        grid: &TileGrid,
        crowd: &Crowd,
        origin: GridPos,
        lead: GridPos,
        cover: Option<crate::policing::Protection>,
    ) -> (GridPos, Job) {
        let nearest = |positions: Vec<GridPos>| {
            positions
                .into_iter()
                .min_by_key(|&p| noise_distance(p, origin))
        };
        let people = || {
            crowd.present().iter().filter(|c| {
                c.down().is_none() && !CREW.contains(&c.id()) && c.role() == Role::Bystander
            })
        };
        if self.progress == Progress::Supporting
            || matches!(self.faction, CAISSON | BIOTECH_HOUSE | SKYWARD)
        {
            let best = people()
                .filter(|c| {
                    (c.movement() == Movement::Staying
                        || (self.faction == BIOTECH_HOUSE
                            && c.is_hurt()
                            && c.movement() == Movement::Fleeing))
                        && c.id() != crate::objectives::STAFF
                        && c.pos().z == origin.z
                })
                .min_by_key(|c| {
                    let priority = match self.faction {
                        CAISSON => matches!(c.affiliation(), Affiliation::Faction(_)),
                        BIOTECH_HOUSE => c.is_hurt(),
                        _ => c.affiliation() == Affiliation::Public,
                    };
                    let listed = self.faction == PAX && cover.is_some_and(|p| p.covers(c.id()));
                    (!listed, !priority, noise_distance(c.pos(), origin), c.id())
                });
            if let Some(c) = best {
                return (c.pos(), Job::Guide(c.id()));
            }
        }
        match self.faction {
            POWER_UTILITY => {
                if let Some((at, door)) =
                    grid.fixtures()
                        .iter()
                        .find_map(|&(at, _)| match grid.fixture(at) {
                            Some(Fixture::Console { door }) if grid.fixture(door).is_some() => {
                                Some((at, door))
                            }
                            _ => None,
                        })
                {
                    return (at, Job::Release(door));
                }
                if let Some(p) = grid.iter().find_map(|(p, c)| c?.embedded.map(|_| p)) {
                    return (p, Job::Observe);
                }
            }
            WATER_MONOPOLY => {
                if let Some(p) = nearest(
                    grid.iter()
                        .filter_map(|(p, _)| (grid.surface(p) == Some(Surface::Water)).then_some(p))
                        .collect(),
                ) {
                    return (p, Job::Observe);
                }
            }
            PANORAMA => {
                if let Some(c) = people().find(|c| c.awareness() == Awareness::Witness) {
                    return (c.pos(), Job::Observe);
                }
            }
            PAX => {
                if let Some(p) = nearest(grid.exits().to_vec()) {
                    return (p, Job::Watch);
                }
            }
            RESERVE | SENATE => {
                if let Some(p) = nearest(
                    grid.iter()
                        .filter_map(|(p, c)| (c?.kind == PartKind::Rubble).then_some(p))
                        .collect(),
                ) {
                    return (p, Job::Observe);
                }
            }
            _ => (),
        }
        (lead, Job::Watch)
    }
    pub(crate) fn act(
        &mut self,
        grid: &mut TileGrid,
        crowd: &mut Crowd,
        units: &[GridPos],
        lead: GridPos,
        cover: Option<crate::policing::Protection>,
    ) {
        use Progress::*;
        if !matches!(self.progress, Assigned | Supporting | Investigating) {
            return;
        }
        let Some(origin) = Self::on_duty(crowd) else {
            self.progress = StoodDown;
            return;
        };
        let (at, job) = self.plan(grid, crowd, origin, lead, cover);
        if matches!(self.faction, RESERVE | SENATE) && matches!(job, Job::Observe) {
            self.progress = Investigating;
        }
        let mut reached = false;
        for id in CREW {
            reached |= crowd.approach(grid, units, id, at);
        }
        if reached {
            match job {
                Job::Guide(id) if crowd.order_evacuation(id).is_ok() => self.progress = Assisted,
                Job::Release(door) if grid.open_door(door) => self.progress = Opened,
                Job::Observe => self.progress = Filed,
                _ => (),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::{
        battle::{Battle, Command, Side, Unit},
        civilians::Civilian,
        turn::UnitId,
    };
    fn cell(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }
    fn scene(f: FactionId) -> (TileGrid, Battle) {
        let site = Building::Senate.locations().next().expect("senate");
        let grid = site.mission(SENATE, 0, 71).grid().clone();
        let mut battle = Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, cell(3, 8), 10, 10),
                Unit::new(UnitId(2), Side::Enemy, cell(22, 22), 10, 1),
            ],
            vec![
                Civilian::new(CivilianId(1), cell(4, 8), Affiliation::Public),
                Civilian::new(CivilianId(2), cell(1, 9), Affiliation::Public),
                Civilian::new(
                    crate::objectives::STAFF,
                    cell(2, 10),
                    Affiliation::Faction(SENATE),
                ),
            ],
        );
        battle.welcome_team(f);
        (grid, battle)
    }
    fn round(g: &mut TileGrid, b: &mut Battle) {
        for _ in 0..2 {
            assert!(b.apply(g, Command::EndTurn).is_ok());
        }
    }
    #[test]
    fn gold_changes_the_bid_without_double_booking_pax() {
        let site = Building::Amarant
            .locations()
            .find(|s| s.area() == Area::Laboratory)
            .unwrap();
        let bid = |p: &mut Politics, tiered| {
            p.respond(1, site, BIOTECH_HOUSE, Task::Evacuation, tiered, false)
                .unwrap()
                .faction
        };
        let mut p = Politics::default();
        assert_ne!(bid(&mut p.clone(), false), PAX);
        assert_eq!(bid(&mut p, true), PAX);
        assert_ne!(bid(&mut p, true), PAX);
        assert_eq!(bid(&mut p.clone(), true), bid(&mut p, false));
    }

    #[test]
    fn pax_prefers_the_listed_occupant_and_falls_back_when_already_leaving() {
        use crate::policing::{Protection, Tier};
        let (mut grid, mut battle) = scene(PAX);
        battle.set_objective(&grid, Task::Evacuation, None);
        let priority = CivilianId(1);
        let nearer = CivilianId(2);
        battle.install_protection(Protection {
            tier: Tier::Silver,
            occupant: Some(priority),
        });
        let team = battle.team().unwrap();
        assert_eq!(team.pax_target(&grid, &battle), Some(priority));
        let mut helped = battle.clone();
        assert!(
            helped
                .apply(
                    &mut grid.clone(),
                    Command::Evacuate {
                        unit: UnitId(1),
                        civilian: priority
                    }
                )
                .is_ok()
        );
        assert_eq!(team.pax_target(&grid, &helped), Some(nearer));
        for _ in 0..4 {
            round(&mut grid, &mut battle);
            if battle.team().unwrap().progress == Progress::Assisted {
                break;
            }
        }
        assert_eq!(
            battle.crowd().get(priority).unwrap().movement(),
            Movement::Evacuating
        );
        assert_eq!(
            battle.crowd().get(nearer).unwrap().movement(),
            Movement::Staying
        );
        assert!(!battle.contract_result().unwrap().fulfilled);
        assert_eq!(battle.team().unwrap().progress, Progress::Assisted);
    }

    #[test]
    fn medics_prefer_an_injured_fleeing_resident() {
        use crate::civilians::Affiliation;
        let (g, _) = scene(BIOTECH_HOUSE);
        let mut crowd = Crowd::new([
            Civilian::new(CivilianId(1), cell(2, 9), Affiliation::Public),
            Civilian::new(CivilianId(2), cell(2, 10), Affiliation::Public),
        ]);
        crowd.injure(&[cell(2, 10)], cell(2, 11), 1);
        assert_eq!(
            crowd.get(CivilianId(2)).map(|c| c.movement()),
            Some(Movement::Fleeing)
        );
        let team = FieldTeam {
            faction: BIOTECH_HOUSE,
            progress: Progress::Assigned,
        };
        assert!(matches!(
            team.plan(&g, &crowd, cell(2, 8), cell(3, 8), None).1,
            Job::Guide(CivilianId(2))
        ));
    }
    #[test]
    fn outside_crews_choose_work_and_respect_player_evacuation_orders() {
        for f in TEAMS {
            let (mut g, mut b) = scene(f);
            let order = Command::Evacuate {
                unit: UnitId(1),
                civilian: CivilianId(1),
            };
            if !matches!(f, CAISSON | BIOTECH_HOUSE) {
                assert!(b.apply(&mut g, order).is_ok());
            }
            round(&mut g, &mut b);
            let progress = b.team().map(|team| team.progress);
            if matches!(f, CAISSON | BIOTECH_HOUSE | SKYWARD | SENATE | PAX) {
                assert_eq!(progress, Some(Progress::Assisted), "{f:?}");
                assert_eq!(
                    b.crowd().get(CivilianId(2)).map(|c| c.movement()),
                    Some(Movement::Evacuating)
                );
            } else {
                assert_eq!(progress, Some(Progress::Assigned));
                assert!(
                    b.crowd()
                        .get(CREW[1])
                        .is_some_and(|c| c.pos() != cell(1, 10))
                );
            }
            assert_eq!(
                b.crowd()
                    .get(crate::objectives::STAFF)
                    .map(|c| c.movement()),
                Some(Movement::Staying)
            );
        }
    }
    #[test]
    fn engineers_use_a_working_console_and_auditors_redirect_to_rubble() {
        let (mut g, mut b) = scene(POWER_UTILITY);
        for _ in 0..6 {
            round(&mut g, &mut b);
        }
        assert_eq!(b.team().map(|t| t.progress), Some(Progress::Opened));
        assert_eq!(g.fixture(cell(17, 4)), None);
        let (mut g, mut b) = scene(RESERVE);
        g.damage(cell(7, 8), u16::MAX);
        round(&mut g, &mut b);
        assert_eq!(b.team().map(|t| t.progress), Some(Progress::Investigating));
        for _ in 0..5 {
            round(&mut g, &mut b);
        }
        assert_eq!(b.team().map(|t| t.progress), Some(Progress::Filed));
    }
}
