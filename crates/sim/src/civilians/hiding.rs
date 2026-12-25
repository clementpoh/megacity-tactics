//! Hiding with nowhere to run (ADR 0025, amended 2026-12-23). A frightened civilian who
//! cannot reach an exit makes for the nearest cell with cover from the thing it fears and
//! stays there. A way out always comes first, so it runs again as soon as one opens.
use super::*;
use crate::ranged::{Cover, cover_against};

/// How far a hiding place must be from the danger, in steps (`noise_distance`).
pub const HIDE_CLEARANCE: u16 = 3;

/// Whether `at` hides someone afraid of `fear`: a part stands between the two, and no
/// hazard is close enough to flee. Nothing hides anyone from a fire or a flood.
pub(super) fn hides_from(grid: &TileGrid, at: GridPos, fear: GridPos, hazards: &[GridPos]) -> bool {
    !is_hazard(grid, fear)
        && noise_distance(fear, at) >= HIDE_CLEARANCE
        && cover_against(grid, at, fear) != Cover::None
        && !hazards
            .iter()
            .any(|h| h.z == at.z && distance(*h, at) <= FLEE_RADIUS)
}

/// Whether `at` shelters someone from `threat`: it cannot be seen from there.
fn shelters(grid: &TileGrid, at: GridPos, threat: Option<GridPos>) -> bool {
    threat.is_none_or(|t| !sees(grid, t, at))
}

impl Crowd {
    /// Tell a civilian to get out of sight of `threat` and stay there. It calms someone who
    /// was running. Without a threat they keep still where they are.
    pub(crate) fn order_shelter(
        &mut self,
        id: CivilianId,
        threat: Option<GridPos>,
    ) -> Result<(), EvacuateError> {
        let c = self.orderable(id)?;
        c.movement = Movement::Sheltering;
        c.fear = threat;
        c.destination = None;
        c.spreading = false;
        Ok(())
    }

    /// Whoever was told to shelter walks to the nearest cell out of the threat's sight. They
    /// stay where they are if they cannot reach one.
    pub(super) fn run_shelter(&mut self, grid: &mut TileGrid, unit_at: &impl Fn(GridPos) -> bool) {
        for i in 0..self.present.len() {
            for _ in 0..CIVILIAN_STEPS {
                let c = self.present[i];
                if c.movement != Movement::Sheltering
                    || !c.can_act(grid)
                    || shelters(grid, c.pos, c.fear)
                {
                    break;
                }
                let next = {
                    let near_hazard = |q: GridPos| {
                        grid.iter().any(|(h, _)| {
                            h.z == q.z && distance(h, q) <= FLEE_RADIUS && is_hazard(grid, h)
                        })
                    };
                    let open = |q: GridPos| {
                        !is_hazard(grid, q) && !unit_at(q) && !self.occupies(q) && !grid.is_exit(q)
                    };
                    let goal = |q: GridPos| shelters(grid, q, c.fear) && !near_hazard(q);
                    step_toward(grid, c.pos, &open, &goal)
                };
                let Some(next) = next else { break };
                self.walk(grid, i, next);
            }
        }
    }

    /// Whether this civilian has gone to ground, for the view. It has no exit to run for.
    pub fn is_hiding(&self, grid: &TileGrid, id: CivilianId) -> bool {
        self.hides
            && self.get(id).is_some_and(|c| {
                c.down().is_none()
                    && c.movement != Movement::Staying
                    && c.destination.is_none()
                    && c.fear.is_some_and(|f| {
                        // Hazards move a civilian on in the next phase. The pose can wait.
                        hides_from(grid, c.pos, f, &[])
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Material, PartKind, TileGridBuilder};

    const ID: CivilianId = CivilianId(1);
    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    const EXIT: GridPos = GridPos { x: 8, y: 4, z: 0 };

    /// A 9 x 5 room with a crate at (6, 2), an exit in the corner and a civilian at (4, 2) who
    /// is afraid of (1, 2), which can be under water.
    fn room(hides: bool, flooded: bool) -> (TileGrid, Crowd) {
        let mut b = TileGridBuilder::new(9, 5, 1);
        for y in 0..5 {
            for x in 0..9 {
                let kind = if (x, y) == (6, 2) {
                    PartKind::Prop
                } else {
                    PartKind::Floor
                };
                b.place(
                    at(x, y),
                    crate::prototype_map::part(kind, Material::Wood, None, 0),
                );
            }
        }
        if flooded {
            b.water(at(1, 2));
        }
        b.exit(EXIT);
        let mut c = Civilian::new(ID, at(4, 2), Affiliation::Public);
        c.take_fright(at(1, 2));
        let mut crowd = Crowd::new([c]);
        crowd.persistent_exits = true;
        crowd.hides = hides;
        (b.build(), crowd)
    }
    fn run(grid: &mut TileGrid, crowd: &mut Crowd, exit_open: bool) -> Option<GridPos> {
        crowd.run_fleeing_and_evacuation(grid, &|p| p == EXIT && !exit_open, &[]);
        crowd.get(ID).map(Civilian::pos)
    }

    #[test]
    fn a_cornered_civilian_hides_behind_the_crate_and_stays() {
        let (mut grid, mut crowd) = room(true, false);
        for _ in 0..3 {
            run(&mut grid, &mut crowd, false);
        }
        assert_eq!(crowd.get(ID).map(Civilian::pos), Some(at(7, 2)));
        assert!(crowd.is_hiding(&grid, ID));
        assert_eq!(run(&mut grid, &mut crowd, false), Some(at(7, 2)));
    }

    #[test]
    fn a_way_out_comes_before_hiding() {
        let (mut grid, mut crowd) = room(true, false);
        // Someone stands on the exit, so there is nowhere to run.
        for _ in 0..3 {
            run(&mut grid, &mut crowd, false);
        }
        assert!(crowd.is_hiding(&grid, ID));
        for _ in 0..3 {
            run(&mut grid, &mut crowd, true);
        }
        assert_eq!(crowd.evacuated().len(), 1);
    }

    #[test]
    fn nobody_hides_beside_a_hazard_or_from_one() {
        let (grid, _) = room(true, false);
        assert!(hides_from(&grid, at(7, 2), at(1, 2), &[]));
        assert!(!hides_from(&grid, at(7, 2), at(1, 2), &[at(8, 2)]));
        let (mut grid, mut crowd) = room(true, true);
        assert!(!hides_from(&grid, at(7, 2), at(1, 2), &[]));
        run(&mut grid, &mut crowd, false);
        assert!(!crowd.is_hiding(&grid, ID));
    }

    #[test]
    fn earlier_deployments_only_step_away() {
        let (mut grid, mut crowd) = room(false, false);
        for _ in 0..3 {
            run(&mut grid, &mut crowd, false);
        }
        assert_ne!(crowd.get(ID).map(Civilian::pos), Some(at(7, 2)));
        assert!(!crowd.is_hiding(&grid, ID));
    }
}
