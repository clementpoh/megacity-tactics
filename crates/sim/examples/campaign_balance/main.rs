//! Deterministic campaign comparison. One CSV row per seed and policy.
#[path = "../support/defence.rs"]
mod defence;
mod orders;
mod senate;
use sim::{
    battle::{Outcome, Side, withdrawal::Fate},
    city::{Campaign, CityEvent, Goal, Pacing, Payment, prototype_districts},
    crews::Crew,
    disclosure::{Filing, Route, Support},
    equipment::{Armour, Backpack, Item},
    headquarters::{Order, Room, RoomStatus},
    heat::DistrictId,
    issue::Signature,
    projects::Project,
    prototype_map::WATER_MONOPOLY,
    results::Disclosure,
    sites::Building,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    Passive,
    Aggressive,
    LoudPublish,
    Discreet,
    Transparent,
    Political,
    Selective,
    Cash,
    Confidential,
    Routed(Route),
    RoutedCash,
    RoutedConfidential,
}
impl Policy {
    fn district(self, city: &Campaign) -> Option<DistrictId> {
        if self == Self::Passive {
            return None;
        }
        city.districts()
            .iter()
            // A raid can bring an inquiry to a district that still has a case.
            .filter(|d| city.closed_for(d.id).is_none())
            .filter_map(|d| {
                let i = city.incident(d.id)?;
                let host = i.location.building().owner(d.owner);
                Some((
                    self == Self::Political && host != WATER_MONOPOLY,
                    i.days_left,
                    d.id,
                ))
            })
            .min()
            .map(|(_, _, id)| id)
    }
    fn disclosure(
        self,
        city: &Campaign,
        report: &sim::results::MissionReport,
    ) -> Result<Filing, String> {
        use Disclosure::*;
        if report.cover_up_cost == 0 {
            return Ok(Suppress.into());
        }
        let witnessed = report.has_testimony();
        let routed = |r: Route| {
            if witnessed {
                Filing::Testimony(r)
            } else {
                r.disclosure().into()
            }
        };
        match self {
            Self::LoudPublish => Ok(routed(Route::Publish)),
            Self::Routed(route) => Ok(routed(route)),
            Self::Transparent => Ok(Publish.into()),
            Self::Political | Self::Selective => Ok(Selective.into()),
            Self::Cash | Self::Confidential | Self::RoutedCash | Self::RoutedConfidential => {
                let protected = matches!(self, Self::Confidential | Self::RoutedConfidential);
                let routes = Route::ALL.map(routed);
                let standard = [Suppress, Selective, Publish].map(Filing::Account);
                let choices: &[Filing] =
                    if witnessed && matches!(self, Self::RoutedCash | Self::RoutedConfidential) {
                        &routes
                    } else {
                        &standard
                    };
                let mut best = None;
                for &choice in choices {
                    let mut next = city.clone();
                    next.debrief_with(report, choice)
                        .map_err(|e| format!("{e:?}"))?;
                    let safe = !protected || next.secrecy() > sim::pressure::PANIC_LEVEL;
                    let score = (safe, if safe { 0 } else { next.secrecy() }, next.funding());
                    if best.is_none_or(|(high, _)| score > high) {
                        best = Some((score, choice));
                    }
                }
                Ok(best.map_or(Suppress.into(), |(_, choice)| choice))
            }
            _ => Ok(Suppress.into()),
        }
    }
}

// Change one decision at a time, keeping the same policies across variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Team,
    FirstOut,
    SkipFourth,
    PreCover,
    PreTeams,
    PreEscape,
    PreGuns,
    PreUnrest,
    PreLoadouts,
    PreIssue,
    PreSpread,
    PreCollapse,
    PreSpills,
    PreGoods,
    /// Rules from before the Old Garrison brought a charge.
    PreBreach,
    PreBorer,
    PreHusk,
    PreMurmuration,
    /// Patrols from day 14 leave their employer's own item at home.
    PreSignature,
    Research,
    /// Every patrol comes from this group, so two groups can be compared.
    Hired(Crew),
    /// `Research`, with professionals hired and rooms leased.
    Bureau,
    /// Research, and sell every finding the day it is filed.
    Sharing,
    /// Restore the whole office first, then spend like `Bureau`. Hold a prisoner in the cells
    /// whenever there is room, though nobody comes for them.
    Captives,
    /// `Captives`, with raids on the office. Every other variant leaves them out.
    Raids,
    /// The same, but license whatever the Bureau invented.
    Licensing,
    /// Raid for gear whenever anyone can be raided, and answer cases on the other days.
    RaidGear,
    /// The same, for papers.
    RaidPapers,
    /// Raid for gear once a week.
    RaidWeekly,
    /// Two agents wear the field medical packs the Bureau starts with.
    Packs,
    /// Take every loan that Evenhand offers.
    Loans,
    /// Every patrol belongs to the Old Garrison without its charge, so it fights in the
    /// ordinary way. The yardstick for each group.
    Ordinary,
}

impl Variant {
    fn raids(self, day: u32) -> Option<Goal> {
        match self {
            Self::RaidWeekly if day.is_multiple_of(7) => Some(Goal::Gear),
            Self::RaidGear => Some(Goal::Gear),
            Self::RaidPapers => Some(Goal::Evidence),
            _ => None,
        }
    }
}

impl Variant {
    /// Rules from before enemies took cover and carried pistols.
    fn pre_guns(self) -> bool {
        matches!(
            self,
            Self::PreGuns | Self::PreEscape | Self::PreCover | Self::PreTeams
        )
    }

    /// Whether it hires people and leases rooms.
    fn staffed(self) -> bool {
        matches!(self, Self::Bureau | Self::Captives | Self::Raids)
    }

    /// Rules from before agents chose their equipment.
    fn pre_loadouts(self) -> bool {
        self.pre_guns() || matches!(self, Self::PreUnrest | Self::PreLoadouts)
    }

    /// Rules from before employers equipped their patrols. Nobody dropped gear then either.
    fn pre_issue(self) -> bool {
        self.pre_loadouts() || self == Self::PreIssue
    }

    /// Rules from before the squad started in pairs by turn order.
    fn pre_spread(self) -> bool {
        self.pre_issue() || self == Self::PreSpread
    }

    /// Rules from before raised floors fell and furniture and glass broke easily.
    fn pre_collapse(self) -> bool {
        self.pre_spread() || self == Self::PreCollapse
    }

    /// Rules from before oil, gas leaks and sprinklers.
    fn pre_spills(self) -> bool {
        self.pre_collapse() || self == Self::PreSpills
    }

    /// Rules from before the Ferrymen came for a crate.
    fn pre_goods(self) -> bool {
        self.pre_spills() || self == Self::PreGoods
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Metrics {
    extracted: u32,
    secured: u32,
    left: u32,
    found: u32,
    returned: u32,
    patient_deaths: u32,
    pax_sent: u32,
    pax_present: u32,
    listed: u32,
    fulfilled: u32,
    pax_listed: u32,
    pax_fulfilled: u32,
    skipped: u32,
    witness_filings: u32,
    lead_heat: i64,
    witness_credit: i64,
    senate_cover: i64,
    stipends: i64,
    loans: u32,
    missed: u32,
    /// The day the lender was tied to the Tallymen, or 0.
    proven: u32,
    construction: i64,
    research: i64,
    /// Signing fees, deposits, wages and rent.
    upkeep: i64,
    evictions: u32,
    traded: i64,
    resold: u32,
    projects: u32,
    raids: u32,
    raids_held: u32,
    staff_killed: u32,
    rooms_wrecked: u32,
    conflicts: u32,
    alarm_wins: u32,
    peak_spread: u8,
    payments: i64,
    aid: u32,
    suppressed: i64,
    claims: i64,
    cuts: i64,
    stalled_by_task: [u32; sim::objectives::Task::ALL.len()],
    recruits: u32,
    wounded: u32,
    grounded: u32,
    wins: u32,
    losses: u32,
    stalls: u32,
    ignored: u32,
    inquiries: u32,
    exposes: u32,
    rooms: u32,
    finished: u32,
    debt_days: u32,
    peak_heat: u32,
    damage: u64,
    witnesses: u64,
    civilians_dead: u32,
    civilians_hurt: u32,
    crates: u32,
    crates_kept: u32,
    /// Missions with an Old Garrison charge, and those where it broke something that
    /// belongs to somebody. The ones on unowned scenery are not counted.
    charges: u32,
    charges_blown: u32,
    borers: u32,
    borer_losses: u32,
    borer_damage: u64,
    borer_dead: u32,
    husks: u32,
    husk_losses: u32,
    husk_damage: u64,
    husk_dead: u32,
    flocks: u32,
    flock_losses: u32,
    flock_damage: u64,
    flock_dead: u32,
    /// Missions from the day patrols bring an item, and how many were lost.
    late: u32,
    late_losses: u32,
    /// The same for those where each item was there, in the order of `Signature::ALL`.
    items: [u32; Signature::ALL.len()],
    item_losses: [u32; Signature::ALL.len()],
    evacuated: u32,
    forays: u32,
    forays_won: u32,
    foray_heat: u64,
}

impl Metrics {
    fn record_field(
        &mut self,
        report: &sim::results::MissionReport,
        pax: bool,
    ) -> Result<(), String> {
        let field = report
            .field
            .as_ref()
            .ok_or("missing campaign withdrawal report")?;
        for (_, fate) in &field.agents {
            match fate {
                Fate::Extracted => self.extracted += 1,
                Fate::Recovered => self.secured += 1,
                Fate::Missing => self.left += 1,
                Fate::Dead => {}
            }
        }
        if let Some((_, fate)) = field.survivor {
            self.found += 1;
            match fate {
                Fate::Extracted | Fate::Recovered => self.returned += 1,
                Fate::Dead => self.patient_deaths += 1,
                Fate::Missing => {}
            }
        }
        self.pax_present += u32::from(pax);
        if let Some(contract) = report.protection {
            self.listed += 1;
            self.fulfilled += u32::from(contract.fulfilled);
            self.pax_listed += u32::from(pax);
            self.pax_fulfilled += u32::from(pax && contract.fulfilled);
        }
        self.witness_filings += u32::from(report.has_testimony());
        Ok(())
    }

    fn hire_cost(&self) -> i64 {
        i64::from(self.recruits - self.aid) * i64::from(sim::soldiers::RECRUIT_COST)
    }
}

/// What a player who wants armour first would order.
const RESEARCH_ORDER: [Project; 12] = [
    Project::Composites,
    Project::WindowAutopsy,
    Project::SiltSample,
    Project::PlateGraft,
    Project::PlatePattern,
    Project::BulwarkPlate,
    Project::SealedSuit,
    Project::Training,
    Project::Signals,
    Project::LinkedSights,
    Project::GunPattern,
    Project::QuietRounds,
];

/// Start all the work the Bureau can afford and still hire a replacement, then issue the
/// best armour that does not slow anyone down. Returns what it cost.
fn study_and_equip(city: &mut Campaign) -> Result<i64, String> {
    let mut cost = 0;
    for project in RESEARCH_ORDER {
        let price = city.project_cost(project);
        if city.can_research(project).is_ok()
            && city.funding() - price >= sim::soldiers::RECRUIT_COST
        {
            city.research(project).map_err(|e| format!("{e:?}"))?;
            cost += i64::from(price);
        }
    }
    let agents: Vec<_> = city
        .roster()
        .members()
        .iter()
        .map(|m| m.soldier.id)
        .collect();
    for id in agents {
        let best = [Armour::BulwarkPlate, Armour::SealedSuit, Armour::Composite];
        // The stores refuse what they do not have, and the agent keeps the vest.
        best.into_iter()
            .any(|a| city.equip(id, Item::Armour(a)).is_ok());
    }
    Ok(cost)
}

/// Sign one of each profession and lease the workshop and the clinic, once each is
/// affordable with a replacement agent's price to spare. Returns what it cost.
fn expand(city: &mut Campaign) -> Result<i64, String> {
    use sim::{outposts::Outpost, staff::Profession};
    let mut cost = 0;
    let spare = |city: &Campaign, price| city.funding() - price >= sim::soldiers::RECRUIT_COST;
    for outpost in [Outpost::Workshop, Outpost::Clinic] {
        let deposit = city.deposit(outpost);
        if city.can_lease(outpost).is_ok() && spare(city, deposit) {
            city.lease(outpost).map_err(|e| format!("{e:?}"))?;
            cost += i64::from(deposit);
        }
    }
    for profession in Profession::ALL {
        if city.employed(profession) == 0
            && city.can_employ(profession).is_ok()
            && spare(city, profession.fee())
        {
            city.employ(profession).map_err(|e| format!("{e:?}"))?;
            cost += i64::from(profession.fee());
        }
    }
    Ok(cost)
}

/// Trade every finding for funds or a licence, to whoever likes the Bureau best. Returns what
/// it earned at once.
fn sell_findings(city: &mut Campaign, license: bool) -> Result<i64, String> {
    let mut earned = 0;
    for finding in city.findings().collect::<Vec<_>>() {
        let takers = city.takers(finding).into_iter();
        let Some(buyer) = takers.max_by_key(|&f| city.standing(f)) else {
            continue;
        };
        if !city.traded(finding) {
            let payment = if license && finding.fee().is_some() {
                Payment::Licence
            } else {
                earned += i64::from(finding.price());
                Payment::Funds
            };
            city.share(finding, buyer, payment)
                .map_err(|e| format!("{e:?}"))?;
        }
    }
    Ok(earned)
}

/// Where the squad goes today.
#[derive(Clone, Copy)]
enum Call {
    Case(DistrictId),
    Raid(Building, Goal),
}

/// The building of whoever likes the Bureau least. The day picks among them, so that a
/// faction is not always met at one address.
fn target(city: &Campaign, goal: Goal) -> Option<Building> {
    let owner = |b: Building| city.district(b.district()).map(|d| b.owner(d.owner));
    let open: Vec<_> = Building::all()
        .filter(|&b| city.can_raid(b, goal).is_ok())
        .filter_map(|b| Some((city.standing(owner(b)?), owner(b)?, b)))
        .collect();
    let (_, foe) = open.iter().map(|&(s, f, _)| (s, f)).min()?;
    let homes: Vec<_> = open.iter().filter(|o| o.1 == foe).map(|o| o.2).collect();
    let pick = city.day().wrapping_mul(7) % homes.len() as u64;
    homes.get(pick as usize).copied()
}

const PRISONER: sim::battle::Captive = sim::battle::Captive {
    unit: sim::turn::UnitId(10),
    kind: sim::battle::UnitKind::Standard,
    large: false,
};

/// The item that somebody on the patrol really has, which a small patrol may have left out.
fn brought(plan: &sim::city::MissionPlan, start: &sim::replay::SimState) -> Option<Signature> {
    let item = plan.issue?.signature?;
    let mut patrol = start.battle()?.units().filter(|u| u.side() == Side::Enemy);
    patrol
        .any(|u| match item {
            Signature::Shotgun => u.weapon() == item.gun(),
            Signature::Hammer => u.has_hammer(),
            Signature::Tonic => u.holds(sim::equipment::Belt::Tonic),
        })
        .then_some(item)
}

/// Defend the office with whoever is fit, or stand aside. Standing aside takes no time.
fn answer_raid(city: &mut Campaign, m: &mut Metrics) -> Result<Option<Vec<CityEvent>>, String> {
    m.raids += 1;
    let mut attempt = city.clone();
    if city.roster().lineup(city.day()).is_some() {
        let door = sim::sites::Location::OFFICE.building().district();
        let plan = attempt.launch(door).map_err(|e| format!("{e:?}"))?;
        let mut state = attempt.start_operation(plan);
        defence::play(&mut state, defence::Policy::Hold, |_| {});
        let report = sim::results::mission_report(&state, plan.context);
        if report.outcome.is_some() {
            let events = attempt
                .debrief_with(&report, Disclosure::Suppress)
                .map_err(|e| format!("{e:?}"))?;
            m.raids_held += u32::from(
                events
                    .iter()
                    .any(|e| matches!(e, CityEvent::RaidOver { taken: false, .. })),
            );
            *city = attempt;
            return Ok(Some(events));
        }
    }
    city.stand_aside().map_err(|e| format!("{e:?}"))?;
    Ok(None)
}

fn trial(
    seed: u64,
    days: u32,
    policy: Policy,
    pacing: Pacing,
    variant: Variant,
) -> Result<(Campaign, Metrics), String> {
    simulate(seed, days, policy, pacing, variant, |_, _, _, policy| {
        policy
    })
}

fn simulate(
    seed: u64,
    days: u32,
    mut policy: Policy,
    pacing: Pacing,
    variant: Variant,
    mut after_day: impl FnMut(u32, &Campaign, &Metrics, Policy) -> Policy,
) -> Result<(Campaign, Metrics), String> {
    let (mut city, _) = Campaign::with_pacing(prototype_districts(), seed, pacing);
    if variant == Variant::PreEscape {
        city.preserve_escape_from(u64::from(days) + 2);
    } else if variant == Variant::PreCover {
        city.preserve_pre_contract_days(u64::from(days));
    } else if variant == Variant::PreTeams {
        city.preserve_pre_team_days(u64::from(days));
    }
    if variant != Variant::Raids {
        city.preserve_raids_from(u64::from(days) + 2);
        city.preserve_tips_from(u64::from(days) + 2);
    }
    let mut m = Metrics::default();
    for day in 1..=days {
        if variant == Variant::Loans && policy != Policy::Passive && city.borrow().is_ok() {
            m.loans += 1;
            m.traded += i64::from(sim::city::LOAN);
        }
        while city.raid_today().is_none()
            && policy != Policy::Passive
            && city.roster().members().len() < sim::soldiers::STARTING_AGENTS
            && (city.funding() >= sim::soldiers::RECRUIT_COST || city.aid_available())
        {
            m.aid += u32::from(city.aid_available());
            city.recruit().map_err(|e| format!("{e:?}"))?;
            m.recruits += 1;
        }
        if city.headquarters().project().is_none()
            && let Some(room) = [
                Room::Workshop,
                Room::Quarters,
                Room::Laboratory,
                Room::Containment,
            ]
            .into_iter()
            .find(|&r| {
                let status = city.headquarters().status(r, city.day());
                matches!(status, RoomStatus::Available | RoomStatus::Wrecked)
            })
            && let price = city.headquarters().price(Order::Restore(room))
            && city.raid_today().is_none()
            && city.funding() >= price
        {
            city.restore(room).map_err(|e| format!("{e:?}"))?;
            m.construction += i64::from(price);
        }
        // The cells come before anything else that costs money.
        let saving = matches!(variant, Variant::Captives | Variant::Raids)
            && Room::ALL.into_iter().any(|r| {
                let status = city.headquarters().status(r, city.day());
                !matches!(status, RoomStatus::Open | RoomStatus::Wrecked)
            });
        if variant.staffed() && !saving {
            m.upkeep += expand(&mut city)?;
        }
        let studies = matches!(
            variant,
            Variant::Research | Variant::Sharing | Variant::Licensing
        );
        if (variant.staffed() && !saving) || studies {
            m.research += study_and_equip(&mut city)?;
        }
        if variant == Variant::Packs {
            let members = city.roster().members().iter();
            let ids: Vec<_> = members.map(|m| m.soldier.id).collect();
            for id in ids {
                // The stores refuse once both are out, and the rest go without.
                let _ = city.equip(id, Item::Backpack(Backpack::MedicalPack));
            }
        }
        if matches!(variant, Variant::Sharing | Variant::Licensing) {
            m.traded += sell_findings(&mut city, variant == Variant::Licensing)?;
        }
        if city
            .districts()
            .iter()
            .filter_map(|d| city.incident(d.id))
            .filter(|case| case.days_left == 1)
            .count()
            > 1
        {
            m.conflicts += 1;
        }
        let mut settled = None;
        if city.raid_today().is_some() {
            settled = answer_raid(&mut city, &mut m)?;
        }
        if settled.is_some() {
            // The raid was the day's work.
        } else if city.roster().lineup(city.day()).is_none() {
            m.grounded += 1
        } else if variant == Variant::SkipFourth && day % 4 == 0 && policy.district(&city).is_some()
        {
            m.skipped += 1;
        } else if let Some(call) = variant
            .raids(day)
            .filter(|_| policy != Policy::Passive)
            .and_then(|goal| Some(Call::Raid(target(&city, goal)?, goal)))
            .or_else(|| policy.district(&city).map(Call::Case))
        {
            let mut attempt = city.clone();
            let ids: Vec<_> = attempt
                .roster()
                .lineup(attempt.day())
                .into_iter()
                .flat_map(sim::soldiers::Lineup::members)
                .map(|s| s.id)
                .collect();
            let plan = match call {
                Call::Raid(site, goal) => attempt.raid(site, goal, &ids),
                Call::Case(d) if variant.pre_loadouts() => attempt.launch_pre_loadouts(d, &ids),
                Call::Case(d) => attempt.launch(d),
            }
            .map_err(|e| format!("{e:?}"))?;
            let plan = if variant.pre_issue() {
                attempt
                    .play_without(sim::city::Rule::Issue)
                    .map_err(|e| format!("{e:?}"))?;
                attempt
                    .play_without(sim::city::Rule::Salvage)
                    .map_err(|e| format!("{e:?}"))?
            } else {
                plan
            };
            let plan = if variant.pre_spread() {
                attempt
                    .play_without(sim::city::Rule::Spread)
                    .map_err(|e| format!("{e:?}"))?
            } else {
                plan
            };
            let plan = match variant {
                Variant::Hired(crew) => sim::city::MissionPlan {
                    crew: plan.crew.map(|_| crew),
                    goods: plan.crew.is_some() && plan.raid.is_none() && crew.fetches_goods(),
                    breach: plan.crew.is_some() && plan.raid.is_none() && crew.breaches_walls(),
                    ..plan
                },
                Variant::Ordinary => sim::city::MissionPlan {
                    crew: plan.crew.map(|_| Crew::OldGarrison),
                    goods: false,
                    breach: false,
                    ..plan
                },
                Variant::PreBreach => sim::city::MissionPlan {
                    breach: false,
                    ..plan
                },
                Variant::PreBorer => sim::city::MissionPlan {
                    borer: false,
                    ..plan
                },
                Variant::PreHusk => sim::city::MissionPlan {
                    husk: false,
                    ..plan
                },
                Variant::PreMurmuration => sim::city::MissionPlan {
                    murmuration: false,
                    ..plan
                },
                Variant::PreSignature => sim::city::MissionPlan {
                    issue: plan.issue.map(|i| sim::issue::Issue {
                        signature: None,
                        ..i
                    }),
                    ..plan
                },
                _ if variant.pre_goods() => sim::city::MissionPlan {
                    goods: false,
                    breach: false,
                    ..plan
                },
                _ => plan,
            };
            let start = attempt.start_operation(plan);
            let start = match variant {
                Variant::PreGuns | Variant::PreEscape | Variant::PreCover | Variant::PreTeams => {
                    start
                        .without_cover_seeking()
                        .without_unrest()
                        .without_exit_queues()
                        .without_lighter_blows()
                }
                Variant::PreUnrest => start
                    .without_unrest()
                    .without_exit_queues()
                    .without_lighter_blows(),
                Variant::Team
                | Variant::FirstOut
                | Variant::SkipFourth
                | Variant::Research
                | Variant::Hired(_)
                | Variant::Bureau
                | Variant::Captives
                | Variant::Raids
                | Variant::Sharing
                | Variant::Licensing
                | Variant::RaidGear
                | Variant::RaidPapers
                | Variant::RaidWeekly
                | Variant::Packs
                | Variant::Loans
                | Variant::PreIssue
                | Variant::PreSpread
                | Variant::PreCollapse
                | Variant::PreSpills
                | Variant::PreGoods
                | Variant::PreBreach
                | Variant::PreBorer
                | Variant::PreHusk
                | Variant::PreMurmuration
                | Variant::PreSignature
                | Variant::Ordinary
                | Variant::PreLoadouts => start,
            };
            let start = if variant.pre_collapse() {
                start.without_collapse()
            } else {
                start
            };
            let start = if variant.pre_spills() {
                start.without_spills()
            } else {
                start
            };
            let brought = brought(&plan, &start);
            if let Some((mut report, _)) = orders::run(
                plan,
                start,
                orders::Strategy {
                    loud: matches!(policy, Policy::Aggressive | Policy::LoudPublish),
                    first_out: variant == Variant::FirstOut,
                    continuous: false,
                    capture: false,
                },
                format_args!("policy={policy:?} day={day} pacing={pacing:?} variant={variant:?}"),
            )? {
                m.record_field(&report, plan.team == Some(sim::sites::PAX))?;
                if report.outcome == Some(Outcome::SquadWon) {
                    m.alarm_wins += u32::from(city.secrecy() <= sim::pressure::PANIC_LEVEL);
                    m.wins += 1;
                    let (used, places) = attempt.containment();
                    if matches!(variant, Variant::Captives | Variant::Raids) && used < places {
                        // The script never restrains anyone.
                        report.captives.push(PRISONER);
                    }
                } else {
                    m.losses += 1
                }
                if matches!(call, Call::Raid(..)) {
                    m.forays += 1;
                    m.forays_won += u32::from(report.outcome == Some(Outcome::SquadWon));
                    m.foray_heat += u64::from(report.heat_added);
                }
                m.wounded += report.soldiers.iter().filter(|r| r.wounded()).count() as u32;
                m.damage += report
                    .collateral
                    .values()
                    .copied()
                    .map(u64::from)
                    .sum::<u64>();
                m.civilians_dead += report.civilians_dead;
                m.civilians_hurt += report.civilians_hurt;
                m.crates += u32::from(plan.goods);
                m.crates_kept += u32::from(report.goods);
                m.charges += u32::from(plan.breach);
                if plan.borer {
                    m.borers += 1;
                    m.borer_losses += u32::from(report.outcome != Some(Outcome::SquadWon));
                    m.borer_damage += (report.collateral.values().copied())
                        .map(u64::from)
                        .sum::<u64>();
                    m.borer_dead += report
                        .soldiers
                        .iter()
                        .filter(|r| r.after().is_none())
                        .count() as u32;
                }
                if plan.husk {
                    m.husks += 1;
                    m.husk_losses += u32::from(report.outcome != Some(Outcome::SquadWon));
                    m.husk_damage += (report.collateral.values().copied())
                        .map(u64::from)
                        .sum::<u64>();
                    m.husk_dead += report
                        .soldiers
                        .iter()
                        .filter(|r| r.after().is_none())
                        .count() as u32;
                }
                if plan.murmuration {
                    m.flocks += 1;
                    m.flock_losses += u32::from(report.outcome != Some(Outcome::SquadWon));
                    m.flock_damage += (report.collateral.values().copied())
                        .map(u64::from)
                        .sum::<u64>();
                    m.flock_dead += report
                        .soldiers
                        .iter()
                        .filter(|r| r.after().is_none())
                        .count() as u32;
                }
                if u64::from(day) >= sim::issue::FULL_DAY {
                    let lost = u32::from(report.outcome != Some(Outcome::SquadWon));
                    m.late += 1;
                    m.late_losses += lost;
                    for (i, item) in Signature::ALL.into_iter().enumerate() {
                        let there = u32::from(brought == Some(item));
                        m.items[i] += there;
                        m.item_losses[i] += there * lost;
                    }
                }
                m.charges_blown += u32::from(plan.breach && !report.sabotage.is_empty());
                m.evacuated += report.evacuated;
                m.witnesses += u64::from(report.public_witnesses + report.press_witnesses)
                    + report
                        .faction_witnesses
                        .values()
                        .copied()
                        .map(u64::from)
                        .sum::<u64>();
                let filing = policy.disclosure(&attempt, &report)?;
                settled = Some(
                    attempt
                        .debrief_with(&report, filing)
                        .map_err(|e| format!("{e:?}"))?,
                );
                city = attempt;
            } else {
                m.stalled_by_task[plan.task as usize] += 1;
                m.stalls += 1
            }
        }
        let events = match settled {
            Some(events) => events,
            None => city.wait().map_err(|e| format!("{e:?}"))?,
        };
        for e in events {
            match e {
                CityEvent::TeamSent(order) if order.faction == sim::sites::PAX => m.pax_sent += 1,
                CityEvent::IncidentIgnored { .. } => m.ignored += 1,
                CityEvent::InquiryOpened { .. } => m.inquiries += 1,
                CityEvent::Expose { funding_cut, .. } => {
                    m.exposes += 1;
                    m.cuts += i64::from(funding_cut)
                }
                CityEvent::Testimony { route, .. } => m.stipends += i64::from(route.stipend()),
                CityEvent::SupportSettled { support, saved } => {
                    let total = match support {
                        Support::PaxLead => &mut m.lead_heat,
                        Support::SourceProtection => &mut m.witness_credit,
                        Support::SenateCover => &mut m.senate_cover,
                    };
                    *total += i64::from(saved);
                }
                CityEvent::MissionDebriefed {
                    cover_up_paid,
                    compensation,
                    payment,
                    ..
                } => {
                    m.payments += i64::from(payment);
                    m.suppressed += i64::from(cover_up_paid);
                    m.claims += i64::from(compensation)
                }
                CityEvent::RoomOpened(_) => {
                    m.rooms += 1;
                    if m.rooms as usize == Room::ALL.len() {
                        m.finished = day
                    }
                }
                CityEvent::ResearchFiled(_) => m.projects += 1,
                CityEvent::Payday { wages, rent, .. } => m.upkeep += i64::from(wages + rent),
                CityEvent::Evicted { .. } => m.evictions += 1,
                CityEvent::StaffKilled(_) => m.staff_killed += 1,
                CityEvent::RoomWrecked(_) => m.rooms_wrecked += 1,
                CityEvent::FindingSoldOn { .. } => m.resold += 1,
                CityEvent::LicencePaid { amount, .. } => m.traded += i64::from(amount),
                CityEvent::LoanRepaid { amount } => m.traded -= i64::from(amount),
                CityEvent::GoodsSold(amount) => m.traded += i64::from(amount),
                CityEvent::LoanMissed { .. } => m.missed += 1,
                CityEvent::LenderProven => m.proven = day,
                _ => {}
            }
        }
        m.debt_days += u32::from(city.funding() < 0);
        for d in city.districts() {
            m.peak_spread = m.peak_spread.max(city.conditions(d.id).spread);
            m.peak_heat = m.peak_heat.max(city.heat(d.id))
        }
        policy = after_day(day, &city, &m, policy);
    }
    let expected = i64::from(sim::city::START_FUNDING)
        + i64::from(days) * i64::from(sim::city::DAILY_GRANT)
        + m.payments
        - m.suppressed
        - m.claims
        - m.cuts
        - m.hire_cost()
        - m.construction
        - m.research
        - m.upkeep
        + m.traded;
    if i64::from(city.funding()) != expected || city.day() != u64::from(days) + 1 {
        return Err(format!(
            "unbalanced campaign: {seed} {policy:?} {variant:?}"
        ));
    }
    Ok((city, m))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().map(String::as_str) == Some("senate") {
        return senate::run(args.skip(1));
    }
    let usage = "usage: campaign_balance [positive seed count] [positive days] [first seed] [original|overlap|current] [team|first-out|skip-fourth|pre-cover|pre-teams|pre-escape|pre-guns|pre-unrest|pre-loadouts|pre-issue|pre-spread|pre-collapse|pre-spills|pre-goods|research|sharing|licensing|bureau|captives|raids|raid-gear|raid-papers|raid-weekly|loans|ordinary|pre-breach|pre-borer|pre-husk|pre-murmuration|pre-signature|a group such as quiet-hours] [filings|recipients]";
    let count = args
        .next()
        .map_or(Ok(100), |s| s.parse::<u64>())
        .map_err(|_| usage)?;
    let days = args
        .next()
        .map_or(Ok(25), |s| s.parse::<u32>())
        .map_err(|_| usage)?;
    let start = args
        .next()
        .map_or(Ok(1), |s| s.parse::<u64>())
        .map_err(|_| usage)?;
    let cohort = args.next().unwrap_or_else(|| "current".into());
    let pacing = match cohort.as_str() {
        "original" => Pacing::Original,
        "overlap" => Pacing::OverlapOnly,
        "current" => Pacing::CurrentFrom(1),
        _ => return Err(usage.into()),
    };
    let label = args.next().unwrap_or_else(|| "team".into());
    let variant = match label.as_str() {
        "team" => Variant::Team,
        "first-out" => Variant::FirstOut,
        "skip-fourth" => Variant::SkipFourth,
        "pre-cover" => Variant::PreCover,
        "pre-teams" => Variant::PreTeams,
        "pre-escape" => Variant::PreEscape,
        "pre-guns" => Variant::PreGuns,
        "pre-unrest" => Variant::PreUnrest,
        "pre-loadouts" => Variant::PreLoadouts,
        "pre-issue" => Variant::PreIssue,
        "pre-spread" => Variant::PreSpread,
        "pre-collapse" => Variant::PreCollapse,
        "pre-spills" => Variant::PreSpills,
        "pre-goods" => Variant::PreGoods,
        "research" => Variant::Research,
        "bureau" => Variant::Bureau,
        "captives" => Variant::Captives,
        "raids" => Variant::Raids,
        "sharing" => Variant::Sharing,
        "licensing" => Variant::Licensing,
        "raid-gear" => Variant::RaidGear,
        "raid-papers" => Variant::RaidPapers,
        "raid-weekly" => Variant::RaidWeekly,
        "packs" => Variant::Packs,
        "loans" => Variant::Loans,
        "ordinary" => Variant::Ordinary,
        "pre-breach" => Variant::PreBreach,
        "pre-borer" => Variant::PreBorer,
        "pre-husk" => Variant::PreHusk,
        "pre-murmuration" => Variant::PreMurmuration,
        "pre-signature" => Variant::PreSignature,
        key => Variant::Hired(Crew::from_key(key).ok_or(usage)?),
    };
    let policies: &[Policy] = match args.next().as_deref() {
        None => &[
            Policy::Passive,
            Policy::Aggressive,
            Policy::Discreet,
            Policy::Transparent,
            Policy::Political,
        ],
        Some("filings") => &[
            Policy::Discreet,
            Policy::Selective,
            Policy::Transparent,
            Policy::Cash,
            Policy::Confidential,
        ],
        Some("recipients") => &[
            Policy::Routed(Route::Suppress),
            Policy::Routed(Route::Pax),
            Policy::Routed(Route::Panorama),
            Policy::Routed(Route::Senate),
            Policy::Routed(Route::Publish),
            Policy::RoutedCash,
            Policy::RoutedConfidential,
        ],
        _ => return Err(usage.into()),
    };
    if count == 0 || days == 0 || args.next().is_some() {
        return Err(usage.into());
    }
    for seed in start..=start.checked_add(count - 1).ok_or(usage)? {
        for &policy in policies {
            let (c, m) = trial(seed, days, policy, pacing, variant)?;
            let standing = c.standings().map(|(_, s)| i64::from(s)).sum::<i64>();
            let hostile = c
                .standings()
                .filter(|&(_, s)| s <= sim::city::HOSTILE)
                .count();
            let heat = c
                .districts()
                .iter()
                .map(|d| u64::from(c.heat(d.id)))
                .sum::<u64>();
            let levels = || {
                c.districts()
                    .iter()
                    .map(|d| u32::from(c.conditions(d.id).spread))
            };
            let spread = levels().sum::<u32>();
            let worst = levels().max().unwrap_or_default();
            // Keep each heading beside its source. All text values come from
            // fixed policy names and validated command-line choices.
            let mut row = vec![
                ("seed", seed.to_string()),
                (
                    "policy",
                    match policy {
                        Policy::Routed(route) => format!("{route:?}"),
                        _ => format!("{policy:?}"),
                    },
                ),
                ("days", days.to_string()),
                ("funding", c.funding().to_string()),
                ("debt_days", m.debt_days.to_string()),
                ("standing", standing.to_string()),
                ("water", c.standing(WATER_MONOPOLY).to_string()),
                ("heat", heat.to_string()),
                ("peak_heat", m.peak_heat.to_string()),
                ("inquiries", m.inquiries.to_string()),
                ("exposes", m.exposes.to_string()),
                ("wins", m.wins.to_string()),
                ("losses", m.losses.to_string()),
                ("stalls", m.stalls.to_string()),
                ("ignored", m.ignored.to_string()),
                ("rooms", m.rooms.to_string()),
                ("hq_day", m.finished.to_string()),
                ("damage", m.damage.to_string()),
                ("witnesses", m.witnesses.to_string()),
                ("dead", c.roster().losses().to_string()),
                ("wounded", m.wounded.to_string()),
                ("recruits", m.recruits.to_string()),
                ("grounded", m.grounded.to_string()),
                ("suppression", m.suppressed.to_string()),
                ("claims", m.claims.to_string()),
                ("cuts", m.cuts.to_string()),
                (
                    "stall_combat",
                    m.stalled_by_task[sim::objectives::Task::Combat as usize].to_string(),
                ),
                (
                    "stall_rescue",
                    m.stalled_by_task[sim::objectives::Task::Rescue as usize].to_string(),
                ),
                (
                    "stall_investigation",
                    m.stalled_by_task[sim::objectives::Task::Investigation as usize].to_string(),
                ),
                (
                    "stall_containment",
                    m.stalled_by_task[sim::objectives::Task::Containment as usize].to_string(),
                ),
                (
                    "stall_infiltration",
                    m.stalled_by_task[sim::objectives::Task::Infiltration as usize].to_string(),
                ),
                (
                    "stall_evacuation",
                    m.stalled_by_task[sim::objectives::Task::Evacuation as usize].to_string(),
                ),
                ("secrecy", c.secrecy().to_string()),
                ("spread", spread.to_string()),
                ("worst_spread", worst.to_string()),
                ("payments", m.payments.to_string()),
                ("aid", m.aid.to_string()),
                ("hire_cost", m.hire_cost().to_string()),
                ("peak_spread", m.peak_spread.to_string()),
                ("cohort", cohort.to_string()),
                ("conflicts", m.conflicts.to_string()),
                ("alarm_wins", m.alarm_wins.to_string()),
                ("variant", label.to_string()),
                ("roster", c.roster().members().len().to_string()),
                ("missing", c.roster().missing().len().to_string()),
                ("extracted", m.extracted.to_string()),
                ("secured", m.secured.to_string()),
                ("left", m.left.to_string()),
                ("found", m.found.to_string()),
                ("returned", m.returned.to_string()),
                ("patient_deaths", m.patient_deaths.to_string()),
                ("pax_sent", m.pax_sent.to_string()),
                ("pax_present", m.pax_present.to_string()),
                ("listed", m.listed.to_string()),
                ("fulfilled", m.fulfilled.to_string()),
                ("pax_listed", m.pax_listed.to_string()),
                ("pax_fulfilled", m.pax_fulfilled.to_string()),
                ("skipped", m.skipped.to_string()),
                ("witness_filings", m.witness_filings.to_string()),
                ("construction", m.construction.to_string()),
                ("research", m.research.to_string()),
                ("traded", m.traded.to_string()),
                ("resold", m.resold.to_string()),
                ("projects", m.projects.to_string()),
                ("upkeep", m.upkeep.to_string()),
                ("evictions", m.evictions.to_string()),
                ("civilians_dead", m.civilians_dead.to_string()),
                ("civilians_hurt", m.civilians_hurt.to_string()),
                ("crates", m.crates.to_string()),
                ("crates_kept", m.crates_kept.to_string()),
                ("charges", m.charges.to_string()),
                ("charges_blown", m.charges_blown.to_string()),
                ("borers", m.borers.to_string()),
                ("borer_losses", m.borer_losses.to_string()),
                ("borer_damage", m.borer_damage.to_string()),
                ("borer_dead", m.borer_dead.to_string()),
                ("husks", m.husks.to_string()),
                ("husk_losses", m.husk_losses.to_string()),
                ("husk_damage", m.husk_damage.to_string()),
                ("husk_dead", m.husk_dead.to_string()),
                ("flocks", m.flocks.to_string()),
                ("flock_losses", m.flock_losses.to_string()),
                ("flock_damage", m.flock_damage.to_string()),
                ("flock_dead", m.flock_dead.to_string()),
                ("late", m.late.to_string()),
                ("late_losses", m.late_losses.to_string()),
                ("shotguns", m.items[0].to_string()),
                ("shotgun_losses", m.item_losses[0].to_string()),
                ("hammers", m.items[1].to_string()),
                ("hammer_losses", m.item_losses[1].to_string()),
                ("tonics", m.items[2].to_string()),
                ("tonic_losses", m.item_losses[2].to_string()),
                ("evacuated", m.evacuated.to_string()),
                ("raids", m.raids.to_string()),
                ("raids_held", m.raids_held.to_string()),
                ("loans", m.loans.to_string()),
                ("missed", m.missed.to_string()),
                ("proven", m.proven.to_string()),
                ("staff_killed", m.staff_killed.to_string()),
                ("rooms_wrecked", m.rooms_wrecked.to_string()),
                ("forays", m.forays.to_string()),
                ("forays_won", m.forays_won.to_string()),
                ("foray_heat", m.foray_heat.to_string()),
                ("hostile", hostile.to_string()),
                ("papers", c.statements().len().to_string()),
            ];
            if matches!(policies[0], Policy::Routed(_)) {
                row.extend([
                    ("lead_heat", m.lead_heat.to_string()),
                    ("witness_credit", m.witness_credit.to_string()),
                    ("senate_cover", m.senate_cover.to_string()),
                    ("stipends", m.stipends.to_string()),
                ]);
            }
            if seed == start && policy == policies[0] {
                println!(
                    "{}",
                    row.iter()
                        .map(|(key, _)| *key)
                        .collect::<Vec<_>>()
                        .join(",")
                );
            }
            println!(
                "{}",
                row.into_iter()
                    .map(|(_, value)| value)
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passive_grants_pay_for_every_room() -> Result<(), String> {
        let (c, m) = trial(
            1,
            25,
            Policy::Passive,
            Pacing::CurrentFrom(1),
            Variant::Team,
        )?;
        assert_eq!((m.rooms, m.wins, m.losses, m.stalls), (4, 0, 0, 0));
        assert_eq!(
            c.funding(),
            sim::city::START_FUNDING + 25 * sim::city::DAILY_GRANT
                - Room::ALL.map(Room::price).into_iter().sum::<i32>()
        );
        assert!(m.ignored > 0);
        Ok(())
    }
    #[test]
    fn same_seed_replays_the_campaign() -> Result<(), String> {
        let first = trial(
            1,
            3,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::Team,
        )?;
        assert!(first.1.wins + first.1.losses > 0);
        assert_eq!(first.0.day(), 4);
        assert_eq!(
            first,
            trial(
                1,
                3,
                Policy::Discreet,
                Pacing::CurrentFrom(1),
                Variant::Team
            )?
        );
        Ok(())
    }

    #[test]
    fn a_researching_campaign_balances_its_books() -> Result<(), String> {
        let (city, m) = trial(
            1,
            8,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::Research,
        )?;
        assert!(m.research > 0 && m.projects > 0);
        let (_, m) = trial(
            1,
            8,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::Sharing,
        )?;
        assert!(m.traded > 0);
        let (_, m) = trial(
            1,
            12,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::Licensing,
        )?;
        assert!(m.traded > 0);
        assert!(city.researched(Project::Composites));
        let vests = city.roster().members().iter();
        assert!(vests.clone().any(|a| a.loadout.armour == Armour::Composite));
        Ok(())
    }

    #[test]
    fn a_growing_bureau_balances_its_books() -> Result<(), String> {
        let (city, m) = trial(
            1,
            9,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::Bureau,
        )?;
        assert!(m.upkeep > 0);
        assert!(city.leases().count() + city.staff().len() > 0);
        Ok(())
    }

    #[test]
    fn controls_change_withdrawal_attendance_or_cover() -> Result<(), String> {
        let run = |variant| trial(1, 4, Policy::Discreet, Pacing::CurrentFrom(1), variant);
        let (_, team) = run(Variant::Team)?;
        assert_eq!(
            (team.extracted, team.secured, team.left, team.listed),
            (8, 8, 0, 4)
        );

        let (city, early) = run(Variant::FirstOut)?;
        assert_eq!(
            (early.left, early.recruits, city.roster().missing().len()),
            (6, 3, 6)
        );

        let (_, skipped) = run(Variant::SkipFourth)?;
        assert_eq!((skipped.skipped, skipped.wins, skipped.ignored), (1, 3, 2));

        let (coverage, escorts) = run(Variant::PreTeams)?;
        assert_eq!((escorts.listed, escorts.pax_present), (4, 1));
        let mut next = coverage;
        let district = Policy::Discreet.district(&next).ok_or("no incident")?;
        let plan = next
            .launch(district)
            .map_err(|error| format!("{error:?}"))?;
        assert!(matches!(
            plan.response,
            sim::city::ResponseRules::Teams { .. }
        ));

        let (_, earlier) = run(Variant::PreCover)?;
        assert_eq!(
            (earlier.listed, earlier.pax_present, earlier.extracted),
            (0, 1, 12)
        );
        Ok(())
    }

    #[test]
    fn historical_routes_withdraw_under_fog() -> Result<(), String> {
        // Seed 3, day 4: the Hospital worker is safe at the deadline.
        // The last agent reaches the exit only in the diagnostic extension.
        for (seed, policy, wins, late_rescues) in [
            (1, Policy::Discreet, 25, 0),
            (3, Policy::Discreet, 24, 1),
            (4, Policy::Political, 25, 0),
        ] {
            let (_, m) = trial(seed, 25, policy, Pacing::Original, Variant::PreEscape)?;
            assert_eq!(
                (m.wins, m.losses, m.stalls),
                (wins, 0, late_rescues),
                "seed {seed}"
            );
            assert_eq!(
                m.stalled_by_task[sim::objectives::Task::Rescue as usize],
                late_rescues
            );
        }
        Ok(())
    }

    #[test]
    fn failed_infiltration_brings_the_rest_of_the_team_home() -> Result<(), String> {
        let (city, m) = trial(
            12,
            3,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::PreGuns,
        )?;
        assert_eq!((m.wins, m.losses, m.stalls), (2, 1, 0));
        assert_eq!(
            (city.roster().losses(), m.left, m.extracted + m.secured),
            (2, 0, 10)
        );
        Ok(())
    }

    #[test]
    fn missing_agent_returns_on_a_later_dispatch() -> Result<(), String> {
        // Soldier 2 is left on day eight and carried out of Beds on day ten.
        let (city, m) = trial(
            2,
            10,
            Policy::Discreet,
            Pacing::CurrentFrom(1),
            Variant::PreGuns,
        )?;
        assert_eq!(
            (m.left, m.found, m.returned, m.patient_deaths),
            (1, 1, 1, 0)
        );
        assert!(city.roster().missing().is_empty());
        assert!(
            city.roster()
                .members()
                .iter()
                .any(|member| member.soldier.id == sim::soldiers::SoldierId(2)
                    && member.ready_day == city.day() + sim::soldiers::RECOVERY_DAYS)
        );
        Ok(())
    }

    #[test]
    fn a_stall_replays_and_scores_as_a_wait_even_if_the_continuation_wins() -> Result<(), String> {
        let (city, m) = trial(
            10,
            4,
            Policy::Aggressive,
            Pacing::Original,
            Variant::PreGuns,
        )?;
        assert_eq!((m.wins + m.losses, m.stalls, city.day()), (3, 1, 5));
        assert_eq!(
            m.stalled_by_task[sim::objectives::Task::Infiltration as usize],
            1
        );
        Ok(())
    }
}
