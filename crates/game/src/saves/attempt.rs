//! One recorded mission: the rules it was played by, its section and its commands.
use super::{invalid, versions::*};
use crate::{
    battle_view::Dispatch,
    city::CityLayer,
    playtest::{Entry, Layout},
};
use serde::{Deserialize, Serialize};
use sim::{
    city::{MissionPlan, Rule, SpecimenChoice},
    disclosure::Filing,
    heat::DistrictId,
    replay::{Command, SimState, apply, state_hash},
    results::{Disclosure, mission_report},
    soldiers::Lineup,
};
use std::io;

#[derive(Serialize, Deserialize)]
pub(super) struct Attempt {
    /// Whether the captives in its report reached headquarters.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    captives: bool,
    /// Only completed escape victories have a decision. False means return.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) retained_vatborn: Option<bool>,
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
    /// Whether a Borer took the place of one of the patrol. Since v70.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    borer: bool,
    /// The same for a Husk. Since v73.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    husk: bool,
    /// The same for a Murmuration. Since v79.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    murmuration: bool,
    /// Whether the patrol brought its employer's own item. Since v84.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    signature: bool,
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
    pub(super) layout: Layout,
    start_hash: u64,
    district: u8,
    site: String,
    /// What a raid on the site went for. `None` for a case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raid: Option<String>,
    task: String,
    team: Option<u8>,
    pub(super) commands: Vec<Entry>,
    hash: u64,
}

fn brings_an_item(plan: MissionPlan) -> bool {
    plan.issue.is_some_and(|i| i.signature.is_some())
}

impl Attempt {
    pub(super) fn capture(dispatch: Dispatch<'_>) -> Self {
        let (plan, sim) = dispatch.parts();
        let tracks = |deeds: fn(Lineup) -> bool| plan.lineup.is_some_and(deeds);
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
            proficiency: tracks(Lineup::tracks_proficiency),
            specialists: tracks(Lineup::tracks_specialists),
            spotting: tracks(Lineup::tracks_spotting),
            knacks: tracks(Lineup::tracks_knacks),
            loadouts: plan.lineup.is_some_and(|l| l.has_loadouts()),
            issued: plan.issue.is_some(),
            named: plan.crew.is_some(),
            // The opening keeps the old issue, whatever its lineup holds.
            belts: !plan.is_opening() && plan.lineup.is_some_and(|l| l.has_belts()),
            salvage: plan.salvage,
            spread: plan.spread,
            fieldcraft: tracks(Lineup::tracks_fieldcraft),
            goods: plan.goods,
            breach: plan.breach,
            borer: plan.borer,
            husk: plan.husk,
            murmuration: plan.murmuration,
            signature: brings_an_item(plan),
            legacy_uncanny: plan
                .lineup
                .is_some_and(|l| l.tracks_veterans() && !l.tracks_uncanny_deeds()),
            legacy_growth: plan
                .lineup
                .is_some_and(|l| l.tracks_reflexes() && !l.tracks_veterans()),
            talents: tracks(Lineup::tracks_talents),
            reflexes: tracks(Lineup::tracks_reflexes),
            streetcraft: tracks(Lineup::tracks_streetcraft),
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

    /// Launch the recorded mission from `city` under the rules it was played by, and play
    /// its commands again.
    pub(super) fn replay(
        &mut self,
        city: &mut CityLayer,
        version: u8,
    ) -> io::Result<(MissionPlan, SimState)> {
        self.check_rules(version)?;
        let mut plan = self.launch(city, version)?;
        // The journal version changes on resave. Keep each historical dispatch's rules.
        if version < VETERANS && self.reflexes {
            self.legacy_growth = true;
        }
        if version < UNCANNY_DEEDS && self.reflexes && !self.legacy_growth {
            self.legacy_uncanny = true;
        }
        for rule in self.missing_rules() {
            plan = city
                .campaign
                .play_without(rule)
                .map_err(|_| invalid("invalid dispatch"))?;
        }
        if !self.matches(&plan) {
            return Err(invalid("campaign assignment changed"));
        }
        if self.layout.extraction
            && (version < 16
                || !self.staffed
                || self.layout.survivor
                    != city
                        .campaign
                        .roster()
                        .recovery_target(DistrictId(self.district))
                        .map(|id| id.0))
        {
            return Err(invalid("invalid recovery assignment"));
        }
        // The charter is an opt-in order, not a version-wide change to existing missions.
        if (self.layout.charter_rules_enabled() || city.campaign.signed())
            && (version < CHARTER
                || Layout::capture(plan.city_seed, &city.campaign.start_operation(plan))
                    != self.layout)
        {
            return Err(invalid("campaign charter deployment changed"));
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
        if version == 2 {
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

    /// Each rule set needs the version that brought it, and the rules it builds on.
    fn check_rules(&self, version: u8) -> io::Result<()> {
        const GROWTH: &str = "growth rules";
        let staffed = self.staffed && self.proficiency && self.pressure && self.knacks;
        let large = self.stoker && self.specialists;
        let veterans = self.reflexes && !self.legacy_growth;
        let creature = self.borer || self.husk;
        for (used, since, supported, what) in [
            (self.large_stoker, 13, large, "large Stoker"),
            (self.specialists, 11, self.spotting, "specialist rules"),
            (self.stoker, 10, self.spotting, "Stoker campaign rules"),
            (self.loadouts, 0, self.chosen.is_some(), "loadout rules"),
            (self.belts, 0, self.loadouts, "loadout rules"),
            (self.salvage, SALVAGE, self.loadouts, "salvage rules"),
            (self.spread, SPREAD, self.salvage, "starting positions"),
            (self.fieldcraft, FIELDCRAFT, self.specialists, GROWTH),
            (self.streetcraft, STREETCRAFT, self.fieldcraft, GROWTH),
            (self.talents, TALENTS, self.streetcraft, GROWTH),
            (self.reflexes, REFLEXES, self.talents, GROWTH),
            (self.legacy_growth, 0, self.reflexes, GROWTH),
            (self.legacy_uncanny, UNCANNY_DEEDS, veterans, GROWTH),
            (self.goods, GOODS, self.named, "crate rules"),
            (self.breach, BREACH, self.named, "charge rules"),
            (self.borer, BORER, self.named, "Borer rules"),
            (self.husk, HUSK, self.named && !self.borer, "Husk rules"),
            (
                self.murmuration,
                MURMURATION,
                self.named && !creature,
                "Murmuration rules",
            ),
            (self.signature, SIGNATURE, self.issued, "patrol rules"),
            (self.issued, ISSUED, true, "patrol rules"),
            (self.named, NAMED, true, "patrol rules"),
            (self.spotting, 0, staffed, "spotting rules"),
        ] {
            if used && (version < since || !supported) {
                return Err(invalid(&format!("inconsistent {what}")));
            }
        }
        Ok(())
    }

    /// Launch from the live campaign, the way the version that recorded this did.
    fn launch(&self, city: &mut CityLayer, version: u8) -> io::Result<MissionPlan> {
        let district = DistrictId(self.district);
        if let Some(plan) = city.campaign.mission().filter(|p| p.is_opening()) {
            let badges: Vec<_> = plan
                .lineup
                .into_iter()
                .flat_map(Lineup::members)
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
        .map_err(|_| invalid("invalid dispatch"))
    }

    /// Rules that every new mission follows and this one was played without.
    fn missing_rules(&self) -> impl Iterator<Item = Rule> + use<> {
        let growth = if self.legacy_uncanny {
            Some(Rule::UncannyDeeds)
        } else if self.legacy_growth {
            Some(Rule::Veterans)
        } else if self.reflexes {
            None
        } else if self.talents {
            Some(Rule::Reflexes)
        } else if self.streetcraft {
            Some(Rule::Talents)
        } else if self.fieldcraft {
            Some(Rule::Streetcraft)
        } else {
            Some(Rule::Fieldcraft)
        };
        [
            (self.issued, Rule::Issue),
            (self.named, Rule::Crew),
            (self.salvage, Rule::Salvage),
            (self.spread, Rule::Spread),
            (self.goods, Rule::Goods),
            (self.breach, Rule::Breach),
            (self.borer, Rule::Borer),
            (self.husk, Rule::Husk),
            (self.murmuration, Rule::Murmuration),
            (self.signature, Rule::Signature),
        ]
        .into_iter()
        .filter(|&(followed, _)| !followed)
        .map(|(_, rule)| rule)
        .chain(growth)
    }

    /// Whether the campaign gave the mission that was recorded.
    fn matches(&self, plan: &MissionPlan) -> bool {
        let tracks = |deeds: fn(Lineup) -> bool| plan.lineup.is_some_and(deeds);
        let veterans = self.reflexes && !self.legacy_growth;
        plan.issue.is_some() == self.issued
            && plan.crew.is_some() == self.named
            && plan.salvage == self.salvage
            && plan.spread == self.spread
            && plan.goods == self.goods
            && plan.breach == self.breach
            && plan.borer == self.borer
            && plan.husk == self.husk
            && plan.murmuration == self.murmuration
            && brings_an_item(*plan) == self.signature
            && tracks(Lineup::tracks_fieldcraft) == self.fieldcraft
            && tracks(Lineup::tracks_streetcraft) == self.streetcraft
            && tracks(Lineup::tracks_talents) == self.talents
            && tracks(Lineup::tracks_reflexes) == self.reflexes
            && tracks(Lineup::tracks_veterans) == veterans
            && tracks(Lineup::tracks_uncanny_deeds) == (veterans && !self.legacy_uncanny)
            && plan.contact.map(|person| person.agent.0) == self.reference
            && plan.stoker.is_some() == self.stoker
            && plan.location.key() == self.site
            && plan.context.stance.raid().is_some() == self.raid.is_some()
            && plan.task.name() == self.task
            && plan.team.map(|f| f.0) == self.team
    }

    /// Replay a finished mission and file its report.
    pub(super) fn file(
        &mut self,
        filing: Filing,
        city: &mut CityLayer,
        version: u8,
    ) -> io::Result<()> {
        let (plan, state) = self.replay(city, version)?;
        let mut report = mission_report(&state, plan.context);
        // Settle this once, so a later reload does not bring them home.
        self.captives &= version >= CAPTIVES;
        if !self.captives {
            report.captives.clear();
        }
        if filing.policy() != Disclosure::Suppress && (version < 4 || report.cover_up_cost == 0) {
            return Err(invalid("invalid disclosure decision"));
        }
        let custody = self.retained_vatborn.map(|kept| {
            if kept {
                SpecimenChoice::Retain
            } else {
                SpecimenChoice::Return
            }
        });
        let news = city.campaign.file_report(&report, filing, custody);
        city.report(news.map_err(|_| invalid("unfinished debrief"))?);
        Ok(())
    }
}
