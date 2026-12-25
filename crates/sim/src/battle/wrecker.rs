//! A Sumper breaks the water mains (ADR 0053). The blows are the ordinary attack on a wall,
//! so a main takes several and the squad has time to step in. The Bureau does not pay.
use super::*;
use crate::crews::Crew;

impl Battle {
    /// Whether this one has gone to break the pipes. The rest of the patrol fights.
    pub fn wrecking(&self, id: UnitId) -> bool {
        self.crew.is_some_and(Crew::breaks_mains) && self.errand_runner() == Some(id)
    }

    /// A main or tank with water still behind it. Shutting the line off saves it.
    pub fn worth_breaking(grid: &TileGrid, at: GridPos) -> bool {
        !grid.switched(at)
            && grid
                .get(at)
                .and_then(|part| part.embedded)
                .is_some_and(|e| {
                    matches!(
                        e.system,
                        EmbeddedSystem::WaterMain | EmbeddedSystem::WaterTank
                    )
                })
    }

    /// Whether the damage from `command` is a gunman's own work, and so not the Bureau's
    /// bill. Creatures that smash through walls are still counted against the mission, as
    /// they always were.
    pub(crate) fn sabotage(&self, command: Command) -> bool {
        matches!(command, Command::AttackPart { unit, .. } if self.unit(unit).is_some_and(|u| {
            u.side == Side::Enemy && u.kind == UnitKind::Standard
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        enemy_ai::plan_turn,
        grid::{Embedded, FactionId, MapPart, Material, TileGridBuilder},
        prototype_map::part,
        replay::{self, Command as Order, SimState},
        results::{MissionContext, Stance, mission_report},
    };

    const WRECKER: UnitId = UnitId(1);
    const GUNMAN: UnitId = UnitId(2);
    const HOST: FactionId = FactionId(1);
    const UTILITY: FactionId = FactionId(2);

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    const MAIN: GridPos = GridPos { x: 7, y: 0, z: 0 };

    const FAR: GridPos = GridPos { x: 15, y: 6, z: 0 };

    /// A patrol two steps from a wall with a main in it, and an agent.
    fn hall(crew: Crew, agent: GridPos, shut: bool) -> SimState {
        let mut map = TileGridBuilder::new(16, 7, 1);
        for x in 0..16 {
            for y in 0..7 {
                map.place(at(x, y), part(PartKind::Floor, Material::Metal, None, 9));
            }
        }
        map.place(
            MAIN,
            MapPart {
                value: 50,
                embedded: Some(Embedded {
                    system: EmbeddedSystem::WaterMain,
                    owner: Some(UTILITY),
                    value: 200,
                }),
                ..part(PartKind::Wall, Material::Concrete, Some(HOST), 8)
            },
        );
        let b = Battle::new(vec![
            Unit::new(WRECKER, Side::Enemy, at(7, 3), 8, 20),
            Unit::new(GUNMAN, Side::Enemy, at(6, 5), 8, 2).with_weapon(crate::ranged::PISTOL),
            Unit::new(UnitId(9), Side::Squad, agent, 10, 1),
        ])
        .with_crew(crew);
        let mut grid = map.build();
        if shut {
            grid.switch_line(MAIN);
        }
        SimState::mission(grid, 5, b, 0)
    }

    #[test]
    fn a_sumper_bursts_the_main_and_the_bureau_does_not_pay() {
        let mut state = hall(Crew::Sumpers, FAR, false);
        let mut blows = 0;
        for _ in 0..40 {
            let b = state.battle().unwrap();
            if !Battle::worth_breaking(state.grid(), MAIN) {
                break;
            }
            let orders = if b.active() == Some(WRECKER) {
                plan_turn(state.grid(), b)
            } else {
                vec![Command::EndTurn]
            };
            for order in orders {
                blows += u32::from(matches!(order, Command::AttackPart { .. }));
                replay::apply(&mut state, &Order::Battle(order)).unwrap();
            }
        }
        assert!(blows > 1, "the squad has time to step in: {blows}");
        assert!(crate::silt::is_water(state.grid(), at(7, 1)));
        assert_eq!(state.sabotage().get(&UTILITY), Some(&200));
        assert_eq!(state.sabotage().get(&HOST), Some(&50));
        assert!(state.collateral().is_empty());
        let host = MissionContext {
            district_owner: UTILITY,
            stance: Stance::Uninvited,
        };
        assert_eq!(mission_report(&state, host).standing.from_collateral, 0);
        // People still notice.
        assert_eq!(state.event_scrutiny(), crate::scrutiny::BURST);
    }

    #[test]
    fn the_same_main_is_on_the_bill_when_an_agent_breaks_it() {
        let mut state = hall(Crew::Sumpers, at(7, 1), false);
        for _ in 0..40 {
            let active = state.battle().unwrap().active();
            let hit = Command::AttackPart {
                unit: UnitId(9),
                at: MAIN,
            };
            let agent = active == Some(UnitId(9));
            if !agent || replay::apply(&mut state, &Order::Battle(hit)).is_err() {
                replay::apply(&mut state, &Order::Battle(Command::EndTurn)).unwrap();
            }
        }
        assert_eq!(state.collateral().get(&UTILITY), Some(&200));
        assert!(state.sabotage().is_empty());
    }

    #[test]
    fn only_a_sumper_without_a_gun_goes_and_only_while_there_is_water_to_steal() {
        let strikes = |state: &SimState| {
            plan_turn(state.grid(), state.battle().unwrap())
                .iter()
                .any(|c| matches!(c, Command::AttackPart { .. }))
        };
        assert!(strikes(&hall(Crew::Sumpers, FAR, false)));
        assert!(!strikes(&hall(Crew::Ferrymen, FAR, false)));
        assert!(
            !hall(Crew::Sumpers, FAR, false)
                .battle()
                .unwrap()
                .wrecking(GUNMAN)
        );
        // An agent beside them comes first.
        let state = hall(Crew::Sumpers, at(7, 4), false);
        let orders = plan_turn(state.grid(), state.battle().unwrap());
        assert!(matches!(orders[0], Command::Attack { .. }), "{orders:?}");
        // Shutting the line off leaves nothing to steal.
        assert!(!strikes(&hall(Crew::Sumpers, FAR, true)));
    }
}
