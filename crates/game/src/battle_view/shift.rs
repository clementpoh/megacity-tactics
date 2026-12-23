//! Dispatch, live orders and filed findings for B42.
use super::{
    BattleSim,
    hud::{CORAL, GOLD, MINT, WHITE},
};
use bevy::prelude::Color;
use sim::{
    battle::{
        Battle,
        shift::{Brief, Das, GATE, RELEASE, Report, Roll, Shift, TAKE_ROLL, Tomas},
    },
    civilians::Movement,
    grid::PartKind,
    objectives::{Objective, STAFF},
};

pub(crate) fn briefing(brief: Brief) -> String {
    let entry = if brief.traced() {
        "The trace found a west entrance."
    } else {
        "Go around the south end."
    };
    let target = if brief.ledger() {
        "The ledger puts Das at the east post."
    } else {
        "Check the west desk for Das’s post."
    };
    let contact = match brief.tomas() {
        Tomas::InCustody => "Tomas volunteered the east gate code from custody.",
        Tomas::Free => "Tomas’s badge is moving towards the master clock.",
        Tomas::Unseen => "The shift has stopped answering. Only the clock is online.",
    };
    format!("{contact} {entry} {target}")
}
fn roll(r: Roll) -> &'static str {
    match r {
        Roll::Bureau => "Master roll secured",
        Roll::Tomas => "Tomas took the roll",
        Roll::AtClock => "Roll left at the clock",
    }
}
pub(crate) fn outcome(r: Report) -> String {
    let fate = match r.das {
        Das::Rescued => "P. Das safe",
        Das::Dead => "P. Das died",
        Das::Missing => "P. Das still missing",
    };
    format!("{fate} · {}", roll(r.shift.roll))
}
pub(crate) fn record(s: Shift) -> &'static str {
    if s.read {
        "All five clocked in at 06:42 every morning since Orchard Row."
    } else {
        "No time records read."
    }
}

pub(super) fn orders(sim: &BattleSim, b: &Battle, s: Shift) -> Vec<(String, Color)> {
    let mut lines = vec![];
    if b.primary_complete() {
        lines.push(("P. Das safe · Return to an exit".into(), MINT));
    } else if Objective::staff_dead(b) {
        lines.push(("P. Das died".into(), CORAL));
    } else {
        lines.push(("Rescue P. Das · C20".into(), GOLD));
        if let Some(c) = b.crowd().get(STAFF)
            && c.down().is_none()
            && sim::fog::squad_view(sim.state().grid(), b).contains(&c.pos())
        {
            let status = match c.movement() {
                Movement::Staying => "Das · “I can come up when the morning shift gets here.”",
                Movement::Evacuating => "Das is heading to an exit.",
                Movement::Fleeing => "Das is fleeing.",
            };
            lines.push((status.into(), WHITE));
        } else if s.knows_post() {
            lines.push(("Gold · East inspection post".into(), WHITE));
        }
    }
    if s.read {
        lines.push((record(s).into(), MINT));
    } else {
        lines.push(("Step on blue · Read time desk".into(), WHITE));
    }
    if s.brief.traced() {
        lines.push(("White · West entrance".into(), WHITE));
    }
    let open = sim
        .state()
        .grid()
        .get(GATE)
        .is_none_or(|p| p.kind != PartKind::Wall);
    let gate = if open {
        "East gate open"
    } else if s.brief.tomas() == Tomas::Free && b.round_number() <= RELEASE {
        "Tomas is heading to the gate"
    } else {
        "East gate closed · South detour"
    };
    lines.push((gate.into(), if open { MINT } else { WHITE }));
    if s.roll != Roll::AtClock {
        lines.push((roll(s.roll).into(), GOLD));
    } else {
        lines.push(("Step on red · Keep master roll".into(), CORAL));
        if s.brief.tomas() == Tomas::Free {
            let remaining = TAKE_ROLL.saturating_sub(b.round_number());
            let hint = match remaining {
                0 => "Last chance · Tomas is here".into(),
                1 => "Tomas arrives next round".into(),
                n => format!("Tomas arrives in {n} rounds"),
            };
            lines.push((hint, CORAL));
        }
    }
    lines
}
