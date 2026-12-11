use sim::grid::{GridPos, TileGrid};

fn main() {
    let mut g = TileGrid::new(4, 4, 1);
    // Writing a part directly would bypass damage(); after ADR 0006 this is not public.
    g.set(GridPos { x: 0, y: 0, z: 0 }, None);
}
