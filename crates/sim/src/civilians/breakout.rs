//! Getting out of a hazard and off the map (ADR 0028, sections 7 and 8).
use super::*;

/// The first step of the shortest way out of the hazard at `from`, through more of it if
/// need be. `free` says which cells nobody stands on. Plain water harms nobody, so a way
/// through water alone comes first, however long, and only someone already in fire or live
/// water runs through more of either.
pub(super) fn step(
    grid: &TileGrid,
    from: GridPos,
    free: &impl Fn(GridPos) -> bool,
) -> Option<GridPos> {
    let clear = |q: GridPos| !is_hazard(grid, q);
    step_toward(grid, from, &|q| free(q) && !harms(grid, q), &clear).or_else(|| {
        harms(grid, from)
            .then(|| step_toward(grid, from, free, &clear))
            .flatten()
    })
}

fn harms(grid: &TileGrid, p: GridPos) -> bool {
    matches!(
        grid.surface(p),
        Some(Surface::Fire { .. } | Surface::ElectrifiedWater { .. })
    )
}

impl Crowd {
    /// Bystanders who ran off the map on their own. An evacuation is orderly, and a patient
    /// is carried out, so neither counts. Always 0 under the older rules.
    pub fn fled(&self) -> u32 {
        if !self.unrest {
            return 0;
        }
        let fled = self.evacuated.iter().filter(|c| {
            c.role == Role::Bystander && c.movement == Movement::Fleeing && c.down().is_none()
        });
        u32::try_from(fled.count()).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Battle, Command as Order, Side, Unit};
    use crate::grid::{Element, Material, PartKind, TileGridBuilder};
    use crate::replay::{Command, SimState, apply};
    use crate::scrutiny::{FLED_PER_SCRUTINY, from_fled};

    const ID: CivilianId = CivilianId(1);
    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }

    /// A corridor of `width` cells, under water from `wet.start` up to `wet.end`.
    fn corridor(width: u16, wet: std::ops::Range<u16>, exits: &[u16]) -> TileGrid {
        let mut b = TileGridBuilder::new(width, 1, 1);
        for x in 0..width {
            b.place(
                at(x),
                crate::prototype_map::part(PartKind::Floor, Material::Concrete, None, 0),
            );
            if wet.contains(&x) {
                b.water(at(x));
            }
        }
        for &x in exits {
            b.exit(at(x));
        }
        b.build()
    }

    fn crowd(unrest: bool, people: impl IntoIterator<Item = Civilian>) -> Crowd {
        let mut crowd = Crowd::new(people);
        crowd.unrest = unrest;
        crowd
    }

    fn phase(grid: &mut TileGrid, crowd: &mut Crowd) -> Option<GridPos> {
        crowd.civilian_phase(grid, (&[], None), None, false);
        crowd.get(ID).map(Civilian::pos)
    }

    #[test]
    fn someone_caught_in_a_flood_wades_out_the_short_way_and_leaves() {
        let mut grid = corridor(12, 2..9, &[11]);
        let mut crowd = crowd(true, [Civilian::new(ID, at(6), Affiliation::Public)]);
        // Three cells of water to the east, five to the west.
        assert_eq!(phase(&mut grid, &mut crowd), Some(at(8)));
        assert_eq!(phase(&mut grid, &mut crowd), Some(at(10)));
        assert_eq!(phase(&mut grid, &mut crowd), None);
        assert_eq!(crowd.fled(), 1);
    }

    /// A wooden corridor, one cell per letter: `f` burns, `w` is under water, the last cell
    /// is an exit.
    fn burning(cells: &str) -> TileGrid {
        let width = u16::try_from(cells.len()).unwrap_or(0);
        let mut b = TileGridBuilder::new(width, 1, 1);
        for x in 0..width {
            b.place(
                at(x),
                crate::prototype_map::part(PartKind::Floor, Material::Wood, None, 0),
            );
        }
        b.exit(at(width - 1));
        let mut grid = b.build();
        for (x, cell) in (0..).zip(cells.chars()) {
            match cell {
                'f' => grid.hit(at(x), Element::Fire),
                'w' => grid.hit(at(x), Element::Water),
                _ => {}
            }
        }
        grid
    }

    #[test]
    fn people_run_through_fire_only_when_already_in_it_with_no_other_way() {
        let step = |cells: &str, x| super::step(&burning(cells), at(x), &|_| true);
        // Wading: the long way through water beats one cell of fire.
        assert_eq!(step(".fwwwww..", 2), Some(at(3)));
        // Water with fire on both sides: stay in the water.
        assert_eq!(step(".fwf.", 2), None);
        // In the fire, beside water: out through the water.
        assert_eq!(step("..ffwww..", 3), Some(at(4)));
        // In the fire with fire on both sides: the short way through it.
        assert_eq!(step(".fffff.", 2), Some(at(1)));
    }

    #[test]
    fn nobody_outside_a_fire_runs_into_it_to_reach_an_exit() {
        let mut grid = burning("...f..");
        let runner = Civilian {
            movement: Movement::Fleeing,
            ..Civilian::new(ID, at(2), Affiliation::Public)
        };
        let mut crowd = crowd(true, [runner]);
        for _ in 0..3 {
            let pos = phase(&mut grid, &mut crowd);
            assert!(pos.is_some_and(|p| p.x < 3), "{pos:?}");
        }
    }

    #[test]
    fn earlier_dispatches_stay_put_inside_a_hazard() {
        let mut grid = corridor(12, 2..9, &[11]);
        let mut crowd = crowd(false, [Civilian::new(ID, at(5), Affiliation::Public)]);
        assert_eq!(phase(&mut grid, &mut crowd), Some(at(5)));
        assert_eq!(crowd.fled(), 0);
    }

    #[test]
    fn the_press_steps_out_of_a_hazard_it_was_filming() {
        let mut grid = corridor(9, 2..9, &[]);
        let mut crowd = crowd(true, [Civilian::press(ID, at(3))]);
        assert_eq!(phase(&mut grid, &mut crowd), Some(at(1)));
        assert_eq!(phase(&mut grid, &mut crowd), Some(at(1)));
    }

    /// Two idle units at the west end, and `people` already on their way to the east exit.
    fn street(unrest: bool, movement: Movement, people: u16) -> SimState {
        let civilians = (1..=people).map(|n| Civilian {
            movement,
            ..Civilian::new(CivilianId(n), at(12 - n), Affiliation::Public)
        });
        let mut battle = Battle::with_civilians(
            vec![
                Unit::new(UnitId(1), Side::Squad, at(0), 9, 10),
                Unit::new(UnitId(2), Side::Enemy, at(1), 9, 5),
            ],
            civilians.collect(),
        );
        battle.set_persistent_exits(unrest);
        SimState::mission(corridor(12, 0..0, &[11]), 7, battle, 0)
    }

    fn drawn(mut state: SimState, rounds: u32) -> (u32, u32) {
        while state.battle().is_some_and(|b| b.round_number() <= rounds) {
            assert_eq!(apply(&mut state, &Command::Battle(Order::EndTurn)), Ok(()));
        }
        let fled = state.battle().map_or(0, |b| b.crowd().fled());
        (fled, state.event_scrutiny())
    }

    #[test]
    fn every_second_runaway_draws_scrutiny_and_evacuees_draw_none() {
        for people in 1..=5 {
            let expected = from_fled(u32::from(people));
            assert_eq!(expected, u32::from(people) / FLED_PER_SCRUTINY);
            assert_eq!(
                drawn(street(true, Movement::Fleeing, people), 6),
                (u32::from(people), expected)
            );
            assert_eq!(drawn(street(true, Movement::Evacuating, people), 6), (0, 0));
            assert_eq!(drawn(street(false, Movement::Fleeing, people), 6), (0, 0));
        }
    }
}
