//! Orders the remaining battle proposals name: finishing a down enemy, striking a
//! civilian, picking up dropped gear, and hearing a shot the squad cannot see.
//! Presentation only. The commands are the ones the battle already accepts.
use super::*;
use sim::battle::Unit;
use sim::civilians::{Noise, noise_distance};
use sim::equipment::Belt;
use sim::events::Event;
use sim::grid::Surface;

/// The belt item selected on the loadout strip, if any.
#[derive(Resource, Default, Clone, Copy)]
pub(super) struct Armed(pub Option<Belt>);

/// Compact health and armour marks for the shot panel.
pub(super) fn target_marks(
    hp: u16,
    full: u16,
    armour: u16,
    armour_full: u16,
    down: bool,
) -> String {
    let row = |left: u16, of: u16, on: char, off: char| {
        let of = of.min(10);
        (0..of)
            .map(|i| if i < left.min(of) { on } else { off })
            .collect::<String>()
    };
    let mut text = format!("HP {}", row(hp, full.max(hp), '●', '○'));
    if armour_full > 0 {
        text.push_str(&format!("  Armour {}", row(armour, armour_full, '■', '□')));
    }
    if down {
        text.push_str("  Down");
    }
    text
}

/// "Pick up, 1 AP" when dropped gear lies on this cell or a neighbour.
pub(super) fn pickup_line(battle: &Battle, from: GridPos, cell: GridPos) -> Option<String> {
    let near = from.z == cell.z && from.x.abs_diff(cell.x) <= 1 && from.y.abs_diff(cell.y) <= 1;
    if !near {
        return None;
    }
    battle
        .dropped()
        .iter()
        .any(|item| item.at == cell)
        .then(|| format!("Pick up, {} AP", sim::battle::TAKE_AP))
}

/// The civilian's state and the exit an evacuate order would send them toward.
pub(super) fn evacuate_line(sim: &BattleSim, cell: GridPos) -> Option<String> {
    let battle = sim.battle()?;
    let grid = sim.state().grid();
    let person = battle.crowd().present().iter().find(|c| c.pos() == cell)?;
    if person.down().is_some() {
        return None;
    }
    let state = inspection::civilian_status(sim, person);
    let exit = battle.crowd().way_out(grid, person.id()).map_or_else(
        || "no exit in reach".to_owned(),
        |at| format!("exit {}, {}", at.x, at.y),
    );
    Some(format!(
        "Evacuate · {state} · {exit} · {} AP",
        sim::civilians::EVACUATE_AP
    ))
}

/// The order a selected belt item gives on `cell`, if the item can be used there.
pub(super) fn belt_order(
    battle: &Battle,
    grid: &TileGrid,
    unit: UnitId,
    item: Belt,
    cell: GridPos,
) -> Option<Command> {
    let actor = battle.unit(unit)?;
    if !actor.holds(item) {
        return None;
    }
    let order = match item {
        Belt::SteamCanister => Command::Throw { unit, at: cell },
        Belt::BreachingCharge => Command::PlaceCharge { unit, at: cell },
        Belt::HomeCharge => Command::PlaceHomeCharge { unit, at: cell },
        Belt::ShapedCharge => Command::PlaceShaped { unit, at: cell },
        Belt::FoamCanister
        | Belt::WaterCanister
        | Belt::GasCanister
        | Belt::FlashCanister
        | Belt::DecoySpeaker
        | Belt::DaylightLamp => Command::Toss {
            unit,
            at: cell,
            item,
        },
        Belt::FieldStim => {
            let target = battle
                .units()
                .find(|u| u.occupies(cell) && u.down().is_some())?;
            Command::Stim {
                unit,
                target: target.id(),
            }
        }
        Belt::SpareCell => Command::Reload { unit },
        Belt::Tonic => Command::Dose { unit },
        Belt::GagOrder => {
            let civilian = battle.crowd().present().iter().find(|c| c.pos() == cell)?;
            Command::Gag {
                unit,
                civilian: civilian.id(),
            }
        }
        Belt::WardingChalk => Command::Chalk { unit, at: cell },
        Belt::CrowdStunner => {
            if cell != actor.pos() {
                return None;
            }
            Command::Stun { unit }
        }
        Belt::MainsKey => {
            if !grid.has_main(cell) {
                return None;
            }
            let flood = Command::TurnKey {
                unit,
                at: cell,
                flow: sim::grid::Flow::Flood,
            };
            let drain = Command::TurnKey {
                unit,
                at: cell,
                flow: sim::grid::Flow::Drain,
            };
            match (
                battle.check(grid, flood).is_ok(),
                battle.check(grid, drain).is_ok(),
            ) {
                (true, false) => flood,
                (false, true) => drain,
                (true, true) => return None,
                (false, false) => flood,
            }
        }
        Belt::KeystoneCharge => {
            let above = Command::PlaceKeystone {
                unit,
                at: cell,
                storey: sim::grid::Storey::Above,
            };
            let below = Command::PlaceKeystone {
                unit,
                at: cell,
                storey: sim::grid::Storey::Below,
            };
            match (
                battle.check(grid, above).is_ok(),
                battle.check(grid, below).is_ok(),
            ) {
                (true, false) => above,
                (false, true) => below,
                (true, true) => return None,
                (false, false) => above,
            }
        }
        Belt::MasterSeal => Command::Seal { unit, at: cell },
        Belt::StandInProjector => {
            if cell == actor.pos() {
                return None;
            }
            Command::Project { unit, at: cell }
        }
        Belt::Litany => {
            if cell != actor.pos() {
                return None;
            }
            Command::PlayLitany { unit }
        }
        // Last stand works by itself.
        Belt::LastStand | Belt::None => return None,
    };
    Some(order)
}

/// When a mains key or keystone charge can do either of two things on this cell, or when the
/// item is not one to point at anything.
pub(super) fn belt_choice(
    battle: &Battle,
    grid: &TileGrid,
    unit: UnitId,
    item: Belt,
    cell: GridPos,
) -> Option<&'static str> {
    let actor = battle.unit(unit)?;
    if !actor.holds(item) {
        return None;
    }
    match item {
        Belt::LastStand => Some("Last stand · works by itself at 0 HP"),
        Belt::MainsKey => {
            let flood = Command::TurnKey {
                unit,
                at: cell,
                flow: sim::grid::Flow::Flood,
            };
            let drain = Command::TurnKey {
                unit,
                at: cell,
                flow: sim::grid::Flow::Drain,
            };
            (battle.check(grid, flood).is_ok() && battle.check(grid, drain).is_ok())
                .then_some("Mains key · right-click to flood or drain")
        }
        Belt::KeystoneCharge => {
            let above = Command::PlaceKeystone {
                unit,
                at: cell,
                storey: sim::grid::Storey::Above,
            };
            let below = Command::PlaceKeystone {
                unit,
                at: cell,
                storey: sim::grid::Storey::Below,
            };
            (battle.check(grid, above).is_ok() && battle.check(grid, below).is_ok())
                .then_some("Keystone charge · right-click to drop the floor above or below")
        }
        _ => None,
    }
}

/// A line for a loud act the squad could hear and could not see. The camera stays put.
pub(super) fn heard_line(
    before: &feedback::Before,
    visible: &BTreeSet<GridPos>,
    events: &[Event],
) -> Option<String> {
    let squad: Vec<GridPos> = before
        .units
        .iter()
        .filter(|u| u.side() == Side::Squad)
        .map(Unit::pos)
        .collect();
    let heard = |at: GridPos, noise: Noise| {
        let Some(radius) = noise.radius() else {
            return false;
        };
        squad.iter().any(|&from| noise_distance(from, at) <= radius)
    };
    let unseen =
        |id: UnitId| {
            before.units.iter().find(|u| u.id() == id).is_some_and(|u| {
                u.side() != Side::Squad && !u.cells().any(|p| visible.contains(&p))
            })
        };
    for event in events {
        let (at, noise, name) = match *event {
            Event::Hit { attacker, .. } | Event::Missed { attacker, .. } if unseen(attacker) => {
                let at = before
                    .units
                    .iter()
                    .find(|u| u.id() == attacker)
                    .map(Unit::pos)?;
                (at, Noise::Gunfire, "Gunfire")
            }
            Event::ShotPart(part) if !visible.contains(&part.at) => {
                (part.at, Noise::Gunfire, "Gunfire")
            }
            _ => continue,
        };
        if heard(at, noise) {
            return Some(format!(
                "{name} to the {}",
                compass(squad_centre(&squad), at)
            ));
        }
    }
    None
}

fn squad_centre(squad: &[GridPos]) -> GridPos {
    if squad.is_empty() {
        return GridPos { x: 0, y: 0, z: 0 };
    }
    let n = squad.len() as u32;
    let x = squad.iter().map(|p| u32::from(p.x)).sum::<u32>() / n;
    let y = squad.iter().map(|p| u32::from(p.y)).sum::<u32>() / n;
    GridPos {
        x: x as u16,
        y: y as u16,
        z: squad[0].z,
    }
}

/// Compass word from `from` toward `at`. Equal axes prefer the longer one, then north.
pub(super) fn compass(from: GridPos, at: GridPos) -> &'static str {
    let dx = i32::from(at.x) - i32::from(from.x);
    let dy = i32::from(at.y) - i32::from(from.y);
    if dx == 0 && dy == 0 {
        return "here";
    }
    if dx.abs() > dy.abs() {
        if dx > 0 { "east" } else { "west" }
    } else if dy > 0 {
        "south"
    } else {
        "north"
    }
}

/// Extra log lines for a blast chain, newly frightened civilians, and harm the squad meant.
pub(super) fn aftermath_lines(
    before: &feedback::Before,
    state: &SimState,
    visible: &BTreeSet<GridPos>,
) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(battle) = state.battle() else {
        return lines;
    };
    let grid = state.grid();
    let tanks = |g: &TileGrid| {
        g.iter()
            .filter(|(at, part)| {
                visible.contains(at)
                    && part.is_some_and(|p| {
                        p.embedded
                            .is_some_and(|e| e.system == sim::grid::EmbeddedSystem::GasTank)
                    })
            })
            .count()
    };
    let lost = tanks(&before.grid).saturating_sub(tanks(grid));
    if lost >= 2 {
        lines.push(format!("Blast chain · {lost} tanks"));
    }
    let fled = battle
        .crowd()
        .present()
        .iter()
        .filter(|c| visible.contains(&c.pos()))
        .filter(|c| c.movement() == sim::civilians::Movement::Fleeing)
        .filter(|c| {
            before
                .civilians
                .iter()
                .find(|old| old.id() == c.id())
                .is_none_or(|old| old.movement() != sim::civilians::Movement::Fleeing)
        })
        .count();
    if fled > 0 {
        let word = if fled == 1 { "civilian" } else { "civilians" };
        lines.push(format!("Fear · {fled} {word}"));
    }
    let newly_hurt: Vec<_> = battle
        .crowd()
        .present()
        .iter()
        .filter(|c| visible.contains(&c.pos()) && c.is_hurt())
        .filter(|c| {
            before
                .civilians
                .iter()
                .find(|old| old.id() == c.id())
                .is_none_or(|old| !old.is_hurt())
        })
        .collect();
    if !newly_hurt.is_empty() {
        let deliberate = newly_hurt
            .iter()
            .filter(|c| battle.crowd().harmed_deliberately(c.id()))
            .count();
        let accidental = newly_hurt.len().saturating_sub(deliberate);
        lines.push(format!(
            "Civilian harm · {accidental} accidental · {deliberate} deliberate"
        ));
    }
    lines
}

/// Oil and burning oil on a route, so the doubled step is marked on the path.
pub(super) fn oil_steps(grid: &TileGrid, route: &[GridPos]) -> BTreeSet<GridPos> {
    route
        .iter()
        .copied()
        .filter(|&p| {
            matches!(
                grid.surface(p),
                Some(Surface::Oil | Surface::BurningOil { .. })
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compass_names_the_side_the_sound_came_from() {
        let from = GridPos { x: 4, y: 4, z: 0 };
        assert_eq!(compass(from, GridPos { x: 4, y: 1, z: 0 }), "north");
        assert_eq!(compass(from, GridPos { x: 8, y: 4, z: 0 }), "east");
        assert_eq!(compass(from, GridPos { x: 4, y: 4, z: 0 }), "here");
    }

    #[test]
    fn the_strip_places_a_home_made_charge_and_explains_last_stand() {
        use sim::equipment::Loadout;
        let grid = &sim::grid::TileGridBuilder::new(8, 8, 1).build();
        let cell = GridPos { x: 4, y: 4, z: 0 };
        let unit = UnitId(1);
        let kit = Loadout {
            belt: [Belt::HomeCharge, Belt::LastStand],
            ..Loadout::default()
        };
        let agent = Unit::new(unit, Side::Squad, cell, 10, 9).with_loadout(kit);
        let battle = Battle::new(vec![agent]);
        let order = |item| belt_order(&battle, grid, unit, item, cell);
        assert_eq!(
            order(Belt::HomeCharge),
            Some(Command::PlaceHomeCharge { unit, at: cell })
        );
        assert_eq!(order(Belt::LastStand), None);
        assert!(belt_choice(&battle, grid, unit, Belt::LastStand, cell).is_some());
    }

    #[test]
    fn target_marks_show_pips_and_a_down_mark() {
        let text = target_marks(2, 4, 1, 3, true);
        assert!(text.contains("HP ●●○○"));
        assert!(text.contains("Armour ■□□"));
        assert!(text.contains("Down"));
    }
}
