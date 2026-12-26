//! The city layer (ADRs 0015, 0033 and 0038): the campaign between missions.
//!
//! A `Campaign` holds what outlasts a mission: each district's heat (`heat::DistrictHeat`,
//! ADR 0012), district spread, city secrecy, the agency's funding, its standing with each faction, the incidents waiting
//! for an answer, and the city clock. The player can also order headquarters repairs.
//! Two actions advance time:
//!
//! - `wait`: let a day pass.
//! - `launch` a mission at a district with an incident, then `debrief` its report. The
//!   mission takes a day.
//!
//! A day passing (`end_day`) decays heat, pays the senate grant, hands incidents left
//! waiting too long to their site's owner (who handles them their own way, at a cost
//! in standing), counts down inquiries, and tries to open one case, or two on surge days.
//!
//! A debrief adds the mission's heat to its district, pays compensation and any cover-up, applies the
//! standing change, and makes heat's fallout real:
//!
//! - An exposé (Panorama) makes the senate cut the agency's funding.
//! - An inquiry (Pax Mutual) closes the district to the agency for some days. No
//!   incidents open there for the agency (Pax Mutual handles them), and the agency
//!   staying out lets its heat fall.
//!
//! The clock moves in whole days on the player's command, not in pausable real time
//! (ADR 0002). Days are counted in city ticks (`heat::HOURS_PER_DAY`), so a real-time
//! clock can drive the same `end_day` later.
//!
//! Every number is a placeholder in a named constant. The district roster
//! (`prototype_districts`) is a placeholder too: names, count and owners are open in the
//! design.

mod senate;
pub use senate::{
    CASES_PER_WIN, FORECAST_LEAD, QUARTER_DAYS, Quarter, SenateReview, SenateVote, Verdict,
};
mod bureau;
pub use bureau::Bench;
mod allies;
pub use allies::*;
mod captives;
mod foray;
mod friends;
pub use captives::*;
pub use foray::*;
pub use friends::*;
mod casework;
pub use casework::Link;
mod opening;
use crate::battle::taps::Lead;
pub use opening::{Changed, FIRST_LEAD_DAY, Finding, INSPECTORS, Inspector, OpeningFile};
mod service;
pub use service::{
    Commendation, Connection, Contact, Disposition, Distinction, FIRST_RESPONDER_PATIENTS, Helped,
    ServiceEntry, ServiceEvent, VETERAN_RETURNS, Volunteer,
};
mod questioning;
pub use questioning::*;
mod lender;
pub use lender::*;
mod sharing;
pub use sharing::*;
mod raids;
mod tips;
pub use raids::*;
pub use tips::*;
mod milestones;
pub use milestones::Milestone;
mod research;
pub use research::*;
mod web;
use std::collections::BTreeMap;
pub use web::{ProjectStatus, Supply};

use crate::boards::{Board, Clue};
use crate::crews::Crew;
use crate::disclosure::{Filing, Route, Support};
use crate::equipment::Item;
use crate::factions::{Deployment, Politics};
use crate::grid::FactionId;
use crate::headquarters::{Headquarters, Order, Room, RoomStatus};
use crate::heat::{DistrictHeat, DistrictId, Fallout, HOURS_PER_DAY};
use crate::issue::{Grade, Issue};
use crate::objectives::Task;
use crate::orchard::Party;
use crate::outposts::Outpost;
use crate::pressure::{self, Conditions, Pressure};
use crate::projects::Project;
use crate::prototype_map::{BIOTECH_HOUSE, DISTRICT_OWNER, POWER_UTILITY, WATER_MONOPOLY};
use crate::replay::Rng;
use crate::results::{Disclosure, MissionContext, MissionReport, Raid, Stance};
use crate::sites::{Building, Location};
use crate::soldiers::{Lineup, RECRUIT_COST, Roster, Soldier, SoldierId};

/// Bureau reputation at which a host overrides the seeded invitation.
pub const FRIENDLY: i32 = 6;
pub const HOSTILE: i32 = -6;

pub fn invitation(standing: i32) -> Option<Stance> {
    match standing {
        FRIENDLY.. => Some(Stance::Requested),
        ..=HOSTILE => Some(Stance::Uninvited),
        _ => None,
    }
}

/// Funding the agency starts with.
pub const START_FUNDING: i32 = 200;
/// Senate money paid at the end of every day.
pub const DAILY_GRANT: i32 = 10;
pub const VICTORY_PAYMENT: i32 = 20;
/// What the Ferrymen's crate is worth to the Bureau (ADR 0053).
pub const GOODS_FUNDS: i32 = 15;
/// Reduction in the base victory fee during public alarm.
pub const ALARM_CUT: i32 = 10;

pub(crate) fn current_fee(secrecy: u8) -> i32 {
    if secrecy <= pressure::PANIC_LEVEL {
        VICTORY_PAYMENT - ALARM_CUT
    } else {
        VICTORY_PAYMENT
    }
}
/// Elapsed days between attempts to open a second case.
pub const SURGE_INTERVAL: u64 = 2;

/// The two comparison cohorts isolate scheduling from the funding change.
/// An upgraded journal switches only after its last recorded day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pacing {
    Original,
    OverlapOnly,
    CurrentFrom(u64),
}
impl Pacing {
    fn overlap(self, day: u64) -> bool {
        match self {
            Self::Original => false,
            Self::OverlapOnly => true,
            Self::CurrentFrom(first) => day >= first,
        }
    }
}
const OLD_GRANT: i32 = 15;
/// City ticks (hours) a mission takes, from launch to debrief.
pub const MISSION_HOURS: u64 = HOURS_PER_DAY;
/// Days an incident waits for the agency before its site's owner deals with it.
pub const INCIDENT_DAYS: u32 = 2;
/// Standing lost with a site's owner when the agency leaves its incident unanswered.
pub const IGNORED_STANDING: i32 = -3;
/// Funding the senate cuts after a Panorama exposé.
pub const EXPOSE_FUNDING_CUT: i32 = 60;
/// Days a Pax Mutual inquiry keeps the agency out of a district.
pub const INQUIRY_DAYS: u32 = 3;
/// Incidents open at the start, so the first choice is a real one.
pub const OPENING_INCIDENTS: usize = 2;

/// A district on the city map: who owns it. Placeholder roster until districts live in
/// data files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct District {
    pub id: DistrictId,
    pub name: &'static str,
    pub owner: FactionId,
}

/// Four placeholder districts. The design proposes about 7, with names and owners open
/// (open-questions.md); these follow the ring sketch in world.md. The market ward's
/// owner is the prototype map's unnamed `DISTRICT_OWNER`.
pub fn prototype_districts() -> Vec<District> {
    vec![
        District {
            id: DistrictId(0),
            name: "Hub",
            owner: POWER_UTILITY,
        },
        District {
            id: DistrictId(1),
            name: "Reservoir ward",
            owner: WATER_MONOPOLY,
        },
        District {
            id: DistrictId(2),
            name: "Terrace ward",
            owner: BIOTECH_HOUSE,
        },
        District {
            id: DistrictId(3),
            name: "Market ward",
            owner: DISTRICT_OWNER,
        },
    ]
}

pub const BREACH_DAY: u64 = 10;
/// The first day a Borer can turn up, and how many ordinary cases there are to each one that
/// has it (ADR 0059).
pub const BORER_DAY: u64 = 8;
pub const BORER_ODDS: u64 = 4;
/// The same for a Husk (ADR 0060). A case never has two creatures.
pub const HUSK_DAY: u64 = 12;
pub const HUSK_ODDS: u64 = 4;
/// The same for a Murmuration (ADR 0061).
pub const MURMURATION_DAY: u64 = 5;
pub const MURMURATION_ODDS: u64 = 4;

/// The two Amarant incidents share a district and a single progression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Graft {
    Vatborn,
    Bulwark,
}

impl Graft {
    pub fn location(self) -> Location {
        match self {
            Self::Vatborn => Location::ISOLATION_WING,
            Self::Bulwark => Location::PACKING_BAY,
        }
    }
}

/// Something that needs the agency in a district.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incident {
    pub early_ward: Option<crate::battle::early_ward::Returnee>,
    pub third_shift: Option<crate::battle::shift::Brief>,
    pub two_taps: Option<Lead>,
    pub graft: Option<Graft>,
    pub contact: Option<Contact>,
    pub task: Task,
    pub team: Option<FactionId>,
    pub location: Location,
    /// Whether the site's owner asked for the agency, or the agency found it.
    pub stance: Stance,
    /// Days left before the owner deals with it without the agency. At least 1.
    pub days_left: u32,
}

/// Historical dispatch rules travel with the mission, including resumed attempts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseRules {
    Original,
    Coverage,
    Teams {
        visitor: crate::factions::Cooperation,
        host: crate::factions::Cooperation,
    },
}

impl ResponseRules {
    pub const CURRENT: Self = Self::Teams {
        visitor: crate::factions::Cooperation::Open,
        host: crate::factions::Cooperation::Open,
    };
}

/// A mission the player has launched and not yet debriefed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissionPlan {
    /// The first case, with the party it takes. `None` for every later mission.
    pub opening: Option<Party>,
    /// Who works below. Only Two Taps and The Third Shift show them (ADR 0054).
    pub changed: Changed,
    pub graft: Option<Graft>,
    /// The office itself, when raiders are at the door.
    pub raid: Option<crate::office::Defence>,
    pub response: ResponseRules,
    pub early_ward: Option<crate::battle::early_ward::Returnee>,
    pub third_shift: Option<crate::battle::shift::Brief>,
    pub two_taps: Option<Lead>,
    pub contact: Option<Contact>,
    pub stoker: Option<StokerIntel>,
    pub large_stoker: bool,
    pub conditions: Option<Conditions>,
    /// Who sent the patrol and how it is equipped (ADR 0022). `None` for a scripted case,
    /// or a dispatch from before this rule: one pistol and nobody turned.
    pub issue: Option<Issue>,
    /// The gang or private force on the ground (ADR 0053). `None` for the opening, a
    /// standalone trial, or a dispatch from before they had names.
    pub crew: Option<Crew>,
    /// Whether the dead drop their gear and the stores feel it (ADR 0024). False for the
    /// opening, a standalone trial, or a dispatch from before this rule.
    pub salvage: bool,
    /// Whether the squad starts in pairs by turn order (ADR 0037). False for the opening,
    /// a standalone trial, or a dispatch from before this rule.
    pub spread: bool,
    /// Whether the Ferrymen come for a crate (ADR 0053). False for every other group, or a
    /// dispatch from before this rule.
    pub goods: bool,
    /// What allies arranged for it (ADR 0057).
    pub aid: Aid,
    /// Whether one of the Old Garrison has a breaching charge (ADR 0053). False for every
    /// other group, or a dispatch from before this rule.
    pub breach: bool,
    /// Whether a Borer takes one of the patrol's places (ADR 0059). False for a scripted
    /// case, or a dispatch from before this rule.
    pub borer: bool,
    /// The same for a Husk (ADR 0060).
    pub husk: bool,
    /// The same for a Murmuration (ADR 0061).
    pub murmuration: bool,
    pub lineup: Option<Lineup>,
    pub city_seed: u64,
    pub task: Task,
    pub team: Option<FactionId>,
    pub location: Location,
    pub district: DistrictId,
    /// The mission's politics, for `results::mission_report`.
    pub context: MissionContext,
    /// The district's heat at launch: the mission's starting scrutiny
    /// (`replay::SimState::mission`).
    pub heat: u32,
    /// The mission's seed, drawn from the campaign so a campaign replays exactly.
    pub seed: u64,
}

/// What happened in the city, for the player to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CityEvent {
    SenateForecast(SenateReview),
    SenateVote(SenateVote),
    /// Enemies taken alive reached headquarters.
    CaptivesTaken {
        count: u32,
    },
    /// A person in the cells named whoever hired them. The statement is on file.
    CaptiveTalked {
        accused: FactionId,
        recipient: FactionId,
    },
    /// A raid found papers that prove what `accused` did to `recipient`.
    PapersSeized {
        accused: FactionId,
        recipient: FactionId,
    },
    /// The Bureau paid back what it borrowed.
    LoanRepaid {
        amount: i32,
    },
    /// The Bureau could not pay on the day. The loan is what it owes now.
    LoanMissed {
        loan: Loan,
        /// Whether the Tallymen will come about it.
        collectors: bool,
    },
    /// Something points from Evenhand to the Tallymen.
    LenderTrace(Trace),
    LenderProven,
    /// The city learned that the Bureau knew and said nothing.
    LenderSecretOut,
    /// Watching a live creature gave the second finding of its study.
    LiveFindingFiled(LiveFinding),
    /// Items the stores count that did not come back from a mission.
    GearLost {
        item: Item,
        count: u32,
    },
    /// An ally's secret technology did not come back, and its owner takes it badly.
    LoanLost {
        item: Item,
        standing: i32,
    },
    /// The Vatborn on loan was killed.
    VatbornLost {
        standing: i32,
    },
    /// Secret technology went back to its owner with the alliance.
    LoanReturned(Item),
    /// Items the Bureau did not own before.
    GearRecovered {
        item: Item,
        count: u32,
    },
    /// The stores could no longer cover what this agent carries, so they got ordinary issue.
    Reissued {
        agent: SoldierId,
        lost: Item,
    },
    /// A letter: raiders come tomorrow for this, unless it is gone by then.
    RaidWarning(Target),
    /// A friend let something slip (ADR 0057).
    TipOff {
        from: FactionId,
        tip: Tip,
    },
    /// What they wanted is no longer here.
    RaidCalledOff,
    RaidersArrived(Target),
    RaidOver {
        target: Target,
        taken: bool,
    },
    StaffKilled(SoldierId),
    StaffWounded(SoldierId),
    RoomWrecked(Room),
    /// Patrols across the city carry better gear from today.
    PatrolsEquipped(Grade),
    SpecimenFiled(SpecimenChoice),
    ScreeningFiled,
    PatientStabilised(crate::civilians::CivilianId),
    ReturneesObserved,
    BaselineFiled,
    /// The first body of a creature reached headquarters and opened its study.
    SampleRecovered {
        study: Project,
        district: DistrictId,
    },
    ResearchFiled(Project),
    /// A project finished in a leased room, so its landlord has read the results.
    FindingLeaked {
        project: Project,
        outpost: Outpost,
        secrecy: u8,
    },
    /// The leased clinic treated agents from the case just filed, and kept notes.
    ClinicTreated {
        count: u32,
        secrecy: u8,
    },
    /// The week's wages and rent. When rent leaves the Bureau in debt, it counts as late.
    Payday {
        wages: i32,
        rent: i32,
        late: bool,
    },
    /// A landlord took a room back, along with any work in it.
    Evicted {
        outpost: Outpost,
        work: Option<Project>,
    },
    /// The faction that was given a finding sold it to another.
    FindingSoldOn {
        finding: Knowledge,
        seller: FactionId,
        buyer: FactionId,
    },
    /// The week's fee for using a finding.
    LicencePaid {
        finding: Knowledge,
        holder: FactionId,
        amount: i32,
    },
    /// The holder sold the finding on, or no longer deals with the Bureau.
    LicenceEnded {
        finding: Knowledge,
        holder: FactionId,
    },
    /// House Amarant learned what the Bureau made from its Vatborn.
    GraftsKnown {
        standing: i32,
    },
    /// Evidence for a case board arrived.
    ClueFiled {
        clue: Clue,
        district: DistrictId,
    },
    QuestionAnswered(Link),
    /// A link did not hold. Spread rose where its evidence came from.
    FalseLead {
        link: Link,
        district: DistrictId,
    },
    BoardFinished(Board),
    VatbornCatalogued,
    HeatOrganRecovered(DistrictId),
    /// The Bureau sold the crate that the Ferrymen came for.
    GoodsSold(i32),
    /// What an ally lent made a district worse (ADR 0057).
    SecretSpread {
        district: DistrictId,
        amount: u8,
    },
    /// Warding chalk made its district worse (ADR 0058).
    ChalkSpread {
        district: DistrictId,
        amount: u8,
    },
    HeatOrganCatalogued,
    TeamSent(Deployment),
    RoomOpened(Room),
    /// The crew finished digging the level at this depth below the house.
    LevelDug(u8),
    /// A room opened in a bay below the house.
    BayBuilt {
        depth: u8,
        room: Room,
    },
    /// A faction became friendly, and now gives the Bureau better terms (ADR 0057).
    FriendMade(FactionId),
    /// A faction is no longer friendly. Full price from today.
    FriendLost(FactionId),
    /// A maker took back the licence for its pattern.
    PatternWithdrawn {
        pattern: Project,
        maker: FactionId,
    },
    /// A faction wants something, to become an ally or for a favour it did (ADR 0057).
    RequestMade(Request),
    /// The Bureau did what an ally wanted.
    RequestDone(FactionId),
    RequestBroken {
        faction: FactionId,
        how: Broken,
        standing: i32,
    },
    /// A faction no longer wants what it asked for.
    RequestWithdrawn(FactionId),
    AllianceMade(FactionId),
    AllianceEnded {
        ally: FactionId,
        how: Parting,
    },
    /// A favour that was waiting helped with a report, and saved this much.
    FavourUsed {
        favour: Favour,
        saved: i32,
    },
    /// A new incident needs the agency.
    IncidentOpened {
        location: Location,
        district: DistrictId,
        stance: Stance,
    },
    /// The agency left an incident too long; the owner dealt with it.
    IncidentIgnored {
        location: Location,
        district: DistrictId,
        owner: FactionId,
        standing: i32,
    },
    /// A mission was debriefed.
    MissionDebriefed {
        raid: Option<Raid>,
        payment: i32,
        location: Location,
        district: DistrictId,
        heat_added: u32,
        disclosure: Disclosure,
        cover_up_paid: i32,
        compensation: i32,
        faction: FactionId,
        standing: i32,
    },
    Testimony {
        route: Route,
        host: FactionId,
    },
    SupportSettled {
        support: Support,
        saved: i32,
    },
    /// Panorama ran an exposé and the senate cut funding.
    Expose {
        district: DistrictId,
        funding_cut: i32,
    },
    /// Pax Mutual opened an inquiry: the district is closed to the agency.
    InquiryOpened {
        district: DistrictId,
        days: u32,
    },
    /// An inquiry ended; the agency may work in the district again.
    InquiryClosed {
        district: DistrictId,
    },
    /// The senate paid the daily grant.
    GrantPaid {
        amount: i32,
    },
}

/// Why the campaign refused a command. A refused command changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CityError {
    /// A captive has nowhere to stay: settle it before the day goes on.
    NoCell,
    /// No such captive, or that choice is not open for it.
    NoCaptive,
    /// Only an ally does favours.
    NotAllied,
    /// The ally has yet to be paid back for the last favour.
    FavourOwed,
    /// There is nothing for the favour to help with.
    NoUse,
    /// The faction has asked for nothing, or it can't be handed over now.
    NoRequest,
    /// Evenhand has nothing to offer, or the Bureau owes it nothing.
    NoLoan,
    /// The lender's link to the Tallymen is not proven, or has been dealt with.
    NoVerdict,
    /// Someone has already given us everything this captive could.
    NothingToLearn,
    /// A creature is watched only once its body has been studied.
    StudyFirst,
    /// No such statement, or it cannot be used that way.
    NoStatement,
    NoTestimony,
    InvalidCustody,
    LabClosed,
    NoSample,
    NoLinkedPatient,
    RosterFull,
    NoReadySoldiers,
    WrongSquad,
    OutOfStock,
    /// A heavy gun has the second belt slot, or the agent already has a gag order.
    NoRoom,
    /// Nobody sells it, or the Bureau already makes its own.
    NotForSale,
    /// The maker will not deal with the Bureau at this standing.
    SupplierRefuses,
    /// Research has to make the item first.
    NotInvented,
    /// Only an agent who is ready for duty can have muscle grafts, and only once.
    NotFit,
    /// The project is finished, under way or not open yet.
    NoProject,
    /// The Bureau has already been paid for the finding.
    AlreadyShared,
    /// That faction will not take the finding, or has nothing to give for it.
    NoTrade,
    WorkshopClosed,
    /// The evidence office tests one link at a time.
    EvidenceBusy,
    /// The question, the evidence or the pairing is not open.
    NoLink,
    /// Nobody by that name is applying, or on the payroll.
    NoApplicant,
    /// Every post for professionals is filled.
    NoPost,
    /// The room is not ours, or there are as many leases as the Bureau can run.
    NoLease,
    /// The landlord wants nothing to do with the Bureau at this standing.
    LandlordRefuses,
    /// Work is still going on in the leased room.
    OutpostBusy,
    /// The engineers finish one project before they start another.
    EngineersBusy,
    InsufficientFunds,
    RoomUnavailable,
    CrewBusy,
    /// No district has that id.
    UnknownDistrict,
    /// The district has no incident to answer.
    NoIncident,
    /// A Pax Mutual inquiry keeps the agency out of the district.
    DistrictClosed,
    /// The building has a case open. Answer that instead of raiding it.
    CaseOpen,
    /// The owner was raided lately and is watching for another.
    OnAlert,
    /// The Bureau can already make everything in the strongroom.
    NothingToTake,
    /// Raiders are at the office door: nothing else can happen until they are dealt with.
    RaidersAtDoor,
    /// A mission is already under way: debrief it first.
    MissionUnderway,
    /// There is no mission to debrief.
    NoMission,
    /// The mission has not ended.
    MissionUnfinished,
}

/// Latest disposition at an address. The record survives the daily news cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiteRecord {
    pub task: Task,
    pub team: Option<FactionId>,
    pub location: Location,
    pub day: u64,
    pub outcome: Option<crate::battle::Outcome>,
    pub damage: u32,
}

impl MissionPlan {
    pub fn start(self) -> crate::replay::SimState {
        if let Some(party) = self.opening {
            return crate::orchard::campaign_search(party);
        }
        if let Some(defence) = self.raid {
            let mut state = self.prepare(defence.start(self.seed));
            state.arm_raiders(self.issue);
            return state;
        }
        if let Some(person) = self.early_ward {
            return self.prepare(crate::battle::early_ward::hospital(
                person, self.seed, self.heat,
            ));
        }
        if let Some(brief) = self.third_shift {
            return self.prepare(crate::battle::shift::excavation(
                self.changed,
                brief,
                self.seed,
                self.heat,
            ));
        }
        if let Some(lead) = self.two_taps {
            return self.prepare(crate::battle::taps::concourse(
                self.changed,
                lead,
                self.seed,
                self.heat,
            ));
        }
        let build = if self.response != ResponseRules::Original {
            Location::operation_in
        } else {
            Location::fitted
        };
        let state = build(
            self.location,
            self.city_seed,
            self.context.district_owner,
            self.heat,
            self.seed,
            self.task,
            self.team,
        );
        let mut state = self.prepare(state);
        if let ResponseRules::Teams { visitor, host } = self.response {
            state.deploy_teams(self.location, self.context.district_owner, visitor, host);
            // Earlier dispatches met unarmed patrols.
            state.arm_patrol(self.issue, self.seed);
        }
        state.reinforce(self.aid);
        state
    }
    /// Replay an opening recorded before the lift shutters were solid.
    pub fn start_unguarded_opening(self) -> crate::replay::SimState {
        if self.opening == Some(Party::Six) {
            crate::orchard::unguarded_campaign_search()
        } else {
            self.start()
        }
    }
    /// Layout 3 recordings made before civilians committed to an exit.
    pub fn start_with_legacy_exits(self) -> crate::replay::SimState {
        let mut state = self.start().without_cover_seeking();
        state.set_persistent_exits(false);
        state
    }
    /// Replay the original interactive layouts before route-based placement.
    pub fn start_layout_two(self) -> crate::replay::SimState {
        let mut state = self.location.unfitted(
            self.city_seed,
            self.context.district_owner,
            self.heat,
            self.seed,
            self.task,
            self.team,
        );
        state.furnish(self.location, false);
        self.prepare(state)
    }
    /// Playback of layouts recorded before interactive terrain.
    pub fn start_legacy(self) -> crate::replay::SimState {
        let mut state = self.location.unfitted(
            self.city_seed,
            self.context.district_owner,
            self.heat,
            self.seed,
            self.task,
            self.team,
        );
        state.legacy_terrain();
        self.prepare(state)
    }
    /// A case with its own cast.
    fn is_scripted(self) -> bool {
        self.graft.is_some()
            || self.early_ward.is_some()
            || self.third_shift.is_some()
            || self.two_taps.is_some()
    }

    // Install permanent pools and fixtures before district flooding adds spills.
    fn prepare(self, mut state: crate::replay::SimState) -> crate::replay::SimState {
        if let Some(lineup) = self.lineup {
            state.deploy_as(lineup, self.spread);
        }
        if self.salvage {
            state.count_gear();
        }
        state.arrange(self.aid);
        if let Some(graft) = self.graft {
            state.field_graft(graft);
        }
        if self.borer {
            state.field_borer();
        }
        if self.husk {
            state.field_husk();
        }
        if self.murmuration {
            state.field_murmuration();
        }
        state.prepare(
            self.conditions,
            self.stoker.map(|intel| (intel, self.large_stoker)),
        );
        state.restart_encounters();
        state.name_patrol(self.crew);
        if self.goods {
            state.place_goods();
        }
        if self.breach {
            state.issue_charge();
        }
        state
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Campaign {
    senate: senate::Senate,
    next_ward: u64,
    next_shift: u64,
    next_lead: u64,
    pre_contract_days: u64,
    pre_team_days: u64,
    opening: Option<OpeningFile>,
    pacing: Pacing,
    city_seed: u64,
    politics: Politics,
    headquarters: Headquarters,
    roster: Roster,
    casebook: service::Casebook,
    pressure: Pressure,
    support: Option<Support>,
    escape_from: u64,
    breach_from: u64,
    next_graft: Option<Graft>,
    vatborn_research: Research,
    returnees_due: Option<u64>,
    screening: Research,
    suppression: Suppression,
    assessment: Research,
    heat_research: HeatResearch,
    web: web::Web,
    bureau: bureau::Bureau,
    friends: friends::Friends,
    allies: allies::Allies,
    audiences: BTreeMap<Knowledge, Audience>,
    casework: casework::Casework,
    captives: Vec<Held>,
    raids: raids::Raids,
    tips: tips::Tips,
    questions: questioning::Questions,
    lender: lender::Lender,
    next_captive: u32,
    creatures: crate::catalogue::Files,
    milestones: BTreeMap<Milestone, u64>,
    districts: Vec<District>,
    heat: DistrictHeat,
    funding: i32,
    standing: BTreeMap<FactionId, i32>,
    incidents: BTreeMap<DistrictId, Incident>,
    records: BTreeMap<Building, SiteRecord>,
    /// Districts under a Pax Mutual inquiry, with the days it has left.
    closed: BTreeMap<DistrictId, u32>,
    /// Factions the Bureau raided, with the day they let their guard down.
    alerts: BTreeMap<FactionId, u64>,
    mission: Option<MissionPlan>,
    rng: Rng,
}

/// Tests, standalone sections and saves from before each campaign had its own seed.
pub const PROTOTYPE_SEED: u64 = 1;
impl Campaign {
    /// A new campaign over `districts`, with `OPENING_INCIDENTS` incidents open.
    pub fn new(districts: Vec<District>, seed: u64) -> (Self, Vec<CityEvent>) {
        Self::with_pacing(districts, seed, Pacing::CurrentFrom(1))
    }

    pub fn with_pacing(
        districts: Vec<District>,
        seed: u64,
        pacing: Pacing,
    ) -> (Self, Vec<CityEvent>) {
        let mut campaign = Self::empty(districts, seed, pacing, Roster::new(seed));
        let mut events = Vec::new();
        campaign.first_calls(&mut events);
        (campaign, events)
    }

    /// Replay old assignments and escorts, including any unfinished dispatch.
    pub fn preserve_pre_contract_days(&mut self, days: u64) {
        self.pre_contract_days = days;
        self.pre_team_days = days;
    }

    pub fn preserve_pre_team_days(&mut self, days: u64) {
        self.pre_team_days = days.max(self.pre_contract_days);
    }

    fn empty(districts: Vec<District>, seed: u64, pacing: Pacing, roster: Roster) -> Self {
        Self {
            next_ward: 0,
            senate: senate::Senate::default(),
            next_shift: 0,
            next_lead: FIRST_LEAD_DAY,
            pre_contract_days: 0,
            pre_team_days: 0,
            opening: None,
            pacing,
            city_seed: seed,
            politics: Politics::default(),
            headquarters: Headquarters::default(),
            casebook: service::Casebook::new(&roster),
            roster,
            pressure: Pressure::default(),
            escape_from: ESCAPE_DAY,
            breach_from: BREACH_DAY,
            next_graft: Some(Graft::Vatborn),
            vatborn_research: Research::Missing,
            returnees_due: None,
            screening: Research::Missing,
            suppression: Suppression::Awaiting,
            assessment: Research::Missing,
            heat_research: HeatResearch::Missing,
            web: web::Web::default(),
            bureau: bureau::Bureau::default(),
            friends: friends::Friends::default(),
            allies: allies::Allies::default(),
            audiences: BTreeMap::new(),
            casework: casework::Casework::default(),
            captives: Vec::new(),
            raids: raids::Raids::default(),
            tips: tips::Tips::default(),
            questions: questioning::Questions::default(),
            lender: lender::Lender::default(),
            next_captive: 0,
            creatures: Default::default(),
            milestones: BTreeMap::new(),
            districts,
            heat: DistrictHeat::new(),
            funding: START_FUNDING,
            standing: BTreeMap::new(),
            support: None,
            incidents: BTreeMap::new(),
            records: BTreeMap::new(),
            closed: BTreeMap::new(),
            alerts: BTreeMap::new(),
            mission: None,
            rng: Rng::new(seed),
        }
    }

    /// Preserve the incident schedule already seen in a migrated campaign.
    pub fn preserve_escape_from(&mut self, day: u64) {
        self.escape_from = day.max(ESCAPE_DAY);
    }

    /// Keep the dispatch history of journals that predate the Bulwark.
    pub fn preserve_breach_from(&mut self, day: u64) {
        self.breach_from = day.max(BREACH_DAY);
    }

    fn first_calls(&mut self, events: &mut Vec<CityEvent>) {
        for _ in 0..OPENING_INCIDENTS {
            self.open_incident(events);
        }
    }

    /// The prototype campaign: the placeholder districts and a fixed seed.
    pub fn prototype() -> (Self, Vec<CityEvent>) {
        Self::new(prototype_districts(), PROTOTYPE_SEED)
    }

    pub fn districts(&self) -> &[District] {
        &self.districts
    }

    pub fn district(&self, id: DistrictId) -> Option<District> {
        self.districts.iter().copied().find(|d| d.id == id)
    }

    pub fn heat(&self, district: DistrictId) -> u32 {
        self.heat.heat(district)
    }

    pub fn headquarters(&self) -> &Headquarters {
        &self.headquarters
    }
    /// Pay once on approval. Failed orders spend neither time nor funding.
    pub fn restore(&mut self, room: Room) -> Result<(), CityError> {
        self.commission_works(Order::Restore(room))
    }
    /// Dig the next level below the house.
    pub fn dig(&mut self) -> Result<(), CityError> {
        self.crew_free()?;
        let order = self
            .headquarters
            .next_dig()
            .ok_or(CityError::RoomUnavailable)?;
        self.commission_works(order)
    }
    /// Build a room in the first free bay of a dug level.
    pub fn build(&mut self, depth: u8, room: Room) -> Result<(), CityError> {
        self.crew_free()?;
        self.commission_works(self.bay_order(depth, room)?)
    }
    fn bay_order(&self, depth: u8, room: Room) -> Result<Order, CityError> {
        let bay = self
            .headquarters
            .free_bay(depth)
            .ok_or(CityError::RoomUnavailable)?;
        Ok(Order::Build { depth, bay, room })
    }
    /// Replay a laboratory paid for before the price fell. Only the house can need repair.
    pub fn replay_legacy_lab(&mut self, depth: Option<u8>) -> Result<(), CityError> {
        let room = Room::Laboratory;
        let order = match depth {
            Some(d) => self.bay_order(d, room)?,
            None => Order::Restore(room),
        };
        let repair = depth.is_none() && self.headquarters.wrecked(room);
        let price = if repair { 90 / 2 } else { 90 };
        self.commission_at_price(order, price)
    }
    /// All ordinary HQ orders pause at the door. Dispatch and standing aside
    /// have their own checks so the player can always resolve the raid.
    fn office_available(&self) -> Result<(), CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        self.door_clear()
    }

    fn crew_free(&self) -> Result<(), CityError> {
        self.office_available()?;
        if self.headquarters.busy() {
            return Err(CityError::CrewBusy);
        }
        Ok(())
    }
    fn commission_works(&mut self, order: Order) -> Result<(), CityError> {
        self.commission_at_price(order, self.headquarters.price(order))
    }
    fn commission_at_price(&mut self, order: Order, price: i32) -> Result<(), CityError> {
        self.crew_free()?;
        if !self.headquarters.allows(order, self.day()) {
            return Err(CityError::RoomUnavailable);
        }
        if self.funding < price {
            return Err(CityError::InsufficientFunds);
        }
        self.headquarters.start(order, self.day());
        self.funding -= price;
        Ok(())
    }

    pub fn conditions(&self, id: DistrictId) -> Conditions {
        self.pressure.conditions(id)
    }
    pub fn secrecy(&self) -> u8 {
        self.pressure.secrecy()
    }
    pub fn press_threshold(&self) -> u32 {
        Conditions {
            secrecy: self.secrecy(),
            spread: 0,
        }
        .press_at()
    }
    pub fn aid_available(&self) -> bool {
        self.mission.is_none() && self.roster.members().is_empty() && self.funding < RECRUIT_COST
    }
    pub fn aid_due(&self) -> bool {
        self.pressure.aid_due
    }
    pub fn start_operation(&self, plan: MissionPlan) -> crate::replay::SimState {
        if plan.raid.is_some() {
            // There is nowhere to withdraw to.
            return plan.start();
        }
        plan.start()
            .with_extraction(self.roster.recovery_target(plan.district))
    }
    pub fn roster(&self) -> &Roster {
        &self.roster
    }
    pub fn recruit(&mut self) -> Result<Soldier, CityError> {
        self.hire(self.roster.candidate(self.day()), true)
    }

    /// Replay an appointment with a biography but no occupational knack.
    pub fn recruit_before_career_knacks(&mut self) -> Result<Soldier, CityError> {
        self.hire(self.roster.applicant(self.day(), false), true)
    }

    /// Reconstruct hires recorded before the introduction of starting bonuses.
    pub fn recruit_legacy(&mut self) -> Result<Soldier, CityError> {
        self.hire(self.roster.legacy_candidate(self.day()), false)
    }

    fn hire(&mut self, offer: Option<Soldier>, introduce: bool) -> Result<Soldier, CityError> {
        self.office_available()?;
        let candidate = offer.ok_or(CityError::RosterFull)?;
        if self.aid_available() {
            self.pressure.aid_due = true;
            self.add_standing(crate::sites::SENATE, pressure::AID_STANDING);
        } else if self.funding < RECRUIT_COST {
            return Err(CityError::InsufficientFunds);
        } else {
            self.funding -= RECRUIT_COST;
        }
        self.casebook.join(candidate.id, self.day(), introduce);
        self.roster.enlist(candidate, self.day());
        Ok(candidate)
    }

    pub fn funding(&self) -> i32 {
        self.funding
    }

    /// Relations between outside parties are independent of Bureau standing.
    pub fn relation(&self, a: FactionId, b: FactionId) -> i8 {
        self.politics.relation(a, b)
    }
    pub fn standing(&self, faction: FactionId) -> i32 {
        self.standing.get(&faction).copied().unwrap_or(0)
    }

    /// Every faction with standing other than 0, in id order.
    pub fn standings(&self) -> impl Iterator<Item = (FactionId, i32)> + '_ {
        self.standing
            .iter()
            .filter(|(_, s)| **s != 0)
            .map(|(f, s)| (*f, *s))
    }

    pub fn incident(&self, district: DistrictId) -> Option<Incident> {
        if district == Location::OFFICE.building().district()
            && let Some(raid) = self.raid_case()
        {
            return Some(raid);
        }
        self.incidents.get(&district).copied()
    }

    /// Days left on a district's inquiry, if it has one.
    pub fn closed_for(&self, district: DistrictId) -> Option<u32> {
        self.closed
            .get(&district)
            .copied()
            .filter(|_| self.raid_today().is_none())
    }

    pub fn record(&self, building: Building) -> Option<SiteRecord> {
        self.records.get(&building).copied()
    }

    pub fn mission(&self) -> Option<MissionPlan> {
        self.mission
    }

    /// The day of the campaign, from 1.
    pub fn day(&self) -> u64 {
        self.heat.hours() / HOURS_PER_DAY + 1
    }

    /// Before Senate aid and the separate hearing deduction. Read the
    /// current secrecy before a filing can change it.
    pub fn victory_fee(&self) -> i32 {
        if matches!(self.pacing,Pacing::CurrentFrom(first) if self.day()>=first) {
            current_fee(self.secrecy())
        } else {
            VICTORY_PAYMENT
        }
    }

    /// Let a day pass without a mission.
    pub fn wait(&mut self) -> Result<Vec<CityEvent>, CityError> {
        self.office_available()?;
        self.cells_ready()?;
        Ok(self.pass_day(true))
    }
    /// Old journal entries keep their original grant and incident sequence.
    pub fn wait_legacy(&mut self) -> Result<Vec<CityEvent>, CityError> {
        self.office_available()?;
        Ok(self.pass_day(false))
    }

    fn pass_day(&mut self, modern: bool) -> Vec<CityEvent> {
        let events = self.end_day(HOURS_PER_DAY, modern, None);
        self.remember(&events);
        events
    }

    /// Send the squad to answer the incident in `district`. The incident is taken; the
    /// mission runs until `debrief`.
    pub fn launch(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.launch_current(district, Some)?;
        self.equip_patrol()
    }

    /// Resolve IDs against the live roster, never accepting stats from a caller.
    pub fn launch_with_squad(
        &mut self,
        district: DistrictId,
        ids: &[crate::soldiers::SoldierId],
    ) -> Result<MissionPlan, CityError> {
        let chosen = self.roster.selected(self.day(), ids);
        self.launch_current(district, |_| chosen)?;
        self.equip_patrol()
    }

    /// Journals through v30 recorded a chosen squad with the standard issue.
    pub fn launch_pre_loadouts(
        &mut self,
        district: DistrictId,
        ids: &[crate::soldiers::SoldierId],
    ) -> Result<MissionPlan, CityError> {
        let chosen = self.roster.selected(self.day(), ids);
        self.launch_current(district, |_| chosen.map(Lineup::pre_loadouts))
    }

    /// Journals through v34 recorded a chosen squad with empty belts.
    pub fn launch_pre_belts(
        &mut self,
        district: DistrictId,
        ids: &[crate::soldiers::SoldierId],
    ) -> Result<MissionPlan, CityError> {
        let chosen = self.roster.selected(self.day(), ids);
        self.launch_current(district, |_| chosen.map(Lineup::pre_belts))
    }

    fn launch_current(
        &mut self,
        district: DistrictId,
        prepare: impl FnOnce(Lineup) -> Option<Lineup>,
    ) -> Result<MissionPlan, CityError> {
        let mut plan = self.dispatch(district, prepare, true, self.stoker_intel(district))?;
        if plan.stoker.is_some() {
            plan.large_stoker = true;
            self.mission = Some(plan);
        }
        Ok(plan)
    }

    /// Unselected v13 and v14 dispatches could include a large Stoker, but only four agents.
    pub fn launch_pre_selection(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.launch_current(district, |l| l.pre_selection().pre_fieldcraft())
    }

    /// Recorded dispatches through v12 keep the original single-cell patrol.
    pub fn launch_pre_large(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.dispatch(
            district,
            |l| l.pre_selection().pre_fieldcraft(),
            true,
            self.stoker_intel(district),
        )
    }

    /// v10 fielded Stokers without specialist milestones.
    pub fn launch_pre_specialists(
        &mut self,
        district: DistrictId,
    ) -> Result<MissionPlan, CityError> {
        self.dispatch(
            district,
            |l| l.pre_selection().pre_specialists(),
            true,
            self.stoker_intel(district),
        )
    }

    /// Campaign v9 and earlier never fielded a Stoker.
    pub fn launch_pre_research(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.dispatch(
            district,
            |l| l.pre_selection().pre_specialists(),
            true,
            None,
        )
    }
    /// Campaign v8 tracked the original four knacks only.
    pub fn launch_pre_spotting(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.dispatch(district, |l| l.pre_selection().pre_spotting(), true, None)
    }
    /// Campaign v7 has pressure and proficiency, but no knack milestones.
    pub fn launch_pre_knacks(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.dispatch(district, |l| l.pre_selection().pre_knacks(), true, None)
    }

    /// Restore staffed campaign v6 attempts without adding investigation or pressure.
    pub fn launch_pre_pressure(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        self.dispatch(district, |l| l.pre_selection().pre_knacks(), false, None)
    }

    /// Staffed attempts from campaign v5 predate mode-specific growth.
    pub fn launch_pre_proficiency(
        &mut self,
        district: DistrictId,
    ) -> Result<MissionPlan, CityError> {
        self.dispatch(
            district,
            |l| l.pre_selection().pre_proficiency(),
            false,
            None,
        )
    }

    fn dispatch(
        &mut self,
        district: DistrictId,
        prepare: impl FnOnce(Lineup) -> Option<Lineup>,
        modern: bool,
        stoker: Option<StokerIntel>,
    ) -> Result<MissionPlan, CityError> {
        if self.mission.is_some() {
            return Err(CityError::MissionUnderway);
        }
        let raid = self.raid_today();
        if raid.is_none() {
            self.cells_ready()?;
        }
        if self.district(district).is_none() {
            return Err(CityError::UnknownDistrict);
        }
        if raid.is_some() && district != Location::OFFICE.building().district() {
            return Err(CityError::RaidersAtDoor);
        }
        if self.closed_for(district).is_some() {
            return Err(CityError::DistrictClosed);
        }
        let incident = self.incident(district).ok_or(CityError::NoIncident)?;
        let lineup = self
            .roster
            .lineup(self.day())
            .ok_or(CityError::NoReadySoldiers)?;
        let lineup = prepare(lineup)
            .ok_or(CityError::WrongSquad)?
            .briefed(self.briefing());
        // The case that was waiting in the office's own district is still there afterwards.
        if raid.is_none() {
            self.incidents.remove(&district);
        }
        let seed = self.rng.next_u64();
        let mut plan = self
            .plan(district, incident, Some(lineup), modern, stoker, seed)
            .ok_or(CityError::UnknownDistrict)?;
        if let Some(raid) = raid {
            // Whatever is loose in the district is not in the house.
            plan.raid = Some(self.defence(raid));
            plan.conditions = modern.then(Conditions::default);
            plan.heat = 0;
        } else {
            plan.aid = self.take_aid(district);
            self.dispatched_to(plan.location);
        }
        self.mission = Some(plan);
        Ok(plan)
    }

    /// What a squad sent to `incident` today would walk into.
    fn plan(
        &self,
        district: DistrictId,
        incident: Incident,
        lineup: Option<Lineup>,
        modern: bool,
        stoker: Option<StokerIntel>,
        seed: u64,
    ) -> Option<MissionPlan> {
        let d = self.district(district)?;
        Some(MissionPlan {
            response: if self.pre_contract_days > 0 {
                ResponseRules::Original
            } else if self.pre_team_days > 0 {
                ResponseRules::Coverage
            } else {
                let cooperation = |f| crate::factions::Cooperation::from_standing(self.standing(f));
                ResponseRules::Teams {
                    visitor: incident
                        .team
                        .map_or(crate::factions::Cooperation::Open, cooperation),
                    host: cooperation(incident.location.building().owner(d.owner)),
                }
            },
            early_ward: incident.early_ward,
            third_shift: incident.third_shift,
            two_taps: incident.two_taps,
            graft: incident.graft,
            raid: None,
            contact: incident.contact,
            stoker,
            large_stoker: false,
            opening: None,
            changed: self.changed(),
            issue: None,
            crew: None,
            salvage: false,
            spread: false,
            goods: false,
            aid: Aid {
                dry: self.dry_for(district).is_some(),
                ..Aid::default()
            },
            breach: false,
            borer: false,
            husk: false,
            murmuration: false,
            conditions: modern.then(|| self.conditions(district)),
            lineup,
            city_seed: self.city_seed,
            task: incident.task,
            team: incident.team,
            location: incident.location,
            district,
            context: MissionContext {
                district_owner: incident.location.building().owner(d.owner),
                stance: incident.stance,
            },
            heat: self.heat.heat(district),
            seed,
        })
    }

    /// The historical launches skip this, so their patrols keep one pistol.
    fn equip_patrol(&mut self) -> Result<MissionPlan, CityError> {
        let mut plan = self.mission.ok_or(CityError::NoMission)?;
        if let Some(raid) = self.raid_today() {
            plan.issue = Some(self.raid_issue(raid));
            plan.crew = Some(raid.crew);
        } else {
            plan.issue = self.issue_for(plan);
            plan.crew = self.employer(plan).and_then(|client| {
                self.hire_against(client, plan.context.district_owner, plan.seed)
            });
        }
        plan.salvage = true;
        // Defenders keep their posts.
        plan.spread = plan.raid.is_none();
        plan.goods = plan.raid.is_none() && plan.crew.is_some_and(Crew::fetches_goods);
        plan.breach = plan.raid.is_none() && plan.crew.is_some_and(Crew::breaches_walls);
        plan.borer = self.meets_borer(plan);
        plan.husk = self.meets_husk(plan);
        plan.murmuration = self.meets_murmuration(plan);
        self.mission = Some(plan);
        Ok(plan)
    }

    /// An ordinary case with no other creature in the patrol's place.
    fn has_room_for_a_creature(plan: MissionPlan) -> bool {
        !plan.is_scripted()
            && plan.stoker.is_none()
            && plan.raid.is_none()
            && plan.context.stance.raid().is_none()
            && plan.conditions.is_some()
    }

    fn meets_borer(&self, plan: MissionPlan) -> bool {
        Self::has_room_for_a_creature(plan)
            && self.day() >= BORER_DAY
            && (plan.seed >> 8).is_multiple_of(BORER_ODDS)
    }

    fn meets_husk(&self, plan: MissionPlan) -> bool {
        Self::has_room_for_a_creature(plan)
            && !plan.borer
            && self.day() >= HUSK_DAY
            && (plan.seed >> 16).is_multiple_of(HUSK_ODDS)
    }

    fn meets_murmuration(&self, plan: MissionPlan) -> bool {
        Self::has_room_for_a_creature(plan)
            && !plan.borer
            && !plan.husk
            && self.day() >= MURMURATION_DAY
            && (plan.seed >> 24).is_multiple_of(MURMURATION_ODDS)
    }

    /// Scripted cases and the earliest rules keep their own enemies.
    fn issue_for(&self, plan: MissionPlan) -> Option<Issue> {
        if plan.is_scripted()
            || plan.conditions.is_none()
            || !matches!(plan.response, ResponseRules::Teams { .. })
        {
            return None;
        }
        let employer = self.employer(plan)?;
        Some(Issue {
            employer,
            grade: Grade::on(self.day()),
            gifts: self.gifts_to(employer),
        })
    }

    /// Return the current mission to the patrols of journals through v34, which every
    /// employer equipped alike. Call it before the mission starts.
    pub fn recall_issue(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.issue = None;
        Ok(*plan)
    }

    /// Return the current mission to the anonymous patrols of journals through v40, whose
    /// captives could go straight back to whoever hired them. Call it before it starts.
    pub fn recall_crew(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.crew = None;
        Ok(*plan)
    }

    /// Return the current mission to the rules of journals through v38, where nobody dropped
    /// anything and the stores got everything back. Call it before the mission starts.
    pub fn recall_salvage(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.salvage = false;
        Ok(*plan)
    }

    /// Return the current mission to the packed starting block of journals through v45.
    /// Call it before the mission starts.
    pub fn recall_spread(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.spread = false;
        Ok(*plan)
    }

    /// Return the current mission to the Ferrymen of journals through v57, who fought like
    /// anyone else. Call it before the mission starts.
    pub fn recall_goods(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.goods = false;
        Ok(*plan)
    }

    /// Return the current mission to the Old Garrison of journals through v61, who fought
    /// like anyone else. Call it before the mission starts.
    pub fn recall_breach(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.breach = false;
        Ok(*plan)
    }

    /// Return the current mission to the patrols of journals through v67, which never met a
    /// Borer. Call it before the mission starts.
    pub fn recall_borer(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.borer = false;
        Ok(*plan)
    }

    /// The same for journals through v72, which never met a Husk.
    pub fn recall_husk(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.husk = false;
        Ok(*plan)
    }

    /// The same for journals through v74, which never met a Murmuration.
    pub fn recall_murmuration(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.murmuration = false;
        Ok(*plan)
    }

    /// Return the current mission to the seven knacks that journals through v51 counted.
    /// Call it before the mission starts.
    pub fn recall_fieldcraft(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        if let Some(lineup) = plan.lineup {
            plan.lineup = Some(lineup.pre_fieldcraft().ok_or(CityError::WrongSquad)?);
        }
        Ok(*plan)
    }

    /// Preserve the original uncanny deeds for dispatches through journal v74.
    pub fn recall_uncanny_deeds(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        plan.lineup = plan.lineup.map(crate::soldiers::Lineup::pre_uncanny_deeds);
        Ok(*plan)
    }

    /// Retain fixed action points for attempts recorded through journal v71.
    pub fn recall_veterans(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        if let Some(lineup) = plan.lineup {
            plan.lineup = Some(lineup.pre_veterans().ok_or(CityError::WrongSquad)?);
        }
        Ok(*plan)
    }

    /// Return the current mission to the fixed Reflex of journals through v70. Call it before
    /// the mission starts.
    pub fn recall_reflexes(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        if let Some(lineup) = plan.lineup {
            plan.lineup = Some(lineup.pre_reflexes().ok_or(CityError::WrongSquad)?);
        }
        Ok(*plan)
    }

    pub fn recall_talents(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        if let Some(lineup) = plan.lineup {
            plan.lineup = Some(lineup.pre_talents().ok_or(CityError::WrongSquad)?);
        }
        Ok(*plan)
    }
    /// Return the current mission to the fourteen knacks that journals v52 to v55 counted.
    /// Call it before the mission starts.
    pub fn recall_streetcraft(&mut self) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        if let Some(lineup) = plan.lineup {
            plan.lineup = Some(lineup.pre_streetcraft().ok_or(CityError::WrongSquad)?);
        }
        Ok(*plan)
    }

    /// Pre-roster journals used an anonymous squad, including for unfinished attempts.
    pub fn launch_legacy(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        let mut plan = self.launch_pre_pressure(district)?;
        plan.lineup = None;
        plan.response = ResponseRules::Original;
        self.mission = Some(plan);
        Ok(plan)
    }

    /// The mission is over: carry its report into the city. Its heat goes to the
    /// district, the cover-up is paid, standing changes, heat's fallout lands, and the
    /// mission's day passes.
    pub fn debrief(&mut self, report: &MissionReport) -> Result<Vec<CityEvent>, CityError> {
        self.debrief_with(report, Disclosure::Suppress)
    }

    /// Waiting, previewing or restarting never consumes an offer.
    pub fn support(&self) -> Option<Support> {
        self.support
    }

    pub fn debrief_with(
        &mut self,
        report: &MissionReport,
        filing: impl Into<Filing>,
    ) -> Result<Vec<CityEvent>, CityError> {
        // Scripted campaigns return recovered property. The game asks explicitly.
        let custody = self
            .mission
            .filter(|p| p.recovers_vatborn(report))
            .map(|_| SpecimenChoice::Return);
        self.file_report(report, filing, custody)
    }

    pub fn file_report(
        &mut self,
        report: &MissionReport,
        filing: impl Into<Filing>,
        custody: Option<SpecimenChoice>,
    ) -> Result<Vec<CityEvent>, CityError> {
        let plan = self.mission.ok_or(CityError::NoMission)?;
        let outcome = report.outcome.ok_or(CityError::MissionUnfinished)?;
        let filing = filing.into();
        let disclosure = filing.policy();
        let route = match filing {
            Filing::Testimony(route) if report.has_testimony() => Some(route),
            Filing::Testimony(_) => return Err(CityError::NoTestimony),
            Filing::Account(_) => None,
        };
        if plan.recovers_vatborn(report) != custody.is_some() {
            return Err(CityError::InvalidCustody);
        }
        let opening = plan.is_opening();
        let search = report.field.as_ref().and_then(|f| f.search);
        let taps = report.field.as_ref().and_then(|f| f.taps);
        let ward = report.field.as_ref().and_then(|f| f.early_ward);
        if ward.map(|r| r.ward.returnee) != plan.early_ward
            || ward.is_some_and(|r| {
                let safe = r.recovered()
                    + usize::from(r.nurse == crate::battle::early_ward::Disposition::Evacuated);
                u32::try_from(safe).ok() != Some(report.evacuated)
                    || (safe >= crate::objectives::EVACUATION_TARGET) != report.primary_complete()
            })
        {
            return Err(CityError::WrongSquad);
        }
        let shift = report.field.as_ref().and_then(|f| f.shift);
        if shift.map(|s| s.shift.brief) != plan.third_shift
            || shift.is_some_and(|s| {
                (s.das == crate::battle::shift::Das::Rescued) != report.primary_complete()
            })
        {
            return Err(CityError::WrongSquad);
        }
        if taps.map(|t| t.lead) != plan.two_taps
            || taps
                .map(|t| t.who)
                .or(shift.map(|s| s.shift.who))
                .is_some_and(|who| who != plan.changed)
        {
            return Err(CityError::WrongSquad);
        }
        if opening != search.is_some()
            // Standalone trials can have extraction seats but no service roster.
            || plan.lineup.zip(report.field.as_ref()).is_some_and(|(lineup, field)| {
                !lineup.seats().map(|(seat, _)| seat)
                    .eq(field.agents.iter().map(|&(seat, _)| seat))
            })
            || !plan
                .lineup
                .into_iter()
                .flat_map(Lineup::members)
                .eq(report.soldiers.iter().map(|r| r.before()))
            || !plan.valid_assistance(report)
        {
            return Err(CityError::WrongSquad);
        }
        if plan.lineup.is_some()
            && !self.roster.settle(
                &report.soldiers,
                // Opening recovery starts at the boundary before day one.
                if opening { 0 } else { self.day() },
                plan.district,
                report.field.as_ref(),
            )
        {
            return Err(CityError::WrongSquad);
        }
        let mut events = Vec::new();
        if let Some(gear) = report.gear.as_ref().filter(|_| plan.salvage) {
            self.restock(gear, &mut events);
        }
        self.casebook
            .finish(self.day(), plan, report, outcome, &self.roster);
        // The casebook is the source of the Veteran milestone. Apply capacity
        // only after filing so the tenth deployment still uses the old limit.
        for soldier in report.soldiers.iter().filter_map(|s| s.after()) {
            if !soldier.knacks.veteran && self.history(soldier.id).rev()
                .filter(|e| matches!(e.event, ServiceEvent::Mission { service, .. } if service.after().is_some()))
                .nth(VETERAN_RETURNS - 1).is_some() {
                self.roster.recognise_veteran(soldier.id);
            }
        }
        self.creatures.report(self.day(), &report.encounters);
        if let Some(crew) = report.encounters.crew() {
            self.mark(Milestone::Met(crew));
        }
        self.mission = None;
        if let Some(defence) = plan.raid {
            // Nobody outside owns the office or files a report on it, so there is no fee,
            // no cover-up and no standing to settle.
            self.treat_wounded(&mut events);
            self.settle_raid(defence, report, &mut events);
            events.extend(self.end_day(MISSION_HOURS, true, None));
            self.take_in(plan, report, None, false, &[], &mut events);
            self.remember(&events);
            return Ok(events);
        }
        if let Some(choice) = custody {
            if choice == SpecimenChoice::Retain {
                self.vatborn_research = Research::Recovered(plan.district);
            }
            events.push(CityEvent::SpecimenFiled(choice));
        }
        let organ = plan.stoker.is_some()
            && outcome == crate::battle::Outcome::SquadWon
            && self.heat_research == HeatResearch::Missing;
        if organ {
            self.heat_research = HeatResearch::Recovered(plan.district);
            events.push(CityEvent::HeatOrganRecovered(plan.district));
        }
        let studies = if outcome == crate::battle::Outcome::SquadWon {
            self.collect_samples(plan.district, report, &mut events)
        } else {
            Vec::new()
        };
        self.collect_clue(plan, outcome, &mut events);
        self.read_lender(plan, report, &mut events);
        // Consume yesterday's offer only after all refusal paths. Queue today's
        // separately so a Senate brief can never shield its own filing.
        let previous = self.support.take();
        let mut bill = report.settlement(disclosure);
        let mut cut = EXPOSE_FUNDING_CUT;
        // An ally pays before yesterday's contact does.
        let buried = self.call_in(report, disclosure, &mut bill, &mut events);
        let saved = previous.map(|support| support.settle(report, disclosure, &mut bill, &mut cut));
        let crate::results::Settlement {
            cover_up_paid,
            compensation,
            heat_added,
        } = bill;
        let fallout = self.heat.record_mission(plan.district, heat_added);
        if let (Some(support), Some(saved)) = (previous, saved) {
            let unused = support == Support::SenateCover && !fallout.contains(&Fallout::Expose);
            events.push(CityEvent::SupportSettled {
                support,
                saved: if unused { 0 } else { saved },
            });
        }
        if let Some(route) = route {
            self.support = route.support();
            events.push(CityEvent::Testimony {
                route,
                host: report.standing.faction,
            });
        }
        let modern = plan.conditions.is_some();
        let raid = plan.context.stance.raid();
        let account = (report.has_testimony() && !buried).then_some(disclosure);
        let payment = if raid.is_some() {
            // Nobody hired us, and nothing was contained.
            self.pressure.testify(account);
            0
        } else if modern {
            self.pressure.resolve(
                self.victory_fee(),
                plan.district,
                plan.task,
                outcome,
                account,
            )
        } else {
            0
        };
        if report.chalk > 0 {
            let amount = report.chalk.saturating_mul(crate::battle::CHALK_SPREAD);
            self.pressure.add_spread(plan.district, amount);
            events.push(CityEvent::ChalkSpread {
                district: plan.district,
                amount,
            });
        }
        if report.secret_spread > 0 {
            let amount = report.secret_spread;
            self.pressure.add_spread(plan.district, amount);
            events.push(CityEvent::SecretSpread {
                district: plan.district,
                amount,
            });
        }
        if report.vatborn_lost {
            let standing = LOST_VATBORN_STANDING;
            self.add_standing(BIOTECH_HOUSE, standing);
            events.push(CityEvent::VatbornLost { standing });
        }
        // The clinic's disclosure affects tomorrow's fee and hearings.
        // Resolve the dispatch terms first, before any treatment leaks.
        self.treat_wounded(&mut events);
        match raid {
            Some(raid) if outcome == crate::battle::Outcome::SquadWon => {
                self.collect_haul(plan, raid, &mut events);
            }
            Some(_) => {}
            None => self.apply_revelations(plan, outcome),
        }
        let payment = payment
            .saturating_add(custody.map_or(0, SpecimenChoice::payment))
            .saturating_add(route.map_or(0, Route::stipend));
        if report.goods {
            self.funding = self.funding.saturating_add(GOODS_FUNDS);
            events.push(CityEvent::GoodsSold(GOODS_FUNDS));
        }
        self.funding = self
            .funding
            .saturating_add(payment)
            .saturating_sub(cover_up_paid)
            .saturating_sub(compensation);
        let change = report.standing;
        let standing = change
            .total()
            .saturating_add(self.board_standing(plan.task, plan.context.stance, outcome))
            .saturating_add(ward.map_or(0, |r| r.standing()))
            .saturating_add(custody.map_or(0, SpecimenChoice::standing));
        let delta = route
            .map(|r| r.campaign_standing(change.faction))
            .unwrap_or_default();
        let standing = standing.saturating_add(delta.host);
        for (faction, amount) in [
            (crate::sites::PAX, delta.pax),
            (crate::sites::PANORAMA, delta.panorama),
            (crate::sites::SENATE, delta.senate),
        ] {
            if amount != 0 {
                self.add_standing(faction, amount);
            }
        }
        self.add_standing(change.faction, standing);
        self.case_closed(plan.location, true);
        if let Some(route) = route {
            self.testimony_filed(route);
        }
        for team in &report.teams {
            if team.lost > 0 {
                self.add_standing(team.faction, team.standing());
            }
        }
        self.records.insert(
            plan.location.building(),
            SiteRecord {
                task: plan.task,
                team: plan.team,
                location: plan.location,
                day: self.day(),
                outcome: report.outcome,
                damage: report
                    .collateral
                    .values()
                    .copied()
                    .fold(0, u32::saturating_add),
            },
        );
        events.push(CityEvent::MissionDebriefed {
            raid,
            payment,
            location: plan.location,
            district: plan.district,
            heat_added,
            compensation,
            disclosure,
            cover_up_paid,
            faction: change.faction,
            standing,
        });
        for fallout in fallout {
            match fallout {
                Fallout::Expose => {
                    self.funding = self.funding.saturating_sub(cut);
                    events.push(CityEvent::Expose {
                        district: plan.district,
                        funding_cut: cut,
                    });
                    self.secret_out(&mut events);
                }
                Fallout::Inquiry => {
                    self.closed.insert(plan.district, INQUIRY_DAYS);
                    // A raid leaves the local case on the map. Close it via the
                    // usual expiry path, even with Signals and a nearby lease.
                    if let Some(case) = self.incidents.get_mut(&plan.district) {
                        case.days_left = 0;
                    }
                    events.push(CityEvent::InquiryOpened {
                        district: plan.district,
                        days: INQUIRY_DAYS,
                    });
                }
            }
        }
        if let Some(search) = search {
            self.opening = Some(OpeningFile {
                search,
                disclosure,
                ward: None,
                below: None,
                encounter: None,
            });
            self.first_calls(&mut events);
        } else {
            if let (Some(file), Some(report)) = (&mut self.opening, ward) {
                file.ward = Some(report);
                if report.recovered() > 0 {
                    self.screening = Research::Recovered(plan.district);
                }
            }
            if let (Some(file), Some(report)) = (&mut self.opening, shift) {
                file.below = Some(report);
                self.schedule_returnees(report.shift.roll);
            }
            if let (Some(file), Some(t)) = (&mut self.opening, taps) {
                file.encounter = Some(t);
                self.next_lead = self.day().saturating_add(2);
            }
            events.extend(self.end_day(MISSION_HOURS, modern, raid.is_none().then_some(outcome)));
        }
        self.take_in(plan, report, custody, organ, &studies, &mut events);
        self.remember(&events);
        Ok(events)
    }

    /// Run the clock forward `hours` and settle the day: heat decays, the grant is paid,
    /// inquiries count down, stale incidents go to their owners, and new cases open.
    fn end_day(
        &mut self,
        hours: u64,
        modern: bool,
        case: Option<crate::battle::Outcome>,
    ) -> Vec<CityEvent> {
        let mut events = Vec::new();
        let surge =
            modern && self.pacing.overlap(self.day()) && self.day().is_multiple_of(SURGE_INTERVAL);
        self.heat.advance(hours);
        let grade = Grade::on(self.day());
        if grade != Grade::on(self.day().saturating_sub(1)) {
            events.push(CityEvent::PatrolsEquipped(grade));
        }
        self.advance_research(&mut events);
        // Postpone even work due this morning before checking for completion.
        self.hold_up_work();
        self.advance_web(&mut events);
        self.advance_sharing(&mut events);
        self.advance_questions(&mut events);
        self.advance_casework(&mut events);
        self.hold_captives();
        let amount = if modern { DAILY_GRANT } else { OLD_GRANT };
        self.funding = self.funding.saturating_add(amount);
        events.push(CityEvent::GrantPaid { amount });

        match self.headquarters.advance(self.day()) {
            Some(Order::Restore(room)) => events.push(CityEvent::RoomOpened(room)),
            Some(Order::Dig(depth)) => events.push(CityEvent::LevelDug(depth)),
            Some(Order::Build { depth, room, .. }) => {
                events.push(CityEvent::BayBuilt { depth, room });
            }
            None => {}
        }
        let mut reopened = Vec::new();
        for (district, days) in self.closed.iter_mut() {
            *days = days.saturating_sub(1);
            if *days == 0 {
                reopened.push(*district);
            }
        }
        for district in reopened {
            self.closed.remove(&district);
            events.push(CityEvent::InquiryClosed { district });
        }

        let mut ignored = Vec::new();
        for (district, incident) in self.incidents.iter_mut() {
            incident.days_left = incident.days_left.saturating_sub(1);
            if incident.days_left == 0 {
                ignored.push((*district, *incident));
            }
        }
        for (district, incident) in ignored {
            let location = incident.location;
            if incident.early_ward.is_some() {
                self.next_ward = self.day().saturating_add(2);
            }
            if incident.third_shift.is_some() {
                self.next_shift = self.day().saturating_add(2);
            }
            if incident.two_taps.is_some() {
                self.next_lead = self.day().saturating_add(2);
            }
            self.incidents.remove(&district);
            self.case_closed(location, false);
            if let Some(contact) = incident.contact {
                self.casebook.contact_event(
                    self.day().saturating_sub(1),
                    contact,
                    location,
                    Disposition::HandledLocally,
                    false,
                );
            }
            if let Some(d) = self.district(district) {
                let owner = location.building().owner(d.owner);
                self.records.insert(
                    location.building(),
                    SiteRecord {
                        task: incident.task,
                        team: incident.team,
                        location,
                        day: self.day().saturating_sub(1),
                        outcome: None,
                        damage: 0,
                    },
                );
                if modern {
                    self.pressure.ignore(district)
                }
                self.add_standing(owner, IGNORED_STANDING);
                events.push(CityEvent::IncidentIgnored {
                    district,
                    location,
                    owner,
                    standing: IGNORED_STANDING,
                });
            }
        }

        self.settle_accounts(&mut events);
        self.collect_loan(&mut events);
        self.advance_friends(&mut events);
        self.advance_raids(&mut events);

        let alarm = modern && self.secrecy() <= pressure::PANIC_LEVEL;
        // Outside crews compete for cases still open after a day. Resolve in
        // district order so simultaneous dispatches never double-book a crew.
        let day = self.day();
        for d in &self.districts {
            if let Some(case) = self.incidents.get_mut(&d.id)
                && case.early_ward.is_none()
                && case.third_shift.is_none()
                && case.two_taps.is_none()
                && case.team.is_none()
                && let Some(order) = self.politics.respond(
                    day,
                    case.location,
                    case.location.building().owner(d.owner),
                    case.task,
                    self.pre_contract_days == 0,
                    alarm || self.heat.heat(d.id) >= crate::scrutiny::PRESS_ARRIVES,
                )
            {
                case.team = Some(order.faction);
                events.push(CityEvent::TeamSent(order));
            }
        }
        self.pre_contract_days = self.pre_contract_days.saturating_sub(1);
        self.pre_team_days = self.pre_team_days.saturating_sub(1);
        self.open_incident(&mut events);
        if surge {
            self.open_incident(&mut events);
        }
        self.review_day(case, &mut events);
        self.advance_allies(&mut events);
        self.advance_tips(&mut events);
        events
    }

    /// Open an incident in a district that has none and is not closed, chosen by the
    /// campaign's seed. Does nothing when every district is busy or closed.
    fn open_incident(&mut self, events: &mut Vec<CityEvent>) {
        let free = self.free_districts();
        if let Some((district, case)) = self.open_promised(&free) {
            self.open_case(district, case, events);
            return;
        }
        let Ok(count) = u64::try_from(free.len()) else {
            return;
        };
        if count == 0 {
            return;
        }
        if self.offer_ward(&free, events) || self.offer_passage(&free, events) {
            return;
        }
        let roll = self.rng.next_u64();
        let index = usize::try_from(roll % count).unwrap_or(0);
        let introduction = self.introduction(&free);
        // Use a regular slot. Personal introductions and live cases take priority.
        // Both calls use Terrace. Until the previous one resolves or expires,
        // that district cannot be free for the next one.
        let graft = self.next_graft.filter(|kind| {
            let earliest = match kind {
                Graft::Vatborn => self.escape_from,
                Graft::Bulwark => self.breach_from,
            };
            self.day() >= earliest
                && introduction.is_none()
                && free.contains(&kind.location().building().district())
        });
        let facility = graft.map(Graft::location);
        let Some(district) = introduction
            .map(|(contact, _)| contact.workplace.district())
            .or_else(|| facility.map(|site| site.building().district()))
            .or_else(|| free.get(index).copied())
        else {
            return;
        };
        let Some(location) = introduction
            .map(|(_, site)| site)
            .or(facility)
            .or_else(|| Location::choose(district, roll >> 4))
        else {
            return;
        };
        let Some(mut case) = self.ordinary_roll(district, location, roll, count) else {
            return;
        };
        if let Some(kind) = graft {
            self.next_graft = match kind {
                Graft::Vatborn => Some(Graft::Bulwark),
                Graft::Bulwark => None,
            };
            case.graft = graft;
            case.task = Task::Combat;
            case.contact = None;
        } else if let Some((contact, _)) = introduction {
            case.task = Task::Rescue;
            case.contact = Some(contact);
        }
        self.open_case(district, case, events);
    }

    /// Districts where a case could open: none is waiting there, and no inquiry is.
    fn free_districts(&self) -> Vec<DistrictId> {
        self.districts
            .iter()
            .map(|d| d.id)
            .filter(|id| Building::all().any(|b| b.district() == *id))
            .filter(|id| !self.incidents.contains_key(id) && !self.closed.contains_key(id))
            .collect()
    }

    /// The ordinary case that `roll` makes at `location`, out of `count` free districts.
    fn ordinary_roll(
        &self,
        district: DistrictId,
        location: Location,
        roll: u64,
        count: u64,
    ) -> Option<Incident> {
        let host = location.building().owner(self.district(district)?.owner);
        let stance = if roll.checked_div(count)?.is_multiple_of(2) {
            Stance::Requested
        } else {
            Stance::Uninvited
        };
        let stance = invitation(self.standing(host)).unwrap_or(stance);
        let outbreak = self.conditions(district).spread >= pressure::OUTBREAK
            && (roll >> 32).is_multiple_of(pressure::OUTBREAK_INTERVAL);
        let task = if outbreak {
            Task::Containment
        } else {
            Task::ALL[((roll >> 24) % 6) as usize]
        };
        Some(Incident {
            graft: None,
            contact: self.matching_contact(task, location),
            task,
            team: None,
            location,
            stance,
            early_ward: None,
            third_shift: None,
            two_taps: None,
            days_left: self.case_days_in(district),
        })
    }

    fn open_case(&mut self, district: DistrictId, case: Incident, events: &mut Vec<CityEvent>) {
        self.incidents.insert(district, case);
        events.push(CityEvent::IncidentOpened {
            location: case.location,
            district,
            stance: case.stance,
        });
    }

    fn add_standing(&mut self, faction: FactionId, change: i32) {
        let standing = self.limited(faction, self.standing(faction).saturating_add(change));
        self.standing.insert(faction, standing);
    }
}

impl crate::battle::trial::TrialKind {
    pub(crate) fn plan(self) -> Option<MissionPlan> {
        let (key, task, heat) = match self {
            Self::EastWard => (
                "lot-0-3-Hospital",
                Task::Rescue,
                crate::battle::ward::START_HEAT,
            ),
            Self::DryLedger => (
                "Tunnels",
                Task::Investigation,
                crate::battle::trial::LEDGER_HEAT,
            ),
            Self::LastTram => (
                "lot-1-4-Shop",
                Task::Evacuation,
                crate::battle::trial::TRAM_HEAT,
            ),
        };
        let location = Location::from_key(key)?;
        let host = location.building();
        let district = prototype_districts()
            .into_iter()
            .find(|d| d.id == host.district())?;

        Some(MissionPlan {
            response: crate::city::ResponseRules::Original,
            early_ward: None,
            third_shift: None,
            two_taps: None,
            contact: None,
            graft: None,
            raid: None,
            stoker: None,
            large_stoker: false,
            opening: None,
            // Trials never show the worker, and their recordings do not name one.
            changed: Changed::Tomas,
            issue: None,
            crew: None,
            salvage: false,
            spread: false,
            goods: false,
            aid: Aid::default(),
            breach: false,
            borer: false,
            husk: false,
            murmuration: false,
            conditions: Some(Default::default()),
            lineup: None,
            city_seed: PROTOTYPE_SEED,
            task,
            team: None,
            location,
            district: location.building().district(),
            context: MissionContext {
                district_owner: host.owner(district.owner),
                stance: Stance::Requested,
            },
            heat,
            seed: 17,
        })
    }
}

impl Campaign {
    /// Preview and read back the same one-day settlement. The sandbox has no pending calls.
    pub fn trial_morning(state: &crate::replay::SimState, choice: Disclosure) -> Option<Self> {
        let trial = state.battle()?.trial()?;
        if trial.filing().is_some_and(|filed| filed != choice) {
            return None;
        }
        let plan = trial.kind().plan()?;
        let report = crate::results::mission_report(state, plan.context);
        if choice != Disclosure::Suppress && report.cover_up_cost == 0 {
            return None;
        }
        let (mut city, _) = Self::prototype();
        city.incidents.clear();
        city.heat.record_mission(plan.district, plan.heat);
        city.mission = Some(plan);
        for issuer in trial.recipients(report.outcome, choice) {
            city.add_standing(issuer, crate::battle::trial::FAVOUR);
        }
        city.debrief_with(&report, choice).ok()?;
        Some(city)
    }
}
