use sim::grid::{GridPos, TileGrid};
use sim::replay::SimState;

fn main() {
    let mut state = SimState::new(TileGrid::new(1, 1, 1), 1);
    let pos = GridPos { x: 0, y: 0, z: 0 };
    state.grid.damage(pos, 1);
    state.rng.next_u64();
    state.collateral.clear();
    state.battle.take();
}
