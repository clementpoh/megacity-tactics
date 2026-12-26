//! Articles about the city, the Bureau and its work. They hold what is already public or
//! on the Bureau's own desk, so nothing the story reveals later belongs here. Most are
//! there from the first day. Four wait for the event they describe. The prose has no digits:
//! every number is a fact built from the constant the rule uses.
use super::{Account, Campaign, Drawer, ap, count, said};
use sim::{
    ap::{AP_CAP, TURN_AP, UNITS_PER_AP},
    battle::{
        ATTACK_AP, DIAGONAL_STEP_UNITS, INTERACT_AP, KNEEL_AP, RISE_UNITS, STRAIGHT_STEP_UNITS,
        SUBDUE_AP, SUBDUE_DAMAGE,
    },
    city::*,
    civilians::{EXPLOSION_RADIUS, GUNFIRE_RADIUS, PANIC_RADIUS},
    grid::FactionId,
    heat::{DECAY_PER_DAY, DistrictId, EXPOSE_AT, INQUIRY_AT},
    objectives::Task,
    pressure::*,
    prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY},
    ranged::*,
    results::*,
    scrutiny::{DEATH, DEATH_COVER_UP, INJURY, INJURY_COVER_UP, WITNESS_COVER_UP},
    sites::*,
    soldiers::*,
};

macro_rules! articles {
    ($($article:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(in crate::city) enum Article {
            $($article),+
        }

        impl Article {
            pub(super) const ALL: &'static [Self] = &[$(Self::$article),+];
        }
    };
}

// Each drawer shows its articles in this order.
articles! {
    ActionPoints,
    Shooting,
    Bystanders,
    Bureau,
    Agents,
    Contracts,
    Reports,
    Standing,
    Heat,
    Expose,
    Inquiry,
    Laboratory,
    Returnees,
    Senate,
    Wellspring,
    Reserve,
    Conservancy,
    Amarant,
    Pax,
    Panorama,
    Caisson,
    Skyward,
    Daymark,
    Canopy,
    Founding,
    FoundingDay,
    Hub,
    Reservoir,
    Terrace,
    Market,
    Undercity,
    Enclaves,
    Evenhand,
}

fn signed(n: i32) -> String {
    if n < 0 {
        format!("−{}", n.unsigned_abs())
    } else {
        format!("+{n}")
    }
}

/// What the rules treat a standing as.
fn standing(n: i32) -> String {
    let mood = match invitation(n) {
        Some(Stance::Requested) => "asks us in",
        Some(Stance::Uninvited | Stance::Raid(_)) => "will not invite us",
        None => "undecided about us",
    };
    format!("{} · {mood}", if n == 0 { "0".into() } else { signed(n) })
}

impl Article {
    pub(super) fn drawer(self) -> Drawer {
        use Article::*;
        match self {
            ActionPoints | Shooting | Bystanders => Drawer::Field,
            Bureau | Agents | Contracts | Reports | Standing | Heat | Expose | Inquiry
            | Laboratory | Returnees => Drawer::Bureau,
            Senate | Wellspring | Reserve | Conservancy | Amarant | Pax | Panorama | Caisson
            | Skyward => Drawer::Factions,
            Daymark | Canopy | Founding | FoundingDay | Hub | Reservoir | Terrace | Market
            | Undercity | Enclaves | Evenhand => Drawer::City,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::ActionPoints => "Action points",
            Self::Shooting => "Shooting and cover",
            Self::Bystanders => "Bystanders",
            Self::Bureau => "Assurance",
            Self::Agents => "Agents and wounds",
            Self::Contracts => "Contracts",
            Self::Reports => "Filing a report",
            Self::Standing => "Standing",
            Self::Heat => "Heat, secrecy and spread",
            Self::Expose => "Exposés",
            Self::Inquiry => "Inquiries",
            Self::Laboratory => "The laboratory",
            Self::Returnees => "The returned",
            Self::Senate => "The Senate",
            Self::Wellspring => "Wellspring Authority",
            Self::Reserve => "Founders’ Reserve",
            Self::Conservancy => "Watershed Conservancy",
            Self::Amarant => "House Amarant",
            Self::Pax => "Pax Mutual",
            Self::Panorama => "Panorama",
            Self::Caisson => "Caisson Syndicate",
            Self::Skyward => "Skyward",
            Self::Daymark => "Daymark",
            Self::Canopy => "The Canopy",
            Self::Founding => "The founding",
            Self::FoundingDay => "Founding Day",
            Self::Hub => "Hub",
            Self::Reservoir => "Reservoir ward",
            Self::Terrace => "Terrace ward",
            Self::Market => "Market ward",
            Self::Undercity => "The undercity",
            Self::Enclaves => "The enclaves",
            Self::Evenhand => "Evenhand",
        }
    }

    pub(super) fn picture(self) -> &'static str {
        match self {
            Self::ActionPoints => "squad-ready",
            Self::Shooting => "ground",
            Self::Bystanders => "residents",
            Self::Bureau => "vigil",
            Self::Agents => "agents",
            Self::Contracts => "contracts",
            Self::Reports => "reports",
            Self::Standing => "faction-staff",
            Self::Heat => "street",
            Self::Expose => "expose",
            Self::Inquiry => "inquiry",
            Self::Laboratory => "laboratory",
            Self::Returnees => "returnees",
            Self::Senate => "senate",
            Self::Wellspring => "wellspring",
            Self::Reserve => "reserve",
            Self::Conservancy => "conservancy",
            Self::Amarant => "amarant",
            Self::Pax => "pax",
            Self::Panorama => "panorama",
            Self::Caisson => "caisson",
            Self::Skyward => "skyward",
            Self::Daymark => "daymark",
            Self::Canopy => "canopy",
            Self::Founding => "founding",
            Self::FoundingDay => "founding-day",
            Self::Hub => "hub",
            Self::Reservoir => "reservoir",
            Self::Terrace => "terrace",
            Self::Market => "market",
            Self::Undercity => "undercity",
            Self::Enclaves => "enclaves",
            Self::Evenhand => "evenhand",
        }
    }

    pub(super) fn text(self) -> &'static str {
        match self {
            Self::ActionPoints => {
                "Everything an agent does costs action points. What they do not spend carries into their next turn, up to the cap. Once a round an agent can also wait and act later."
            }
            Self::Shooting => {
                "The preview shows the real chance to hit. Cover only counts on the side facing the shooter, so move round it. A miss still lands somewhere. Check who is standing behind."
            }
            Self::Bystanders => {
                "People run from gunfire and from what they see. Anyone who sees a horror will talk about it. Move an agent beside someone to send them to an exit."
            }
            Self::Bureau => {
                "The Bureau of Civic Assurance answers the calls nobody else can explain. The Senate pays for it. Everyone else decides whether to let it in. Staff use the name VIGIL on the radio. So that the city may sleep."
            }
            Self::Agents => {
                "An agent who goes down is bleeding. Reach them in time and they live. Anyone left behind on contested ground goes missing, and we go back for them."
            }
            Self::Contracts => {
                "Every case has one job that wins it. The squad can stay afterwards to help whoever is still inside. Somebody has to get home for it to count."
            }
            Self::Reports => {
                "Witnesses and injuries run up a bill. How we file decides how much of it we pay and how much the city hears."
            }
            Self::Standing => {
                "Every house keeps its own opinion of us. It decides who asks for help, who bills us for the windows, and who tells us nothing at all."
            }
            Self::Heat => {
                "Heat is how closely a district is being watched. Secrecy is how little the whole city knows. Spread is how far the trouble itself has got. Heat fades by itself. The other two do not."
            }
            Self::Expose => {
                "When a district gets hot enough, Panorama puts our work there on the evening bulletin. The Senate has to answer for us, so it takes the embarrassment out of our funds."
            }
            Self::Inquiry => {
                "Hotter still, and Pax Mutual closes the district and asks what we were doing there. We can take no calls inside until it reopens."
            }
            Self::Laboratory => {
                "Somewhere to find out what we brought back. What we learn here goes out to every team. Opening a sample is not free of risk to the district it came from."
            }
            Self::Returnees => {
                "Someone who came back from below stopped one morning to let other people past. Nobody else saw anyone there. The doctors say there is nothing wrong with them."
            }
            Self::Senate => {
                "The elected government of Daymark. It meets in the round hall in the Hub, writes the laws and pays the Bureau’s grant. It has been in debt since before anyone now sitting was born."
            }
            Self::Wellspring => {
                "Power and gas for the whole city, and the daylight as well. Its gold spire is the tallest thing in Daymark. What the city does not use is sold to the other enclaves."
            }
            Self::Reserve => {
                "The bank that lent the founders the money to build. The Senate is still paying it back. The Reserve is paying for this year’s Founding Day too."
            }
            Self::Conservancy => {
                "Reservoirs, treatment works and the fountain on every street. Water is metered, and the Calder family sets the allowance. Their palace has a waterfall."
            }
            Self::Amarant => {
                "Most of what Daymark eats grows on Amarant terraces or under Amarant glass. The house also runs laboratories, and is proud of them."
            }
            Self::Pax => {
                "Policing by subscription. A public desk answers everyone. Bronze, Silver and Gold customers have a shield by the door, and officers look for them first."
            }
            Self::Panorama => {
                "The screens on every corner, the evening bulletin and the Founding Day broadcast. If something happens in public, a crew is already on the way."
            }
            Self::Caisson => {
                "The crews who keep the lifts, pipes and foundations working. They call themselves Load-Bearers. If they stop work, so does everything else."
            }
            Self::Skyward => {
                "A congregation with followers on every level. They meet in a cathedral built against the dome and look up. They call themselves the Open-Eyed. Pax officers call them the Lidless."
            }
            Self::Daymark => {
                "A city of gardens and towers under one dome, and the richest of the enclaves. It makes its own daylight and sells power to the rest. Its water, food, light and policing each belong to somebody."
            }
            Self::Canopy => {
                "The dome over Daymark. Its panels are not clear. The Wellspring lights them from dawn to dusk, and people are proud of that: we make our own day. The real sky shows only at the ship gates."
            }
            Self::Founding => {
                "After the Collapse nobody could live outside. The founders built the dome, shut the gates and began again. The Wellspring came a generation later. The garden city was built on top of theirs."
            }
            Self::FoundingDay => {
                "At the founding hour the city closes its eyes for the Hush. At dusk the Canopy stays lit until morning. Families fight over the parts in the Pageant. Down below they keep Foundation Night, which is older and quieter."
            }
            Self::Hub => {
                "The Senate, the Wellspring Authority and the Founders’ Reserve face each other across one plaza. The bank is bigger than the government."
            }
            Self::Reservoir => {
                "Aqueducts, treatment works and the quiet streets of Charter Steps. The Conservancy and Pax Mutual both have their headquarters here."
            }
            Self::Terrace => {
                "Stepped farms and apartment galleries, with washing hung over the orchards. The Amarant glasshouse and the Panorama tower stand above it."
            }
            Self::Market => {
                "Market hall, the stalls on Pump Street and the lifts down to the Caisson halls. Follow the ward out to the wall and you reach the Skyward cathedral."
            }
            Self::Undercity => {
                "The founders’ own city, buried when the gardens were built over it. Its arches hold up everything above. Caisson crews work here. So does the Bureau, in an office nobody else wanted."
            }
            Self::Enclaves => {
                "Six domed cities are left, Daymark among them. Ships cross the wastes between them with food, salt, metal and mail. A few liners go much further, to the colonies. Most people in Daymark have never been outside."
            }
            Self::Evenhand => {
                "Evenhand Household Credit lends water and power credit to families the bank turns away. Ten minutes at the counter and no visit from Pax. The Founders’ Reserve funds it, and calls it community outreach."
            }
        }
    }

    pub(super) fn accounts(self) -> Option<[Account; 2]> {
        match self {
            Self::Bureau => Some([
                said(
                    "Speaker Ines Halloran",
                    "A small office for small emergencies.",
                ),
                said(
                    "Dorian Kessane, Pax Mutual",
                    "Then why does it have its own lift?",
                ),
            ]),
            Self::Expose => Some([
                said(
                    "Speaker Ines Halloran",
                    "I heard about it when everyone else did.",
                ),
                said(
                    "Senate usher",
                    "The Speaker had that file a week ago. I carried it in.",
                ),
            ]),
            Self::Inquiry => Some([
                said(
                    "Dorian Kessane, Pax Mutual",
                    "The cordon is there to protect the public.",
                ),
                said(
                    "Tenant inside the cordon",
                    "Then why are they all facing inwards?",
                ),
            ]),
            Self::Laboratory => Some([
                said(
                    "Office of Works",
                    "An ordinary washroom, suitable for conversion.",
                ),
                said(
                    "Bureau technician",
                    "It had specimen drains before we asked for any.",
                ),
            ]),
            Self::Returnees => Some([
                said("Ward doctor", "Habit. The body remembers a shift."),
                said(
                    "Caisson shift clerk",
                    "It is nobody’s shift. I checked the rota.",
                ),
            ]),
            Self::Senate => Some([
                said(
                    "Speaker Ines Halloran",
                    "The city is lawful, solvent and in good heart.",
                ),
                said(
                    "Honora Pell, Founders’ Reserve",
                    "It is certainly two of those.",
                ),
            ]),
            Self::Wellspring => Some([
                said(
                    "Director Mara Vale",
                    "Clean, constant and perfectly understood.",
                ),
                said(
                    "Caisson pipe fitter",
                    "We look after the pipes. Nobody will say what is at the other end.",
                ),
            ]),
            Self::Reserve => Some([
                said("Honora Pell", "We have never called in the city’s debt."),
                said(
                    "Senate clerk",
                    "They have never let a sitting pass without mentioning it.",
                ),
            ]),
            Self::Conservancy => Some([
                said(
                    "Augustin Calder",
                    "Rationing is how a dry city stays generous.",
                ),
                said(
                    "Stallholder, Pump Street",
                    "His waterfall runs all day. Our fountain stops at noon.",
                ),
            ]),
            Self::Amarant => Some([
                said(
                    "Lio Ferrant",
                    "Nature had one good idea. We have had thousands.",
                ),
                said(
                    "Skyward volunteer",
                    "They would put anything under glass if it held still.",
                ),
            ]),
            Self::Pax => Some([
                said(
                    "Dorian Kessane",
                    "A written promise is more honest than a tax bill.",
                ),
                said(
                    "Caisson shift supervisor",
                    "They closed the case. We were still counting.",
                ),
            ]),
            Self::Panorama => Some([
                said(
                    "Priya Castellane",
                    "We tell the city the truth every evening.",
                ),
                said(
                    "Pax duty officer",
                    "They were filming before we had the cordon up.",
                ),
            ]),
            Self::Caisson => Some([
                said(
                    "Sabine Oduya",
                    "Whatever you are standing on, one of us is holding it up.",
                ),
                said(
                    "Dorian Kessane, Pax Mutual",
                    "A very moving way to describe a strike.",
                ),
            ]),
            Self::Skyward => Some([
                said(
                    "The Lamplighter",
                    "You were told to close your eyes. Did anyone say why?",
                ),
                said(
                    "Senate circular",
                    "A private faith. Citizens may look where they please.",
                ),
            ]),
            Self::Daymark => Some([
                said("Panorama", "Another perfect day, made right here."),
                said(
                    "Tram conductor",
                    "You can set your watch by it. My gran still looked for clouds.",
                ),
            ]),
            Self::Canopy => Some([
                said(
                    "Wellspring Authority",
                    "Clear panels would crack within a season.",
                ),
                said("Skyward pamphlet", "Ask to see the panel they tested."),
            ]),
            Self::Founding => Some([
                said(
                    "School primer",
                    "War and weather ruined the world. The founders shut the gates in time.",
                ),
                said(
                    "Ship’s pilot, the Rim",
                    "I have flown over it for years. I never saw a crater.",
                ),
            ]),
            Self::FoundingDay => Some([
                said(
                    "Senate programme",
                    "We close our eyes to remember the founders.",
                ),
                said(
                    "Foundation Night song",
                    "Mind the step and mind the damp, and don’t look up past the lamps.",
                ),
            ]),
            Self::Evenhand => Some([
                said("Evenhand poster", "A little ahead, whenever you need it."),
                said(
                    "Caisson hardship fund",
                    "We lend for nothing. They still have the longer queue.",
                ),
            ]),
            Self::Undercity => Some([
                said(
                    "Wellspring Authority",
                    "The noises are pipes settling under load.",
                ),
                said(
                    "Sabine Oduya, Caisson Syndicate",
                    "Something breathing. Slower every year.",
                ),
            ]),
            _ => None,
        }
    }

    /// What has to happen before the page exists. `None` for the ones issued on day one.
    pub(super) fn waits_for(self) -> Option<Milestone> {
        match self {
            Self::Expose => Some(Milestone::Expose),
            Self::Inquiry => Some(Milestone::Inquiry),
            Self::Laboratory => Some(Milestone::LaboratoryOpen),
            Self::Returnees => Some(Milestone::Returnees),
            Self::Evenhand => Some(Milestone::LoanOffered),
            _ => None,
        }
    }

    /// A quote that arrives after an event and sits badly with the ones above it.
    pub(super) fn later(self) -> Option<(Milestone, Account)> {
        Some(match self {
            Self::Bureau => (
                Milestone::MissedCall,
                said(
                    "Resident, Charter Steps",
                    "We rang the Bureau. Somebody else came.",
                ),
            ),
            Self::Returnees => (
                Milestone::Baseline,
                said(
                    "Bureau observer",
                    "We took the clocks away. It made no difference.",
                ),
            ),
            Self::Senate => (
                Milestone::Alarm,
                said(
                    "Senate circular",
                    "There is no cause for alarm. Citizens may prefer to stay indoors.",
                ),
            ),
            Self::Amarant => (
                Milestone::VatbornStudied,
                said(
                    "Bureau laboratory",
                    "The grafts had healed long before it got out.",
                ),
            ),
            Self::Pax => (
                Milestone::Inquiry,
                said(
                    "Pax constable",
                    "They told us what the inquiry would find before it opened.",
                ),
            ),
            Self::Panorama => (
                Milestone::Expose,
                said(
                    "Panorama sound engineer",
                    "There was a noise on the recording. We were told to broadcast it without.",
                ),
            ),
            Self::Skyward => (
                Milestone::Returnees,
                said(
                    "Skyward volunteer",
                    "We sat with one who came back. They asked us to make room.",
                ),
            ),
            Self::Daymark => (
                Milestone::Published,
                said(
                    "Panorama, late bulletin",
                    "We are looking into the reports. Dusk will be on time.",
                ),
            ),
            Self::Evenhand => (
                Milestone::LenderProven,
                said(
                    "Evenhand clerk",
                    "I had the desk by the window. I never asked whose coats were on the hooks.",
                ),
            ),
            Self::Undercity => (
                Milestone::RoomRestored,
                said(
                    "Office of Works surveyor",
                    "Pipes do not settle in time with each other.",
                ),
            ),
            _ => return None,
        })
    }

    pub(super) fn faction(self) -> Option<(FactionId, &'static str)> {
        Some(match self {
            Self::Senate => (SENATE, "Speaker Ines Halloran"),
            Self::Wellspring => (POWER_UTILITY, "Director Mara Vale"),
            Self::Reserve => (RESERVE, "Honora Pell"),
            Self::Conservancy => (WATER_MONOPOLY, "Augustin Calder"),
            Self::Amarant => (BIOTECH_HOUSE, "Lio Ferrant"),
            Self::Pax => (PAX, "Dorian Kessane"),
            Self::Panorama => (PANORAMA, "Priya Castellane"),
            Self::Caisson => (CAISSON, "Sabine Oduya"),
            Self::Skyward => (SKYWARD, "The Lamplighter"),
            _ => return None,
        })
    }

    pub(super) fn facts(self, c: &Campaign) -> Vec<(&'static str, String)> {
        if let Some((faction, head)) = self.faction() {
            return vec![
                ("Head", head.into()),
                ("With the Bureau", standing(c.standing(faction))),
            ];
        }
        let heat = |id| {
            let heat = c.heat(DistrictId(id));
            vec![("Heat today", heat.to_string())]
        };
        match self {
            Self::ActionPoints => vec![
                (
                    "Each turn",
                    format!("+{TURN_AP} AP up to {AP_CAP}. Fully trained Veterans get +5 up to 8."),
                ),
                (
                    "One tile",
                    format!(
                        "{} straight, {} diagonal",
                        ap(STRAIGHT_STEP_UNITS),
                        ap(DIAGONAL_STEP_UNITS)
                    ),
                ),
                (
                    "Controls",
                    format!(
                        "{} to work a switch or terminal",
                        ap(INTERACT_AP * UNITS_PER_AP)
                    ),
                ),
                ("Up close", format!("{ATTACK_AP} AP to strike or shove")),
                (
                    "Baton",
                    format!("{SUBDUE_AP} AP for {SUBDUE_DAMAGE} damage that never kills"),
                ),
                (
                    "Restrain",
                    format!("{RESTRAIN_AP} AP, once they are unconscious"),
                ),
                (
                    "Guard",
                    format!(
                        "{} and the rest of the turn, to shoot at the first enemy that moves",
                        ap(ShotMode::Standard.ap_units(CARBINE))
                    ),
                ),
                (
                    "Kneel",
                    format!("{KNEEL_AP} AP, then {} to stand", ap(RISE_UNITS)),
                ),
            ],
            Self::Shooting => vec![
                ("Half cover", format!("−{HALF_COVER}% to hit")),
                ("Full cover", format!("−{FULL_COVER}%")),
                ("Higher ground", format!("+{HEIGHT_BONUS}%")),
                (
                    "Past best range",
                    format!("−{RANGE_PENALTY}% for each extra tile"),
                ),
                ("On Guard", format!("−{REACTION_PENALTY}%")),
                ("While kneeling", format!("+{KNEEL_AIM}%")),
                (
                    "At someone kneeling",
                    format!("−{KNEEL_PENALTY}% from {KNEEL_RANGE} tiles or more"),
                ),
                (
                    "Always",
                    format!("At least {MIN_HIT}% and at most {MAX_HIT}%"),
                ),
            ],
            Self::Bystanders => vec![
                (
                    "Noise",
                    format!(
                        "Gunfire scares people within {GUNFIRE_RADIUS} tiles, a blast within {EXPLOSION_RADIUS}"
                    ),
                ),
                (
                    "Panic",
                    format!("Spreads to others within {PANIC_RADIUS} tiles"),
                ),
                (
                    "Witness",
                    format!("Adds {WITNESS_COVER_UP} to the bill, before scrutiny"),
                ),
                (
                    "Injury",
                    format!("Adds {INJURY_COVER_UP} to the bill and {INJURY} scrutiny"),
                ),
                (
                    "Death",
                    format!("Adds {DEATH_COVER_UP} to the bill and {DEATH} scrutiny"),
                ),
            ],
            Self::Evenhand => {
                let today = match c.loan() {
                    Some(loan) => format!("We owe {}, due day {}", loan.owed, loan.due),
                    None if c.lender_open() => "We owe nothing".into(),
                    None => "Closed to us".into(),
                };
                let mut lines = vec![("Our account", today)];
                if c.lender_open() {
                    lines.extend([
                        (
                            "A loan",
                            format!("{LOAN} funds now, {REPAYMENT} back in {LOAN_DAYS} days"),
                        ),
                        (
                            "Who can ask",
                            format!(
                                "Anyone with less than {SHORT_OF_FUNDS} funds and nothing owing"
                            ),
                        ),
                        (
                            "If it is late",
                            format!(
                                "{LATE_CHARGE} more to pay, and {} standing with the Senate",
                                signed(LATE_STANDING)
                            ),
                        ),
                    ]);
                }
                lines
            }
            Self::Bureau => vec![
                ("Funds today", c.funding().to_string()),
                ("Senate grant", format!("{DAILY_GRANT} a day")),
                ("Wages and rent", format!("{} a week", c.weekly_bill())),
            ],
            Self::Agents => vec![
                (
                    "Bleeding",
                    format!("Dies after {} without help", count(BLEED_OUT_TURNS, "turn")),
                ),
                ("Stabilise", format!("{STABILISE_AP} AP from the next tile")),
                (
                    "Waking",
                    format!("After {}, with {WAKE_HP} HP", count(WAKE_TURNS, "turn")),
                ),
                (
                    "Recovery",
                    format!("Off duty for {}", count(RECOVERY_DAYS, "day")),
                ),
                (
                    "Hiring",
                    format!("{RECRUIT_COST} each, up to {ROSTER_LIMIT} on the books"),
                ),
            ],
            Self::Contracts => Task::ALL
                .into_iter()
                .map(|task| (task.name(), task.brief().into()))
                .collect(),
            Self::Reports => vec![
                ("Suppress", "Pay the whole bill. Nothing gets out".into()),
                (
                    "Selective",
                    format!(
                        "Pay {}%. Heat +{SELECTIVE_HEAT}, and −{SELECTIVE_LOSS} secrecy if there were witnesses",
                        100 / SELECTIVE_DIVISOR
                    ),
                ),
                (
                    "Publish",
                    format!(
                        "Pay nothing. Heat +{PUBLIC_HEAT}, and −{PUBLISH_LOSS} secrecy if there were witnesses"
                    ),
                ),
                (
                    "Fee for a win",
                    format!(
                        "{VICTORY_PAYMENT}, or {} once secrecy falls to {PANIC_LEVEL}",
                        VICTORY_PAYMENT - ALARM_CUT
                    ),
                ),
            ],
            Self::Standing => vec![
                (
                    "Win or lose",
                    format!(
                        "{} for a win, {} for a loss",
                        signed(VICTORY_STANDING),
                        signed(DEFEAT_STANDING)
                    ),
                ),
                (
                    "Missed call",
                    format!(
                        "{} after {}",
                        signed(IGNORED_STANDING),
                        count(c.case_days(), "day")
                    ),
                ),
                (
                    "Damage",
                    format!(
                        "−1 for every {REQUESTED_TOLERANCE} of damage as a guest, every {UNINVITED_TOLERANCE} if uninvited"
                    ),
                ),
                (
                    "Invited",
                    format!("Always at {} or better", signed(FRIENDLY)),
                ),
                (
                    "Friends",
                    format!(
                        "At {} or better: {FRIEND_DISCOUNT}% off gear and rent, and an offer of their own",
                        signed(FRIENDLY)
                    ),
                ),
                (
                    "Allies",
                    format!(
                        "From {}, when they ask for something: {ALLY_DISCOUNT}% off, one favour at a time, and their rivals stay at {} or below",
                        signed(ALLIED),
                        signed(RIVAL_LIMIT)
                    ),
                ),
                (
                    "Limit",
                    format!(
                        "Never above {} or below {}",
                        signed(STANDING_LIMIT),
                        signed(-STANDING_LIMIT)
                    ),
                ),
                (
                    "Uninvited",
                    format!("Always at {} or worse", signed(HOSTILE)),
                ),
            ],
            Self::Heat => vec![
                (
                    "Heat",
                    format!(
                        "Falls by {DECAY_PER_DAY} a day. At {EXPOSE_AT} an exposé costs us {EXPOSE_FUNDING_CUT}. At {INQUIRY_AT} the district closes for {}",
                        count(INQUIRY_DAYS, "day")
                    ),
                ),
                ("Secrecy", format!("{} of {MAX_LEVEL} today", c.secrecy())),
                (
                    "Spread",
                    format!(
                        "+{IGNORED_SPREAD} for a missed call, +{DEFEAT_SPREAD} for a loss. A win takes off {} for Containment and {} for Investigation",
                        CONTAINMENT_REDUCTION + c.revelation_relief(),
                        INVESTIGATION_REDUCTION + c.revelation_relief()
                    ),
                ),
            ],
            Self::Expose => vec![
                ("Runs at", format!("Heat {EXPOSE_AT} in one district")),
                ("Usual cost", format!("{EXPOSE_FUNDING_CUT} funds")),
            ],
            Self::Inquiry => vec![
                ("Opens at", format!("Heat {INQUIRY_AT} in one district")),
                (
                    "District closed",
                    format!("For {}", count(INQUIRY_DAYS, "day")),
                ),
            ],
            Self::Laboratory => vec![
                (
                    "One study",
                    format!(
                        "{STUDY_COST} funds and at least {}",
                        count(STUDY_DAYS, "day")
                    ),
                ),
                (
                    "Risk",
                    format!("+{} spread where the sample came from", c.study_spread()),
                ),
            ],
            Self::Returnees => vec![
                ("Time", "06:42".into()),
                (
                    "Assessment",
                    match c.assessment() {
                        Research::Missing | Research::Recovered(_) => "Not started".into(),
                        Research::Studying { ready_day, .. } => format!("Due on day {ready_day}"),
                        Research::Complete(_) => "It happens again. Cause unknown".into(),
                    },
                ),
            ],
            Self::Hub => heat(0),
            Self::Reservoir => heat(1),
            Self::Terrace => heat(2),
            Self::Market => heat(3),
            _ => Vec::new(),
        }
    }
}
