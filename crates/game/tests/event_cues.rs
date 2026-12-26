//! Every sim event the squad can see gets exactly one cue, and no cue appears without an event
//! (docs/design/interface/tactical-ux.md, "Combat log"). Here the
//! cue is the combat log line that `combat_log::line_for` writes for the event. Callouts have
//! their own tests beside `battle_view/callouts.rs`.
//!
//! The check runs each command twice: once on a copy of the state through
//! `sim::events::apply_with_events`, which gives the raw event list, and once through
//! `BattleSim::send`, the game's only command path. The lines `send` adds must be the raw events'
//! lines, in order, with nothing extra; a Vatborn throw's steps share one "thrown N tiles" line. An event may go without a line only when the squad could
//! not see it, and then it must go without one, so the log never gives away an enemy out of sight.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use megacity_tactics::battle_view::BattleSim;
use megacity_tactics::combat_log::line_for;
use sim::battle::{Battle, Command, CoverImpact, Side, Unit};
use sim::city::MissionPlan;
use sim::enemy_ai::plan_turn;
use sim::equipment::{Item, Loadout, MainWeapon, Secondary};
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
const VARIANTS: usize = 85;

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
        Event::Drying { .. } => (25, "Drying"),
        Event::KnockedOut { .. } => (26, "KnockedOut"),
        Event::Restrained { .. } => (27, "Restrained"),
        Event::ArmourHit { .. } => (28, "ArmourHit"),
        Event::Knelt { .. } => (29, "Knelt"),
        Event::Rose { .. } => (30, "Rose"),
        Event::Threw { .. } => (31, "Threw"),
        Event::PlacedCharge { .. } => (32, "PlacedCharge"),
        Event::ChargeWentOff { .. } => (33, "ChargeWentOff"),
        Event::CivilianKnockedOut { .. } => (34, "CivilianKnockedOut"),
        Event::CivilianMissed { .. } => (35, "CivilianMissed"),
        Event::CivilianRestrained { .. } => (36, "CivilianRestrained"),
        Event::DroppedGear { .. } => (37, "DroppedGear"),
        Event::Took { .. } => (38, "Took"),
        Event::Prize { .. } => (39, "Prize"),
        Event::RaiderLeft { .. } => (40, "RaiderLeft"),
        Event::Revived { .. } => (41, "Revived"),
        Event::WaterLive { .. } => (42, "WaterLive"),
        Event::Collapsed { .. } => (43, "Collapsed"),
        Event::WalkedOut { .. } => (44, "WalkedOut"),
        Event::TookHold { .. } => (45, "TookHold"),
        Event::Freed { .. } => (46, "Freed"),
        Event::TakenAway { .. } => (47, "TakenAway"),
        Event::Sabotage { .. } => (48, "Sabotage"),
        Event::Healed { .. } => (49, "Healed"),
        Event::HealedCivilian { .. } => (50, "HealedCivilian"),
        Event::GasLeak { .. } => (51, "GasLeak"),
        Event::Sprinkler { .. } => (52, "Sprinkler"),
        Event::Swapped { .. } => (53, "Swapped"),
        Event::Climbed { .. } => (54, "Climbed"),
        Event::Sheltering { .. } => (55, "Sheltering"),
        Event::PressFollows { .. } => (56, "PressFollows"),
        Event::LiftedGoods { .. } => (57, "LiftedGoods"),
        Event::LeftGoods { .. } => (58, "LeftGoods"),
        Event::ShippedGoods { .. } => (59, "ShippedGoods"),
        Event::Tossed { .. } => (60, "Tossed"),
        Event::Dazzled { .. } => (61, "Dazzled"),
        Event::Hailed { .. } => (62, "Hailed"),
        Event::Reloaded { .. } => (63, "Reloaded"),
        Event::Dosed { .. } => (64, "Dosed"),
        Event::WoreOff { .. } => (65, "WoreOff"),
        Event::Gagged { .. } => (66, "Gagged"),
        Event::Darted { .. } => (67, "Darted"),
        Event::Flew { .. } => (68, "Flew"),
        Event::Chalked { .. } => (69, "Chalked"),
        Event::ShotDrone { .. } => (70, "ShotDrone"),
        Event::EarsRung { .. } => (71, "EarsRung"),
        Event::Dug { .. } => (72, "Dug"),
        Event::WalksOn { .. } => (73, "WalksOn"),
        Event::Stunned { .. } => (74, "Stunned"),
        Event::TurnedKey { .. } => (75, "TurnedKey"),
        Event::Sealed { .. } => (76, "Sealed"),
        Event::Projected { .. } => (77, "Projected"),
        Event::StruckStandIn { .. } => (78, "StruckStandIn"),
        Event::PlayedLitany { .. } => (79, "PlayedLitany"),
        Event::Swooped { .. } => (80, "Swooped"),
        Event::Scattered { .. } => (81, "Scattered"),
        Event::Leapt { .. } => (82, "Leapt"),
        Event::Cut { .. } => (83, "Cut"),
        Event::Stands { .. } => (84, "Stands"),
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
        Event::Threw {
            unit: s,
            at: at(3, 3),
        },
        Event::PlacedCharge {
            unit: s,
            at: at(3, 3),
        },
        Event::ChargeWentOff { at: at(3, 3) },
        Event::DroppedGear {
            unit: e,
            at: at(3, 3),
        },
        Event::Took {
            unit: s,
            item: Item::Main(MainWeapon::MarksmanRifle),
            left: Some(Item::Main(MainWeapon::Carbine)),
        },
        Event::Prize {
            prize: sim::battle::raid::Prize::Captive,
            custody: sim::battle::raid::Custody::Taken {
                by: e,
                at: at(3, 3),
            },
        },
        Event::RaiderLeft { unit: e },
        Event::Displaced {
            from: at(1, 1),
            to: at(1, 2),
            damage: 0,
        },
        Event::Collapsed {
            at: GridPos { x: 1, y: 2, z: 1 },
            to: at(1, 2),
            kind: PartKind::Floor,
        },
        Event::Dug {
            at: at(1, 2),
            through: false,
        },
        Event::WalksOn { unit: e },
        Event::Swooped {
            unit: e,
            to: at(2, 2),
        },
        Event::Scattered {
            unit: e,
            cause: sim::events::Scatter::Fire,
        },
        Event::Leapt {
            unit: s,
            to: at(1, 0),
        },
        Event::Cut {
            unit: s,
            at: at(1, 0),
        },
        Event::Stands { unit: s },
        Event::GasLeak { at: at(1, 2) },
        Event::Sprinkler { at: at(1, 2) },
        Event::Slam {
            at: at(1, 2),
            damage: 2,
        },
        Event::Rail { at: at(2, 2) },
        Event::Bleeding { unit: s },
        Event::Stabilised { unit: s, target: e },
        Event::Revived { unit: s, target: e },
        Event::Healed {
            unit: s,
            target: e,
            hp: 4,
        },
        Event::HealedCivilian {
            unit: s,
            at: at(3, 3),
            hp: 2,
        },
        Event::WaterLive {
            at: at(3, 3),
            cells: 3,
        },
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
        Event::ArmourHit {
            unit: s,
            soaked: 3,
            left: 0,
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
        Event::Drying {
            unit: e,
            remaining: 1,
        },
        Event::KnockedOut { unit: e },
        Event::Restrained { unit: s, target: e },
        Event::Knelt { unit: s },
        Event::Rose { unit: s },
        Event::Swapped { unit: s, target: e },
        Event::Climbed {
            unit: s,
            to: GridPos { x: 1, y: 2, z: 1 },
        },
        Event::Sheltering {
            unit: s,
            at: at(1, 0),
        },
        Event::PressFollows {
            unit: s,
            at: at(1, 0),
        },
        Event::Stunned {
            unit: s,
            at: at(1, 0),
            people: 1,
        },
        Event::TurnedKey {
            unit: s,
            at: at(1, 0),
            flow: sim::grid::Flow::Flood,
        },
        Event::Tossed {
            unit: s,
            at: at(3, 3),
            item: sim::equipment::Belt::DecoySpeaker,
        },
        Event::Dazzled { unit: e },
        Event::EarsRung { unit: s },
        Event::Hailed { unit: s, people: 2 },
        Event::Reloaded { unit: s },
        Event::Dosed { unit: s },
        Event::WoreOff { unit: s, hp: 2 },
        Event::Gagged {
            unit: s,
            at: at(1, 0),
        },
        Event::Darted {
            attacker: s,
            target: e,
            asleep: true,
        },
        Event::Flew {
            unit: s,
            to: at(1, 0),
        },
        Event::ShotDrone {
            attacker: e,
            owner: s,
            at: at(1, 0),
            down: true,
        },
        Event::Sealed {
            unit: s,
            at: at(1, 0),
            latch: sim::grid::Latch::Lock,
        },
        Event::Projected {
            unit: s,
            at: at(1, 0),
        },
        Event::StruckStandIn {
            attacker: e,
            owner: s,
            at: at(1, 0),
        },
        Event::PlayedLitany { unit: s },
        Event::Chalked {
            unit: s,
            at: at(1, 0),
        },
        Event::WalkedOut { unit: e },
        Event::TookHold {
            unit: e,
            at: at(1, 0),
        },
        Event::Freed { at: at(1, 0) },
        Event::TakenAway { unit: e },
        Event::LiftedGoods {
            unit: e,
            at: at(1, 0),
        },
        Event::LeftGoods { at: at(1, 0) },
        Event::ShippedGoods { unit: e },
        Event::Sabotage {
            unit: e,
            at: at(1, 0),
            burst: true,
        },
        Event::CivilianKnockedOut { at: at(1, 0) },
        Event::CivilianMissed {
            unit: s,
            at: at(1, 0),
        },
        Event::CivilianRestrained {
            unit: s,
            at: at(1, 0),
        },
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
/// the game reads the change from the state or writes it straight from the command.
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
        // Agent rescue and withdrawal (ADR 0037).
        Command::CarryAgent { unit, target } => {
            line == format!("S{} picked up S{}", unit.0, target.0)
        }
        Command::SetDownAgent { unit, .. } => line == format!("S{} set their patient down", unit.0),
        Command::Extract { unit } => line == format!("S{} extracted", unit.0),
        Command::Secure { .. } => line == "Field recovered",
        Command::Abandon { .. } => line == "Operation abandoned",
        _ if line.starts_with("Gunfire to the ")
            || line.starts_with("Blast chain · ")
            || line.starts_with("Fear · ")
            || line.starts_with("Civilian harm · ") =>
        {
            true
        }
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
    // A guard only fires at what it sees, so its target is in view by then, even if the move
    // itself opened the line of sight.
    let shot_by_guard = |id: UnitId| {
        events
            .iter()
            .any(|e| matches!(e, Event::Reaction { target, .. } if *target == id))
    };
    match event {
        Event::Displaced { from, to, .. } => !view.contains(from) || !view.contains(to),
        Event::Collapsed { at, to, .. } => !view.contains(at) && !view.contains(to),
        Event::GasLeak { at }
        | Event::Sprinkler { at }
        | Event::Slam { at, .. }
        | Event::StrayCivilian { at }
        | Event::StrayUnit { at, .. } => !view.contains(at),
        Event::StrayPart(part) | Event::HitCover(part) => !view.contains(&part.at),
        Event::Moved { unit, to } | Event::Swooped { unit, to } => {
            unseen_unit(*unit) && !view.contains(to)
        }
        Event::Sabotage { unit, at, .. } => unseen_unit(*unit) && !view.contains(at),
        Event::TookHold { at, .. }
        | Event::Freed { at }
        | Event::LiftedGoods { at, .. }
        | Event::LeftGoods { at } => !view.contains(at),
        Event::Hit {
            attacker, target, ..
        }
        | Event::Missed { attacker, target } => unseen_unit(*attacker) && unseen_unit(*target),
        Event::Killed { unit }
        | Event::KnockedOut { unit }
        | Event::Woke { unit }
        | Event::Drying { unit, .. }
        | Event::Scattered { unit, .. }
        | Event::HaymakerMiss { unit }
        | Event::Prone { unit }
        | Event::Stood { unit }
        | Event::Vented { unit }
        | Event::KnockedDown { unit }
        | Event::Watching { unit }
        | Event::Knelt { unit }
        | Event::Rose { unit }
        | Event::WalkedOut { unit }
        | Event::TakenAway { unit }
        | Event::ShippedGoods { unit }
        | Event::TerrainMiss { unit, .. } => unseen_unit(*unit) && !shot_by_guard(*unit),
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
    /// Command kinds the sim accepted.
    commands: BTreeSet<String>,
}

/// A Vatborn hit throws its target one step at a time, and each step is a displacement and a
/// move. The log reports the steps on one level as a single line, "S1 thrown 2 tiles"; a fall
/// keeps its own line. Returns that line and the events it stands for.
fn thrown_steps(events: &[Event], units: &[Unit]) -> Option<(String, Vec<usize>)> {
    let target = events.iter().find_map(|event| match *event {
        Event::Hit {
            attacker, target, ..
        } if units
            .iter()
            .any(|u| u.id() == attacker && u.kind() == sim::battle::UnitKind::Vatborn) =>
        {
            Some(target)
        }
        _ => None,
    })?;
    let mut steps = Vec::new();
    for (i, event) in events.iter().enumerate() {
        match event {
            Event::Moved { unit, .. } if *unit == target => steps.push(i),
            Event::Displaced { from, to, .. }
                if from.z == to.z
                    && matches!(events.get(i + 1), Some(Event::Moved { unit, .. }) if *unit == target) =>
            {
                steps.push(i)
            }
            _ => {}
        }
    }
    let moves = events
        .iter()
        .filter(|e| matches!(e, Event::Moved { unit, .. } if *unit == target))
        .count();
    if moves == 0 {
        return None;
    }
    let side = units.iter().find(|u| u.id() == target).map(Unit::side);
    let letter = if side == Some(Side::Squad) { "S" } else { "E" };
    let suffix = if moves == 1 { "" } else { "s" };
    Some((
        format!("{letter}{} thrown {moves} tile{suffix}", target.0),
        steps,
    ))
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
    let name = format!("{command:?}");
    let name = name.split([' ', '(']).next().unwrap_or_default();
    tally.commands.insert(name.to_string());

    // Walk the new lines in order. Each must be the next raw event's line, a throw summary, or a
    // known line from outside the event list. Raw events passed over were left out of the log.
    let mut shown = vec![false; raw.len()];
    let throw = thrown_steps(&raw, &units);
    let mut next = 0;
    for line in &new {
        if let Some((summary, steps)) = &throw
            && line == summary
        {
            for &k in steps {
                shown[k] = true;
            }
        } else if let Some(k) = (next..raw.len())
            .filter(|k| throw.as_ref().is_none_or(|(_, steps)| !steps.contains(k)))
            .find(|&k| line_for(&raw[k], &units) == *line)
        {
            shown[k] = true;
            next = k + 1;
            // The final drying cue and a scattered flock's also report the death.
            if let Event::Drying { unit, remaining: 0 } | Event::Scattered { unit, .. } = raw[k]
                && raw.get(next) == Some(&Event::Killed { unit })
            {
                shown[next] = true;
                next += 1;
            }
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

/// Play a mission with the enemy planner moving both sides, checking every command.
fn self_play(mut sim: BattleSim, limit: usize, tally: &mut Tally) {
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
        let sim = BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, seed));
        self_play(sim, 600, &mut tally);
    }
    // The Vatborn winds up a haymaker beside its target and flings whoever it lands on.
    let mut sim = BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, 1));
    sim.launch_study(megacity_tactics::playtest::Study::Vatborn);
    self_play(sim, 600, &mut tally);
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
                    Command::SidearmShot { unit, target },
                    Command::Attack { unit, target },
                    Command::Subdue { unit, target },
                    Command::Restrain { unit, target },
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
                    Command::SubdueCivilian { unit, civilian },
                    Command::RestrainCivilian { unit, civilian },
                ]
            })
            .chain(
                close
                    .iter()
                    .map(|&to| Command::SetDownCivilian { unit, to }),
            )
            .collect(),
        battle
            .units()
            .filter(|u| u.id() != unit)
            .map(|u| Command::CarryAgent {
                unit,
                target: u.id(),
            })
            .chain(close.iter().map(|&to| Command::SetDownAgent { unit, to }))
            .chain([Command::Extract { unit }])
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
        ("vatborn", Study::Vatborn),
        ("borer", Study::Borer),
        ("husk", Study::Husk),
        ("murmuration", Study::Murmuration),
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
        // The same section with an enlisted squad, who bleed out instead of dying and can be
        // carried out one by one, and a visiting crew (ADR 0027, 0034).
        out.push((
            name,
            Box::new(move || {
                let plan = MissionPlan {
                    lineup: Some(lineup()),
                    team: Some(sim::sites::PANORAMA),
                    ..plan
                };
                BattleSim::new(plan.start().with_extraction(None))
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
        reflex_credit: 0,
        grafted: false,
        endurance: Default::default(),
        knacks,
        proficiency: Default::default(),
    };
    // One agent with each secondary, so batons and both sidearms see play.
    let kits = std::array::from_fn(|i| Loadout {
        secondary: Secondary::ALL[i % Secondary::ALL.len()],
        ..Default::default()
    });
    Lineup::checked::<{ sim::soldiers::FIELD_SIZE }>(std::array::from_fn(|i| {
        Some(soldier(i as u64 + 1))
    }))
    .expect("a full lineup is valid")
    .with_loadouts(kits)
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
        "accepted {} commands {:?}; logged kinds {:?}; non-event lines {}",
        tally.accepted, tally.commands, tally.shown, tally.non_event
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
    haymaker_dodged(&mut tally);
    agent_carried_out(&mut tally);
    println!(
        "rare events logged: {:?}; commands {:?}",
        tally.shown, tally.commands
    );
    for kind in [
        "Slam",
        "Rail",
        "Bleeding",
        "Stabilised",
        "Woke",
        "HaymakerMiss",
        "Prone",
        "Stood",
    ] {
        assert!(tally.shown.contains(kind), "no {kind} was logged");
    }
    for command in ["CarryAgent", "SetDownAgent", "Extract", "Abandon"] {
        assert!(
            tally.commands.contains(command),
            "no {command} was accepted"
        );
    }
}

/// Send `commands` in order until one is refused.
fn send_all(sim: &mut BattleSim, commands: &[Command], tally: &mut Tally) {
    for &command in commands {
        if !send_and_check(sim, command, tally) {
            break;
        }
    }
}

/// Walk `unit` toward `goal` along the shortest route, stopping at the first refused step.
fn walk(sim: &mut BattleSim, unit: UnitId, goal: GridPos, tally: &mut Tally) {
    let Some(b) = sim.battle() else { return };
    let Some(from) = b.unit(unit).map(Unit::pos) else {
        return;
    };
    let Some(path) = sim::path::find_path(sim.state().grid(), from, goal, |p| {
        p != goal && !b.grid_free(p)
    }) else {
        return;
    };
    let steps: Vec<Command> = path
        .steps
        .into_iter()
        .map(|to| Command::Move { unit, to })
        .collect();
    send_all(sim, &steps, tally);
}

/// In the Vatborn study the brute winds up a haymaker beside an agent, who steps away, so the
/// blow lands on an empty tile. Agents it does hit are thrown prone and stand up later.
fn haymaker_dodged(tally: &mut Tally) {
    let mut sim = BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, 1));
    sim.launch_study(megacity_tactics::playtest::Study::Vatborn);
    for _ in 0..300 {
        let Some(b) = sim.battle() else { break };
        if b.outcome().is_some() || tally.shown.contains("HaymakerMiss") {
            break;
        }
        let Some(me) = b.active().and_then(|id| b.unit(id)).cloned() else {
            break;
        };
        if me.side() == Side::Enemy {
            let mut plan = plan_turn(sim.state().grid(), b);
            if plan.last() != Some(&Command::EndTurn) {
                plan.push(Command::EndTurn);
            }
            send_all(&mut sim, &plan, tally);
            continue;
        }
        let threatened = b.units().any(|u| u.haymaker_target() == Some(me.pos()));
        if threatened {
            // Step to the nearest free tile out of the brute's reach.
            let mut away: Vec<GridPos> = near(&sim, me.pos(), 2)
                .into_iter()
                .filter(|p| p.z == me.pos().z && b.grid_free(*p))
                .filter(|&to| {
                    b.units()
                        .filter(|u| u.side() == Side::Enemy)
                        .all(|u| u.pos().x.abs_diff(to.x).max(u.pos().y.abs_diff(to.y)) > 1)
                })
                .collect();
            away.sort_by_key(|p| p.x.abs_diff(me.pos().x).max(p.y.abs_diff(me.pos().y)));
            for to in away {
                walk(&mut sim, me.id(), to, tally);
                if sim.battle().and_then(|b| b.unit(me.id())).map(Unit::pos) != Some(me.pos()) {
                    break;
                }
            }
        }
        send_and_check(&mut sim, Command::EndTurn, tally);
    }
}

/// With individual extraction, an agent bleeds, a colleague picks them up, sets them down and
/// lifts them again, carries them to an exit and leaves; the last agent abandons the operation.
fn agent_carried_out(tally: &mut Tally) {
    let patient = UnitId(1);
    for (_, plan) in megacity_tactics::playtest::sections() {
        let plan = MissionPlan {
            lineup: Some(lineup()),
            ..plan
        };
        let mut sim = BattleSim::new(plan.start().with_extraction(None));
        let mut carrier = None;
        for _ in 0..300 {
            let Some(b) = sim.battle() else { break };
            if b.outcome().is_some() || tally.commands.contains("Abandon") {
                break;
            }
            let Some(me) = b.active().and_then(|id| b.unit(id)).cloned() else {
                break;
            };
            let down = b.unit(patient).and_then(|u| u.down());
            if me.side() == Side::Enemy {
                send_and_check(&mut sim, Command::EndTurn, tally);
            } else if me.id() == patient && down.is_none() {
                send_all(
                    &mut sim,
                    &[Command::Ignite { unit: patient }, Command::EndTurn],
                    tally,
                );
            } else if tally.commands.contains("Extract") {
                send_all(&mut sim, &[Command::Abandon { unit: me.id() }], tally);
            } else if carrier == Some(me.id()) || (carrier.is_none() && down.is_some()) {
                if carrier.is_none()
                    && let Some(at) = b.unit(patient).map(Unit::pos)
                {
                    walk(&mut sim, me.id(), at, tally);
                    let lift = Command::CarryAgent {
                        unit: me.id(),
                        target: patient,
                    };
                    if send_and_check(&mut sim, lift, tally) {
                        carrier = Some(me.id());
                        let here = sim.battle().and_then(|b| b.unit(me.id())).map(Unit::pos);
                        let free = here.and_then(|p| {
                            near(&sim, p, 1).into_iter().find(|&q| {
                                q.z == p.z && sim.battle().is_some_and(|b| b.grid_free(q))
                            })
                        });
                        if let Some(to) = free
                            && send_and_check(
                                &mut sim,
                                Command::SetDownAgent { unit: me.id(), to },
                                tally,
                            )
                        {
                            send_and_check(&mut sim, lift, tally);
                        }
                    }
                }
                let exit = sim.state().grid().exits().iter().copied().min_by_key(|e| {
                    let p = sim.battle().and_then(|b| b.unit(me.id())).map(Unit::pos);
                    p.map_or(u16::MAX, |p| p.x.abs_diff(e.x) + p.y.abs_diff(e.y))
                });
                if let Some(exit) = exit {
                    walk(&mut sim, me.id(), exit, tally);
                }
                if !send_and_check(&mut sim, Command::Extract { unit: me.id() }, tally) {
                    send_and_check(&mut sim, Command::EndTurn, tally);
                }
            } else {
                send_and_check(&mut sim, Command::EndTurn, tally);
            }
        }
        if tally.commands.contains("Abandon") {
            break;
        }
    }
}

#[test]
fn drying_silt_warn_once_then_report_death_only_in_view() {
    use sim::grid::TileGridBuilder;
    for visible in [true, false] {
        let id = UnitId(2);
        let battle = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(1, 1), 10, 1),
            sim::silt::silt(id, at(if visible { 2 } else { 31 }, 1), 9),
        ]);
        let grid = TileGridBuilder::new(32, 3, 1).build();
        let mut sim = BattleSim::new(sim::replay::SimState::mission(grid, 1, battle, 0));
        let mut tally = Tally::default();
        for _ in 0..3 {
            assert!(send_and_check(&mut sim, Command::EndTurn, &mut tally));
        }
        let lines = sim.combat_log().all();
        assert_eq!(
            lines.iter().filter(|l| l.contains("drying out")).count(),
            usize::from(visible)
        );
        assert_eq!(
            lines.iter().filter(|l| l.contains("dried out")).count(),
            usize::from(visible)
        );
        assert!(lines.iter().all(|l| !l.contains("is dead")));
    }
}
