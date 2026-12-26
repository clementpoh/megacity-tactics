//! Personal connections and the service record (ADR 0048). The contact is a
//! campaign identity. STAFF is only their civilian number during this rescue.
mod recognition;
use super::*;
use crate::{
    battle::{Outcome, withdrawal::Fate},
    results::Assistance,
    sites::{Area, Wing},
    soldiers::{Knack, Service, SoldierId},
};
pub use recognition::*;

/// The agent's permanent ID and the connection identify a contact across cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    InspectionCrew,
    Reference,
    Friend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub connection: Connection,
    pub occupation: &'static str,
    pub agent: SoldierId,
    pub relationship: &'static str,
    pub workplace: Building,
    pub given: &'static str,
    pub surname: &'static str,
}

impl Contact {
    pub fn name(self) -> String {
        format!("{} {}", self.given, self.surname)
    }

    fn section(self) -> Option<Location> {
        self.workplace.locations().find(|l| {
            l.wing() == Wing::Front
                && (self.workplace != Building::Caisson || l.area() == Area::Tunnels)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    Rescued,
    Unconfirmed,
    HandledLocally,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Helped {
    Colleague(SoldierId),
    Contact(Contact),
}

impl MissionPlan {
    /// Check attribution against the verified deployment before changing any files.
    pub(super) fn valid_assistance(self, report: &MissionReport) -> bool {
        let deployed = |id| report.soldiers.iter().any(|s| s.before().id == id);
        let mut guided = false;
        report
            .assistance
            .iter()
            .enumerate()
            .all(|(i, action)| match *action {
                Assistance::Stabilised { helper, patient } => {
                    helper != patient
                        && deployed(helper)
                        && deployed(patient)
                        && !report.assistance[..i].contains(action)
                }
                Assistance::EvacuatedStaff { helper } => {
                    let valid = !guided
                        && self.task == Task::Rescue
                        && report.primary_complete()
                        && deployed(helper);
                    guided = true;
                    valid
                }
            })
    }
}

impl Helped {
    pub fn beneficiary(self) -> SoldierId {
        match self {
            Self::Colleague(patient) => patient,
            Self::Contact(contact) => contact.agent,
        }
    }
}

/// The beneficiary of an earlier intervention offers to return the favour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volunteer {
    pub agent: SoldierId,
    pub helped: Helped,
    pub site: Location,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceEvent {
    Joined,
    /// Only in campaigns begun before ADR 0054.
    MissingAtLift,
    Help {
        site: Location,
        helped: Helped,
        earned_trust: bool,
    },
    Mission {
        site: Location,
        task: Task,
        outcome: Outcome,
        service: Service,
        fate: Option<Fate>,
    },
    Recovery {
        site: Location,
        fate: Fate,
    },
    Contact {
        site: Location,
        contact: Contact,
        disposition: Disposition,
        deployed: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServiceEntry {
    pub day: u64,
    /// The person who acted. Shared entries also appear in the beneficiary's file.
    pub agent: SoldierId,
    pub event: ServiceEvent,
}

impl ServiceEntry {
    /// A missing colleague remains an open case until death or recovery.
    /// Legacy reports used a missing return record only for confirmed deaths.
    pub fn is_loss(&self) -> bool {
        match self.event {
            ServiceEvent::Mission {
                fate: Some(Fate::Dead),
                ..
            }
            | ServiceEvent::Recovery {
                fate: Fate::Dead, ..
            } => true,
            ServiceEvent::Mission {
                fate: None,
                service,
                ..
            } => service.after().is_none(),
            _ => false,
        }
    }

    pub fn earned(self) -> impl Iterator<Item = Knack> {
        Knack::ALL.into_iter().filter(move |&k| {
            matches!(self.event, ServiceEvent::Mission { service, .. }
                if !service.before().knacks.has(k) && service.after().is_some_and(|s| s.knacks.has(k)))
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Introduction {
    Inspector,
    #[default]
    AwaitingHire,
    Waiting(SoldierId),
    Offered,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Casebook {
    introduction: Introduction,
    entries: Vec<ServiceEntry>,
}

impl Casebook {
    pub(super) fn new(roster: &Roster) -> Self {
        let mut book = Self {
            introduction: Introduction::AwaitingHire,
            entries: Vec::new(),
        };
        for m in roster.members() {
            book.join(m.soldier.id, 1, false);
        }
        book
    }

    pub(super) fn lift_case(&mut self, party: Party) {
        if party == Party::Six {
            self.join(crate::soldiers::TOMAS, 1, false);
            self.entries.push(ServiceEntry {
                day: 1,
                agent: crate::soldiers::TOMAS,
                event: ServiceEvent::MissingAtLift,
            });
        }
        self.introduction = Introduction::Inspector;
    }

    pub(super) fn lost_at_lift(&self) -> bool {
        self.entries
            .iter()
            .any(|e| e.event == ServiceEvent::MissingAtLift)
    }

    pub(super) fn join(&mut self, agent: SoldierId, day: u64, introduce: bool) {
        self.entries.push(ServiceEntry {
            day,
            agent,
            event: ServiceEvent::Joined,
        });
        if introduce && self.introduction == Introduction::AwaitingHire {
            self.introduction = Introduction::Waiting(agent);
        }
    }

    pub(super) fn finish(
        &mut self,
        day: u64,
        plan: MissionPlan,
        report: &MissionReport,
        outcome: Outcome,
        roster: &Roster,
    ) {
        for (i, &service) in report.soldiers.iter().enumerate() {
            self.entries.push(ServiceEntry {
                day,
                agent: service.before().id,
                event: ServiceEvent::Mission {
                    site: plan.location,
                    task: plan.task,
                    outcome,
                    service,
                    fate: report
                        .field
                        .as_ref()
                        .and_then(|f| f.agents.get(i))
                        .map(|&(_, f)| f),
                },
            });
        }
        if let Some((agent, fate)) = report.field.as_ref().and_then(|f| f.survivor) {
            self.entries.push(ServiceEntry {
                day,
                agent,
                event: ServiceEvent::Recovery {
                    site: plan.location,
                    fate,
                },
            });
        }
        if let Some(contact) = plan.contact {
            let disposition = if report.primary_complete() {
                Disposition::Rescued
            } else {
                Disposition::Unconfirmed
            };
            let deployed = report
                .soldiers
                .iter()
                .any(|s| s.before().id == contact.agent);
            self.contact_event(day, contact, plan.location, disposition, deployed);
        }
        // Resolve against the settled roster. A helper may have died after
        // intervening, or a contact's friend may have stayed at headquarters.
        let retained = |id| roster.members().iter().any(|m| m.soldier.id == id);
        for &action in &report.assistance {
            let (agent, helped) = match action {
                Assistance::Stabilised { helper, patient } => (helper, Helped::Colleague(patient)),
                Assistance::EvacuatedStaff { helper } => {
                    let Some(contact) = plan.contact else {
                        continue;
                    };
                    (helper, Helped::Contact(contact))
                }
            };
            let other = helped.beneficiary();
            self.entries.push(ServiceEntry {
                day,
                agent,
                event: ServiceEvent::Help {
                    site: plan.location,
                    helped,
                    earned_trust: agent != other && retained(agent) && retained(other),
                },
            });
        }
    }

    pub(super) fn contact_event(
        &mut self,
        day: u64,
        contact: Contact,
        site: Location,
        disposition: Disposition,
        deployed: bool,
    ) {
        self.entries.push(ServiceEntry {
            day,
            agent: contact.agent,
            event: ServiceEvent::Contact {
                site,
                contact,
                disposition,
                deployed,
            },
        });
    }
}

impl Campaign {
    pub fn history(&self, agent: SoldierId) -> impl DoubleEndedIterator<Item = ServiceEntry> + '_ {
        self.service_entries().filter(move |e| {
            e.agent == agent
                || matches!(e.event,
                ServiceEvent::Help { helped, .. } if helped.beneficiary() == agent)
        })
    }

    /// Entries in filing order, including hires and losses on the same day.
    pub fn service_entries(&self) -> impl DoubleEndedIterator<Item = ServiceEntry> + '_ {
        self.casebook.entries.iter().copied()
    }

    pub fn memorial(&self) -> impl DoubleEndedIterator<Item = ServiceEntry> + '_ {
        self.service_entries().rev().filter(ServiceEntry::is_loss)
    }

    /// Show a single optional offer on a personal call. The most recent case
    /// wins, then the lowest permanent service ID. This never changes dispatch.
    pub fn volunteer(&self, contact: Contact) -> Option<Volunteer> {
        let members = self.roster.members();
        if !members.iter().any(|m| m.soldier.id == contact.agent) {
            return None;
        }
        self.casebook
            .entries
            .iter()
            .filter_map(|entry| {
                let ServiceEvent::Help {
                    site,
                    helped,
                    earned_trust: true,
                } = entry.event
                else {
                    return None;
                };
                let agent = helped.beneficiary();
                if entry.agent != contact.agent
                    || !members
                        .iter()
                        .any(|m| m.soldier.id == agent && m.ready_day <= self.day())
                {
                    return None;
                }
                Some((
                    entry.day,
                    Volunteer {
                        agent,
                        helped,
                        site,
                    },
                ))
            })
            .max_by_key(|(day, offer)| (*day, std::cmp::Reverse(offer.agent.0)))
            .map(|(_, offer)| offer)
    }

    pub fn reference(&self, agent: SoldierId) -> Contact {
        self.contact(agent, Connection::Reference)
    }

    pub fn friend(&self, agent: SoldierId) -> Contact {
        self.contact(agent, Connection::Friend)
    }

    fn contact(&self, agent: SoldierId, connection: Connection) -> Contact {
        let bio = self.roster.biography(agent);
        // Independent of the biography draws used by older applications.
        const GIVEN: [&str; 12] = [
            "Sana", "Luca", "May", "Iris", "Elias", "Farah", "Nico", "Kei", "Tala", "Sam", "Milan",
            "Leila",
        ];
        const FRIENDS: [&str; 12] = [
            "Ines", "Theo", "Aya", "Jaya", "Mina", "Sadie", "Omar", "Iman", "Noor", "Leon", "Dara",
            "Nia",
        ];
        const FAMILY: [&str; 12] = [
            "Park", "Das", "Khan", "Ali", "Tan", "Ishida", "Moss", "Yeo", "Neri", "Singh", "Reyes",
            "Chan",
        ];
        let index = agent
            .0
            .saturating_sub(1)
            .wrapping_add(self.city_seed.wrapping_sub(PROTOTYPE_SEED));
        let (workplace, occupation, relationship, names) = match connection {
            Connection::InspectionCrew => {
                return Contact {
                    agent,
                    connection,
                    given: "J.",
                    surname: "Okoro",
                    occupation: "Inspector",
                    workplace: Building::Caisson,
                    relationship: "Inspection colleague",
                };
            }
            Connection::Reference => {
                let job = match bio.contact {
                    "Former supervisor" => "Shift supervisor",
                    "Former trainee" => "Junior staff member",
                    _ => bio.career.occupation,
                };
                (bio.career.employer, job, bio.contact, GIVEN)
            }
            Connection::Friend => {
                let jobs = [
                    (Building::Market, "Produce merchant"),
                    (Building::Senate, "Records clerk"),
                    (Building::Skyward, "Steward"),
                    (Building::Reserve, "Accountant"),
                ];
                let (site, job) = jobs[(index % jobs.len() as u64) as usize];
                (site, job, "Childhood friend", FRIENDS)
            }
        };
        let surname = index.wrapping_add(index / names.len() as u64).wrapping_add(
            if connection == Connection::Friend {
                6
            } else {
                0
            },
        );
        Contact {
            agent,
            connection,
            occupation,
            relationship,
            workplace,
            given: names[(index % names.len() as u64) as usize],
            surname: FAMILY[(surname % FAMILY.len() as u64) as usize],
        }
    }

    /// The introductory call uses a normal incident slot, never evicting a
    /// live case or opening a closed district. Subsequent ties arise organically.
    pub(super) fn introduction(&mut self, free: &[DistrictId]) -> Option<(Contact, Location)> {
        if self.casebook.introduction == Introduction::Inspector {
            let contact = self.contact(crate::soldiers::TOMAS, Connection::InspectionCrew);
            let site = contact.section()?;
            if free.contains(&site.building().district()) {
                self.casebook.introduction = Introduction::AwaitingHire;
                return Some((contact, site));
            }
            return None;
        }
        let Introduction::Waiting(id) = self.casebook.introduction else {
            return None;
        };
        if !self.roster.members().iter().any(|m| m.soldier.id == id) {
            self.casebook.introduction = Introduction::AwaitingHire;
            return None;
        }
        let contact = self.reference(id);
        let section = contact.section()?;
        if !free.contains(&contact.workplace.district()) {
            return None;
        }
        self.casebook.introduction = Introduction::Offered;
        Some((contact, section))
    }

    pub(super) fn matching_contact(&self, task: Task, location: Location) -> Option<Contact> {
        if task != Task::Rescue || self.casebook.introduction != Introduction::Offered {
            return None;
        }
        self.roster
            .members()
            .iter()
            .flat_map(|m| [self.reference(m.soldier.id), self.friend(m.soldier.id)])
            .find(|person| {
                person.workplace == location.building()
                    && !self
                        .history(person.agent)
                        .any(|e| matches!(e.event, ServiceEvent::Contact { contact, .. } if contact == *person))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        battle::Command,
        replay::{self, apply},
        results::mission_report,
        soldiers::Service,
        turn::UnitId,
    };

    #[test]
    fn a_later_call_prioritises_the_latest_help_then_the_lowest_service_id() {
        let (mut c, _) = Campaign::prototype();
        let mara = SoldierId(1);
        let contact = c.friend(mara);
        let site = contact.section().unwrap();
        let help = |day, id| ServiceEntry {
            day,
            agent: mara,
            event: ServiceEvent::Help {
                site,
                helped: Helped::Colleague(SoldierId(id)),
                earned_trust: true,
            },
        };
        c.casebook.entries.push(help(1, 2));
        c.wait().unwrap();
        c.casebook.entries.extend([help(2, 3), help(2, 4)]);
        assert_eq!(c.volunteer(contact).unwrap().agent, SoldierId(3));
    }

    #[test]
    fn ribbons_count_distinct_patients_and_returns_once_including_failed_cases() {
        let (mut c, _) = Campaign::prototype();
        let mara = SoldierId(1);
        let mut expected = Vec::new();
        for deployment in 1..=11 {
            while c.incidents.is_empty() {
                c.wait().unwrap();
            }
            let district = *c.incidents.keys().next().unwrap();
            let plan = c.launch(district).unwrap();
            let lead = plan
                .lineup
                .unwrap()
                .members()
                .find(|s| s.id == mara)
                .unwrap();
            assert_eq!(
                lead.knacks.uncanny_cap(),
                if deployment > VETERAN_RETURNS { 2 } else { 1 }
            );
            if deployment > VETERAN_RETURNS {
                let mut legacy = plan;
                legacy.lineup = plan.lineup.map(|l| l.pre_veterans().unwrap());
                let old = legacy.start();
                let agent = old.battle().unwrap().unit(UnitId(1)).unwrap();
                assert_eq!(agent.soldier().unwrap().knacks.uncanny_cap(), 1);
            }
            if deployment == 10 {
                // Going missing on the tenth dispatch preserves the two
                // previous citations but does not count as a tenth return.
                let mut missing = c.clone();
                let mut state = missing.start_operation(plan);
                apply(
                    &mut state,
                    &replay::Command::Battle(Command::Abandon { unit: UnitId(1) }),
                )
                .unwrap();
                missing
                    .debrief(&mission_report(&state, plan.context))
                    .unwrap();
                assert!(missing.roster().missing().iter().any(|(s, _)| s.id == mara));
                assert_eq!(missing.commendations(mara), expected);
            }
            let mut report = mission_report(&plan.start(), plan.context);
            report.soldiers = plan
                .lineup
                .unwrap()
                .members()
                .map(|s| Service::returned(s, 0, false))
                .collect();
            report.outcome = Some(if deployment == 10 {
                Outcome::EnemyWon
            } else {
                Outcome::SquadWon
            });
            if let Some(&id) = [2, 2, 3, 4, 4].get(deployment - 1) {
                report.assistance.push(Assistance::Stabilised {
                    helper: mara,
                    patient: SoldierId(id),
                });
            }
            assert_eq!(c.commendations(mara), expected);
            let distinction = match deployment {
                1 => Some(Distinction::Lifesaver(Helped::Colleague(SoldierId(2)))),
                4 => Some(Distinction::FirstResponder),
                10 => Some(Distinction::Veteran),
                _ => None,
            };
            if let Some(distinction) = distinction {
                expected.push(Commendation {
                    distinction,
                    day: c.day(),
                    site: plan.location,
                });
            }
            c.debrief(&report).unwrap();
            let filed = c.roster().members()[0].soldier.knacks;
            assert_eq!(
                filed.uncanny_cap(),
                if deployment >= VETERAN_RETURNS { 2 } else { 1 }
            );
            assert_eq!(filed.uncanny(), 0);
            assert_eq!(c.commendations(mara), expected);
            assert_eq!(
                c.commendations(SoldierId(2)).len(),
                usize::from(deployment >= 10)
            );
        }
    }

    #[test]
    fn the_report_can_earn_trust_at_headquarters_but_never_self_trust() {
        let (mut city, _) = Campaign::prototype();
        let rin = city.recruit().unwrap().id;
        let mara = SoldierId(1);
        city.wait().unwrap();
        for helper in [mara, rin] {
            let mut c = city.clone();
            let plan = c
                .launch_with_squad(Building::Caisson.district(), &[helper])
                .unwrap();
            let mut report = mission_report(&plan.start(), plan.context);
            let agent = plan.lineup.unwrap().at(UnitId(1)).unwrap();
            report.soldiers = vec![Service::returned(agent, 0, false)];
            report.outcome = Some(Outcome::SquadWon);
            report.assistance = vec![Assistance::EvacuatedStaff { helper }];
            c.debrief(&report).unwrap();
            assert_eq!(
                c.commendations(helper)[0].distinction,
                Distinction::Lifesaver(Helped::Contact(c.reference(rin)))
            );
            if helper != rin {
                assert!(c.commendations(rin).is_empty());
            }
            let event = c.history(rin).next_back().unwrap();
            assert_eq!(event.agent, helper);
            assert_eq!(
                event.event,
                ServiceEvent::Help {
                    site: plan.location,
                    helped: Helped::Contact(c.reference(rin)),
                    earned_trust: helper != rin,
                }
            );
            assert_eq!(
                c.volunteer(c.friend(helper)).map(|v| v.agent),
                (helper != rin).then_some(rin)
            );
            assert_eq!(
                c.history(rin)
                    .filter(|e| matches!(e.event, ServiceEvent::Mission { .. }))
                    .count(),
                usize::from(helper == rin)
            );
        }
    }

    #[test]
    fn chosen_squad_rejects_invalid_or_recovering_agents_without_taking_the_case() {
        let (mut c, _) = Campaign::prototype();
        let hire = c.recruit().unwrap();
        let lead = c.roster().members()[0].soldier;
        c.roster
            .settle(&[Service::returned(lead, 0, true)], 1, DistrictId(0), None);
        let district = *c.incidents.keys().next().unwrap();
        let before = c.clone();
        for ids in [
            vec![],
            vec![1],
            vec![2, 2],
            vec![6],
            vec![2, 3, 4, 5, 1],
            vec![0],
        ] {
            let squad = ids.into_iter().map(SoldierId).collect::<Vec<_>>();
            assert_eq!(
                c.launch_with_squad(district, &squad),
                Err(CityError::WrongSquad)
            );
            assert_eq!(c, before);
        }
        let plan = c
            .launch_with_squad(district, &[hire.id, SoldierId(2)])
            .unwrap();
        assert_eq!(plan.lineup.unwrap().at(UnitId(1)), Some(hire));
        assert_eq!(plan.lineup.unwrap().members().count(), 2);
    }

    #[test]
    fn a_reference_waits_for_a_free_ward_and_local_handling_is_not_a_rescue() {
        let (mut c, _) = Campaign::prototype();
        let rin = c.recruit().unwrap();
        let ward = Building::Caisson.district();
        c.closed.insert(ward, 2);
        c.wait().unwrap();
        assert!(c.incident(ward).is_none());
        c.wait().unwrap();
        let incident = c.incident(ward).unwrap();
        assert_eq!(incident.contact, Some(c.reference(rin.id)));
        assert_eq!(incident.location.area(), Area::Tunnels);
        assert_eq!(incident.task, Task::Rescue);
        for _ in 0..INCIDENT_DAYS {
            c.wait().unwrap();
        }
        assert!(matches!(
            c.history(rin.id).next_back().unwrap().event,
            ServiceEvent::Contact {
                disposition: Disposition::HandledLocally,
                deployed: false,
                ..
            }
        ));
        // Ivo is also a former Caisson technician. His reference is a different person.
        assert_eq!(
            c.matching_contact(Task::Rescue, incident.location),
            Some(c.reference(SoldierId(2)))
        );
        let friend = c.friend(rin.id);
        assert_ne!(friend.name(), c.reference(rin.id).name());
        assert_eq!(
            c.matching_contact(Task::Investigation, friend.section().unwrap()),
            None
        );
        assert_eq!(friend.name(), "Mina Reyes");
        let first = c.friend(SoldierId(1));
        assert_eq!(
            c.matching_contact(Task::Rescue, friend.section().unwrap()),
            Some(first)
        );
        c.casebook.contact_event(
            c.day(),
            first,
            first.section().unwrap(),
            Disposition::Rescued,
            false,
        );
        assert_eq!(
            c.matching_contact(Task::Rescue, friend.section().unwrap()),
            Some(friend)
        );
    }

    #[test]
    fn an_absent_agent_gets_the_contact_outcome_without_mission_credit() {
        let (mut c, _) = Campaign::prototype();
        let rin = c.recruit().unwrap();
        c.wait().unwrap();
        let plan = c
            .launch_with_squad(Building::Caisson.district(), &[1, 2, 3, 4].map(SoldierId))
            .unwrap();
        let mut state = plan.start();
        for _ in 0..180 {
            let b = state.battle().unwrap();
            if b.outcome().is_some() {
                break;
            }
            let unit = b.active().unwrap();
            if b.unit(unit).unwrap().side() == crate::battle::Side::Squad {
                apply(
                    &mut state,
                    &replay::Command::Battle(Command::Ignite { unit }),
                )
                .unwrap();
            }
            apply(&mut state, &replay::Command::Battle(Command::EndTurn)).unwrap();
        }
        let report = mission_report(&state, plan.context);
        assert_eq!(report.outcome, Some(Outcome::EnemyWon));
        c.debrief(&report).unwrap();
        assert_eq!(c.debrief(&report), Err(CityError::NoMission));
        assert_eq!(c.history(rin.id).count(), 2);
        assert!(matches!(
            c.history(rin.id).next_back().unwrap().event,
            ServiceEvent::Contact {
                disposition: Disposition::Unconfirmed,
                deployed: false,
                ..
            }
        ));
        assert!(
            matches!(c.history(SoldierId(1)).next_back().unwrap().event,ServiceEvent::Mission{service,..} if service.after().is_none())
        );
    }

    #[test]
    fn other_applicants_use_their_own_workplace_and_earlier_hires_preserve_the_schedule() {
        let (mut old, _) = Campaign::prototype();
        let mut control = old.clone();
        old.recruit_legacy().unwrap();
        for _ in 0..5 {
            assert_eq!(old.wait(), control.wait());
            assert_eq!(old.incidents, control.incidents);
        }
        for seed in 1..=32 {
            let (mut c, _) = Campaign::new(prototype_districts(), seed);
            let agent = c.recruit().unwrap();
            let person = c.reference(agent.id);
            assert_eq!(
                c.roster().biography(agent.id).career.employer,
                person.workplace
            );
            for _ in 0..INCIDENT_DAYS {
                c.wait().unwrap();
            }
            let case = c.incident(person.workplace.district()).unwrap();
            assert_eq!(case.contact, Some(person));
            assert_eq!(case.location.building(), person.workplace);
            assert_eq!(case.task, Task::Rescue);
        }
    }
}
