//! Rebuilding a campaign from its journal. An older journal keeps the rules that each of
//! its days was played by: the first load writes down where every newer rule begins.
use super::{Journal, invalid, versions::*};
use crate::city::CityLayer;
use sim::city::{Campaign, INCIDENT_DAYS, PROTOTYPE_SEED, Pacing, prototype_districts};
use std::io;

impl Journal {
    /// Play the whole journal again and bring it to the current version.
    pub(super) fn restore(&mut self) -> io::Result<CityLayer> {
        if !(2..=VERSION).contains(&self.version) {
            return Err(invalid("unsupported campaign version"));
        }
        let recorded_days = self.history.iter().filter(|d| d.ends_day()).count() as u64
            + u64::from(self.active.is_some());
        let mut city = self.found(recorded_days)?;
        self.place_boundaries(&mut city.campaign, recorded_days)?;
        let version = self.version;
        for (n, decision) in self.history.iter_mut().enumerate() {
            if n > 0 && n == self.pre_alliances {
                city.campaign.begin_alliances();
            }
            if n > 0 && n == self.pre_friends {
                city.campaign.begin_friendships();
            }
            decision.keep_old_terms(version);
            decision.carry_out(&mut city, version)?;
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
            attempt.replay(&mut city, version)?;
            city.news.clear();
        }
        self.version = VERSION;
        Ok(city)
    }

    /// The campaign as it was on its first day.
    fn found(&mut self, recorded_days: u64) -> io::Result<CityLayer> {
        let seed = if self.version < SEEDED {
            PROTOTYPE_SEED
        } else {
            self.seed
                .ok_or_else(|| invalid("campaign seed is missing"))?
        };
        self.seed = Some(seed);
        boundary(
            &mut self.original_days,
            self.version < 8,
            recorded_days,
            "campaign pacing boundary exceeds recorded days",
        )?;
        if !self.morning_shift {
            let pacing = Pacing::CurrentFrom(self.original_days + 1);
            let (campaign, news) = Campaign::with_pacing(prototype_districts(), seed, pacing);
            return Ok(CityLayer::new(campaign, news));
        }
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
        Ok(CityLayer::new(campaign, Vec::new()))
    }

    /// Tell the campaign when each newer rule begins. A journal from before a rule plays
    /// all of its recorded days without it.
    fn place_boundaries(&mut self, campaign: &mut Campaign, recorded_days: u64) -> io::Result<()> {
        let version = self.version;
        // The opening precedes day one and has no outside dispatch.
        let days = recorded_days.saturating_sub(u64::from(self.morning_shift));
        let elapsed = days.saturating_sub(u64::from(self.active.is_some()));
        if version < 18 {
            self.pre_contract_days = Some(days);
        }
        let prefix = self
            .pre_contract_days
            .filter(|&n| n <= days)
            .ok_or_else(|| invalid("invalid protection rules boundary"))?;
        if self.morning_shift {
            self.place_opening_boundaries(campaign, days, elapsed)?;
        }
        campaign.preserve_pre_contract_days(prefix);
        if version < 20 {
            self.pre_team_days = Some(days);
        }
        let team_prefix = self
            .pre_team_days
            .filter(|&n| (prefix..=days).contains(&n))
            .ok_or_else(|| invalid("invalid independent team boundary"))?;
        campaign.preserve_pre_team_days(team_prefix);
        // Give existing calls their full two-day lifetime, including the
        // next refresh, before inserting the new case into an older city.
        let first_free = elapsed + 1 + u64::from(INCIDENT_DAYS);
        let schedule = |recorded: &mut Option<u64>, since, earliest| {
            if version < since {
                *recorded = Some(first_free.max(earliest));
            }
            recorded
                .filter(|&day| (earliest..=first_free.max(earliest)).contains(&day))
                .ok_or_else(|| invalid("invalid Amarant incident schedule"))
        };
        campaign.preserve_escape_from(schedule(&mut self.escape_from, 23, sim::city::ESCAPE_DAY)?);
        campaign.preserve_breach_from(schedule(&mut self.breach_from, 24, sim::city::BREACH_DAY)?);
        // The first letter comes after everything already in the journal.
        let next = Some(elapsed + 2);
        let raids = &mut self.raids_from;
        if let Some(day) = boundary(raids, version < RAIDS, next, "invalid raid boundary")? {
            campaign.preserve_raids_from(day);
        }
        let tips = &mut self.tips_from;
        if let Some(day) = boundary(tips, version < TIPS, next, "invalid tip-off boundary")? {
            campaign.preserve_tips_from(day);
        }
        self.pre_helmets |= version < HELMETS;
        if self.pre_helmets {
            campaign.preserve_pre_helmets();
        }
        let decisions = self.history.len();
        let friends = &mut self.pre_friends;
        let older = version < FRIENDS;
        if boundary(friends, older, decisions, "invalid friendship boundary")? > 0 {
            campaign.preserve_pre_friends();
        }
        let alliances = &mut self.pre_alliances;
        let older = version < ALLIANCES;
        if boundary(alliances, older, decisions, "invalid alliance boundary")? > 0 {
            campaign.preserve_pre_alliances();
        }
        Ok(())
    }

    /// The cases that were added to the Morning Shift after it was first playable.
    fn place_opening_boundaries(
        &mut self,
        campaign: &mut Campaign,
        days: u64,
        elapsed: u64,
    ) -> io::Result<()> {
        let version = self.version;
        let ward = &mut self.pre_ward_days;
        let ward = boundary(ward, version < 28, elapsed, "invalid Early Ward boundary")?;
        if ward > 0 {
            campaign.defer_ward_until(ward.saturating_add(2));
        }
        if version < 25 {
            self.pre_shift_days = elapsed;
        }
        if self.pre_shift_days > days {
            return Err(invalid("invalid B42 boundary"));
        }
        if self.pre_shift_days > 0 {
            campaign.defer_shift_until(self.pre_shift_days.saturating_add(2));
        }
        let taps = &mut self.pre_taps_days;
        let taps = boundary(taps, version < 22, days, "invalid investigation boundary")?;
        campaign.defer_passage_until(taps.saturating_add(2));
        Ok(())
    }
}

/// Where a rule begins. A journal `older` than the rule has it begin at `latest`, after
/// everything recorded, and no journal may claim a later place.
fn boundary<T: Copy + PartialOrd>(
    saved: &mut T,
    older: bool,
    latest: T,
    refusal: &str,
) -> io::Result<T> {
    if older {
        *saved = latest;
    }
    if *saved > latest {
        return Err(invalid(refusal));
    }
    Ok(*saved)
}
