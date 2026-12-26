//! People without a gun come at the squad from cover to cover, and wait a turn rather than
//! walk down a lane they can see is on Guard (ADR 0003, amended 2026-12-26). Creatures never
//! come here, so they keep charging.
use super::gunner::walks;
use super::*;
use crate::ap::AP_CAP;
use crate::ranged::{cover_against, guards};
use crate::turn::UnitId;
use std::cmp::Reverse;

/// What a place out of sight of everyone it can see is worth, in quarter-points of ground
/// gained. Cover counts for the accuracy it costs a shooter, on the same scale.
const HIDDEN: i32 = 50;
/// What each step into a lane on Guard costs, on the same scale.
const WATCHED: i32 = 10;
/// Steps on Guard that count. A Guard rarely holds more shots than this.
const WATCHED_STEPS: usize = 2;

/// Where a person without a gun who sees the squad walks this turn. `None` leaves the turn to
/// the ordinary approach, because they are armed, hold a post, see nobody, are already beside
/// someone, or have no way there.
///
/// If they can reach someone and still strike, they do, by the way with the fewest steps on
/// Guard. Otherwise they stop at the best place that gives up no ground: out of sight, or
/// behind cover. With AP saved to the cap they have waited long enough, and have to gain some.
pub(super) fn orders(grid: &TileGrid, battle: &Battle, id: UnitId) -> Option<Vec<Command>> {
    // Someone who hides has to remember where they saw the squad, or they would never come out
    // again. A dispatch without that memory (ADR 0038), or from before blows got lighter, keeps
    // the straight approach.
    let me = battle.unit(id).filter(|me| {
        battle.pressure.is_some()
            && battle.lighter_blows()
            && me.kind() == UnitKind::Standard
            && me.weapon().is_none()
    })?;
    if battle.guard_post(id).is_some() || adjacent_enemy(grid, battle, id, me.side()).is_some() {
        return None;
    }
    let goal = nearest_enemy(grid, battle, id, me.side())?;
    let seen: Vec<&Unit> = visible_enemies(grid, battle, id, me.side()).collect();
    let budget = battle.ap_units(id);
    let paths = walks(grid, battle, me, budget);
    let way = |at: GridPos| {
        let mut steps = Vec::new();
        let mut cell = at;
        while let Some((_, Some(previous))) = paths.get(&cell) {
            steps.push(cell);
            cell = *previous;
        }
        steps.reverse();
        steps
    };
    let watched = |at: GridPos| {
        let on_guard = |p: &GridPos| {
            seen.iter()
                .any(|agent| agent.watching() && guards(grid, agent, *p))
        };
        way(at).iter().filter(|p| on_guard(p)).count()
    };
    let walk = |at: GridPos| {
        way(at)
            .into_iter()
            .map(|to| Command::Move { unit: id, to })
            .collect()
    };

    let strike = u16::from(ATTACK_AP) * UNITS_PER_AP;
    let beside = paths
        .iter()
        .filter(|(at, (cost, _))| {
            cost + strike <= budget && seen.iter().any(|t| in_melee_reach(grid, **at, t.pos()))
        })
        .min_by_key(|&(&at, &(cost, _))| (watched(at), cost, at));
    if let Some((&at, _)) = beside {
        return Some(walk(at));
    }

    let to_go = crate::path::reachable(grid, goal, u32::MAX, |p| {
        p != me.pos() && (!battle.grid_free(p) || is_hazard(grid, battle, me, p))
    });
    let far = *to_go.get(&me.pos())?;
    let waited = budget >= u16::from(AP_CAP) * UNITS_PER_AP;
    paths
        .iter()
        .filter_map(|(&at, &(cost, _))| {
            let gained = i32::try_from(far.checked_sub(*to_go.get(&at)?)?).ok()?;
            if waited && gained == 0 {
                return None;
            }
            let hidden = seen
                .iter()
                .all(|t| !crate::los::has_line_of_sight(grid, t.pos(), at));
            let shelter = if hidden {
                HIDDEN
            } else {
                let cover = |t: &&Unit| cover_against(grid, at, t.pos()).penalty();
                i32::from(seen.iter().map(cover).min()?)
            };
            let exposed = i32::try_from(watched(at).min(WATCHED_STEPS)).ok()? * WATCHED;
            Some((gained + shelter - exposed, Reverse(cost), Reverse(at)))
        })
        .max()
        .map(|(_, _, Reverse(at))| walk(at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fog::Facing;
    use crate::grid::{Material, PartKind, TileGridBuilder};
    use crate::los::has_line_of_sight;
    use crate::prototype_map::part;
    use crate::ranged::CARBINE;
    use crate::replay::SimState;

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    fn room(walls: &[GridPos]) -> TileGrid {
        let mut g = TileGridBuilder::new(14, 7, 1);
        for x in 0..14 {
            for y in 0..7 {
                let kind = if walls.contains(&at(x, y)) {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                g.place(at(x, y), part(kind, Material::Concrete, None, 0));
            }
        }
        g.build()
    }

    const THUG: UnitId = UnitId(1);
    const AGENT: GridPos = GridPos { x: 1, y: 3, z: 0 };

    fn steps(plan: &[Command]) -> Vec<GridPos> {
        plan.iter()
            .filter_map(|c| match c {
                Command::Move { to, .. } => Some(*to),
                _ => None,
            })
            .collect()
    }

    /// A hall with one pillar beside the straight way from the thug to an armed agent.
    fn hall() -> TileGrid {
        room(&[at(6, 2)])
    }

    /// The agent acts first, so it can go on Guard before the thug moves.
    fn facing_off(kind: UnitKind, from: GridPos) -> Battle {
        let mut battle = Battle::new(vec![
            Unit::with_facing(THUG, Side::Enemy, from, 10, 5, Facing::West).with_kind(kind),
            Unit::with_facing(UnitId(2), Side::Squad, AGENT, 10, 9, Facing::East)
                .with_weapon(CARBINE),
        ]);
        battle.pressure = Some(Default::default());
        battle
    }

    fn agent_turn(b: &mut Battle, grid: &mut TileGrid, watch: bool) {
        let unit = UnitId(2);
        if watch {
            b.apply(grid, Command::Watch { unit }).unwrap();
        }
        if b.active() == Some(unit) {
            b.apply(grid, Command::EndTurn).unwrap();
        }
    }

    #[test]
    fn a_person_without_a_gun_stops_out_of_sight_and_a_creature_does_not() {
        let mut grid = hall();
        let mut b = facing_off(UnitKind::Standard, at(9, 3));
        agent_turn(&mut b, &mut grid, false);
        let last = *steps(&plan_turn(&grid, &b)).last().unwrap();
        assert!(!has_line_of_sight(&grid, AGENT, last), "{last:?}");
        assert!(last.x < 9, "and it is nearer than before: {last:?}");

        let mut b = facing_off(UnitKind::Window, at(9, 3));
        agent_turn(&mut b, &mut grid, false);
        let last = *steps(&plan_turn(&grid, &b)).last().unwrap();
        assert!(has_line_of_sight(&grid, AGENT, last), "{last:?}");
    }

    #[test]
    fn a_dispatch_from_before_lighter_blows_keeps_the_straight_approach() {
        let start = SimState::mission(hall(), 1, facing_off(UnitKind::Standard, at(9, 3)), 0);
        let mut state = start.without_lighter_blows();
        let end = crate::replay::Command::Battle(Command::EndTurn);
        crate::replay::apply(&mut state, &end).unwrap();
        let last = *steps(&plan_turn(state.grid(), state.battle().unwrap()))
            .last()
            .unwrap();
        assert!(has_line_of_sight(state.grid(), AGENT, last), "{last:?}");
    }

    #[test]
    fn a_person_waits_out_a_guard_they_can_see_and_then_comes() {
        // Open floor all the way, so there is nowhere to hide.
        let mut grid = room(&[]);
        let from = at(9, 3);
        let mut b = facing_off(UnitKind::Standard, from);
        agent_turn(&mut b, &mut grid, true);
        let plan = plan_turn(&grid, &b);
        assert_eq!(steps(&plan), [], "it holds while the lane is on Guard");
        for c in plan {
            b.apply(&mut grid, c).unwrap();
        }
        agent_turn(&mut b, &mut grid, true);
        assert_eq!(b.ap(THUG), AP_CAP);
        let last = *steps(&plan_turn(&grid, &b)).last().unwrap();
        assert!(
            last.x < from.x,
            "with its AP saved up it comes on: {last:?}"
        );
    }

    #[test]
    fn a_person_who_can_reach_someone_strikes_through_a_guard() {
        let mut grid = room(&[]);
        let mut b = facing_off(UnitKind::Standard, at(4, 3));
        agent_turn(&mut b, &mut grid, true);
        let plan = plan_turn(&grid, &b);
        let last = *steps(&plan).last().unwrap();
        assert!(in_melee_reach(&grid, last, AGENT));
        assert!(plan.iter().any(|c| matches!(c, Command::Attack { .. })));
    }

    #[test]
    fn someone_going_from_cover_to_cover_still_arrives() {
        let mut grid = room(&[at(4, 2), at(6, 4), at(7, 2)]);
        let mut b = facing_off(UnitKind::Standard, at(9, 3));
        for _ in 0..12 {
            agent_turn(&mut b, &mut grid, false);
            for c in plan_turn(&grid, &b) {
                b.apply(&mut grid, c).unwrap();
                if matches!(c, Command::Attack { .. }) {
                    return;
                }
            }
        }
        panic!("it never reached the agent: {:?}", b.unit(THUG));
    }
}
