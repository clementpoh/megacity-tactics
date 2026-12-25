//! Objectives advance through accepted battle commands and civilian phases.
use crate::{
    battle::{Battle, Outcome, Side},
    civilians::{CivilianId, Role},
    grid::{GridPos, TileGrid},
    turn::UnitId,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Task {
    #[default]
    Combat,
    Rescue,
    Investigation,
    Containment,
    Infiltration,
    Evacuation,
}
impl Task {
    pub const ALL: [Self; 6] = [
        Self::Combat,
        Self::Rescue,
        Self::Investigation,
        Self::Containment,
        Self::Infiltration,
        Self::Evacuation,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Combat => "Combat",
            Self::Rescue => "Rescue",
            Self::Investigation => "Investigation",
            Self::Containment => "Containment",
            Self::Infiltration => "Infiltration",
            Self::Evacuation => "Evacuation",
        }
    }
    pub fn brief(self) -> &'static str {
        match self {
            Self::Combat => "Clear the section of enemies.",
            Self::Rescue => "Get the marked staff member out.",
            Self::Investigation => "Visit both marked evidence sites.",
            Self::Containment => "Hold the seal for two consecutive round ends.",
            Self::Infiltration => "Reach the terminal. Bring that agent to the marked exit.",
            Self::Evacuation => "Get three civilians to safety.",
        }
    }
}

pub const EVACUATION_TARGET: usize = 3;
pub const STAFF: CivilianId = CivilianId(20);
pub const EXIT: GridPos = GridPos { x: 0, y: 12, z: 0 };
#[derive(Default, Clone, Copy, Debug)]
pub struct Objective {
    pub(crate) task: Task,
    pub(crate) points: [Option<GridPos>; 2],
    pub(crate) progress: u8,
    pub(crate) courier: Option<UnitId>,
    pub(crate) search: Option<crate::orchard::Search>,
}
/// Fixed reference positions shared with furnishing. Actual objectives
/// snap to the nearest free, reachable cell when the contract starts.
pub(crate) fn anchors(site: crate::sites::Location) -> [(u16, u16, u8); 4] {
    use crate::sites::{Architecture::*, Wing};
    let (room, gallery, centre) = match site.area().architecture() {
        Civic => ((9, 14), (16, 11), (12, 12)),
        Garden => ((12, 8), (10, 10), (15, 15)),
        Works => ((8, 16), (14, 9), (13, 8)),
        Residential => ((7, 8), (16, 16), (12, 16)),
        Arcade => ((16, 9), (8, 13), (10, 14)),
    };
    let service = site.wing() == Wing::Service;
    let point = |(x, y): (u16, u16), z| (if service { 23 - x } else { x }, y, z);
    let evidence = point(room, 0);
    let second = point(gallery, site.levels() - 1);
    let seal = point(centre, 0);
    let terminal = if service {
        second
    } else {
        point((centre.0, 18), 0)
    };
    [evidence, second, seal, terminal]
}

impl Objective {
    pub(crate) fn new(
        task: Task,
        grid: &TileGrid,
        battle: &Battle,
        site: Option<crate::sites::Location>,
    ) -> Self {
        let mut value = Self {
            task,
            ..Self::default()
        };
        if matches!(
            task,
            Task::Investigation | Task::Containment | Task::Infiltration
        ) {
            let start = battle
                .unit(UnitId(1))
                .map_or(GridPos { x: 2, y: 2, z: 0 }, |u| u.pos());
            let paths = crate::path::reachable(grid, start, 10000, |_| false);
            // Evidence in a public room leads to a second site on a balcony,
            // bridge or walkway. The service route reverses the approach.
            let nearest = |(x, y, z): (u16, u16, u8), except| {
                paths
                    .keys()
                    .copied()
                    .filter(|&p| {
                        p.z == z
                            && Some(p) != except
                            && battle.grid_free(p)
                            && grid.surface(p).is_none()
                            && !grid.is_exit(p)
                    })
                    .min_by_key(|p| p.x.abs_diff(x) + p.y.abs_diff(y))
            };
            let mut evidence = (8, 8, 0);
            let mut second = (16, 16, 0);
            let mut seal = (11, 10, 0);
            let mut terminal = (17, 14, 0);
            if let Some(site) = site {
                [evidence, second, seal, terminal] = anchors(site);
            }
            value.points[0] = match task {
                Task::Investigation => nearest(evidence, None),
                Task::Containment => nearest(seal, None),
                _ => nearest(terminal, None),
            };
            if task == Task::Investigation {
                value.points[1] = nearest(second, value.points[0]);
            }
        }
        value
    }
    pub fn task(self) -> Task {
        self.task
    }
    /// The agent identified in the infiltration status must reach the exit.
    pub fn courier(self) -> Option<UnitId> {
        self.courier
    }
    pub fn search(self) -> Option<crate::orchard::Search> {
        self.search
    }
    pub fn searching(self) -> bool {
        self.search.is_some_and(|s| !s.contact)
    }
    pub fn markers(self, battle: &Battle) -> Vec<GridPos> {
        if let Some(raid) = battle.raid() {
            return raid.markers();
        }
        if let Some(w) = battle.trial() {
            return w.markers(battle);
        }
        if let Some(w) = battle.early_ward() {
            return w.markers(battle);
        }
        if let Some(s) = battle.third_shift() {
            return s.markers(battle);
        }
        if let Some(t) = battle.two_taps() {
            let mut points = t.markers();
            points.extend_from_slice(&battle.evacuation_exits);
            return points;
        }
        if battle.extraction_enabled() && (self.complete(battle) || self.unattainable(battle)) {
            return battle.evacuation_exits.clone();
        }
        match self.task {
            Task::Rescue => battle
                .crowd()
                .get(STAFF)
                .map(|c| c.pos())
                .into_iter()
                .collect(),
            Task::Infiltration if self.courier.is_some() => vec![EXIT],
            Task::Evacuation if self.searching() => crate::orchard::Search::markers(battle),
            Task::Evacuation => battle.evacuation_exits.clone(),
            _ => self.points.into_iter().flatten().collect(),
        }
    }
    pub fn evacuated(b: &Battle) -> usize {
        b.crowd().bystanders_safe()
    }
    pub fn status(self, b: &Battle) -> String {
        match self.task {
            Task::Investigation => format!("Evidence  {}/2", self.progress),
            Task::Containment => format!("Seal held  {}/2 rounds", self.progress),
            Task::Evacuation => {
                format!("Civilians safe  {}/{EVACUATION_TARGET}", Self::evacuated(b))
            }
            Task::Rescue => b.crowd().get(STAFF).map_or_else(
                || {
                    if Self::staff_dead(b) {
                        "Staff member died".into()
                    } else {
                        "Staff safe".into()
                    }
                },
                |c| format!("Escort C20 · local level {}", c.pos().z),
            ),
            Task::Infiltration => self.courier.map_or_else(
                || "Find the terminal".into(),
                |id| {
                    if self.progress == 1 {
                        "Courier reached the west exit".into()
                    } else if b.unit(id).is_none() {
                        "Courier unavailable · infiltration failed".into()
                    } else {
                        format!("Take S{} to the west exit", id.0)
                    }
                },
            ),
            Task::Combat => format!("Enemies left  {}", b.living(Side::Enemy)),
        }
    }
    pub(crate) fn visit(&mut self, unit: UnitId, p: GridPos) {
        match self.task {
            Task::Investigation => {
                for target in &mut self.points {
                    if *target == Some(p) {
                        *target = None;
                        self.progress += 1;
                    }
                }
            }
            Task::Infiltration if self.points[0] == Some(p) && self.courier.is_none() => {
                self.courier = Some(unit)
            }
            Task::Infiltration if self.courier == Some(unit) && p == EXIT => self.progress = 1,
            _ => {}
        }
    }
    pub fn staff_dead(b: &Battle) -> bool {
        b.crowd().dead().iter().any(|c| c.id() == STAFF)
    }

    pub(crate) fn investigated(self) -> bool {
        self.task == Task::Investigation && self.progress >= 2
    }

    pub fn enough_bystanders(b: &Battle) -> bool {
        Self::evacuated(b)
            + b.crowd()
                .present()
                .iter()
                .filter(|c| c.role() == Role::Bystander)
                .count()
            >= EVACUATION_TARGET
    }
    /// A failed task leaves the squad free to rescue people and extract.
    /// A courier who already delivered at the correct exit keeps that credit.
    pub fn unattainable(self, b: &Battle) -> bool {
        match self.task {
            Task::Infiltration => {
                (!b.extraction_enabled() || self.progress == 0)
                    && self.courier.is_some_and(|id| b.unit(id).is_none())
            }
            Task::Rescue => Self::staff_dead(b),
            Task::Evacuation => !b.crowd().legacy_injuries && !Self::enough_bystanders(b),
            _ => false,
        }
    }

    pub(crate) fn complete(self, b: &Battle) -> bool {
        match self.task {
            Task::Combat => b.living(Side::Enemy) == 0,
            Task::Investigation => self.investigated(),
            Task::Containment => self.progress >= 2,
            Task::Infiltration => self.progress == 1,
            Task::Rescue => b.crowd().evacuated().iter().any(|c| c.id() == STAFF),
            Task::Evacuation => !self.searching() && Self::evacuated(b) >= EVACUATION_TARGET,
        }
    }
    pub(crate) fn result(self, b: &Battle) -> Option<Outcome> {
        if let Some(w) = b.trial() {
            return (b.living(Side::Squad) == 0).then(|| {
                if !w.escaped().is_empty() && w.complete(b) {
                    Outcome::SquadWon
                } else {
                    Outcome::EnemyWon
                }
            });
        }
        if b.living(Side::Squad) == 0 || self.unattainable(b) {
            return Some(Outcome::EnemyWon);
        }
        let complete = self.complete(b);
        complete.then_some(Outcome::SquadWon)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        battle::{Command, Unit},
        civilians::{Affiliation, Civilian},
        grid::{Material, PartKind, TileGridBuilder},
    };
    fn cell(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }
    fn scenario(task: Task, start: GridPos) -> (Battle, TileGrid) {
        let mut grid = TileGridBuilder::new(24, 24, 1);
        for x in 0..24 {
            for y in 0..24 {
                grid.place(
                    cell(x, y),
                    crate::prototype_map::part(PartKind::Floor, Material::Concrete, None, 0),
                );
            }
        }
        grid.exit(EXIT);
        if task == Task::Infiltration {
            grid.exit(cell(23, 12));
        }
        let grid = grid.build();
        let mut b = Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, start, 10, 9),
                Unit::new(UnitId(2), Side::Enemy, cell(23, 23), 8, 4),
            ],
            (0..3)
                .map(|i| Civilian::new(CivilianId(20 + i), cell(1, 11 + i), Affiliation::Public))
                .collect(),
        );
        b.set_objective(&grid, task, None);
        (b, grid)
    }
    fn round(b: &mut Battle, g: &mut TileGrid) {
        let before = b.round_number();
        for _ in 0..2 {
            if b.outcome().is_some() || b.round_number() != before {
                return;
            }
            assert!(b.apply(g, Command::EndTurn).is_ok());
        }
    }
    fn walk(b: &mut Battle, g: &mut TileGrid, to: GridPos) {
        let order = Command::Move {
            unit: UnitId(1),
            to,
        };
        if b.check(g, order).is_err() {
            round(b, g);
        }
        assert!(b.apply(g, order).is_ok(), "{to:?}");
    }

    #[test]
    fn investigate_two_distinct_sites_without_clearing_the_battle() {
        let (mut b, mut g) = scenario(Task::Investigation, cell(7, 8));
        walk(&mut b, &mut g, cell(8, 8));
        assert_eq!(b.objective().markers(&b), vec![cell(16, 16)]);
        for n in 9..=16 {
            walk(&mut b, &mut g, cell(n, n));
        }
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
        assert_eq!(b.living(Side::Enemy), 1);
    }
    #[test]
    fn hold_requires_consecutive_rounds() {
        let (mut b, mut g) = scenario(Task::Containment, cell(10, 10));
        for x in [11, 10, 11] {
            walk(&mut b, &mut g, cell(x, 10));
            round(&mut b, &mut g);
            assert_eq!(b.outcome(), None);
        }
        round(&mut b, &mut g);
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    }
    #[test]
    fn a_final_hold_does_not_start_a_phantom_round() {
        let (mut b, mut g) = scenario(Task::Containment, cell(10, 10));
        for _ in 0..crate::scrutiny::GRACE_ROUNDS - 2 {
            round(&mut b, &mut g);
        }
        walk(&mut b, &mut g, cell(11, 10));
        let mut state = crate::replay::SimState::mission(g, 7, b, 2);
        for _ in 0..4 {
            assert!(
                crate::replay::apply(
                    &mut state,
                    &crate::replay::Command::Battle(Command::EndTurn)
                )
                .is_ok()
            );
        }
        assert_eq!(
            state.battle().and_then(Battle::outcome),
            Some(Outcome::SquadWon)
        );
        assert_eq!(crate::scrutiny::total(&state), 2);
    }

    #[test]
    fn press_keeps_the_courier_exit_clear() {
        let (b, g) = scenario(Task::Infiltration, cell(0, 13));
        let mut state = crate::replay::SimState::mission(g, 7, b, crate::scrutiny::PRESS_ARRIVES);
        assert!(state.battle().is_some_and(|b| b.crowd().has_press()));
        for _ in 0..4 {
            assert!(state.battle().is_some_and(|b| b.grid_free(EXIT)));
            assert!(
                crate::replay::apply(
                    &mut state,
                    &crate::replay::Command::Battle(Command::EndTurn)
                )
                .is_ok()
            );
        }
    }
    #[test]
    fn infiltration_requires_the_courier_to_return() {
        let (mut b, mut g) = scenario(Task::Infiltration, cell(16, 14));
        walk(&mut b, &mut g, cell(17, 14));
        assert_eq!(b.objective().markers(&b), vec![EXIT]);
        for x in (0..17).rev() {
            walk(&mut b, &mut g, cell(x, 14));
        }
        walk(&mut b, &mut g, cell(0, 13));
        assert_eq!(b.outcome(), None);
        walk(&mut b, &mut g, EXIT);
        assert_eq!(b.outcome(), Some(Outcome::SquadWon));
    }
    #[test]
    fn only_a_direct_order_and_a_confirmed_exit_name_the_staff_guide() {
        use crate::{
            replay::SimState,
            results::{Assistance, MissionContext, Stance, mission_report},
            soldiers::{Knacks, Lineup, Roster, SoldierId},
        };
        let context = MissionContext {
            district_owner: crate::prototype_map::DISTRICT_OWNER,
            stance: Stance::Requested,
        };
        for direct in [false, true] {
            let (mut b, mut grid) = scenario(Task::Rescue, cell(2, if direct { 11 } else { 12 }));
            let mut usher = Roster::default().members()[3].soldier;
            usher.knacks = Knacks::checked([0, 0, 0, 6, 0, 0, 0]).unwrap();
            b.deploy(Lineup::checked([Some(usher), None, None, None]).unwrap());
            let order = Command::Evacuate {
                unit: UnitId(1),
                civilian: if direct { STAFF } else { CivilianId(21) },
            };
            assert!(b.apply(&mut grid, order).is_ok());
            assert!(b.apply(&mut grid, order).is_err());
            let before = SimState::mission(grid.clone(), 42, b.clone(), 0);
            assert!(mission_report(&before, context).assistance.is_empty());
            for _ in 0..5 {
                if b.outcome().is_some() {
                    break;
                }
                round(&mut b, &mut grid);
            }
            assert_eq!(b.outcome(), Some(Outcome::SquadWon));
            let after = SimState::mission(grid, 42, b, 0);
            let report = mission_report(&after, context);
            if direct {
                assert_eq!(
                    report.assistance,
                    [Assistance::EvacuatedStaff {
                        helper: SoldierId(4)
                    }]
                );
            } else {
                assert!(report.assistance.is_empty());
            }
        }
    }

    #[test]
    fn rescuing_the_designated_person_and_evacuating_three_are_different() {
        for task in [Task::Rescue, Task::Evacuation] {
            let (mut b, mut g) = scenario(task, cell(2, 12));
            for id in [21, 20, 22] {
                if b.outcome().is_some() {
                    break;
                }
                if id == 20 {
                    walk(&mut b, &mut g, cell(2, 11));
                }
                if id == 22 {
                    walk(&mut b, &mut g, cell(2, 12));
                    walk(&mut b, &mut g, cell(2, 13));
                }
                assert!(
                    b.apply(
                        &mut g,
                        Command::Evacuate {
                            unit: UnitId(1),
                            civilian: CivilianId(id)
                        }
                    )
                    .is_ok()
                );
                round(&mut b, &mut g);
                if id == 21 {
                    assert_eq!(b.outcome(), None);
                }
            }
            assert_eq!(b.outcome(), Some(Outcome::SquadWon));
            assert_eq!(
                Objective::evacuated(&b),
                if task == Task::Rescue { 2 } else { 3 }
            );
        }
    }
}
