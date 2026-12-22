//! Every sim event the squad can see gets exactly one cue, and no cue appears without an event
//! (docs/design/interface/tactical-ux.md, "Combat log"). Callouts are still a proposal, so today
//! the cue is the combat log line that `combat_log::line_for` writes for the event.
//!
//! The check runs each command twice: once on a copy of the state through
//! `sim::events::apply_with_events`, which gives the raw event list, and once through
//! `BattleSim::send`, the game's only command path. The lines `send` adds must be the raw events'
//! lines, in order, with nothing extra. An event may go without a line only when the squad could
//! not see it, and then it must go without one, so the log never gives away an enemy out of sight.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use megacity_tactics::battle_view::BattleSim;
use megacity_tactics::combat_log::line_for;
use sim::battle::{Battle, Command, CoverImpact, Side, Unit};
use sim::city::MissionPlan;
use sim::enemy_ai::plan_turn;
use sim::events::{Event, apply_with_events};
use sim::factions::{FieldTeam, Progress};
use sim::grid::{FactionId, Fixture, GridPos, PartKind};
use sim::prototype_map::{DISTRICT_OWNER, prototype_mission};
use sim::replay::{Command as SimCommand, state_hash};
use sim::soldiers::{Knack, Knacks, Lineup, Soldier, SoldierId};
use sim::turn::UnitId;

/// The number of `Event` variants. `variant` below matches every one, so a new variant does not
/// compile until it has a name there, and then fails `every_event_kind_has_its_own_line` until
/// it has a sample and this count is raised.
const VARIANTS: usize = 25;

fn variant(event: &Event) -> (usize, &'static str) {
    match event {
        Event::TerrainMiss { .. } => (0, "TerrainMiss"),
        Event::Displaced { .. } => (1, "Displaced"),
        Event::Slam { .. } => (2, "Slam"),
        Event::Rail { .. } => (3, "Rail"),
        Event::Bleeding { .. } => (4, "Bleeding"),
        Event::Stabilised { .. } => (5, "Stabilised"),
        Event::Woke { .. } => (6, "Woke"),
        Event::Moved { .. } => (7, "Moved"),
        Event::Vented { .. } => (8, "Vented"),
        Event::Watching { .. } => (9, "Watching"),
        Event::Reaction { .. } => (10, "Reaction"),
        Event::Hit { .. } => (11, "Hit"),
        Event::Killed { .. } => (12, "Killed"),
        Event::KnockedDown { .. } => (13, "KnockedDown"),
        Event::Missed { .. } => (14, "Missed"),
        Event::HitCover(_) => (15, "HitCover"),
        Event::ShotPart(_) => (16, "ShotPart"),
        Event::StrayPart(_) => (17, "StrayPart"),
        Event::StrayCivilian { .. } => (18, "StrayCivilian"),
        Event::StrayUnit { .. } => (19, "StrayUnit"),
        Event::Operated { .. } => (20, "Operated"),
        Event::Visitors(_) => (21, "Visitors"),
        Event::HaymakerMiss { .. } => (22, "HaymakerMiss"),
        Event::Prone { .. } => (23, "Prone"),
        Event::Stood { .. } => (24, "Stood"),
    }
}

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn wall(at: GridPos) -> CoverImpact {
    CoverImpact {
        at,
        kind: PartKind::Wall,
        damage: 3,
        destroyed: false,
        released: None,
    }
}

/// One event of each kind, as a standard squad unit and enemy would cause it.
fn samples() -> Vec<Event> {
    let (s, e) = (UnitId(1), UnitId(2));
    vec![
        Event::TerrainMiss {
            unit: s,
            at: at(3, 3),
        },
        Event::Displaced {
            from: at(1, 1),
            to: at(1, 2),
            damage: 0,
        },
        Event::Slam {
            at: at(1, 2),
            damage: 2,
        },
        Event::Rail { at: at(2, 2) },
        Event::Bleeding { unit: s },
        Event::Stabilised { unit: s, target: e },
        Event::Woke { unit: s },
        Event::Moved {
            unit: s,
            to: at(0, 1),
        },
        Event::Vented { unit: e },
        Event::Watching { unit: s },
        Event::Reaction {
            unit: s,
            target: e,
            at: at(4, 4),
            chance: 60,
        },
        Event::Hit {
            attacker: s,
            target: e,
            damage: 4,
        },
        Event::Killed { unit: e },
        Event::KnockedDown { unit: e },
        Event::Missed {
            attacker: s,
            target: e,
        },
        Event::HitCover(wall(at(2, 0))),
        Event::ShotPart(wall(at(2, 1))),
        Event::StrayPart(wall(at(2, 3))),
        Event::StrayCivilian { at: at(5, 5) },
        Event::StrayUnit {
            at: at(5, 4),
            target: e,
            damage: 3,
            friendly: false,
        },
        Event::Operated {
            unit: s,
            fixture: Fixture::Door,
        },
        Event::Visitors(FieldTeam {
            faction: FactionId(2),
            progress: Progress::Assigned,
        }),
        Event::HaymakerMiss { unit: e },
        Event::Prone { unit: e },
        Event::Stood { unit: e },
    ]
}

/// Every kind of event has a line, and no two kinds share one, so the player can tell them apart.
#[test]
fn every_event_kind_has_its_own_line() {
    let units = vec![
        Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(4, 4), 10, 1),
    ];
    let mut lines: BTreeMap<String, &str> = BTreeMap::new();
    let mut kinds = BTreeSet::new();
    for event in samples() {
        let (slot, name) = variant(&event);
        assert!(slot < VARIANTS, "raise VARIANTS for {name}");
        assert!(kinds.insert(slot), "two samples of {name}");
        let line = line_for(&event, &units);
        assert!(!line.trim().is_empty(), "{name} has an empty line");
        if let Some(other) = lines.insert(line.clone(), name) {
            panic!("{name} and {other} both read {line:?}");
        }
    }
    assert_eq!(kinds.len(), VARIANTS, "every event kind needs a sample");
}

/// Lines the game writes that do not come from a sim event. Each is a gap in the event list:
/// the game reads the change from the state instead.
fn known_non_event_line(line: &str, command: Command) -> bool {
    let unit_tag = |s: &str| {
        s.strip_prefix('S')
            .is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
    };
    // Civilian casualty and carry changes, from comparing the crowd before and after.
    let civilian = line
        .strip_prefix('C')
        .and_then(|rest| rest.split_once(" · "));
    if civilian.is_some_and(|(n, _)| n.chars().all(|c| c.is_ascii_digit())) {
        return true;
    }
    match command {
        Command::PullCivilian { unit, .. } => line.starts_with(&format!("S{} pulled C", unit.0)),
        Command::CarryCivilian { unit, .. } => {
            line.starts_with(&format!("S{} picked up C", unit.0))
        }
        Command::Trial { .. } => line.split_once(" · ").is_some_and(|(s, _)| unit_tag(s)),
        _ => false,
    }
}

/// Whether the squad could not see `event`, judged on the view before the command. Such an event
/// gets no line, so the log never gives away an enemy out of sight; any other event must get one.
/// An enemy that steps into view during the command counts as seen for the rest of it, so a guard
/// shot that kills it as it appears is reported.
fn hidden(event: &Event, view: &BTreeSet<GridPos>, units: &[Unit], events: &[Event]) -> bool {
    let stepped_into_view = |id: UnitId| {
        events
            .iter()
            .any(|e| matches!(e, Event::Moved { unit, to } if *unit == id && view.contains(to)))
    };
    let unseen_unit = |id: UnitId| {
        units.iter().find(|u| u.id() == id).is_some_and(|u| {
            u.side() == Side::Enemy
                && !u.cells().any(|p| view.contains(&p))
                && !stepped_into_view(id)
        })
    };
    match event {
        Event::Displaced { from, to, .. } => !view.contains(from) || !view.contains(to),
        Event::Slam { at, .. } | Event::StrayCivilian { at } | Event::StrayUnit { at, .. } => {
            !view.contains(at)
        }
        Event::StrayPart(part) | Event::HitCover(part) => !view.contains(&part.at),
        Event::Moved { unit, to } => unseen_unit(*unit) && !view.contains(to),
        Event::Hit {
            attacker, target, ..
        }
        | Event::Missed { attacker, target } => unseen_unit(*attacker) && unseen_unit(*target),
        Event::Killed { unit }
        | Event::HaymakerMiss { unit }
        | Event::Prone { unit }
        | Event::Stood { unit }
        | Event::Vented { unit }
        | Event::KnockedDown { unit }
        | Event::Watching { unit }
        | Event::TerrainMiss { unit, .. } => unseen_unit(*unit),
        _ => false,
    }
}

#[derive(Default)]
struct Tally {
    /// Event kinds that reached the log at least once.
    shown: BTreeSet<&'static str>,
    /// Lines from `known_non_event_line`.
    non_event: usize,
    accepted: usize,
}

/// Send `command` through the game and check its new log lines against the raw events.
fn send_and_check(sim: &mut BattleSim, command: Command, tally: &mut Tally) -> bool {
    let battle: Battle = sim.battle().expect("a battle is running").clone();
    let units: Vec<Unit> = battle.units().cloned().collect();
    let view = sim::fog::squad_view(sim.state().grid(), &battle);
    let mut copy = sim.state().clone();
    let raw = apply_with_events(&mut copy, &SimCommand::Battle(command));

    let start = sim.combat_log().all().len();
    sim.send(command);
    let new = sim.combat_log().all()[start..].to_vec();
    assert_eq!(
        state_hash(&copy),
        state_hash(sim.state()),
        "the copy and the game diverged on {command:?}"
    );

    let Ok(raw) = raw else {
        assert!(new.is_empty(), "a refused {command:?} wrote {new:?}");
        return false;
    };
    tally.accepted += 1;

    // Walk the new lines in order. Each must be the next raw event's line, or a known line from
    // outside the event list. Raw events passed over were left out of the log.
    let mut shown = vec![false; raw.len()];
    let mut next = 0;
    for line in &new {
        if let Some(k) = (next..raw.len()).find(|&k| line_for(&raw[k], &units) == *line) {
            shown[k] = true;
            next = k + 1;
        } else {
            assert!(
                known_non_event_line(line, command),
                "cue without an event after {command:?}: {line:?}\nevents: {raw:?}"
            );
            tally.non_event += 1;
        }
    }
    for (event, shown) in raw.iter().zip(shown) {
        let name = variant(event).1;
        if shown {
            tally.shown.insert(name);
            assert!(
                !hidden(event, &view, &units, &raw),
                "{event:?} from {command:?} was out of sight but has a cue: {new:?}"
            );
        } else {
            assert!(
                hidden(event, &view, &units, &raw),
                "{event:?} from {command:?} was in view but has no cue\nlog: {new:?}"
            );
        }
    }
    true
}

/// Play the Pump Street mission with the enemy planner moving both sides, checking every
/// command. Returns what was seen.
fn self_play(seed: u64, limit: usize, tally: &mut Tally) {
    let mut sim = BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, seed));
    let mut plan: VecDeque<Command> = VecDeque::new();
    for _ in 0..limit {
        let Some(battle) = sim.battle() else { break };
        if battle.outcome().is_some() {
            break;
        }
        if plan.is_empty() {
            plan = plan_turn(sim.state().grid(), battle).into();
            if plan.back() != Some(&Command::EndTurn) {
                plan.push_back(Command::EndTurn);
            }
        }
        let Some(command) = plan.pop_front() else {
            break;
        };
        if !send_and_check(&mut sim, command, tally) {
            // The plan was made before a reaction or a refusal changed things. Pass the turn.
            plan = VecDeque::from([Command::EndTurn]);
        }
    }
}

#[test]
fn every_seen_event_in_a_played_mission_gets_exactly_one_line() {
    let mut tally = Tally::default();
    for seed in 1..=6 {
        self_play(seed, 600, &mut tally);
    }
    assert!(
        tally.accepted > 100,
        "too few commands ran: {}",
        tally.accepted
    );
    for kind in ["Moved", "Hit"] {
        assert!(tally.shown.contains(kind), "no {kind} was logged");
    }
    // Shown so the run reports its coverage with `--nocapture`.
    println!(
        "accepted {} commands; logged kinds {:?}; non-event lines {}",
        tally.accepted, tally.shown, tally.non_event
    );
}

/// A small seeded generator, so a failing run can be repeated from its seed.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Cells within `radius` of `from` (any direction, one level up or down), inside the map.
fn near(sim: &BattleSim, from: GridPos, radius: u16) -> Vec<GridPos> {
    let (w, d, h) = sim.state().grid().dims();
    let mut cells = Vec::new();
    for z in from.z.saturating_sub(1)..=from.z.saturating_add(1).min(h.saturating_sub(1)) {
        for y in from.y.saturating_sub(radius)..=from.y.saturating_add(radius).min(d - 1) {
            for x in from.x.saturating_sub(radius)..=from.x.saturating_add(radius).min(w - 1) {
                let cell = GridPos { x, y, z };
                if cell != from {
                    cells.push(cell);
                }
            }
        }
    }
    cells
}

/// Every command the active unit might try, grouped so that a random pick reaches the rarer
/// verbs as often as movement.
fn candidates(sim: &BattleSim) -> Vec<Vec<Command>> {
    use sim::fog::Facing;
    let Some(battle) = sim.battle() else {
        return vec![];
    };
    let Some(me) = battle.active().and_then(|id| battle.unit(id)) else {
        return vec![vec![Command::EndTurn]];
    };
    let (unit, pos) = (me.id(), me.pos());
    let close = near(sim, pos, 1);
    let reach = near(sim, pos, 3);
    let mut groups = vec![
        close.iter().map(|&to| Command::Move { unit, to }).collect(),
        battle
            .units()
            .filter(|u| u.id() != unit)
            .flat_map(|u| {
                let target = u.id();
                [
                    Command::Shoot { unit, target },
                    Command::QuickShot { unit, target },
                    Command::AimedShot { unit, target },
                    Command::Attack { unit, target },
                    Command::Stabilise { unit, target },
                ]
            })
            .collect(),
        reach
            .iter()
            .flat_map(|&at| {
                [
                    Command::ShootPart { unit, at },
                    Command::TerrainShot { unit, at },
                    Command::AttackPart { unit, at },
                    Command::Interact { unit, at },
                    Command::Shove { unit, at },
                    Command::Drop { unit, to: at },
                ]
            })
            .collect(),
        close
            .iter()
            .flat_map(|&deck| {
                near(sim, deck, 1).into_iter().flat_map(move |to| {
                    [
                        Command::BreakRail { unit, deck, to },
                        Command::ShootRail { unit, deck, to },
                    ]
                })
            })
            .collect(),
        battle
            .crowd()
            .present()
            .iter()
            .flat_map(|c| {
                let civilian = c.id();
                [
                    Command::PullCivilian { unit, civilian },
                    Command::CarryCivilian { unit, civilian },
                    Command::Evacuate { unit, civilian },
                    Command::StabiliseCivilian { unit, civilian },
                ]
            })
            .chain(
                close
                    .iter()
                    .map(|&to| Command::SetDownCivilian { unit, to }),
            )
            .collect(),
        vec![
            Command::Watch { unit },
            Command::KnockDown { unit },
            Command::Ignite { unit },
            Command::Delay { unit },
            Command::Turn {
                unit,
                facing: Facing::South,
            },
        ],
    ];
    groups.retain(|g: &Vec<Command>| !g.is_empty());
    groups
}

/// Play random accepted commands for whichever unit is active, checking each one.
fn fuzz(mut sim: BattleSim, seed: u64, limit: usize, tally: &mut Tally) {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..limit {
        if sim.battle().is_none_or(|b| b.outcome().is_some()) {
            break;
        }
        let groups = candidates(&sim);
        let mut chosen = Command::EndTurn;
        for _ in 0..40 {
            let group = &groups[rng.below(groups.len())];
            let command = group[rng.below(group.len())];
            let mut copy = sim.state().clone();
            if sim::replay::apply(&mut copy, &SimCommand::Battle(command)).is_ok() {
                chosen = command;
                break;
            }
        }
        send_and_check(&mut sim, chosen, tally);
    }
}

type Start = Box<dyn Fn() -> BattleSim>;

/// The Pump Street mission, every study and every standalone section.
fn starts() -> Vec<(&'static str, Start)> {
    use megacity_tactics::playtest::{Study, sections};
    let fresh = || BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, 1));
    let mut out: Vec<(&'static str, Start)> = vec![("pump street", Box::new(fresh))];
    for (name, study) in [
        ("stoker", Study::Stoker),
        ("large stoker", Study::LargeStoker),
        ("bulwark", Study::Bulwark),
        ("orchard", Study::Orchard),
    ] {
        out.push((
            name,
            Box::new(move || {
                let mut sim = fresh();
                sim.launch_study(study);
                sim
            }),
        ));
    }
    for (name, plan) in sections() {
        out.push((
            name,
            Box::new(move || {
                let mut sim = fresh();
                sim.launch(plan);
                sim
            }),
        ));
        // The same section with an enlisted squad, who bleed out instead of dying, and a
        // visiting crew (ADR 0027, 0034).
        out.push((
            name,
            Box::new(move || {
                let mut sim = fresh();
                sim.launch(MissionPlan {
                    lineup: Some(lineup()),
                    team: Some(sim::sites::PANORAMA),
                    ..plan
                });
                sim
            }),
        ));
    }
    out
}

fn lineup() -> Lineup {
    lineup_with(Default::default())
}

/// A full lineup of agents who each have the Medic knack, so a stabilised patient wakes at once.
fn medics() -> Lineup {
    let medic = Knack::ALL.map(|k| if k == Knack::Medic { k.threshold() } else { 0 });
    lineup_with(Knacks::checked(medic).expect("one knack is within the cap"))
}

fn lineup_with(knacks: Knacks) -> Lineup {
    let soldier = |id| Soldier {
        id: SoldierId(id),
        aim: 2,
        reflex: 0,
        toughness: 0,
        credit: 0,
        knacks,
        proficiency: Default::default(),
    };
    Lineup::checked::<{ sim::soldiers::FIELD_SIZE }>(std::array::from_fn(|i| {
        Some(soldier(i as u64 + 1))
    }))
    .expect("a full lineup is valid")
}

/// Random play on every study and standalone section, which reaches the rarer events: shoves,
/// falls, guard shots, strays, downed agents, fixtures and visiting crews.
#[test]
fn every_seen_event_in_random_play_gets_exactly_one_line() {
    let mut tally = Tally::default();
    for (name, start) in starts() {
        for seed in 1..=3 {
            let before = tally.accepted;
            fuzz(start(), seed, 250, &mut tally);
            assert!(tally.accepted > before, "{name} accepted no commands");
        }
    }
    println!(
        "accepted {} commands; logged kinds {:?}; non-event lines {}",
        tally.accepted, tally.shown, tally.non_event
    );
}

/// A deck two storeys up with rails on its open edges, an agent and an enemy on it.
fn railed_deck(seed: u64) -> BattleSim {
    use sim::grid::{MapPart, Material, TileGridBuilder};
    let part = |kind| MapPart {
        kind,
        hp: 12,
        material: Material::Metal,
        owner: Some(FactionId(1)),
        value: 5,
        embedded: None,
    };
    let cell = |x, z| GridPos { x, y: 1, z };
    let mut b = TileGridBuilder::new(9, 4, 4);
    for x in 0..9 {
        for y in 0..4 {
            b.place(GridPos { x, y, z: 0 }, part(PartKind::Floor));
        }
    }
    for x in 1..=2 {
        b.place(cell(x, 2), part(PartKind::Floor));
    }
    b.railings();
    let battle = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, cell(1, 2), 10, 10).with_weapon(sim::ranged::CARBINE),
        Unit::new(UnitId(2), Side::Enemy, cell(2, 2), 10, 4),
    ]);
    BattleSim::new(sim::replay::SimState::mission(b.build(), seed, battle, 0))
}

/// Events that random play rarely reaches: a shove into a rail, a broken rail, and an agent who
/// wakes after being stabilised.
#[test]
fn rare_events_get_exactly_one_line() {
    let mut tally = Tally::default();
    let agent = UnitId(1);
    let deck = GridPos { x: 2, y: 1, z: 2 };
    let beyond = GridPos { x: 3, y: 1, z: 2 };
    for seed in 1..=20 {
        let mut sim = railed_deck(seed);
        send_and_check(
            &mut sim,
            Command::Shove {
                unit: agent,
                at: deck,
            },
            &mut tally,
        );
        let mut sim = railed_deck(seed);
        // The agent stands on the deck's other cell and strikes the rail beyond the enemy.
        send_and_check(
            &mut sim,
            Command::BreakRail {
                unit: agent,
                deck,
                to: beyond,
            },
            &mut tally,
        );
    }

    // An enlisted agent sets themselves alight until they bleed, and an ally walks over and
    // stabilises them. Every agent is a medic, so the patient wakes at once.
    let patient = UnitId(1);
    for (_, plan) in megacity_tactics::playtest::sections() {
        let mut sim = BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, 1));
        sim.launch(MissionPlan {
            lineup: Some(medics()),
            ..plan
        });
        for _ in 0..200 {
            let Some(b) = sim.battle() else { break };
            if b.outcome().is_some() || tally.shown.contains("Woke") {
                break;
            }
            let down = b.unit(patient).and_then(|u| u.down());
            let active = b.active();
            let command = match (down, active) {
                (None, Some(id)) if id == patient => {
                    send_and_check(&mut sim, Command::Ignite { unit: patient }, &mut tally);
                    Command::EndTurn
                }
                (Some(sim::soldiers::Down::Bleeding(_)), Some(id))
                    if b.unit(id).is_some_and(|u| u.side() == Side::Squad) =>
                {
                    let at = b
                        .unit(patient)
                        .map(Unit::pos)
                        .expect("the patient is on the map");
                    let mut commands = megacity_tactics::battle_input::commands_for_click(
                        sim.state().grid(),
                        b,
                        at,
                    );
                    commands.push(Command::EndTurn);
                    for command in commands {
                        if !send_and_check(&mut sim, command, &mut tally) {
                            break;
                        }
                    }
                    continue;
                }
                _ => Command::EndTurn,
            };
            if !send_and_check(&mut sim, command, &mut tally) {
                send_and_check(&mut sim, Command::EndTurn, &mut tally);
            }
        }
    }
    println!("rare events logged: {:?}", tally.shown);
    for kind in ["Slam", "Rail", "Bleeding", "Stabilised", "Woke"] {
        assert!(tally.shown.contains(kind), "no {kind} was logged");
    }
}
