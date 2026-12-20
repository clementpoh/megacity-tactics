//! Installed equipment is part of the map. Destruction disables its controls.
use super::{Cloud, GridPos, PartKind, STEAM_ROUNDS, TileGrid, TileGridBuilder};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    Door,
    Console { door: GridPos },
    Lift,
    Vent,
    Device(super::Device),
}

impl TileGridBuilder {
    pub(crate) fn install(&mut self, p: GridPos, fixture: Fixture) {
        self.grid.fixtures.push((p, fixture));
    }
}

impl TileGrid {
    pub fn fixtures(&self) -> &[(GridPos, Fixture)] {
        &self.fixtures
    }
    pub fn fixture(&self, p: GridPos) -> Option<Fixture> {
        let fixture = self.fixtures.iter().find(|(at, _)| *at == p)?.1;
        let support = match fixture {
            Fixture::Device(_) => {
                return (self.get(p)?.kind != PartKind::Rubble).then_some(fixture);
            }
            Fixture::Door => PartKind::Wall,
            Fixture::Console { .. } | Fixture::Vent => PartKind::Prop,
            Fixture::Lift => PartKind::Floor,
        };
        (self.get(p)?.kind == support).then_some(fixture)
    }
    pub(crate) fn open_door(&mut self, p: GridPos) -> bool {
        if self.fixture(p) != Some(Fixture::Door) {
            return false;
        }
        let Some(index) = self.index(p) else {
            return false;
        };
        let Some(cell) = self.cells[index].as_mut() else {
            return false;
        };
        cell.kind = PartKind::Floor;
        true
    }
    pub(crate) fn vent(&mut self, p: GridPos) {
        for x in p.x.saturating_sub(1)..=p.x.saturating_add(1) {
            let at = GridPos {
                x,
                y: p.y.saturating_sub(1),
                ..p
            };
            if let Some(i) = self.index(at)
                && self.holds_surface(i)
            {
                self.clouds[i] = Some(Cloud::Steam {
                    rounds: STEAM_ROUNDS,
                });
            }
        }
    }
}
