//! Alliances (ADR 0057, `docs/design/alliances.md`): the request that seals one, the rivals who
//! keep their distance, one favour from each ally, and the request that pays it back.
use super::*;
use crate::disclosure::Route;
use crate::factions::TEAMS;
use crate::makers::SECRET_PRICE;
use crate::sites::{CAISSON, PANORAMA, PAX, RESERVE, SENATE, SKYWARD};
use std::collections::BTreeSet;

/// Standing at which a faction asks for the thing that would make it an ally.
pub const ALLIED: i32 = 12;
/// Percent off gear, rent and deposits from an ally.
pub const ALLY_DISCOUNT: i32 = 40;
/// A rival of an ally never thinks better of the Bureau than this.
pub const RIVAL_LIMIT: i32 = 5;
/// Standing with an ally whose request the Bureau turns down or lets slip.
pub const REFUSED_STANDING: i32 = -6;
/// Standing with an ally whose secret technology did not come back from a mission.
pub const LOST_LOAN_STANDING: i32 = -4;
/// Standing with House Amarant when its Vatborn is killed on loan.
pub const LOST_VATBORN_STANDING: i32 = -6;
/// Standing with an ally the Bureau walks away from.
pub const LEAVING_STANDING: i32 = -12;
/// Days to do what a faction asks, unless a case sets its own. A faction that was turned down
/// asks again after as long.
pub const REQUEST_DAYS: u64 = 7;
/// Days for which the Conservancy keeps the water off.
pub const DRY_DAYS: u64 = 7;

/// Rivals in the faction web (`docs/design/factions.md`).
const RIVALS: [(FactionId, FactionId); 6] = [
    (PANORAMA, PAX),
    (SENATE, PAX),
    (PAX, CAISSON),
    (WATER_MONOPOLY, POWER_UTILITY),
    (RESERVE, CAISSON),
    (SKYWARD, BIOTECH_HOUSE),
];

/// Everyone `faction` has a feud with.
pub fn rivals(faction: FactionId) -> impl Iterator<Item = FactionId> {
    RIVALS.into_iter().filter_map(move |(a, b)| {
        if a == faction {
            Some(b)
        } else {
            (b == faction).then_some(a)
        }
    })
}

/// What a faction wants done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    /// Answer the case at its property before any other.
    TakeCase(Location),
    /// Let a rival's case expire.
    LeaveCase {
        location: Location,
        rival: FactionId,
    },
    /// Send the next testimony its way.
    File(Route),
    /// Hand over a finding for nothing.
    Give(Knowledge),
    /// Hand over a captive horror.
    HandOver(CaptiveId),
}

impl Errand {
    /// Whether the player does it from the office, rather than by what they do in the city.
    pub fn is_delivery(self) -> bool {
        matches!(self, Self::Give(_) | Self::HandOver(_))
    }

    fn case(self) -> Option<Location> {
        match self {
            Self::TakeCase(at) | Self::LeaveCase { location: at, .. } => Some(at),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub from: FactionId,
    pub errand: Errand,
    /// The last day on which it can be done.
    pub until: u64,
    /// Doing it makes an ally. Otherwise it pays back a favour.
    pub seals: bool,
}

/// How a request came to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    TurnedDown,
    /// The Bureau did something else, or the time ran out.
    Missed,
}

/// Why an alliance ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parting {
    /// Standing fell below `FRIENDLY`.
    Cooled,
    /// The Bureau raided its ally.
    Raided,
    /// The Bureau walked away.
    Left,
}

/// The one big thing that each ally can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Favour {
    /// The Senate reopens a ward.
    LiftInquiry,
    /// Two armed officers hold an exit in one mission.
    Officers,
    /// The Wellspring calls a gas leak, and a building empties.
    GasLeak,
    /// The Conservancy shuts off a ward's water.
    ShutWater,
    /// Caisson finishes the work under way overnight.
    LendCrew,
    /// House Amarant's private ward has everyone fit tomorrow.
    PrivateWard,
    /// Panorama buries one report's witnesses.
    BuryStory,
    /// Skyward marks every Window at one site.
    NameHidden,
    /// The Reserve pays one mission's damage claims.
    SettleBill,
}

impl Favour {
    pub const ALL: [Self; 9] = [
        Self::LiftInquiry,
        Self::Officers,
        Self::GasLeak,
        Self::ShutWater,
        Self::LendCrew,
        Self::PrivateWard,
        Self::BuryStory,
        Self::NameHidden,
        Self::SettleBill,
    ];

    pub fn giver(self) -> FactionId {
        match self {
            Self::LiftInquiry => SENATE,
            Self::Officers => PAX,
            Self::GasLeak => POWER_UTILITY,
            Self::ShutWater => WATER_MONOPOLY,
            Self::LendCrew => CAISSON,
            Self::PrivateWard => BIOTECH_HOUSE,
            Self::BuryStory => PANORAMA,
            Self::NameHidden => SKYWARD,
            Self::SettleBill => RESERVE,
        }
    }

    /// A fixed name for saves.
    pub fn key(self) -> &'static str {
        match self {
            Self::LiftInquiry => "lift-inquiry",
            Self::Officers => "officers",
            Self::GasLeak => "gas-leak",
            Self::ShutWater => "shut-water",
            Self::LendCrew => "lend-crew",
            Self::PrivateWard => "private-ward",
            Self::BuryStory => "bury-story",
            Self::NameHidden => "name-hidden",
            Self::SettleBill => "settle-bill",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    pub fn of(faction: FactionId) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.giver() == faction)
    }

    /// Whether the player picks a ward for it.
    pub fn needs_ward(self) -> bool {
        matches!(
            self,
            Self::LiftInquiry | Self::Officers | Self::GasLeak | Self::ShutWater | Self::NameHidden
        )
    }
}

/// What allies have arranged for one mission.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Aid {
    pub officers: bool,
    /// The bystanders were sent home.
    pub emptied: bool,
    /// Every hidden Window is marked.
    pub marked: bool,
    /// The mains are dry, and so are the Silt.
    pub dry: bool,
    /// House Amarant's Vatborn fights beside the squad.
    pub vatborn: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Allies {
    /// False while replaying days from before anyone could be an ally.
    active: bool,
    members: BTreeSet<FactionId>,
    requests: BTreeMap<FactionId, Request>,
    /// The day from which a faction that was turned down asks again.
    asks: BTreeMap<FactionId, u64>,
    /// Allies who are owed a request, with the last day on which they think of one.
    owed: BTreeMap<FactionId, u64>,
    /// Favours waiting for the next report they can help with.
    ready: BTreeSet<Favour>,
    /// Favours waiting for the squad to answer the case in a ward.
    aid: BTreeMap<DistrictId, Aid>,
    /// Wards without water, with the day it comes back.
    dry: BTreeMap<DistrictId, u64>,
    /// Patterns that a maker lets the Bureau use for good.
    kept: BTreeSet<Project>,
    /// News for the next morning.
    news: Vec<CityEvent>,
}

impl Default for Allies {
    fn default() -> Self {
        Self {
            active: true,
            members: BTreeSet::new(),
            requests: BTreeMap::new(),
            asks: BTreeMap::new(),
            owed: BTreeMap::new(),
            ready: BTreeSet::new(),
            aid: BTreeMap::new(),
            dry: BTreeMap::new(),
            kept: BTreeSet::new(),
            news: Vec::new(),
        }
    }
}

impl Campaign {
    /// Replay a campaign from before alliances, until `begin_alliances`.
    pub fn preserve_pre_alliances(&mut self) {
        self.allies.active = false;
    }

    pub fn begin_alliances(&mut self) {
        self.allies.active = true;
    }

    pub fn is_ally(&self, faction: FactionId) -> bool {
        self.allies.members.contains(&faction)
    }

    pub fn allies(&self) -> impl Iterator<Item = FactionId> + '_ {
        self.allies.members.iter().copied()
    }

    /// The ally whose feud keeps `faction` at `RIVAL_LIMIT` or below.
    pub fn held_back_by(&self, faction: FactionId) -> Option<FactionId> {
        rivals(faction).find(|&r| self.is_ally(r))
    }

    pub fn request(&self, from: FactionId) -> Option<Request> {
        self.allies.requests.get(&from).copied()
    }

    pub fn requests(&self) -> impl Iterator<Item = Request> + '_ {
        self.allies.requests.values().copied()
    }

    /// Whether `faction` has done a favour and has yet to say what it wants for it.
    pub fn owes(&self, faction: FactionId) -> bool {
        self.allies.owed.contains_key(&faction)
    }

    /// Whether a favour is waiting for the next report.
    pub fn favour_ready(&self, favour: Favour) -> bool {
        self.allies.ready.contains(&favour)
    }

    /// What allies have arranged for the case in `district`.
    pub fn aid(&self, district: DistrictId) -> Aid {
        Aid {
            dry: self.dry_for(district).is_some(),
            ..self.allies.aid.get(&district).copied().unwrap_or_default()
        }
    }

    /// Days before the water comes back on in `district`.
    pub fn dry_for(&self, district: DistrictId) -> Option<u64> {
        let until = *self.allies.dry.get(&district)?;
        until.checked_sub(self.day()).filter(|&days| days > 0)
    }

    /// Whether a licence is the Bureau's for good, because an ally gave it.
    pub fn licence_is_kept(&self, pattern: Project) -> bool {
        self.allies.kept.contains(&pattern)
    }

    pub(super) fn keep_licence(&mut self, pattern: Project) {
        self.allies.kept.insert(pattern);
    }

    /// Whether the player can do what `from` asks right now, from the office.
    pub fn can_grant(&self, from: FactionId) -> Result<(), CityError> {
        self.office_available()?;
        let request = self.request(from).ok_or(CityError::NoRequest)?;
        let ready = match request.errand {
            Errand::Give(finding) => self.takers(finding).contains(&from),
            Errand::HandOver(id) => self.captives().iter().any(|c| c.id == id),
            _ => false,
        };
        ready.then_some(()).ok_or(CityError::NoRequest)
    }

    /// Hand over the finding or the captive that `from` asked for.
    pub fn grant_request(&mut self, from: FactionId) -> Result<Vec<CityEvent>, CityError> {
        self.can_grant(from)?;
        let request = self.request(from).ok_or(CityError::NoRequest)?;
        match request.errand {
            Errand::Give(finding) => self.give(finding, from),
            Errand::HandOver(id) => self.surrender(id, from)?,
            _ => return Err(CityError::NoRequest),
        }
        self.settle_request(from, None);
        Ok(std::mem::take(&mut self.allies.news))
    }

    /// Say no. It costs nothing before there is an alliance.
    pub fn refuse_request(&mut self, from: FactionId) -> Result<Vec<CityEvent>, CityError> {
        self.office_available()?;
        if self.request(from).is_none() {
            return Err(CityError::NoRequest);
        }
        self.settle_request(from, Some(Broken::TurnedDown));
        self.part_ways();
        Ok(std::mem::take(&mut self.allies.news))
    }

    /// Walk away from an alliance.
    pub fn leave_alliance(&mut self, faction: FactionId) -> Result<Vec<CityEvent>, CityError> {
        self.office_available()?;
        if !self.is_ally(faction) {
            return Err(CityError::NotAllied);
        }
        self.end_alliance(faction, Parting::Left);
        self.add_standing(faction, LEAVING_STANDING);
        Ok(std::mem::take(&mut self.allies.news))
    }

    /// Whether the Bureau can call in `favour` today, for `ward` if it needs one. The error is
    /// the first thing in the way.
    pub fn can_call(&self, favour: Favour, ward: Option<DistrictId>) -> Result<(), CityError> {
        self.office_available()?;
        let giver = favour.giver();
        if !self.is_ally(giver) {
            return Err(CityError::NotAllied);
        }
        if self.owes(giver) || self.request(giver).is_some() {
            return Err(CityError::FavourOwed);
        }
        if ward.is_some() != favour.needs_ward() {
            return Err(CityError::NoUse);
        }
        let useful = match (favour, ward) {
            (Favour::LiftInquiry, Some(d)) => self.closed.contains_key(&d),
            (Favour::ShutWater, Some(d)) => self.district(d).is_some() && self.dry_for(d).is_none(),
            (_, Some(d)) => {
                let aid = self.aid(d);
                let given = match favour {
                    Favour::Officers => aid.officers,
                    Favour::GasLeak => aid.emptied,
                    _ => aid.marked,
                };
                let fits = self.ordinary_case(d).is_some_and(|case| {
                    // Nobody is left to evacuate from an empty building.
                    favour != Favour::GasLeak || case.task != Task::Evacuation
                });
                fits && !given
            }
            (Favour::LendCrew, None) => self.headquarters.can_hurry(self.day()),
            (Favour::PrivateWard, None) => self.roster.anyone_recovering(self.day()),
            (_, None) => !self.favour_ready(favour),
        };
        useful.then_some(()).ok_or(CityError::NoUse)
    }

    /// The case waiting in `district`, unless it has a story of its own. Those are played as they
    /// are written.
    fn ordinary_case(&self, district: DistrictId) -> Option<&Incident> {
        self.incidents.get(&district).filter(|case| {
            case.early_ward.is_none()
                && case.third_shift.is_none()
                && case.two_taps.is_none()
                && case.graft.is_none()
        })
    }

    /// Whether House Amarant would lend its Vatborn for the case in `district` today.
    pub fn can_borrow_vatborn(&self, district: DistrictId) -> Result<(), CityError> {
        self.office_available()?;
        if !self.is_ally(BIOTECH_HOUSE) {
            return Err(CityError::NotAllied);
        }
        if self.ordinary_case(district).is_none() || self.aid(district).vatborn {
            return Err(CityError::NoUse);
        }
        if self.funding < SECRET_PRICE {
            return Err(CityError::InsufficientFunds);
        }
        Ok(())
    }

    /// Pay for a Vatborn to fight beside the squad in one mission. It goes home afterwards.
    pub fn borrow_vatborn(&mut self, district: DistrictId) -> Result<(), CityError> {
        self.can_borrow_vatborn(district)?;
        self.funding -= SECRET_PRICE;
        self.allies.aid.entry(district).or_default().vatborn = true;
        Ok(())
    }

    /// Call in a favour. The ally asks for something back within `REQUEST_DAYS`.
    pub fn call_favour(
        &mut self,
        favour: Favour,
        ward: Option<DistrictId>,
    ) -> Result<Vec<CityEvent>, CityError> {
        self.can_call(favour, ward)?;
        let day = self.day();
        match (favour, ward) {
            (Favour::LiftInquiry, Some(d)) => {
                self.closed.remove(&d);
                self.allies
                    .news
                    .push(CityEvent::InquiryClosed { district: d });
            }
            (Favour::ShutWater, Some(d)) => {
                self.allies.dry.insert(d, day.saturating_add(DRY_DAYS));
            }
            (_, Some(d)) => {
                let aid = self.allies.aid.entry(d).or_default();
                match favour {
                    Favour::Officers => aid.officers = true,
                    Favour::GasLeak => aid.emptied = true,
                    _ => aid.marked = true,
                }
            }
            (Favour::LendCrew, None) => self.headquarters.hurry(day),
            (Favour::PrivateWard, None) => self.roster.heal_overnight(day),
            (_, None) => {
                self.allies.ready.insert(favour);
            }
        }
        let until = day.saturating_add(REQUEST_DAYS);
        self.allies.owed.insert(favour.giver(), until);
        Ok(std::mem::take(&mut self.allies.news))
    }

    /// The request is done, or `broken`.
    fn settle_request(&mut self, from: FactionId, broken: Option<Broken>) {
        let Some(request) = self.allies.requests.remove(&from) else {
            return;
        };
        let news = match (broken, request.seals) {
            (None, true) => {
                self.seal(from);
                return;
            }
            (None, false) => CityEvent::RequestDone(from),
            (Some(how), seals) => {
                let standing = if seals { 0 } else { REFUSED_STANDING };
                self.add_standing(from, standing);
                let again = self.day().saturating_add(REQUEST_DAYS);
                self.allies.asks.insert(from, again);
                CityEvent::RequestBroken {
                    faction: from,
                    how,
                    standing,
                }
            }
        };
        self.allies.news.push(news);
    }

    fn seal(&mut self, ally: FactionId) {
        self.allies.members.insert(ally);
        self.keep_licences_of(ally);
        for rival in rivals(ally) {
            // Bring them down to the limit. It holds from now on.
            self.add_standing(rival, 0);
        }
        self.allies.news.push(CityEvent::AllianceMade(ally));
    }

    fn end_alliance(&mut self, ally: FactionId, how: Parting) {
        if !self.allies.members.remove(&ally) {
            return;
        }
        self.allies.requests.remove(&ally);
        self.allies.owed.remove(&ally);
        let again = self.day().saturating_add(REQUEST_DAYS);
        self.allies.asks.insert(ally, again);
        self.allies
            .news
            .push(CityEvent::AllianceEnded { ally, how });
        if ally == BIOTECH_HOUSE {
            for aid in self.allies.aid.values_mut() {
                aid.vatborn = false;
            }
        }
        let returned = self.return_loans(ally);
        self.allies.news.extend(returned);
    }

    /// End every alliance that has gone cold.
    fn part_ways(&mut self) {
        let cold: Vec<_> = self
            .allies()
            .filter(|&f| self.standing(f) < FRIENDLY)
            .collect();
        for ally in cold {
            self.end_alliance(ally, Parting::Cooled);
        }
    }

    /// The Bureau has set off to raid `owner`.
    pub(super) fn betray(&mut self, owner: FactionId) {
        self.end_alliance(owner, Parting::Raided);
    }

    /// The requests that answering the case at `location` would break: someone wanted theirs
    /// first, or wanted this one left alone.
    pub fn crossed_by(&self, location: Location) -> impl Iterator<Item = Request> + '_ {
        self.requests().filter(move |r| match r.errand {
            Errand::TakeCase(wanted) => wanted != location,
            Errand::LeaveCase { location: left, .. } => left == location,
            _ => false,
        })
    }

    /// The squad has left for a case.
    pub(super) fn dispatched_to(&mut self, location: Location) {
        let broken: Vec<_> = self.crossed_by(location).map(|r| r.from).collect();
        for from in broken {
            self.settle_request(from, Some(Broken::Missed));
        }
    }

    /// What allies arranged for a mission. It is used up when the squad leaves.
    pub(super) fn take_aid(&mut self, district: DistrictId) -> Aid {
        let aid = self.aid(district);
        self.allies.aid.remove(&district);
        aid
    }

    /// A case has closed: answered by the squad, or left to its owner.
    pub(super) fn case_closed(&mut self, location: Location, answered: bool) {
        let settled: Vec<_> = self
            .requests()
            .filter(|r| r.errand.case() == Some(location))
            .map(|r| {
                let done = matches!(r.errand, Errand::TakeCase(_)) == answered;
                (r.from, (!done).then_some(Broken::Missed))
            })
            .collect();
        for (from, broken) in settled {
            self.settle_request(from, broken);
        }
        if !answered {
            self.allies.aid.remove(&location.building().district());
        }
    }

    /// Testimony has gone out by `route`.
    pub(super) fn testimony_filed(&mut self, route: Route) {
        let waiting: Vec<_> = self
            .requests()
            .filter_map(|r| match r.errand {
                Errand::File(wanted) => Some((r.from, wanted)),
                _ => None,
            })
            .collect();
        for (from, wanted) in waiting {
            let broken = (wanted != route).then_some(Broken::Missed);
            self.settle_request(from, broken);
        }
    }

    /// Use up the favours that help with `report`, and take what they cover off `bill`.
    /// Returns whether its testimony is buried.
    pub(super) fn call_in(
        &mut self,
        report: &MissionReport,
        policy: Disclosure,
        bill: &mut crate::results::Settlement,
        events: &mut Vec<CityEvent>,
    ) -> bool {
        let help = self.favours_for(report);
        for favour in help.iter().copied() {
            let saved = favour.covers(report, policy, bill);
            self.allies.ready.remove(&favour);
            events.push(CityEvent::FavourUsed { favour, saved });
        }
        help.contains(&Favour::BuryStory)
    }

    /// Which waiting favours `report` would use up.
    pub fn favours_for(&self, report: &MissionReport) -> Vec<Favour> {
        let mut help = Vec::new();
        if self.favour_ready(Favour::BuryStory) && report.has_testimony() {
            help.push(Favour::BuryStory);
        }
        if self.favour_ready(Favour::SettleBill) && report.claims().any(|(_, cost)| cost > 0) {
            help.push(Favour::SettleBill);
        }
        help
    }

    /// Requests that ran out, alliances that went cold, and what factions ask for today.
    pub(super) fn advance_allies(&mut self, events: &mut Vec<CityEvent>) {
        if !self.allies.active {
            return;
        }
        let day = self.day();
        self.allies.dry.retain(|_, until| *until > day);
        let late: Vec<_> = self.requests().filter(|r| r.until < day).collect();
        for request in late {
            if matches!(request.errand, Errand::File(_)) {
                // There was nothing to file. Nobody is to blame.
                self.withdraw(request.from);
            } else {
                self.settle_request(request.from, Some(Broken::Missed));
            }
        }
        self.part_ways();
        let cooled: Vec<_> = self
            .requests()
            .filter(|r| r.seals && !self.is_friend(r.from))
            .map(|r| r.from)
            .collect();
        for from in cooled {
            self.withdraw(from);
        }
        self.ask_for_payment(day);
        self.ask_to_ally(day);
        events.append(&mut self.allies.news);
    }

    /// The faction drops its request, and nobody minds.
    fn withdraw(&mut self, from: FactionId) {
        if self.allies.requests.remove(&from).is_some() {
            self.allies.news.push(CityEvent::RequestWithdrawn(from));
        }
    }

    /// Allies who did a favour ask for something back, if there is anything to ask for.
    fn ask_for_payment(&mut self, day: u64) {
        let owed: Vec<_> = self.allies.owed.iter().map(|(&f, &d)| (f, d)).collect();
        for (faction, until) in owed {
            if self.ask(faction, day, false) || day >= until {
                self.allies.owed.remove(&faction);
            }
        }
    }

    /// At most one faction a day offers an alliance, starting with the one that thinks best of
    /// the Bureau.
    fn ask_to_ally(&mut self, day: u64) {
        let mut keen: Vec<_> = TEAMS
            .into_iter()
            .filter(|&f| {
                self.standing(f) >= ALLIED
                    && !self.is_ally(f)
                    && self.request(f).is_none()
                    && self.allies.asks.get(&f).is_none_or(|&from| day >= from)
            })
            .collect();
        keen.sort_by_key(|&f| (-self.standing(f), f));
        for faction in keen {
            if self.ask(faction, day, true) {
                return;
            }
        }
    }

    /// Send a request, if there is anything `from` could want today.
    fn ask(&mut self, from: FactionId, day: u64, seals: bool) -> bool {
        let wishes = self.wishes(from, day);
        let turn = self
            .city_seed
            .wrapping_add(u64::from(from.0))
            .wrapping_add(day);
        let Some((errand, until)) = turn
            .checked_rem(wishes.len() as u64)
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|n| wishes.get(n).copied())
        else {
            return false;
        };
        let request = Request {
            from,
            errand,
            until,
            seals,
        };
        self.allies.requests.insert(from, request);
        self.allies.news.push(CityEvent::RequestMade(request));
        true
    }

    /// Everything `from` could ask for today, with the last day to do it.
    fn wishes(&self, from: FactionId, day: u64) -> Vec<(Errand, u64)> {
        let week = day.saturating_add(REQUEST_DAYS);
        let taken = |wanted: fn(Errand) -> bool| self.requests().any(|r| wanted(r.errand));
        let mut wishes = Vec::new();
        // One case can come first, and nobody argues over the same one.
        let first = !taken(|e| matches!(e, Errand::TakeCase(_)));
        for (d, case) in &self.incidents {
            let location = case.location;
            let Some(ward) = self.district(*d) else {
                continue;
            };
            let named = self.requests().any(|r| r.errand.case() == Some(location));
            if named || self.closed.contains_key(d) {
                continue;
            }
            let host = location.building().owner(ward.owner);
            let until = day
                .saturating_add(u64::from(case.days_left))
                .saturating_sub(1);
            if host == from && first {
                wishes.push((Errand::TakeCase(location), until));
            }
            let story = case.early_ward.is_some()
                || case.third_shift.is_some()
                || case.two_taps.is_some()
                || case.contact.is_some()
                || case.graft.is_some();
            let spiteful = matches!(from, PAX | RESERVE | POWER_UTILITY | WATER_MONOPOLY);
            if spiteful && !story && rivals(from).any(|r| r == host) {
                let errand = Errand::LeaveCase {
                    location,
                    rival: host,
                };
                wishes.push((errand, until));
            }
        }
        let route = match from {
            SENATE => Some(Route::Senate),
            PANORAMA => Some(Route::Panorama),
            PAX => Some(Route::Pax),
            _ => None,
        };
        if let Some(route) = route
            && !taken(|e| matches!(e, Errand::File(_)))
        {
            wishes.push((Errand::File(route), week));
        }
        if matches!(from, BIOTECH_HOUSE | CAISSON | RESERVE | POWER_UTILITY) {
            // Never one that belongs to somebody else, who would mind.
            let free = self.findings().filter(|&k| {
                k.owner().is_none() && !self.traded(k) && self.takers(k).contains(&from)
            });
            let wanted = |k: &Knowledge| !self.requests().any(|r| r.errand == Errand::Give(*k));
            if let Some(finding) = free.filter(wanted).max_by_key(|k| (k.price(), *k)) {
                wishes.push((Errand::Give(finding), week));
            }
        }
        if matches!(from, BIOTECH_HOUSE | SKYWARD) {
            let horror = self.captives().iter().find(|c| {
                c.kind.is_horror()
                    && c.owner != Some(from)
                    && !self.requests().any(|r| r.errand == Errand::HandOver(c.id))
            });
            if let Some(held) = horror {
                wishes.push((Errand::HandOver(held.id), week));
            }
        }
        wishes
    }
}

impl Favour {
    /// Take what the favour covers off `bill`, and say how much that was.
    pub fn covers(
        self,
        report: &MissionReport,
        policy: Disclosure,
        bill: &mut crate::results::Settlement,
    ) -> i32 {
        match self {
            Self::BuryStory => {
                // The injured are still paid.
                let injury = i32::try_from(policy.terms(report.injury_cost).0).unwrap_or(i32::MAX);
                let saved = (bill.cover_up_paid - injury).max(0);
                bill.cover_up_paid -= saved;
                saved
            }
            Self::SettleBill => std::mem::take(&mut bill.compensation),
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Outcome, UnitKind};
    use crate::civilians::Nature;
    use crate::equipment::{Item, MainWeapon};
    use crate::makers;
    use crate::results::mission_report;
    use crate::soldiers::SoldierId;
    use crate::turn::UnitId;

    const RIFLE: Item = Item::Main(MainWeapon::MarksmanRifle);
    const SQUAD: [SoldierId; 4] = [SoldierId(1), SoldierId(2), SoldierId(3), SoldierId(4)];

    fn campaign() -> Campaign {
        Campaign::prototype().0
    }

    /// `ally` is sealed in, with nothing else going on.
    fn allied(ally: FactionId) -> Campaign {
        let mut c = campaign();
        c.add_standing(ally, ALLIED);
        c.seal(ally);
        c.allies.news.clear();
        c
    }

    fn requested(c: &mut Campaign, from: FactionId, errand: Errand, seals: bool) {
        let until = c.day() + REQUEST_DAYS;
        let request = Request {
            from,
            errand,
            until,
            seals,
        };
        c.allies.requests.insert(from, request);
    }

    fn overnight(c: &mut Campaign) -> Vec<CityEvent> {
        let mut events = Vec::new();
        c.advance_allies(&mut events);
        events
    }

    /// Two wards with ordinary cases, each with its host.
    fn cases(c: &Campaign) -> Vec<(DistrictId, Location, FactionId)> {
        let found = c.incidents.iter().map(|(&d, case)| {
            let owner = c.district(d).unwrap().owner;
            (d, case.location, case.location.building().owner(owner))
        });
        found.collect()
    }

    /// Everyone came home.
    fn won(c: &Campaign, plan: MissionPlan) -> MissionReport {
        let mut report = mission_report(&c.start_operation(plan), plan.context);
        report.outcome = Some(Outcome::SquadWon);
        report.field = None;
        report.soldiers = plan
            .lineup
            .into_iter()
            .flat_map(Lineup::members)
            .map(|s| crate::soldiers::Service::returned(s, 0, false))
            .collect();
        report
    }

    fn file(c: &mut Campaign, route: Option<Route>) -> Vec<CityEvent> {
        let plan = c.mission.unwrap();
        let mut report = won(c, plan);
        report.cover_up_cost = if route.is_some() { 30 } else { 0 };
        report.injury_cost = 0;
        let filing = route.map_or(Filing::Account(Disclosure::Suppress), Filing::Testimony);
        c.file_report(&report, filing, None).unwrap()
    }

    #[test]
    fn every_faction_has_a_rival_and_a_favour() {
        for faction in TEAMS {
            assert!(rivals(faction).count() > 0);
            for rival in rivals(faction) {
                assert!(rivals(rival).any(|f| f == faction));
            }
            let favour = Favour::of(faction).unwrap();
            assert_eq!(favour.giver(), faction);
            assert_eq!(Favour::from_key(favour.key()), Some(favour));
        }
        assert_eq!(rivals(PAX).count(), 3);
    }

    #[test]
    fn an_alliance_needs_twelve_standing_and_a_request() {
        let mut c = campaign();
        c.add_standing(PAX, ALLIED - 1);
        assert!(overnight(&mut c).is_empty());
        c.add_standing(PAX, 1);
        let [CityEvent::RequestMade(asked)] = overnight(&mut c)[..] else {
            panic!("no letter");
        };
        assert_eq!((asked.from, asked.seals), (PAX, true));
        assert_eq!(c.request(PAX), Some(asked));
        assert!(!c.is_ally(PAX), "a good number alone is not enough");
        c.settle_request(PAX, None);
        assert!(c.is_ally(PAX));
        assert_eq!(overnight(&mut c), [CityEvent::AllianceMade(PAX)]);
    }

    #[test]
    fn one_faction_a_day_offers_and_the_keenest_goes_first() {
        let mut c = campaign();
        c.add_standing(SENATE, ALLIED);
        c.add_standing(PANORAMA, ALLIED + 2);
        overnight(&mut c);
        assert!(c.request(PANORAMA).is_some() && c.request(SENATE).is_none());
    }

    #[test]
    fn turning_down_the_first_request_is_free_and_they_ask_again_in_a_week() {
        let mut c = campaign();
        c.add_standing(PAX, ALLIED);
        overnight(&mut c);
        c.refuse_request(PAX).unwrap();
        assert_eq!(c.standing(PAX), ALLIED);
        for _ in 1..REQUEST_DAYS {
            c.heat.advance(HOURS_PER_DAY);
            assert!(overnight(&mut c).is_empty());
        }
        c.heat.advance(HOURS_PER_DAY);
        overnight(&mut c);
        assert!(c.request(PAX).is_some());
    }

    #[test]
    fn an_allys_rivals_keep_their_distance() {
        let mut c = campaign();
        for f in [PAX, SENATE, CAISSON] {
            c.add_standing(f, ALLIED);
        }
        c.add_standing(PANORAMA, 2);
        requested(&mut c, SENATE, Errand::File(Route::Senate), true);
        c.seal(PAX);
        let kept = [SENATE, CAISSON, PANORAMA].map(|f| c.standing(f));
        assert_eq!(kept, [RIVAL_LIMIT, RIVAL_LIMIT, 2]);
        c.add_standing(SENATE, 10);
        assert_eq!(c.standing(SENATE), RIVAL_LIMIT);
        assert_eq!(c.held_back_by(SENATE), Some(PAX));
        // So nobody can ally with both sides of a feud.
        overnight(&mut c);
        assert_eq!(c.request(SENATE), None);
        c.leave_alliance(PAX).unwrap();
        c.add_standing(SENATE, 10);
        assert_eq!(c.standing(SENATE), RIVAL_LIMIT + 10);
    }

    #[test]
    fn at_most_five_allies_fit_together() {
        let most = (0_u32..1 << TEAMS.len())
            .filter(|set| {
                let has = |f: FactionId| {
                    TEAMS
                        .iter()
                        .position(|&t| t == f)
                        .is_some_and(|i| set >> i & 1 == 1)
                };
                !RIVALS.iter().any(|&(a, b)| has(a) && has(b))
            })
            .map(u32::count_ones)
            .max();
        assert_eq!(most, Some(5));
    }

    #[test]
    fn allies_charge_two_fifths_less_and_give_licences_for_good() {
        let mut c = campaign();
        c.funding = 0;
        c.add_standing(RESERVE, ALLIED);
        assert_eq!(c.price(RIFLE).map(|(_, p)| p), Some(12));
        assert_eq!(c.licence_fee(Project::GunPattern), 20);
        c.seal(RESERVE);
        assert_eq!(c.price(RIFLE).map(|(_, p)| p), Some(9));
        c.license_pattern(Project::GunPattern).unwrap();
        c.add_standing(RESERVE, -40);
        overnight(&mut c);
        c.advance_friends(&mut Vec::new());
        assert!(!c.is_ally(RESERVE));
        assert!(c.licensed(Project::GunPattern), "an ally's licence stays");
        for (ally, outpost, deposit, rent) in [
            (SENATE, Outpost::Annex, 24, 8),
            (CAISSON, Outpost::Workshop, 18, 6),
            (BIOTECH_HOUSE, Outpost::Clinic, 18, 5),
        ] {
            let c = allied(ally);
            assert_eq!(
                (c.deposit(outpost), c.weekly_rent(outpost)),
                (deposit, rent)
            );
        }
    }

    #[test]
    fn a_licence_bought_as_a_friend_becomes_permanent_with_the_alliance() {
        let mut c = campaign();
        c.add_standing(RESERVE, ALLIED);
        c.license_pattern(Project::GunPattern).unwrap();
        assert!(!c.licence_is_kept(Project::GunPattern));
        c.seal(RESERVE);
        assert!(c.licence_is_kept(Project::GunPattern));
    }

    #[test]
    fn an_alliance_ends_when_it_cools_when_betrayed_or_when_the_bureau_leaves() {
        let mut c = allied(PAX);
        c.add_standing(PAX, FRIENDLY - ALLIED);
        assert!(overnight(&mut c).is_empty());
        c.add_standing(PAX, -1);
        let gone = |ally, how| CityEvent::AllianceEnded { ally, how };
        assert_eq!(overnight(&mut c), [gone(PAX, Parting::Cooled)]);

        let mut c = allied(PAX);
        let left = c.leave_alliance(PAX).unwrap();
        assert_eq!(left, [gone(PAX, Parting::Left)]);
        assert_eq!(c.standing(PAX), ALLIED + LEAVING_STANDING);
        assert_eq!(c.leave_alliance(PAX), Err(CityError::NotAllied));

        let c = campaign();
        let site = Building::LANDMARKS
            .into_iter()
            .find(|&b| c.can_raid(b, Goal::Evidence).is_ok())
            .unwrap();
        let owner = site.owner(c.district(site.district()).unwrap().owner);
        let mut c = allied(owner);
        c.raid(site, Goal::Evidence, &SQUAD).unwrap();
        assert!(!c.is_ally(owner), "at once, before anyone is home");
    }

    #[test]
    fn a_favour_creates_one_request_and_the_next_waits_until_it_is_settled() {
        let mut c = allied(PANORAMA);
        assert_eq!(
            c.can_call(Favour::Officers, Some(cases(&c)[0].0)),
            Err(CityError::NotAllied)
        );
        c.call_favour(Favour::BuryStory, None).unwrap();
        assert!(c.owes(PANORAMA) && c.favour_ready(Favour::BuryStory));
        let again = c.can_call(Favour::BuryStory, None);
        assert_eq!(again, Err(CityError::FavourOwed));
        overnight(&mut c);
        assert!(!c.owes(PANORAMA));
        assert!(!c.request(PANORAMA).unwrap().seals);
        let again = c.can_call(Favour::BuryStory, None);
        assert_eq!(again, Err(CityError::FavourOwed));

        // Refusing costs standing, and here the alliance as well.
        let news = c.refuse_request(PANORAMA).unwrap();
        assert_eq!(c.standing(PANORAMA), ALLIED + REFUSED_STANDING);
        assert_eq!(
            news,
            [CityEvent::RequestBroken {
                faction: PANORAMA,
                how: Broken::TurnedDown,
                standing: REFUSED_STANDING,
            }]
        );
        assert!(c.is_ally(PANORAMA));
        // The unused favour still stands, so another would be wasted.
        let again = c.can_call(Favour::BuryStory, None);
        assert_eq!(again, Err(CityError::NoUse));
    }

    #[test]
    fn an_ally_with_nothing_to_ask_for_lets_a_favour_go_after_a_week() {
        let mut c = allied(SKYWARD);
        c.incidents.clear();
        c.allies.owed.insert(SKYWARD, c.day() + REQUEST_DAYS);
        for _ in 0..REQUEST_DAYS {
            overnight(&mut c);
            assert!(c.owes(SKYWARD) && c.request(SKYWARD).is_none());
            c.heat.advance(HOURS_PER_DAY);
        }
        overnight(&mut c);
        assert!(!c.owes(SKYWARD));
    }

    #[test]
    fn their_case_has_to_come_first() {
        let c = campaign();
        let [(ward, at, host), (other, ..)] = cases(&c)[..] else {
            panic!("two cases open the campaign");
        };
        for (goes_to, kept) in [(ward, true), (other, false)] {
            let mut c = c.clone();
            c.add_standing(host, ALLIED);
            requested(&mut c, host, Errand::TakeCase(at), true);
            c.launch_with_squad(goes_to, &SQUAD).unwrap();
            assert_eq!(c.request(host).is_some(), kept);
            file(&mut c, None);
            assert_eq!(c.is_ally(host), kept);
        }
        // Letting it expire is the same as going elsewhere.
        let mut c = c;
        c.add_standing(host, ALLIED);
        requested(&mut c, host, Errand::TakeCase(at), true);
        for _ in 0..INCIDENT_DAYS {
            c.wait().unwrap();
        }
        assert!(!c.is_ally(host));
    }

    #[test]
    fn a_rivals_case_is_left_to_expire() {
        let c = campaign();
        let (ward, location, rival) = cases(&c)[0];
        let friend = TEAMS.into_iter().find(|&f| f != rival).unwrap();
        let errand = Errand::LeaveCase { location, rival };
        let mut left = c.clone();
        left.add_standing(friend, ALLIED);
        requested(&mut left, friend, errand, true);
        let mut answered = left.clone();
        let before = left.standing(rival);
        for _ in 0..INCIDENT_DAYS {
            left.wait().unwrap();
        }
        assert!(left.is_ally(friend));
        assert_eq!(left.standing(rival), before + IGNORED_STANDING);
        answered.launch_with_squad(ward, &SQUAD).unwrap();
        assert_eq!(answered.request(friend), None);
    }

    #[test]
    fn testimony_has_to_go_their_way() {
        for (route, kept) in [(Route::Senate, true), (Route::Suppress, false)] {
            let mut c = campaign();
            c.add_standing(SENATE, ALLIED);
            requested(&mut c, SENATE, Errand::File(Route::Senate), true);
            let ward = cases(&c)[0].0;
            c.launch_with_squad(ward, &SQUAD).unwrap();
            file(&mut c, Some(route));
            assert_eq!(c.is_ally(SENATE), kept, "{route:?}");
        }
        // With nothing to file, the request lapses and nobody is to blame.
        let mut c = allied(SENATE);
        requested(&mut c, SENATE, Errand::File(Route::Senate), false);
        c.incidents.clear();
        c.heat.advance((REQUEST_DAYS + 1) * HOURS_PER_DAY);
        assert_eq!(overnight(&mut c), [CityEvent::RequestWithdrawn(SENATE)]);
        assert_eq!(c.standing(SENATE), ALLIED);
    }

    fn secret_of(ally: FactionId) -> Item {
        let mut found = Item::all().filter(|i| {
            i.is_secret() && makers::maker(*i).and_then(makers::Maker::faction) == Some(ally)
        });
        found.next().unwrap().stored()
    }

    /// An ally whose secret the first agent carries.
    fn lent(ally: FactionId) -> (Campaign, Item) {
        let mut c = allied(ally);
        c.funding = 1_000;
        let item = secret_of(ally);
        c.buy(item).unwrap();
        c.equip(SQUAD[0], item).unwrap();
        (c, item)
    }

    #[test]
    fn each_ally_lends_one_secret_at_the_full_price() {
        for ally in [PAX, WATER_MONOPOLY, CAISSON] {
            let item = secret_of(ally);
            let mut friend = campaign();
            friend.add_standing(ally, STANDING_LIMIT);
            friend.funding = 1_000;
            assert_eq!(friend.can_buy(item), Err(CityError::NotForSale));
            let (c, _) = lent(ally);
            assert_eq!(c.funding(), 1_000 - makers::SECRET_PRICE, "{item:?}");
            assert_eq!(c.can_buy(item), Err(CityError::NotForSale), "one of each");
            // It cannot be copied, licensed, traded or smuggled.
            assert_eq!((item.pattern(), item.invention()), (None, None));
            assert_ne!(c.spare(ally), Some(item));
            assert!(!makers::RESTRICTED.contains(&item));
            assert_eq!(c.smuggled_price(item), None);
        }
    }

    #[test]
    fn a_secret_goes_back_when_the_alliance_ends() {
        let (mut c, item) = lent(PAX);
        let news = c.leave_alliance(PAX).unwrap();
        let ended = CityEvent::AllianceEnded {
            ally: PAX,
            how: Parting::Left,
        };
        let reissued = CityEvent::Reissued {
            agent: SQUAD[0],
            lost: item,
        };
        assert_eq!(news, [ended, CityEvent::LoanReturned(item), reissued]);
        assert!(!c.on_loan(item));
        assert_eq!(c.equip(SQUAD[0], item), Err(CityError::OutOfStock));

        // A raid on its owner sets off without it.
        let c = campaign();
        let (site, owner) = Building::all()
            .filter(|&b| c.can_raid(b, Goal::Evidence).is_ok())
            .map(|b| (b, b.owner(c.district(b.district()).unwrap().owner)))
            .find(|(_, owner)| [PAX, WATER_MONOPOLY, CAISSON].contains(owner))
            .unwrap();
        let (mut c, item) = lent(owner);
        let plan = c.raid(site, Goal::Evidence, &SQUAD).unwrap();
        let lineup = plan.lineup.unwrap();
        assert!(!c.on_loan(item));
        for (seat, _) in lineup.seats() {
            assert!(!lineup.loadout(seat).unwrap().carries(item));
        }
    }

    #[test]
    fn a_lost_secret_costs_standing_and_can_be_borrowed_again() {
        let (mut c, item) = lent(CAISSON);
        let ward = cases(&c)[0].0;
        let plan = c.launch_with_squad(ward, &SQUAD).unwrap();
        let mut report = won(&c, plan);
        report.cover_up_cost = 0;
        report.injury_cost = 0;
        let mut gear = crate::battle::GearReport::default();
        gear.changes.insert(item, -1);
        gear.parted.push((SQUAD[0], item));
        report.gear = Some(gear);
        let before = c.standing(CAISSON);
        let mut unharmed = c.clone();
        let filing = Filing::Account(Disclosure::Suppress);
        let news = c.file_report(&report, filing, None).unwrap();
        report.gear = None;
        unharmed.file_report(&report, filing, None).unwrap();
        let lost = CityEvent::LoanLost {
            item,
            standing: LOST_LOAN_STANDING,
        };
        assert!(news.contains(&lost), "{news:?}");
        assert!(!news.iter().any(|e| matches!(e, CityEvent::GearLost { .. })));
        assert_eq!(before, ALLIED);
        assert_eq!(
            c.standing(CAISSON) - unharmed.standing(CAISSON),
            LOST_LOAN_STANDING
        );
        assert!(!c.on_loan(item));
        c.funding = 1_000;
        c.buy(item).unwrap();
        assert!(c.on_loan(item));
        c.equip(SQUAD[1], item).unwrap();
    }

    #[test]
    fn a_captive_handed_over_does_what_a_sale_would_for_no_money() {
        let mut c = campaign();
        let id = CaptiveId(7);
        c.captives.push(Held {
            id,
            kind: UnitKind::Silt,
            large: false,
            owner: None,
            crew: None,
            host: SENATE,
            district: DistrictId(0),
            sample: false,
            day: 1,
            talked: false,
        });
        c.add_standing(SKYWARD, ALLIED);
        assert!(
            c.wishes(SKYWARD, 1)
                .iter()
                .any(|w| w.0 == Errand::HandOver(id))
        );
        requested(&mut c, SKYWARD, Errand::HandOver(id), true);
        let mut sold = c.clone();
        sold.settle_captive(id, Fate::Sell(SKYWARD)).unwrap();
        let funds = c.funding();
        assert_eq!(c.can_grant(SENATE), Err(CityError::NoRequest));
        let news = c.grant_request(SKYWARD).unwrap();
        assert_eq!(news, [CityEvent::AllianceMade(SKYWARD)]);
        assert_eq!((c.funding(), c.captives().len()), (funds, 0));
        assert_eq!(c.pressure, sold.pressure);
        assert!(
            sold.can_grant(SKYWARD).is_err(),
            "it is too late to give it"
        );
    }

    #[test]
    fn an_inquiry_lifts_a_crew_hurries_and_the_wounded_are_fit_tomorrow() {
        let mut c = allied(SENATE);
        let ward = DistrictId(2);
        let lift = |c: &Campaign| c.can_call(Favour::LiftInquiry, Some(ward));
        assert_eq!(lift(&c), Err(CityError::NoUse));
        c.closed.insert(ward, INQUIRY_DAYS);
        c.call_favour(Favour::LiftInquiry, Some(ward)).unwrap();
        assert_eq!(c.closed_for(ward), None);

        let mut c = allied(CAISSON);
        c.funding = 1_000;
        let lend = |c: &Campaign| c.can_call(Favour::LendCrew, None);
        assert_eq!(lend(&c), Err(CityError::NoUse));
        c.restore(Room::Quarters).unwrap();
        c.wait().unwrap();
        c.restore(Room::Laboratory).unwrap();
        c.call_favour(Favour::LendCrew, None).unwrap();
        c.wait().unwrap();
        assert_eq!(
            c.headquarters.status(Room::Laboratory, c.day()),
            RoomStatus::Open
        );

        let mut c = allied(BIOTECH_HOUSE);
        let heal = |c: &Campaign| c.can_call(Favour::PrivateWard, None);
        assert_eq!(heal(&c), Err(CityError::NoUse));
        assert!(c.roster.graft(SoldierId(1), c.day()));
        c.call_favour(Favour::PrivateWard, None).unwrap();
        c.wait().unwrap();
        assert!(c.roster.ready(c.day()).any(|s| s.id == SoldierId(1)));
    }

    #[test]
    fn a_buried_story_costs_neither_money_nor_secrecy() {
        let mut plain = campaign();
        let ward = cases(&plain)[0].0;
        let mut c = allied(PANORAMA);
        c.call_favour(Favour::BuryStory, None).unwrap();
        for c in [&mut plain, &mut c] {
            c.launch_with_squad(ward, &SQUAD).unwrap();
        }
        file(&mut plain, Some(Route::Pax));
        let news = file(&mut c, Some(Route::Pax));
        assert!(news.contains(&CityEvent::FavourUsed {
            favour: Favour::BuryStory,
            saved: 15,
        }));
        assert_eq!(c.funding() - plain.funding(), 15);
        assert_eq!(
            plain.secrecy(),
            pressure::MAX_LEVEL - pressure::SELECTIVE_LOSS
        );
        assert_eq!(c.secrecy(), pressure::MAX_LEVEL);
        assert!(!c.favour_ready(Favour::BuryStory));
    }

    #[test]
    fn the_reserve_pays_every_claim_from_the_next_mission_that_has_one() {
        let mut c = allied(RESERVE);
        c.call_favour(Favour::SettleBill, None).unwrap();
        let ward = cases(&c)[0].0;
        let plan = c.launch_with_squad(ward, &SQUAD).unwrap();
        let mut report = won(&c, plan);
        assert!(c.favours_for(&report).is_empty(), "nothing to pay");
        let victim = TEAMS
            .into_iter()
            .find(|&f| f != report.standing.faction)
            .unwrap();
        report.collateral.insert(victim, 400);
        let news = c.debrief(&report).unwrap();
        assert!(news.contains(&CityEvent::FavourUsed {
            favour: Favour::SettleBill,
            saved: 40,
        }));
        assert!(!c.favour_ready(Favour::SettleBill));
    }

    /// The same mission with and without something an ally arranged.
    fn missions(
        change: impl Fn(&mut Aid),
    ) -> Vec<(crate::replay::SimState, crate::replay::SimState)> {
        let mut pairs = Vec::new();
        for task in Task::ALL {
            let mut c = campaign();
            let ward = cases(&c)[0].0;
            c.incidents.get_mut(&ward).unwrap().task = task;
            c.pressure.add_spread(ward, pressure::FLOODED);
            let plan = c.launch_with_squad(ward, &SQUAD).unwrap();
            let mut helped = plan;
            change(&mut helped.aid);
            pairs.push((plan.start(), helped.start()));
        }
        pairs
    }

    #[test]
    fn a_gas_leak_sends_home_everyone_the_mission_is_not_about() {
        for (before, after) in missions(|aid| aid.emptied = true) {
            let [was, now] = [&before, &after].map(|s| s.battle().unwrap());
            let task = now.objective().task();
            let left = now.crowd().present();
            assert!(was.crowd().present().len() > 2);
            if task == Task::Evacuation {
                assert_eq!(left, was.crowd().present());
                continue;
            }
            let listed = now.protection().and_then(|p| p.occupant);
            for c in left {
                assert!(c.id() == crate::objectives::STAFF || Some(c.id()) == listed);
            }
            let patient = now.crowd().get(crate::objectives::STAFF).is_some();
            assert!(patient || task != Task::Rescue, "the patient stays");
        }
        let mut c = allied(POWER_UTILITY);
        let ward = cases(&c)[0].0;
        c.incidents.get_mut(&ward).unwrap().task = Task::Evacuation;
        let leak = c.can_call(Favour::GasLeak, Some(ward));
        assert_eq!(leak, Err(CityError::NoUse));
    }

    #[test]
    fn dry_mains_leave_no_silt_and_no_flood() {
        for (before, after) in missions(|aid| aid.dry = true) {
            let silt = |s: &crate::replay::SimState| {
                let b = s.battle().unwrap();
                b.units().filter(|u| u.kind() == UnitKind::Silt).count()
            };
            assert!(silt(&before) > 0);
            assert_eq!(silt(&after), 0);
            let main = |s: &crate::replay::SimState| {
                s.grid().iter().find_map(|(p, part)| {
                    let system = part?.embedded?.system;
                    (system == crate::grid::EmbeddedSystem::WaterMain).then_some(p)
                })
            };
            let wet = |mut s: crate::replay::SimState| {
                let at = main(&s)?;
                let water = |s: &crate::replay::SimState| {
                    let cells = s.grid().iter().map(|(p, _)| s.grid().surface(p));
                    cells
                        .filter(|w| *w == Some(crate::grid::Surface::Water))
                        .count()
                };
                let dry = water(&s);
                let hit = crate::replay::Command::Damage { at, amount: 500 };
                crate::replay::apply(&mut s, &hit).unwrap();
                Some(water(&s) > dry)
            };
            if main(&before).is_some() {
                assert_eq!((wet(before), wet(after)), (Some(true), Some(false)));
            }
        }
        let mut c = allied(WATER_MONOPOLY);
        let ward = DistrictId(1);
        c.call_favour(Favour::ShutWater, Some(ward)).unwrap();
        for left in (1..=DRY_DAYS).rev() {
            assert_eq!(c.dry_for(ward), Some(left));
            c.wait().unwrap();
        }
        assert_eq!(c.dry_for(ward), None);
    }

    #[test]
    fn skyward_names_every_window_wherever_it_stands() {
        for (before, after) in missions(|aid| aid.marked = true) {
            let told = |s: &crate::replay::SimState| s.battle().unwrap().window_tells(s.grid());
            let hidden: Vec<_> = after
                .battle()
                .unwrap()
                .crowd()
                .present()
                .iter()
                .filter(|c| c.nature() == Nature::Window)
                .map(|c| c.id())
                .collect();
            assert!(!hidden.is_empty());
            assert_eq!((told(&before), told(&after)), (vec![], hidden));
        }
    }

    #[test]
    fn two_armed_officers_hold_the_way_out() {
        use crate::battle::{Assignment, Command, Side};
        let officers = [UnitId(95), UnitId(96)];
        for (before, after) in missions(|aid| aid.officers = true) {
            assert!(before.battle().unwrap().unit(officers[0]).is_none());
            let mut s = after;
            let posts = officers.map(|id| {
                let unit = s.battle().unwrap().unit(id).unwrap();
                assert_eq!(unit.side(), Side::Faction(PAX));
                assert!(unit.weapon().is_some());
                unit.pos()
            });
            let end = crate::replay::Command::Battle(Command::EndTurn);
            while s.battle().unwrap().round_number() < 3 {
                crate::replay::apply(&mut s, &end).unwrap();
            }
            let b = s.battle().unwrap();
            for (id, post) in officers.into_iter().zip(posts) {
                if let Some(unit) = b.unit(id) {
                    assert_eq!(unit.pos(), post, "they never leave it");
                }
            }
            let team = b
                .responders()
                .iter()
                .find(|t| t.assignment == Assignment::HoldExit);
            assert_eq!(team.unwrap().intent(), "holding the exit");
        }
    }

    #[test]
    fn a_vatborn_is_lent_for_one_case_at_the_full_price() {
        let mut c = allied(BIOTECH_HOUSE);
        c.funding = 200;
        let ward = cases(&c)[0].0;
        c.borrow_vatborn(ward).unwrap();
        assert_eq!(c.funding(), 200 - SECRET_PRICE);
        assert_eq!(c.borrow_vatborn(ward), Err(CityError::NoUse));
        let mut parted = c.clone();
        parted.leave_alliance(BIOTECH_HOUSE).unwrap();
        assert!(!parted.aid(ward).vatborn);
        assert_eq!(parted.borrow_vatborn(ward), Err(CityError::NotAllied));

        let plan = c.launch_with_squad(ward, &SQUAD).unwrap();
        assert!(plan.aid.vatborn && !c.aid(ward).vatborn);
        let mut report = won(&c, plan);
        assert!(!report.vatborn_lost);
        let mut safe = c.clone();
        safe.debrief(&report).unwrap();
        report.vatborn_lost = true;
        let news = c.debrief(&report).unwrap();
        let standing = LOST_VATBORN_STANDING;
        assert!(news.contains(&CityEvent::VatbornLost { standing }));
        assert_eq!(
            safe.standing(BIOTECH_HOUSE) - c.standing(BIOTECH_HOUSE),
            -standing
        );
        let mut poor = allied(BIOTECH_HOUSE);
        poor.funding = SECRET_PRICE - 1;
        assert_eq!(
            poor.borrow_vatborn(cases(&poor)[0].0),
            Err(CityError::InsufficientFunds)
        );
    }

    #[test]
    fn a_vatborn_on_loan_arrives_beside_the_squad_in_every_kind_of_mission() {
        use crate::battle::Side;
        let id = UnitId(97);
        for (before, after) in missions(|aid| aid.vatborn = true) {
            assert!(before.battle().unwrap().unit(id).is_none());
            let b = after.battle().unwrap();
            let lent = b.unit(id).unwrap();
            assert_eq!(lent.side(), Side::Faction(BIOTECH_HOUSE));
            assert_eq!(lent.kind(), UnitKind::Vatborn);
            let mut squad = b.units().filter(|u| u.side() == Side::Squad);
            let near = |u: &crate::battle::Unit| {
                crate::civilians::noise_distance(u.pos(), lent.pos()) <= 4
            };
            assert!(squad.any(near), "{:?}", lent.pos());
        }
    }

    #[test]
    fn what_allies_arranged_goes_with_the_squad_and_is_used_up() {
        let mut c = allied(PAX);
        let ward = cases(&c)[0].0;
        c.call_favour(Favour::Officers, Some(ward)).unwrap();
        assert!(c.aid(ward).officers);
        let plan = c.launch_with_squad(ward, &SQUAD).unwrap();
        assert_eq!(
            plan.aid,
            Aid {
                officers: true,
                ..Aid::default()
            }
        );
        assert_eq!(c.aid(ward), Aid::default());
    }

    #[test]
    fn an_older_campaign_has_no_allies_until_it_catches_up() {
        let mut c = campaign();
        c.preserve_pre_alliances();
        c.add_standing(PAX, ALLIED);
        assert!(overnight(&mut c).is_empty());
        c.begin_alliances();
        overnight(&mut c);
        assert!(c.request(PAX).is_some());
    }
}
