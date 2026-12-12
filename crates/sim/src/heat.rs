//! District heat: the scrutiny a mission leaves behind (ADR 0012).
//!
//! After a mission, what it drew (`MissionReport::heat_added`) adds to its district's
//! heat, which decays on the city clock. Heat has three effects only:
//!
//! - The next mission there starts with the heat as scrutiny (`SimState::district_heat`),
//!   so its witnesses cost more to cover up (`scrutiny::Band`).
//! - A district at `scrutiny::PRESS_ARRIVES` or more has the press on site from the first
//!   turn (`SimState::mission`); a cooler one that is still warm gets a dispatched crew
//!   sooner (`scrutiny::press_travel`).
//! - Climbing past `EXPOSE_AT` makes Panorama run an exposé, and past `INQUIRY_AT` makes
//!   Pax Mutual open an inquiry into the agency (`Fallout`). Each fires once per climb,
//!   and again only after the heat has dropped back below its line.
//!
//! `city::Campaign` owns the `DistrictHeat`, advances it a day at a time, and gives the
//! fallout its effects (ADR 0015). Nothing calls `advance` on a real-time clock yet.
//! Media favors, which ADR 0012 says can also lower heat, do not exist yet.
//!
//! Numbers are placeholders, provisional until playtesting. The city runs one tick per
//! in-game hour (ADR 0002), and heat loses `DECAY_PER_DAY` every `HOURS_PER_DAY` ticks,
//! so a district takes days to cool, and while it is warm a dispatched press crew
//! arrives sooner (`scrutiny::press_travel`).

use std::collections::BTreeMap;

/// Identifies a district. Placeholder until the district roster lives in data files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DistrictId(pub u8);

/// City ticks (in-game hours) in a day.
pub const HOURS_PER_DAY: u64 = 24;
/// Heat a district loses each in-game day.
pub const DECAY_PER_DAY: u32 = 1;
/// Heat at which Panorama runs an exposé: two high-band missions in quick succession.
pub const EXPOSE_AT: u32 = 12;
/// Heat at which Pax Mutual opens an inquiry into the agency: three of them.
pub const INQUIRY_AT: u32 = 18;

/// What a hot district does to the agency. Later variants are more severe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fallout {
    /// Panorama runs an exposé on the agency's work in the district.
    Expose,
    /// Pax Mutual opens an inquiry into the agency.
    Inquiry,
}

impl Fallout {
    /// The most severe fallout that `heat` has reached, if any.
    pub fn at(heat: u32) -> Option<Self> {
        if heat >= INQUIRY_AT {
            Some(Fallout::Inquiry)
        } else if heat >= EXPOSE_AT {
            Some(Fallout::Expose)
        } else {
            None
        }
    }

    const ALL: [Fallout; 2] = [Fallout::Expose, Fallout::Inquiry];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct District {
    heat: u32,
    /// The most severe fallout fired since the heat was last below its line.
    fired: Option<Fallout>,
}

/// Every district's heat, and the city clock that decays it. Fields are private: heat
/// rises only through `record_mission` and falls only through `advance`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DistrictHeat {
    /// Hours on the city clock since this started.
    hours: u64,
    districts: BTreeMap<DistrictId, District>,
}

impl DistrictHeat {
    pub fn new() -> Self {
        Self::default()
    }

    /// A district's heat now; 0 for a district that has never had a mission.
    pub fn heat(&self, district: DistrictId) -> u32 {
        self.districts.get(&district).map_or(0, |d| d.heat)
    }

    /// Hours on the city clock.
    pub fn hours(&self) -> u64 {
        self.hours
    }

    /// Every district with heat, in id order.
    pub fn hot(&self) -> impl Iterator<Item = (DistrictId, u32)> + '_ {
        self.districts
            .iter()
            .filter(|(_, d)| d.heat > 0)
            .map(|(id, d)| (*id, d.heat))
    }

    /// A mission in `district` has ended, drawing `added` scrutiny. Returns the fallout
    /// it sets off, least severe first: none, or each line the heat climbed past that
    /// has not fired since the heat was last below it.
    pub fn record_mission(&mut self, district: DistrictId, added: u32) -> Vec<Fallout> {
        let d = self.districts.entry(district).or_default();
        d.heat = d.heat.saturating_add(added);
        let reached = Fallout::at(d.heat);
        let fresh: Vec<Fallout> = Fallout::ALL
            .into_iter()
            .filter(|f| Some(*f) <= reached && Some(*f) > d.fired)
            .collect();
        d.fired = d.fired.max(reached);
        fresh
    }

    /// Run the city clock forward `hours`. Every district loses `DECAY_PER_DAY` heat for
    /// each day boundary crossed, down to 0, and fallout re-arms once the heat is back
    /// below its line.
    pub fn advance(&mut self, hours: u64) {
        let before = self.hours / HOURS_PER_DAY;
        self.hours = self.hours.saturating_add(hours);
        let days = self.hours / HOURS_PER_DAY - before;
        let loss = u32::try_from(days)
            .unwrap_or(u32::MAX)
            .saturating_mul(DECAY_PER_DAY);
        for d in self.districts.values_mut() {
            d.heat = d.heat.saturating_sub(loss);
            d.fired = d.fired.min(Fallout::at(d.heat));
        }
    }
}
