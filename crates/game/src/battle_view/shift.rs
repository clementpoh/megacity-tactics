//! Dispatch, live orders and filed findings for B42.
use super::{
    BattleSim,
    hud::{CORAL, GOLD, MINT, WHITE},
};
use bevy::prelude::Color;
use sim::{
    battle::{
        Battle,
        shift::{Brief, Das, GATE, RELEASE, Report, Roll, Shift, TAKE_ROLL, Worker},
    },
    city::Changed,
    civilians::Movement,
    grid::PartKind,
    objectives::{Objective, STAFF},
};

pub(crate) fn briefing(who: Changed, brief: Brief) -> String {
    let name = who.name();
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
    let contact = match brief.worker() {
        Worker::InCustody => format!("{name} is in custody. Their badge opens the east gate."),
        Worker::Free => format!("{name}’s badge is moving towards the master clock."),
        Worker::Unseen => "The shift has stopped answering. Only the clock is online.".into(),
    };
    format!("{contact} {entry} {target}")
}
fn roll(s: Shift) -> String {
    match s.roll {
        Roll::Bureau => "Master roll secured".into(),
        Roll::Taken => format!("{} took the roll", s.who.name()),
        Roll::AtClock => "Roll left at the clock".into(),
    }
}
pub(crate) fn outcome(r: Report) -> String {
    let fate = match r.das {
        Das::Rescued => "P. Das safe",
        Das::Dead => "P. Das died",
        Das::Missing => "P. Das still missing",
    };
    format!("{fate} · {}", roll(r.shift))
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
    let name = s.who.name();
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
                Movement::Sheltering => "Das is out of sight.",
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
        "East gate open".to_owned()
    } else if s.brief.worker() == Worker::Free && b.round_number() <= RELEASE {
        format!("{name} is heading to the gate")
    } else {
        "East gate closed · South detour".to_owned()
    };
    lines.push((gate, if open { MINT } else { WHITE }));
    if s.roll != Roll::AtClock {
        lines.push((roll(s), GOLD));
    } else {
        lines.push(("Step on red · Keep master roll".into(), CORAL));
        if s.brief.worker() == Worker::Free {
            let remaining = TAKE_ROLL.saturating_sub(b.round_number());
            let hint = match remaining {
                0 => format!("Last chance · {name} is here"),
                1 => format!("{name} arrives next round"),
                n => format!("{name} arrives in {n} rounds"),
            };
            lines.push((hint, CORAL));
        }
    }
    lines
}
