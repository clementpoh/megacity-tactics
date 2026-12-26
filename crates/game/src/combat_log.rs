//! The combat log (docs/design/interface/tactical-ux.md): one line per event, in the player's terms. The lines
//! come from the sim's event list, so the log cannot disagree with what happened. Presentation
//! only: wording and the number of lines shown are the game's choice.

use sim::battle::{Side, Unit};
use sim::events::{Event, Scatter};
use sim::grid::{EmbeddedSystem, PartKind};
use sim::turn::UnitId;

/// How many lines the HUD shows at once. The full mission is kept for the expanded view.
pub const LINES_SHOWN: usize = 6;

pub(crate) fn prefix(side: Side) -> &'static str {
    match side {
        Side::Squad => "S",
        Side::Enemy => "E",
        Side::Faction(sim::sites::PAX) => "P",
        Side::Faction(sim::prototype_map::BIOTECH_HOUSE) => "A",
        Side::Faction(_) => "F",
    }
}
fn tag(units: &[Unit], id: UnitId) -> String {
    let side = units.iter().find(|u| u.id() == id).map(|u| u.side());
    let letter = prefix(side.unwrap_or(Side::Enemy));
    format!("{letter}{}", id.0)
}

pub(crate) fn part_name(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Wall => "wall",
        PartKind::Prop => "prop",
        PartKind::Rubble => "rubble",
        PartKind::Floor => "floor",
        PartKind::Stairs => "stairs",
    }
}

pub(crate) fn utility_name(system: EmbeddedSystem) -> &'static str {
    match system {
        EmbeddedSystem::WaterMain => "water main",
        EmbeddedSystem::PowerConduit => "power conduit",
        EmbeddedSystem::GasLine => "gas line",
        EmbeddedSystem::GasTank => "gas tank",
        EmbeddedSystem::WaterTank => "water tank",
        EmbeddedSystem::OilLine => "oil line",
        EmbeddedSystem::Sprinkler => "sprinkler",
        EmbeddedSystem::OilBarrel => "oil barrel",
    }
}

/// What fell, over how many tiles, and how far.
fn collapse_line(kind: PartKind, tiles: usize, levels: u8) -> String {
    let what = match kind {
        PartKind::Wall => "Wall",
        PartKind::Prop => "Prop",
        PartKind::Floor | PartKind::Rubble | PartKind::Stairs => "Floor",
    };
    let s = |n: usize| if n == 1 { "" } else { "s" };
    format!(
        "{what} collapsed · {tiles} tile{} fell {levels} level{}",
        s(tiles),
        s(levels.into())
    )
}

/// One line for an event, in the player's terms.
pub fn line_for(event: &Event, units: &[Unit]) -> String {
    match event {
        Event::Slam { damage, .. } => format!("Collision · {damage} damage"),
        Event::Rail { .. } => "Railing broken".into(),
        Event::GasLeak { .. } => "Gas leaking · any flame sets it off".into(),
        Event::Sprinkler { .. } => "Sprinkler sprayed foam".into(),
        Event::Collapsed { at, to, kind } => collapse_line(*kind, 1, at.z - to.z),
        Event::Dug { through: false, .. } => "Something is grinding through a wall or floor".into(),
        Event::Dug { .. } => "Something has dug its way through".into(),
        Event::Displaced { from, to, damage } => {
            if from.z != to.z {
                format!("Fall · {} levels · {damage} damage", from.z.abs_diff(to.z))
            } else {
                "Pushed one tile".into()
            }
        }
        Event::HaymakerMiss { .. } => "Haymaker misses".into(),
        Event::TerrainMiss { unit, .. } => format!("{} missed", tag(units, *unit)),
        Event::Vented { unit } => format!("{} vents steam", tag(units, *unit)),
        Event::Watching { unit } => format!("{} on guard", tag(units, *unit)),
        Event::Threw { unit, .. } => format!("{} threw a steam canister", tag(units, *unit)),
        Event::Tossed { unit, item, .. } => format!(
            "{} threw a {}",
            tag(units, *unit),
            crate::symbols::belt_name(*item).to_lowercase()
        ),
        Event::Dazzled { unit } => format!(
            "{} is dazzled · −{} AP next turn",
            tag(units, *unit),
            sim::battle::FLASH_AP
        ),
        Event::EarsRung { unit } => format!(
            "{}’s ears ring · −{} AP next turn",
            tag(units, *unit),
            sim::battle::helmet::RINGING_AP
        ),
        Event::Hailed { unit, people: 1 } => {
            format!("{} sent a civilian to an exit", tag(units, *unit))
        }
        Event::Hailed { unit, people } => {
            format!("{} sent {people} civilians to an exit", tag(units, *unit))
        }
        Event::Reloaded { unit } => format!("{} put in a spare cell", tag(units, *unit)),
        Event::Dosed { unit } => format!(
            "{} took a tonic · +{} AP",
            tag(units, *unit),
            sim::battle::DOSE_AP
        ),
        Event::WoreOff { unit, hp } => {
            format!("{}: the tonic wears off · −{hp} HP", tag(units, *unit))
        }
        Event::Gagged { unit, .. } => {
            format!("{} served a gag order on a witness", tag(units, *unit))
        }
        Event::Darted {
            attacker,
            target,
            asleep,
        } => format!(
            "{} hit {} with a dart{}",
            tag(units, *attacker),
            tag(units, *target),
            if *asleep { "" } else { " · no effect" }
        ),
        Event::Stunned { unit, people, .. } => {
            let who = match people {
                0 => String::new(),
                1 => " · a civilian fell".into(),
                n => format!(" · {n} civilians fell"),
            };
            format!("{} set off a crowd stunner{who}", tag(units, *unit))
        }
        Event::TurnedKey { unit, flow, .. } => format!(
            "{} {} the area",
            tag(units, *unit),
            match flow {
                sim::grid::Flow::Flood => "flooded",
                sim::grid::Flow::Drain => "drained",
            }
        ),
        Event::Flew { unit, .. } => format!("{} sent up a drone", tag(units, *unit)),
        Event::ShotDrone {
            attacker,
            owner,
            down,
            ..
        } => format!(
            "{} {} {}’s drone",
            tag(units, *attacker),
            if *down { "shot down" } else { "missed" },
            tag(units, *owner)
        ),
        Event::Chalked { unit, .. } => format!(
            "{} warded a doorway · {} rounds",
            tag(units, *unit),
            sim::battle::CHALK_ROUNDS
        ),
        Event::Sealed { unit, latch, .. } => format!(
            "{} {} a door from a distance",
            tag(units, *unit),
            match latch {
                sim::grid::Latch::Lock => "locked",
                sim::grid::Latch::Unlock => "unlocked",
            }
        ),
        Event::Projected { unit, .. } => format!(
            "{} projected a stand-in · until their next turn",
            tag(units, *unit)
        ),
        Event::StruckStandIn {
            attacker, owner, ..
        } => format!(
            "{} attacked {}’s stand-in · nothing there",
            tag(units, *attacker),
            tag(units, *owner)
        ),
        Event::PlayedLitany { unit } => format!(
            "{} played the litany · until their next turn",
            tag(units, *unit)
        ),
        Event::PlacedCharge { unit, .. } => {
            format!("{} placed a charge · goes off next turn", tag(units, *unit))
        }
        Event::ChargeWentOff { .. } => "Charge went off".into(),
        Event::DroppedGear { unit, .. } => format!("{} dropped gear", tag(units, *unit)),
        Event::Took { unit, item, left } => {
            let name = |item| crate::symbols::item_name(item).to_lowercase();
            let left = left.map_or(String::new(), |old| format!(" · left {}", name(old)));
            format!("{} took {}{left}", tag(units, *unit), name(*item))
        }
        Event::Prize { prize, custody } => {
            use sim::battle::raid::Custody;
            let name = crate::battle_view::raid::prize(*prize);
            match custody {
                Custody::Kept(_) => format!("Raiders want {name}"),
                Custody::Taken { by, .. } => format!("{} has {name}", tag(units, *by)),
                Custody::Dropped(_) => format!("Raiders dropped {name}"),
                Custody::Recovered => format!("You have {name} back · raiders leaving"),
                Custody::Lost => format!("Raiders got away with {name}"),
            }
        }
        Event::RaiderLeft { unit } => format!("{} left the building", tag(units, *unit)),
        Event::Knelt { unit } => format!("{} kneels", tag(units, *unit)),
        Event::Swapped { unit, target } => format!(
            "{} and {} change places",
            tag(units, *unit),
            tag(units, *target)
        ),
        Event::Climbed { unit, .. } => format!("{} climbs up", tag(units, *unit)),
        Event::Sheltering { unit, .. } => {
            format!("{} sends a civilian into shelter", tag(units, *unit))
        }
        Event::PressFollows { unit, .. } => {
            format!("The news crew follows {}", tag(units, *unit))
        }
        Event::Rose { unit } => format!("{} stands up", tag(units, *unit)),
        Event::Reaction {
            unit,
            target,
            chance,
            ..
        } => format!(
            "Guard · {} → {} · {chance}%",
            tag(units, *unit),
            tag(units, *target)
        ),
        Event::Visitors(team) => format!(
            "Visitors · {} · {}",
            crate::results::prototype_faction_names().name(team.faction),
            team.status()
        ),
        Event::Operated { unit, fixture } => format!(
            "S{} · {}",
            unit.0,
            crate::battle_view::fixture_label(*fixture)
        ),
        Event::Moved { unit, .. } => format!("{} moves", tag(units, *unit)),
        Event::Hit {
            target, damage: 0, ..
        }
        | Event::StrayUnit {
            target, damage: 0, ..
        } if units
            .iter()
            .any(|u| u.id() == *target && u.kind() == sim::battle::UnitKind::Bulwark) =>
        {
            "Bulwark · plate blocked hit".into()
        }
        Event::Hit {
            attacker,
            target,
            damage,
        } if units
            .iter()
            .any(|u| u.id() == *attacker && u.haymaker_target().is_some()) =>
        {
            format!("Haymaker hits {} for {damage}", tag(units, *target))
        }
        Event::ArmourHit { unit, soaked, left } => {
            let left = if *left == 0 {
                "worn through".into()
            } else {
                format!("{left} left")
            };
            format!("{} · armour stops {soaked} · {left}", tag(units, *unit))
        }
        // Only armour reduces an ordinary hit to nothing. Its own line comes first.
        Event::Hit {
            attacker,
            target,
            damage: 0,
        } => format!(
            "{} hits {} · armour held",
            tag(units, *attacker),
            tag(units, *target)
        ),
        Event::Hit {
            attacker,
            target,
            damage,
        } => {
            format!(
                "{} hits {} for {damage}",
                tag(units, *attacker),
                tag(units, *target)
            )
        }
        Event::Missed { attacker, target } => {
            format!("{} misses {}", tag(units, *attacker), tag(units, *target))
        }
        Event::CivilianKnockedOut { .. } => format!(
            "Civilian knocked out · deliberate harm · wakes in {} turns",
            sim::soldiers::WAKE_TURNS
        ),
        Event::CivilianMissed { unit, .. } => format!("{} misses a civilian", tag(units, *unit)),
        Event::CivilianRestrained { unit, .. } => {
            format!("{} restrained a civilian", tag(units, *unit))
        }
        Event::StrayCivilian { .. } => "Stray · civilian injured".into(),
        Event::StrayUnit {
            target,
            damage,
            friendly,
            ..
        } => {
            let cause = if *friendly { "Friendly fire" } else { "Stray" };
            format!("{cause} · {} takes {damage} damage", tag(units, *target))
        }
        Event::HitCover(impact) | Event::ShotPart(impact) | Event::StrayPart(impact) => {
            let cause = match event {
                Event::ShotPart(_) => "Direct shot",
                Event::StrayPart(_) => "Stray",
                _ => "Hit cover",
            };
            if impact.kind == PartKind::Rubble {
                return "Rubble absorbs the shot".to_string();
            }
            let mut line = format!(
                "{cause} | {} takes {} damage",
                part_name(impact.kind),
                impact.damage
            );
            if impact.destroyed && impact.released.is_none() {
                line.push_str(" | destroyed");
            }
            if let Some(system) = impact.released {
                line.push_str(&format!(" | {} ruptured", utility_name(system)));
            }
            line
        }
        Event::Drying { unit, remaining: 0 } => format!("{} dried out", tag(units, *unit)),
        Event::Drying { unit, remaining } => format!(
            "{} drying out · {remaining} dry turn left",
            tag(units, *unit)
        ),
        Event::Swooped { unit, .. } => format!("{} flies over", tag(units, *unit)),
        Event::Scattered { unit, cause } => match cause {
            Scatter::Fire => format!("Fire scatters {}", tag(units, *unit)),
            Scatter::Lead => format!("{} loses its lead bird and scatters", tag(units, *unit)),
        },
        Event::Leapt { unit, .. } => format!("{} leaps", tag(units, *unit)),
        Event::Cut { unit, .. } => format!("{} cuts through", tag(units, *unit)),
        Event::Stands { unit } => format!(
            "{} · last stand · on their feet for {} more turns",
            tag(units, *unit),
            sim::battle::STAND_TURNS
        ),
        Event::WalksOn { unit } => format!(
            "{} keeps walking · only fire or live water stops it",
            tag(units, *unit)
        ),
        Event::Killed { unit } => format!("{} is dead", tag(units, *unit)),
        Event::WalkedOut { unit } => format!("{} walked out", tag(units, *unit)),
        Event::Sabotage { unit, burst, .. } => {
            let what = if *burst { "burst" } else { "is breaking" };
            format!("{} {what} the pipes", tag(units, *unit))
        }
        Event::TookHold { unit, .. } => format!("{} took hold of a civilian", tag(units, *unit)),
        Event::Freed { .. } => "Civilian breaks free".to_string(),
        Event::TakenAway { unit } => format!("{} left with a civilian", tag(units, *unit)),
        Event::LiftedGoods { unit, .. } => format!("{} picked up the crate", tag(units, *unit)),
        Event::LeftGoods { .. } => "The crate is on the floor".to_string(),
        Event::ShippedGoods { unit } => format!("{} left with the crate", tag(units, *unit)),
        Event::KnockedOut { unit } => format!(
            "{} knocked out · wakes in {} turns",
            tag(units, *unit),
            sim::soldiers::WAKE_TURNS
        ),
        Event::Restrained { unit, target } => {
            format!("{} restrained {}", tag(units, *unit), tag(units, *target))
        }
        Event::Bleeding { unit } => format!(
            "{} bleeding · {} turns to stabilise",
            tag(units, *unit),
            sim::soldiers::BLEED_OUT_TURNS
        ),
        Event::Stabilised { unit, target }
            if units
                .iter()
                .any(|u| u.id() == *unit && u.has_knack(sim::soldiers::Knack::Medic)) =>
        {
            format!(
                "Medic · {} revived {}",
                tag(units, *unit),
                tag(units, *target)
            )
        }
        Event::Stabilised { unit, target } => format!(
            "{} stabilised {} · wakes in {} turns",
            tag(units, *unit),
            tag(units, *target),
            sim::soldiers::WAKE_TURNS
        ),
        Event::Revived { unit, target } => format!(
            "{} gave {} a field stim · up at {} HP",
            tag(units, *unit),
            tag(units, *target),
            sim::battle::STIM_HP
        ),
        Event::Healed { unit, target, hp } => format!(
            "{} treated {} · +{hp} HP",
            tag(units, *unit),
            tag(units, *target)
        ),
        Event::HealedCivilian { unit, hp, .. } => {
            format!("{} treated a civilian · +{hp} HP", tag(units, *unit))
        }
        Event::WaterLive { cells: 1, .. } => "The shot makes the water live · 1 tile".into(),
        Event::WaterLive { cells, .. } => {
            format!("The shot makes the water live · {cells} tiles")
        }
        Event::Woke { unit } => format!(
            "{} woke at {} HP",
            tag(units, *unit),
            sim::soldiers::WAKE_HP
        ),
        Event::Prone { unit } => format!("{} lands prone", tag(units, *unit)),
        Event::Stood { unit } => format!(
            "{} stands · −{} AP",
            tag(units, *unit),
            sim::battle::STAND_AP
        ),
        Event::KnockedDown { unit } => format!("{} is knocked down", tag(units, *unit)),
    }
}

/// The mission's lines so far. The HUD shows the last `LINES_SHOWN`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CombatLog {
    lines: Vec<String>,
}

impl CombatLog {
    pub(crate) fn record(&mut self, events: &[Event], units: &[Unit]) {
        // Each step carries a displacement and a move for animation. Report
        // the throw once, preserving separate fall, slam and injury lines.
        let thrown = events.iter().find_map(|event| match *event {
            Event::Hit {
                attacker, target, ..
            } if units
                .iter()
                .any(|u| u.id() == attacker && u.kind() == sim::battle::UnitKind::Vatborn) =>
            {
                Some(target)
            }
            _ => None,
        });
        let mut distance = events
            .iter()
            .filter(|e| matches!(e,Event::Moved{unit,..} if Some(*unit)==thrown))
            .count();
        let collapse = |event: &Event| match event {
            // A floor blown apart falls as rubble. It is one collapse all the same.
            Event::Collapsed { at, to, kind } => {
                let floor = *kind == PartKind::Rubble;
                Some((if floor { PartKind::Floor } else { *kind }, at.z - to.z))
            }
            _ => None,
        };
        for (i, event) in events.iter().enumerate() {
            // A deck comes down a tile at a time. Report it once for each kind and drop.
            if let Some(piece) = collapse(event) {
                let same = |e: &&Event| collapse(e) == Some(piece);
                if !events[..i].iter().any(|e| same(&e)) {
                    let tiles = events.iter().filter(same).count();
                    self.push(collapse_line(piece.0, tiles, piece.1));
                }
                continue;
            }
            // These lines already say that the unit is gone.
            if let Event::Killed { unit } = *event
                && let Some(
                    &(Event::Drying {
                        unit: gone,
                        remaining: 0,
                    }
                    | Event::Scattered { unit: gone, .. }),
                ) = events[..i].last()
                && gone == unit
            {
                continue;
            }
            // The line before it says that they leapt.
            if let (Event::Moved { .. }, Some(Event::Leapt { .. })) = (event, events[..i].last()) {
                continue;
            }
            if let Event::Displaced { from, to, .. } = event
                && let Some(Event::Moved { unit, .. }) = events.get(i + 1)
                && Some(*unit) == thrown
            {
                if distance > 0 {
                    let suffix = if distance == 1 { "" } else { "s" };
                    self.push(format!(
                        "{} thrown {distance} tile{suffix}",
                        tag(units, *unit)
                    ));
                    distance = 0;
                }
                if from.z == to.z {
                    continue;
                }
            }
            if !matches!(event,Event::Moved{unit,..} if Some(*unit)==thrown) {
                self.push(line_for(event, units));
            }
        }
    }

    pub fn push(&mut self, line: String) {
        self.lines.push(line);
    }

    /// The most recent lines, oldest first, at most `LINES_SHOWN`.
    pub fn recent(&self) -> Vec<String> {
        let start = self.lines.len().saturating_sub(LINES_SHOWN);
        self.lines[start..].to_vec()
    }

    /// Every line of the mission, for the expanded view.
    pub fn all(&self) -> &[String] {
        &self.lines
    }
}
