//! Paper records are views of the same addresses and cases used by dispatch.
use super::*;
pub(in crate::city) mod allies;
pub(in crate::city) mod board;
pub(in crate::city) mod bureau;
mod captives;
mod catalogue;
mod directory;
mod foray;
pub(in crate::city) mod kits;
mod laboratory;
pub(in crate::city) mod lender;
mod loadout;
mod personnel;
pub(in crate::city) mod raid;
pub(in crate::city) mod research;
mod returnees;
pub(in crate::city) mod senate;
pub(in crate::city) mod sharing;
mod squad;
use crate::battle_view::icons::Icon;
use crate::city::{landmarks, office, skyline};
use captives::case_sign;
pub(in crate::city) use captives::live_finding;
pub use catalogue::Bookmarks;
pub(in crate::city) use catalogue::{Topic, adjacent_topic};
pub use kits::Kit;
pub(in crate::city) use kits::{Desk, give, type_name};
pub(crate) use loadout::difference;
pub(in crate::city) use loadout::{Rack, SLOT_ORDER, from_ferrymen, step};
pub(in crate::city) use research::Shelf;
use sim::{battle::Outcome, sites::Area};

pub(in crate::city) const STOCK: Color = Color::srgb(0.97, 0.93, 0.81);
/// A card or slot on the equipment slip, and one under the mouse.
pub(super) const CARD: Color = Color::srgb(0.93, 0.88, 0.74);
pub(super) const CARD_LIT: Color = Color::srgb(1., 0.98, 0.9);
pub(in crate::city) const SEAL: Color = Color::srgb(0.64, 0.21, 0.12);
pub(in crate::city) const GREEN: Color = Color::srgb(0.02, 0.35, 0.32);
pub(in crate::city) const RULE: Color = Color::srgb(0.67, 0.61, 0.49);

pub(super) fn building_at(size: Vec2, point: Vec2) -> Option<Building> {
    // Test silhouettes in front-to-back order. The directory also reaches lots
    // hidden behind another building, the cards, or the edge of the viewport.
    use Building::*;
    let cover = |base: Vec3, width: f32, height: f32| {
        let roof = base + Vec3::Y * height;
        let side = Vec3::X * width;
        Rect::from_corners(projected(size, roof - side), projected(size, base + side))
            .union(Rect::from_corners(
                projected(size, roof + side),
                projected(size, base - side),
            ))
            .contains(point)
    };
    let monuments = [
        (
            Skyward,
            landmarks::address(Skyward).target().with_y(0.),
            5.,
            16.,
        ),
        (Market, skyline::LANDMARKS[3].with_y(0.), 2.6, 3.),
        (Senate, hub::SENATE, 1.77, 2.7),
        (Reserve, hub::RESERVE, 1.76, 3.27),
        (Wellspring, hub::WELLSPRING, 1.32, 8.),
        (Plaza, Vec3::new(0., 0.3, 3.), 4.2, 2.25),
        (Palace, PALACE, 2.96, 6.1),
        (Amarant, HOUSE, 2.58, 5.42),
        (Pax, landmarks::address(Pax).target().with_y(0.), 3.3, 3.8),
        (
            Panorama,
            landmarks::address(Panorama).target().with_y(0.),
            1.3,
            9.65,
        ),
    ];
    let lots = sim::sites::lots().map(|l| {
        let (p, _, h) = skyline::address(l);
        if l.outer() {
            (Street(l), landmarks::rim_rotation() * p, 1.06, h + 0.24)
        } else {
            (Street(l), p, 0.84, h + 0.17)
        }
    });
    monuments
        .into_iter()
        .chain(lots)
        .filter(|(_, p, w, h)| cover(*p, *w, *h))
        .max_by(|a, b| a.1.z.total_cmp(&b.1.z))
        .map(|v| v.0)
}

// Jump between boulevard directories without paging through every property.
fn next_ring(site: Building) -> Option<(Building, String)> {
    let after = match site {
        Building::Street(lot) => lot.ring() + 1,
        _ => 0,
    };
    let mut district = Building::all().filter(|b| b.district() == site.district());
    let first = district.next()?;
    for b in district {
        if let Building::Street(lot) = b
            && lot.ring() >= after
        {
            return Some((b, format!("Ring {}", lot.ring() + 1)));
        }
    }
    Some((first, "Civic".to_string()))
}

fn rule(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Node {
            height: px(1),
            width: percent(100),
            ..default()
        },
        BackgroundColor(RULE),
    ));
}
fn dispatch_note(site: Building) -> &'static str {
    if site == Building::Market {
        return "Pump Street • Market stalls, a water main and staff on the upper deck.";
    }
    match site.district().0 {
        0 => "Power lines cross a wet service court. Staff use the upper gallery.",
        1 => "Flooded service walk. Watch the water for Silt. Four staff work upstairs.",
        2 => "Gas beside timber floors. Residents move near their posts.",
        _ => "Crowded approaches and gas lines. Keep the edge exits clear.",
    }
}
fn bulwark_brief(c: &Campaign) -> &'static str {
    if matches!(c.vatborn_research(), sim::city::Research::Complete(_)) {
        "U3 · The gold plates stop frontal hits. The rear is exposed. Electrified water under any one tile is lethal."
    } else {
        "A four-tile graft tore through the loading doors. Its gold plates bear Amarant serial numbers."
    }
}

fn passage_brief(who: sim::city::Changed, lead: sim::battle::taps::Lead) -> &'static str {
    use sim::{battle::taps::Lead, city::Changed};
    match (who, lead) {
        (Changed::Tomas, Lead::Okoro) => {
            "Okoro says Tomas went back for four others. His badge just opened a service lift."
        }
        (Changed::Tomas, Lead::Manifest) => {
            "The meal manifest led us to a service lift. Someone just used Tomas’s badge."
        }
        (_, Lead::Okoro) => {
            "Okoro says someone held the lift door. A badge from the same crew just opened a service lift."
        }
        (_, Lead::Manifest) => {
            "The meal manifest led us to a service lift. Someone just used a badge from the missing crew."
        }
    }
}

fn letter(event: &sim::city::CityEvent, c: &Campaign, names: &FactionNames) -> String {
    use sim::city::CityEvent::*;
    use sim::prototype_map::{BIOTECH_HOUSE, POWER_UTILITY, WATER_MONOPOLY};
    use sim::sites::{CAISSON, PANORAMA, PAX, RESERVE, SENATE, SKYWARD};
    match *event {
        RaidWarning(target) => raid::warning(c, target),
        RaidersArrived(target) => raid::arrival(c, target),
        IncidentOpened {
            location,
            district,
            stance,
        } => {
            let address = format!("{} · {}", location.title(), location.section());
            if let Some(person)=c.incident(district).filter(|a|a.location==location).and_then(|a|a.early_ward){
                return format!("The Early Ward · {address}. {}",crate::battle_view::early_ward::briefing(person));
            }
            if let Some(brief)=c.incident(district).filter(|a|a.location==location).and_then(|a|a.third_shift){
                return format!("Below · The Third Shift. Rescue P. Das at B42. {}",crate::battle_view::shift::briefing(c.changed(), brief));
            }
            if let Some(lead)=c.incident(district).filter(|a|a.location==location).and_then(|a|a.two_taps){
                return format!("Two Taps · {address}. {} Evacuate three passengers.",passage_brief(c.changed(), lead));
            }
            let graft = c.incident(district).filter(|a| a.location == location).and_then(|a| a.graft);
            if graft == Some(sim::city::Graft::Bulwark) {
                let call = if stance == Stance::Requested {
                    "Amarant requests a clearance team."
                } else {
                    "The porters called us. Amarant has issued no invitation."
                };
                return format!("{address}. {call} The manifest lists a Bulwark under guard equipment. Its crate is empty. {}", bulwark_brief(c));
            }
            if graft == Some(sim::city::Graft::Vatborn) {
                let lead = if stance == Stance::Requested {
                    "We have lost a specimen. The service lift opened before we could seal the wing."
                } else {
                    "An alarm came through on the public lift circuit. Amarant has filed no request for help."
                };
                return format!("{address}. {lead} A Vatborn is loose. Clear the wing. Amarant claims the body even if the Bureau brings it down.");
            }
            let interruption = crate::city::fittings::traces::call(location);
            if let Some(person) = c.incident(district).filter(|a| a.location == location).and_then(|a| a.contact) {
                return format!("{address}. The shift register identifies {} as the missing staff member. {} lists them as a {}. Review the squad before deployment.", person.name(), person.agent.name(), person.relationship.to_lowercase());
            }
            let request = c.incident(district).map_or("", |a| a.task.brief());
            if stance == Stance::Uninvited {
                return format!(
                    "{address} has gone quiet. {interruption} No invitation has come through. {request} The owner will hold us to the full damage schedule."
                );
            }
            let owner = c
                .district(district)
                .map(|d| location.building().owner(d.owner));
            let note = match owner {
                Some(SENATE) => "Keep the public galleries clear. The sitting resumes at noon.",
                Some(POWER_UTILITY) => {
                    "The lights must stay on. Our shift engineers are still inside."
                }
                Some(RESERVE) => {
                    "Please account for every broken seal. Our clerks will be waiting."
                }
                Some(WATER_MONOPOLY) => "The gauges are falling. Keep the mains intact if you can.",
                Some(BIOTECH_HOUSE) => "Our staff are still on duty. Please see them safely out.",
                Some(PAX) => "Four of our staff are still upstairs.",
                Some(PANORAMA) => {
                    "The next bulletin goes out on time. Give our crew a clear way out."
                }
                Some(SKYWARD) => "The bells have been sounding since dawn. We have sent no one up.",
                Some(CAISSON) => {
                    "We counted the shift twice. Someone down there answered twice, too."
                }
                _ => "People are still inside. Please keep the exits clear.",
            };
            format!("We request your assistance at {address}. {interruption} {request} {note}")
        }
        IncidentIgnored {
            location, standing, ..
        } => format!(
            "We have taken charge of {} ourselves. Your absence has been entered in our register. Standing {}.",
            location.title(),
            signed(standing)
        ),
        MissionDebriefed {
            raid: Some(_),
            location,
            standing,
            cover_up_paid,
            compensation,
            heat_added,
            ..
        } => format!(
            "Armed people from your Bureau broke into {}. Nobody had asked for you. We have doubled the guard at every address we own. Standing {}. The night cost you {cover_up_paid} in cover-up costs, {compensation} in compensation and +{heat_added} district heat.",
            location.title(),
            signed(standing)
        ),
        PapersSeized { accused, recipient } => format!(
            "The papers are genuine. {} has been paying people to work against {}. Open Statements at HQ to decide who sees them.",
            names.name(accused),
            names.name(recipient)
        ),
        MissionDebriefed {
            location,
            standing,
            payment,
            cover_up_paid,
            disclosure,
            compensation,
            heat_added,
            ..
        } => format!(
            "We acknowledge receipt of your report for {}. Standing {}. Filing choice: {disclosure:?}. Payment +{payment}. Accounts record {} in cover-up costs, {compensation} in compensation and +{} district heat.",
            location.title(),
            signed(standing),
            cover_up_paid,
            heat_added
        ),
        SenateForecast(r) => senate::letter(r, &format!("Forecast for the vote · {}", senate::outlook(r))),
        SenateVote(v) => senate::letter(v.review, senate::result(v)),
        GrantPaid { amount } => format!(
            "The Senate has released your daily appropriation of {amount}. The credit is available immediately."
        ),
        SpecimenFiled(sim::city::SpecimenChoice::Return) => "Amarant signed for the body at the service lift. Its courier paid the recovery fee and left with the only sample.".into(),
        SpecimenFiled(sim::city::SpecimenChoice::Retain) => "House Amarant has lodged a claim for its property. The Bureau has sealed the body for study. Open HQ to commission the tissue report.".into(),
        ReturneesObserved => c.returnees().map_or_else(String::new, |account|
            format!("{} Open The Returnees at HQ to request a second observation.", returnees::observation(account))),
        ScreeningFiled => returnees::findings(c).join("  "),
        PatientStabilised(id) => format!(
            "At 06:42 C{} stayed in bed and asked for breakfast. The link persists. We will maintain therapy in isolation. We filed this account on the case board.\n{}",
            id.0, board::evidence(sim::boards::Clue::WardAccount).1
        ),
        BaselineFiled => c.returnees().map_or_else(String::new, |account|
            format!("{} The pattern is repeatable. Its cause is unknown.", returnees::baseline(account))),
        VatbornCatalogued => "U3 · Vatborn tissue. The grafts predate the breach. House Amarant has been growing these creatures from harvested horror tissue.".into(),
        GoodsSold(funds) => format!(
            "The crate you took from the Ferrymen had no owner's name on it, and nobody has come to claim it. The auction house paid {funds} funds and asked no questions either."
        ),
        HeatOrganRecovered(_) => "The recovery team sealed a sample of heat organ tissue. It is still warm. Open HQ to commission a laboratory study. Until then, two agents must see a Stoker together to identify the organ.".into(),
        HeatOrganCatalogued => "The organ generates heat without fuel. We have circulated its anatomy to every team. One observer can now identify it. The engineers are looking into a power source of our own.".into(),
        GearLost { item, count } => format!(
            "{} did not come back. We have struck it from the inventory, and research or the next mission is the only way to replace it.",
            crate::results::counted(item, count)
        ),
        ChalkSpread { amount, .. } => format!(
            "The doorways our agents warded held. By morning the marks had come up on other doors in the street, and nobody had drawn them. Spread there is up by {amount}."
        ),
        GearRecovered { item, count } => format!(
            "The recovery team signed in {}. It is on the shelf now. Press the Equipment key in an agent's file to issue it.",
            crate::results::counted(item, count)
        ),
        CaptivesTaken { count } => format!(
            "{} brought in alive and under guard. Tell us who stays, who goes back and who is worth a price. Open Captives at HQ to decide.",
            if count == 1 { "One captive".into() } else { format!("{count} captives") }
        ),
        CaptiveTalked { accused, recipient } => format!(
            "The captive has talked. {} hired them to work against {}. We have it in writing. Open Statements at HQ to decide who sees it.",
            names.name(accused),
            names.name(recipient)
        ),
        LiveFindingFiled(finding) => live_finding(finding).into(),
        LoanRepaid { .. } | LoanMissed { .. } | LenderTrace(_) | LenderProven | LenderSecretOut => {
            lender::letter(event).unwrap_or_default()
        }
        RequestMade(_) | RequestDone(_) | RequestBroken { .. } | RequestWithdrawn(_)
        | AllianceMade(_) | AllianceEnded { .. } | FavourUsed { .. }
        | LoanLost { .. } | LoanReturned(_) => allies::letter(event, c, names)
            .or_else(|| allies::news(event, c, names))
            .unwrap_or_default(),
        SampleRecovered { study, .. } => format!(
            "The recovery team sealed {}. Open Research at HQ to commission a laboratory study.",
            research::sample(study)
        ),
        ResearchFiled(project) => format!(
            "{} is finished. {}.",
            research::name(project),
            research::gives(project)
        ),
        Payday { wages, rent, late } => {
            let bill = match (wages, rent) {
                (w, 0) => format!("Wages came to {w}."),
                (0, r) => format!("Rent came to {r}."),
                (w, r) => format!("Wages came to {w} and rent to {r}."),
            };
            let late = if late {
                " The rent left us in debt, and every landlord has noticed."
            } else {
                ""
            };
            format!("{bill}{late} Open Staff and outposts at HQ to see who and what we pay for.")
        }
        GraftsKnown { standing } => format!(
            "Grafting is our method and our property. We learn that the Bureau now practises it on its own staff, and we did not hear it from the Bureau. We will remember that when you next need us. Standing {}.",
            signed(standing)
        ),
        ClueFiled { clue, .. } => {
            let (name, words) = board::evidence(clue);
            format!("{name}. {words} It is on the case board at HQ.")
        }
        RoomOpened(room) => format!(
            "{} is ready for use. We have returned the keys to Dispatch and await your next order.",
            room.name()
        ),
        LevelDug(depth) => crate::city::dug_line(depth),
        _ => event_line(event, c, names),
    }
}

impl Layout {
    pub(super) fn file(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
        site: Building,
    ) {
        let c = &city.campaign;
        let Some((i, d)) = c
            .districts()
            .iter()
            .enumerate()
            .find(|(_, d)| d.id == site.district())
        else {
            return;
        };
        if site == Building::Office {
            if let Some(raid) = c.raid_today() {
                self.raid_file(commands, city, i, raid);
            }
            return;
        }
        let owner = site.owner(d.owner);
        let active = c.incident(d.id).filter(|a| a.location.building() == site);
        let m = self.margin;
        let short = self.size.y < 620.;
        let w = (self.size.x * 0.34).clamp(282., 389.);
        commands
            .spawn((
                CityPanel,
                BlocksMap,
                GlobalZIndex(10),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(m),
                    top: px(m),
                    width: px(w),
                    padding: UiRect::all(px(if short { 10. } else { 19. })),
                    border: UiRect::top(px(6)),
                    ..column(if short { 4. } else { 9. })
                },
                BorderColor::all(GREEN),
                BackgroundColor(STOCK),
            ))
            .with_children(|p| {
                let number = Building::all()
                    .position(|b| b == site)
                    .expect("registered property")
                    + 1;
                p.spawn(row(8.)).with_children(|p| {
                    self.mark(p, Mark::Crest(Crest::Vigil), if short { 22. } else { 28. }, WHITE);
                    let title = format!("VIGIL     /     FILE   {number:03}");
                    p.spawn(self.label(title, 14., GREEN, true));
                });
                rule(p);
                let cover = active.map(|case| case.location.area().protection())
                    .or_else(|| site.areas().first().map(|a| a.protection())
                        .filter(|first| site.areas().iter().all(|a| a.protection() == *first)));
                let protection = cover.map_or("Varies by area", |tier| tier.name());
                p.spawn(row(10.)).with_children(|p| {
                    if let Some(crest) = Mark::of(owner) {
                        self.mark(p, crest, if short { 38. } else { 48. }, WHITE);
                    }
                    p.spawn(column(2.)).with_children(|p| {
                        p.spawn(self.label(site.name(), 24., INK, true));
                        // Several landmarks share their owner's name.
                        let host = names.name(owner);
                        if host != site.name() {
                            p.spawn(self.label(host, 15., INK, false));
                        }
                    });
                });
                let wrap = |gap| Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(3),
                    ..row(gap)
                };
                p.spawn(wrap(12.)).with_children(|p| {
                    p.spawn(self.label(d.name, 16., INK, true));
                    let heat = format!("Heat {}", c.heat(d.id));
                    self.tally(p, Symbol::Heat, heat, 16., INK, true);
                    let spread = format!("Spread {}", c.conditions(d.id).spread);
                    self.tally(p, Symbol::Spread, spread, 16., INK, true);
                });
                p.spawn(wrap(12.)).with_children(|p| {
                    let standing = format!("Standing {}", signed(c.standing(owner)));
                    self.tally(p, Symbol::Standing, standing, 15., INK, false);
                    p.spawn(row(4.)).with_children(|p| {
                        self.mark(p, Mark::Crest(Crest::Pax), 18., WHITE);
                        p.spawn(self.label(format!("Pax {protection}"), 15., INK, false));
                    });
                });
                if !matches!(site, Building::Street(_)) {
                    p.spawn(
                        self.label(
                            site.areas()
                                .iter()
                                .copied()
                                .map(Area::name)
                                .collect::<Vec<_>>()
                                .join("   /   "),
                            14.,
                            GREEN,
                            false,
                        ),
                    );
                }
                rule(p);
                let (stamp, tint) = if active.is_some() {
                    ("ATTEND", SEAL)
                } else if c.closed_for(d.id).is_some() {
                    ("INQUIRY", SEAL)
                } else if c.on_alert(owner).is_some() {
                    ("ON ALERT", SEAL)
                } else {
                    ("ON FILE", GREEN)
                };
                p.spawn((
                    Node {
                        border: UiRect::all(px(2)),
                        padding: UiRect::axes(px(7), px(2)),
                        align_self: AlignSelf::Start,
                        ..default()
                    },
                    BorderColor::all(tint),
                    UiTransform::from_rotation(Rot2::radians(-0.035)),
                    children![self.label(stamp, 15., tint, true)],
                ));
                if let Some(a) = active {
                    let due = format!(
                        "{}   /   {} left",
                        a.location.area().name(),
                        days_text(a.days_left)
                    );
                    self.tally(p, Symbol::contract(a.task), due, 16., SEAL, true);
                    p.spawn(self.label(a.location.address(), 14., GREEN, true));
                    let request = if a.stance == Stance::Requested {
                        "REQUESTED"
                    } else {
                        "UNINVITED"
                    };
                    p.spawn(self.label(
                        format!(
                            "{request}   ·   −1 standing per {} damage",
                            a.stance.tolerance()
                        ),
                        14.,
                        INK,
                        true,
                    ));
                    p.spawn(self.label(
                        if let Some(person)=a.early_ward {crate::battle_view::early_ward::briefing(person)}else if let Some(brief)=a.third_shift{format!("B42 · Rescue P. Das. {}",crate::battle_view::shift::briefing(c.changed(), brief))}else{a.two_taps.map_or_else(||format!("{} · {}", a.task.name(), a.task.brief()),|l|format!("Two Taps · {}",passage_brief(c.changed(), l)))},
                        15.,
                        INK,
                        true,
                    ));
                    if a.graft == Some(sim::city::Graft::Bulwark) {
                        self.tally(p, Symbol::Bulwark, format!("Bulwark breach · {}", bulwark_brief(c)), 14., SEAL, true);
                    } else if a.graft == Some(sim::city::Graft::Vatborn) {
                        self.tally(p, Symbol::Vatborn, "Containment breach · A Vatborn broke out. Clear the wing to recover the body. Amarant wants it back.", 14., SEAL, true);
                    }
                    if let Some(intel) = c.stoker_intel(d.id) {
                        let note = match intel {
                            sim::city::StokerIntel::Unstudied if a.task == sim::objectives::Task::Investigation => "Stoker · Recover shed tissue at the evidence sites. No kill required.",
                            sim::city::StokerIntel::Unstudied => "Stoker · Two observers reveal the organ. Win to recover tissue.",
                            sim::city::StokerIntel::Catalogued => "Stoker · Heat organ identified on sight.",
                        };
                        self.tally(p, Symbol::Stoker, note, 14., SEAL, true);
                    }
                    for (finding, count) in c.case_signs(d.id) {
                        let (symbol, sign) = case_sign(finding, count);
                        self.tally(p, symbol, sign, 14., SEAL, true);
                    }
                    if let Some(team) = a.team {
                        p.spawn(row(5.)).with_children(|p| {
                            if let Some(crest) = Mark::of(team) {
                                self.mark(p, crest, 20., WHITE);
                            }
                            let ties = signed(i32::from(c.relation(team, owner)));
                            let line = format!("{} · ties with host {ties}", names.name(team));
                            p.spawn(self.label(line, 14., SEAL, true));
                        });
                    } else {
                        p.spawn(self.label(dispatch_note(site), 15., INK, false));
                    }
                    if let Some(person) = a.contact {
                        p.spawn(self.label(format!("{} · {}’s {}", person.name(), person.agent.name(), person.relationship.to_lowercase()), 15., SEAL, true));
                    }
                    p.spawn(row(6.)).with_children(|p| {
                        self.control(p, Action::Launch(i), if a.contact.is_some() { "Review rescue" } else { "Deploy squad" }, None);
                        if a.contact.is_none() {
                            self.button(p, Action::Review(i), "Choose squad");
                        }
                    });
                } else if let Some(a) = c.incident(d.id) {
                    self.button(
                        p,
                        Action::File(a.location.building()),
                        "View active incident",
                    );
                } else {
                    p.spawn(self.label("No open incident here.", 15., INK, false));
                }
                if active.is_none() && site != Building::Office {
                    self.raid_offer(p, city, site, owner);
                }
                if let Some(record) = c.record(site) {
                    let result = match record.outcome {
                        Some(Outcome::SquadWon) => "Cleared",
                        Some(Outcome::EnemyWon) => "Lost",
                        None => "Handled locally",
                    };
                    p.spawn(self.label(
                        format!(
                            "Day {} · {} · {} · {} damage",
                            record.day,
                            record.task.name(),
                            result,
                            record.damage
                        ),
                        14.,
                        GREEN,
                        true,
                    ));
                }
                rule(p);
                p.spawn(row(6.)).with_children(|p| {
                    self.button(p, Action::Previous, "Prev");
                    self.button(p, Action::Next, "Next");
                    if let Some((building, label)) = next_ring(site) {
                        self.button(p, Action::File(building), label);
                    }
                    self.button(p, Action::Back, "Map");
                });
            });
    }
}

impl Layout {
    fn roster(&self, commands: &mut Commands, c: &Campaign, page: OfficePage) {
        let listed = page.knacks();
        let knacks = listed.is_some();
        use sim::soldiers::{PROFICIENCY_CAP, PROFICIENCY_PER_MISSION, ROSTER_LIMIT};
        let roster = c.roster();
        let ready = roster.lineup(c.day());
        let panel = Node {
            position_type: PositionType::Absolute,
            top: px(self.margin),
            right: px(self.margin),
            width: px(office::staff_width(self.size, knacks, self.margin)),
            padding: UiRect::all(px(if self.size.y < 640. { 9 } else { 14 })),
            border: UiRect::top(px(6)),
            ..column(if knacks || self.size.y < 640. { 3. } else { 6. })
        };
        let mut window = commands.spawn((
            CityPanel,
            BlocksMap,
            GlobalZIndex(10),
            panel,
            BorderColor::all(GREEN),
            BackgroundColor(STOCK),
        ));
        window.with_children(|p| {
            let total = roster.members().len();
            let losses = roster.losses();
            let heading = format!("FIELD STAFF   {total}/{ROSTER_LIMIT}");
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(5.) })
                .with_children(|p| {
                    if let OfficePage::Talents(i) = page {
                        let titles = ["Movement", "Rescue", "City", "Uncanny"];
                        let title = titles.get(i).copied().unwrap_or("Pairs");
                        p.spawn(self.label(title.to_uppercase(), 16., GREEN, true));
                        p.spawn(row(5.)).with_children(|p| {
                            self.button(p, Action::Previous, "‹  Back");
                            if i + 1 < titles.len() + total {
                                let next = titles.get(i + 1).copied().unwrap_or(
                                    if i >= titles.len() { "Next agent" } else { "Pairs" }
                                );
                                self.button(p, Action::Next, format!("{next}  ›"));
                            }
                        });
                    } else if page == OfficePage::Streetcraft {
                        p.spawn(self.label("STREETCRAFT", 16., GREEN, true));
                        p.spawn(row(5.)).with_children(|p| {
                            self.button(p, Action::Previous, "‹  Fieldwork");
                            self.button(p, Action::Next, "Movement  ›");
                        });
                    } else if page == OfficePage::Fieldwork {
                        p.spawn(self.label("FIELDWORK KNACKS", 16., GREEN, true));
                        p.spawn(row(5.)).with_children(|p| {
                            self.button(p, Action::Previous, "‹  Combat");
                            self.button(p, Action::Next, "Streetcraft  ›");
                        });
                    } else if knacks {
                        p.spawn(self.label("COMBAT KNACKS", 16., GREEN, true));
                        p.spawn(row(5.)).with_children(|p| {
                            self.button(p, Action::Previous, "‹  Roster");
                            self.button(p, Action::Next, "Fieldwork  ›");
                        });
                    } else {
                        p.spawn(self.label(heading, 15., GREEN, true));
                        if losses > 0 {
                            self.button(p, Action::Memorial, format!("Memorial · {losses}"));
                        }
                        self.button(p, Action::Next, "Knacks  ›");
                    }
                });
            if let Some(listed) = listed {
                let partner = if let OfficePage::Talents(i) = page {
                    i.checked_sub(4)
                        .and_then(|j| roster.members().get(j))
                        .map(|m| m.soldier.id)
                } else {
                    None
                };
                self.knack_profiles(p, roster, listed, partner);
                return;
            }
            if let Some(file) = c.opening_file() {
                use sim::city::Disposition;
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(4.) })
                    .with_children(|p| {
                        let lost = c.changed() == sim::city::Changed::Tomas;
                        if lost {
                            p.spawn(self.portraits.agent(sim::soldiers::TOMAS,28.));
                        }
                        let title = file.encounter.map_or_else(
                            || if lost {"Tomas missing · Orchard Row lift"} else {"Inspection crew · Orchard Row"}.to_owned(),
                            crate::battle_view::passage::outcome,
                        );
                        p.spawn(self.label(title,14.,SEAL,true));
                        if lost {
                            self.button(p, Action::History(sim::soldiers::TOMAS,0), "Record");
                        } else {
                            self.button(p, Action::Inspectors, "Crew file");
                        }
                    });
                let finding = match (file.search.radio,file.search.contact) {
                    (true,true) => "Radio voice recognised · Silt sighted",
                    (false,true) => "Duty radio unchecked · Silt sighted",
                    (true,false) => "Radio voice recognised · Search incomplete",
                    (false,false) => "Departure log disputed · Search incomplete",
                };
                let account = match file.disclosure {
                    Disclosure::Suppress => "Filed",
                    Disclosure::Selective => "Selective",
                    Disclosure::Publish => "Published",
                };
                p.spawn(self.label(format!("{account} · {finding}"),13.,INK,false));
                let lead = match c.inspector_disposition() {
                    None => "J. Okoro signed for a meal after departure. Check the Caisson tunnels.",
                    Some(Disposition::Rescued) if c.changed() != sim::city::Changed::Tomas => "J. Okoro safe · Four inspectors missing. “Someone held the door. I didn’t look back.”",
                    Some(Disposition::Rescued) => "J. Okoro safe · Four inspectors missing. “Tomas held the door for me.”",
                    Some(_) => "Five inspectors missing · J. Okoro’s signature is still our last lead.",
                };
                if let Some(r)=file.ward {
                    p.spawn(self.label(crate::battle_view::early_ward::outcome(r),14.,GREEN,true));
                }else if let Some(r)=file.below {
                    p.spawn(self.label(crate::battle_view::shift::outcome(r),14.,GREEN,true));
                }else if let Some(e)=file.encounter.filter(|t| t.identified.is_some()){
                    p.spawn(self.label(crate::battle_view::passage::evidence(e),14.,GREEN,true));
                }else{
                    p.spawn(self.label(lead,14.,GREEN,true));
                }
            }
            for (person,district) in roster.missing() {
                let area=c.district(*district).map_or("Unknown district",|d|d.name);
                let lead=if roster.recovery_target(*district)==Some(person.id){" · Search on next visit"}else{""};
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(4.) })
                    .with_children(|p| {
                        p.spawn(self.portraits.agent(person.id,28.));
                        p.spawn(self.label(format!("{} · Missing in {area}{lead}",person.id.name()),14.,CORAL,true));
                        self.button(p, Action::History(person.id,0), "Record");
                    });
            }
            for member in roster.members() {
                let soldier = member.soldier;
                let slot = ready.and_then(|l| l.members().position(|s| s.id == soldier.id));
                let status = if member.ready_day > c.day() {
                    format!("Back day {}", member.ready_day)
                } else if let Some(slot) = slot {
                    format!("S{}", slot + 1)
                } else {
                    "Reserve".into()
                };
                let name = format!("{}   ·   {status}", soldier.id.name());
                let skill = soldier.proficiency;
                p.spawn(column(1.)).with_children(|p| {
                    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(4.) })
                        .with_children(|p| {
                            p.spawn(self.portraits.agent(soldier.id, if self.small { 30. } else { 36. }));
                            p.spawn(Node { flex_grow: 1., ..column(1.) }).with_children(|p| {
                                p.spawn(self.label(name, 16., INK, true));
                                p.spawn(row(10.)).with_children(|p| {
                                    self.tally(p, Symbol::Aim, format!("Aim +{}", soldier.aim), 14., GREEN, false);
                                    self.tally(p, Symbol::Toughness, format!("Toughness +{}", soldier.toughness), 14., GREEN, false);
                                });
                            });
                            self.button(p, Action::Personnel(soldier.id), "File");
                        });
                    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row(4.) })
                        .with_children(|p| {
                            for (order, value) in [(Icon::Quick, skill.quick), (Icon::Aimed, skill.aimed), (Icon::Guard, skill.guard)] {
                                let capped = value == PROFICIENCY_CAP;
                                self.noted(p, Some(Mark::Order(order)), format!("{order:?} +{value}"), 14., if capped { SEAL } else { INK }, capped);
                            }
                        });
                });
                rule(p);
            }
            if let Some(candidate) = roster.candidate(c.day()) {
                self.offer(p, c, candidate.id, true);
            }
            if c.aid_due(){p.spawn(self.label("Next victory payment owed to the Senate.",14.,CORAL,true));}
            // Keep the case and recruitment controls in view on small windows.
            if c.opening_file().is_some() { return; }
            p.spawn(self.label(format!("Mode accuracy · +1 per direct hit, up to +{PROFICIENCY_PER_MISSION} per mission and +{PROFICIENCY_CAP} overall."), 14., GREEN, false));
            let help = format!(
                "First {} ready agents suggested. Click a bleeding ally to stabilise for {} AP.",
                sim::soldiers::FIELD_SIZE,
                sim::soldiers::STABILISE_AP
            );
            p.spawn(self.label(help, 14., INK, false));
        });
    }

    fn knack_profiles(
        &self,
        p: &mut ChildSpawnerCommands,
        roster: &sim::soldiers::Roster,
        listed: &[sim::soldiers::Knack],
        partner: Option<sim::soldiers::SoldierId>,
    ) {
        use sim::soldiers::{KNACK_CAP, Knack};
        let short = self.size.y < 620.;
        let compact = self.size.x < 1200.;
        let name_width = if compact { 130. } else { 177. };
        let name = || Node {
            width: px(name_width),
            flex_shrink: 0.,
            ..row(if compact { 4. } else { 9. })
        };
        let cell = || Node {
            flex_basis: px(0),
            flex_grow: 1.,
            justify_content: JustifyContent::Center,
            ..row(0.)
        };
        p.spawn(self.label(
            if let Some(id) = partner {
                format!(
                    "Shared with {} · Both must deploy. No slot used.",
                    id.name()
                )
            } else if listed.iter().any(|k| k.uncanny()) {
                format!("Each keeps the first {KNACK_CAP}, plus one uncanny knack.")
            } else {
                format!("Each agent keeps the first {KNACK_CAP} earned at debrief.")
            },
            14.,
            INK,
            false,
        ));
        rule(p);
        p.spawn(row(0.)).with_children(|p| {
            p.spawn(name()).with_children(|p| {
                p.spawn(self.label("SLOTS USED", 13., GREEN, true));
            });
            for member in roster.members() {
                let s = member.soldier;
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..cell()
                })
                .with_children(|p| {
                    p.spawn(self.portraits.agent(s.id, if short { 22. } else { 30. }));
                    p.spawn(self.label(s.id.name(), if compact { 13. } else { 15. }, INK, true));
                    p.spawn(self.label(
                        match s.knacks.uncanny() {
                            0 => format!("{} / {KNACK_CAP}", s.knacks.earned()),
                            n => format!("{} / {KNACK_CAP} + {n}", s.knacks.earned()),
                        },
                        13.,
                        GREEN,
                        false,
                    ));
                });
            }
        });
        for &k in listed {
            rule(p);
            p.spawn(row(0.)).with_children(|p| {
                p.spawn(name()).with_children(|p| {
                    p.spawn(
                        self.icons
                            .icon(k, if short || compact { 18. } else { 25. }, GREEN),
                    );
                    p.spawn(self.label(
                        k.name(),
                        if k.name().len() > 13 { 12. } else { 15. },
                        INK,
                        true,
                    ));
                });
                for member in roster.members() {
                    let progress = member.soldier.knacks;
                    let (label, color, filled) = if let Some(id) = partner {
                        let other = member.soldier.id;
                        let n = roster.joint_progress(id, other, k);
                        if id == other {
                            ("—".into(), RULE, false)
                        } else if n == k.threshold() {
                            ("Yes".into(), STOCK, true)
                        } else {
                            (format!("{n}/{}", k.threshold()), INK, false)
                        }
                    } else if progress.has(k) {
                        (
                            if compact { "Yes" } else { "Earned" }.to_string(),
                            STOCK,
                            true,
                        )
                    } else if !progress.has_room(k) {
                        (
                            if compact { "—" } else { "Closed" }.to_string(),
                            RULE,
                            false,
                        )
                    } else {
                        (
                            format!("{}/{}", progress.count(k), k.threshold()),
                            INK,
                            false,
                        )
                    };
                    p.spawn(cell()).with_children(|p| {
                        p.spawn((
                            Node {
                                padding: UiRect::axes(px(if compact { 1. } else { 5. }), px(1)),
                                border_radius: BorderRadius::all(px(4)),
                                ..default()
                            },
                            BackgroundColor(if filled { GREEN } else { Color::NONE }),
                            children![self.label(label, 14., color, filled)],
                        ));
                    });
                }
            });
            let description = match k {
                Knack::Catfoot => "Courier runs · No extra cost for doors or rubble.",
                Knack::Slipstream => {
                    "Follow through watched doors · Step behind a colleague for free."
                }
                Knack::Sidestep => "Melee dodges · Step aside for free after a miss.",
                Knack::FiremansLift => "Agents carried out · Step onto a patient and lift them.",
                Knack::Relay => "Civilians carried out · Pass a patient to a colleague.",
                Knack::SecondPairOfHands => "Assisted saves · Give 1 AP to a neighbour.",
                Knack::LastOneOut => "Last to leave · Take a downed colleague out beside you.",
                Knack::StayWithMe => "Last-minute saves · Pause bleeding beside you.",
                Knack::Plumber => "Floods drained · Seal a burst water main.",
                Knack::LiveWire => "Power isolated · Restore a circuit at a nearby fitting.",
                Knack::Doorman => "Doors shut across sight · Close the door behind you.",
                Knack::FurnitureMover => "Cover moved · Pull a cart and step back.",
                Knack::Locksmith => "Routes unlocked · Open a lock over two turns.",
                Knack::Improviser => "Controls used on jobs · Use a ruined control once.",
                Knack::FamiliarFace => "Evacuations · Have a frightened bystander follow you.",
                Knack::TrafficWarden => "Exits used · Choose the exit on a civilian’s order.",
                Knack::SteadyVoice => "Panicked evacuees · Calm nearby bystanders.",
                Knack::FollowThrough => "Shove impacts · Step into the vacated space.",
                Knack::Wrestler => "Captives restrained · Hold a foe in place until released.",
                Knack::Counterweight => "Displacements · Brace beside a wall against a push.",
                Knack::Opportunist => "Flanking hits · React when a foe steps out of reach.",
                Knack::WaterReader => "Silt seen · Read last round’s ripples.",
                Knack::ColdReader => "Windows turning · See which known Windows will turn.",
                Knack::HeatSense => "Stokers seen · Trace a Stoker through its steam.",
                Knack::Matador => "Haymakers evaded · Take a free step into an opening.",
                Knack::Undertow => "Silt stranded · See a route back to water.",
                Knack::BadFeeling => "Close encounters · Sense an unseen presence nearby.",
                Knack::DejaVu => "Witness echoes · Recognise traces of a past sighting.",
                Knack::Leapfrog => "Steps under Guard · Walk through your partner’s tile.",
                Knack::OldRoutine => "Missions together · Exchange turns before acting.",
                Knack::IOweYou => "Mutual saves · Opt in to step towards a fallen partner.",
                Knack::DoubleAct => "Joint restraints · Restrain a foe held by your partner.",
                Knack::WithoutAWord => "Infiltrations won · Have your partner work a control.",

                Knack::Quickdraw => "Quick hits · First Quick each turn costs 0.5 AP less.",
                Knack::Sentinel => "Guard hits · React twice on one Guard order.",
                Knack::Medic => "Stabilisations · Revive patients immediately at 1 HP.",
                Knack::Usher => "Evacuations · One order also directs nearby civilians.",
                Knack::Spotter => "Spotting assists · New contacts give allies +10% to hit.",
                Knack::Deadeye => "Aimed hits · Halve the cover penalty when aiming.",
                Knack::Anatomist => "Aimed organ hits · Standard disables exposed organs.",
                Knack::Breacher => "Charges set off · They spare anyone beside them.",
                Knack::QuietHands => "Enemies restrained · One baton hit fells the unaware.",
                Knack::Knifework => "Knife hits · The knife gets past armour.",
                Knack::Bouncer => "Enemies shoved · Your shove also leaves them prone.",
                Knack::Steady => "Hits while kneeling · Kneel and stand for 0 AP.",
                Knack::Bearer => "People carried out · Use your secondary while carrying.",
                Knack::Breakfall => "Falls survived · Land one storey lighter and keep your feet.",
                Knack::BorrowedEyes => {
                    "Watched by a Window · While one watches, glimpse its friends."
                }
                Knack::AfterYou => "Delay, then advance the task · Choose who you act after.",
                Knack::Guardian => "Saves in enemy sight · Swap places with a colleague.",
                Knack::Judo => "Shoves into things · Shove sideways as well.",
                Knack::LoadBearer => "Collapses seen · See what holds up each floor.",
                Knack::Discretion => "Horrors nobody saw · Send civilians into shelter.",
                Knack::Scrambler => "Deliberate drops · Climb up a floor without stairs.",
                Knack::PressLiaison => "Press kept safe · A news crew follows you for a round.",
            };
            p.spawn(self.label(description, 14., GREEN, false));
        }
    }

    fn vatborn_project(&self, p: &mut ChildSpawnerCommands, c: &Campaign) {
        use sim::city::{Research, STUDY_DAYS};
        match c.vatborn_research() {
            Research::Missing => return,
            Research::Recovered(source) => {
                let mut after = c.clone();
                match after.study_vatborn() {
                    Ok(()) => {
                        p.spawn(self.label(
                            format!(
                                "Terrace spread {} → {} · Lab exposure +{}",
                                c.conditions(source).spread,
                                after.conditions(source).spread,
                                after.researcher_exposure() - c.researcher_exposure()
                            ),
                            14.,
                            SEAL,
                            true,
                        ));
                        self.button(
                            p,
                            Action::StudyVatborn,
                            format!(
                                "Study Vatborn tissue / {} funds / {STUDY_DAYS}d",
                                c.study_cost()
                            ),
                        );
                    }
                    Err(e) => {
                        p.spawn(self.label(
                            format!("U3 · Vatborn tissue stored · {}", explain(e)),
                            14.,
                            SEAL,
                            true,
                        ));
                    }
                }
            }
            Research::Studying { ready_day, .. } => {
                p.spawn(self.label(
                    format!("U3 · Vatborn tissue due day {ready_day}"),
                    14.,
                    GREEN,
                    true,
                ));
            }
            Research::Complete(_) => {
                p.spawn(self.label("U3 · Vatborn tissue filed", 15., GREEN, true));
                p.spawn(self.label(
                    "Amarant grows Vatborn from harvested horror tissue.",
                    14.,
                    INK,
                    false,
                ));
                self.share_button(p, c, sim::city::Knowledge::VatbornTissue);
            }
        }
        rule(p);
    }

    fn heat_project(&self, p: &mut ChildSpawnerCommands, c: &Campaign) {
        use sim::city::{HeatResearch, STUDY_DAYS};
        match c.heat_research() {
            HeatResearch::Missing => return,
            HeatResearch::Recovered(source) => {
                p.spawn(self.label("Heat organ · Identify on first sight", 15., INK, true));
                let mut after = c.clone();
                match after.study_heat_organ() {
                    Ok(()) => {
                        let name = c.district(source).map_or("Source district", |d| d.name);
                        let spread = c.conditions(source).spread;
                        let next = after.conditions(source).spread;
                        let risk = after.researcher_exposure() - c.researcher_exposure();
                        p.spawn(self.label(
                            format!("{name} spread {spread} → {next} · Lab exposure +{risk}"),
                            14.,
                            SEAL,
                            true,
                        ));
                        self.button(
                            p,
                            Action::StudyHeatOrgan,
                            format!(
                                "Study heat organ  /  {} funds  /  {STUDY_DAYS}d",
                                c.study_cost()
                            ),
                        );
                    }
                    Err(sim::city::CityError::InsufficientFunds) => {
                        p.spawn(self.label(
                            format!("Study requires {} funds.", c.study_cost()),
                            14.,
                            SEAL,
                            true,
                        ));
                    }
                    Err(e) => {
                        p.spawn(self.label(
                            format!("Sample stored · {}", explain(e)),
                            14.,
                            SEAL,
                            false,
                        ));
                    }
                }
            }
            HeatResearch::Studying { ready_day, .. } => {
                p.spawn(self.label(
                    format!(
                        "Heat organ · Report due day {ready_day} · Lab exposure {}",
                        c.researcher_exposure()
                    ),
                    14.,
                    GREEN,
                    true,
                ));
            }
            HeatResearch::Complete(_) => {
                p.spawn(self.label(
                    format!(
                        "Heat organ · Filed · Lab exposure {}",
                        c.researcher_exposure()
                    ),
                    15.,
                    GREEN,
                    true,
                ));
                p.spawn(self.label("All teams identify the organ on sight.", 14., INK, false));
                self.share_button(p, c, sim::city::Knowledge::HeatOrgan);
            }
        }
        rule(p);
    }

    pub(super) fn rooms(&self, commands: &mut Commands, c: &Campaign, index: usize) {
        let (title, link) = office::desk(c, index);
        let width = (self.size.x - 2. * self.margin).min(790.);
        commands
            .spawn(plate(Node {
                bottom: px(self.margin),
                left: px((self.size.x - width) * 0.5),
                width: px(width),
                padding: UiRect::all(px(8)),
                justify_content: JustifyContent::SpaceBetween,
                ..row(4.)
            }))
            .with_children(|p| {
                self.button(p, Action::Previous, "‹");
                p.spawn(row(10.)).with_children(|p| {
                    self.mark(
                        p,
                        office::mark(c, index),
                        if self.small { 30. } else { 36. },
                        GOLD,
                    );
                    p.spawn(column(2.)).with_children(|p| {
                        p.spawn(self.label(
                            if index == 0 {
                                "VIGIL    /    OVERVIEW".to_owned()
                            } else {
                                format!(
                                    "VIGIL    /    {index:02}    OF    {:02}",
                                    office::views(c) - 1
                                )
                            },
                            12.,
                            GOLD,
                            true,
                        ));
                        p.spawn(self.label(title, if self.small { 15. } else { 18. }, WHITE, true));
                    });
                });
                self.button(p, Action::Next, "›");
                if let Some((_, label)) = link {
                    self.control(p, Action::Visit, label, Some(ENTER));
                }
                self.button(p, Action::Back, "Ledger");
            });
    }

    pub(super) fn office(&self, commands: &mut Commands, city: &CityLayer, page: OfficePage) {
        use sim::headquarters::{Room, RoomStatus};
        let c = &city.campaign;
        let hq = c.headquarters();
        self.roster(commands, c, page);
        let m = self.margin;
        // The review adds a third row of actions on the ledger.
        let short = self.size.y < 760.;
        commands
            .spawn((
                CityPanel,
                BlocksMap,
                GlobalZIndex(10),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(m),
                    left: px(m),
                    width: px(office::ledger_width(self.size)),
                    padding: UiRect::all(px(if short { 10. } else { 18. })),
                    border: UiRect::top(px(6)),
                    ..column(if short {
                        5.
                    } else if c.returnees().is_some()
                        || c.heat_research() != sim::city::HeatResearch::Missing
                        || c.vatborn_research() != sim::city::Research::Missing
                    {
                        7.
                    } else {
                        11.
                    })
                },
                BorderColor::all(SEAL),
                BackgroundColor(STOCK),
            ))
            .with_children(|p| {
                p.spawn(row(8.)).with_children(|p| {
                    self.mark(
                        p,
                        Mark::Crest(Crest::Vigil),
                        if short { 22. } else { 28. },
                        WHITE,
                    );
                    self.button(p, Action::Directory, "Directory");
                    if c.returnees().is_some() {
                        self.button(p, Action::Returnees, "The Returnees · 06:42");
                    } else {
                        p.spawn(self.label(
                            "VIGIL  /  So that the city may sleep.",
                            14.,
                            SEAL,
                            true,
                        ));
                    }
                });
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(4.)
                })
                .with_children(|p| {
                    p.spawn(self.label(
                        "Restoration ledger",
                        if short || self.size.x < 1100. {
                            17.
                        } else {
                            21.
                        },
                        INK,
                        true,
                    ));
                    p.spawn(row(4.)).with_children(|p| {
                        self.button(p, Action::ResearchDesk, "Research");
                        self.button(p, Action::Rooms, "Tour");
                    });
                });
                p.spawn(self.label(
                    format!(
                        "Day {} · Funds {} · +{}/day · Base fee {}",
                        c.day(),
                        c.funding(),
                        sim::city::DAILY_GRANT,
                        c.victory_fee()
                    ),
                    17.,
                    GREEN,
                    true,
                ));
                if !c.captives().is_empty() {
                    let label = format!("Captives · {} held", c.captives().len());
                    let mark = Some(Mark::Symbol(Symbol::Restrained));
                    self.choice(p, Action::Captives, label, mark);
                }
                if !c.statements().is_empty() {
                    let label = format!("Statements · {} on file", c.statements().len());
                    self.choice(
                        p,
                        Action::Statements,
                        label,
                        Some(Mark::Symbol(Symbol::Witness)),
                    );
                }
                rule(p);
                let size = if self.small { 13. } else { 14. };
                for rooms in [
                    &[
                        ("01", Symbol::DispatchRoom, "Dispatch"),
                        ("", Symbol::BriefingRoom, "Briefing"),
                        ("", Symbol::ArchiveRoom, "Caretaker’s office"),
                    ][..],
                    &[
                        ("02", Symbol::InfirmaryRoom, "Infirmary"),
                        ("03", Symbol::EvidenceRoom, "Evidence office"),
                    ],
                ] {
                    p.spawn(row(if self.small { 4. } else { 8. }))
                        .with_children(|p| {
                            for &(floor, symbol, name) in rooms {
                                if !floor.is_empty() {
                                    p.spawn(self.label(floor, size, INK, true));
                                }
                                self.tally(p, symbol, name, size, INK, true);
                            }
                        });
                }
                for (i, room) in Room::ALL.into_iter().enumerate() {
                    let state = hq.status(room, c.day());
                    p.spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(3.)
                    })
                    .with_children(|p| {
                        p.spawn(row(8.)).with_children(|p| {
                            p.spawn(self.label(format!("0{}", i / 2 + 2), 16., INK, true));
                            self.tally(p, Symbol::room(room), room.name(), 16., INK, true);
                        });
                        match state {
                            RoomStatus::Open => {
                                p.spawn(self.label("OPEN", 15., GREEN, true));
                            }
                            RoomStatus::Restoring(days) => {
                                p.spawn(self.label(
                                    format!("{} left", days_text(days)),
                                    15.,
                                    SEAL,
                                    true,
                                ));
                            }
                            RoomStatus::Sealed(r) => {
                                p.spawn(self.label(
                                    format!("Needs {}", r.name()),
                                    14.,
                                    SEAL,
                                    false,
                                ));
                            }
                            RoomStatus::Available | RoomStatus::Wrecked => {
                                let price = hq.price(sim::headquarters::Order::Restore(room));
                                let verb = if state == RoomStatus::Wrecked {
                                    "Repair"
                                } else {
                                    "Restore"
                                };
                                let quote = format!("{price}  /  {}d", hq.duration(room));
                                if !hq.busy() && c.funding() >= price {
                                    self.button(
                                        p,
                                        Action::Restore(room),
                                        format!("{verb}  {quote}"),
                                    );
                                } else {
                                    let text = if state == RoomStatus::Wrecked {
                                        format!("Wrecked  ·  {quote}")
                                    } else {
                                        quote
                                    };
                                    p.spawn(self.label(text, 14., SEAL, true));
                                }
                            }
                        }
                    });
                    rule(p);
                }
                self.dig_rows(p, c);
                if c.vatborn_research() != sim::city::Research::Missing
                    || c.heat_research() != sim::city::Research::Missing
                    || c.returnees().is_some()
                {
                    self.button(p, Action::Laboratory, "Field evidence");
                    // Keep ready orders one click away. Filed studies and
                    // background information live in the evidence file.
                    if matches!(c.vatborn_research(), sim::city::Research::Recovered(_)) {
                        self.vatborn_project(p, c);
                    }
                    if matches!(c.heat_research(), sim::city::Research::Recovered(_)) {
                        self.heat_project(p, c);
                    }
                }
                // Leave the advice out when orders need the room.
                let crowded = [c.vatborn_research(), c.heat_research()]
                    .iter()
                    .any(|r| matches!(r, sim::city::Research::Recovered(_)));
                let message = if let Some(e) = city.refusal {
                    explain(e).to_string()
                } else if let Some((order, _)) = hq.order(c.day()) {
                    format!(
                        "Crew assigned to {}. Work continues during missions.",
                        works_name(order)
                    )
                } else if Room::ALL
                    .iter()
                    .all(|r| hq.status(*r, c.day()) == RoomStatus::Open)
                {
                    "All four rooms restored. The archive requires separate clearance.".into()
                } else {
                    "Prices show funding and days. The workshop cuts two-day jobs to one day."
                        .into()
                };
                if !crowded || city.refusal.is_some() {
                    p.spawn(self.label(message, 15., INK, false));
                }
                if !crowded {
                    let advice = "Waiting advances all incident deadlines.";
                    p.spawn(self.label(advice, 14., SEAL, true));
                }
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: px(5),
                    ..row(6.)
                })
                .with_children(|p| {
                    self.control(p, Action::Wait, "Wait a day", None);
                    let review = c.senate_review();
                    let caption = if c.on_probation() {
                        "Probation"
                    } else if review.adverse() {
                        "Senate risk"
                    } else {
                        "Senate"
                    };
                    self.choice(
                        p,
                        Action::Senate,
                        format!("{caption} · Day {}", review.vote_day),
                        Some(Mark::Crest(Crest::Senate)),
                    );
                    self.button(p, Action::CaseBoard, "Case board");
                    self.button(p, Action::Staff, "Staff and outposts");
                    if let Some(notice) = allies::notice(c) {
                        self.button(p, Action::Factions, notice);
                    }
                    if let Some(offer) = lender::offer(c) {
                        self.button(p, Action::Lender, offer);
                    }
                    self.catalogue_button(p, city);
                    self.button(p, Action::Back, "City map");
                });
            });
    }

    pub(super) fn mail(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
        index: usize,
    ) {
        use sim::city::CityEvent::*;
        use sim::sites::{PANORAMA, PAX, SENATE};
        let c = &city.campaign;
        let event = city.news.get(index);
        let house = |f| (names.name(f), Mark::of(f));
        let desk = |name: &str| (name.into(), Some(Mark::Crest(Crest::Bureau)));
        let ((from, crest), stamp) = match event {
            Some(PatrolsEquipped(_)) => (desk("Field intelligence"), "WARNING"),
            Some(GearLost { .. }) => (desk("Bureau stores"), "WRITTEN OFF"),
            Some(LoanLost { item, .. }) => (
                allies::lender(*item).map_or(desk("Bureau stores"), house),
                "LOST",
            ),
            Some(LoanReturned(_)) => (desk("Bureau stores"), "RETURNED"),
            Some(ChalkSpread { .. }) => (desk("Field intelligence"), "WARNING"),
            Some(GearRecovered { .. }) => (desk("Bureau stores"), "RECEIVED"),
            Some(Reissued { .. }) => (desk("Bureau stores"), "ISSUED"),
            Some(TeamSent(order)) => (house(order.faction), "DEPLOYED"),
            Some(IncidentOpened {
                location,
                district,
                stance: Stance::Requested,
            }) => {
                let owner = c
                    .district(*district)
                    .map(|d| location.building().owner(d.owner));
                (
                    owner.map_or_else(|| desk("District office"), house),
                    "REQUEST",
                )
            }
            Some(IncidentOpened { .. }) => (desk("Field intelligence"), "UNINVITED"),
            Some(IncidentIgnored { owner, .. }) => (house(*owner), "TRANSFERRED"),
            Some(Testimony { .. }) => (desk("Bureau filing desk"), "TESTIMONY"),
            Some(CaptivesTaken { .. }) => (desk("Containment"), "HELD"),
            Some(PapersSeized { .. }) => (desk("Evidence office"), "SEIZED"),
            Some(CaptiveTalked { .. }) => (desk("Containment"), "STATEMENT"),
            Some(LoanRepaid { .. }) => (("Evenhand Household Credit".into(), None), "PAID"),
            Some(LoanMissed { .. }) => (("Evenhand Household Credit".into(), None), "OVERDUE"),
            Some(LenderTrace(_)) => (desk("Evidence office"), "RECEIVED"),
            Some(LenderProven) => (desk("Evidence office"), "PROVEN"),
            Some(LenderSecretOut) => (house(PANORAMA), "PRESS"),
            Some(LiveFindingFiled(_)) => (desk("Laboratory"), "FILED"),
            Some(SupportSettled { .. }) => (desk("Bureau filing desk"), "SETTLED"),
            Some(MissionDebriefed {
                faction,
                raid: Some(_),
                ..
            }) => (house(*faction), "PROTEST"),
            Some(MissionDebriefed { faction, .. }) => (house(*faction), "FILED"),
            Some(Expose { .. }) => (house(PANORAMA), "PRESS"),
            Some(InquiryOpened { .. } | InquiryClosed { .. }) => (house(PAX), "INQUIRY"),
            Some(SenateForecast(_)) => (house(SENATE), "FORECAST"),
            Some(SenateVote(_)) => (house(SENATE), "DECISION"),
            Some(GrantPaid { .. }) => (house(SENATE), "PAID"),
            Some(SpecimenFiled(_)) => (desk("Vatborn custody"), "FILED"),
            // The Returnees belong to no office.
            Some(ReturneesObserved) => (("The Returnees · 06:42".into(), None), "RECEIVED"),
            Some(PatientStabilised(_)) => (desk("The Early Ward · Suppression"), "STABLE"),
            Some(ScreeningFiled) => (desk("The Early Ward · Screening"), "FILED"),
            Some(BaselineFiled) => (desk("Exposure assessment"), "FILED"),
            Some(VatbornCatalogued | HeatOrganCatalogued) => (desk("Laboratory"), "FILED"),
            Some(GoodsSold(_)) => (desk("Bureau stores"), "PAID"),
            Some(HeatOrganRecovered(_) | SampleRecovered { .. }) => {
                (desk("Field recovery"), "RECEIVED")
            }
            Some(FindingLeaked { outpost, .. }) => (house(outpost.landlord()), "NOTED"),
            Some(ClinicTreated { .. }) => {
                (house(sim::outposts::Outpost::Clinic.landlord()), "NOTED")
            }
            Some(Payday { late, .. }) => (
                desk("Bureau accounts"),
                if *late { "OVERDRAWN" } else { "PAID" },
            ),
            Some(Evicted { outpost, .. }) => (house(outpost.landlord()), "EVICTED"),
            Some(FindingSoldOn { .. }) => (desk("Field intelligence"), "LEAKED"),
            Some(LicencePaid { .. }) => (desk("Licences"), "PAID"),
            Some(LicenceEnded { .. }) => (desk("Licences"), "ENDED"),
            Some(FriendMade(faction)) => (house(*faction), "FRIENDLY"),
            Some(FriendLost(faction)) => (house(*faction), "COOLED"),
            Some(RequestMade(request)) => (house(request.from), "REQUEST"),
            Some(RequestDone(faction)) => (house(*faction), "SETTLED"),
            Some(RequestBroken { faction, .. }) => (house(*faction), "NOTED"),
            Some(RequestWithdrawn(faction)) => (house(*faction), "WITHDRAWN"),
            Some(AllianceMade(faction)) => (house(*faction), "ALLIED"),
            Some(AllianceEnded { ally, .. }) => (house(*ally), "ENDED"),
            Some(FavourUsed { favour, .. }) => (house(favour.giver()), "SETTLED"),
            Some(PatternWithdrawn { maker, .. }) => (house(*maker), "WITHDRAWN"),
            Some(ResearchFiled(project)) => (desk(research::desk(project.track())), "FILED"),
            Some(GraftsKnown { .. }) => (house(sim::prototype_map::BIOTECH_HOUSE), "OBJECTION"),
            Some(ClueFiled { .. }) => (desk("Evidence office"), "RECEIVED"),
            Some(QuestionAnswered(_) | BoardFinished(_)) => (desk("Evidence office"), "FILED"),
            Some(FalseLead { .. }) => (desk("Evidence office"), "FALSE LEAD"),
            Some(RaidWarning(_)) => (desk("Porter’s lodge"), "WARNING"),
            Some(RaidersArrived(_)) => (desk("Porter’s lodge"), "AT THE DOOR"),
            Some(RaidCalledOff) => (desk("Porter’s lodge"), "NOTED"),
            Some(RaidOver { taken, .. }) => (
                desk("Porter’s lodge"),
                if *taken { "TAKEN" } else { "HELD" },
            ),
            Some(StaffKilled(_)) => (desk("Staff files"), "DECEASED"),
            Some(StaffWounded(_)) => (desk("Staff files"), "ON LEAVE"),
            Some(RoomWrecked(_)) => (desk("Office of Works"), "CLOSED"),
            Some(RoomOpened(_) | LevelDug(_) | BayBuilt { .. }) => {
                (desk("Office of Works"), "COMPLETE")
            }
            None => (desk("Registry"), "CLEAR"),
        };
        let w = (self.size.x - 32.).min(550.);
        commands
            .spawn((
                CityPanel,
                BlocksMap,
                GlobalZIndex(15),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(self.size.y * 0.12),
                    left: px((self.size.x - w) * 0.5),
                    width: px(w),
                    border: UiRect::top(px(9)),
                    padding: UiRect::all(px(24)),
                    ..column(13.)
                },
                BorderColor::all(GREEN),
                BackgroundColor(STOCK),
            ))
            .with_children(|p| {
                p.spawn(self.label(
                    format!(
                        "INCOMING     /     DAY {}         {} of {}",
                        c.day(),
                        (index + 1).min(city.news.len()),
                        city.news.len()
                    ),
                    15.,
                    GREEN,
                    true,
                ));
                rule(p);
                p.spawn(row(14.)).with_children(|p| {
                    if let Some(crest) = crest {
                        self.mark(p, crest, 56., WHITE);
                    }
                    p.spawn(column(4.)).with_children(|p| {
                        p.spawn(self.label(&from, 24., INK, true));
                        p.spawn(self.label(
                            "To the Director, Bureau of Civic Assurance",
                            16.,
                            INK,
                            false,
                        ));
                    });
                });
                p.spawn(self.label(
                    event.map_or_else(|| "No new correspondence.".into(), |e| letter(e, c, names)),
                    19.,
                    INK,
                    false,
                ));
                p.spawn((
                    Node {
                        border: UiRect::all(px(3)),
                        padding: UiRect::axes(px(11), px(3)),
                        align_self: AlignSelf::End,
                        ..default()
                    },
                    UiTransform::from_rotation(Rot2::radians(-0.082)),
                    BorderColor::all(SEAL),
                    children![self.label(stamp, 19., SEAL, true)],
                ));
                self.catalogue_note(p, city);
                rule(p);
                p.spawn(row(7.)).with_children(|p| {
                    if city.news.len() > 1 {
                        self.button(p, Action::Previous, "Previous");
                        self.button(p, Action::Next, "Next");
                    }
                    if let Some(
                        TeamSent(sim::factions::Deployment { location, .. })
                        | IncidentOpened { location, .. }
                        | MissionDebriefed { location, .. }
                        | IncidentIgnored { location, .. },
                    ) = event
                    {
                        self.button(p, Action::File(location.building()), "Open file");
                    }
                    if matches!(event, Some(SenateForecast(_) | SenateVote(_))) {
                        self.control(p, Action::Senate, "Senate review", None);
                    }
                    if let Some(RequestMade(request)) = event
                        && c.request(request.from).is_some()
                    {
                        self.button(p, Action::Faction(request.from), "Answer");
                    }
                    if matches!(event, Some(RaidersArrived(_))) && c.raid_today().is_some() {
                        self.button(p, Action::File(Building::Office), "Go to the door");
                    }
                    self.button(p, Action::Back, "City map");
                });
            });
    }
}

/// How the ledger names a work order.
fn works_name(order: sim::headquarters::Order) -> String {
    use sim::headquarters::Order;
    match order {
        Order::Restore(room) => room.name().into(),
        Order::Dig(depth) => format!("digging level {depth}"),
        Order::Build { depth, room, .. } => format!("a {} on level {depth}", room.name()),
    }
}

impl Layout {
    /// The levels dug below the house, the next dig and the first free bay.
    fn dig_rows(&self, p: &mut ChildSpawnerCommands, c: &Campaign) {
        use sim::headquarters::{BAYS, Level, Order};
        let hq = c.headquarters();
        let day = c.day();
        let affordable = |order: Order| !hq.busy() && c.funding() >= order.price();
        for depth in 1..=hq.depth() {
            let text = match hq.level(depth) {
                Some(Level::RecordsStack) => format!("L{depth}  Records stack"),
                Some(Level::Archive) => format!("L{depth}  Archive door  ·  Seal intact"),
                _ => {
                    let bays: Vec<&str> = (0..BAYS)
                        .map(|b| hq.bay(depth, b).map_or("empty", |r| r.name()))
                        .collect();
                    format!("L{depth}  {}", bays.join("  ·  "))
                }
            };
            p.spawn(self.label(text, 14., INK, false));
        }
        // Offer rooms for the shallowest free bay only, to keep the ledger short.
        if let Some(depth) = (1..=hq.depth()).find(|d| hq.free_bay(*d).is_some()) {
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(4),
                ..row(6.)
            })
            .with_children(|p| {
                for room in hq.buildable(depth) {
                    let Some(bay) = hq.free_bay(depth) else {
                        continue;
                    };
                    let order = Order::Build { depth, bay, room };
                    let quote = format!("{}  /  {}d", order.price(), hq.days(order));
                    if affordable(order) {
                        self.button(
                            p,
                            Action::Build(depth, room),
                            format!("L{depth} {}  {quote}", room.name()),
                        );
                    }
                }
            });
        }
        match (hq.order(day), hq.next_dig()) {
            (Some((Order::Dig(depth), left)), _) => {
                p.spawn(self.label(
                    format!("Digging level {depth}  ·  {} left", days_text(left)),
                    15.,
                    SEAL,
                    true,
                ));
            }
            (_, Some(order @ Order::Dig(depth))) => {
                let quote = format!("{}  /  {}d", order.price(), hq.days(order));
                if affordable(order) {
                    self.button(p, Action::Dig, format!("Dig level {depth}  {quote}"));
                } else {
                    p.spawn(self.label(format!("Dig level {depth}  {quote}"), 14., SEAL, true));
                }
            }
            _ => {}
        }
        rule(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_shortcuts_visit_each_populated_ring_in_the_district_then_return_to_civic_sites() {
        for ward in sim::city::prototype_districts() {
            let mut here = Building::all().find(|b| b.district() == ward.id).unwrap();
            let rings: std::collections::BTreeSet<_> = sim::sites::lots()
                .filter(|l| Building::Street(*l).district() == ward.id)
                .map(|l| l.ring())
                .collect();
            for ring in rings {
                here = next_ring(here).unwrap().0;
                assert_eq!(here.district(), ward.id);
                assert!(matches!(here, Building::Street(lot) if lot.ring()==ring));
            }
            let civic = next_ring(here).unwrap().0;
            assert_eq!(civic.district(), ward.id);
            assert!(!matches!(civic, Building::Street(_)));
        }
    }
}
