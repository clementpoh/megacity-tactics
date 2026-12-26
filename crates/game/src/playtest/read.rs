//! Rebuilding a battle from its recording. A header that claims something its version could
//! not record is refused, so an edited or damaged file never plays as another battle.
use super::{
    header::{Arranged, Header},
    layout::Layout,
    orders::Entry,
    studies::Study,
    versions::*,
};
use sim::{
    battle::{
        Command, ImpactRules, early_ward::Returnee, shift::Brief, taps::Lead, trial::TrialKind,
    },
    city::{Changed, Graft, MissionPlan, PROTOTYPE_SEED, ResponseRules, StokerIntel},
    crews::Crew,
    factions::{Cooperation, TEAMS},
    grid::FactionId,
    issue::Signature,
    objectives::Task,
    office::Defence,
    orchard::Party,
    pressure::{Conditions, MAX_LEVEL},
    projects::{Briefing, Project},
    prototype_map::{BIOTECH_HOUSE, prototype_mission},
    replay::{Command as SimCommand, SimState, apply, legacy_state_hash, state_hash},
    results::{MissionContext, Stance},
    sites::{CAISSON, Location},
};
use std::io::{self, BufRead};

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

/// Play a recording again, showing each order to `observe` before it is applied.
pub(super) fn read_recording(
    mut reader: impl BufRead,
    mut observe: impl FnMut(Command),
) -> io::Result<SimState> {
    let mut line = Vec::new();
    reader.read_until(b'\n', &mut line)?;
    if !line.ends_with(b"\n") {
        return Err(invalid("missing replay header"));
    }
    let header: Header = serde_json::from_slice(&line)?;
    let mut state = header.start()?;
    loop {
        line.clear();
        reader.read_until(b'\n', &mut line)?;
        // A crash or write error can leave an incomplete final line.
        if !line.ends_with(b"\n") {
            return Ok(state);
        }
        let Entry(command) = serde_json::from_slice(&line)?;
        observe(command);
        let _ = apply(&mut state, &SimCommand::Battle(command));
    }
}

/// What the header names, once each name is known to be real.
struct Named {
    briefing: Briefing,
    crew: Option<Crew>,
    raid: Option<Defence>,
    changed: Changed,
    graft: Option<Graft>,
}

impl Header {
    /// The battle before its first order.
    fn start(&self) -> io::Result<SimState> {
        let named = self.names()?;
        if !self.is_supported(&named) {
            let version = self.version;
            return Err(invalid(&format!("unsupported replay version {version}")));
        }
        let state = if let Some((study, party)) = self.standalone() {
            self.start_study(study, party)?
        } else if self.version == 1 && self.site.is_none() {
            without_layout(prototype_mission(
                FactionId(self.owner),
                self.heat,
                self.seed,
            ))
        } else {
            self.start_mission(self.plan(named)?)?
        };
        let fingerprint = if self.version < 5 {
            legacy_state_hash
        } else {
            state_hash
        };
        if fingerprint(&state) != self.start_hash {
            return Err(invalid("replay starting state differs from this build"));
        }
        Ok(state)
    }

    fn names(&self) -> io::Result<Named> {
        let version = self.version;
        let briefing = self.briefing().ok_or_else(|| invalid("invalid research"))?;
        if !self.grafts_fit() {
            return Err(invalid("invalid grafts"));
        }
        if !self.growth_fits() {
            return Err(invalid("invalid knacks"));
        }
        let crew = |key: &String| {
            Crew::from_key(key)
                .filter(|_| version >= NAMED)
                .ok_or_else(|| invalid("invalid patrol"))
        };
        let crew = self.crew.as_ref().map(crew).transpose()?;
        let house = self.is_at(Location::OFFICE);
        let staffed = self.squad.is_some();
        let raid = match &self.raid {
            Some(raid) => Some(
                raid.defence()
                    .filter(|_| version >= OFFICE_RAID && house && staffed && self.trial.is_none())
                    .ok_or_else(|| invalid("invalid raid"))?,
            ),
            None if house => return Err(invalid("missing raid on the office")),
            None => None,
        };
        let who = self.layout.as_ref().and_then(|l| l.changed);
        let below = |l: &Layout| l.okoro_lead.is_some() || l.shift_brief.is_some();
        let changed = Changed::decode(who)
            .filter(|_| {
                who.is_none() || (version >= CHANGED && self.layout.as_ref().is_some_and(below))
            })
            .ok_or_else(|| invalid("invalid worker"))?;
        let graft = match (self.vatborn_escape, self.bulwark_breach) {
            (false, false) => None,
            (true, false) if version >= 24 => Some(Graft::Vatborn),
            (false, true) if version >= 25 && staffed => Some(Graft::Bulwark),
            _ => return Err(invalid("invalid Amarant incident")),
        };
        Ok(Named {
            briefing,
            crew,
            raid,
            changed,
            graft,
        })
    }

    fn is_at(&self, location: Location) -> bool {
        self.site.as_ref() == Some(&location.key())
    }

    fn asks_for(&self, task: Task) -> bool {
        self.task.as_deref() == Some(task.name())
    }

    fn trial(&self) -> Option<TrialKind> {
        self.trial.as_ref().map(|t| t.0)
    }

    fn standalone(&self) -> Option<(Study, Party)> {
        Study::from_site(self.site.as_deref()?, self.large_stoker)
    }

    /// Whether everything here could be recorded by this version, along with what it needs.
    fn is_supported(&self, named: &Named) -> bool {
        let staffed = self.squad.is_some();
        let trial = self.trial();
        let stoker = self.stoker_known.is_some();
        let patrol = named.crew.is_some();
        let calm = |(secrecy, spread)| secrecy <= MAX_LEVEL && spread <= MAX_LEVEL;
        let issue_fits = self.issue.as_ref().is_some_and(|i| {
            (self.version >= GIFTS || i.gifts.is_empty())
                && (i.signature.as_deref())
                    .is_none_or(|s| self.version >= SIGNATURE && Signature::from_key(s).is_some())
                && i.gifts
                    .iter()
                    .all(|code| Project::from_code(code).is_some())
                && self.conditions.is_some()
                && TEAMS.contains(&FactionId(i.employer))
        });
        let graft_fits = named.graft.is_some_and(|graft| {
            trial.is_none()
                && !stoker
                && self.is_at(graft.location())
                && self.asks_for(Task::Combat)
                && self.owner == BIOTECH_HOUSE.0
                && self.conditions.is_some()
        });
        let used = [
            (self.task.is_some() || self.team.is_some(), 3, true),
            (staffed, 6, true),
            (
                self.conditions.is_some(),
                8,
                self.conditions.is_some_and(calm),
            ),
            (trial.is_some(), 10, true),
            (trial == Some(TrialKind::DryLedger), 11, true),
            (stoker, 11, staffed),
            (
                self.large_stoker,
                14,
                stoker || self.site.as_deref() == Some("stoker"),
            ),
            (named.graft.is_some(), 24, graft_fits),
            (self.issue.is_some(), 32, issue_fits),
            (self.salvage, SALVAGE, staffed),
            (self.spread, SPREAD, staffed),
            (self.goods, GOODS, named.crew == Some(Crew::Ferrymen)),
            (self.breach, BREACH, named.crew == Some(Crew::OldGarrison)),
            (!self.aid.is_empty(), ALLIANCES, staffed),
            (self.borer, BORER, patrol),
            (self.husk, HUSK, patrol && !self.borer),
            (
                self.murmuration,
                MURMURATION,
                patrol && !self.borer && !self.husk,
            ),
            (self.aid.contains(&Arranged::Vatborn), LAST_SECRETS, true),
        ];
        (1..=VERSION).contains(&self.version)
            && (used.into_iter())
                .all(|(used, since, fits)| !used || (self.version >= since && fits))
            && (!self.east_ward || self.version == 9)
            && match &self.layout {
                Some(layout) => self.version >= 4 && self.fits_layout(layout, named.graft),
                None => self.version < 4,
            }
    }

    fn fits_layout(&self, l: &Layout, graft: Option<Graft>) -> bool {
        let staffed = self.squad.is_some();
        // The opening's own cases, each at one address with one task.
        let scripted = |since, place, task, owner: Option<FactionId>| {
            self.version >= since
                && l.extraction
                && staffed
                && self.trial.is_none()
                && self.is_at(place)
                && self.asks_for(task)
                && self.team.is_none()
                && self.stoker_known.is_none()
                && owner.is_none_or(|owner| self.owner == owner.0)
        };
        let ward = |code| {
            Returnee::decode(code).is_some()
                && graft.is_none()
                && l.shift_brief.is_none()
                && l.okoro_lead.is_none()
                && scripted(
                    27,
                    Location::EAST_WARD,
                    Task::Evacuation,
                    Some(BIOTECH_HOUSE),
                )
        };
        let shift = |code| {
            Brief::decode(code).is_some()
                && graft.is_none()
                && l.okoro_lead.is_none()
                && scripted(26, Location::B42, Task::Rescue, Some(CAISSON))
        };
        let search = matches!(
            self.standalone(),
            Some((Study::OrchardSearch | Study::Founders, _))
        );
        l.ward_patient.is_none_or(ward)
            && l.shift_brief.is_none_or(shift)
            && (l.okoro_lead.is_none() || scripted(23, Location::CONCOURSE, Task::Evacuation, None))
            && (!l.extraction
                || (self.version >= 18
                    && l.civilian_health
                    && (l.persistent_exits || search)
                    && (staffed || search || self.trial() == Some(TrialKind::LastTram))))
            && (l.survivor.is_none() || (l.extraction && staffed))
    }

    fn start_study(&self, study: Study, party: Party) -> io::Result<SimState> {
        let layout =
            (self.layout.as_ref()).ok_or_else(|| io::Error::other("missing study layout"))?;
        let state = study.replay(layout, party);
        let since = match study {
            Study::Orchard => 9,
            Study::Stoker | Study::LargeStoker | Study::Founders => 10,
            Study::Bulwark => 15,
            Study::Vatborn => 16,
            Study::OrchardSearch => 17,
            Study::Office => OFFICE_RAID,
            Study::Borer => BORER,
            Study::Husk => HUSK,
            Study::Murmuration => MURMURATION,
        };
        let opening = matches!(
            study,
            Study::Orchard | Study::OrchardSearch | Study::Founders
        );
        // Everything else that a dispatch can have needs a squad, a patrol or conditions.
        if self.version < since
            || (opening && party == Party::Four && self.version < CHANGED)
            || (study == Study::Founders && !layout.extraction)
            || self.east_ward
            || self.trial.is_some()
            || self.squad.is_some()
            || self.conditions.is_some()
            || self.crew.is_some()
            || self.task.is_some()
            || self.team.is_some()
            || self.owner != 0
            || self.heat != 0
            || self.seed != study.seed()
            || *layout != Layout::capture(0, &state)
        {
            return Err(invalid("invalid standalone study"));
        }
        Ok(state)
    }

    fn plan(&self, named: Named) -> io::Result<MissionPlan> {
        let version = self.version;
        let layout = self.layout.as_ref();
        let location = (self.site.as_deref())
            .filter(|_| version >= 2)
            .and_then(Location::from_key)
            .ok_or_else(|| invalid("missing or unknown mission location"))?;
        let task = if version == 2 {
            Task::Combat
        } else {
            (Task::ALL.into_iter())
                .find(|&task| self.asks_for(task))
                .ok_or_else(|| invalid("unknown objective"))?
        };
        let eligible = |(_, spread)| StokerIntel::eligible(task, spread);
        if self.stoker_known.is_some() && !self.conditions.is_some_and(eligible) {
            return Err(invalid("unexpected Stoker"));
        }
        let team = self.team.map(FactionId);
        if team.is_some_and(|f| !TEAMS.contains(&f)) {
            return Err(invalid("unknown responder"));
        }
        let lineup = match &self.squad {
            Some(entries) => Some(
                self.lineup(entries, named.briefing)
                    .ok_or_else(|| invalid("invalid squad"))?,
            ),
            None => None,
        };
        Ok(MissionPlan {
            opening: None,
            changed: named.changed,
            response: if self.trial.is_some() || version < 20 {
                ResponseRules::Original
            } else if version == 20 {
                ResponseRules::Coverage
            } else {
                let [visitor, host] = self.reserved.unwrap_or_default().map(|reserved| {
                    if reserved {
                        Cooperation::Reserved
                    } else {
                        Cooperation::Open
                    }
                });
                ResponseRules::Teams { visitor, host }
            },
            early_ward: layout
                .and_then(|l| l.ward_patient)
                .and_then(Returnee::decode),
            third_shift: layout.and_then(|l| l.shift_brief).and_then(Brief::decode),
            two_taps: layout
                .and_then(|l| l.okoro_lead)
                .map(|okoro| if okoro { Lead::Okoro } else { Lead::Manifest }),
            contact: None,
            graft: named.graft,
            raid: named.raid,
            large_stoker: self.large_stoker,
            stoker: self.stoker_known.map(|known| {
                if known {
                    StokerIntel::Catalogued
                } else {
                    StokerIntel::Unstudied
                }
            }),
            issue: self.issue.clone().map(Into::into),
            crew: named.crew,
            salvage: self.salvage,
            spread: self.spread,
            goods: self.goods,
            breach: self.breach,
            borer: self.borer,
            husk: self.husk,
            murmuration: self.murmuration,
            aid: Arranged::aid(&self.aid),
            conditions: (self.conditions).map(|(secrecy, spread)| Conditions { secrecy, spread }),
            lineup,
            city_seed: layout.map_or(PROTOTYPE_SEED, |l| l.city_seed),
            location,
            heat: self.heat,
            seed: self.seed,
            task,
            team,
            context: MissionContext {
                district_owner: FactionId(self.owner),
                stance: Stance::Requested,
            },
            district: location.building().district(),
        })
    }

    fn start_mission(&self, plan: MissionPlan) -> io::Result<SimState> {
        let layout = self.layout.as_ref();
        let first_trial = self.east_ward.then_some(TrialKind::EastWard);
        let state = if let Some(kind) = self.trial().or(first_trial) {
            let (_, initial) = SimState::trial(kind)
                .filter(|(expected, _)| plan == *expected)
                .ok_or_else(|| io::Error::other("standalone dispatch changed"))?;
            layout
                .ok_or_else(|| io::Error::other("missing trial layout"))?
                .apply_rules(initial)
        } else {
            match layout {
                Some(layout) => layout.start(plan),
                None => without_layout(plan.start_legacy()),
            }
        };
        if layout.is_some_and(|l| *l != Layout::capture(plan.city_seed, &state)) {
            return Err(invalid("section layout or piece version changed"));
        }
        Ok(state)
    }
}

/// The rules of the first three versions, which recorded no layout.
fn without_layout(state: SimState) -> SimState {
    state
        .with_legacy_injuries()
        .with_impact_rules(ImpactRules::Original)
        .with_amphibious_silt(false)
        .without_collapse()
}
