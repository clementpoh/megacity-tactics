//! The combat log (docs/design/ux.md): one line per event, in the player's terms. The lines
//! come from the sim's event list, so the log cannot disagree with what happened. Presentation
//! only: wording and the number of lines shown are the game's choice.

use sim::battle::{Side, Unit};
use sim::events::Event;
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

/// One line for an event, in the player's terms.
pub fn line_for(event: &Event, units: &[Unit]) -> String {
    match event {
        Event::Moved { unit, .. } => format!("{} moves", tag(units, *unit)),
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
        Event::Killed { unit } => format!("{} is down", tag(units, *unit)),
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
