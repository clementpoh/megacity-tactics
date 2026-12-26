//! One versioned journal per campaign. Replay through the same command boundaries
//! as live play. No Bevy entities or mutable simulation internals on disk.
use crate::{
    battle_view::{BattlePaused, BattleSim, Dispatch},
    city::CityLayer,
    playtest::{Entry, Layout},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim::{
    city::{MissionPlan, PROTOTYPE_SEED},
    disclosure::{Filing, Route},
    grid::FactionId,
    headquarters::Room,
    heat::DistrictId,
    replay::{Command, apply, state_hash},
    results::{Disclosure, mission_report},
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// What a journal is saved as now.
pub const VERSION: u8 = 82;
/// First version with the projects behind the Borer, the Husk and the Murmuration, and what
/// they lead to (ADR 0016).
const INVENTIONS: u8 = 82;
/// First version in which a Murmuration can come with a patrol (ADR 0061).
const MURMURATION: u8 = 79;
/// First version with additional ways to earn uncanny Knacks.
const UNCANNY_DEEDS: u8 = 75;
/// First version with the secret technology that allies lend (ADR 0057).
const SECRETS: u8 = 74;
/// First version with the seal, the lamp, the stand-in projector and the litany.
const MORE_SECRETS: u8 = 76;
/// First version with the Garrison rifle and the Vatborn on loan.
const LAST_SECRETS: u8 = 80;
/// First version in which friends send tip-offs (ADR 0057).
const TIPS: u8 = 81;
/// First version in which a Husk can come with a patrol (ADR 0060).
const HUSK: u8 = 73;
/// Personal press contact, Veteran slots and AP training.
const VETERANS: u8 = 72;
/// First version in which Reflex grows in the field (ADR 0029).
const REFLEXES: u8 = 71;
/// First version in which a Borer can come with a patrol (ADR 0059).
const BORER: u8 = 70;
/// Older laboratory work orders keep their original price on every replay.
const LAB_PRICE: u8 = 69;
/// First version with helmets to choose (ADR 0024).
const HELMETS: u8 = 68;
/// First version with alliances (ADR 0057).
const ALLIANCES: u8 = 67;
/// First journal that can commission civilian suppression therapy.
const SUPPRESSION: u8 = 66;
/// First version in which the Ferrymen also have one restricted item a week (ADR 0053).
const RESTRICTED: u8 = 65;
/// First version with the items that each faction sells only to its friends (ADR 0058).
const FRIENDS_RANGE: u8 = 64;
/// First version with expanded knacks and pair histories (ADR 0037).
const TALENTS: u8 = 63;
/// First version in which the Ferrymen sell to the Bureau (ADR 0053).
const MARKET: u8 = 60;
/// The first version whose Old Garrison brings a breaching charge.
const BREACH: u8 = 62;
/// First version with an item from every faction that anyone can buy (ADR 0058).
const OPEN_RANGE: u8 = 59;
/// First version in which the Ferrymen come for a crate (ADR 0053).
const GOODS: u8 = 58;
/// First version in which Evenhand lends to the Bureau (ADR 0053).
const LENDER: u8 = 57;
/// First version in which friendly factions give better terms (ADR 0057).
const FRIENDS: u8 = 54;
/// First version that counts deeds towards the second set of knacks (ADR 0037).
const FIELDCRAFT: u8 = 52;
/// The first version that counts deeds towards the third.
const STREETCRAFT: u8 = 56;
/// First version in which the Bureau can raid a building (ADR 0056).
const FORAYS: u8 = 49;
/// First version whose squad starts in pairs by turn order (ADR 0037).
const SPREAD: u8 = 46;
/// First version whose opening takes nobody and casts a changed worker (ADR 0054).
const CHANGED: u8 = 42;
/// First version whose office can be raided (ADR 0017).
const RAIDS: u8 = 48;
/// First version whose patrols belong to a named group that keeps its client secret
/// (ADR 0053).
const NAMED: u8 = 41;
/// First version whose patrols carry their employer's kit (ADR 0022).
const ISSUED: u8 = 35;
/// The first journal that can dig below the office.
const DIGGING: u8 = 34;
/// The first journal with case boards (ADR 0016).
const BOARDS: u8 = 38;
/// The first version to store the campaign seed. Earlier saves all used `PROTOTYPE_SEED`.
const SEEDED: u8 = 19;
/// The first version to bring captives home. Older reports listed them and let them go.
const CAPTIVES: u8 = 30;
/// First version in which captives can be questioned (ADR 0027).
const QUESTIONS: u8 = 37;
/// First version in which agents choose their equipment (ADR 0024).
const LOADOUTS: u8 = 31;
/// First version with belt items, and with buying more of them (ADR 0024).
const BELTS: u8 = 36;
/// First version with backpacks (ADR 0024).
const BACKPACKS: u8 = 51;
/// The first version whose missions can cost the Bureau gear.
const SALVAGE: u8 = 39;
/// First version with makers, who sell more than belt items and can refuse.
const MAKERS: u8 = 40;
/// First version with professionals on the payroll and leased rooms (ADR 0017, 0048).
const BUREAU: u8 = 45;
/// First version in which findings can be shared (ADR 0016).
const SHARING: u8 = 44;
/// The first version that can give an agent muscle grafts (research H6).
const GRAFTS: u8 = 43;
/// First version with the research web (ADR 0016).
const RESEARCH: u8 = 32;

/// The three secrets that allies lent first. The others came later.
pub(crate) fn is_first_secret(item: sim::equipment::Item) -> bool {
    use sim::equipment::{Belt, Item};
    let Item::Belt(_, belt) = item else {
        return false;
    };
    matches!(
        belt,
        Belt::CrowdStunner | Belt::MainsKey | Belt::KeystoneCharge
    )
}

/// The first version whose journals can name `item`. Add a line here with each new range.
fn introduced(item: sim::equipment::Item) -> u8 {
    use sim::equipment::{Backpack, Belt, Item};
    match item {
        Item::Belt(_, Belt::HomeCharge | Belt::LastStand)
        | Item::Backpack(Backpack::CuttingRig | Backpack::FlightHarness) => INVENTIONS,
        Item::Helmet(_) => HELMETS,
        Item::Main(_) if item.is_secret() => LAST_SECRETS,
        _ if is_first_secret(item) => SECRETS,
        _ if item.is_secret() => MORE_SECRETS,
        _ if item.is_open_range() => OPEN_RANGE,
        _ if item.is_for_friends() => FRIENDS_RANGE,
        Item::Backpack(_) => BACKPACKS,
        Item::Belt(..) => BELTS,
        Item::Main(_) | Item::Secondary(_) | Item::Armour(_) => LOADOUTS,
    }
}

/// The first version whose journals can start `project`.
fn proposed(project: sim::projects::Project) -> u8 {
    use sim::projects::Project::*;
    match project {
        HomeCharges | SedativeDarts | SpotterDrone | GutStone | HuskTissue | FlockDissection
        | CuttingRig | LastStand | FlightHarness => INVENTIONS,
        _ => RESEARCH,
    }
}

#[derive(Serialize, Deserialize)]
struct Attempt {
    /// Whether the captives in its report reached headquarters.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    captives: bool,
    /// Only completed escape victories have a decision. False means return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retained_vatborn: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chosen: Option<Vec<u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reference: Option<u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    stoker: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    large_stoker: bool,
    #[serde(default)]
    pressure: bool,
    #[serde(default)]
    staffed: bool,
    #[serde(default)]
    proficiency: bool,
    #[serde(default)]
    knacks: bool,
    #[serde(default)]
    spotting: bool,
    #[serde(default)]
    specialists: bool,
    /// Since v31. Older dispatches replay with the standard issue.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    loadouts: bool,
    /// Since v35. Older dispatches replay with one pistol on the patrol.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    issued: bool,
    /// Since v41. Older dispatches replay with an anonymous patrol.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    named: bool,
    /// Whether anyone carried a belt item. Since v36: older dispatches had empty belts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    belts: bool,
    /// Whether the dead dropped their gear and the stores felt it. Since v39.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    salvage: bool,
    /// Whether the squad started in pairs by turn order. Since v46.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    spread: bool,
    /// Whether deeds counted towards the second set of knacks. Since v52.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    fieldcraft: bool,
    /// Whether the Ferrymen came for a crate. Since v58.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    goods: bool,
    /// Whether the Old Garrison brought a breaching charge. Since v62.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    breach: bool,
    /// Whether a Borer took the place of one of the patrol. Since v68.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    borer: bool,
    /// The same for a Husk. Since v70.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    husk: bool,
    /// The same for a Murmuration. Since v75.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    murmuration: bool,
    /// The same for the third set. Since v56.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    streetcraft: bool,
    /// Track personal and shared deeds from the expanded catalogue since v63.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    talents: bool,
    /// Whether quick reactions counted towards Reflex. Since v71.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reflexes: bool,
    /// Keep fixed AP and team-wide press credit on resumed Reflex-era attempts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    legacy_growth: bool,
    /// Keep the original uncanny deeds on resumed Veteran-era attempts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    legacy_uncanny: bool,
    layout: Layout,
    start_hash: u64,
    district: u8,
    site: String,
    /// What a raid on the site went for. `None` for a case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raid: Option<String>,
    task: String,
    team: Option<u8>,
    commands: Vec<Entry>,
    hash: u64,
}
impl Attempt {
    fn capture(dispatch: Dispatch<'_>) -> Self {
        let (plan, sim) = dispatch.parts();
        Self {
            captives: true,
            retained_vatborn: None,
            chosen: plan
                .lineup
                .filter(|l| l.tracks_specialists() && (plan.stoker.is_none() || plan.large_stoker))
                .map(|l| l.members().map(|s| s.id.0).collect()),
            reference: plan.contact.map(|contact| contact.agent.0),
            stoker: plan.stoker.is_some(),
            large_stoker: plan.large_stoker,
            pressure: plan.conditions.is_some(),
            staffed: plan.lineup.is_some(),
            proficiency: plan.lineup.is_some_and(|l| l.tracks_proficiency()),
            specialists: plan.lineup.is_some_and(|l| l.tracks_specialists()),
            spotting: plan.lineup.is_some_and(|l| l.tracks_spotting()),
            knacks: plan.lineup.is_some_and(|l| l.tracks_knacks()),
            loadouts: plan.lineup.is_some_and(|l| l.has_loadouts()),
            issued: plan.issue.is_some(),
            named: plan.crew.is_some(),
            // The opening keeps the old issue, whatever its lineup holds.
            belts: !plan.is_opening() && plan.lineup.is_some_and(|l| l.has_belts()),
            salvage: plan.salvage,
            spread: plan.spread,
            fieldcraft: plan.lineup.is_some_and(|l| l.tracks_fieldcraft()),
            goods: plan.goods,
            breach: plan.breach,
            borer: plan.borer,
            husk: plan.husk,
            murmuration: plan.murmuration,
            legacy_uncanny: plan
                .lineup
                .is_some_and(|l| l.tracks_veterans() && !l.tracks_uncanny_deeds()),
            legacy_growth: plan
                .lineup
                .is_some_and(|l| l.tracks_reflexes() && !l.tracks_veterans()),
            talents: plan.lineup.is_some_and(|l| l.tracks_talents()),
            reflexes: plan.lineup.is_some_and(|l| l.tracks_reflexes()),
            streetcraft: plan.lineup.is_some_and(|l| l.tracks_streetcraft()),
            layout: Layout::capture(plan.city_seed, sim.start()),
            start_hash: state_hash(sim.start()),
            district: plan.district.0,
            site: plan.location.key(),
            raid: plan.context.stance.raid().map(|r| r.goal.key().into()),
            task: plan.task.name().into(),
            team: plan.team.map(|f| f.0),
            commands: sim
                .log()
                .iter()
                .map(|c| match c {
                    Command::Battle(c) => Entry(*c),
                    _ => unreachable!("only tactical orders are recorded"),
                })
                .collect(),
            hash: state_hash(sim.state()),
        }
    }
    fn replay(
        &mut self,
        city: &mut CityLayer,
        version: u8,
    ) -> io::Result<(MissionPlan, sim::replay::SimState)> {
        let legacy = version == 2;
        if self.large_stoker && (version < 13 || !self.stoker || !self.specialists) {
            return Err(invalid("inconsistent large Stoker"));
        }
        if self.specialists && (version < 11 || !self.spotting) {
            return Err(invalid("inconsistent specialist rules"));
        }
        if self.stoker && (version < 10 || !self.spotting) {
            return Err(invalid("inconsistent Stoker campaign rules"));
        }
        if (self.loadouts && self.chosen.is_none()) || (self.belts && !self.loadouts) {
            return Err(invalid("inconsistent loadout rules"));
        }
        if self.salvage && (version < SALVAGE || !self.loadouts) {
            return Err(invalid("inconsistent salvage rules"));
        }
        if self.spread && (version < SPREAD || !self.salvage) {
            return Err(invalid("inconsistent starting positions"));
        }
        if (self.fieldcraft && (version < FIELDCRAFT || !self.specialists))
            || (self.reflexes && (version < REFLEXES || !self.talents))
            || (self.legacy_growth && !self.reflexes)
            || (self.legacy_uncanny
                && (version < UNCANNY_DEEDS || self.legacy_growth || !self.reflexes))
            || (self.talents && (version < TALENTS || !self.streetcraft))
            || (self.streetcraft && (version < STREETCRAFT || !self.fieldcraft))
        {
            return Err(invalid("inconsistent growth rules"));
        }
        if self.goods && (version < GOODS || !self.named) {
            return Err(invalid("inconsistent crate rules"));
        }
        if self.breach && (version < BREACH || !self.named) {
            return Err(invalid("inconsistent charge rules"));
        }
        if self.borer && (version < BORER || !self.named) {
            return Err(invalid("inconsistent Borer rules"));
        }
        if self.husk && (version < HUSK || !self.named || self.borer) {
            return Err(invalid("inconsistent Husk rules"));
        }
        if self.murmuration && (version < MURMURATION || !self.named || self.borer || self.husk) {
            return Err(invalid("inconsistent Murmuration rules"));
        }
        if (self.issued && version < ISSUED) || (self.named && version < NAMED) {
            return Err(invalid("inconsistent patrol rules"));
        }
        let district = DistrictId(self.district);
        if self.spotting && !(self.staffed && self.proficiency && self.pressure && self.knacks) {
            return Err(invalid("inconsistent spotting rules"));
        }
        let plan = if let Some(plan) = city.campaign.mission().filter(|p| p.is_opening()) {
            let badges: Vec<_> = plan
                .lineup
                .into_iter()
                .flat_map(sim::soldiers::Lineup::members)
                .map(|s| s.id.0)
                .collect();
            if version < 17
                || district != plan.district
                || self.chosen.as_ref() != Some(&badges)
                || self.loadouts
                || !(self.specialists && self.spotting && self.layout.extraction)
                || self.layout != Layout::capture(plan.city_seed, &self.layout.start(plan))
            {
                return Err(invalid("invalid Morning Shift checkpoint"));
            }
            Ok(plan)
        } else if let Some(chosen) = &self.chosen {
            if version < 15 || !self.specialists || self.stoker != self.large_stoker {
                return Err(invalid("inconsistent squad selection"));
            }
            let ids: Vec<_> = chosen
                .iter()
                .copied()
                .map(sim::soldiers::SoldierId)
                .collect();
            if let Some(goal) = &self.raid {
                let site = sim::sites::Location::from_key(&self.site).map(|l| l.building());
                let (site, goal) = site
                    .zip(sim::city::Goal::from_key(goal))
                    .filter(|_| version >= FORAYS && self.salvage && self.spread)
                    .ok_or_else(|| invalid("invalid raid"))?;
                city.campaign.raid(site, goal, &ids)
            } else if self.belts {
                city.campaign.launch_with_squad(district, &ids)
            } else if self.loadouts {
                city.campaign.launch_pre_belts(district, &ids)
            } else {
                city.campaign.launch_pre_loadouts(district, &ids)
            }
        } else if !self.staffed {
            city.campaign.launch_legacy(district)
        } else if self.large_stoker {
            city.campaign.launch_pre_selection(district)
        } else if self.specialists {
            city.campaign.launch_pre_large(district)
        } else if self.stoker {
            city.campaign.launch_pre_specialists(district)
        } else if self.spotting {
            city.campaign.launch_pre_research(district)
        } else if self.proficiency && self.pressure && self.knacks {
            city.campaign.launch_pre_spotting(district)
        } else if self.proficiency && self.pressure {
            city.campaign.launch_pre_knacks(district)
        } else if self.proficiency {
            city.campaign.launch_pre_pressure(district)
        } else {
            city.campaign.launch_pre_proficiency(district)
        }
        .map_err(|_| invalid("invalid dispatch"))?;
        let plan = if self.issued {
            plan
        } else {
            city.campaign
                .recall_issue()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.named {
            plan
        } else {
            city.campaign
                .recall_crew()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.salvage {
            plan
        } else {
            city.campaign
                .recall_salvage()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.spread {
            plan
        } else {
            city.campaign
                .recall_spread()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        // The journal version changes on resave. Keep each historical dispatch's rules.
        if version < VETERANS && self.reflexes {
            self.legacy_growth = true;
        }
        if version < UNCANNY_DEEDS && self.reflexes && !self.legacy_growth {
            self.legacy_uncanny = true;
        }
        let plan = if self.legacy_uncanny {
            city.campaign
                .recall_uncanny_deeds()
                .map_err(|_| invalid("invalid dispatch"))?
        } else if self.legacy_growth {
            city.campaign
                .recall_veterans()
                .map_err(|_| invalid("invalid dispatch"))?
        } else if self.reflexes {
            plan
        } else if self.talents {
            city.campaign
                .recall_reflexes()
                .map_err(|_| invalid("invalid dispatch"))?
        } else if self.streetcraft {
            city.campaign
                .recall_talents()
                .map_err(|_| invalid("invalid dispatch"))?
        } else if self.fieldcraft {
            city.campaign
                .recall_streetcraft()
                .map_err(|_| invalid("invalid dispatch"))?
        } else {
            city.campaign
                .recall_fieldcraft()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.goods {
            plan
        } else {
            city.campaign
                .recall_goods()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.breach {
            plan
        } else {
            city.campaign
                .recall_breach()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.borer {
            plan
        } else {
            city.campaign
                .recall_borer()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.husk {
            plan
        } else {
            city.campaign
                .recall_husk()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        let plan = if self.murmuration {
            plan
        } else {
            city.campaign
                .recall_murmuration()
                .map_err(|_| invalid("invalid dispatch"))?
        };
        if plan.issue.is_some() != self.issued
            || plan.crew.is_some() != self.named
            || plan.salvage != self.salvage
            || plan.spread != self.spread
            || plan.goods != self.goods
            || plan.breach != self.breach
            || plan.borer != self.borer
            || plan.husk != self.husk
            || plan.murmuration != self.murmuration
            || plan.lineup.is_some_and(|l| l.tracks_fieldcraft()) != self.fieldcraft
            || plan.lineup.is_some_and(|l| l.tracks_talents()) != self.talents
            || plan.lineup.is_some_and(|l| l.tracks_reflexes()) != self.reflexes
            || plan.lineup.is_some_and(|l| l.tracks_veterans())
                != (self.reflexes && !self.legacy_growth)
            || plan.lineup.is_some_and(|l| l.tracks_uncanny_deeds())
                != (self.reflexes && !self.legacy_growth && !self.legacy_uncanny)
            || plan.lineup.is_some_and(|l| l.tracks_streetcraft()) != self.streetcraft
            || plan.contact.map(|person| person.agent.0) != self.reference
            || plan.stoker.is_some() != self.stoker
            || plan.location.key() != self.site
            || plan.context.stance.raid().is_some() != self.raid.is_some()
            || plan.task.name() != self.task
            || plan.team.map(|f| f.0) != self.team
        {
            return Err(invalid("campaign assignment changed"));
        }
        if self.layout.extraction
            && (version < 16
                || !self.staffed
                || self.layout.survivor
                    != city
                        .campaign
                        .roster()
                        .recovery_target(district)
                        .map(|id| id.0))
        {
            return Err(invalid("invalid recovery assignment"));
        }
        let mut state = self.layout.start(plan);
        let fingerprint = match version {
            2 => sim::replay::legacy_state_hash,
            3..=14 => sim::replay::pre_assistance_state_hash,
            _ => state_hash,
        };
        if Layout::capture(plan.city_seed, &state) != self.layout
            || fingerprint(&state) != self.start_hash
        {
            return Err(invalid("campaign section layout or initial state changed"));
        }
        if legacy {
            self.start_hash = state_hash(&state);
        }
        for entry in &self.commands {
            let _ = apply(&mut state, &Command::Battle(entry.0));
        }
        if fingerprint(&state) != self.hash {
            return Err(invalid("campaign battle differs from this build"));
        }
        if version < 15 {
            self.hash = state_hash(&state);
        }
        Ok((plan, state))
    }
}

// Keep the named route on the filing, never on a live tactical attempt.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Route")]
enum SavedRoute {
    Suppress,
    Pax,
    Panorama,
    Senate,
    Publish,
}

/// What became of a captive. Factions are saved by number.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SavedFate {
    Return,
    Ransom,
    Sell(u8),
    PutDown,
}

impl From<sim::city::Fate> for SavedFate {
    fn from(fate: sim::city::Fate) -> Self {
        use sim::city::Fate;
        match fate {
            Fate::Return => Self::Return,
            Fate::Ransom => Self::Ransom,
            Fate::Sell(buyer) => Self::Sell(buyer.0),
            Fate::PutDown => Self::PutDown,
        }
    }
}

impl From<SavedFate> for sim::city::Fate {
    fn from(fate: SavedFate) -> Self {
        match fate {
            SavedFate::Return => Self::Return,
            SavedFate::Ransom => Self::Ransom,
            SavedFate::Sell(buyer) => Self::Sell(sim::grid::FactionId(buyer)),
            SavedFate::PutDown => Self::PutDown,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(remote = "sim::city::StatementUse", rename_all = "snake_case")]
enum SavedUse {
    Share,
    Silence,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(remote = "sim::city::Payment", rename_all = "snake_case")]
enum SavedPayment {
    Funds,
    Favour,
    Gear,
    Licence,
}

/// An order about the lender.
#[derive(Clone, Copy)]
pub(crate) enum Deal {
    Borrow,
    Repay,
    Settle(sim::city::LenderVerdict),
}

/// An order about an alliance (ADR 0057).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pact {
    /// Hand over what a faction asked for.
    Grant(FactionId),
    Refuse(FactionId),
    Leave(FactionId),
    Favour(sim::city::Favour, Option<DistrictId>),
    /// Borrow House Amarant's Vatborn for the case in a ward.
    Vatborn(DistrictId),
}

impl Pact {
    pub fn carry_out(
        self,
        c: &mut sim::city::Campaign,
    ) -> Result<Vec<sim::city::CityEvent>, sim::city::CityError> {
        match self {
            Self::Grant(faction) => c.grant_request(faction),
            Self::Refuse(faction) => c.refuse_request(faction),
            Self::Leave(faction) => c.leave_alliance(faction),
            Self::Favour(favour, ward) => c.call_favour(favour, ward),
            Self::Vatborn(ward) => c.borrow_vatborn(ward).map(|()| Vec::new()),
        }
    }
}

impl From<Pact> for Decision {
    fn from(pact: Pact) -> Self {
        let answer = |FactionId(faction), answer| Self::Ally { faction, answer };
        match pact {
            Pact::Grant(faction) => answer(faction, Answer::Grant),
            Pact::Refuse(faction) => answer(faction, Answer::Refuse),
            Pact::Leave(faction) => answer(faction, Answer::Leave),
            Pact::Favour(favour, ward) => Self::Favour {
                favour: favour.key().into(),
                ward: ward.map(|d| d.0),
            },
            Pact::Vatborn(ward) => Self::BorrowVatborn(ward.0),
        }
    }
}

impl Decision {
    fn pact(&self) -> Option<Pact> {
        match self {
            Self::Ally { faction, answer } => {
                let faction = FactionId(*faction);
                Some(match answer {
                    Answer::Grant => Pact::Grant(faction),
                    Answer::Refuse => Pact::Refuse(faction),
                    Answer::Leave => Pact::Leave(faction),
                })
            }
            Self::Favour { favour, ward } => {
                let favour = sim::city::Favour::from_key(favour)?;
                Some(Pact::Favour(favour, ward.map(DistrictId)))
            }
            Self::BorrowVatborn(ward) => Some(Pact::Vatborn(DistrictId(*ward))),
            _ => None,
        }
    }
}

/// How a journal keeps a `Pact`.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Answer {
    Grant,
    Refuse,
    Leave,
}

impl Deal {
    pub fn carry_out(self, c: &mut sim::city::Campaign) -> Result<(), sim::city::CityError> {
        match self {
            Self::Borrow => c.borrow(),
            Self::Repay => c.repay(),
            Self::Settle(verdict) => c.settle_lender(verdict),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Borrow => "borrow",
            Self::Repay => "repay",
            Self::Settle(verdict) => verdict.key(),
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        match key {
            "borrow" => Some(Self::Borrow),
            "repay" => Some(Self::Repay),
            _ => sim::city::LenderVerdict::from_key(key).map(Self::Settle),
        }
    }
}

#[derive(Serialize, Deserialize)]
enum Decision {
    SuppressLink,
    ScreenPatients,
    AssessExposure,
    StudyHeatOrgan,
    StudyVatborn,
    Captive {
        id: u32,
        fate: SavedFate,
    },
    /// Question a captive, or watch a creature alive.
    Question(u32),
    Statement {
        id: u32,
        #[serde(rename = "use", with = "SavedUse")]
        how: sim::city::StatementUse,
    },
    Appoint {
        id: u64,
        aid: bool,
        #[serde(default)]
        career_knack: bool,
    },
    Equip {
        id: u64,
        item: String,
    },
    /// One more belt item for the stores, by its key in the first slot, bought before
    /// `MAKERS`.
    Buy(String),
    /// One more item for the stores, by its key.
    Purchase(String),
    /// The same from the Ferrymen, by its key.
    Smuggle(String),
    /// A project's number in the research web, such as "S3".
    Research(String),
    /// A maker's pattern used on licence, by its project's number.
    License(String),
    /// What the Bureau said to a faction's request, or to an ally it leaves (ADR 0057).
    Ally {
        faction: u8,
        answer: Answer,
    },
    /// A favour from an ally, by its key, and the ward it is for.
    Favour {
        favour: String,
        ward: Option<u8>,
    },
    /// House Amarant's Vatborn, for the case in a ward.
    BorrowVatborn(u8),
    /// A professional signed, by file number.
    Employ(u64),
    LetGo(u64),
    /// A leased room, by its code, such as "clinic".
    Lease(String),
    EndLease(String),
    /// Let raiders take what they came for.
    StandAside,
    /// Borrow, repay, or what to do with the proof about the lender.
    Lender(String),
    /// A finding's number, and the faction it went to.
    Share {
        finding: String,
        with: u8,
        #[serde(rename = "for", with = "SavedPayment")]
        payment: sim::city::Payment,
    },
    /// Muscle grafts for one agent.
    Graft(u64),
    /// Evidence checked against a question on a case board.
    Link {
        clue: String,
        thread: String,
    },
    Recruit(u64),
    SenateAid(u64),
    LegacyWait,
    Wait,
    Restore(String),
    LegacyLab {
        depth: Option<u8>,
    },
    Dig,
    Build {
        depth: u8,
        room: String,
    },
    Debrief(Box<Attempt>),
    Selective(Box<Attempt>),
    Publish(Box<Attempt>),
    Testimony {
        #[serde(with = "SavedRoute")]
        route: Route,
        attempt: Box<Attempt>,
    },
}
#[derive(Serialize, Deserialize)]
struct Journal {
    version: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    morning_shift: bool,
    /// This campaign lost Tomas in the lift. Set once, when an older save is first loaded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    lost_tomas: bool,
    #[serde(default)]
    seed: Option<u64>,
    // Freeze the migration boundary. Recomputing it every time would
    // silently replay new days under the single-incident schedule.
    #[serde(default)]
    original_days: u64,
    // Replay these completed dispatches before offering the new investigation.
    #[serde(default)]
    pre_taps_days: u64,
    // Completed history of journals that predate the B42 call.
    #[serde(default)]
    pre_shift_days: u64,
    #[serde(default)]
    pre_ward_days: u64,
    // The old bid and escort rules apply to this many regular dispatch days.
    #[serde(default)]
    pre_contract_days: Option<u64>,
    #[serde(default)]
    pre_team_days: Option<u64>,
    #[serde(default)]
    escape_from: Option<u64>,
    #[serde(default)]
    breach_from: Option<u64>,
    /// The first day a raid can be planned, in a journal older than raids.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raids_from: Option<u64>,
    /// The first day of tip-offs, in a journal older than them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tips_from: Option<u64>,
    /// How many decisions were taken before anyone could be an ally.
    #[serde(default, skip_serializing_if = "is_zero")]
    pre_alliances: usize,
    /// How many decisions were taken before friendly factions gave better terms.
    #[serde(default, skip_serializing_if = "is_zero")]
    pre_friends: usize,
    /// Whether the campaign began before helmets, so the Ferrymen never have one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pre_helmets: bool,
    history: Vec<Decision>,
    active: Option<Attempt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    explored: Vec<(u16, u16, u8)>,
    #[serde(default)]
    terrain: Vec<crate::fog::Observation>,
    #[serde(default)]
    bookmarks: crate::city::Bookmarks,
    /// Loadouts saved by name. Giving one is recorded as equip orders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    kits: Vec<crate::city::Kit>,
}
impl Journal {
    fn restore(&mut self) -> io::Result<CityLayer> {
        if !(2..=VERSION).contains(&self.version) {
            return Err(invalid("unsupported campaign version"));
        }
        use sim::city::{Campaign, Pacing, prototype_districts};
        let seed = if self.version < SEEDED {
            PROTOTYPE_SEED
        } else {
            self.seed
                .ok_or_else(|| invalid("campaign seed is missing"))?
        };
        self.seed = Some(seed);
        let recorded_days = self
            .history
            .iter()
            .filter(|action| {
                matches!(
                    action,
                    Decision::LegacyWait
                        | Decision::Wait
                        | Decision::Debrief(_)
                        | Decision::Selective(_)
                        | Decision::Publish(_)
                        | Decision::Testimony { .. }
                )
            })
            .count() as u64
            + u64::from(self.active.is_some());
        if self.version < 8 {
            self.original_days = recorded_days;
        } else if self.original_days > recorded_days {
            return Err(invalid("campaign pacing boundary exceeds recorded days"));
        }
        let (campaign, news) = if self.morning_shift {
            if self.version < 17 || self.original_days != 0 {
                return Err(invalid("Morning Shift requires current campaign rules"));
            }
            // Nobody has taken command before the first save of the search, so an older
            // campaign still at the tram stop can start the new version.
            if self.version < CHANGED {
                self.lost_tomas = self.active.is_some() || !self.history.is_empty();
            }
            let campaign = if self.lost_tomas {
                Campaign::opening_without_tomas(seed)
            } else {
                Campaign::opening(seed)
            };
            (campaign, Vec::new())
        } else {
            Campaign::with_pacing(
                prototype_districts(),
                seed,
                Pacing::CurrentFrom(self.original_days + 1),
            )
        };
        let mut city = CityLayer::new(campaign, news);
        // The opening precedes day one and has no outside dispatch.
        let days = recorded_days.saturating_sub(u64::from(self.morning_shift));
        if self.version < 18 {
            self.pre_contract_days = Some(days);
        }
        let prefix = self
            .pre_contract_days
            .filter(|&n| n <= days)
            .ok_or_else(|| invalid("invalid protection rules boundary"))?;
        if self.morning_shift {
            let elapsed = days.saturating_sub(u64::from(self.active.is_some()));
            if self.version < 28 {
                self.pre_ward_days = elapsed;
            }
            if self.pre_ward_days > elapsed {
                return Err(invalid("invalid Early Ward boundary"));
            }
            if self.pre_ward_days > 0 {
                city.campaign
                    .defer_ward_until(self.pre_ward_days.saturating_add(2));
            }
            if self.version < 25 {
                self.pre_shift_days = days.saturating_sub(u64::from(self.active.is_some()));
            }
            if self.pre_shift_days > days {
                return Err(invalid("invalid B42 boundary"));
            }
            if self.pre_shift_days > 0 {
                city.campaign
                    .defer_shift_until(self.pre_shift_days.saturating_add(2));
            }
            if self.version < 22 {
                self.pre_taps_days = days;
            }
            if self.pre_taps_days > days {
                return Err(invalid("invalid investigation boundary"));
            }
            city.campaign
                .defer_passage_until(self.pre_taps_days.saturating_add(2));
        }
        city.campaign.preserve_pre_contract_days(prefix);
        if self.version < 20 {
            self.pre_team_days = Some(days);
        }
        let team_prefix = self
            .pre_team_days
            .filter(|&n| (prefix..=days).contains(&n))
            .ok_or_else(|| invalid("invalid independent team boundary"))?;
        city.campaign.preserve_pre_team_days(team_prefix);
        // Give existing calls their full two-day lifetime, including the
        // next refresh, before inserting the new case into an older city.
        let elapsed = days.saturating_sub(u64::from(self.active.is_some()));
        let first_free = elapsed + 1 + u64::from(sim::city::INCIDENT_DAYS);
        let schedule = |recorded: &mut Option<u64>, version, earliest| {
            if self.version < version {
                *recorded = Some(first_free.max(earliest));
            }
            recorded
                .filter(|&day| (earliest..=first_free.max(earliest)).contains(&day))
                .ok_or_else(|| invalid("invalid Amarant incident schedule"))
        };
        city.campaign.preserve_escape_from(schedule(
            &mut self.escape_from,
            23,
            sim::city::ESCAPE_DAY,
        )?);
        city.campaign.preserve_breach_from(schedule(
            &mut self.breach_from,
            24,
            sim::city::BREACH_DAY,
        )?);
        if self.version < RAIDS {
            // The first letter comes after everything already in the journal.
            self.raids_from = Some(elapsed + 2);
        }
        if let Some(day) = self.raids_from {
            if day > elapsed + 2 {
                return Err(invalid("invalid raid boundary"));
            }
            city.campaign.preserve_raids_from(day);
        }
        if self.version < TIPS {
            self.tips_from = Some(elapsed + 2);
        }
        if let Some(day) = self.tips_from {
            if day > elapsed + 2 {
                return Err(invalid("invalid tip-off boundary"));
            }
            city.campaign.preserve_tips_from(day);
        }
        self.pre_helmets |= self.version < HELMETS;
        if self.pre_helmets {
            city.campaign.preserve_pre_helmets();
        }
        if self.version < FRIENDS {
            self.pre_friends = self.history.len();
        }
        if self.pre_friends > self.history.len() {
            return Err(invalid("invalid friendship boundary"));
        }
        if self.pre_friends > 0 {
            city.campaign.preserve_pre_friends();
        }
        if self.version < ALLIANCES {
            self.pre_alliances = self.history.len();
        }
        if self.pre_alliances > self.history.len() {
            return Err(invalid("invalid alliance boundary"));
        }
        if self.pre_alliances > 0 {
            city.campaign.preserve_pre_alliances();
        }
        for (n, action) in self.history.iter_mut().enumerate() {
            if n > 0 && n == self.pre_alliances {
                city.campaign.begin_alliances();
            }
            if n > 0 && n == self.pre_friends {
                city.campaign.begin_friendships();
            }
            if self.version < 7 && matches!(action, Decision::Wait) {
                *action = Decision::LegacyWait;
            }
            if self.version < LAB_PRICE {
                match action {
                    Decision::Restore(name) if name == Room::Laboratory.name() => {
                        *action = Decision::LegacyLab { depth: None };
                    }
                    Decision::Build { depth, room } if room == Room::Laboratory.name() => {
                        *action = Decision::LegacyLab {
                            depth: Some(*depth),
                        };
                    }
                    _ => {}
                }
            }
            let aid = matches!(action, Decision::SenateAid(_));
            let (attempt, filing) = match action {
                Decision::SuppressLink => {
                    if self.version < SUPPRESSION || city.campaign.suppress_link().is_err() {
                        return Err(invalid("invalid suppression therapy"));
                    }
                    continue;
                }
                Decision::ScreenPatients => {
                    if self.version < 28 || city.campaign.screen_patients().is_err() {
                        return Err(invalid("invalid diagnostic screening"));
                    }
                    continue;
                }
                Decision::AssessExposure => {
                    if self.version < 27 || city.campaign.assess_exposure().is_err() {
                        return Err(invalid("invalid exposure assessment"));
                    }
                    continue;
                }
                Decision::Captive { id, fate } => {
                    let id = sim::city::CaptiveId(*id);
                    if self.version < CAPTIVES
                        || city.campaign.settle_captive(id, (*fate).into()).is_err()
                    {
                        return Err(invalid("invalid choice for a captive"));
                    }
                    continue;
                }
                Decision::Question(id) => {
                    let id = sim::city::CaptiveId(*id);
                    if self.version < QUESTIONS || city.campaign.question(id).is_err() {
                        return Err(invalid("invalid question for a captive"));
                    }
                    continue;
                }
                Decision::Statement { id, how } => {
                    let id = sim::city::StatementId(*id);
                    if self.version < QUESTIONS || city.campaign.use_statement(id, *how).is_err() {
                        return Err(invalid("invalid use of a statement"));
                    }
                    continue;
                }
                Decision::Share {
                    finding,
                    with,
                    payment,
                } => {
                    let faction = sim::grid::FactionId(*with);
                    let shared = sim::city::Knowledge::from_code(finding)
                        .filter(|_| self.version >= SHARING)
                        .is_some_and(|k| city.campaign.share(k, faction, *payment).is_ok());
                    if !shared {
                        return Err(invalid("invalid trade of a finding"));
                    }
                    continue;
                }
                Decision::StudyVatborn => {
                    if self.version < 23 || city.campaign.study_vatborn().is_err() {
                        return Err(invalid("invalid Vatborn study"));
                    }
                    continue;
                }
                Decision::StudyHeatOrgan => {
                    if self.version < 10 || city.campaign.study_heat_organ().is_err() {
                        return Err(invalid("invalid heat organ order"));
                    }
                    continue;
                }
                Decision::LegacyWait => {
                    city.news = city
                        .campaign
                        .wait_legacy()
                        .map_err(|_| invalid("invalid old wait"))?;
                    continue;
                }

                Decision::Appoint {
                    id,
                    aid,
                    career_knack,
                } => {
                    if self.version < 15
                        || (*career_knack && self.version < VETERANS)
                        || *aid != city.campaign.aid_available()
                    {
                        return Err(invalid("invalid appointment terms"));
                    }
                    let hired = if *career_knack {
                        city.campaign.recruit()
                    } else {
                        city.campaign.recruit_before_career_knacks()
                    };
                    if hired.map(|s| s.id.0) != Ok(*id) {
                        return Err(invalid("invalid appointment"));
                    }
                    continue;
                }
                Decision::Equip { id, item } => {
                    let item = sim::equipment::Item::from_key(item)
                        .filter(|&item| self.version >= introduced(item))
                        .ok_or_else(|| invalid("unknown equipment"))?;
                    city.campaign
                        .equip(sim::soldiers::SoldierId(*id), item)
                        .map_err(|_| invalid("invalid equipment order"))?;
                    continue;
                }
                Decision::Buy(item) => {
                    let Some(sim::equipment::Item::Belt(_, kind)) =
                        sim::equipment::Item::from_key(item)
                            .filter(|&item| self.version >= BELTS && introduced(item) == BELTS)
                    else {
                        return Err(invalid("unknown purchase"));
                    };
                    city.campaign
                        .buy_pre_makers(kind)
                        .map_err(|_| invalid("invalid purchase"))?;
                    continue;
                }
                Decision::Purchase(item) => {
                    let item = sim::equipment::Item::from_key(item)
                        .filter(|&item| self.version >= introduced(item).max(MAKERS))
                        .ok_or_else(|| invalid("unknown purchase"))?;
                    city.campaign
                        .buy(item)
                        .map_err(|_| invalid("invalid purchase"))?;
                    continue;
                }
                Decision::Smuggle(item) => {
                    let item = sim::equipment::Item::from_key(item)
                        .filter(|&item| {
                            self.version
                                >= match sim::makers::market_price(item) {
                                    Some(_) => MARKET,
                                    None => RESTRICTED,
                                }
                        })
                        .ok_or_else(|| invalid("unknown purchase"))?;
                    city.campaign
                        .smuggle(item)
                        .map_err(|_| invalid("invalid purchase"))?;
                    continue;
                }
                Decision::Research(code) => {
                    let project = sim::projects::Project::from_code(code)
                        .filter(|&p| self.version >= proposed(p))
                        .ok_or_else(|| invalid("unknown research project"))?;
                    city.campaign
                        .research(project)
                        .map_err(|_| invalid("invalid research order"))?;
                    continue;
                }
                Decision::License(code) => {
                    let pattern = sim::projects::Project::from_code(code)
                        .filter(|&p| self.version >= proposed(p).max(FRIENDS))
                        .ok_or_else(|| invalid("unknown pattern"))?;
                    city.campaign
                        .license_pattern(pattern)
                        .map_err(|_| invalid("invalid licence"))?;
                    continue;
                }
                Decision::Employ(id) => {
                    let mut offers = sim::staff::Profession::ALL.into_iter();
                    let profession = offers
                        .find(|&p| {
                            let offer = city.campaign.staff_offer(p);
                            offer.is_some_and(|e| e.id.0 == *id)
                        })
                        .filter(|_| self.version >= BUREAU)
                        .ok_or_else(|| invalid("unknown applicant"))?;
                    city.campaign
                        .employ(profession)
                        .map_err(|_| invalid("invalid employment"))?;
                    continue;
                }
                Decision::LetGo(id) => {
                    let id = sim::soldiers::SoldierId(*id);
                    if self.version < BUREAU || city.campaign.let_go(id).is_err() {
                        return Err(invalid("invalid dismissal"));
                    }
                    continue;
                }
                Decision::Lease(code) => {
                    let outpost = sim::outposts::Outpost::from_code(code)
                        .filter(|_| self.version >= BUREAU)
                        .ok_or_else(|| invalid("unknown outpost"))?;
                    city.campaign
                        .lease(outpost)
                        .map_err(|_| invalid("invalid lease"))?;
                    continue;
                }
                Decision::EndLease(code) => {
                    let outpost = sim::outposts::Outpost::from_code(code)
                        .filter(|_| self.version >= BUREAU)
                        .ok_or_else(|| invalid("unknown outpost"))?;
                    city.campaign
                        .end_lease(outpost)
                        .map_err(|_| invalid("invalid lease"))?;
                    continue;
                }
                Decision::Lender(key) => {
                    let deal = Deal::from_key(key).filter(|_| self.version >= LENDER);
                    if !deal.is_some_and(|deal| deal.carry_out(&mut city.campaign).is_ok()) {
                        return Err(invalid("invalid business with the lender"));
                    }
                    continue;
                }
                Decision::Ally { .. } | Decision::Favour { .. } | Decision::BorrowVatborn(_) => {
                    let since = match action {
                        Decision::BorrowVatborn(_) => LAST_SECRETS,
                        _ => ALLIANCES,
                    };
                    let pact = action.pact().filter(|_| self.version >= since);
                    if !pact.is_some_and(|pact| city.agree(pact).is_ok()) {
                        return Err(invalid("invalid business with a faction"));
                    }
                    continue;
                }
                Decision::StandAside => {
                    let taken = city.campaign.stand_aside();
                    city.report(taken.map_err(|_| invalid("no raid to stand aside for"))?);
                    continue;
                }
                Decision::Graft(id) => {
                    if self.version < GRAFTS {
                        return Err(invalid("unknown operation"));
                    }
                    city.campaign
                        .graft(sim::soldiers::SoldierId(*id))
                        .map_err(|_| invalid("invalid operation"))?;
                    continue;
                }
                Decision::Link { clue, thread } => {
                    let clue = sim::boards::Clue::from_code(clue);
                    let thread = sim::boards::Thread::from_code(thread);
                    let link = clue
                        .zip(thread)
                        .filter(|_| self.version >= BOARDS)
                        .map(|(clue, thread)| sim::city::Link { clue, thread })
                        .ok_or_else(|| invalid("unknown case board link"))?;
                    city.campaign
                        .test_link(link)
                        .map_err(|_| invalid("invalid case board link"))?;
                    continue;
                }
                Decision::Recruit(id) | Decision::SenateAid(id) => {
                    if aid != city.campaign.aid_available()
                        || (aid && self.version < 7)
                        || self.version < 5
                        || city.campaign.recruit_legacy().map(|s| s.id.0) != Ok(*id)
                    {
                        return Err(invalid("invalid recruitment"));
                    }
                    continue;
                }
                Decision::Wait => {
                    let news = city.campaign.wait();
                    city.report(news.map_err(|_| invalid("invalid wait"))?);
                    continue;
                }
                Decision::LegacyLab { depth } => {
                    if depth.is_some() && self.version < DIGGING {
                        return Err(invalid("digging requires journal 31"));
                    }
                    city.campaign
                        .replay_legacy_lab(*depth)
                        .map_err(|_| invalid("invalid laboratory work order"))?;
                    continue;
                }
                Decision::Restore(name) => {
                    let room = Room::ALL
                        .into_iter()
                        .find(|r| r.name() == name)
                        .ok_or_else(|| invalid("unknown room"))?;
                    city.campaign
                        .restore(room)
                        .map_err(|_| invalid("invalid work order"))?;
                    continue;
                }
                Decision::Dig => {
                    if self.version < DIGGING {
                        return Err(invalid("digging requires journal 31"));
                    }
                    city.campaign
                        .dig()
                        .map_err(|_| invalid("invalid work order"))?;
                    continue;
                }
                Decision::Build { depth, room } => {
                    if self.version < DIGGING {
                        return Err(invalid("digging requires journal 31"));
                    }
                    let room = Room::ALL
                        .into_iter()
                        .find(|r| r.name() == room)
                        .ok_or_else(|| invalid("unknown room"))?;
                    city.campaign
                        .build(*depth, room)
                        .map_err(|_| invalid("invalid work order"))?;
                    continue;
                }
                Decision::Testimony { route, attempt } => {
                    if self.version < 26 {
                        return Err(invalid("testimony requires journal 26"));
                    }
                    (attempt, Filing::Testimony(*route))
                }
                Decision::Debrief(a) => (a, Filing::Account(Disclosure::Suppress)),
                Decision::Selective(a) => (a, Filing::Account(Disclosure::Selective)),
                Decision::Publish(a) => (a, Filing::Account(Disclosure::Publish)),
            };
            let (plan, state) = attempt.replay(&mut city, self.version)?;
            let mut report = mission_report(&state, plan.context);
            // Settle this once, so a later reload does not bring them home.
            attempt.captives &= self.version >= CAPTIVES;
            if !attempt.captives {
                report.captives.clear();
            }
            if filing.policy() != Disclosure::Suppress
                && (self.version < 4 || report.cover_up_cost == 0)
            {
                return Err(invalid("invalid disclosure decision"));
            }
            let custody = attempt.retained_vatborn.map(|kept| {
                if kept {
                    sim::city::SpecimenChoice::Retain
                } else {
                    sim::city::SpecimenChoice::Return
                }
            });
            let news = city.campaign.file_report(&report, filing, custody);
            city.report(news.map_err(|_| invalid("unfinished debrief"))?);
        }
        if self.pre_friends == self.history.len() {
            city.campaign.begin_friendships();
        }
        if self.pre_alliances == self.history.len() {
            city.campaign.begin_alliances();
        }
        if let Some(attempt) = &mut self.active {
            if attempt.retained_vatborn.is_some() {
                return Err(invalid("unfinished operation has a body decision"));
            }
            attempt.replay(&mut city, self.version)?;
            city.news.clear();
        }
        self.version = VERSION;
        Ok(city)
    }
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

#[derive(Resource)]
pub(crate) struct Slot {
    path: PathBuf,
    journal: Journal,
    last: Option<(usize, Option<u64>, Option<u64>)>,
    error: Option<Entity>,
}

impl Slot {
    pub fn recruit(&mut self, id: sim::soldiers::SoldierId, aid: bool) {
        self.journal.history.push(Decision::Appoint {
            id: id.0,
            aid,
            career_knack: true,
        });
    }
    pub fn equip(&mut self, id: sim::soldiers::SoldierId, item: sim::equipment::Item) {
        self.journal.history.push(Decision::Equip {
            id: id.0,
            item: item.key().into(),
        });
    }
    pub fn buy(&mut self, item: sim::equipment::Item) {
        let key = item.key().into();
        self.journal.history.push(Decision::Purchase(key));
    }
    pub fn smuggle(&mut self, item: sim::equipment::Item) {
        let key = item.key().into();
        self.journal.history.push(Decision::Smuggle(key));
    }
    pub fn research(&mut self, project: sim::projects::Project) {
        let code = project.code().into();
        self.journal.history.push(Decision::Research(code));
    }
    pub fn license(&mut self, pattern: sim::projects::Project) {
        let code = pattern.code().into();
        self.journal.history.push(Decision::License(code));
    }
    pub fn employ(&mut self, id: sim::soldiers::SoldierId) {
        self.journal.history.push(Decision::Employ(id.0));
    }
    pub fn let_go(&mut self, id: sim::soldiers::SoldierId) {
        self.journal.history.push(Decision::LetGo(id.0));
    }
    pub fn lease(&mut self, outpost: sim::outposts::Outpost) {
        let code = outpost.code().into();
        self.journal.history.push(Decision::Lease(code));
    }
    pub fn end_lease(&mut self, outpost: sim::outposts::Outpost) {
        let code = outpost.code().into();
        self.journal.history.push(Decision::EndLease(code));
    }
    pub fn stand_aside(&mut self) {
        self.journal.history.push(Decision::StandAside);
    }
    pub fn pact(&mut self, pact: Pact) {
        self.journal.history.push(pact.into());
    }
    pub fn deal(&mut self, deal: Deal) {
        self.journal
            .history
            .push(Decision::Lender(deal.key().into()));
    }
    pub fn share(
        &mut self,
        finding: sim::city::Knowledge,
        faction: sim::grid::FactionId,
        payment: sim::city::Payment,
    ) {
        self.journal.history.push(Decision::Share {
            finding: finding.code().into(),
            with: faction.0,
            payment,
        });
    }
    pub fn graft(&mut self, id: sim::soldiers::SoldierId) {
        self.journal.history.push(Decision::Graft(id.0));
    }
    pub fn test_link(&mut self, link: sim::city::Link) {
        self.journal.history.push(Decision::Link {
            clue: link.clue.code(),
            thread: link.thread.code().into(),
        });
    }
    pub fn wait(&mut self) {
        self.journal.history.push(Decision::Wait);
    }
    pub fn suppress_link(&mut self) {
        self.journal.history.push(Decision::SuppressLink);
    }
    pub fn screen_patients(&mut self) {
        self.journal.history.push(Decision::ScreenPatients);
    }
    pub fn assess_exposure(&mut self) {
        self.journal.history.push(Decision::AssessExposure);
    }
    pub fn settle_captive(&mut self, id: sim::city::CaptiveId, fate: sim::city::Fate) {
        self.journal.history.push(Decision::Captive {
            id: id.0,
            fate: fate.into(),
        });
    }
    pub fn question(&mut self, id: sim::city::CaptiveId) {
        self.journal.history.push(Decision::Question(id.0));
    }
    pub fn use_statement(&mut self, id: sim::city::StatementId, how: sim::city::StatementUse) {
        self.journal
            .history
            .push(Decision::Statement { id: id.0, how });
    }
    pub fn study_vatborn(&mut self) {
        self.journal.history.push(Decision::StudyVatborn);
    }
    pub fn study_heat_organ(&mut self) {
        self.journal.history.push(Decision::StudyHeatOrgan);
    }
    pub fn order(&mut self, room: Room) {
        self.journal
            .history
            .push(Decision::Restore(room.name().into()));
    }
    pub fn dig(&mut self) {
        self.journal.history.push(Decision::Dig);
    }
    pub fn build(&mut self, depth: u8, room: Room) {
        self.journal.history.push(Decision::Build {
            depth,
            room: room.name().into(),
        });
    }
    pub fn complete(
        &mut self,
        dispatch: Dispatch<'_>,
        filing: Filing,
        custody: Option<sim::city::SpecimenChoice>,
    ) {
        let mut attempt = Box::new(Attempt::capture(dispatch));
        attempt.retained_vatborn =
            custody.map(|choice| choice == sim::city::SpecimenChoice::Retain);
        self.journal.history.push(match filing {
            Filing::Testimony(route) => Decision::Testimony { route, attempt },
            Filing::Account(Disclosure::Suppress) => Decision::Debrief(attempt),
            Filing::Account(Disclosure::Selective) => Decision::Selective(attempt),
            Filing::Account(Disclosure::Publish) => Decision::Publish(attempt),
        });
    }
}

/// A seed for a new campaign, from the operating system's randomness. The simulation
/// never draws one: the save stores it, so every replay starts from the same value.
pub fn fresh_seed() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(())
}

/// Open the campaign at `path`, or start one there from `seed`. An existing save keeps
/// its own seed. Reject broken or incompatible files before starting any autosave system.
pub fn install_seeded(app: &mut App, path: PathBuf, opening: bool, seed: u64) -> io::Result<()> {
    let journal = match read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => fresh(opening, seed),
        other => other?,
    };
    activate(app.world_mut(), path, journal, opening)?;
    register(app);
    Ok(())
}

pub(crate) fn register(app: &mut App) {
    crate::battle_view::morning::register(app);
    app.add_systems(Last, autosave.run_if(resource_exists::<Slot>));
}

fn fresh(opening: bool, seed: u64) -> Journal {
    Journal {
        version: VERSION,
        morning_shift: opening,
        lost_tomas: false,
        seed: Some(seed),
        original_days: 0,
        pre_shift_days: 0,
        pre_ward_days: 0,
        pre_taps_days: 0,
        pre_contract_days: Some(0),
        pre_team_days: Some(0),
        escape_from: Some(sim::city::ESCAPE_DAY),
        breach_from: Some(sim::city::BREACH_DAY),
        raids_from: None,
        tips_from: None,
        pre_friends: 0,
        pre_helmets: false,
        pre_alliances: 0,
        history: vec![],
        active: None,
        explored: Vec::new(),
        terrain: Vec::new(),
        bookmarks: Default::default(),
        kits: Vec::new(),
    }
}

fn read(path: &Path) -> io::Result<Journal> {
    serde_json::from_slice(&fs::read(path)?)
        .map_err(|e| invalid(&format!("{}: {e}", path.display())))
}

/// Unlike the CLI, a vanished selection must never silently create a campaign.
pub(crate) fn load(world: &mut World, path: PathBuf) -> io::Result<()> {
    let journal = read(&path)?;
    activate(world, path, journal, false)
}

pub(crate) fn new_opening(world: &mut World, directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let journal = fresh(true, fresh_seed());
    let data = serde_json::to_vec(&journal)?;
    for number in 1u64.. {
        let path = directory.join(format!("daymark-{number:03}.json"));
        match fs::File::create_new(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
            Ok(mut file) => {
                if let Err(e) = file.write_all(&data).and_then(|_| file.sync_all()) {
                    drop(file);
                    let _ = fs::remove_file(path);
                    return Err(e);
                }
                return activate(world, path, journal, true);
            }
        }
    }
    Err(io::Error::other("No free campaign slot"))
}

pub(crate) struct Listing {
    pub path: PathBuf,
    pub description: &'static str,
}

/// Read the journal shape without replaying every campaign at startup.
/// The selected file still goes through full replay validation before activation.
pub(crate) fn listings(directory: &Path) -> io::Result<Vec<Listing>> {
    let entries = match fs::read_dir(directory) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
        other => other?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "json") || !entry.file_type()?.is_file() {
            continue;
        }
        let Ok(journal) = read(&path) else { continue };
        let description = match (
            journal.morning_shift,
            journal.active.is_some(),
            journal.history.is_empty(),
        ) {
            (_, true, _) => "In mission",
            (true, false, true) => "The Morning Shift",
            _ => "Daymark",
        };
        files.push((entry.metadata()?.modified()?, Listing { path, description }));
    }
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    Ok(files.into_iter().map(|(_, save)| save).collect())
}

fn activate(
    world: &mut World,
    path: PathBuf,
    mut journal: Journal,
    opening: bool,
) -> io::Result<()> {
    if opening && !journal.morning_shift {
        return Err(invalid(
            "ordinary campaign already exists here, choose a fresh path for --opening",
        ));
    }
    let mut city = journal.restore()?;
    city.bookmarks = journal.bookmarks.clone();
    city.kits = journal.kits.clone();
    if let (Some(plan), Some(attempt)) = (city.campaign.mission(), &journal.active) {
        let mut fog = crate::fog::FogMemory::restore(std::mem::take(&mut journal.terrain));
        let legacy_cells = std::mem::take(&mut journal.explored);
        world
            .resource_mut::<BattleSim>()
            .resume(plan, &attempt.layout, &attempt.commands);
        // Version 2 stored only coordinates. Recover their last observable
        // appearance from the log without revealing additional cells.
        if !legacy_cells.is_empty() {
            let mut state = attempt.layout.start(plan);
            let known = legacy_cells
                .into_iter()
                .map(|(x, y, z)| sim::grid::GridPos { x, y, z })
                .collect();
            fog.recover(&state, &known);
            for entry in &attempt.commands {
                let _ = apply(&mut state, &Command::Battle(entry.0));
                fog.recover(&state, &known);
            }
        }
        world.insert_resource(fog);
        world.remove_resource::<BattlePaused>();
    } else if city.campaign.mission().is_some_and(MissionPlan::is_opening) {
        crate::battle_view::morning::start(world);
        world.remove_resource::<BattlePaused>();
    } else if city.campaign.opening_file().is_some() && city.campaign.day() == 1 {
        crate::city::show_headquarters(world);
    }
    world.insert_resource(city);
    world.insert_resource(Slot {
        path,
        journal,
        last: None,
        error: None,
    });
    Ok(())
}

/// `install_seeded` with the fixed prototype seed, for tests and previews.
pub fn install(app: &mut App, path: PathBuf) -> io::Result<()> {
    install_seeded(app, path, false, PROTOTYPE_SEED)
}

pub fn install_opening(app: &mut App, path: PathBuf) -> io::Result<()> {
    install_seeded(app, path, true, PROTOTYPE_SEED)
}

/// Write a small settings file in one step, so a crash never leaves half of one.
pub(crate) fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    replace(path, &serde_json::to_vec_pretty(value)?)
}

fn replace(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
fn autosave(
    mut commands: Commands,
    mut slot: ResMut<Slot>,
    city: Res<CityLayer>,
    sim: Res<BattleSim>,
    fog: Option<Res<crate::fog::FogMemory>>,
) {
    // Until Take command the guided walk can be repeated from the platform.
    // Only the post-lift search is a campaign dispatch.
    let mission = city
        .campaign
        .mission()
        .filter(|plan| !(plan.is_opening() && sim.in_investigation()));
    let revision = (
        slot.journal.history.len(),
        mission.map(|_| sim.version()),
        mission.and_then(|_| fog.as_ref()?.revision()),
    );
    let dispatch = mission
        .map(|plan| {
            sim.dispatch(plan)
                .ok_or_else(|| invalid("battle does not match campaign assignment"))
        })
        .transpose();
    let read = slot.journal.bookmarks == city.bookmarks && slot.journal.kits == city.kits;
    if dispatch.is_ok() && read && slot.last == Some(revision) && slot.error.is_none() {
        return;
    }
    let result = dispatch.and_then(|active| {
        slot.journal.terrain = active
            .and_then(|_| fog.as_ref().map(|f| f.snapshot()))
            .unwrap_or_default();
        slot.journal.active = active.map(Attempt::capture);
        slot.journal.bookmarks = city.bookmarks.clone();
        slot.journal.kits = city.kits.clone();
        let data = serde_json::to_vec(&slot.journal)?;
        replace(&slot.path, &data)
    });
    match result {
        Ok(()) => {
            slot.last = Some(revision);
            if let Some(id) = slot.error.take() {
                commands.entity(id).despawn();
            }
        }
        Err(e) if slot.error.is_none() => {
            error!("Cannot save {}: {e}", slot.path.display());
            slot.error = Some(
                commands
                    .spawn((
                        Text::new("Autosave failed · check save folder"),
                        GlobalZIndex(200),
                        BackgroundColor(Color::srgb(0.45, 0.04, 0.03)),
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(72),
                            left: px(16),
                            ..default()
                        },
                    ))
                    .id(),
            );
        }
        Err(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{city::Campaign, grid::GridPos, orchard::LIFT, turn::UnitId};

    #[test]
    fn laboratory_orders_keep_the_price_paid_across_upgrades() {
        for (version, upgrade_before_bay, house, bay) in [
            (66, false, 90, 90),
            (66, true, 90, 60),
            (67, false, 90, 90),
            (67, true, 90, 60),
            (68, false, 90, 90),
            (68, true, 90, 60),
            (VERSION, false, 60, 60),
        ] {
            let mut journal = fresh(false, PROTOTYPE_SEED);
            journal.version = version;
            journal.history.extend([
                Decision::Restore(Room::Quarters.name().into()),
                Decision::Wait,
                Decision::Restore(Room::Laboratory.name().into()),
            ]);
            if upgrade_before_bay {
                assert_eq!(
                    journal.restore().unwrap().campaign.funding(),
                    200 - 50 + 10 - house
                );
            }
            // Finish the room, dig a level and wait until either price is affordable.
            journal
                .history
                .extend([Decision::Wait, Decision::Wait, Decision::Dig]);
            journal.history.extend((0..6).map(|_| Decision::Wait));
            journal.history.push(Decision::Build {
                depth: 1,
                room: Room::Laboratory.name().into(),
            });
            let expected = 200 + 9 * 10 - 50 - house - 60 - bay;
            assert_eq!(journal.restore().unwrap().campaign.funding(), expected);
            let mut loaded: Journal =
                serde_json::from_slice(&serde_json::to_vec(&journal).unwrap()).unwrap();
            assert_eq!(loaded.restore().unwrap().campaign.funding(), expected);
        }
    }

    /// Before the shutters were solid, Sera could walk through the dead lift.
    /// A campaign saved after doing that must still load.
    #[test]
    fn an_opening_saved_inside_the_open_lift_still_loads() {
        let mut city = CityLayer::new(Campaign::opening_without_tomas(PROTOTYPE_SEED), Vec::new());
        let plan = city.campaign.mission().unwrap();
        let old = Layout::capture(
            plan.city_seed,
            &plan.start_unguarded_opening().with_extraction(None),
        );
        let unit = UnitId(1);
        let route = [LIFT, GridPos { x: 9, y: 4, z: 1 }];
        let walk = route.map(|to| Entry(sim::battle::Command::Move { unit, to }));
        let mut sim = BattleSim::new(plan.start());
        sim.resume(plan, &old, &walk);
        assert_eq!(sim.refusal(), None);
        let mut saved = Attempt::capture(sim.dispatch(plan).unwrap());
        assert_eq!(saved.commands.len(), 2);
        let (_, state) = saved.replay(&mut city, VERSION).unwrap();
        assert_eq!(state.battle().unwrap().unit(unit).unwrap().pos(), route[1]);

        // The same walk is refused in a new campaign.
        let new = Layout::capture(plan.city_seed, &city.campaign.start_operation(plan));
        sim.resume(plan, &new, &walk[..1]);
        assert!(sim.refusal().is_some());
    }

    #[test]
    fn a_journal_keeps_every_answer_to_a_faction_and_older_ones_had_none() {
        let faction = sim::sites::PAX;
        let ward = Some(DistrictId(2));
        let favours = sim::city::Favour::ALL.map(|favour| Pact::Favour(favour, ward));
        let answers = [
            Pact::Grant(faction),
            Pact::Refuse(faction),
            Pact::Leave(faction),
            Pact::Favour(sim::city::Favour::LendCrew, None),
            Pact::Vatborn(DistrictId(2)),
        ];
        for pact in favours.into_iter().chain(answers) {
            let text = serde_json::to_string(&Decision::from(pact)).unwrap();
            let read: Decision = serde_json::from_str(&text).unwrap();
            assert_eq!(read.pact(), Some(pact), "{text}");
        }
        let mut journal = fresh(false, PROTOTYPE_SEED);
        let mut city = journal.restore().unwrap();
        // Three quiet days in an old journal are replayed without alliances.
        journal.version = ALLIANCES - 1;
        journal.history = (0..3).map(|_| Decision::Wait).collect();
        let restored = journal.restore().unwrap();
        city.campaign.preserve_pre_helmets();
        city.campaign.preserve_tips_from(5);
        for _ in 0..3 {
            city.campaign.wait().unwrap();
        }
        assert_eq!(restored.campaign, city.campaign);
        assert_eq!((journal.version, journal.pre_alliances), (VERSION, 3));
        // Tip-offs begin on the next new day, and the journal keeps saying so.
        assert_eq!(journal.tips_from, Some(5));
        assert_eq!(journal.restore().unwrap().campaign, city.campaign);
        assert_eq!(journal.tips_from, Some(5));
        let honest = journal.tips_from.replace(6);
        assert!(journal.restore().is_err());
        journal.tips_from = honest;
        // A request nobody made cannot be answered.
        journal.history.push(Pact::Refuse(faction).into());
        assert!(journal.restore().is_err());
    }

    #[test]
    fn every_deal_with_the_lender_has_its_own_name_in_a_journal() {
        let verdicts = sim::city::LenderVerdict::ALL.map(Deal::Settle);
        let deals = [Deal::Borrow, Deal::Repay].into_iter().chain(verdicts);
        let mut names = std::collections::BTreeSet::new();
        for deal in deals {
            assert!(names.insert(deal.key()));
            assert_eq!(Deal::from_key(deal.key()).map(Deal::key), Some(deal.key()));
        }
    }
}
