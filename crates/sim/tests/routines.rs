//! Idle civilians and patrolling enemies (ADR 0014, provisional).

use sim::battle::{Battle, Command, Side, Unit};
use sim::civilians::Movement;
use sim::civilians::{Affiliation, Civilian, CivilianId};
use sim::grid::{
    Embedded, EmbeddedSystem, GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder,
};
use sim::turn::UnitId;

fn part(kind: PartKind) -> MapPart {
    MapPart {
        kind,
        material: Material::Concrete,
        owner: None,
        value: 10,
        hp: 5,
        embedded: None,
    }
}

fn map(w: u16, d: u16, walls: &[GridPos]) -> TileGrid {
    let mut b = TileGridBuilder::new(w, d, 1);
    for y in 0..d {
        for x in 0..w {
            b.place(GridPos { x, y, z: 0 }, part(PartKind::Floor));
        }
    }
    for p in walls {
        b.place(*p, part(PartKind::Wall));
    }
    b.build()
}

const fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn shopper(id: u16, home: GridPos) -> Civilian {
    Civilian::with_home(CivilianId(id), home, Affiliation::Public, home)
}

fn finish_round(b: &mut Battle, grid: &mut TileGrid) {
    let round = b.round_number();
    while b.round_number() == round {
        assert_eq!(b.apply(grid, Command::EndTurn), Ok(vec![]));
    }
}

#[test]
fn a_shopper_never_wanders_beyond_its_routine_radius() {
    // Over many rounds a shopper at home (5,5) stays within ROUTINE_RADIUS of it. The
    // enemy stands beyond sight range, so the shopper never sees it and flees.
    let mut g = map(20, 20, &[]);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(19, 19), 10, 1),
        ],
        vec![shopper(10, at(5, 5))],
    );
    for _ in 0..40 {
        if b.outcome().is_some() {
            break;
        }
        finish_round(&mut b, &mut g);
        let Some(c) = b.crowd().get(sim::civilians::CivilianId(10)) else {
            panic!("the shopper must stay on the map");
        };
        let d = c.pos().x.abs_diff(5).max(c.pos().y.abs_diff(5));
        assert!(
            d <= sim::civilians::ROUTINE_RADIUS,
            "wandered {d} from home at {:?}",
            c.pos()
        );
    }
}

#[test]
fn a_shopper_does_wander_at_all() {
    // Without a routine a shopper never moves. With one, it moves within a few rounds.
    let mut g = map(11, 11, &[]);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(10, 10), 10, 1),
        ],
        vec![shopper(10, at(5, 5))],
    );
    let mut moved = false;
    for _ in 0..10 {
        finish_round(&mut b, &mut g);
        if b.crowd()
            .get(sim::civilians::CivilianId(10))
            .map(|c| c.pos())
            != Some(at(5, 5))
        {
            moved = true;
            break;
        }
    }
    assert!(moved, "a shopper with a routine steps about its stall");
}

#[test]
fn a_shopper_only_steps_onto_floor_and_never_into_a_wall() {
    // A wall ring around the home cell: the shopper has nowhere legal to go and stays.
    let walls = [
        at(4, 4),
        at(5, 4),
        at(6, 4),
        at(4, 5),
        at(6, 5),
        at(4, 6),
        at(5, 6),
        at(6, 6),
    ];
    let mut g = map(11, 11, &walls);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(10, 10), 10, 1),
        ],
        vec![shopper(10, at(5, 5))],
    );
    for _ in 0..5 {
        finish_round(&mut b, &mut g);
        assert_eq!(
            b.crowd()
                .get(sim::civilians::CivilianId(10))
                .map(|c| c.pos()),
            Some(at(5, 5))
        );
    }
}

#[test]
fn a_shopper_keeps_its_awareness_while_it_wanders() {
    // Awareness comes from horror events (ADR 0008), here an enemy in sight. To isolate the
    // routine, the enemy stands behind a wall that blocks the shopper's sight, so nothing can
    // make the shopper a witness: its awareness must stay what it was while it wanders.
    use sim::civilians::Awareness;
    let walls = [at(7, 3), at(7, 4), at(7, 5), at(7, 6), at(7, 7)];
    let mut g = map(11, 11, &walls);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(9, 5), 10, 1)
                .with_kind(sim::battle::UnitKind::Window),
        ],
        vec![shopper(10, at(5, 5))],
    );
    let Some(start) = b.crowd().get(CivilianId(10)).map(|c| c.awareness()) else {
        panic!("the shopper starts on the map");
    };
    assert_eq!(start, Awareness::Unaware, "the shopper starts unaware");
    for _ in 0..8 {
        finish_round(&mut b, &mut g);
        let Some(c) = b.crowd().get(CivilianId(10)) else {
            panic!("the shopper stays on the map");
        };
        assert_eq!(
            c.awareness(),
            start,
            "wandering does not change what the shopper knows"
        );
    }
    // Sanity: the wall is what kept it unaware. Without it, the same enemy would be seen.
    let mut open = map(11, 11, &[]);
    let mut b2 = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(9, 5), 10, 1)
                .with_kind(sim::battle::UnitKind::Window),
        ],
        vec![shopper(10, at(5, 5))],
    );
    finish_round(&mut b2, &mut open);
    assert_eq!(
        b2.crowd().get(CivilianId(10)).map(|c| c.awareness()),
        Some(Awareness::Witness),
        "in the open the enemy is seen"
    );
}

#[test]
fn a_shopper_beside_fire_flees_and_its_routine_yields() {
    // A burst gas line beside the shopper sets fire next to it (ADR 0010). The shopper must
    // flee (ADR 0008), so it leaves its home cell's neighbourhood rather than wandering.
    let gas = GridPos { x: 6, y: 5, z: 0 };
    let mut b_grid = TileGridBuilder::new(11, 11, 1);
    for y in 0..11 {
        for x in 0..11 {
            b_grid.place(at(x, y), part(PartKind::Floor));
        }
    }
    b_grid.place(
        gas,
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: None,
            value: 10,
            hp: 5,
            embedded: Some(Embedded {
                system: EmbeddedSystem::GasLine,
                owner: None,
                value: 0,
            }),
        },
    );
    let mut g = b_grid.build();
    let _ = g.damage(gas, 99);
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(10, 10), 10, 1),
        ],
        vec![shopper(10, at(5, 5))],
    );
    finish_round(&mut b, &mut g);
    let Some(c) = b
        .crowd()
        .get(CivilianId(10))
        .or_else(|| b.crowd().evacuated().first())
    else {
        panic!("the shopper is on the map or has left it");
    };
    assert_ne!(
        c.movement(),
        Movement::Staying,
        "a shopper beside fire flees instead of staying put"
    );
}

// Patrols (ADR 0014): an enemy that sees no squad unit walks its beat, one step a turn.

/// A battle with one patrolling enemy and one squad unit far outside its sight, so the
/// enemy's turns are patrol turns. A squad unit in sight would make it approach instead.
fn patrol_battle(beat: Vec<GridPos>) -> Battle {
    let start = beat[0];
    let mut b = Battle::new(vec![
        Unit::new(UnitId(10), Side::Enemy, start, 10, 9),
        // At (19,0): 16 or more cells from every beat cell, beyond SIGHT_RADIUS (6).
        Unit::new(UnitId(1), Side::Squad, at(19, 0), 10, 1),
    ]);
    let set = b.set_beat(UnitId(10), beat);
    assert!(set.is_ok(), "the test beat is valid: {set:?}");
    b
}

/// Run one full round and record where the patrolling enemy stands after its own turn.
fn patrol_rounds(b: &mut Battle, grid: &mut TileGrid, rounds: usize) -> Vec<GridPos> {
    use sim::enemy_ai::plan_turn;
    let mut walked = Vec::new();
    for _ in 0..rounds {
        let round = b.round_number();
        while b.round_number() == round {
            let Some(active) = b.active() else { break };
            if active == UnitId(10) {
                for c in plan_turn(grid, b) {
                    let applied = b.apply(grid, c);
                    assert!(applied.is_ok(), "a planned command is legal: {applied:?}");
                }
                if let Some(pos) = b.unit(UnitId(10)).map(Unit::pos) {
                    walked.push(pos);
                }
            }
            let ended = b.apply(grid, Command::EndTurn);
            assert!(ended.is_ok(), "the turn ends: {ended:?}");
        }
    }
    walked
}

#[test]
fn a_patrolling_enemy_walks_its_beat_one_step_a_turn() {
    let mut grid = map(20, 3, &[]);
    let mut b = patrol_battle(vec![at(0, 1), at(1, 1), at(2, 1), at(3, 1)]);
    let walked = patrol_rounds(&mut b, &mut grid, 3);
    assert_eq!(
        walked,
        vec![at(1, 1), at(2, 1), at(3, 1)],
        "one beat step a turn"
    );
}

#[test]
fn a_patrol_reverses_at_the_end_of_its_beat() {
    let mut grid = map(20, 3, &[]);
    let mut b = patrol_battle(vec![at(0, 1), at(1, 1)]);
    let walked = patrol_rounds(&mut b, &mut grid, 4);
    assert_eq!(
        walked,
        vec![at(1, 1), at(0, 1), at(1, 1), at(0, 1)],
        "back and forth on the beat"
    );
}

#[test]
fn a_patrol_only_ever_moves_onto_its_beat() {
    // Check every move the planner makes, not only where the enemy ends up: a step toward a
    // cell off the beat is a bug even if the next turn brings it back.
    use sim::enemy_ai::plan_turn;
    // An L-shaped beat: a step east from the corner (2,1) leaves the beat, so a planner that
    // aims even one cell off its beat is caught.
    let beat = vec![at(0, 1), at(1, 1), at(2, 1), at(2, 2)];
    let mut grid = map(20, 3, &[]);
    let mut b = patrol_battle(beat.clone());
    for _ in 0..12 {
        let round = b.round_number();
        while b.round_number() == round {
            let Some(active) = b.active() else { break };
            if active == UnitId(10) {
                for c in plan_turn(&grid, &b) {
                    if let Command::Move { to, .. } = c {
                        assert!(beat.contains(&to), "planned a move off the beat to {to:?}");
                    }
                    let applied = b.apply(&mut grid, c);
                    assert!(applied.is_ok(), "a planned command is legal: {applied:?}");
                }
            }
            let ended = b.apply(&mut grid, Command::EndTurn);
            assert!(ended.is_ok(), "the turn ends: {ended:?}");
        }
    }
}

#[test]
fn a_patrol_stops_patrolling_once_it_sees_the_squad() {
    use sim::enemy_ai::plan_turn;
    let grid = map(20, 3, &[]);
    let mut b = Battle::new(vec![
        Unit::new(UnitId(10), Side::Enemy, at(0, 1), 10, 9),
        Unit::new(UnitId(1), Side::Squad, at(4, 1), 10, 1),
    ]);
    let set = b.set_beat(UnitId(10), vec![at(0, 1), at(1, 1), at(2, 1)]);
    assert!(set.is_ok());
    let before = b.patrol_of(UnitId(10)).cloned();
    // The squad at (4,1) is in sight, so the enemy closes on it instead of walking its beat.
    // Its first step is toward the squad (east), and the beat is left as it was.
    let first = plan_turn(&grid, &b).iter().find_map(|c| match c {
        Command::Move { to, .. } => Some(*to),
        _ => None,
    });
    assert_eq!(first, Some(at(1, 1)), "closes on the visible squad");
    assert_eq!(
        b.patrol_of(UnitId(10)).cloned(),
        before,
        "planning does not move the patrol"
    );
}

#[test]
fn a_blocked_patrol_cell_makes_the_enemy_wait_not_detour() {
    // ADR 0014: a patrol steps only onto its beat. With its next beat cell (2,1) blocked by a
    // unit on the beat's path, the enemy must not step off the beat to route round it. It
    // waits. The beat is three cells, so its next cell (1,1) is the blocked one.
    use sim::enemy_ai::plan_turn;
    let mut bd = TileGridBuilder::new(20, 3, 1);
    for y in 0..3 {
        for x in 0..20 {
            bd.place(at(x, y), part(PartKind::Floor));
        }
    }
    let grid = bd.build();
    let mut b = Battle::new(vec![
        Unit::new(UnitId(10), Side::Enemy, at(0, 1), 10, 9),
        Unit::new(UnitId(11), Side::Enemy, at(1, 1), 10, 1),
        // Far outside the enemy's sight, so it is patrolling and not approaching.
        Unit::new(UnitId(1), Side::Squad, at(19, 0), 10, 1),
    ]);
    let set = b.set_beat(UnitId(10), vec![at(0, 1), at(1, 1), at(2, 1)]);
    assert!(set.is_ok());
    let moved: Vec<GridPos> = plan_turn(&grid, &b)
        .iter()
        .filter_map(|c| match c {
            Command::Move { unit, to } if *unit == UnitId(10) => Some(*to),
            _ => None,
        })
        .collect();
    // Every step the patrol plans must be on its beat.
    let beat = [at(0, 1), at(1, 1), at(2, 1)];
    assert!(
        moved.iter().all(|to| beat.contains(to)),
        "a patrol steps only onto its beat: planned {moved:?}"
    );
}

#[test]
fn a_beat_with_non_adjacent_cells_is_refused() {
    // A patrol whose cells are two apart can never move, so set_beat refuses it and stores
    // nothing (ADR 0014).
    let mut b = Battle::new(vec![Unit::new(UnitId(10), Side::Enemy, at(0, 1), 10, 9)]);
    assert!(b.set_beat(UnitId(10), vec![at(0, 1), at(2, 1)]).is_err());
    assert!(
        b.patrol_of(UnitId(10)).is_none(),
        "nothing is stored for a refused beat"
    );
}

#[test]
fn every_prototype_beat_is_accepted() {
    // The prototype's beats are fixed data. Each must be a legal beat, or the patrol is dead.
    use sim::prototype_map::prototype_beats;
    for (id, beat) in prototype_beats() {
        let mut b = Battle::new(vec![Unit::new(id, Side::Enemy, beat[0], 10, 9)]);
        assert!(
            b.set_beat(id, beat.clone()).is_ok(),
            "prototype beat {id:?} is refused"
        );
    }
}
