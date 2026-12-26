#![allow(clippy::expect_used)]
use sim::{
    battle::{Command as Order, Outcome},
    city::Campaign,
    grid::{FactionId, GridPos},
    path::{is_standable, reachable},
    replay::{Command, apply, state_hash},
    results::mission_report,
    sites::{Area, Building, Location, Wing},
    turn::UnitId,
};
use std::collections::BTreeSet;

/// Whoever acts first stands deepest in the site, and few agents touch.
fn assert_spread(site: Location, size: usize, mut plan: sim::city::MissionPlan) {
    let members = plan.lineup.expect("selected").members();
    let mut slots = [None; 6];
    for (slot, member) in slots.iter_mut().zip(members).take(size) {
        *slot = Some(member);
    }
    plan.lineup = sim::soldiers::Lineup::checked(slots);
    let state = plan.start();
    let b = state.battle().expect("mission");
    let mut squad: Vec<_> = b
        .units()
        .filter(|u| u.side() == sim::battle::Side::Squad)
        .collect();
    assert_eq!(squad.len(), size);
    squad.sort_by_key(|u| (std::cmp::Reverse(u.initiative()), u.id()));
    // The front section of Market hall opens to the east, every other section to the south.
    let market = site.area() == Area::Market && site.wing() == Wing::Front;
    let depth = |p: GridPos| if market { p.x } else { p.y };
    let mut touching = 0;
    for (i, u) in squad.iter().enumerate() {
        for ahead in &squad[..i] {
            let (p, q) = (u.pos(), ahead.pos());
            assert!(depth(q) >= depth(p), "{site:?} {q:?} is behind {p:?}");
            touching += usize::from(p.x.abs_diff(q.x).max(p.y.abs_diff(q.y)) < 2);
        }
    }
    // The packed block had 6 touching pairs of four agents and 11 of six. A few narrow
    // lobbies still have to put two or three people side by side.
    assert!(
        touching <= if size == 4 { 2 } else { 3 },
        "{site:?} {touching}"
    );
}

#[test]
fn a_quicker_agent_takes_the_front_whatever_their_seat() {
    use sim::soldiers::Lineup;
    let (mut campaign, _) = Campaign::prototype();
    let district = campaign
        .districts()
        .iter()
        .find(|d| campaign.incident(d.id).is_some())
        .expect("case")
        .id;
    let mut plan = campaign.launch(district).expect("four ready");
    let mut slots = [None; 6];
    for (slot, member) in slots.iter_mut().zip(plan.lineup.expect("squad").members()) {
        *slot = Some(member);
    }
    // Three points of Reflex take seat 3 from 7 to 10, past seat 1's 9.
    if let Some(quick) = &mut slots[2] {
        quick.reflex = sim::soldiers::REFLEX_CAP;
    }
    plan.lineup = Lineup::checked(slots);
    let at = |plan: sim::city::MissionPlan, seat| {
        let state = plan.start();
        let b = state.battle().expect("mission");
        b.unit(UnitId(seat)).expect("seat").pos()
    };
    let front = at(plan, 3);
    slots[2] = slots[2].map(|s| sim::soldiers::Soldier { reflex: 0, ..s });
    plan.lineup = Lineup::checked(slots);
    assert_eq!(front, at(plan, 1), "the first to act takes the first post");
    assert_ne!(front, at(plan, 3));

    // Missions recorded before this rule keep the packed block.
    let old = campaign
        .play_without(sim::city::Rule::Spread)
        .expect("under way");
    let lead = at(old, 1);
    assert_eq!(
        at(old, 2),
        GridPos {
            x: lead.x + 1,
            ..lead
        }
    );
    assert_eq!(
        at(old, 3),
        GridPos {
            y: lead.y + 1,
            ..lead
        }
    );
}

#[test]
fn six_agents_have_clear_starting_positions_in_every_section() {
    let (mut campaign, _) = Campaign::prototype();
    campaign.recruit().expect("fifth");
    campaign.recruit().expect("sixth");
    let district = campaign
        .districts()
        .iter()
        .find(|d| campaign.incident(d.id).is_some())
        .expect("case")
        .id;
    let mut plan = campaign.launch(district).expect("six ready");
    plan.task = sim::objectives::Task::Investigation;
    plan.team = Some(sim::sites::PAX);
    for site in Building::all().flat_map(Building::locations) {
        plan.location = site;
        plan.district = site.building().district();
        let state = plan.start();
        let b = state.battle().expect("mission");
        let grid = state.grid();
        let mut taken: BTreeSet<_> = b.crowd().present().iter().map(|c| c.pos()).collect();
        for u in b.units() {
            for p in u.cells() {
                assert!(taken.insert(p), "{site:?} overlap at {p:?}");
            }
        }
        for seat in 1..=6 {
            let id = UnitId(seat);
            let agent = b.unit(id).expect("all six seats occupied");
            assert_eq!(agent.soldier(), plan.lineup.expect("selected").at(id));
            let p = agent.pos();
            assert!(is_standable(grid, p), "{site:?} blocked {p:?}");
            assert!(!grid.is_exit(p) && grid.surface(p).is_none() && grid.fixture(p).is_none());
            assert!(!b.objective().markers(b).contains(&p));
        }
        for size in [4, 6] {
            assert_spread(site, size, plan);
        }
    }
}

#[test]
fn every_address_round_trips_and_all_mission_occupants_can_reach_an_exit() {
    let mut ids = BTreeSet::new();
    let mut geography = Vec::new();
    let mut counts = [0; 5];
    for site in Building::all().flat_map(Building::locations) {
        assert!(ids.insert(site.key()));
        assert_eq!(Location::from_key(&site.key()), Some(site));
        let ward = site.building().district();
        let owner = site.building().owner(FactionId(1));
        let mut state = site.mission(owner, 0, 123);
        assert!(ward.0 < 4);
        let grid = state.grid();
        let battle = state.battle().expect("battle");
        if battle
            .crowd()
            .present()
            .iter()
            .any(|c| c.nature() == sim::civilians::Nature::Window)
        {
            assert!(
                battle.units().any(|u| u.kind().is_horror()),
                "{} has no trigger for its Window",
                site.key()
            );
        }
        let start = battle.unit(UnitId(1)).expect("squad leader").pos();
        assert_eq!(start.x, site.entrance());
        let levels = site.levels();
        assert_eq!(grid.dims(), (24, 24, levels));
        counts[usize::from(levels - 1)] += 1;
        let last = site.floor_label(levels - 1);
        assert!(
            site.address()
                .contains(last.strip_prefix('F').unwrap_or(&last))
        );
        let paths = reachable(grid, start, 10000, |_| false);
        let mut occupied = BTreeSet::new();
        let check = |p| {
            assert!(
                is_standable(grid, p) && (p == start || paths.contains_key(&p)),
                "{} blocked {p:?}",
                site.title()
            );
        };
        let pump = site.area() == Area::Market && site.wing() == Wing::Front;
        assert_eq!(
            grid.fixtures()
                .iter()
                .filter(|(_, f)| !matches!(f, sim::grid::Fixture::Device(_)))
                .count(),
            if pump {
                0
            } else if levels == 1 {
                3
            } else {
                5
            }
        );
        for &(p, fixture) in grid.fixtures() {
            assert_eq!(grid.fixture(p), Some(fixture));
            assert!(
                sim::grid::neighbours_on_level(p).any(|q| paths.contains_key(&q)),
                "{} {fixture:?}",
                site.key()
            );
        }
        let mut links = vec![0; usize::from(levels)];
        let mut footprints = vec![BTreeSet::new(); usize::from(levels)];
        for (p, part) in grid.iter() {
            if part.is_some_and(|a| a.kind == sim::grid::PartKind::Stairs) {
                let upper = GridPos { z: p.z + 1, ..p };
                assert_eq!(
                    grid.get(upper).map(|a| a.kind),
                    Some(sim::grid::PartKind::Floor),
                    "{site:?} {p:?}"
                );
                assert!(sim::path::stairs_link(grid, p, upper));
                links[usize::from(p.z)] += 1;
            }
            // The original pump station has an inaccessible roof for sight
            // occlusion. Its separate office deck is still fully traversable.
            let roof = pump
                && sim::prototype_map::STATION_X.contains(&p.x)
                && sim::prototype_map::STATION_Y.contains(&p.y);
            if p.z > 0
                && let Some(part) = part
                && !roof
            {
                footprints[usize::from(p.z)].insert((p.x, p.y));
                if is_standable(grid, p) {
                    check(p);
                } else if part.kind == sim::grid::PartKind::Wall {
                    assert_eq!(site.area(), Area::Tunnels);
                } else {
                    assert!(p.z >= 2 && part.kind == sim::grid::PartKind::Prop);
                }
            }
        }
        for z in 0..levels {
            let flights = if z + 1 == levels {
                0
            } else if z > 0 {
                2
            } else if pump {
                1
            } else if site.area() == Area::Tunnels {
                4
            } else {
                3
            };
            assert_eq!(links[usize::from(z)], flights, "{site:?} {z}");
            if z > 0 {
                let here = &footprints[usize::from(z)];
                assert!(!here.is_empty() && here.len() < 24 * 24 / 2);
                assert!(!footprints[..usize::from(z)].contains(here), "{site:?} {z}");
            }
        }
        for p in grid.exits() {
            check(*p);
        }
        for p in battle
            .unit_ids()
            .into_iter()
            .filter_map(|id| battle.unit(id))
            .map(|u| u.pos())
            .chain(battle.crowd().present().iter().map(|c| c.pos()))
        {
            check(p);
            assert!(occupied.insert(p));
        }
        assert_eq!(battle.patrols().count(), 3);
        for patrol in battle.patrols() {
            for &p in patrol.beat() {
                check(p);
            }
        }
        assert!(
            grid.iter()
                .any(|(_, p)| p.is_some_and(|part| part.owner == Some(owner)))
        );
        {
            // Ignore factions, actors, and RNG. The geometry itself must differ.
            let plan: Vec<_> = grid
                .iter()
                .map(|(p, cell)| (cell.map(|c| c.kind), grid.surface(p)))
                .collect();
            assert!(
                !geography.contains(&plan),
                "duplicate layout {}",
                site.title()
            );
            geography.push(plan);
        }
        let mut other = site.mission(owner, 0, 123);
        for _ in 0..8 {
            let order = Command::Battle(Order::EndTurn);
            assert_eq!(apply(&mut state, &order), apply(&mut other, &order));
        }
        assert_eq!(state_hash(&state), state_hash(&other));
    }
    assert_eq!(geography.len(), ids.len());
    assert_eq!(Building::all().count(), 464);
    assert_eq!(ids.len(), 958);
    assert_eq!(counts, [115, 362, 361, 119, 1]);
}
#[test]
fn cases_keep_their_address_and_charge_the_site_owner_while_heat_stays_local() {
    let (mut c, _) = Campaign::prototype();
    let mut seen = BTreeSet::new();
    for _ in 0..240 {
        let (d, a) = c
            .districts()
            .iter()
            .filter_map(|d| c.incident(d.id).map(|a| (*d, a)))
            // With competing calls, always taking the lowest district
            // can let an unvisited landmark expire before this test runs it.
            .min_by_key(|(d, a)| {
                let site = a.location.building();
                (
                    !Building::LANDMARKS.contains(&site) || seen.contains(&site),
                    a.days_left,
                    d.id,
                )
            })
            .expect("case");
        let building = a.location.building();
        seen.insert(building);
        let plan = c.launch(d.id).expect("launch");
        assert_eq!(plan.location, a.location);
        assert_eq!(building.district(), d.id);
        assert_eq!(plan.context.district_owner, building.owner(d.owner));
        let state = plan.start();
        let mut report = mission_report(&state, plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.soldiers = plan
            .lineup
            .into_iter()
            .flat_map(|l| l.members())
            .map(|s| sim::soldiers::Service::returned(s, 0, false))
            .collect();
        report.collateral.insert(d.owner, 17);
        let day = c.day();
        c.debrief(&report).expect("debrief");
        let record = c.record(building).expect("filed");
        assert_eq!(
            (record.day, record.damage, record.location),
            (day, 17, plan.location)
        );
    }
    assert!(Building::LANDMARKS.iter().all(|b| seen.contains(b)));
}

#[test]
fn restoration_is_paid_once_and_runs_during_waits_and_missions() {
    use sim::{
        city::{CityError, CityEvent, DAILY_GRANT},
        headquarters::{Room::*, RoomStatus},
    };
    let (mut c, _) = Campaign::prototype();
    let initial = c.clone();
    assert_eq!(c.restore(Laboratory), Err(CityError::RoomUnavailable));
    assert_eq!(c, initial);
    c.restore(Workshop).expect("order");
    let pending = c.clone();
    assert_eq!(c.restore(Quarters), Err(CityError::CrewBusy));
    assert_eq!(pending, c);
    assert!(
        c.wait()
            .expect("day")
            .contains(&CityEvent::RoomOpened(Workshop))
    );
    assert_eq!(
        c.funding(),
        initial.funding() - Workshop.price() + DAILY_GRANT
    );
    assert_eq!(c.restore(Workshop), Err(CityError::RoomUnavailable));
    assert_eq!(c.headquarters().duration(Laboratory), 1);
    c.restore(Quarters).expect("order");
    let d = c
        .districts()
        .iter()
        .find(|d| c.incident(d.id).is_some())
        .expect("district")
        .id;
    let m = c.launch(d).expect("launch");
    assert_eq!(c.restore(Laboratory), Err(CityError::MissionUnderway));
    let mut report = mission_report(&m.start(), m.context);
    report.outcome = Some(Outcome::SquadWon);
    report.soldiers = m
        .lineup
        .into_iter()
        .flat_map(|l| l.members())
        .map(|s| sim::soldiers::Service::returned(s, 0, false))
        .collect();
    assert!(
        c.debrief(&report)
            .expect("return")
            .contains(&CityEvent::RoomOpened(Quarters))
    );
    let before_lab = c.funding();
    c.restore(Laboratory).expect("order");
    assert_eq!(c.funding(), before_lab - 60);
    c.wait().expect("day");
    assert_eq!(
        c.headquarters().status(Laboratory, c.day()),
        RoomStatus::Open
    );
    let before = c.clone();
    assert_eq!(c.restore(Containment), Err(CityError::InsufficientFunds));
    assert_eq!(c, before);
    while c.funding() < Containment.price() {
        c.wait().expect("grant");
    }
    c.restore(Containment).expect("order");
    c.wait().expect("day");
    assert_eq!(
        c.headquarters().status(Containment, c.day()),
        RoomStatus::Open
    );
}

#[test]
fn district_services_and_crowds_follow_the_address() {
    use Building::*;
    use sim::grid::{EmbeddedSystem::*, Surface};
    let p = |x, y| GridPos { x, y, z: 0 };
    for (site, systems, wet, locals, staff, routines) in [
        (Senate, [PowerConduit, PowerConduit, WaterMain], 1, 3, 2, 0),
        (Pax, [WaterMain, PowerConduit, WaterMain], 13, 2, 4, 0),
        (Amarant, [WaterMain, GasLine, WaterMain], 0, 5, 2, 5),
        (Skyward, [GasLine, GasLine, PowerConduit], 0, 7, 2, 7),
    ] {
        let location = site.locations().next().expect("public entrance");
        let state = location.mission(site.owner(FactionId(1)), 0, 7);
        let grid = state.grid();
        for (x, system) in [7, 8, 16].into_iter().zip(systems) {
            assert_eq!(
                grid.get(p(x, 4)).and_then(|c| c.embedded).map(|e| e.system),
                Some(system)
            );
        }
        assert_eq!(
            (0..24)
                .filter(|&x| grid.surface(p(x, 3)) == Some(Surface::Water))
                .count(),
            wet
        );
        let people = state.battle().expect("incident").crowd().present();
        assert_eq!(people.len(), locals + staff);
        assert_eq!(people.iter().filter(|c| c.pos().z == 1).count(), staff);
        assert_eq!(
            people.iter().filter(|c| c.home().is_some()).count(),
            routines
        );
    }
}

#[test]
fn every_section_can_host_each_objective_and_a_visiting_team() {
    use sim::{
        civilians::CivilianId,
        objectives::{STAFF, Task},
        sites::CAISSON,
    };
    for building in Building::all() {
        for location in building.locations() {
            assert!(!location.section().is_empty());
            assert!(!location.neighbourhood().is_empty());
            let mut variants = BTreeSet::new();
            let mut routes = None;
            let mut fixtures = None;
            for task in Task::ALL {
                let state =
                    location.operation(building.owner(FactionId(1)), 0, 123, task, Some(CAISSON));
                assert!(variants.insert(state_hash(&state)));
                assert_eq!(
                    fixtures
                        .get_or_insert_with(|| state.grid().fixtures().to_vec())
                        .as_slice(),
                    state.grid().fixtures(),
                    "wiring changed with contract at {}",
                    location.key()
                );
                let battle = state.battle().expect("battle");
                let cover = battle.protection().expect("premises contract");
                assert_eq!(cover.tier, location.area().protection());
                assert_eq!(
                    cover.occupant.is_some(),
                    cover.tier != sim::policing::Tier::CivicMinimum
                );
                if let Some(id) = cover.occupant {
                    assert_eq!(
                        battle.crowd().get(id).unwrap().affiliation(),
                        sim::civilians::Affiliation::Public
                    );
                }
                assert_eq!(battle.outcome(), None);
                let start = battle.unit(UnitId(1)).expect("entry").pos();
                let paths =
                    routes.get_or_insert_with(|| reachable(state.grid(), start, 10000, |_| false));
                let mut occupants = BTreeSet::new();
                for p in battle
                    .unit_ids()
                    .into_iter()
                    .filter_map(|id| battle.unit(id))
                    .map(|u| u.pos())
                    .chain(battle.crowd().present().iter().map(|c| c.pos()))
                {
                    assert!(
                        occupants.insert(p) && (p == start || paths.contains_key(&p)),
                        "occupant {p:?} at {}",
                        location.key()
                    );
                }
                let markers = battle.objective().markers(battle);
                if task == Task::Investigation {
                    assert_eq!(
                        markers.iter().map(|p| p.z).collect::<Vec<_>>(),
                        [0, location.levels() - 1]
                    );
                }
                if task == Task::Infiltration {
                    assert_eq!(
                        markers[0].z,
                        if location.wing() == Wing::Service {
                            location.levels() - 1
                        } else {
                            0
                        }
                    );
                    assert!(paths.contains_key(&sim::objectives::EXIT));
                }
                assert_eq!(
                    markers.len(),
                    match task {
                        Task::Combat => 0,
                        Task::Investigation => 2,
                        Task::Evacuation => 4,
                        _ => 1,
                    }
                );
                let mut targets = BTreeSet::new();
                for p in markers {
                    assert!(
                        targets.insert(p)
                            && paths.contains_key(&p)
                            && is_standable(state.grid(), p),
                        "{} {task:?}",
                        location.key()
                    );
                }
                for id in [STAFF, CivilianId(90), CivilianId(91)] {
                    let p = battle.crowd().get(id).expect("staff").pos();
                    assert!(is_standable(state.grid(), p), "{} {p:?}", location.key());
                }
            }
        }
    }
}

#[test]
fn outside_crews_follow_their_interests_and_act_without_dispatch() {
    use sim::{
        city::CityEvent,
        civilians::{CivilianId, Movement},
        factions::TEAMS,
        prototype_map::BIOTECH_HOUSE,
        sites::{CAISSON, PANORAMA},
    };
    let (mut c, _) = Campaign::prototype();
    let mut deployments = BTreeSet::new();
    let mut last = BTreeSet::new();
    for _ in 0..200 {
        let mut busy = BTreeSet::new();
        for event in c.wait().expect("day") {
            if let CityEvent::TeamSent(order) = event {
                assert_ne!(order.host, order.faction);
                assert!(busy.insert(order.faction));
                assert!(!last.contains(&order.faction));
                deployments.insert(order.faction);
                assert_eq!(c.relation(order.host, order.faction), order.relation);
                let mut fork = c.clone();
                let plan = fork
                    .launch(order.location.building().district())
                    .expect("join");
                assert_eq!(plan.team, Some(order.faction));
                let state = plan.start();
                let crowd = state.battle().expect("crew").crowd();
                match order.faction {
                    sim::sites::PAX => {
                        assert!(crowd.get(CivilianId(90)).is_none());
                        assert_eq!(
                            state
                                .battle()
                                .unwrap()
                                .living(sim::battle::Side::Faction(order.faction)),
                            2
                        );
                    }
                    PANORAMA => assert!(crowd.has_press()),
                    CAISSON | BIOTECH_HOUSE => assert_eq!(
                        crowd.get(CivilianId(1)).expect("resident").movement(),
                        Movement::Evacuating
                    ),
                    _ => assert_eq!(
                        crowd.get(CivilianId(90)).expect("team").affiliation(),
                        sim::civilians::Affiliation::Faction(order.faction)
                    ),
                }
            }
        }
        last = busy;
    }
    assert_eq!(deployments, TEAMS.into_iter().collect());
}

#[test]
fn five_sections_have_distinct_entrances_upper_routes_and_evidence_pairs() {
    use sim::objectives::Task;
    let mut entries = BTreeSet::new();
    let mut decks = BTreeSet::new();
    let mut evidence = BTreeSet::new();
    let mut patrols = BTreeSet::new();
    for area in [
        Area::Assembly,
        Area::Glasshouse,
        Area::Tunnels,
        Area::Residence,
        Area::Market,
    ] {
        let wing = if area == Area::Market {
            Wing::Service
        } else {
            Wing::Front
        };
        let site = Building::all()
            .flat_map(Building::locations)
            .find(|l| l.area() == area && l.wing() == wing)
            .expect("example");
        let owner = site.building().owner(FactionId(1));
        let state = site.operation(owner, 0, 11, Task::Investigation, None);
        let b = state.battle().expect("battle");
        let revisited = site.operation(owner, 0, 99, Task::Evacuation, Some(sim::sites::PANORAMA));
        assert!(state.grid().iter().eq(revisited.grid().iter()));
        assert_eq!(state.grid().exits(), revisited.grid().exits());
        for (p, _) in state.grid().iter() {
            assert_eq!(state.grid().surface(p), revisited.grid().surface(p));
        }
        assert!(
            entries.insert(b.unit(UnitId(1)).expect("agent").pos()),
            "{}",
            site.key()
        );
        assert!(
            decks.insert(
                state
                    .grid()
                    .iter()
                    .filter(|(p, c)| p.z == 1 && c.is_some())
                    .map(|(p, _)| p)
                    .collect::<Vec<_>>()
            )
        );
        assert!(evidence.insert(b.objective().markers(b)));
        assert!(
            patrols.insert(
                b.patrols()
                    .flat_map(|beat| beat.beat().iter().copied())
                    .collect::<Vec<_>>()
            )
        );
        assert!(site.address().contains(&site.floor_label(0)));
    }
}

#[test]
fn independent_teams_share_initiative_but_keep_their_own_assignments() {
    use sim::{
        battle::{Assignment, Side},
        city::ResponseRules,
        factions::Progress,
        objectives::{STAFF, Task},
        prototype_map::BIOTECH_HOUSE,
        sites::PAX,
    };
    let (mut city, _) = Campaign::prototype();
    let district = city
        .districts()
        .iter()
        .find(|d| city.incident(d.id).is_some())
        .expect("case")
        .id;
    let mut plan = city.launch(district).expect("mission");
    plan.context.district_owner = BIOTECH_HOUSE;
    plan.team = Some(PAX);
    plan.task = Task::Evacuation;
    plan.seed = 17;
    for site in Building::Amarant.locations() {
        plan.location = site;
        plan.response = ResponseRules::Coverage;
        let old = plan.start();
        let visitors = old.battle().expect("historical mission");
        assert!(visitors.responders().is_empty());
        assert!(
            visitors
                .crowd()
                .get(sim::civilians::CivilianId(90))
                .is_some()
        );
        plan.response = ResponseRules::CURRENT;
        let mut state = plan.start();
        let b = state.battle().expect("mission");
        let g = state.grid();
        assert_eq!(b.active(), visitors.active());
        assert_eq!(
            sim::fog::squad_view(g, b),
            sim::fog::squad_view(old.grid(), visitors)
        );
        assert_eq!(
            b.crowd().present().len() + 2,
            visitors.crowd().present().len()
        );
        let guard = site.area() != Area::Beds;
        assert_eq!(b.responders().len(), 1 + usize::from(guard), "{site:?}");
        let mut taken = BTreeSet::new();
        for t in b.responders() {
            let side = Side::Faction(t.faction);
            assert!(!side.hostile_to(Side::Squad));
            assert!(!Side::Squad.hostile_to(side));
            assert!(Side::Enemy.hostile_to(side));
            assert_eq!(b.living(side), 2);
            for id in t.members() {
                assert!(b.queue_ids().any(|who| who == id));
                assert_eq!(b.ap(id), 0);
                let p = b.unit(id).expect("member").pos();
                assert!(
                    taken.insert(p) && is_standable(g, p) && !g.is_exit(p),
                    "{site:?} {p:?}"
                );
            }
            match t.assignment {
                Assignment::Protection => assert_eq!(
                    t.target(g, b),
                    b.protection().expect("paid").occupant,
                    "{site:?}"
                ),
                Assignment::StaffSafety => {
                    assert_eq!(t.progress, Progress::Assigned);
                    assert_eq!(t.target(g, b), None);
                    assert_eq!(t.faction, BIOTECH_HOUSE);
                    assert!(b.crowd().get(STAFF).is_some());
                }
                Assignment::HoldExit => panic!("nobody asked an ally for officers"),
            }
        }
        let mut log = Vec::new();
        for _ in 0..20 {
            let battle = state.battle().expect("battle");
            if battle.round_number() > 1 {
                break;
            }
            let actor = battle
                .active()
                .and_then(|id| battle.unit(id))
                .expect("active");
            assert!(!matches!(actor.side(), Side::Faction(_)));
            let command = Command::Battle(Order::EndTurn);
            apply(&mut state, &command).expect("pass");
            log.push(command);
        }
        let after = state.battle().expect("played");
        assert_eq!(after.round_number(), 2);
        if guard {
            let team = &after.responders()[1];
            assert_eq!(team.progress, Progress::Assigned, "{site:?}");
            assert!(team.members().all(|id| after.ap(id) == sim::ap::TURN_AP));
        }
        let report = mission_report(&state, plan.context);
        assert_eq!(report.teams.len(), after.responders().len());
        assert_eq!(report.outcome, None);
        assert_eq!(
            state_hash(&sim::replay::replay(plan.start(), &log)),
            state_hash(&state)
        );
    }
}

#[test]
fn a_section_patrol_has_one_pistol_and_creatures_have_none() {
    use sim::battle::{ARMED_PATROL, Side, UnitKind};
    let plan = sim::city::prototype_districts();
    assert!(!plan.is_empty());
    let (campaign, _) = sim::city::Campaign::prototype();
    let mut seen = 0;
    for district in plan {
        let mut campaign = campaign.clone();
        let Ok(mission) = campaign.launch(district.id) else {
            continue;
        };
        let state = mission.start();
        let battle = state.battle().unwrap();
        assert!(battle.uses_cover());
        let armed: Vec<_> = battle
            .units()
            .filter(|u| u.side() == Side::Enemy && u.weapon().is_some())
            .collect();
        assert_eq!(armed.len(), ARMED_PATROL);
        assert!(armed.iter().all(|u| u.kind() == UnitKind::Standard));
        let old = state.without_cover_seeking();
        let old = old.battle().unwrap();
        assert!(!old.uses_cover());
        assert!(
            old.units()
                .all(|u| u.side() != Side::Enemy || u.weapon().is_none())
        );
        seen += 1;
    }
    assert!(seen > 0);
}
