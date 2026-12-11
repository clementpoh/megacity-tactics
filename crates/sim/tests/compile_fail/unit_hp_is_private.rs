use sim::battle::{Side, Unit};
use sim::grid::GridPos;
use sim::turn::UnitId;

fn main() {
    let mut u = Unit::new(UnitId(1), Side::Squad, GridPos { x: 0, y: 0, z: 0 }, 10, 9);
    u.hp = 9999; // hit points are changed only through battle commands
}
