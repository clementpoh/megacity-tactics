//! The combat log (docs/design/interface/tactical-ux.md): one line per event, in the player's terms. The lines
//! come from the sim's event list, so the log cannot disagree with what happened. Presentation
//! only: wording and the number of lines shown are the game's choice.

use sim::battle::{Side, Unit};
use sim::events::Event;
use sim::grid::{EmbeddedSystem, PartKind};
use sim::turn::UnitId;

/// How many lines the HUD shows at once. The full mission is kept for the expanded view.
pub const LINES_SHOWN: usize = 6;

/// The tag the HUD uses for a unit in the turn order: `S` for the squad, `E` for enemies.
fn tag(units: &[Unit], id: UnitId) -> String {
    let side = units.iter().find(|u| u.id() == id).map(|u| u.side());
    let letter = match side {
        Some(Side::Squad) => "S",
        Some(Side::Enemy) | None => "E",
    };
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
    }
}

/// One line for an event, in the player's terms.
pub fn line_for(event: &Event, units: &[Unit]) -> String {
    match event {
        Event::Slam { damage, .. } => format!("Collision · {damage} damage"),
        Event::Rail { .. } => "Railing broken".into(),
        Event::Displaced { from, to, damage } => {
            if from.z != to.z {
                format!("Fall · {} levels · {damage} damage", from.z.abs_diff(to.z))
            } else {
                "Pushed one tile".into()
            }
        }
        Event::TerrainMiss { unit, .. } => format!("{} missed", tag(units, *unit)),
        Event::Vented { unit } => format!("{} vents steam", tag(units, *unit)),
        Event::Watching { unit } => format!("{} on guard", tag(units, *unit)),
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
        Event::Visitors(team) => format!("Visitors · {}", team.status()),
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
        Event::Killed { unit } => format!("{} is down", tag(units, *unit)),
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
        Event::Woke { unit } => format!(
            "{} woke at {} HP",
            tag(units, *unit),
            sim::soldiers::WAKE_HP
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
