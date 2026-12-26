//! Campaign variants of the standalone political trials. The receipts live in this save.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum File {
    Ward,
    Tram,
    Ledger,
    Warrant,
}
impl File {
    pub(super) fn brief(self) -> (Building, Task, &'static str) {
        match self {
            Self::Ward => (Location::EAST_WARD.building(), Task::Rescue, "East Ward"),
            Self::Tram => (Building::Market, Task::Evacuation, "The Last Tram"),
            Self::Ledger => (Building::Caisson, Task::Investigation, "The Dry Ledger"),
            Self::Warrant => (Building::Pax, Task::Infiltration, "Warrant · Auditor Venn"),
        }
    }
}
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Docket {
    closed: BTreeSet<File>,
    pending: BTreeSet<File>,
    retained: BTreeSet<File>,
    cover: Option<(FactionId, u64)>,
    sealed_until: Option<u64>,
    venn: Option<CaptiveId>,
    watched: Vec<crate::battle::UnitKind>,
}
impl Campaign {
    pub(super) fn policy_status(&self) -> String {
        let d = &self.charter.cases;
        let cover = d
            .cover
            .filter(|(_, until)| *until > self.day())
            .map_or_else(
                || "No Pax subscription".into(),
                |(_, until)| format!("Pax escort until day {until}"),
            );
        let held = d
            .venn
            .is_some_and(|id| self.captives.iter().any(|h| h.id == id));
        format!(
            "{cover} · {} sealed records · {} cases closed{}",
            d.retained.len(),
            d.closed.len(),
            if held {
                " · Auditor Venn in custody"
            } else {
                ""
            }
        )
    }
    pub(super) fn case_orders(&self) -> Vec<Offer> {
        let d = &self.charter.cases;
        let mut a = Vec::new();
        for f in &d.pending {
            let id = *f as u64;
            let ward = *f == File::Ward;
            let title = if ward { "Ward register" } else { "Dry ledger" };
            a.push(
                Offer::new(
                    "release",
                    format!("Send {title}"),
                    if ward {
                        "Panorama keeps a copy. +2 standing."
                    } else {
                        "Caisson receives the list. +2 standing."
                    },
                )
                .for_id(id),
            );
            if ward {
                a.push(Offer::new(
                    "return-register",
                    "Return the original",
                    "Amarant receives the sealed register. +2 standing.",
                ));
            }
            a.push(
                Offer::new(
                    "retain",
                    format!("Seal {title}"),
                    "Keep this record at the Bureau as evidence for a warrant.",
                )
                .for_id(id),
            );
        }
        if self.charter.booked.is_none() && self.charter.restore_by.is_none() {
            for (k, f, note) in [
                (
                    "ward",
                    File::Ward,
                    "Bring the nurse out and decide who gets the register.",
                ),
                (
                    "tram",
                    File::Tram,
                    "Three out with no press witnesses for Senate support. Four out for Caisson.",
                ),
                (
                    "ledger",
                    File::Ledger,
                    "Suppress for Senate support or publish to make the list available.",
                ),
                (
                    "warrant",
                    File::Warrant,
                    "Use a sealed record to bring Auditor Venn into custody. Pax loses 5 standing.",
                ),
            ] {
                if !d.closed.contains(&f) {
                    a.push(self.mission_offer(k, Operation::Case(f), note).needs(
                        f != File::Warrant || !d.retained.is_empty(),
                        "Retain a case record",
                    ));
                }
            }
        }
        if !d.cover.is_some_and(|(_, until)| until > self.day()) {
            a.push(
                Offer::new(
                    "policy",
                    "Pax personal cover",
                    "Seven days of escorts within Pax jurisdiction.",
                )
                .costs(18)
                .needs(self.standing(PAX) >= 0, "Pax refuses"),
            );
            a.push(
                Offer::new(
                    "employer",
                    "Employer plan",
                    "Seven days of escorts throughout the city. Pax reads the next case reports.",
                )
                .costs(36)
                .needs(self.standing(PAX) >= 0, "Pax refuses"),
            );
        }
        if d.cover
            .is_some_and(|(owner, until)| owner == SENATE && until > self.day())
            && !d.sealed_until.is_some_and(|until| until > self.day())
        {
            a.push(
                Offer::new(
                    "privacy",
                    "Seal policy records",
                    "Keep Pax from reading employer reports through the end of the policy.",
                )
                .costs(10),
            );
        }
        for h in &self.captives {
            let study = match h.kind {
                crate::battle::UnitKind::Borer => "U7",
                crate::battle::UnitKind::Husk(_) => "U10",
                crate::battle::UnitKind::Murmuration => "U11",
                crate::battle::UnitKind::Bulwark => "U12",
                _ => continue,
            };
            if !d.watched.contains(&h.kind) {
                a.push(
                    Offer::new(
                        "observe",
                        format!("Observe {:?} · {}", h.kind, h.id.0),
                        "Use the live finding to remove 10 spread from its ward.",
                    )
                    .for_id(h.id.0.into())
                    .costs(5)
                    .needs(self.has_study(study), format!("Requires {study}")),
                );
            }
        }
        a
    }
    pub(super) fn political_order(&mut self, key: &str, subject: u64) -> bool {
        let day = self.day();
        let d = &mut self.charter.cases;
        match key {
            "return-register" => {
                d.pending.remove(&File::Ward);
                self.add_standing(BIOTECH_HOUSE, 2);
            }
            "retain" | "release" => {
                let Some(f) = d.pending.iter().copied().find(|f| *f as u64 == subject) else {
                    return false;
                };
                d.pending.remove(&f);
                if key == "retain" {
                    d.retained.insert(f);
                } else {
                    self.add_standing(if f == File::Ward { PANORAMA } else { CAISSON }, 2);
                }
            }
            "policy" | "employer" => {
                d.cover = Some((
                    if key == "policy" { PAX } else { SENATE },
                    day.saturating_add(7),
                ))
            }
            "privacy" => d.sealed_until = d.cover.map(|(_, until)| until),
            "observe" => {
                let Some(h) = self.captives.iter().find(|h| u64::from(h.id.0) == subject) else {
                    return false;
                };
                d.watched.push(h.kind);
                self.pressure.clear_spread(h.district, 10);
            }
            _ => return false,
        }
        true
    }
    pub(super) fn policy_brief(&mut self, p: &mut MissionPlan) {
        if self.charter.deployed == Some(Operation::Case(File::Warrant)) {
            self.charter.cases.retained.pop_first();
            self.add_standing(PAX, -5);
            p.context.stance = Stance::Uninvited;
            return;
        }
        if let Some((owner, until)) = self.charter.cases.cover
            && self.day() < until
            && !p.is_scripted()
            && (owner == SENATE || p.district == Building::Pax.district())
        {
            p.aid.officers = true;
            if owner == SENATE
                && !self
                    .charter
                    .cases
                    .sealed_until
                    .is_some_and(|day| day > self.day())
            {
                p.heat = p.heat.saturating_add(2);
            }
        }
    }
    pub(super) fn close_file(
        &mut self,
        f: File,
        p: MissionPlan,
        r: &MissionReport,
        policy: Disclosure,
    ) {
        if r.outcome != Some(Outcome::SquadWon) {
            return;
        }
        self.charter.cases.closed.insert(f);
        match f {
            File::Ward => {
                self.charter.cases.pending.insert(f);
            }
            File::Tram => {
                if r.evacuated >= 3 && r.press_witnesses == 0 {
                    self.add_standing(SENATE, 2);
                }
                if r.evacuated >= 4 {
                    self.add_standing(CAISSON, 2);
                }
            }
            File::Ledger if policy == Disclosure::Suppress => self.add_standing(SENATE, 2),
            File::Ledger => {
                self.charter.cases.pending.insert(f);
            }
            File::Warrant => {
                let id = CaptiveId(self.next_captive);
                self.next_captive = self.next_captive.saturating_add(1);
                self.captives.push(Held {
                    id,
                    kind: crate::battle::UnitKind::Standard,
                    large: false,
                    owner: Some(PAX),
                    crew: None,
                    host: PAX,
                    district: p.district,
                    sample: false,
                    day: self.day(),
                    talked: false,
                });
                self.charter.cases.venn = Some(id);
            }
        }
    }
}
