//! The pure part of battle input: which command a click on a cell means for the active
//! unit. No window is involved; the cursor-to-cell step is drawn and checked visually.

#[path = "support/arena.rs"]
mod floors;

use floors::at;
use megacity_tactics::battle_input::{command_for_click, commands_for_click, force_command};
use sim::battle::{Battle, Command, Side, Unit};
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};
use sim::replay::{Command as SimCommand, SimState, apply};
use sim::turn::UnitId;

fn floor() -> sim::grid::MapPart {
    floors::concrete(0, 1)
}

fn arena() -> TileGrid {
    floors::floor(5, 5, 0, 1)
}

fn battle() -> Battle {
    Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(2, 3), 10, 5),
        Unit::new(UnitId(3), Side::Squad, at(1, 2), 10, 4),
    ])
}

#[test]
fn clicking_an_adjacent_empty_cell_moves_there() {
    assert_eq!(
        command_for_click(&arena(), &battle(), at(3, 2)),
        Some(Command::Move {
            unit: UnitId(1),
            to: at(3, 2)
        })
    );
}

#[test]
fn clicking_an_adjacent_enemy_attacks_it() {
    assert_eq!(
        command_for_click(&arena(), &battle(), at(2, 3)),
        Some(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn remembered_cells_allow_walking_but_never_select_hidden_occupants() {
    let grid = arena();
    let battle = Battle::new(vec![
        Unit::with_facing(
            UnitId(1),
            Side::Squad,
            at(2, 2),
            10,
            9,
            sim::fog::Facing::North,
        ),
        Unit::new(UnitId(2), Side::Enemy, at(2, 3), 10, 5),
    ]);
    assert!(commands_for_click(&grid, &battle, at(2, 3)).is_empty());
    assert_eq!(
        commands_for_click(&grid, &battle, at(1, 3)),
        [Command::Move {
            unit: UnitId(1),
            to: at(1, 3)
        }]
    );
}

#[test]
fn clicking_a_friendly_unit_does_nothing() {
    assert_eq!(command_for_click(&arena(), &battle(), at(1, 2)), None);
}

#[test]
fn clicking_a_bleeding_ally_behind_the_facing_does_not_stabilise() {
    let battle = Battle::new(vec![
        Unit::with_facing(
            UnitId(1),
            Side::Squad,
            at(2, 2),
            10,
            4,
            sim::fog::Facing::North,
        ),
        Unit::new(UnitId(3), Side::Squad, at(2, 3), 1, 1),
        Unit::new(UnitId(2), Side::Enemy, at(2, 4), 10, 20),
    ]);
    // Extraction keeps a downed agent on the map. The enemy acts first and
    // drops the one-hit ally. The north-facing agent still cannot see the
    // cell behind them, so the click must not stabilise.
    let mut state = SimState::mission(arena(), 1, battle, 0).with_extraction(None);
    assert_eq!(state.battle().unwrap().active(), Some(UnitId(2)));
    apply(
        &mut state,
        &SimCommand::Battle(Command::Attack {
            unit: UnitId(2),
            target: UnitId(3),
        }),
    )
    .unwrap();
    apply(&mut state, &SimCommand::Battle(Command::EndTurn)).unwrap();
    while state.battle().unwrap().active() != Some(UnitId(1)) {
        apply(&mut state, &SimCommand::Battle(Command::EndTurn)).unwrap();
    }
    let battle = state.battle().unwrap();
    assert!(matches!(
        battle.unit(UnitId(3)).unwrap().down(),
        Some(sim::soldiers::Down::Bleeding(_))
    ));
    assert_eq!(command_for_click(state.grid(), battle, at(2, 3)), None);
}

#[test]
fn clicking_a_far_cell_does_nothing() {
    // One tile per move command (battle rule), so a far click is not one command;
    // `commands_for_click` turns it into a walk.
    assert_eq!(command_for_click(&arena(), &battle(), at(4, 4)), None);
}

#[test]
fn clicking_off_the_map_does_nothing() {
    assert_eq!(
        command_for_click(&arena(), &battle(), GridPos { x: 9, y: 9, z: 0 }),
        None
    );
}

#[test]
fn clicks_are_ignored_on_an_enemy_turn() {
    // The player only commands squad units; enemies act through the AI.
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Enemy, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Squad, at(2, 3), 10, 5),
    ]);
    assert_eq!(command_for_click(&arena(), &b, at(3, 2)), None);
}

#[test]
fn every_command_a_click_produces_is_accepted_by_the_battle() {
    let mut grid = arena();
    for y in 0..6 {
        for x in 0..6 {
            let mut b = battle();
            if let Some(c) = command_for_click(&grid, &b, at(x, y)) {
                b.apply(&mut grid, c)
                    .unwrap_or_else(|e| panic!("click ({x},{y}) -> {c:?} refused: {e:?}"));
            }
        }
    }
}

#[test]
fn a_unit_on_the_edge_cannot_be_moved_off_the_map() {
    // The cell past the edge is only one tile away, so the distance rule alone would
    // allow it. The map bounds must reject it.
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(4, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(0, 0), 10, 5),
    ]);
    assert_eq!(command_for_click(&arena(), &b, at(5, 2)), None);
}

fn wall() -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        hp: 8,
        ..floor()
    }
}

#[test]
fn clicking_an_adjacent_wall_attacks_it() {
    let mut b = TileGridBuilder::new(5, 5, 1);
    for y in 0..5 {
        for x in 0..5 {
            let part = if (x, y) == (2, 1) { wall() } else { floor() };
            b.place(GridPos { x, y, z: 0 }, part);
        }
    }
    assert_eq!(
        command_for_click(&b.build(), &battle(), at(2, 1)),
        Some(Command::AttackPart {
            unit: UnitId(1),
            at: at(2, 1)
        })
    );
}

#[test]
fn shift_click_strikes_a_civilian_and_finishes_a_down_enemy() {
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    let civilian = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(4, 4), 10, 5),
        ],
        vec![Civilian::new(CivilianId(7), at(3, 2), Affiliation::Public)],
    );
    assert_eq!(
        force_command(&arena(), &civilian, at(3, 2)),
        Some(Command::SubdueCivilian {
            unit: UnitId(1),
            civilian: CivilianId(7)
        })
    );
    assert!(matches!(
        command_for_click(&arena(), &civilian, at(3, 2)),
        Some(Command::Evacuate { .. })
    ));

    let mut grid = arena();
    let mut down = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(2, 3), 3, 5),
        Unit::new(UnitId(3), Side::Squad, at(1, 2), 10, 4),
    ]);
    down.apply(
        &mut grid,
        Command::Subdue {
            unit: UnitId(1),
            target: UnitId(2),
        },
    )
    .expect("the baton can strike");
    assert!(
        down.unit(UnitId(2)).is_some_and(|u| u.down().is_some()),
        "the enemy is down"
    );
    assert_eq!(
        force_command(&grid, &down, at(2, 3)),
        Some(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
    assert!(matches!(
        command_for_click(&grid, &down, at(2, 3)),
        Some(Command::Restrain { .. })
    ));
}

#[test]
fn clicking_an_adjacent_civilian_evacuates_them() {
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    let b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(4, 4), 10, 5),
        ],
        vec![Civilian::new(CivilianId(7), at(3, 2), Affiliation::Public)],
    );
    let c = command_for_click(&arena(), &b, at(3, 2));
    assert_eq!(
        c,
        Some(Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(7)
        })
    );
    let mut grid = arena();
    let mut b = b;
    assert!(c.is_some_and(|c| b.apply(&mut grid, c).is_ok()));
}

#[test]
fn clicking_a_far_cell_in_reach_walks_there_step_by_step() {
    let mut grid = arena();
    let mut b = battle();
    let cmds = commands_for_click(&grid, &b, at(4, 1));
    assert!(cmds.len() > 1, "{cmds:?}");
    for c in cmds {
        b.apply(&mut grid, c).expect("each step is accepted");
    }
    assert_eq!(b.unit(UnitId(1)).map(|u| u.pos()), Some(at(4, 1)));
}

/// A walk (more than one command) is built from `Battle::route`, so every step of it is
/// accepted. A single command can still be refused, and the HUD says why.
#[test]
fn every_walk_on_the_prototype_map_is_accepted_in_full() {
    let start = sim::prototype_map::prototype_state();
    let (w, d, l) = start.grid().dims();
    for z in 0..l {
        for y in 0..d {
            for x in 0..w {
                let mut s = start.clone();
                let Some(b) = s.battle() else { return };
                let cell = GridPos { x, y, z };
                let cmds = commands_for_click(s.grid(), b, cell);
                if cmds.len() < 2 {
                    continue;
                }
                for c in cmds {
                    sim::replay::apply(&mut s, &sim::replay::Command::Battle(c))
                        .unwrap_or_else(|e| panic!("click {cell:?} -> {c:?} refused: {e:?}"));
                }
            }
        }
    }
}

#[test]
fn clicking_a_diagonal_enemy_attacks_it() {
    // ADR 0011 review: attacks may be diagonal.
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(3, 3), 10, 5),
    ]);
    assert_eq!(
        command_for_click(&arena(), &b, at(3, 3)),
        Some(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn clicking_a_diagonal_civilian_evacuates_them() {
    // The same reach as an attack (ADR 0028, section 11).
    use sim::civilians::{Affiliation, Civilian, CivilianId};
    let b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(0, 4), 10, 5),
        ],
        vec![Civilian::new(CivilianId(10), at(3, 3), Affiliation::Public)],
    );
    assert_eq!(
        command_for_click(&arena(), &b, at(3, 3)),
        Some(Command::Evacuate {
            unit: UnitId(1),
            civilian: CivilianId(10)
        })
    );
}

// ADR 0023 phase 3c: a click on a visible enemy outside melee reach fires the carbine, and a
// click within melee reach stays melee (the sure option).

fn armed_battle(squad_at: GridPos, enemy_at: GridPos) -> Battle {
    use sim::ranged::CARBINE;
    Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, squad_at, 10, 9).with_weapon(CARBINE),
        Unit::new(UnitId(2), Side::Enemy, enemy_at, 10, 5),
    ])
}

fn big_arena() -> TileGrid {
    let mut b = TileGridBuilder::new(12, 12, 1);
    for y in 0..12 {
        for x in 0..12 {
            b.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b.build()
}

#[test]
fn clicking_a_visible_enemy_in_range_outside_melee_fires_the_carbine() {
    let grid = big_arena();
    let b = armed_battle(at(2, 2), at(6, 2));
    assert_eq!(
        command_for_click(&grid, &b, at(6, 2)),
        Some(Command::Shoot {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn clicking_an_adjacent_enemy_stays_melee_even_for_an_armed_unit() {
    let grid = big_arena();
    let b = armed_battle(at(2, 2), at(3, 2));
    assert_eq!(
        command_for_click(&grid, &b, at(3, 2)),
        Some(Command::Attack {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn clicking_an_enemy_beyond_the_carbine_range_does_not_fire() {
    // The carbine reaches 8 cells; an enemy 9 cells away is not a shot.
    let grid = big_arena();
    let b = armed_battle(at(0, 0), at(9, 0));
    assert_eq!(command_for_click(&grid, &b, at(9, 0)), None);
}

#[test]
fn clicking_an_enemy_the_shooter_cannot_see_does_not_fire() {
    // A wall between the two blocks sight, so no shot is offered.
    let mut b_grid = TileGridBuilder::new(12, 12, 1);
    for y in 0..12 {
        for x in 0..12 {
            b_grid.place(GridPos { x, y, z: 0 }, floor());
        }
    }
    b_grid.place(
        at(4, 2),
        MapPart {
            kind: PartKind::Wall,
            material: Material::Concrete,
            owner: None,
            value: 1,
            hp: 10,
            embedded: None,
        },
    );
    let grid = b_grid.build();
    let b = armed_battle(at(2, 2), at(6, 2));
    assert_ne!(
        command_for_click(&grid, &b, at(6, 2)),
        Some(Command::Shoot {
            unit: UnitId(1),
            target: UnitId(2)
        })
    );
}

#[test]
fn an_unarmed_unit_never_fires() {
    let grid = big_arena();
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(6, 2), 10, 5),
    ]);
    assert!(!matches!(
        command_for_click(&grid, &b, at(6, 2)),
        Some(Command::Shoot { .. })
    ));
}

#[test]
fn every_shot_a_click_produces_is_accepted_by_the_battle() {
    let mut grid = big_arena();
    for y in 0..12 {
        for x in 0..12 {
            let mut b = armed_battle(at(2, 2), at(6, 2));
            if let Some(c @ Command::Shoot { .. }) = command_for_click(&grid, &b, at(x, y)) {
                b.apply(&mut grid, c)
                    .unwrap_or_else(|e| panic!("click ({x},{y}) -> {c:?} refused: {e:?}"));
            }
        }
    }
}

#[test]
fn a_short_ranged_weapon_refuses_a_visible_enemy_beyond_its_range() {
    // The carbine's range equals sight, so range never decides alone for it. A 3-cell gun
    // makes the range check decisive: the enemy is in sight at 5 cells, but out of reach.
    use sim::ranged::{CARBINE, Weapon};
    let grid = big_arena();
    let short = Weapon {
        max_range: 3,
        ..CARBINE
    };
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9).with_weapon(short),
        Unit::new(UnitId(2), Side::Enemy, at(7, 2), 10, 5),
    ]);
    assert_eq!(command_for_click(&grid, &b, at(7, 2)), None);
}

#[test]
fn a_click_offers_no_shot_the_battle_would_refuse() {
    // The click must agree with the battle: it offers no shot the battle would refuse, for a
    // unit that cannot pay the shot's AP. Walk the squad unit in range with too little AP:
    // at (3,2) it has one whole AP, so the battle refuses a 2 AP shot, and the click must not
    // offer one. Each step costs one whole AP.
    use sim::battle::Command as C;
    let grid = big_arena();
    let mut battle = armed_battle(at(0, 2), at(6, 2));
    let mut g = grid.clone();
    for step in [at(1, 2), at(2, 2), at(3, 2)] {
        battle
            .apply(
                &mut g,
                C::Move {
                    unit: UnitId(1),
                    to: step,
                },
            )
            .expect("the squad unit can walk toward its enemy");
    }
    assert_eq!(battle.active(), Some(UnitId(1)), "the unit is still active");
    let shot = C::Shoot {
        unit: UnitId(1),
        target: UnitId(2),
    };
    assert!(
        battle.check(&grid, shot).is_err(),
        "the battle refuses the shot for AP"
    );
    assert_eq!(
        command_for_click(&grid, &battle, at(6, 2)),
        None,
        "a click offers no shot the battle would refuse"
    );
}
