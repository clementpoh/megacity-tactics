//! Raids on the building whose file is open (ADR 0056): what each one is after, what it
//! costs and what stands in the way.
use super::*;
use sim::{
    city::{ALERT_DAYS, Cause},
    grid::FactionId,
    results::{JUSTIFIED_RAID_STANDING, RAID_HEAT, RAID_STANDING},
};

fn prize(c: &Campaign, owner: FactionId, goal: Goal) -> String {
    match goal {
        Goal::Gear => c.raid_haul(owner).map_or_else(
            || "Nothing there that we cannot make".into(),
            |(item, count)| crate::results::counted(item, count),
        ),
        Goal::Evidence => "A statement against them and a clue".into(),
    }
}

fn price(c: &Campaign, owner: FactionId) -> String {
    let (standing, why) = match c.raid_cause(owner) {
        None => (RAID_STANDING, ""),
        Some(Cause::Hostile) => (JUSTIFIED_RAID_STANDING, " (already hostile)"),
        Some(Cause::Proof(_)) => (JUSTIFIED_RAID_STANDING, " (uses up our statement)"),
    };
    format!(
        "Standing {}{why}   ·   Heat +{RAID_HEAT}   ·   No fee",
        signed(standing)
    )
}

impl Layout {
    /// The part of an open file that offers a raid.
    pub(super) fn raid_offer(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        site: Building,
        owner: FactionId,
    ) {
        let c = &city.campaign;
        rule(p);
        p.spawn(self.label("RAID THIS BUILDING", 14., SEAL, true));
        if let Some(days) = c.on_alert(owner) {
            let line = format!("On alert after our last raid. {} left.", days_text(days));
            p.spawn(self.label(line, 15., INK, false));
            return;
        }
        let open: Vec<_> = Goal::ALL
            .into_iter()
            .filter(|&goal| c.can_raid(site, goal).is_ok())
            .collect();
        if open.is_empty() {
            if let Err(error) = c.can_raid(site, Goal::Evidence) {
                let line = format!("Not today: {}.", crate::city::explain(error));
                p.spawn(self.label(line, 15., INK, false));
            }
            return;
        }
        p.spawn(self.label(price(c, owner), 14., INK, true));
        if c.is_ally(owner) {
            p.spawn(self.label("A raid would end our alliance.", 14., SEAL, true));
        }
        for goal in open {
            p.spawn(row(8.)).with_children(|p| {
                self.button(p, Action::Raid(goal), goal.name());
                p.spawn(self.label(prize(c, owner, goal), 14., INK, false));
            });
        }
    }

    /// What the squad under review is about to do.
    pub(super) fn raid_brief(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        site: Building,
        goal: Goal,
    ) {
        let owner = c
            .district(site.district())
            .map_or(sim::prototype_map::DISTRICT_OWNER, |d| site.owner(d.owner));
        self.tally(
            p,
            Symbol::contract(goal.task()),
            format!("RAID    /    {}", goal.name()),
            15.,
            GREEN,
            true,
        );
        if let Some(location) = goal.location(site) {
            p.spawn(self.label(location.title(), 22., INK, true));
        }
        p.spawn(self.label(goal.brief(), 16., SEAL, true));
        p.spawn(self.label(format!("Prize: {}", prize(c, owner, goal)), 15., INK, true));
        p.spawn(self.label(price(c, owner), 15., INK, false));
        if c.is_ally(owner) {
            p.spawn(self.label("This ends our alliance at once.", 15., SEAL, true));
        }
        let line = format!(
            "{} guards it with its own people, and will be on alert for {ALERT_DAYS} days.",
            names.name(owner)
        );
        p.spawn(self.label(line, 15., INK, false));
    }
}
