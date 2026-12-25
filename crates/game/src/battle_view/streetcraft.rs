//! The orders and marks that the third set of knacks adds to a battle (ADR 0037).
use super::*;
use crate::fog::FogMemory;
use sim::battle::Unit;
use sim::soldiers::Knack;

const VITAL: Color = Color::srgb(1., 0.48, 0.16);
const SHARED: Color = Color::srgb(0.51, 0.76, 0.94);

/// The knack that an order comes from, if it needs one.
pub(super) fn source(command: Command) -> Option<Knack> {
    Some(match command {
        Command::DelayAfter { .. } => Knack::AfterYou,
        Command::Swap { .. } => Knack::Guardian,
        Command::Judo { .. } => Knack::Judo,
        Command::Climb { .. } => Knack::Scrambler,
        Command::Shelter { .. } => Knack::Discretion,
        Command::LeadPress { .. } => Knack::PressLiaison,
        _ => return None,
    })
}

/// What `actor` can do at `at` because of a knack. The caller has checked that it is in view.
pub(super) fn offers(sim: &BattleSim, actor: &Unit, at: GridPos) -> Vec<Command> {
    let Some(b) = sim.battle() else {
        return Vec::new();
    };
    let (g, unit, from) = (sim.state().grid(), actor.id(), actor.pos());
    let open = |cmd: &Command| matches!(b.check(g, *cmd), Ok(()) | Err(BattleError::NotEnoughAp));
    let mut orders = Vec::new();
    if let Some(other) = b.occupant(at).map(Unit::id) {
        orders.push(Command::Swap {
            unit,
            target: other,
        });
        orders.push(Command::DelayAfter { unit, after: other });
    }
    if at.z == from.z && in_melee_reach(g, from, at) {
        let mut ways = Battle::throws(from, at);
        // From the agent's left round to their right.
        ways.sort_by_key(|&to| {
            let round = ["Left", "Ahead left", "Ahead right", "Right"];
            round.iter().position(|&name| name == way(from, at, to))
        });
        orders.extend(ways.into_iter().map(|to| Command::Judo { unit, at, to }));
    }
    if let Some(c) = b.crowd().present().iter().find(|c| c.pos() == at) {
        let civilian = c.id();
        orders.push(Command::Shelter { unit, civilian });
        orders.push(Command::LeadPress { unit, civilian });
    }
    if at == from {
        // Offered from the agent's own tile too, so the player need not switch floors.
        let up = [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter();
        orders.extend(up.filter_map(|(x, y)| {
            let to = GridPos {
                x: from.x.checked_add_signed(x)?,
                y: from.y.checked_add_signed(y)?,
                z: from.z + 1,
            };
            Some(Command::Climb { unit, to })
        }));
    } else {
        orders.push(Command::Climb { unit, to: at });
    }
    orders
        .into_iter()
        .filter(|cmd| source(*cmd).is_some_and(|k| actor.has_knack(k)) && open(cmd))
        .collect()
}

/// What the initiative strip calls `id`.
pub(super) fn queue_name(b: &Battle, id: UnitId) -> String {
    match b.unit(id) {
        Some(u) if u.side() == Side::Enemy => format!("E{}", id.0),
        _ => field_name(b, id),
    }
}

/// Which way a Judo shove goes, as the agent sees it.
pub(super) fn way(from: GridPos, at: GridPos, to: GridPos) -> &'static str {
    let step = |a: u16, b: u16| (i32::from(b) - i32::from(a)).signum();
    let (px, py) = (step(from.x, at.x), step(from.y, at.y));
    let (wx, wy) = (step(at.x, to.x), step(at.y, to.y));
    match (px * wx + py * wy > 0, px * wy - py * wx > 0) {
        (false, true) => "Right",
        (false, false) => "Left",
        (true, true) => "Ahead right",
        (true, false) => "Ahead left",
    }
}

/// What the preview says below the order's name and cost.
pub(super) fn note(b: &Battle, command: Command) -> Option<String> {
    Some(match command {
        Command::DelayAfter { after, .. } => {
            format!("Act again straight after {}", queue_name(b, after))
        }
        Command::Swap { target, .. } => {
            format!(
                "{} takes your tile and keeps their turn",
                field_name(b, target)
            )
        }
        Command::Climb { to, .. } => format!("Up to {}, {} · level {}", to.x, to.y, to.z + 1),
        Command::Shelter { civilian, .. } => format!(
            "C{} gets out of the enemy’s sight and stays there\nViolence and panic will not move them",
            civilian.0
        ),
        Command::LeadPress { .. } => {
            "The crew comes to you this round\nThey still report what they see".into()
        }
        _ => return None,
    })
}

/// What holds up the floors the squad knows, worked out once for each change to the battle.
#[derive(Default)]
pub(super) struct SupportCache {
    revision: Option<(u64, u64)>,
    supports: Vec<(GridPos, bool)>,
}

impl SupportCache {
    /// Supports in view of the squad while a Load Bearer has the turn.
    pub(super) fn refresh(&mut self, sim: &BattleSim, memory: &FogMemory, actor: &Unit) {
        let now = (sim.generation(), sim.version());
        if self.revision.replace(now) == Some(now) {
            return;
        }
        self.supports.clear();
        if !actor.has_knack(Knack::LoadBearer) {
            return;
        }
        let known = targeting::as_known(sim.state().grid(), memory);
        self.supports = known.supports();
        self.supports.retain(|(p, _)| memory.visible.contains(p));
    }

    /// Orange corners on what a floor cannot stand without, blue on what shares the load.
    pub(super) fn draw(
        &self,
        paint: &mut Paint,
        storey: crate::view::Storey,
        shown: impl Fn(GridPos) -> bool,
    ) {
        for &(at, vital) in &self.supports {
            if shown(at) {
                let tint = if vital { VITAL } else { SHARED };
                targeting::brackets(&mut paint.marks, storey, at, tint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::civilians::Civilian;
    use sim::fog::Facing;
    use sim::grid::{MapPart, Material, TileGridBuilder};
    use sim::soldiers::{Knacks, Lineup, Roster};

    const LEAD: UnitId = UnitId(1);

    fn cell(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    /// S1 among a colleague, an enemy, a bystander and a news crew, below a ledge to the
    /// north, having earned three knacks.
    fn street(earned: [Knack; 3]) -> BattleSim {
        let mut map = TileGridBuilder::new(5, 5, 2);
        let floor = MapPart {
            kind: PartKind::Floor,
            material: Material::Concrete,
            hp: 20,
            owner: None,
            value: 0,
            embedded: None,
        };
        for (x, y) in (0..5).flat_map(|x| (0..5).map(move |y| (x, y))) {
            map.place(cell(x, y), floor.clone());
        }
        map.place(GridPos { x: 2, y: 1, z: 1 }, floor);
        let roster = Roster::default();
        let [mut agent, mate] = [0, 1].map(|i| roster.members()[i].soldier);
        let count = |k: Knack| {
            if earned.contains(&k) {
                k.threshold()
            } else {
                0
            }
        };
        agent.knacks = Knacks::checked(Knack::ALL.map(count)).unwrap();
        let lineup = Lineup::checked([Some(agent), Some(mate)]).unwrap();
        let battle = Battle::with_civilians(
            vec![
                Unit::with_facing(LEAD, Side::Squad, cell(2, 2), 10, 20, Facing::East),
                Unit::new(UnitId(2), Side::Squad, cell(1, 2), 10, 5),
                Unit::new(UnitId(9), Side::Enemy, cell(3, 2), 8, 1),
            ],
            vec![
                Civilian::new(CivilianId(1), cell(2, 3), Affiliation::Public),
                Civilian::press(CivilianId(2), cell(1, 3)),
            ],
        );
        let battle = battle.with_lineup(lineup);
        BattleSim::new(SimState::mission(map.build(), 1, battle, 0))
    }

    #[test]
    fn knack_orders_appear_only_for_agents_who_earned_them() {
        use Knack::{AfterYou, Discretion, Guardian, Judo, PressLiaison, Scrambler, Steady};
        let ledge = GridPos { x: 2, y: 1, z: 1 };
        let (mate, foe) = (UnitId(2), UnitId(9));
        let judo = |y| Command::Judo {
            unit: LEAD,
            at: cell(3, 2),
            to: cell(if y == 2 { 4 } else { 3 }, y),
        };
        let first = street([Guardian, AfterYou, Judo]);
        let second = street([Scrambler, Discretion, PressLiaison]);
        let plain = street([Steady; 3]);
        let climb = Command::Climb {
            unit: LEAD,
            to: ledge,
        };
        let after = |after| Command::DelayAfter { unit: LEAD, after };
        let swap = Command::Swap {
            unit: LEAD,
            target: mate,
        };
        let shelter = Command::Shelter {
            unit: LEAD,
            civilian: CivilianId(1),
        };
        let lead = Command::LeadPress {
            unit: LEAD,
            civilian: CivilianId(2),
        };
        let at = |sim: &BattleSim, p| {
            let actor = sim.battle().unwrap().unit(LEAD).unwrap().clone();
            offers(sim, &actor, p)
        };
        assert_eq!(at(&first, cell(1, 2))[..2], [swap, after(mate)]);
        let throws = at(&first, cell(3, 2));
        assert!(throws.contains(&after(foe)) && throws.contains(&judo(1)));
        assert!(throws.contains(&judo(3)) && !throws.contains(&judo(2)));
        // From the ledge itself or from the agent's own tile.
        assert_eq!(at(&second, ledge), [climb]);
        assert_eq!(at(&second, cell(2, 2)), [climb]);
        assert_eq!(at(&second, cell(2, 3)), [shelter]);
        assert_eq!(at(&second, cell(1, 3)), [lead]);
        for p in [
            cell(1, 2),
            cell(3, 2),
            cell(2, 2),
            ledge,
            cell(2, 3),
            cell(1, 3),
        ] {
            assert!(at(&plain, p).is_empty(), "{p:?}");
        }
    }

    #[test]
    fn a_judo_shove_is_named_from_where_the_agent_stands() {
        let (from, at) = (cell(2, 2), cell(3, 2));
        for (to, name) in [
            (cell(3, 1), "Left"),
            (cell(3, 3), "Right"),
            (cell(4, 1), "Ahead left"),
            (cell(4, 3), "Ahead right"),
        ] {
            assert_eq!(way(from, at, to), name);
        }
    }
}
