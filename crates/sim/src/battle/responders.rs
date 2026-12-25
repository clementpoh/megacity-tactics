//! Independent field teams (ADR 0049). The outside dispatch slot is separate
//! from the team already employed at a site.
use super::*;
use crate::{
    civilians::{Affiliation, Movement, Role, noise_distance},
    factions::{Cooperation, FieldTeam, Progress},
    grid::{FactionId, neighbours_on_level},
    prototype_map::BIOTECH_HOUSE,
    sites::{Area, Location, PAX},
};

const HEALTH: u16 = 8;
const INITIATIVE: u8 = 2;
const DANGER_RADIUS: u16 = 2;
// 90 is reserved for a missing Bureau agent.
const OFFICERS: [UnitId; 2] = [UnitId(91), UnitId(92)];
const SECURITY: [UnitId; 2] = [UnitId(93), UnitId(94)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assignment {
    Protection,
    StaffSafety,
    /// Armed, and sent by an ally to hold the way out (ADR 0057).
    HoldExit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponseTeam {
    pub faction: FactionId,
    pub assignment: Assignment,
    pub cooperation: Cooperation,
    pub progress: Progress,
    posts: [(UnitId, GridPos); 2],
    witnesses: [bool; 2],
}

impl ResponseTeam {
    pub fn members(&self) -> impl Iterator<Item = UnitId> + '_ {
        self.posts.iter().map(|&(id, _)| id)
    }

    pub fn witnesses(&self, battle: &Battle) -> u32 {
        self.members()
            .zip(self.witnesses)
            .filter(|(id, seen)| *seen && battle.unit(*id).is_some())
            .count() as u32
    }

    pub(super) fn status(&self) -> FieldTeam {
        FieldTeam {
            faction: self.faction,
            progress: self.progress,
        }
    }

    pub fn intent(&self) -> &'static str {
        match (self.progress, self.assignment) {
            (Progress::Supporting, Assignment::StaffSafety) => "evacuating staff",
            (Progress::Supporting, Assignment::Protection) => "guiding an occupant",
            (Progress::Assigned, Assignment::StaffSafety) => "sheltering staff",
            (Progress::Assigned, Assignment::Protection) => "watching exits",
            (_, Assignment::HoldExit) => "holding the exit",
            (Progress::StoodDown, _) => "standing down",
            _ => self.status().status(),
        }
    }

    fn shaken(&self, grid: &TileGrid, battle: &Battle) -> bool {
        self.members().any(|id| {
            let Some(officer) = battle.unit(id) else {
                return true;
            };
            officer.hp() <= HEALTH / 2
                || battle.units().any(|u| {
                    u.side().hostile_to(officer.side())
                        && u.down().is_none()
                        && noise_distance(u.pos(), officer.pos()) <= DANGER_RADIUS
                        && crate::fog::sees(grid, officer.pos(), u.pos())
                })
        })
    }

    /// Both members share an assignment. Only name the recipient in the UI
    /// when the squad can currently see them.
    pub fn target(&self, grid: &TileGrid, battle: &Battle) -> Option<CivilianId> {
        if self.assignment == Assignment::HoldExit
            || self.progress != Progress::Supporting
            || self.shaken(grid, battle)
        {
            return None;
        }
        let origin = self.members().find_map(|id| battle.unit(id))?.pos();
        let listed = |c: &Civilian| battle.protection().is_some_and(|p| p.covers(c.id()));
        let staff = |c: &Civilian| c.affiliation() == Affiliation::Faction(self.faction);
        battle
            .crowd()
            .present()
            .iter()
            .filter(|c| {
                c.down().is_none()
                    && c.movement() == Movement::Staying
                    && c.role() == Role::Bystander
                    && c.pos().z == origin.z
                    && c.id() != crate::objectives::STAFF
                    && !crate::factions::CREW.contains(&c.id())
                    && match self.assignment {
                        Assignment::HoldExit => false,
                        Assignment::StaffSafety => {
                            staff(c)
                                || (self.cooperation == Cooperation::Open
                                    && c.affiliation() == Affiliation::Public
                                    && !listed(c))
                        }
                        Assignment::Protection => {
                            listed(c)
                                || (self.cooperation == Cooperation::Open
                                    && !battle.responders.iter().any(|t| {
                                        t.assignment == Assignment::StaffSafety
                                            && c.affiliation() == Affiliation::Faction(t.faction)
                                    }))
                        }
                    }
            })
            .min_by_key(|c| {
                (
                    match self.assignment {
                        Assignment::Protection | Assignment::HoldExit => !listed(c),
                        Assignment::StaffSafety => !staff(c),
                    },
                    c.affiliation() != Affiliation::Public,
                    noise_distance(origin, c.pos()),
                    c.id(),
                )
            })
            .map(Civilian::id)
    }
}

impl Battle {
    pub fn responders(&self) -> &[ResponseTeam] {
        &self.responders
    }

    pub(super) fn available_post(&self, grid: &TileGrid, p: GridPos) -> bool {
        self.grid_free(p)
            && !grid.is_exit(p)
            && grid.surface(p).is_none()
            && grid.fixture(p).is_none()
            && !self.objective.points.contains(&Some(p))
            && grid.get(p).is_some_and(|part| part.kind == PartKind::Floor)
            && !crate::path::neighbours(grid, p).iter().any(|q| q.z != p.z)
    }

    // Leave the gallery and the employee's route to the stairs open even
    // when the pair stays at its posts for the entire mission.
    fn security_posts(&self, grid: &TileGrid, at: GridPos) -> Option<(GridPos, GridPos)> {
        let adjacent = |p| neighbours_on_level(p).filter(|&q| self.available_post(grid, q));
        let gallery = |blocked: &[GridPos]| {
            crate::path::reachable(grid, at, u32::MAX, |p| p.z != at.z || blocked.contains(&p))
                .len()
        };
        let area = gallery(&[]);
        for first in adjacent(at) {
            for second in adjacent(first) {
                if gallery(&[first, second]) + 2 == area {
                    return Some((first, second));
                }
            }
        }
        None
    }

    pub(crate) fn deploy_teams(
        &mut self,
        grid: &TileGrid,
        site: Location,
        owner: FactionId,
        visitor: Cooperation,
        host: Cooperation,
    ) {
        if let Some(crew) = self.team.filter(|t| t.faction == PAX) {
            self.team = None;
            self.crowd.transfer_visitors();
            self.add_team(ResponseTeam {
                faction: PAX,
                assignment: Assignment::Protection,
                cooperation: visitor,
                progress: crew.progress,
                witnesses: [false; 2],
                posts: [
                    (OFFICERS[0], crate::factions::ARRIVAL[0]),
                    (OFFICERS[1], crate::factions::ARRIVAL[1]),
                ],
            });
        }
        if owner == BIOTECH_HOUSE
            && matches!(site.area(), Area::Glasshouse | Area::Laboratory)
            && let Some(at) = self
                .crowd
                .present()
                .iter()
                .find(|c| {
                    c.id() != crate::objectives::STAFF
                        && c.affiliation() == Affiliation::Faction(owner)
                })
                .map(Civilian::pos)
            && let Some((first, second)) = self.security_posts(grid, at)
        {
            self.add_team(ResponseTeam {
                faction: owner,
                assignment: Assignment::StaffSafety,
                cooperation: host,
                progress: Progress::Assigned,
                witnesses: [false; 2],
                posts: [(SECURITY[0], first), (SECURITY[1], second)],
            });
        }
        if !self.responders.is_empty() {
            self.notice_horrors(grid);
            self.round = Round::new(self.units().map(|u| Entry {
                unit: u.id,
                initiative: u.initiative,
            }));
        }
    }

    fn add_team(&mut self, team: ResponseTeam) {
        let side = Side::Faction(team.faction);
        for (id, post) in team.posts {
            let member = if team.assignment == Assignment::HoldExit {
                Self::officer(id, side, post)
            } else {
                Unit::new(id, side, post, HEALTH, INITIATIVE)
            };
            self.units.push((member, Ap::empty()));
        }
        self.responders.push(team);
    }

    pub(super) fn hold_exit(&mut self, first: GridPos, second: GridPos) {
        let [a, b] = super::aid::EXIT_OFFICERS;
        self.add_team(ResponseTeam {
            faction: PAX,
            assignment: Assignment::HoldExit,
            cooperation: Cooperation::Open,
            progress: Progress::Assigned,
            witnesses: [false; 2],
            posts: [(a, first), (b, second)],
        });
    }

    pub(super) fn request_support(&mut self, effects: &mut ActionEffects) {
        for team in &mut self.responders {
            if team.progress == Progress::Assigned
                && team.assignment != Assignment::HoldExit
                && (team.assignment == Assignment::StaffSafety
                    || team.cooperation == Cooperation::Open)
            {
                team.progress = Progress::Supporting;
                effects.events.push(Event::Visitors(team.status()));
            }
        }
    }

    fn set_progress(&mut self, index: usize, step: Progress, effects: &mut ActionEffects) {
        let team = &mut self.responders[index];
        team.progress = step;
        effects.events.push(Event::Visitors(team.status()));
    }

    pub(super) fn respond(&mut self, grid: &mut TileGrid, id: UnitId, effects: &mut ActionEffects) {
        let Some(index) = self
            .responders
            .iter()
            .position(|t| t.members().any(|m| m == id))
        else {
            return;
        };
        if self.responders[index].assignment == Assignment::HoldExit {
            self.keep_watch(grid, id, effects);
            return;
        }
        let team = self.responders[index];
        let Some((_, post)) = team.posts.iter().find(|(member, _)| *member == id) else {
            return;
        };
        let Some(from) = self.unit(id).map(Unit::pos) else {
            return;
        };
        if matches!(team.progress, Progress::Assigned | Progress::Supporting)
            && team.shaken(grid, self)
        {
            self.set_progress(index, Progress::StoodDown, effects);
        }
        let target = self.responders[index]
            .target(grid, self)
            .and_then(|c| self.crowd.get(c).map(|p| (c, p.pos())));
        let route = |to| {
            crate::path::find_path(grid, from, to, |p| {
                p != from
                    && (!self.grid_free(p)
                        || p.z != from.z
                        || grid.is_exit(p)
                        || Self::surface_status(grid, p).is_some()
                        || self.objective.points.contains(&Some(p)))
            })
        };
        let path = match target {
            Some((_, at)) => neighbours_on_level(at)
                .filter(|&p| self.in_order_reach(grid, p, at))
                .filter_map(route)
                .min_by_key(|path| path.cost),
            None if from != *post => route(*post),
            None => None,
        };
        if let Some(path) = path {
            for to in path.steps {
                if self.move_unit(grid, id, to, 0).is_err() {
                    break;
                }
                effects.events.push(Event::Moved { unit: id, to });
                self.notice_horrors(grid);
            }
        }
        if let Some((civilian, at)) = target
            && self
                .unit(id)
                .is_some_and(|u| self.in_order_reach(grid, u.pos(), at))
            && let Some(ap) = self.ap_of(id).spend(u16::from(EVACUATE_AP) * UNITS_PER_AP)
            && self.crowd.order_evacuation(civilian).is_ok()
        {
            self.set_ap(id, ap);
            self.set_progress(index, Progress::Assisted, effects);
        }
    }

    pub(super) fn notice_responders(&mut self, grid: &TileGrid, horrors: &[GridPos]) {
        for team in &mut self.responders {
            for ((id, _), seen) in team.posts.iter().zip(&mut team.witnesses) {
                if !*seen && let Some((u, _)) = self.units.iter().find(|(u, _)| u.id == *id) {
                    *seen = horrors.iter().any(|&p| crate::fog::sees(grid, u.pos, p));
                }
            }
        }
    }

    pub(super) fn encode_responders(&self, h: &mut crate::replay::Fnv1a) {
        for team in &self.responders {
            h.write_u64(0x5445414d);
            h.write_u64(u64::from(team.faction.0));
            h.write_u64(team.assignment as u64);
            h.write_u64(team.cooperation as u64);
            h.write_u64(team.progress as u64);
            for ((id, p), seen) in team.posts.into_iter().zip(team.witnesses) {
                h.write_u64(u64::from(seen));
                h.write_u64(u64::from(id.0));
                h.write_u64(u64::from(p.x));
                h.write_u64(u64::from(p.y));
                h.write_u64(u64::from(p.z));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use crate::{
        grid::{Material, TileGridBuilder},
        prototype_map::part,
        replay::SimState,
        results::{MissionContext, Stance, mission_report},
        sites::Building,
    };

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    fn scene(cooperation: Cooperation) -> (TileGrid, Battle) {
        let mut builder = TileGridBuilder::new(16, 14, 1);
        for x in 0..16 {
            for y in 0..14 {
                builder.place(at(x, y), part(PartKind::Floor, Material::Concrete, None, 0));
            }
        }
        builder.exit(at(0, 7));
        let grid = builder.build();
        let mut b = Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, at(6, 6), 10, 10),
                Unit::new(UnitId(2), Side::Enemy, at(15, 0), 8, 3),
            ],
            vec![
                Civilian::new(CivilianId(1), at(6, 7), Affiliation::Public),
                Civilian::new(CivilianId(2), at(4, 8), Affiliation::Public),
            ],
        );
        b.welcome_team(PAX);
        b.deploy_teams(
            &grid,
            Building::Senate.locations().next().expect("site"),
            crate::sites::SENATE,
            cooperation,
            Cooperation::Open,
        );
        (grid, b)
    }

    fn pass(g: &mut TileGrid, b: &mut Battle) {
        for _ in 0..2 {
            b.apply(g, Command::EndTurn).expect("pass");
        }
        assert_eq!(b.active(), Some(UnitId(1)));
    }

    #[test]
    fn evacuation_request_and_standing_determine_discretionary_support() {
        for cooperation in [Cooperation::Open, Cooperation::Reserved] {
            let (mut g, mut b) = scene(cooperation);
            assert_eq!(b.team().expect("pax").progress, Progress::Assigned);
            b.apply(
                &mut g,
                Command::Evacuate {
                    unit: UnitId(1),
                    civilian: CivilianId(1),
                },
            )
            .expect("Bureau order");
            pass(&mut g, &mut b);
            let officer = OFFICERS[0];
            if cooperation == Cooperation::Open {
                assert_eq!(b.team().expect("pax").progress, Progress::Assisted);
                assert_eq!(b.unit(officer).expect("officer").pos(), at(3, 8));
                assert_eq!(b.ap(officer), crate::ap::TURN_AP - 2 - EVACUATE_AP);
            } else {
                assert_eq!(b.team().expect("pax").progress, Progress::Assigned);
                assert_eq!(b.ap(officer), crate::ap::TURN_AP);
            }
        }
    }

    #[test]
    fn amarant_waits_for_a_bureau_order_and_escorts_its_own_staff() {
        let (mut g, mut b) = scene(Cooperation::Open);
        let worker = CivilianId(21);
        b.crowd.return_civilian(Civilian::new(
            worker,
            at(10, 10),
            Affiliation::Faction(BIOTECH_HOUSE),
        ));
        b.deploy_teams(
            &g,
            Building::Amarant
                .locations()
                .find(|s| s.area() == Area::Glasshouse)
                .expect("glasshouse"),
            BIOTECH_HOUSE,
            Cooperation::Open,
            Cooperation::Reserved,
        );
        pass(&mut g, &mut b);
        assert_eq!(b.responders[1].progress, Progress::Assigned);
        b.apply(
            &mut g,
            Command::Evacuate {
                unit: UnitId(1),
                civilian: CivilianId(1),
            },
        )
        .expect("order");
        assert_eq!(b.responders[0].target(&g, &b), Some(CivilianId(2)));
        assert_eq!(b.responders[1].target(&g, &b), Some(worker));
        pass(&mut g, &mut b);
        assert!(
            b.responders
                .iter()
                .all(|team| team.progress == Progress::Assisted)
        );
        assert_eq!(
            b.crowd.get(worker).expect("leaving").movement(),
            Movement::Evacuating
        );
    }

    #[test]
    fn injured_pair_returns_to_post_before_finishing_an_escort() {
        let (mut g, mut b) = scene(Cooperation::Open);
        let member = OFFICERS[0];
        let post = b.unit(member).expect("member").pos();
        let officer = &mut b
            .units
            .iter_mut()
            .find(|(u, _)| u.id == member)
            .expect("member")
            .0;
        officer.hp = HEALTH / 2;
        officer.pos = at(2, 8);
        b.request_support(&mut ActionEffects::default());
        pass(&mut g, &mut b);
        assert_eq!(b.responders[0].progress, Progress::StoodDown);
        assert_eq!(b.unit(member).expect("returned").pos(), post);
    }

    #[test]
    fn responders_report_sightings_and_stand_down_after_losing_a_partner() {
        let (mut g, mut b) = scene(Cooperation::Open);
        b.notice_horrors(&g);
        assert_eq!(b.responders[0].witnesses(&b), 0);
        b.notice_responders(&g, &[at(2, 9)]);
        b.remove(OFFICERS[1], &mut ActionEffects::default());
        pass(&mut g, &mut b);
        let state = SimState::mission(g, 17, b, 0);
        let report = mission_report(
            &state,
            MissionContext {
                district_owner: BIOTECH_HOUSE,
                stance: Stance::Requested,
            },
        );
        assert_eq!(report.teams[0].progress, Progress::StoodDown);
        assert_eq!(report.teams[0].lost, 1);
        assert_eq!(report.teams[0].standing(), -1);
        assert_eq!(report.faction_witnesses.get(&PAX), Some(&1));
        assert_eq!((report.civilians_dead, report.evacuated), (0, 0));
    }

    #[test]
    fn nearby_danger_changes_morale_but_responders_never_decide_victory() {
        let (mut grid, mut b) = scene(Cooperation::Open);
        b.units[1].0.pos = at(3, 8);
        pass(&mut grid, &mut b);
        assert_eq!(b.responders[0].progress, Progress::StoodDown);
        let mut defeat = b.clone();
        defeat.remove(UnitId(1), &mut ActionEffects::default());
        assert_eq!(defeat.outcome(), Some(Outcome::EnemyWon));
        b.remove(UnitId(2), &mut ActionEffects::default());
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    }
}
