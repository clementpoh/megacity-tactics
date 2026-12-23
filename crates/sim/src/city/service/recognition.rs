//! ADR 0048. Commendations are a view of filed service, never another reward
//! to settle or a second copy of the history in the campaign journal.
use super::{Campaign, Helped, Location, ServiceEntry, ServiceEvent, SoldierId};

pub const FIRST_RESPONDER_PATIENTS: usize = 3;
pub const VETERAN_RETURNS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distinction {
    FirstResponder,
    Lifesaver(Helped),
    Veteran,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commendation {
    pub distinction: Distinction,
    pub day: u64,
    pub site: Location,
}

impl Campaign {
    /// First qualifying case for each distinction, in filing order. Shared
    /// entries are visible to both people but only credit the person who acted.
    pub fn commendations(&self, agent: SoldierId) -> Vec<Commendation> {
        let mut awards = Vec::new();
        let mut patients = Vec::new();
        let mut returns = 0;
        let mut lifesaver = false;
        let entries = &self.casebook.entries;
        for (i, entry) in entries.iter().enumerate().filter(|(_, e)| e.agent == agent) {
            let mut award = |distinction, site| {
                awards.push(Commendation {
                    distinction,
                    day: entry.day,
                    site,
                })
            };
            match entry.event {
                ServiceEvent::Mission { site, service, .. } if service.after().is_some() => {
                    returns += 1;
                    if returns == VETERAN_RETURNS {
                        award(Distinction::Veteran, site);
                    }
                }
                ServiceEvent::Help { site, helped, .. } => {
                    if let Helped::Colleague(patient) = helped {
                        if patients.len() < FIRST_RESPONDER_PATIENTS && !patients.contains(&patient)
                        {
                            patients.push(patient);
                            if patients.len() == FIRST_RESPONDER_PATIENTS {
                                award(Distinction::FirstResponder, site);
                            }
                        }
                        if lifesaver || !returned(&entries[..i], entry.day, site, patient) {
                            continue;
                        }
                    }
                    // Contact help already requires a direct order and a confirmed exit.
                    if !lifesaver {
                        award(Distinction::Lifesaver(helped), site);
                        lifesaver = true;
                    }
                }
                _ => {}
            }
        }
        awards
    }
}

// The casebook files outcomes before assistance. Only the original case
// counts, even if a missing patient returns on a later recovery mission.
fn returned(entries: &[ServiceEntry], day: u64, site: Location, patient: SoldierId) -> bool {
    entries.iter().rev().take_while(|e| e.day == day).any(|e| {
        e.agent == patient
            && matches!(
                e.event,
                ServiceEvent::Mission { site: location, service, .. }
                    if location == site && service.after().is_some()
            )
    })
}
