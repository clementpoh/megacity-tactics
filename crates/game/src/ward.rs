//! Standalone East Ward briefing and the two accounts of the night shift.
use crate::{
    battle_view::BattleSim,
    controls::{Bind, Bindings},
    results::MissionResults,
};
use bevy::prelude::*;
use sim::{
    battle::{Battle, Command, Outcome, Unit, ward::*},
    city::Campaign,
    grid::GridPos,
    prototype_map::{BIOTECH_HOUSE, EXITS},
    results::{Disclosure, MissionReport},
    sites::PANORAMA,
};

const GOLD: Color = Color::srgb(1., 0.74, 0.12);
const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
const BLUE: Color = Color::srgb(0.48, 0.81, 1.);
const PAPER: Color = Color::srgb(0.98, 0.99, 0.95);

pub fn label(order: WardOrder) -> &'static str {
    match order {
        WardOrder::Collect => "Collect register",
        WardOrder::Return => "Return to Amarant",
        WardOrder::Transmit => "Send to Panorama",
        WardOrder::Extract => "Leave the hospital",
    }
}
pub fn warning(b: &Battle, actor: &Unit, order: WardOrder) -> String {
    match order {
        WardOrder::Collect => format!("Collect · {REGISTER_AP} AP · Choose a recipient later"),
        WardOrder::Return => {
            format!("Amarant +{FAVOUR} · Give up the original and the chance to send a copy")
        }
        WardOrder::Transmit => {
            format!("Panorama +{FAVOUR} · Breaks the seal. Suppression cannot silence the copy.")
        }
        WardOrder::Extract => {
            let mut lines = vec![format!("S{} leaves permanently", actor.id().0)];
            if let Some(w) = b.ward() {
                if w.register() == Register::Carried(actor.id()) {
                    lines.push("Register leaves with you. No more handovers.".into())
                }
                if b.living(sim::battle::Side::Squad) == 1 {
                    lines.push(
                        if Ward::nurse_safe(b) {
                            "Last departure · rescue won"
                        } else {
                            "Last departure · rescue fails"
                        }
                        .into(),
                    );
                    if w.recipient().is_none() {
                        lines.push("No favour earned".into())
                    }
                }
            }
            lines.join(" · ")
        }
    }
}

pub fn station(b: &Battle, at: GridPos) -> Option<&'static str> {
    let w = b.ward()?;
    if w.register() == Register::OnFloor(at) {
        Some("Patient register")
    } else if at == CHUTE {
        Some("Amarant return chute")
    } else if at == TERMINAL {
        Some("Sign-in sheet / Panorama terminal")
    } else if EXITS.contains(&at) {
        Some("Hospital exit")
    } else {
        None
    }
}
pub fn marker_colour(b: &Battle, at: GridPos) -> Color {
    if b.ward().is_none() {
        return GOLD;
    }
    if EXITS.contains(&at) {
        return MINT;
    }
    if at == TERMINAL || at == CHUTE {
        return BLUE;
    }
    if b.ward()
        .is_some_and(|w| w.register() == Register::OnFloor(at))
    {
        return PAPER;
    }
    GOLD
}

pub fn briefing(sim: &BattleSim, b: &Battle, w: &Ward, keys: &Bindings) -> Vec<(String, Color)> {
    let floor = |p: GridPos| {
        sim.location()
            .map(|s| s.floor_label(p.z))
            .unwrap_or_default()
    };
    let mut lines = Vec::new();
    let nurse = b.crowd().get(sim::objectives::STAFF).map_or_else(
        || {
            if sim::objectives::Objective::staff_dead(b) {
                "Nurse died".into()
            } else {
                "Nurse safe · Leave or stay".into()
            }
        },
        |c| format!("Rescue nurse C20 · {}", floor(c.pos())),
    );
    lines.push((nurse, GOLD));
    lines.push((
        match w.register() {
            Register::OnFloor(p) => format!("Register · {} · {},{}", floor(p), p.x, p.y),
            Register::Carried(id) => format!(
                "S{} · {} register",
                id.0,
                if w.copied() { "Open" } else { "Sealed" }
            ),
            Register::Returned => "Amarant received the original".into(),
            Register::Secured => "Original in Bureau custody".into(),
        },
        PAPER,
    ));
    if w.copied() {
        lines.push((format!("Panorama +{FAVOUR} · Copy sent"), BLUE));
    } else if w.register() == Register::Returned {
        lines.push((format!("Amarant +{FAVOUR} · Seal intact"), BLUE));
    } else if w.register() != Register::Secured {
        lines.push((
            format!("{} · Amarant +{FAVOUR} · Return sealed", floor(CHUTE)),
            BLUE,
        ));
        lines.push((
            format!("{} · Panorama +{FAVOUR} · Leak copy", floor(TERMINAL)),
            BLUE,
        ));
    }
    lines.push((
        if w.signatures() {
            "Disputed · Two Caisson signatures"
        } else {
            "Amarant denies contractor entry. Check reception."
        }
        .into(),
        PAPER,
    ));
    lines.push((
        format!(
            "Exits · {} out · {} lost",
            w.escaped().len(),
            sim::soldiers::FIELD_SIZE - w.escaped().len() - b.living(sim::battle::Side::Squad)
        ),
        MINT,
    ));
    lines.push((
        format!("{} · Cycle markers", keys.label(Bind::Objective)),
        PAPER,
    ));
    if let Some(actor) = b.active().and_then(|id| b.unit(id))
        && let Some(order) = w.actions(sim.state().grid(), actor).next()
    {
        lines.push((format!("Right-click agent · {}", label(order)), GOLD));
        lines.push((warning(b, actor, order), PAPER));
    } else {
        lines.push(("Stand on marker · Right-click agent".into(), PAPER));
    }
    lines
}

const CHOICES: [(Bind, Disclosure, &str); 3] = [
    (Bind::One, Disclosure::Suppress, "Suppress"),
    (Bind::Two, Disclosure::Selective, "Selective"),
    (Bind::Three, Disclosure::Publish, "Publish"),
];
pub fn file(
    keys: crate::controls::Keyboard,
    sim: Option<ResMut<BattleSim>>,
    results: Res<MissionResults>,
) {
    let (Some(mut sim), Some(report)) = (sim, results.0.as_ref()) else {
        return;
    };
    if results.is_changed()
        || !sim.battle().is_some_and(|b| {
            b.outcome().is_some() && b.ward().is_some_and(|w| w.filing().is_none())
        })
    {
        return;
    }
    if let Some(&(_, choice, _)) = CHOICES.iter().find(|(k, _, _)| keys.pressed(*k))
        && (report.cover_up_cost > 0 || choice == Disclosure::Suppress)
    {
        sim.send(Command::FileWard(choice));
    }
}

fn bulletin(report: &MissionReport, choice: Disclosure) -> &'static str {
    if report.cover_up_cost == 0 {
        return "Routine ward assistance.";
    }
    match choice {
        Disclosure::Suppress => "A lift fault interrupted the night shift.",
        Disclosure::Selective => "The Bureau responded to a ward incident.",
        Disclosure::Publish if report.cover_up_cost > report.injury_cost => {
            "Witnesses reported an inhuman presence in the hospital."
        }
        Disclosure::Publish => "The Bureau released the hospital injury report.",
    }
}
pub fn debrief(sim: &BattleSim, report: &MissionReport, bindings: &Bindings) -> Vec<String> {
    let b = sim.battle().expect("ward battle");
    let w = b.ward().expect("ward case");
    let district = sim.location().expect("ward address").building().district();
    let mut lines = vec![
        "EAST WARD     /     THE MISSING NIGHT SHIFT".into(),
        format!(
            "{}    ·    {} agents out    ·    {} lost    ·    {} civilians safe",
            if report.outcome == Some(Outcome::SquadWon) {
                "Rescue successful"
            } else {
                "Rescue failed"
            },
            w.escaped().len(),
            sim::soldiers::FIELD_SIZE - w.escaped().len(),
            report.evacuated
        ),
        if Ward::nurse_safe(b) {
            "Nurse safe"
        } else if sim::objectives::Objective::staff_dead(b) {
            "Nurse died"
        } else {
            "Nurse last seen inside"
        }
        .into(),
        if w.signatures() {
            "Sign-in sheet contradicts Amarant. Two contractors remain missing."
        } else {
            "Two contractors remain unaccounted for."
        }
        .into(),
        match w.register() {
            Register::Secured if w.copied() => "Bureau holds the opened original.",
            Register::Secured => "Bureau holds the sealed original.",
            Register::Returned => "Amarant received the sealed original.",
            _ => "Register left in the hospital.",
        }
        .into(),
        if w.copied() {
            "Panorama holds a copy under every filing choice."
        } else {
            "No copy sent to Panorama."
        }
        .into(),
        format!(
            "Scrutiny {}    ·    Witnesses {}    ·    Injured {}    ·    Dead {}    ·    Claims {}",
            report.scrutiny,
            report.public_witnesses
                + report.press_witnesses
                + report.faction_witnesses.values().sum::<u32>(),
            report.civilians_hurt,
            report.civilians_dead,
            report.settlement(Disclosure::Suppress).compensation
        ),
        format!(
            "Amarant {:+} for the rescue and damage    ·    {}",
            report.standing.total(),
            if w.copied() {
                format!("Panorama +{FAVOUR}")
            } else if w.register() == Register::Returned {
                format!("Amarant +{FAVOUR}")
            } else {
                "No private reward".into()
            }
        ),
        String::new(),
    ];
    for (bind, choice, name) in CHOICES {
        let Some(city) = Campaign::ward_morning(sim.state(), choice) else {
            continue;
        };
        let title = if report.cover_up_cost == 0 {
            "File"
        } else {
            name
        };
        let key = if w.filing().is_none() {
            format!("[{}]", bindings.label(bind))
        } else {
            "FILED".into()
        };
        let cost = report.settlement(choice).cover_up_paid;
        lines.push(format!("{key}  {title}   ·   Cost {cost}   ·   Morning funds {}   ·   Heat {}   ·   Secrecy {}",city.funding(),city.heat(district),city.secrecy()));
        let rescue = if Ward::nurse_safe(b) && choice != Disclosure::Suppress {
            " Nurse evacuated."
        } else {
            ""
        };
        lines.push(format!("     {}{rescue}", bulletin(report, choice)));
        if w.filing().is_some() {
            lines.push(format!(
                "Standing    /    Amarant {:+}    ·    Panorama {:+}",
                city.standing(BIOTECH_HOUSE),
                city.standing(PANORAMA)
            ));
            lines.push(String::new());
            lines.push("MORNING EDITION".into());
            let (headline, reply) = if w.copied() {
                (
                    "Hospital listed two contractors as patients before their shift began.",
                    "Caisson · Their families have seen the names. Please call us.",
                )
            } else if w.register() == Register::Returned {
                (
                    "Amarant confirms hospital records remain sealed.",
                    "Amarant · The sealed register is back in our custody. Thank you.",
                )
            } else {
                (
                    "Two night workers still missing.",
                    "Caisson · Did anyone see them leave the ward?",
                )
            };
            lines.extend([headline.into(), reply.into()]);
        }
    }
    lines.push("Esc · Mission menu    /    Close window to leave".into());
    lines
}
