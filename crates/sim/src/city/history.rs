//! Starting a mission under older rules, so a journal from an earlier version replays the
//! way it was played. Nothing here runs in a new campaign.
use super::*;

/// A rule that every new mission follows, and `Campaign::play_without` takes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Patrols carry their employer's kit. Every employer's was alike through v34.
    Issue,
    /// A patrol belongs to a named group. Through v40 it was anonymous, and its captives
    /// could go straight back to whoever hired them.
    Crew,
    /// The dead drop their gear. Through v38 the stores got everything back.
    Salvage,
    /// The squad starts in pairs. Through v45 it started in a packed block.
    Spread,
    /// The Ferrymen come for a crate. Through v57 they fought like anyone else.
    Goods,
    /// The Old Garrison brings a breaching charge, which it did not through v61.
    Breach,
    /// A patrol brings one item from its employer from day 14, which none did through v83.
    Signature,
    /// A Borer can come with a patrol, which none did through v69.
    Borer,
    /// The same for a Husk, through v72.
    Husk,
    /// The same for a Murmuration, through v78.
    Murmuration,
    /// Deeds count towards the second set of knacks. Only the first seven counted
    /// through v51.
    Fieldcraft,
    /// The third set. Only fourteen counted from v52 to v55.
    Streetcraft,
    /// The expanded catalogue, through v62.
    Talents,
    /// Reflex grows in the field. It was fixed through v70.
    Reflexes,
    /// Veterans earn action points, which were fixed through v71.
    Veterans,
    /// More ways to earn uncanny knacks, through v74.
    UncannyDeeds,
}

impl Campaign {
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

    /// Pre-roster journals used an anonymous squad, including for unfinished attempts.
    pub fn launch_legacy(&mut self, district: DistrictId) -> Result<MissionPlan, CityError> {
        let mut plan = self.launch_pre_pressure(district)?;
        plan.lineup = None;
        plan.response = ResponseRules::Original;
        self.mission = Some(plan);
        Ok(plan)
    }

    /// Return the current mission to the way it was before `rule`. Call it before the
    /// mission starts. The growth rules build on each other, so losing one also takes
    /// back those after it.
    pub fn play_without(&mut self, rule: Rule) -> Result<MissionPlan, CityError> {
        let plan = self.mission.as_mut().ok_or(CityError::NoMission)?;
        let earlier: fn(Lineup) -> Option<Lineup> = match rule {
            Rule::Fieldcraft => Lineup::pre_fieldcraft,
            Rule::Streetcraft => Lineup::pre_streetcraft,
            Rule::Talents => Lineup::pre_talents,
            Rule::Reflexes => Lineup::pre_reflexes,
            Rule::Veterans => Lineup::pre_veterans,
            Rule::UncannyDeeds => |lineup| Some(lineup.pre_uncanny_deeds()),
            _ => Some,
        };
        match rule {
            Rule::Issue => plan.issue = None,
            Rule::Crew => plan.crew = None,
            Rule::Salvage => plan.salvage = false,
            Rule::Spread => plan.spread = false,
            Rule::Goods => plan.goods = false,
            Rule::Breach => plan.breach = false,
            Rule::Signature => {
                if let Some(issue) = &mut plan.issue {
                    issue.signature = None;
                }
            }
            Rule::Borer => plan.borer = false,
            Rule::Husk => plan.husk = false,
            Rule::Murmuration => plan.murmuration = false,
            _ => {}
        }
        if let Some(lineup) = plan.lineup {
            plan.lineup = Some(earlier(lineup).ok_or(CityError::WrongSquad)?);
        }
        Ok(*plan)
    }
}
