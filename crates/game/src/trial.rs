//! Briefing, extraction and filing for the standalone political missions.
use crate::keycap::{ESC, Keycap};
use crate::{
    battle_view::BattleSim,
    controls::{Bind, Bindings},
    results::MissionResults,
};
use bevy::prelude::*;
use sim::{
    battle::{Battle, Command, Outcome, Unit, trial::*, ward::*},
    city::Campaign,
    grid::GridPos,
    prototype_map::{BIOTECH_HOUSE, EXITS},
    results::{Disclosure, MissionReport},
    sites::{CAISSON, PANORAMA, SENATE},
};

const GOLD: Color = Color::srgb(1., 0.74, 0.12);
const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
const BLUE: Color = Color::srgb(0.48, 0.81, 1.);
const PAPER: Color = Color::srgb(0.98, 0.99, 0.95);

pub fn label(kind: Option<TrialKind>, order: TrialOrder) -> &'static str {
    match order {
        TrialOrder::Collect => "Collect register",
        TrialOrder::Return => "Return to Amarant",
        TrialOrder::Transmit => "Send to Panorama",
        TrialOrder::SendList => "Send list to Caisson",
        TrialOrder::Extract => match kind {
            Some(TrialKind::EastWard) => "Leave the hospital",
            Some(TrialKind::LastTram) => "Leave the arcade",
            Some(TrialKind::DryLedger) => "Leave the tunnels",
            None => "Leave",
        },
    }
}
pub fn warning(sim: &BattleSim, actor: &Unit, order: TrialOrder) -> String {
    match order {
        TrialOrder::Collect => format!("Collect · {REGISTER_AP} AP · Choose a recipient later"),
        TrialOrder::Return => {
            format!("Amarant +{FAVOUR} · Give up the original and the chance to send a copy")
        }
        TrialOrder::Transmit => {
            format!("Panorama +{FAVOUR} · Breaks the seal. Suppression cannot silence the copy.")
        }
        TrialOrder::SendList => format!(
            "Send once · {LIST_AP} AP · Caisson +{FAVOUR} · Senate offer lost even if suppressed"
        ),
        TrialOrder::Extract => {
            let mut lines = vec![format!("S{} leaves permanently", actor.id().0)];
            let Some(b) = sim.battle() else {
                return String::new();
            };
            if let Some(patient) = b.agent_passenger(actor.id()) {
                lines.push(format!("S{} leaves with you", patient.id().0));
            }
            if let Some(c) = b.crowd().passenger(actor.id()) {
                lines.push(format!("C{} leaves with you", c.id().0));
            }
            if b.ward()
                .is_some_and(|w| w.register() == Register::Carried(actor.id()))
            {
                lines.push("Register leaves with you. No more handovers.".into())
            }
            // Forecast through the actual handover and extraction, including
            // the last bystander and both independent Tram receipts.
            let mut preview = sim.state().clone();
            let extract = Command::Trial {
                unit: actor.id(),
                order,
            };
            if sim::replay::apply(&mut preview, &sim::replay::Command::Battle(extract)).is_ok()
                && let Some(after) = preview.battle()
                && let Some(outcome) = after.outcome()
                && let Some(trial) = after.trial()
            {
                let mission = match trial.kind() {
                    TrialKind::EastWard => "rescue",
                    TrialKind::LastTram => "evacuation",
                    TrialKind::DryLedger => "investigation",
                };
                let result = if outcome == Outcome::SquadWon {
                    "won"
                } else {
                    "fails"
                };
                lines.push(format!("Last departure · {mission} {result}"));
                match trial.case() {
                    Case::EastWard(w) if w.recipient().is_none() => {
                        lines.push("No favour earned".into())
                    }
                    Case::LastTram(t) => {
                        if t.worker() == Request::Open {
                            lines.push("Worker still inside".into());
                        }
                        if t.senate() == Request::Open {
                            lines.push("Senate request unfinished".into());
                        }
                    }
                    Case::DryLedger(ledger) => lines.push(
                        if ledger.sent() {
                            "Caisson keeps the list"
                        } else if trial.complete(after) {
                            "List withheld · File quietly for Senate"
                        } else {
                            "Neither request earned"
                        }
                        .into(),
                    ),
                    _ => {}
                }
            }
            lines.join(" · ")
        }
    }
}

pub fn station(b: &Battle, at: GridPos) -> Option<&'static str> {
    if b.early_ward().is_some() {
        use sim::battle::early_ward::{DESK, ENTRANCE};
        return match at {
            ENTRANCE => Some("Sealed service entrance · Check call log"),
            DESK => Some("Amarant desk · Transfer patient custody"),
            _ => None,
        };
    }
    if let Some(s) = b.third_shift() {
        use sim::battle::shift::{CLOCK, DESK, ENTRY, GATE, POST};
        return match at {
            DESK => Some("Time desk · Step here to read"),
            CLOCK => Some("Master clock"),
            POST if s.knows_post() => Some("P. Das · Assigned post"),
            ENTRY if s.brief.traced() => Some("West service entrance"),
            GATE => Some("East gate"),
            _ => None,
        };
    }
    if let Case::DryLedger(l) = b.trial()?.case() {
        return if l.desk() == at {
            Some(if l.sent() {
                "Shift desk · List sent"
            } else {
                "Shift desk · Caisson"
            })
        } else if EXITS.contains(&at) {
            Some("Tunnel exit")
        } else if b.objective().markers(b).contains(&at) {
            Some("Investigation site")
        } else {
            None
        };
    }
    if let Case::LastTram(t) = b.trial()?.case() {
        return if t.worker_pos(b) == Some(at) {
            Some("Mira Vey · maintenance")
        } else if EXITS.contains(&at) {
            Some("Tram stop exit")
        } else {
            None
        };
    }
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
    if b.early_ward().is_some() {
        use sim::battle::early_ward::{DESK, ENTRANCE};
        return match at {
            ENTRANCE => BLUE,
            DESK => GOLD,
            _ => MINT,
        };
    }
    if b.third_shift().is_some() {
        use sim::battle::shift::{CLOCK, DESK, ENTRY, POST};
        return match at {
            DESK => BLUE,
            POST => GOLD,
            CLOCK => Color::srgb(1., 0.36, 0.26),
            ENTRY => PAPER,
            _ => MINT,
        };
    }
    if let Some(t) = b.two_taps() {
        use sim::battle::taps::{ARCHIVE, LAST, Passage};
        return if at.y != 0 {
            MINT
        } else if matches!(t.passage,Passage::Walking(x) if x==at.x) {
            GOLD
        } else if at.x == ARCHIVE {
            BLUE
        } else if at.x == LAST {
            Color::srgb(1., 0.36, 0.26)
        } else {
            GOLD
        };
    }
    if b.trial().is_none() {
        return GOLD;
    }
    if EXITS.contains(&at) {
        return MINT;
    }
    if matches!(b.trial().map(Trial::case), Some(Case::DryLedger(l)) if l.desk() == at) {
        return BLUE;
    }
    if b.ward().is_some() && (at == TERMINAL || at == CHUTE) {
        return BLUE;
    }
    if b.ward()
        .is_some_and(|w| w.register() == Register::OnFloor(at))
    {
        return PAPER;
    }
    GOLD
}

pub fn briefing(
    sim: &BattleSim,
    b: &Battle,
    trial: &Trial,
    keys: &Bindings,
) -> Vec<(Option<Keycap>, String, Color)> {
    let floor = |p: GridPos| {
        sim.location()
            .map(|s| s.floor_label(p.z))
            .unwrap_or_default()
    };
    let mut lines = Vec::new();
    match trial.case() {
        Case::DryLedger(l) => {
            lines.push(("THE DRY LEDGER".into(), GOLD));
            lines.push((
                if trial.complete(b) {
                    "Both sites checked · Stay or leave".into()
                } else {
                    format!("{} · Visit both sites", b.objective().status(b))
                },
                MINT,
            ));
            if l.sent() {
                lines.push((format!("Caisson +{FAVOUR} · Shift list sent"), BLUE));
                lines.push(("Senate closed · Copy cannot be recalled".into(), PAPER));
            } else {
                lines.push((
                    format!(
                        "{} · Shift desk · Send for Caisson +{FAVOUR}",
                        floor(l.desk())
                    ),
                    BLUE,
                ));
                lines.push((
                    format!("Senate +{FAVOUR} · Win, no list, file quietly"),
                    PAPER,
                ));
                lines.push(("Selective or Publish closes the Senate offer".into(), PAPER));
            }
        }
        Case::LastTram(t) => {
            lines.push(("THE LAST TRAM".into(), GOLD));
            let safe = sim::objectives::Objective::evacuated(b);
            lines.push((
                if trial.complete(b) {
                    format!("{safe} safe · Stay or leave")
                } else {
                    format!("Evacuate {safe}/{TRAM_GOAL} bystanders")
                },
                MINT,
            ));
            if let Some(p) = t.worker_pos(b) {
                lines.push((format!("Mira Vey · C{} · {}", WORKER.0, floor(p)), GOLD));
            }
            for text in tram_requests(t, false) {
                lines.push((text, BLUE));
            }
            if t.senate() == Request::Open {
                let clock = sim.state().press_due().map_or_else(
                    || {
                        format!(
                            "Press dispatched at {} scrutiny",
                            sim.state().press_threshold()
                        )
                    },
                    |r| format!("Press due · round {r}"),
                );
                lines.push((clock, PAPER));
            }
        }
        Case::EastWard(w) => {
            let nurse = b.crowd().get(sim::objectives::STAFF).map_or_else(
                || {
                    if sim::objectives::Objective::staff_dead(b) {
                        "Nurse died · Withdraw".into()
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
        }
    }
    if !b.extraction_enabled() {
        lines.push((
            format!(
                "Exits · {} out · {} lost",
                trial.escaped().len(),
                sim::soldiers::LEGACY_FIELD_SIZE
                    - trial.escaped().len()
                    - b.living(sim::battle::Side::Squad)
            ),
            MINT,
        ));
    }
    let mut lines: Vec<_> = lines
        .into_iter()
        .map(|(text, color)| (None, text, color))
        .collect();
    lines.push((
        Some(keys.key(Bind::Objective).into()),
        "Cycle markers".into(),
        PAPER,
    ));
    let right = Some(Keycap::RightClick);
    if let Some(actor) = b.active().and_then(|id| b.unit(id))
        && let Some(order) = trial.actions(sim.state().grid(), actor).find(|&order| {
            order == TrialOrder::Extract || b.crowd().passenger(actor.id()).is_none()
        })
    {
        lines.push((
            right,
            format!("Agent · {}", label(Some(trial.kind()), order)),
            GOLD,
        ));
        lines.push((None, warning(sim, actor, order), PAPER));
    } else {
        lines.push((right, "Agent on marker · Actions".into(), PAPER));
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
            b.outcome().is_some() && b.trial().is_some_and(|w| w.filing().is_none())
        })
    {
        return;
    }
    if let Some(&(_, choice, _)) = CHOICES.iter().find(|(k, _, _)| keys.pressed(*k))
        && (report.cover_up_cost > 0 || choice == Disclosure::Suppress)
    {
        sim.send(Command::FileTrial(choice));
    }
}

fn tram_requests(t: &Tram, closed: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for (issuer, request, goal, missed) in [
        ("Caisson", t.worker(), "Save Mira Vey", "Mira died"),
        (
            "Senate",
            t.senate(),
            "Three out before press",
            "Press arrived first",
        ),
    ] {
        let status = match request {
            Request::Absent => continue,
            Request::Open if closed => "Unfinished",
            Request::Open => goal,
            Request::Earned => "Receipt earned",
            Request::Missed => missed,
        };
        let value = if request == Request::Earned || (request == Request::Open && !closed) {
            FAVOUR
        } else {
            0
        };
        lines.push(format!("{issuer} +{value} · {status}"));
    }
    lines
}
fn bulletin(report: &MissionReport, choice: Disclosure, case: &Case) -> &'static str {
    if let Case::DryLedger(_) = case {
        return match choice {
            Disclosure::Suppress => "Routine maintenance in the Foundation Cut.",
            Disclosure::Selective => "The Bureau investigated a tunnel incident.",
            Disclosure::Publish if report.cover_up_cost > report.injury_cost => {
                "Tunnel investigation confirms witness accounts of an inhuman presence."
            }
            Disclosure::Publish => {
                "The Bureau released the tunnel investigation and injury report."
            }
        };
    }
    if let Case::LastTram(_) = case {
        return match choice {
            _ if report.cover_up_cost == 0 => "Routine assistance at the tram stop.",
            Disclosure::Suppress => "A platform fault delayed the last tram.",
            Disclosure::Selective => "The Bureau responded to an incident in the arcade.",
            Disclosure::Publish if report.cover_up_cost > report.injury_cost => {
                "Witnesses reported an inhuman presence at the stop."
            }
            Disclosure::Publish => "The Bureau released the arcade injury report.",
        };
    }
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
pub fn debrief(
    sim: &BattleSim,
    report: &MissionReport,
    bindings: &Bindings,
) -> Vec<(Option<Keycap>, String)> {
    let b = sim.battle().expect("trial battle");
    let trial = b.trial().expect("trial case");
    let district = sim.location().expect("trial address").building().district();
    let won = report.outcome == Some(Outcome::SquadWon);
    let (title, mission) = match trial.case() {
        Case::DryLedger(_) => ("THE DRY LEDGER     /     FOUNDATION CUT", "Investigation"),
        Case::EastWard(_) => ("EAST WARD     /     THE MISSING NIGHT SHIFT", "Rescue"),
        Case::LastTram(_) => ("THE LAST TRAM     /     SOUTH ARCADE", "Evacuation"),
    };
    let mut lines = vec![
        title.into(),
        format!(
            "{mission} {}    ·    {} agents out    ·    {} lost    ·    {} civilians safe",
            if won { "successful" } else { "failed" },
            trial.escaped().len(),
            sim::soldiers::LEGACY_FIELD_SIZE - trial.escaped().len(),
            report.evacuated
        ),
    ];
    if let Some(field) = &report.field {
        lines[1] = format!(
            "{mission} {} · {} civilians safe",
            if won { "successful" } else { "failed" },
            report.evacuated
        );
        lines.push(
            field
                .agents
                .iter()
                .map(|(id, f)| format!("S{} {f:?}", id.0))
                .collect::<Vec<_>>()
                .join(" · "),
        );
    }
    match trial.case() {
        Case::DryLedger(l) => {
            lines.push(format!(
                "{}    ·    Caisson {:+} for the investigation and damage",
                b.objective().status(b),
                report.standing.total()
            ));
            lines.push(if l.sent() {
                format!("Shift list sent · Caisson +{FAVOUR} even on withdrawal · Senate closed")
            } else if won {
                "List withheld · The Senate requires a quiet filing".into()
            } else {
                "List withheld · Investigation failed · Neither request earned".into()
            });
        }
        Case::EastWard(w) => lines.extend([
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
        ]),
        Case::LastTram(t) => {
            lines.extend(tram_requests(t, true));
            lines.push(format!(
                "Market owner {:+} for the evacuation and damage",
                report.standing.total()
            ));
            if t.worker() != Request::Absent {
                lines.push(
                    if t.worker() == Request::Earned {
                        "Mira Vey reached safety."
                    } else if t.worker() == Request::Missed {
                        "Mira Vey died."
                    } else {
                        "Mira Vey last seen inside."
                    }
                    .into(),
                );
            }
        }
    }
    lines.extend([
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
        String::new(),
    ]);
    let mut rows: Vec<_> = lines.into_iter().map(|line| (None, line)).collect();
    for (bind, choice, name) in CHOICES {
        let Some(city) = Campaign::trial_morning(sim.state(), choice) else {
            continue;
        };
        let title = if report.cover_up_cost == 0 {
            "File"
        } else {
            name
        };
        let key = trial.filing().is_none().then(|| bindings.key(bind).into());
        let status = if key.is_some() { "" } else { "FILED  " };
        let cost = report.settlement(choice).cover_up_paid;
        rows.push((key,format!("{status}{title}   ·   Cost {cost}   ·   Morning funds {}   ·   Heat {}   ·   Secrecy {}",city.funding(),city.heat(district),city.secrecy())));
        let mut lines = Vec::<String>::new();
        if matches!(trial.case(), Case::DryLedger(_)) {
            lines.push(format!(
                "     Standing   /   Caisson {:+}   ·   Senate {:+}",
                city.standing(CAISSON),
                city.standing(SENATE)
            ));
        }
        let rescue = if b.ward().is_some() && Ward::nurse_safe(b) && choice != Disclosure::Suppress
        {
            " Nurse evacuated."
        } else {
            ""
        };
        lines.push(format!(
            "     {}{rescue}",
            bulletin(report, choice, trial.case())
        ));
        if trial.filing().is_some() {
            let (headline, reply) = match trial.case() {
                Case::DryLedger(l) => {
                    let reply = if l.sent() {
                        "Caisson · The shift list arrived. We can start calling the families."
                    } else if city.standing(SENATE) > 0 {
                        "Senate · The inquiry stays on file. Thank you for your discretion."
                    } else {
                        "Caisson · We are still waiting for the shift list."
                    };
                    let headline = match choice {
                        Disclosure::Suppress => {
                            "Night crews report routine checks beneath the city."
                        }
                        Disclosure::Selective => {
                            "Bureau confirms an investigation at Foundation Cut."
                        }
                        Disclosure::Publish if report.cover_up_cost > report.injury_cost => {
                            "Bureau releases witness accounts from the tunnels."
                        }
                        Disclosure::Publish => "Tunnel injuries reported in the Foundation Cut.",
                    };
                    (headline, reply)
                }
                Case::LastTram(t) => {
                    lines.push(format!(
                        "Standing   /   Market owner {:+}   ·   Caisson {:+}   ·   Senate {:+}",
                        city.standing(report.standing.faction),
                        city.standing(CAISSON),
                        city.standing(SENATE)
                    ));
                    let headline = if t.senate() == Request::Earned {
                        "Three commuters reached safety ahead of the press."
                    } else if trial.complete(b) {
                        "Arcade evacuation reaches its target."
                    } else {
                        "Commuters still unaccounted for at the tram stop."
                    };
                    let reply = match t.worker() {
                        Request::Earned => "Caisson · Mira has checked in at the depot. Thank you.",
                        Request::Absent => "Dispatch · The shops are closing for the night.",
                        Request::Missed => "Caisson · We will notify Mira’s family.",
                        Request::Open => "Caisson · We are still waiting for word from Mira.",
                    };
                    (headline, reply)
                }
                Case::EastWard(w) => {
                    lines.push(format!(
                        "Standing    /    Amarant {:+}    ·    Panorama {:+}",
                        city.standing(BIOTECH_HOUSE),
                        city.standing(PANORAMA)
                    ));
                    lines.push(String::new());

                    if w.copied() {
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
                    }
                }
            };
            lines.push("MORNING EDITION".into());
            lines.extend([headline.into(), reply.into()]);
        }
        rows.extend(lines.into_iter().map(|line| (None, line)));
    }
    rows.push((Some(ESC), "Mission menu".into()));
    rows
}
