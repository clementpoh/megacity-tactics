//! Surface scenarios (ADR 0010): city systems create surfaces, the environment phase
//! ticks them, units are burnt or knocked down by them, and steam blocks sight.

use proptest::prelude::*;
use sim::battle::{BURN_DAMAGE, Battle, Command as BattleCommand, Side, Status, Unit};
use sim::civilians::{Affiliation, Awareness, Civilian, CivilianId};
use sim::grid::{
    Cloud, ELECTRIFIED_ROUNDS, Embedded, EmbeddedSystem, FIRE_PART_DAMAGE, FIRE_ROUNDS,
    FOAM_ROUNDS, FactionId, GridPos, MapPart, Material, OIL_FIRE_ROUNDS, PartKind, STEAM_ROUNDS,
    Surface, TileGrid, TileGridBuilder,
};
use sim::los::has_line_of_sight;
use sim::replay::{Command, SimState, replay, state_hash};
use sim::turn::UnitId;

const OWNER: FactionId = FactionId(1);
const WATER: FactionId = FactionId(2);
const POWER: FactionId = FactionId(3);
const GAS: FactionId = FactionId(4);
const CAISSON: FactionId = FactionId(10);

fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

fn floor(material: Material) -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material,
        owner: Some(OWNER),
        value: 10,
        hp: 20,
        embedded: None,
    }
}

fn wall_with(system: EmbeddedSystem) -> MapPart {
    let owner = match system {
        EmbeddedSystem::WaterMain => WATER,
        EmbeddedSystem::PowerConduit => POWER,
        EmbeddedSystem::GasLine | EmbeddedSystem::GasTank => GAS,
        EmbeddedSystem::WaterTank | EmbeddedSystem::Sprinkler => WATER,
        EmbeddedSystem::OilLine | EmbeddedSystem::OilBarrel => CAISSON,
    };
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: Some(OWNER),
        value: 50,
        hp: 10,
        embedded: Some(Embedded {
            system,
            owner: Some(owner),
            value: 100,
        }),
    }
}

/// A `w` x `d` concrete floor with the given parts placed over it.
fn map(w: u16, d: u16, parts: &[(GridPos, MapPart)]) -> TileGrid {
    let mut g = TileGridBuilder::new(w, d, 1);
    for y in 0..d {
        for x in 0..w {
            g.place(at(x, y), floor(Material::Concrete));
        }
    }
    for (p, part) in parts {
        g.place(*p, part.clone());
    }
    g.build()
}

fn burst(p: GridPos) -> Command {
    Command::Damage { at: p, amount: 99 }
}

fn wet(g: &TileGrid, p: GridPos) -> bool {
    g.surface(p) == Some(Surface::Water)
}

fn live(g: &TileGrid, p: GridPos) -> bool {
    matches!(g.surface(p), Some(Surface::ElectrifiedWater { .. }))
}

fn burning(g: &TileGrid, p: GridPos) -> bool {
    matches!(g.surface(p), Some(Surface::Fire { .. }))
}

fn steam(g: &TileGrid, p: GridPos) -> bool {
    matches!(g.cloud(p), Some(Cloud::Steam { .. }))
}

/// A water main at (4, 0) and a gas line at (5, 0), on a 9 x 4 street. Bursting the
/// main floods (4, 0), (3, 0), (2, 0), (4, 1), (3, 1), (5, 1) and (4, 2).
fn street() -> TileGrid {
    map(
        9,
        4,
        &[
            (at(4, 0), wall_with(EmbeddedSystem::WaterMain)),
            (at(5, 0), wall_with(EmbeddedSystem::GasLine)),
        ],
    )
}

/// The street after the main bursts and then the gas line: gas fire lands on (5, 0)
/// and (6, 0), and turns the water at (4, 0) and (5, 1) to steam.
fn flooded_then_burnt() -> SimState {
    replay(
        SimState::new(street(), 1),
        &[burst(at(4, 0)), burst(at(5, 0))],
    )
}

#[test]
fn a_gas_line_lights_its_cell_and_neighbours_and_boils_water_to_steam() {
    let s = flooded_then_burnt();
    let g = &s.grid();
    assert!(burning(g, at(5, 0)) && burning(g, at(6, 0)));
    assert!(steam(g, at(4, 0)) && steam(g, at(5, 1)));
    assert_eq!(g.surface(at(4, 0)), None, "the water boiled away");
    assert_eq!(g.surface(at(5, 1)), None);
    assert!(wet(g, at(3, 1)), "water out of the gas's reach stays");
    // Both bursts are collateral: each wall's owner, and each system's owner.
    assert_eq!(s.collateral().get(&OWNER), Some(&100));
    assert_eq!(s.collateral().get(&WATER), Some(&100));
    assert_eq!(s.collateral().get(&GAS), Some(&100));
}

#[test]
fn a_cut_power_conduit_electrifies_the_connected_water_only() {
    // The main floods around (4, 0); a second main floods around (0, 3), which does
    // not touch the first pool. The conduit at (6, 1) touches the first pool at (5, 1).
    let g = map(
        9,
        4,
        &[
            (at(4, 0), wall_with(EmbeddedSystem::WaterMain)),
            (at(0, 3), wall_with(EmbeddedSystem::WaterMain)),
            (at(6, 1), wall_with(EmbeddedSystem::PowerConduit)),
        ],
    );
    let s = replay(
        SimState::new(g, 1),
        &[burst(at(4, 0)), burst(at(0, 3)), burst(at(6, 1))],
    );
    let g = &s.grid();
    for p in [
        at(4, 0),
        at(3, 0),
        at(2, 0),
        at(4, 1),
        at(3, 1),
        at(5, 1),
        at(4, 2),
    ] {
        assert!(live(g, p), "{p:?} is in the pool the conduit touches");
    }
    for p in [at(0, 3), at(1, 3), at(0, 2), at(2, 3), at(1, 2), at(0, 1)] {
        assert!(wet(g, p), "{p:?} is in the other pool");
    }
    assert_eq!(
        g.surface(at(6, 1)),
        None,
        "the conduit's own dry cell has no water"
    );
    assert_eq!(s.collateral().get(&POWER), Some(&100));
}

fn street_with_puddles() -> TileGrid {
    let mut grid = TileGridBuilder::new(9, 1, 1);
    for x in 0..9 {
        grid.place(at(x, 0), floor(Material::Concrete));
    }
    grid.place(at(0, 0), wall_with(EmbeddedSystem::PowerConduit));
    grid.place(at(3, 0), wall_with(EmbeddedSystem::WaterMain));
    for x in [1, 5, 6, 8] {
        grid.water(at(x, 0));
    }
    grid.build()
}

#[test]
fn bursting_a_main_extends_a_live_pool_and_charges_the_puddle_it_connects() {
    let start = SimState::new(street_with_puddles(), 1);
    let cut_first = replay(start.clone(), &[burst(at(0, 0)), burst(at(3, 0))]);
    let flood_first = replay(start, &[burst(at(3, 0)), burst(at(0, 0))]);
    for state in [cut_first, flood_first] {
        // The flood fills the gap at x = 2..=4. The pre-existing puddle
        // at x = 5..=6 becomes live, including x = 6 beyond the flood radius.
        for x in 1..=6 {
            assert_eq!(
                state.grid().surface(at(x, 0)),
                Some(Surface::ElectrifiedWater {
                    rounds: ELECTRIFIED_ROUNDS
                })
            );
        }
        assert_eq!(state.grid().surface(at(7, 0)), None);
        assert!(
            wet(state.grid(), at(8, 0)),
            "a dry gap isolates the last puddle"
        );
    }
}

#[test]
fn flooding_after_a_pools_charge_expires_leaves_the_water_plain() {
    let mut grid = street_with_puddles();
    grid.damage(at(0, 0), 99);
    assert!(live(&grid, at(1, 0)));
    for _ in 0..ELECTRIFIED_ROUNDS {
        grid.tick_surfaces();
    }
    grid.damage(at(3, 0), 99);
    for x in 1..=6 {
        assert!(wet(&grid, at(x, 0)));
    }
}

#[test]
fn a_spark_on_dry_ground_only_catches_on_wood() {
    let conduit = |material| {
        let mut wall = wall_with(EmbeddedSystem::PowerConduit);
        wall.material = material;
        wall
    };
    for (material, catches) in [(Material::Wood, true), (Material::Concrete, false)] {
        let g = map(3, 3, &[(at(1, 1), conduit(material))]);
        let s = replay(SimState::new(g, 1), &[burst(at(1, 1))]);
        assert_eq!(burning(s.grid(), at(1, 1)), catches, "{material:?}");
    }
}

#[test]
fn timed_surfaces_run_out_in_the_environment_phase() {
    let mut g = flooded_then_burnt().grid().clone();
    for round in 1..=FIRE_ROUNDS.max(STEAM_ROUNDS) {
        let _ = g.tick_surfaces();
        assert_eq!(
            steam(&g, at(5, 1)),
            round < STEAM_ROUNDS,
            "steam, round {round}"
        );
        assert_eq!(
            burning(&g, at(6, 0)),
            round < FIRE_ROUNDS,
            "fire, round {round}"
        );
    }
    assert!(wet(&g, at(3, 1)), "plain water stays");
}

#[test]
fn electrified_water_goes_back_to_water() {
    let g = map(
        5,
        3,
        &[
            (at(2, 0), wall_with(EmbeddedSystem::WaterMain)),
            (at(3, 0), wall_with(EmbeddedSystem::PowerConduit)),
        ],
    );
    let mut g = replay(SimState::new(g, 1), &[burst(at(2, 0)), burst(at(3, 0))])
        .grid()
        .clone();
    assert!(live(&g, at(2, 1)));
    for _ in 0..ELECTRIFIED_ROUNDS {
        let _ = g.tick_surfaces();
    }
    assert!(wet(&g, at(2, 1)));
}

#[test]
fn fire_spreads_along_wood_one_step_a_round_and_burns_it() {
    // A wooden strip along y = 1 in a concrete yard. The gas line at (0, 0) lights
    // (0, 0), (1, 0) and the strip's first cell (0, 1).
    let mut parts: Vec<(GridPos, MapPart)> =
        (0..6).map(|x| (at(x, 1), floor(Material::Wood))).collect();
    parts.push((at(0, 0), wall_with(EmbeddedSystem::GasLine)));
    let mut g = replay(SimState::new(map(6, 3, &parts), 1), &[burst(at(0, 0))])
        .grid()
        .clone();
    assert!(burning(&g, at(0, 1)));
    assert!(!burning(&g, at(1, 1)));
    let _ = g.tick_surfaces();
    assert!(burning(&g, at(1, 1)), "one step along the wood");
    assert!(!burning(&g, at(2, 1)), "only one step a round");
    assert!(!burning(&g, at(0, 2)), "concrete does not catch");
    let _ = g.tick_surfaces();
    assert!(burning(&g, at(2, 1)));
    // (0, 1) took fire damage from its own fire each round.
    let hp = g.get(at(0, 1)).map(|p| p.hp);
    assert!(hp < Some(20 - FIRE_PART_DAMAGE), "{hp:?}");
}

#[test]
fn parts_burnt_down_by_fire_are_tallied_once() {
    // A wooden prop beside the gas line burns down; its owner is charged once.
    let prop = MapPart {
        kind: PartKind::Prop,
        material: Material::Wood,
        owner: Some(FactionId(7)),
        value: 30,
        hp: FIRE_PART_DAMAGE * 2,
        embedded: None,
    };
    let g = map(
        4,
        3,
        &[
            (at(1, 1), wall_with(EmbeddedSystem::GasLine)),
            (at(2, 1), prop),
        ],
    );
    let s = SimState::mission(
        g,
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 0), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(3, 2), 10, 1),
        ]),
        0,
    );
    let mut log = vec![burst(at(1, 1))];
    // Each pair of end turns is one round, and so one environment phase.
    for _ in 0..4 {
        log.push(Command::Battle(BattleCommand::EndTurn));
        log.push(Command::Battle(BattleCommand::EndTurn));
    }
    let s = replay(s, &log);
    assert_eq!(
        s.grid().get(at(2, 1)).map(|p| p.kind),
        Some(PartKind::Rubble)
    );
    assert_eq!(s.collateral().get(&FactionId(7)), Some(&30));
}

fn battle_on(grid: TileGrid, squad_at: GridPos) -> SimState {
    SimState::mission(
        grid,
        1,
        Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, squad_at, 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(8, 3), 10, 1),
        ]),
        0,
    )
}

fn step(to: GridPos) -> Command {
    Command::Battle(BattleCommand::Move {
        unit: UnitId(1),
        to,
    })
}

#[test]
fn stepping_into_fire_sets_a_unit_burning() {
    let s = battle_on(street(), at(6, 1));
    let s = replay(s, &[burst(at(4, 0)), burst(at(5, 0)), step(at(6, 0))]);
    let b = s.battle().unwrap();
    assert_eq!(b.unit(UnitId(1)).map(|u| u.pos()), Some(at(6, 0)));
    assert!(b.has_status(UnitId(1), Status::Burning));
}

#[test]
fn stepping_into_electrified_water_knocks_a_unit_down_and_ends_its_turn() {
    let g = map(
        9,
        4,
        &[
            (at(4, 0), wall_with(EmbeddedSystem::WaterMain)),
            (at(6, 1), wall_with(EmbeddedSystem::PowerConduit)),
        ],
    );
    let s = battle_on(g, at(5, 2));
    let s = replay(s, &[burst(at(4, 0)), burst(at(6, 1)), step(at(5, 1))]);
    let b = s.battle().unwrap();
    // ADR 0009: a knockdown on the active unit skips the rest of its turn at once, and
    // that skipped turn is the one it loses, so it is already standing again.
    assert_eq!(b.unit(UnitId(1)).map(|u| u.pos()), Some(at(5, 1)));
    assert!(!b.has_status(UnitId(1), Status::KnockedDown));
    assert_eq!(
        b.active(),
        Some(UnitId(2)),
        "the knocked-down unit's turn passed on"
    );
}

#[test]
fn starting_a_turn_in_fire_burns() {
    // The squad unit stands at (6, 0) when the gas line lights it.
    let s = battle_on(street(), at(6, 0));
    let s = replay(
        s,
        &[
            burst(at(5, 0)),
            Command::Battle(BattleCommand::EndTurn),
            Command::Battle(BattleCommand::EndTurn),
        ],
    );
    let b = s.battle().unwrap();
    assert_eq!(b.active(), Some(UnitId(1)));
    assert!(b.has_status(UnitId(1), Status::Burning));
    assert_eq!(b.unit(UnitId(1)).map(|u| u.hp()), Some(10 - BURN_DAMAGE));
}

#[test]
fn steam_blocks_sight_through_it_and_out_of_it_but_not_between_neighbours() {
    let state = flooded_then_burnt();
    let g = state.grid();
    // (5, 1) holds steam.
    assert!(
        !has_line_of_sight(g, at(0, 1), at(8, 1)),
        "through the steam"
    );
    assert!(has_line_of_sight(g, at(0, 3), at(8, 3)), "a clear row");
    assert!(
        !has_line_of_sight(g, at(5, 1), at(5, 3)),
        "out of the steam"
    );
    assert!(!has_line_of_sight(g, at(5, 3), at(5, 1)), "into the steam");
    assert!(
        has_line_of_sight(g, at(5, 1), at(5, 2)),
        "neighbours still see each other"
    );
    assert!(has_line_of_sight(g, at(5, 2), at(5, 1)));
}

#[test]
fn steam_keeps_civilians_from_witnessing() {
    // An enemy at (5, 3) and a civilian at (5, 0)... the line between them crosses the
    // steam at (5, 1), so the civilian sees nothing; one at (8, 3) sees the enemy.
    let s = flooded_then_burnt();
    let mut grid = s.grid().clone();
    let mut b = Battle::with_civilians(
        vec![
            Unit::new(UnitId(1), Side::Squad, at(0, 3), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(5, 3), 10, 1)
                .with_kind(sim::battle::UnitKind::Window),
        ],
        vec![
            Civilian::new(CivilianId(1), at(5, 0), Affiliation::Public),
            Civilian::new(CivilianId(2), at(8, 3), Affiliation::Public),
        ],
    );
    b.apply(&mut grid, BattleCommand::Delay { unit: UnitId(1) })
        .unwrap();
    let seen = |id| {
        b.crowd()
            .present()
            .iter()
            .find(|c| c.id() == CivilianId(id))
            .map(|c| c.awareness())
    };
    assert_eq!(seen(1), Some(Awareness::Unaware));
    assert_eq!(seen(2), Some(Awareness::Witness));
}

/// Golden: a street flooded, burnt and fought over. The tally and hash are pinned so
/// any change in the surface rules shows up as a reviewed diff.
#[test]
fn golden_flood_and_fire() {
    // Recorded before oil, foam and gas leaks. Old recordings must keep reaching this hash.
    let s = battle_on(street(), at(6, 2)).without_spills();
    let mut log = vec![
        burst(at(4, 0)),
        burst(at(5, 0)),
        step(at(6, 1)),
        step(at(6, 0)),
    ];
    for _ in 0..3 {
        log.push(Command::Battle(BattleCommand::EndTurn));
        log.push(Command::Battle(BattleCommand::EndTurn));
    }
    let end = replay(s, &log);
    insta::assert_debug_snapshot!("golden_flood_and_fire_collateral", end.collateral());
    // Legacy recordings must still validate against their original encoding.
    assert_eq!(sim::replay::legacy_state_hash(&end), 0xf811b71d6ed8a07d);
    insta::assert_snapshot!(
        "golden_flood_and_fire_hash",
        format!("{:016x}", state_hash(&end))
    );
}

fn material() -> impl Strategy<Value = Material> {
    prop_oneof![Just(Material::Wood), Just(Material::Concrete)]
}

fn system() -> impl Strategy<Value = EmbeddedSystem> {
    prop_oneof![
        Just(EmbeddedSystem::WaterMain),
        Just(EmbeddedSystem::PowerConduit),
        Just(EmbeddedSystem::GasLine),
        Just(EmbeddedSystem::OilLine),
        Just(EmbeddedSystem::Sprinkler),
    ]
}

/// What happens to a random map: a burst at a cell, or one environment phase.
#[derive(Clone, Debug)]
enum Event {
    Burst(GridPos),
    Tick,
}

fn event() -> impl Strategy<Value = Event> {
    prop_oneof![
        (0u16..6, 0u16..6).prop_map(|(x, y)| Event::Burst(at(x, y))),
        Just(Event::Tick),
    ]
}

proptest! {
    /// On any map and any mix of bursts and environment phases, surfaces lie only on
    /// cells that hold them, and no timed surface or cloud outlasts its rounds.
    #[test]
    fn surfaces_stay_on_cells_that_hold_them_and_within_their_rounds(
        floors in prop::collection::vec(material(), 36),
        walls in prop::collection::vec((0u16..6, 0u16..6, system(), material()), 0..8),
        events in prop::collection::vec(event(), 0..40),
    ) {
        let mut b = TileGridBuilder::new(6, 6, 1);
        for (i, m) in floors.iter().enumerate() {
            b.place(at(i as u16 % 6, i as u16 / 6), floor(*m));
        }
        for (x, y, sys, m) in walls {
            let mut wall = wall_with(sys);
            wall.material = m;
            b.place(at(x, y), wall);
        }
        let mut g = b.build();
        for e in events {
            match e {
                Event::Burst(p) => { let _ = g.damage(p, 99); }
                Event::Tick => { let _ = g.tick_surfaces(); }
            }
        }
        for (p, part) in g.iter() {
            if let Some(surface) = g.surface(p) {
                let part = part.expect("a surface lies on a part");
                prop_assert!(!part.blocks(), "{:?} on a {:?} at {:?}", surface, part.kind, p);
                match surface {
                    Surface::Water => {}
                    Surface::ElectrifiedWater { rounds } => {
                        prop_assert!((1..=ELECTRIFIED_ROUNDS).contains(&rounds));
                    }
                    Surface::Fire { rounds } => prop_assert!((1..=FIRE_ROUNDS).contains(&rounds)),
                    Surface::Oil => {}
                    Surface::BurningOil { rounds } => {
                        prop_assert!((1..=OIL_FIRE_ROUNDS).contains(&rounds));
                    }
                    Surface::Foam { rounds } => prop_assert!((1..=FOAM_ROUNDS).contains(&rounds)),
                }
            }
            if let Some(Cloud::Steam { rounds }) = g.cloud(p) {
                prop_assert!((1..=STEAM_ROUNDS).contains(&rounds));
            }
        }
    }
}

// Enemies avoid hazards (ADR 0003's open gap): fire and electrified water cost more in the
// enemy route search, so an enemy goes round them when a reasonable way exists, and still
// crosses them when nothing else reaches its target. The extra cost is a search weight
// only; the enemy still pays ordinary AP for each step.

/// A plain wall with nothing inside it.
fn plain_wall() -> MapPart {
    MapPart {
        kind: PartKind::Wall,
        material: Material::Concrete,
        owner: Some(OWNER),
        value: 50,
        hp: 10,
        embedded: None,
    }
}

/// A burst gas line at (4, 3) lights a plus of fire: (4,2), (3,3), (4,3), (5,3), (4,4).
fn fire_across_row_3(w: u16, d: u16, battle: Battle) -> SimState {
    let g = map(w, d, &[(at(4, 3), wall_with(EmbeddedSystem::GasLine))]);
    replay(SimState::mission(g, 1, battle, 0), &[burst(at(4, 3))])
}

fn on_fire(g: &TileGrid, p: GridPos) -> bool {
    matches!(g.surface(p), Some(Surface::Fire { .. }))
}

/// Play the active enemy's whole turn with the AI and return the cells it stepped on.
/// `None` if the state has no battle.
fn enemy_walk(state: SimState) -> Option<Vec<GridPos>> {
    let mut s = state;
    let mut cells = Vec::new();
    let plan = sim::enemy_ai::plan_turn(s.grid(), s.battle()?);
    for c in plan {
        if let BattleCommand::Move { to, .. } = c {
            cells.push(to);
        }
        s = replay(s, &[Command::Battle(c)]);
    }
    Some(cells)
}

#[test]
fn an_enemy_goes_round_fire_when_a_way_round_exists() {
    // Enemy at (0,3) and its target at (8,3), on a row the fire crosses. Rows 1 and 5
    // are open, so a short detour avoids every fire cell.
    let s = fire_across_row_3(
        9,
        7,
        Battle::new(vec![
            Unit::new(UnitId(10), Side::Enemy, at(0, 3), 10, 9),
            Unit::new(UnitId(1), Side::Squad, at(6, 3), 10, 1),
        ]),
    );
    let grid = s.grid().clone();
    let walked = enemy_walk(s).unwrap();
    assert!(!walked.is_empty(), "the enemy moved");
    for cell in &walked {
        assert!(
            !on_fire(&grid, *cell),
            "stepped into fire at {cell:?}: {walked:?}"
        );
    }
}

#[test]
fn an_enemy_still_crosses_fire_when_nothing_else_reaches_its_target() {
    // A one-row corridor: walls above and below row 0, fire across it. The only way to
    // the target is through the fire, so the enemy must still walk in rather than stall.
    let mut parts = vec![(at(2, 1), wall_with(EmbeddedSystem::GasLine))];
    for x in 0..7u16 {
        if x != 2 {
            parts.push((at(x, 1), plain_wall()));
        }
    }
    let g = map(7, 2, &parts);
    let start = SimState::mission(
        g,
        1,
        Battle::new(vec![
            Unit::new(UnitId(10), Side::Enemy, at(0, 0), 10, 9),
            Unit::new(UnitId(1), Side::Squad, at(6, 0), 10, 1),
        ]),
        0,
    );
    let s = replay(start, &[burst(at(2, 1))]);
    assert!(
        on_fire(s.grid(), at(2, 0)),
        "the burst set the corridor on fire"
    );
    let grid = s.grid().clone();
    let walked = enemy_walk(s).unwrap();
    // Every way past x = 2 is on fire: (2,0) burns, and so does the rubble the burst left
    // at (2,1). An enemy that refused hazards outright would stall at (1,0). It must walk
    // into a burning cell instead.
    assert!(
        walked.iter().any(|c| on_fire(&grid, *c)),
        "with no way round, the enemy still walks into the fire: {walked:?}"
    );
}

#[test]
fn an_enemy_goes_round_electrified_water_when_a_way_round_exists() {
    // A burst main floods a diamond around (4,3); a cut conduit at (4,1) electrifies all
    // of it: (2..=6, 3) and the cells round it on rows 2, 4 and 5. Row 0, row 1 and row 6
    // stay dry, so there is a way round.
    let g = map(
        9,
        7,
        &[
            (at(4, 3), wall_with(EmbeddedSystem::WaterMain)),
            (at(4, 1), wall_with(EmbeddedSystem::PowerConduit)),
        ],
    );
    let start = SimState::mission(
        g,
        1,
        Battle::new(vec![
            Unit::new(UnitId(10), Side::Enemy, at(0, 3), 10, 9),
            Unit::new(UnitId(1), Side::Squad, at(6, 3), 10, 1),
        ]),
        0,
    );
    let s = replay(start, &[burst(at(4, 3)), burst(at(4, 1))]);
    assert!(live(s.grid(), at(3, 3)), "the water on row 3 is live");
    let grid = s.grid().clone();
    let walked = enemy_walk(s).unwrap();
    assert!(!walked.is_empty(), "the enemy moved");
    for cell in &walked {
        assert!(
            !live(&grid, *cell),
            "stepped into live water at {cell:?}: {walked:?}"
        );
    }
}

#[test]
fn reachable_paths_stop_at_the_first_turn_ending_hazard() {
    let g = map(
        9,
        1,
        &[
            (at(4, 0), wall_with(EmbeddedSystem::WaterMain)),
            (at(6, 0), wall_with(EmbeddedSystem::PowerConduit)),
        ],
    );
    let b = Battle::new(vec![
        Unit::new(UnitId(1), Side::Squad, at(1, 0), 10, 9),
        Unit::new(UnitId(2), Side::Enemy, at(8, 0), 10, 1),
    ]);
    let s = replay(
        SimState::mission(g, 1, b, 0),
        &[burst(at(4, 0)), burst(at(6, 0))],
    );
    assert!(live(s.grid(), at(2, 0)));
    let b = s.battle().unwrap();
    assert_eq!(b.route(s.grid(), at(2, 0)), Some(vec![at(2, 0)]));
    assert_eq!(b.route(s.grid(), at(3, 0)), None);
    assert!(!b.reach(s.grid()).contains_key(&at(3, 0)));
}
