use sim::battle::Battle;

fn main() {
    // After ADR 0006 a battle is built from its units alone; the map comes from the
    // state that owns it. Passing a grid to the constructor must not compile.
    let _ = Battle::new(sim::grid::TileGrid::new(2, 2, 1), Vec::new());
}
