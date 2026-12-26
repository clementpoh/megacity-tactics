//! Shared floor arenas for headless game tests.
use sim::grid::{GridPos, MapPart, Material, PartKind, TileGrid, TileGridBuilder};

pub fn at(x: u16, y: u16) -> GridPos {
    GridPos { x, y, z: 0 }
}

pub fn concrete(value: u32, hp: u16) -> MapPart {
    MapPart {
        kind: PartKind::Floor,
        material: Material::Concrete,
        owner: None,
        value,
        hp,
        embedded: None,
    }
}

pub fn floor(w: u16, h: u16, value: u32, hp: u16) -> TileGrid {
    let mut b = TileGridBuilder::new(w, h, 1);
    for y in 0..h {
        for x in 0..w {
            b.place(at(x, y), concrete(value, hp));
        }
    }
    b.build()
}
