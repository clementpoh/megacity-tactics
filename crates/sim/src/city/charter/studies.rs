//! Additional research is parallel to the original projects. Deadlines count campaign days.
use super::*;
use crate::equipment::{Armour, Backpack, Belt, Secondary};
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Lab {
    jobs: BTreeMap<&'static str, u64>,
    pub(super) evidence: BTreeMap<&'static str, u64>,
    queue: Vec<(Item, u64)>,
    captured: BTreeSet<Item>,
}
type Study = (&'static str, &'static str, &'static str, &'static str);
const STUDIES: [Study; 26] = [
    (
        "S1",
        "Forensics",
        "",
        "A second lead after a successful investigation.",
    ),
    ("S2", "Cordon kit", "", "Make loudhailers."),
    (
        "A1",
        "Cipher I",
        "archive",
        "Read the founding records and open Cipher II.",
    ),
    (
        "A2",
        "Cipher II",
        "A1",
        "Establish the Bureau’s authority over the Veil.",
    ),
    (
        "A3",
        "Cipher III",
        "A2",
        "Recover the plant drawings and replacement design.",
    ),
    (
        "A4",
        "Cipher IV",
        "A3",
        "Restart the old plant or sever the tap.",
    ),
    (
        "C5",
        "Stun baton",
        "C1",
        "Reduce the cost of training by 5.",
    ),
    ("C6", "Shaped charges", "S5", "Make shaped charges."),
    ("C7", "Shoring kit", "C6", "Halve district repair bills."),
    ("C11", "Feed jammer", "C10", "Make jammers."),
    ("C12", "Foam projector", "S2", "Make foam canisters."),
    (
        "C13",
        "Portable pump",
        "C12",
        "Dry the mains on deployments.",
    ),
    (
        "U2",
        "Corrupted footage",
        "sample",
        "Trace an Afterimage. Opens memory haze.",
    ),
    (
        "U4",
        "Deep recording",
        "depths",
        "Separate the deep sounds from the machinery. Gain Caisson support.",
    ),
    (
        "U6",
        "Seep sample",
        "sample",
        "Trace the pipes. Opens living wiring.",
    ),
    (
        "U9",
        "Fold survey",
        "sample",
        "Resolve the missing distance. Opens paired doors.",
    ),
    ("U13", "Keelworm segment", "sample", "Opens regrowth."),
    ("U14", "Regard debrief", "sample", "Opens pinning gaze."),
    (
        "U15",
        "Shepherd remains",
        "sample",
        "Opens personal shields.",
    ),
    (
        "H1",
        "Memory haze",
        "S2 U2",
        "Unlock the citywide Hush at the finale.",
    ),
    (
        "H3",
        "Living wiring",
        "C10 U6",
        "Bypass local service failures.",
    ),
    (
        "H7",
        "Paired doors",
        "S1 U9",
        "Reduce initial scrutiny by 2 on infiltration.",
    ),
    (
        "H12",
        "Regrowth",
        "C8 U13",
        "Wounded agents recover one day earlier.",
    ),
    (
        "H13",
        "Pinning gaze",
        "S6 U14",
        "Mark hidden Windows on every deployment.",
    ),
    (
        "H14",
        "Personal shield",
        "C4 U15",
        "The Bureau covers the first 10 funds in field maintenance.",
    ),
    (
        "H15",
        "Replacement Veil source",
        "A3 U10",
        "Power the Veil after severing the tap.",
    ),
];
fn pattern(i: Item) -> Option<&'static str> {
    match i {
        Item::Secondary(Secondary::Loudhailer) => Some("S2"),
        Item::Secondary(Secondary::SedativePistol) => Some("C9"),
        Item::Backpack(Backpack::SpotterDrone) => Some("C10"),
        Item::Backpack(Backpack::Jammer) => Some("C11"),
        Item::Backpack(Backpack::MedicalPack) => Some("C8"),
        Item::Belt(_, Belt::ShapedCharge) => Some("C6"),
        Item::Belt(_, Belt::FoamCanister) => Some("C12"),
        Item::Belt(_, Belt::BreachingCharge) => Some("S5"),
        Item::Armour(Armour::Composite) => Some("S3"),
        _ => i.invention().map(Project::code),
    }
}
impl Campaign {
    pub(super) fn has_study(&self, key: &str) -> bool {
        self.charter.studies.contains(key)
            || Project::from_code(key).is_some_and(|p| self.researched(p))
    }
    pub(super) fn lab_status(&self, tab: u8) -> String {
        let l = &self.charter.lab;
        if tab == 3 {
            return format!(
                "{} / 4 jobs · {}. Sale price 12 per spare. Field recovery can supply patterns.",
                l.queue.len(),
                l.queue.first().map_or_else(
                    || "Workshop idle".into(),
                    |(i, d)| format!("{} due day {d}", i.key())
                )
            );
        }
        format!(
            "{} extra studies filed · {} underway · {} samples. Field samples expire in seven days unless preserved.",
            self.charter.studies.len(),
            l.jobs.len(),
            l.evidence.len()
        )
    }
    pub(super) fn study_orders(&self) -> Vec<Offer> {
        let l = &self.charter.lab;
        let mut a = Vec::new();
        for (i, &(key, title, needs, note)) in STUDIES.iter().enumerate() {
            if self.has_study(key) {
                continue;
            }
            let mut o = Offer::new(key, format!("{key} · {title}"), note)
                .costs(if key.starts_with('H') { 40 } else { 15 });
            if let Some(day) = l.jobs.get(key) {
                o = o.needs(false, format!("Due day {day}"));
            } else {
                if needs == "sample"
                    && let Some(&expiry) = l.evidence.get(key)
                    && expiry != u64::MAX
                {
                    a.push(
                        Offer::new(
                            "seal",
                            format!("Preserve {title}"),
                            format!("Keep in Bureau custody beyond day {expiry}."),
                        )
                        .for_id(i as u64)
                        .costs(5),
                    );
                }
                for p in needs.split_whitespace() {
                    o = match p {
                        "archive" => o.needs(
                            self.headquarters.archive_reached(),
                            "Excavate to the archive",
                        ),
                        "depths" => o.needs(self.charter.depths, "Visit Station Zero"),
                        "sample" => o.needs(l.evidence.contains_key(key), "Recover evidence"),
                        _ => o.needs(self.has_study(p), format!("Requires {needs}")),
                    };
                }
                if key.starts_with(['U', 'H']) {
                    o = o.needs(
                        self.headquarters.count(Room::Laboratory) > 0,
                        "Restore the lab",
                    );
                }
                if key.starts_with('C') {
                    o = o.needs(
                        self.headquarters.count(Room::Workshop) > 0,
                        "Restore the workshop",
                    );
                }
            }
            a.push(o);
        }
        a.sort_by_key(|o| o.blocked.is_some());
        a
    }
    pub(super) fn production_orders(&self) -> Vec<Offer> {
        let l = &self.charter.lab;
        let mut a = Vec::new();
        for i in Item::all().filter(|i| *i == i.stored() && !i.is_secret() && i.stock().is_some()) {
            let (free, owned) = match self.supply(i) {
                Supply::Limited { free, owned } => (free, owned),
                // The stored pattern outlives the last recovered example.
                Supply::Locked(_) if l.captured.contains(&i) => (0, 0),
                _ => continue,
            };
            let stock = format!("{free} free · {owned} total");
            if l.captured.contains(&i) || pattern(i).is_some_and(|code| self.has_study(code)) {
                a.push(
                    Offer::new(
                        "make",
                        format!("Make {}", i.key()),
                        format!("{stock}. Two days per piece."),
                    )
                    .for_id(i.code())
                    .costs(8)
                    .needs(
                        self.headquarters.count(Room::Workshop) > 0,
                        "Restore the workshop",
                    )
                    .needs(l.queue.len() < 4, "Queue full"),
                );
            }
            if free > 0 {
                a.push(
                    Offer::new(
                        "sell",
                        format!("Sell {}", i.key()),
                        format!("{stock}. The Ferrymen pay 12."),
                    )
                    .for_id(i.code()),
                );
            }
        }
        a
    }
    pub(super) fn study_order(&mut self, key: &'static str, id: u64) -> bool {
        let day = self.day();
        let l = &mut self.charter.lab;
        match key {
            "seal" => {
                let Some(s) = STUDIES.get(id as usize) else {
                    return false;
                };
                l.evidence.insert(s.0, u64::MAX);
            }
            "make" | "sell" => {
                let Some(i) = Item::all().find(|i| i.code() == id) else {
                    return false;
                };
                if key == "make" {
                    let due = l.queue.last().map_or(day, |job| job.1).saturating_add(2);
                    l.queue.push((i, due));
                } else {
                    self.web.sell_one(i);
                    self.funding = self.funding.saturating_add(12);
                }
            }
            _ if STUDIES.iter().any(|s| s.0 == key) => {
                l.evidence.remove(key);
                l.jobs.insert(
                    key,
                    day.saturating_add(if key.starts_with('H') { 3 } else { 2 }),
                );
            }
            _ => return false,
        }
        true
    }
    pub(super) fn sample(&mut self, key: &'static str) {
        let expiry = self.day().saturating_add(7);
        if !self.has_study(key) && !self.charter.lab.jobs.contains_key(key) {
            let date = self.charter.lab.evidence.entry(key).or_default();
            *date = (*date).max(expiry);
        }
    }
    pub(super) fn recover_samples(&mut self, plan: MissionPlan, r: &MissionReport) {
        if let Some(gear) = &r.gear {
            for (&item, &n) in &gear.changes {
                if n > 0 && !item.is_secret() {
                    self.charter.lab.captured.insert(item.stored());
                }
            }
        }
        if r.outcome != Some(Outcome::SquadWon) {
            return;
        }
        if self.has_study("S1")
            && plan.task == Task::Investigation
            && let Some(board) = self.board()
            && let Some(t) = self.loose_thread(board, plan.seed)
        {
            self.file_clue(Clue::Record(t), plan.district, &mut Vec::new());
        }
        for s in &r.soldiers {
            if s.wounded() {
                let days = u64::from(self.has_study("H8")) + u64::from(self.has_study("H12"));
                self.roster.hasten(s.before().id, days);
            }
        }
    }
    pub(super) fn advance_lab(&mut self) {
        let day = self.day();
        let l = &mut self.charter.lab;
        l.evidence.retain(|_, until| *until >= day);
        if l.queue.first().is_some_and(|job| job.1 <= day)
            && self.headquarters.count(Room::Workshop) > 0
        {
            let (i, _) = l.queue.remove(0);
            self.web.receive(i, 1);
            self.charter.bulletin = format!("Workshop delivered one {}.", i.key());
        }
        let due: Vec<_> = l
            .jobs
            .iter()
            .filter_map(|(&k, &d)| (d <= day).then_some(k))
            .collect();
        for key in due {
            if key.starts_with('C') && self.headquarters.count(Room::Workshop) == 0 {
                continue;
            }
            if key.starts_with(['U', 'H']) {
                if self.headquarters.count(Room::Laboratory) == 0 {
                    continue;
                }
                self.lab_exposure();
            }
            self.charter.lab.jobs.remove(key);
            self.charter.studies.insert(key);
            self.charter.bulletin = format!(
                "{key} filed. {}",
                STUDIES.iter().find(|s| s.0 == key).map_or("", |s| s.3)
            );
            if key == "U4" {
                self.add_standing(CAISSON, FRIENDLY);
            }
        }
    }
    pub(super) fn field_tech(&self, p: &mut MissionPlan) {
        p.aid.dry |= self.has_study("C13");
        p.aid.marked |= self.has_study("H13");
        if self.has_study("H5") && p.location.building() == Building::Wellspring {
            p.heat = p.heat.saturating_sub(4);
        }
        if (self.has_study("H7") && p.task == Task::Infiltration)
            || (self.has_study("H10") && matches!(p.task, Task::Evacuation | Task::Rescue))
        {
            p.heat = p.heat.saturating_sub(2);
        }
    }
}
