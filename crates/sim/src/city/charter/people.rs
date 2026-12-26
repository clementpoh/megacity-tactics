//! Exposure and duty follow the badge, including a secondment to the field.
use super::*;
use crate::staff::{Employee, Profession};
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Careers {
    files: BTreeMap<SoldierId, File>,
    field: BTreeMap<SoldierId, Employee>,
    qualified: BTreeMap<SoldierId, Soldier>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct File {
    stress: u8,
    exposure: u8,
    screened: bool,
    last: u64,
    treatment: Option<u64>,
    teacher: Option<SoldierId>,
    course: Option<u64>,
    courses: u8,
}
impl File {
    fn hold(&self) -> bool {
        self.screened || self.treatment.is_some()
    }
    fn duty(&self) -> String {
        if let Some(day) = self.treatment {
            return format!("Rehabilitation until day {day}");
        }
        if self.screened {
            return "Active link · isolated".into();
        }
        if let Some(day) = self.course {
            return format!("Training until day {day}");
        }
        format!(
            "Stress {} · exposure {} · courses {}{}",
            self.stress,
            self.exposure,
            self.courses,
            self.teacher
                .map(|id| format!(" · taught by {}", id.given_name()))
                .unwrap_or_default()
        )
    }
}
impl Campaign {
    pub(in crate::city) fn on_medical_hold(&self, id: SoldierId) -> bool {
        self.charter.people.files.get(&id).is_some_and(File::hold)
    }
    pub(in crate::city) fn on_secondment(&self, id: SoldierId) -> bool {
        self.charter.people.field.contains_key(&id)
    }
    fn teacher(&self, student: SoldierId) -> Option<SoldierId> {
        self.roster
            .ready(self.day())
            .filter(|s| s.id != student && (s.knacks.veteran || s.aim >= 4))
            .max_by_key(|s| s.aim)
            .map(|s| s.id)
    }
    pub(super) fn career_orders(&self) -> Vec<Offer> {
        let mut a = Vec::new();
        if let Some(s) = self.roster.candidate(self.day()) {
            a.push(
                Offer::new(
                    "refer",
                    format!("Refer {}", s.id.given_name()),
                    "Hire with four extra aim and two toughness.",
                )
                .for_id(s.id.0)
                .costs(65),
            );
        }
        for id in self
            .roster
            .members()
            .iter()
            .map(|m| m.soldier.id)
            .chain(self.staff().iter().map(|e| e.id))
        {
            let file = self
                .charter
                .people
                .files
                .get(&id)
                .cloned()
                .unwrap_or_default();
            let name = id.given_name();
            let note = file.duty();
            if file.screened {
                a.push(
                    Offer::new(
                        "treat",
                        format!("Reclaim {name}"),
                        "Two days in care. Keeps service, equipment and skills.",
                    )
                    .for_id(id.0)
                    .costs(15),
                );
                continue;
            }
            if file.treatment.is_some() || file.course.is_some() {
                a.push(Offer::new("busy", name, note).needs(false, "Off duty"));
                continue;
            }
            if file.exposure > 0 || file.stress > 0 {
                a.push(
                    Offer::new(
                        "screen",
                        format!("Screen {name}"),
                        format!("{note}. Clear stress and low exposure or isolate an active link."),
                    )
                    .for_id(id.0)
                    .costs(4),
                );
            }
            if self.staff().iter().any(|e| e.id == id) {
                a.push(
                    Offer::new(
                        "transfer",
                        format!("Certify {name}"),
                        format!("{note}. Move from payroll to field duty."),
                    )
                    .for_id(id.0)
                    .costs(if self.charter.people.qualified.contains_key(&id) {
                        0
                    } else {
                        30
                    })
                    .needs(
                        self.at_work(id)
                            && self.roster.members().len() < crate::soldiers::ROSTER_LIMIT,
                        "Need a fit employee and a vacancy",
                    ),
                );
            } else {
                let teacher = self.teacher(id);
                let mentor = teacher.map_or_else(
                    || "Academy · 3 days".to_string(),
                    |t| format!("{} · 2 days", t.given_name()),
                );
                let ready = self.roster.ready(self.day()).any(|s| s.id == id);
                a.push(
                    Offer::new(
                        "train",
                        format!("Train {name}"),
                        format!("{note}. {mentor}, +2 aim and +1 toughness."),
                    )
                    .for_id(id.0)
                    .costs(if self.has_study("C5") { 5 } else { 10 })
                    .needs(ready, "Recovering")
                    .needs(file.courses < 3, "Course limit"),
                );
                if self.on_secondment(id) {
                    a.push(
                        Offer::new(
                            "recall",
                            format!("Recall {name}"),
                            "Return to the original HQ post. Equipment goes back to stores.",
                        )
                        .for_id(id.0)
                        .needs(
                            ready && self.staff().len() < self.posts(),
                            "Need a free post and a fit agent",
                        ),
                    );
                }
            }
        }
        a
    }
    pub(super) fn career_order(&mut self, key: &str, id: SoldierId) -> bool {
        let day = self.day();
        match key {
            "refer" => {
                let Some(mut recruit) = self.roster.candidate(day) else {
                    return false;
                };
                recruit.aim = (recruit.aim + 4).min(crate::soldiers::AIM_CAP);
                recruit.toughness = (recruit.toughness + 2).min(crate::soldiers::TOUGHNESS_CAP);
                self.casebook.join(id, day, true);
                self.roster.enlist(recruit, day);
            }
            "transfer" => {
                let Some(e) = self.send_to_field(id) else {
                    return false;
                };
                let soldier = self
                    .charter
                    .people
                    .qualified
                    .remove(&id)
                    .unwrap_or_else(|| Soldier::green(id.0));
                self.charter.people.field.insert(id, e);
                self.roster.transfer_in(soldier, day);
            }
            "recall" => {
                let Some(e) = self.charter.people.field.get(&id).copied() else {
                    return false;
                };
                let Some(s) = self.roster.transfer_out(id) else {
                    return false;
                };
                self.charter.people.field.remove(&id);
                self.charter.people.qualified.insert(id, s);
                self.resume_post(e);
            }
            "screen" => {
                let file = self.charter.people.files.entry(id).or_default();
                file.stress = 0;
                file.screened = file.exposure >= 3;
                if !file.screened {
                    file.exposure = 0;
                } else if let Some(m) = self.roster.member_mut(id) {
                    m.ready_day = m.ready_day.max(day.saturating_add(2));
                }
            }
            "treat" => {
                let file = self.charter.people.files.entry(id).or_default();
                file.screened = false;
                file.treatment = Some(day.saturating_add(2));
            }
            "train" => {
                let teacher = self.teacher(id);
                let finish = day.saturating_add(if teacher.is_some() { 2 } else { 3 });
                let Some(m) = self.roster.member_mut(id) else {
                    return false;
                };
                m.ready_day = finish;
                let file = self.charter.people.files.entry(id).or_default();
                file.course = Some(finish);
                file.teacher = teacher;
            }
            _ => return false,
        }
        true
    }
    pub(in crate::city) fn infirmary_roll(&self) -> Vec<SoldierId> {
        if !self.signed() {
            return vec![];
        }
        self.roster
            .members()
            .iter()
            .filter(|m| {
                m.ready_day > self.day()
                    && self
                        .charter
                        .people
                        .files
                        .get(&m.soldier.id)
                        .is_none_or(|f| f.course.is_none() && !f.hold())
            })
            .take(6)
            .map(|m| m.soldier.id)
            .collect()
    }
    pub(super) fn isolate_returnee(&mut self, id: SoldierId) {
        let f = self.charter.people.files.entry(id).or_default();
        f.exposure = f.exposure.max(3);
        f.screened = true;
    }
    pub(super) fn returned_agents(&mut self, r: &MissionReport) {
        let day = self.day();
        let horror = r.encounters.iter().next().is_some();
        for s in &r.soldiers {
            let Some(agent) = s.after() else {
                continue;
            };
            let file = self.charter.people.files.entry(agent.id).or_default();
            file.last = day;
            file.stress = file.stress.saturating_add(1 + u8::from(s.wounded()));
            let observed = r
                .gear
                .as_ref()
                .is_some_and(|g| g.regarded.contains(&agent.id));
            file.exposure = file
                .exposure
                .saturating_add(u8::from(horror) + u8::from(observed));
            if (file.stress >= 4 || file.exposure >= 3)
                && let Some(m) = self.roster.member_mut(agent.id)
            {
                m.ready_day = m.ready_day.max(day.saturating_add(2));
            }
        }
    }
    pub(super) fn lab_exposure(&mut self) {
        let day = self.day();
        let active: Vec<_> = self
            .staff()
            .iter()
            .filter(|e| e.profession == Profession::Scientist && self.at_work(e.id))
            .map(|e| e.id)
            .collect();
        for id in active {
            let f = self.charter.people.files.entry(id).or_default();
            f.exposure = f.exposure.saturating_add(1);
            f.stress = f.stress.saturating_add(1);
            f.last = day;
        }
    }
    pub(super) fn advance_careers(&mut self) {
        let day = self.day();
        for (&id, f) in &mut self.charter.people.files {
            if f.last.saturating_add(1) < day {
                f.stress = f.stress.saturating_sub(1);
            }
            if f.treatment.is_some_and(|due| due <= day) {
                f.treatment = None;
                f.exposure = 0;
                f.stress = 0;
            }
            if let Some(m) = self.roster.member_mut(id) {
                if f.hold() {
                    m.ready_day = m.ready_day.max(day.saturating_add(1));
                }
                if let Some(due) = f.course {
                    if due <= day {
                        f.courses += 1;
                        f.course = None;
                        m.soldier.aim = m
                            .soldier
                            .aim
                            .saturating_add(2)
                            .min(crate::soldiers::AIM_CAP);
                        m.soldier.toughness = m
                            .soldier
                            .toughness
                            .saturating_add(1)
                            .min(crate::soldiers::TOUGHNESS_CAP);
                    } else {
                        m.ready_day = m.ready_day.max(due);
                    }
                }
            }
        }
    }
}
