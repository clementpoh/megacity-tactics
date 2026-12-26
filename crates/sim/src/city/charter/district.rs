//! Building history, local service interruptions and retained field evidence.
use super::*;
use crate::{battle::charter as field, grid::GridPos, replay::SimState};
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Streets {
    repairs: BTreeMap<String, (u64, Vec<GridPos>)>,
    outages: BTreeMap<DistrictId, u64>,
    missing: BTreeMap<DistrictId, u32>,
    infected: BTreeMap<Building, u8>,
    help: BTreeSet<&'static str>,
    used: BTreeMap<&'static str, u64>,
    pub(super) costs: i32,
    owners: BTreeMap<Item, FactionId>,
    next: Option<u8>,
}
// Use a stable address, never a row number that changes when another job closes.
fn address_id(key: &str) -> u64 {
    key.bytes().fold(14695981039346656037u64, |n, b| {
        (n ^ u64::from(b)).wrapping_mul(1099511628211)
    })
}
fn site_id(site: Building) -> u64 {
    site.locations().next().map_or(0, |l| address_id(&l.key()))
}
const STUDY: [&str; 6] = ["U2", "U6", "U13", "U9", "U14", "U15"];
const SIGNS: [(&str, &str); 6] = [
    (
        "Afterimage",
        "Witnesses sustain a cloud of steam. Evacuate them.",
    ),
    (
        "Seep",
        "A broken service corridor floods further each round.",
    ),
    (
        "Keelworm",
        "The leading agent on an upper level loses footing.",
    ),
    ("Fold", "Break the anchor to stop linked doors and steam."),
    (
        "The Regard",
        "A rotating gaze dazzles and exposes agents in sight.",
    ),
    ("Shepherd", "Break the anchor to stop armour recovery."),
];
const HELP: [(&str, &str, FactionId); 3] = [
    ("officers", "Pax escort", PAX),
    ("records", "Panorama identification", PANORAMA),
    ("mains", "Drain mains", WATER_MONOPOLY),
];
impl Campaign {
    pub(super) fn street_status(&self, tab: u8) -> String {
        let s = &self.charter.streets;
        if tab == 5 {
            return format!(
                "Other teams act independently. Book help for the next ordinary dispatch today. {} commitments.",
                s.help.len()
            );
        }
        format!(
            "{} sections damaged · {} active sites · last resupply {} funds. Outages add 3 scrutiny across the district.",
            s.repairs.len(),
            s.infected.len(),
            s.costs
        )
    }
    pub(super) fn district_orders(&self) -> Vec<Offer> {
        let s = &self.charter.streets;
        let mut a = Vec::new();
        for (key, (due, holes)) in &s.repairs {
            let Some(site) = Location::from_key(key) else {
                continue;
            };
            a.push(
                Offer::new(
                    "rebuild",
                    format!("Repair {}", site.building().name()),
                    format!(
                        "{} breaches · {} · owner repairs on day {due}.",
                        holes.len(),
                        site.section()
                    ),
                )
                .costs(if self.has_study("C7") { 5 } else { 10 })
                .for_id(address_id(key)),
            );
        }
        for d in self.districts() {
            let people = s.missing.get(&d.id).copied().unwrap_or(0);
            let power = s.outages.get(&d.id).map_or_else(
                || "Service normal".into(),
                |until| format!("Outage until day {until}"),
            );
            let spread = self.conditions(d.id).spread;
            let note = format!(
                "{power} · {people} missing · {spread} spread. Restore service and clear 5 spread."
            );
            let request = Offer::new("respond", format!("Dispatch relief · {}", d.name), note)
                .for_id(d.id.0.into())
                .costs(12)
                .needs(s.outages.contains_key(&d.id) || spread > 0, "No disruption");
            a.push(request);
        }
        for (site, n) in &s.infected {
            a.push(
                Offer::new(
                    "cordon",
                    format!("Cordon {}", site.name()),
                    format!("Trace level {n} of 3. Stop transmission to the next ward."),
                )
                .for_id(site_id(*site))
                .costs(10),
            );
        }
        a
    }
    pub(super) fn support_orders(&self) -> Vec<Offer> {
        let s = &self.charter.streets;
        let mut a = Vec::new();
        for (order, name, flags) in [
            ("street-posts", "Street", 0),
            ("stairs-posts", "Stairs", field::MIDDLE_POSTS),
            ("vault-posts", "Cells and papers", field::LOWER_POSTS),
        ] {
            a.push(Offer::new(order,format!("HQ defence · {name}"),"Send the first two agents here during raids. The other pairs rotate through the remaining posts.")
                .needs(self.charter.posts != flags,"Current orders"));
        }
        for id in &self.charter.linked {
            a.push(Offer::new("alert",format!("{} · active link",id.given_name()),"On the next search they will oppose you from round two. Subdue them and secure the field to reclaim them.").needs(false,"Missing"));
        }
        for (key, name, f) in HELP {
            a.push(
                Offer::new(
                    key,
                    name,
                    "Reserve this team for today. Available again after three days.",
                )
                .costs(5)
                .needs(self.standing(f) >= FRIENDLY, "Requires friendship")
                .needs(
                    !s.help.contains(key) && s.used.get(key).is_none_or(|day| *day <= self.day()),
                    "Already assigned",
                ),
            );
        }
        for (n, (name, effect)) in SIGNS.iter().enumerate() {
            let act = match n {
                0 => 1,
                1 | 2 => 2,
                _ => 3,
            };
            a.push(
                Offer::new(
                    "trace",
                    format!("Track {name}"),
                    format!("{effect} Win the next ordinary call for {}.", STUDY[n]),
                )
                .for_id(n as u64)
                .needs(self.act() >= act, format!("Act {act}"))
                .needs(s.next.is_none(), "Trace booked today"),
            );
        }
        a
    }
    pub(super) fn district_order(&mut self, key: &'static str, id: u64) -> bool {
        let day = self.day();
        let s = &mut self.charter.streets;
        match key {
            "street-posts" => self.charter.posts = 0,
            "stairs-posts" => self.charter.posts = field::MIDDLE_POSTS,
            "vault-posts" => self.charter.posts = field::LOWER_POSTS,
            "rebuild" => {
                let Some(loc) = s.repairs.keys().find(|k| address_id(k) == id).cloned() else {
                    return false;
                };
                s.repairs.remove(&loc);
            }
            "respond" => {
                let d = DistrictId(id as u8);
                s.outages.remove(&d);
                self.pressure.clear_spread(d, 5);
            }
            "cordon" => {
                let Some(site) = s.infected.keys().find(|k| site_id(**k) == id).copied() else {
                    return false;
                };
                s.infected.remove(&site);
            }
            "trace" => s.next = Some(id as u8),
            "officers" | "records" | "mains" => {
                s.help.insert(key);
                s.used.insert(key, day.saturating_add(3));
            }
            _ => return false,
        }
        true
    }
    pub(super) fn street_brief(&self, p: &mut MissionPlan) {
        let s = &self.charter.streets;
        if s.outages.contains_key(&p.district) && !self.has_study("H3") {
            p.heat = p.heat.saturating_add(3);
        }
        if p.is_scripted() || self.charter.deployed.is_some() {
            return;
        }
        p.aid.dry |= s.help.contains("mains");
        p.aid.marked |= s.help.contains("records");
        p.aid.officers |= s.help.contains("officers");
    }
    pub(in crate::city) fn prepare_charter(&self, p: MissionPlan, state: SimState) -> SimState {
        if !self.signed() || p.is_scripted() || p.is_opening() || p.context.stance.raid().is_some()
        {
            return state;
        }
        let s = &self.charter.streets;
        let mut rules = field::SUPPLIED;
        match self.charter.deployed {
            Some(Operation::Mine | Operation::Defence) => rules |= field::PAIR,
            Some(Operation::Finale(_)) => rules |= field::RELIEF,
            _ => {}
        }
        if self
            .roster
            .recovery_target(p.district)
            .is_some_and(|id| self.charter.linked.contains(&id))
        {
            rules |= field::LINKED;
        }
        if s.infected.contains_key(&p.location.building())
            || self.conditions(p.district).spread >= 10
        {
            rules |= field::INFESTED;
        }
        if self.has_study("H14") {
            rules |= field::SHIELD;
        }
        if self.has_study("H12") {
            rules |= field::REGROW;
        }
        if self.has_study("H13") {
            rules |= field::PIN;
        }
        if s.outages.contains_key(&p.district) && !self.has_study("H3") {
            rules |= field::BLACKOUT;
        }
        let host = self.standing(p.context.district_owner);
        if host >= FRIENDLY {
            rules |= field::LOYAL;
        } else if host <= HOSTILE {
            rules |= field::HOSTILE;
        }
        if self.charter.deployed.is_none()
            && let Some(i) = s.next
        {
            rules |= (u16::from(i) + 1) << 8;
        }
        let holes = s
            .repairs
            .get(&p.location.key())
            .map_or(&[][..], |(_, v)| v.as_slice());
        state.with_charter(rules, holes)
    }
    pub(super) fn record_streets(&mut self, p: MissionPlan, r: &MissionReport) {
        if p.is_scripted() || p.raid.is_some() || p.context.stance.raid().is_some() {
            return;
        }
        let day = self.day();
        let won = r.outcome == Some(Outcome::SquadWon);
        if self.charter.deployed.is_none()
            && won
            && let Some(i) = self.charter.streets.next
        {
            self.sample(STUDY[i as usize]);
        }
        let shield = self.has_study("H14");
        let s = &mut self.charter.streets;
        let lost = s.missing.entry(p.district).or_default();
        *lost = lost.saturating_add(r.civilians_taken);
        if won && p.task == Task::Rescue {
            *lost = lost.saturating_sub(1);
        }
        let site = p.location.building();
        if won && matches!(p.task, Task::Containment | Task::Investigation) {
            s.infected.remove(&site);
        } else if !won || r.public_witnesses > 0 {
            let n = s.infected.entry(site).or_default();
            *n = n.saturating_add(1).min(3);
        }
        for f in [WATER_MONOPOLY, POWER_UTILITY] {
            if r.collateral.get(&f).is_some_and(|n| *n > 0) {
                s.outages.insert(p.district, day.saturating_add(3));
            }
        }
        s.costs = 0;
        let Some(g) = &r.gear else {
            return;
        };
        if !g.breaches.is_empty() {
            let key = p.location.key();
            let previous = s.repairs.get(&key).map_or(0, |a| a.1.len());
            if g.breaches.len() > previous {
                s.repairs
                    .insert(key, (day.saturating_add(7), g.breaches.clone()));
            }
        }
        let bill = g
            .repairs
            .saturating_add(g.replacements.saturating_mul(3))
            .saturating_sub(if shield { 10 } else { 0 });
        s.costs = i32::try_from(bill).unwrap_or(i32::MAX);
        self.funding = self.funding.saturating_sub(s.costs);
        let seen = p.lineup.is_some_and(|l| {
            l.seats().any(|(id, _)| {
                l.loadout(id).is_some_and(|kit| {
                    kit.items()
                        .iter()
                        .any(|item| s.owners.get(&item.stored()) == Some(&p.context.district_owner))
                })
            })
        });
        for (&item, &delta) in &g.changes {
            if delta > 0
                && let Some(f) = p.issue.map(|i| i.employer)
            {
                s.owners.insert(item.stored(), f);
            }
            if delta < 0 {
                s.owners.remove(&item.stored());
            }
        }
        if seen
            && (r.faction_witnesses.contains_key(&p.context.district_owner)
                || r.teams
                    .iter()
                    .any(|t| t.faction == p.context.district_owner))
        {
            self.add_standing(p.context.district_owner, -2);
        }
    }
    pub(super) fn advance_streets(&mut self) {
        let day = self.day();
        let s = &mut self.charter.streets;
        s.next = None;
        s.help.clear();
        s.repairs.retain(|_, (due, _)| *due > day);
        s.outages.retain(|_, until| *until > day);
        if day.is_multiple_of(5) {
            let mut next = Vec::new();
            for (site, level) in &mut s.infected {
                self.pressure.add_spread(site.district(), *level);
                if *level >= 3 {
                    if let Some(b) = Building::LANDMARKS
                        .into_iter()
                        .find(|b| b.district().0 == (site.district().0 + 1) % 4)
                    {
                        next.push(b);
                    }
                } else {
                    *level += 1;
                }
            }
            for site in next {
                s.infected.entry(site).or_insert(1);
            }
        }
    }
}
