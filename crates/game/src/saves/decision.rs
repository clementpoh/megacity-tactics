//! The orders and filings a journal records, and carrying them out again.
use super::{attempt::Attempt, invalid, versions::*};
use crate::city::CityLayer;
use serde::{Deserialize, Serialize};
use sim::{
    boards::{Clue, Thread},
    city::{
        Campaign, CaptiveId, CityError, CityEvent, Fate, Favour, Knowledge, LenderVerdict, Link,
        Payment, StatementId, StatementUse,
    },
    disclosure::{Filing, Route},
    equipment::Item,
    grid::FactionId,
    headquarters::Room,
    heat::DistrictId,
    outposts::Outpost,
    projects::Project,
    results::Disclosure,
    soldiers::SoldierId,
    staff::Profession,
};
use std::io;

// Keep the named route on the filing, never on a live tactical attempt.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Route")]
enum SavedRoute {
    Suppress,
    Pax,
    Panorama,
    Senate,
    Publish,
}

/// What became of a captive. Factions are saved by number.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SavedFate {
    Return,
    Ransom,
    Sell(u8),
    PutDown,
}

impl From<Fate> for SavedFate {
    fn from(fate: Fate) -> Self {
        match fate {
            Fate::Return => Self::Return,
            Fate::Ransom => Self::Ransom,
            Fate::Sell(buyer) => Self::Sell(buyer.0),
            Fate::PutDown => Self::PutDown,
        }
    }
}

impl From<SavedFate> for Fate {
    fn from(fate: SavedFate) -> Self {
        match fate {
            SavedFate::Return => Self::Return,
            SavedFate::Ransom => Self::Ransom,
            SavedFate::Sell(buyer) => Self::Sell(FactionId(buyer)),
            SavedFate::PutDown => Self::PutDown,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(remote = "sim::city::StatementUse", rename_all = "snake_case")]
enum SavedUse {
    Share,
    Silence,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(remote = "sim::city::Payment", rename_all = "snake_case")]
enum SavedPayment {
    Funds,
    Favour,
    Gear,
    Licence,
}

/// An order about the lender.
#[derive(Clone, Copy)]
pub(crate) enum Deal {
    Borrow,
    Repay,
    Settle(LenderVerdict),
}

/// An order about an alliance (ADR 0057).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pact {
    /// Hand over what a faction asked for.
    Grant(FactionId),
    Refuse(FactionId),
    Leave(FactionId),
    Favour(Favour, Option<DistrictId>),
    /// Borrow House Amarant's Vatborn for the case in a ward.
    Vatborn(DistrictId),
}

impl Pact {
    pub fn carry_out(self, c: &mut Campaign) -> Result<Vec<CityEvent>, CityError> {
        match self {
            Self::Grant(faction) => c.grant_request(faction),
            Self::Refuse(faction) => c.refuse_request(faction),
            Self::Leave(faction) => c.leave_alliance(faction),
            Self::Favour(favour, ward) => c.call_favour(favour, ward),
            Self::Vatborn(ward) => c.borrow_vatborn(ward).map(|()| Vec::new()),
        }
    }
}

impl From<Pact> for Decision {
    fn from(pact: Pact) -> Self {
        let answer = |FactionId(faction), answer| Self::Ally { faction, answer };
        match pact {
            Pact::Grant(faction) => answer(faction, Answer::Grant),
            Pact::Refuse(faction) => answer(faction, Answer::Refuse),
            Pact::Leave(faction) => answer(faction, Answer::Leave),
            Pact::Favour(favour, ward) => Self::Favour {
                favour: favour.key().into(),
                ward: ward.map(|d| d.0),
            },
            Pact::Vatborn(ward) => Self::BorrowVatborn(ward.0),
        }
    }
}

impl Decision {
    pub(super) fn pact(&self) -> Option<Pact> {
        match self {
            Self::Ally { faction, answer } => {
                let faction = FactionId(*faction);
                Some(match answer {
                    Answer::Grant => Pact::Grant(faction),
                    Answer::Refuse => Pact::Refuse(faction),
                    Answer::Leave => Pact::Leave(faction),
                })
            }
            Self::Favour { favour, ward } => {
                let favour = Favour::from_key(favour)?;
                Some(Pact::Favour(favour, ward.map(DistrictId)))
            }
            Self::BorrowVatborn(ward) => Some(Pact::Vatborn(DistrictId(*ward))),
            _ => None,
        }
    }
}

/// How a journal keeps a `Pact`.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Answer {
    Grant,
    Refuse,
    Leave,
}

impl Deal {
    pub fn carry_out(self, c: &mut Campaign) -> Result<(), CityError> {
        match self {
            Self::Borrow => c.borrow(),
            Self::Repay => c.repay(),
            Self::Settle(verdict) => c.settle_lender(verdict),
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Borrow => "borrow",
            Self::Repay => "repay",
            Self::Settle(verdict) => verdict.key(),
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        match key {
            "borrow" => Some(Self::Borrow),
            "repay" => Some(Self::Repay),
            _ => LenderVerdict::from_key(key).map(Self::Settle),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) enum Decision {
    Charter {
        key: String,
        subject: u64,
    },
    SuppressLink,
    ScreenPatients,
    AssessExposure,
    StudyHeatOrgan,
    StudyVatborn,
    Captive {
        id: u32,
        fate: SavedFate,
    },
    /// Question a captive, or watch a creature alive.
    Question(u32),
    Statement {
        id: u32,
        #[serde(rename = "use", with = "SavedUse")]
        how: StatementUse,
    },
    Appoint {
        id: u64,
        aid: bool,
        #[serde(default)]
        career_knack: bool,
    },
    Equip {
        id: u64,
        item: String,
    },
    /// One more belt item for the stores, by its key in the first slot, bought before
    /// `MAKERS`.
    Buy(String),
    /// One more item for the stores, by its key.
    Purchase(String),
    /// The same from the Ferrymen, by its key.
    Smuggle(String),
    /// A project's number in the research web, such as "S3".
    Research(String),
    /// A maker's pattern used on licence, by its project's number.
    License(String),
    /// What the Bureau said to a faction's request, or to an ally it leaves (ADR 0057).
    Ally {
        faction: u8,
        answer: Answer,
    },
    /// A favour from an ally, by its key, and the ward it is for.
    Favour {
        favour: String,
        ward: Option<u8>,
    },
    /// House Amarant's Vatborn, for the case in a ward.
    BorrowVatborn(u8),
    /// A professional signed, by file number.
    Employ(u64),
    LetGo(u64),
    /// A leased room, by its code, such as "clinic".
    Lease(String),
    EndLease(String),
    /// Let raiders take what they came for.
    StandAside,
    /// Borrow, repay, or what to do with the proof about the lender.
    Lender(String),
    /// A finding's number, and the faction it went to.
    Share {
        finding: String,
        with: u8,
        #[serde(rename = "for", with = "SavedPayment")]
        payment: Payment,
    },
    /// Muscle grafts for one agent.
    Graft(u64),
    /// Evidence checked against a question on a case board.
    Link {
        clue: String,
        thread: String,
    },
    Recruit(u64),
    SenateAid(u64),
    LegacyWait,
    Wait,
    Restore(String),
    LegacyLab {
        depth: Option<u8>,
    },
    Dig,
    Build {
        depth: u8,
        room: String,
    },
    Debrief(Box<Attempt>),
    Selective(Box<Attempt>),
    Publish(Box<Attempt>),
    Testimony {
        #[serde(with = "SavedRoute")]
        route: Route,
        attempt: Box<Attempt>,
    },
}

impl Decision {
    /// Whether a day passed with it.
    pub(super) fn ends_day(&self) -> bool {
        matches!(
            self,
            Self::LegacyWait
                | Self::Wait
                | Self::Debrief(_)
                | Self::Selective(_)
                | Self::Publish(_)
                | Self::Testimony { .. }
        )
    }

    /// Name the old rule for an order that has since changed its meaning, so the next
    /// save still replays it that way.
    pub(super) fn keep_old_terms(&mut self, version: u8) {
        let laboratory = |name: &str| version < LAB_PRICE && name == Room::Laboratory.name();
        match self {
            Self::Wait if version < 7 => *self = Self::LegacyWait,
            Self::Restore(name) if laboratory(name) => *self = Self::LegacyLab { depth: None },
            Self::Build { depth, room } if laboratory(room) => {
                *self = Self::LegacyLab {
                    depth: Some(*depth),
                };
            }
            _ => {}
        }
    }

    /// Repeat what was decided. `version` is the journal's: an order is refused in a
    /// journal older than the order.
    pub(super) fn carry_out(&mut self, city: &mut CityLayer, version: u8) -> io::Result<()> {
        let c = &mut city.campaign;
        let (done, refusal) = match self {
            Self::SuppressLink => (
                version >= SUPPRESSION && c.suppress_link().is_ok(),
                "invalid suppression therapy",
            ),
            Self::ScreenPatients => (
                version >= 28 && c.screen_patients().is_ok(),
                "invalid diagnostic screening",
            ),
            Self::AssessExposure => (
                version >= 27 && c.assess_exposure().is_ok(),
                "invalid exposure assessment",
            ),
            Self::StudyVatborn => (
                version >= 23 && c.study_vatborn().is_ok(),
                "invalid Vatborn study",
            ),
            Self::StudyHeatOrgan => (
                version >= 10 && c.study_heat_organ().is_ok(),
                "invalid heat organ order",
            ),
            Self::Captive { id, fate } => (
                version >= CAPTIVES && c.settle_captive(CaptiveId(*id), (*fate).into()).is_ok(),
                "invalid choice for a captive",
            ),
            Self::Question(id) => (
                version >= QUESTIONS && c.question(CaptiveId(*id)).is_ok(),
                "invalid question for a captive",
            ),
            Self::Statement { id, how } => (
                version >= QUESTIONS && c.use_statement(StatementId(*id), *how).is_ok(),
                "invalid use of a statement",
            ),
            Self::Share {
                finding,
                with,
                payment,
            } => (
                Knowledge::from_code(finding)
                    .filter(|_| version >= SHARING)
                    .is_some_and(|k| c.share(k, FactionId(*with), *payment).is_ok()),
                "invalid trade of a finding",
            ),
            Self::Appoint {
                id,
                aid,
                career_knack,
            } => {
                if version < 15
                    || (*career_knack && version < VETERANS)
                    || *aid != c.aid_available()
                {
                    return Err(invalid("invalid appointment terms"));
                }
                let hired = if *career_knack {
                    c.recruit()
                } else {
                    c.recruit_before_career_knacks()
                };
                (hired.map(|s| s.id.0) == Ok(*id), "invalid appointment")
            }
            Self::Recruit(id) => (
                version >= 5 && !c.aid_available() && c.recruit_legacy().map(|s| s.id.0) == Ok(*id),
                "invalid recruitment",
            ),
            Self::SenateAid(id) => (
                version >= 7 && c.aid_available() && c.recruit_legacy().map(|s| s.id.0) == Ok(*id),
                "invalid recruitment",
            ),
            Self::Equip { id, item } => {
                let item = Item::from_key(item)
                    .filter(|&item| version >= introduced(item))
                    .ok_or_else(|| invalid("unknown equipment"))?;
                (
                    c.equip(SoldierId(*id), item).is_ok(),
                    "invalid equipment order",
                )
            }
            Self::Buy(item) => {
                let Some(Item::Belt(_, kind)) = Item::from_key(item)
                    .filter(|&item| version >= BELTS && introduced(item) == BELTS)
                else {
                    return Err(invalid("unknown purchase"));
                };
                (c.buy_pre_makers(kind).is_ok(), "invalid purchase")
            }
            Self::Purchase(item) => {
                let item = Item::from_key(item)
                    .filter(|&item| version >= introduced(item).max(MAKERS))
                    .ok_or_else(|| invalid("unknown purchase"))?;
                (c.buy(item).is_ok(), "invalid purchase")
            }
            Self::Smuggle(item) => {
                let since = |item| match sim::makers::market_price(item) {
                    Some(_) => MARKET,
                    None => RESTRICTED,
                };
                let item = Item::from_key(item)
                    .filter(|&item| version >= since(item))
                    .ok_or_else(|| invalid("unknown purchase"))?;
                (c.smuggle(item).is_ok(), "invalid purchase")
            }
            Self::Research(code) => {
                let project = Project::from_code(code)
                    .filter(|&p| version >= proposed(p))
                    .ok_or_else(|| invalid("unknown research project"))?;
                (c.research(project).is_ok(), "invalid research order")
            }
            Self::License(code) => {
                let pattern = Project::from_code(code)
                    .filter(|&p| version >= proposed(p).max(FRIENDS))
                    .ok_or_else(|| invalid("unknown pattern"))?;
                (c.license_pattern(pattern).is_ok(), "invalid licence")
            }
            Self::Employ(id) => {
                let profession = Profession::ALL
                    .into_iter()
                    .find(|&p| c.staff_offer(p).is_some_and(|e| e.id.0 == *id))
                    .filter(|_| version >= BUREAU)
                    .ok_or_else(|| invalid("unknown applicant"))?;
                (c.employ(profession).is_ok(), "invalid employment")
            }
            Self::LetGo(id) => (
                version >= BUREAU && c.let_go(SoldierId(*id)).is_ok(),
                "invalid dismissal",
            ),
            Self::Lease(code) => (c.lease(outpost(code, version)?).is_ok(), "invalid lease"),
            Self::EndLease(code) => (
                c.end_lease(outpost(code, version)?).is_ok(),
                "invalid lease",
            ),
            Self::Lender(key) => (
                Deal::from_key(key)
                    .filter(|_| version >= LENDER)
                    .is_some_and(|deal| deal.carry_out(c).is_ok()),
                "invalid business with the lender",
            ),
            Self::Ally { .. } | Self::Favour { .. } | Self::BorrowVatborn(_) => {
                let since = match self {
                    Self::BorrowVatborn(_) => LAST_SECRETS,
                    _ => ALLIANCES,
                };
                (
                    self.pact()
                        .filter(|_| version >= since)
                        .is_some_and(|pact| city.agree(pact).is_ok()),
                    "invalid business with a faction",
                )
            }
            Self::StandAside => {
                let taken = c.stand_aside();
                city.report(taken.map_err(|_| invalid("no raid to stand aside for"))?);
                return Ok(());
            }
            Self::Graft(id) => {
                if version < GRAFTS {
                    return Err(invalid("unknown operation"));
                }
                (c.graft(SoldierId(*id)).is_ok(), "invalid operation")
            }
            Self::Charter { key, subject } => (
                version >= CHARTER && c.charter_order(key, *subject).is_ok(),
                "invalid charter order",
            ),
            Self::Link { clue, thread } => {
                let link = Clue::from_code(clue)
                    .zip(Thread::from_code(thread))
                    .filter(|_| version >= BOARDS)
                    .map(|(clue, thread)| Link { clue, thread })
                    .ok_or_else(|| invalid("unknown case board link"))?;
                (c.test_link(link).is_ok(), "invalid case board link")
            }
            Self::LegacyWait => {
                city.news = c.wait_legacy().map_err(|_| invalid("invalid old wait"))?;
                return Ok(());
            }
            Self::Wait => {
                let news = c.wait();
                city.report(news.map_err(|_| invalid("invalid wait"))?);
                return Ok(());
            }
            Self::LegacyLab { depth } => {
                if depth.is_some() {
                    can_dig(version)?;
                }
                (
                    c.replay_legacy_lab(*depth).is_ok(),
                    "invalid laboratory work order",
                )
            }
            Self::Restore(name) => (c.restore(room(name)?).is_ok(), "invalid work order"),
            Self::Dig => {
                can_dig(version)?;
                (c.dig().is_ok(), "invalid work order")
            }
            Self::Build { depth, room: name } => {
                can_dig(version)?;
                (c.build(*depth, room(name)?).is_ok(), "invalid work order")
            }
            Self::Testimony { route, attempt } => {
                if version < 26 {
                    return Err(invalid("testimony requires journal 26"));
                }
                return attempt.file(Filing::Testimony(*route), city, version);
            }
            Self::Debrief(a) => return a.file(Disclosure::Suppress.into(), city, version),
            Self::Selective(a) => return a.file(Disclosure::Selective.into(), city, version),
            Self::Publish(a) => return a.file(Disclosure::Publish.into(), city, version),
        };
        if done { Ok(()) } else { Err(invalid(refusal)) }
    }
}

fn outpost(code: &str, version: u8) -> io::Result<Outpost> {
    Outpost::from_code(code)
        .filter(|_| version >= BUREAU)
        .ok_or_else(|| invalid("unknown outpost"))
}

fn room(name: &str) -> io::Result<Room> {
    Room::ALL
        .into_iter()
        .find(|r| r.name() == name)
        .ok_or_else(|| invalid("unknown room"))
}

fn can_dig(version: u8) -> io::Result<()> {
    if version < DIGGING {
        return Err(invalid("digging requires journal 31"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_deal_with_the_lender_has_its_own_name_in_a_journal() {
        let verdicts = LenderVerdict::ALL.map(Deal::Settle);
        let deals = [Deal::Borrow, Deal::Repay].into_iter().chain(verdicts);
        let mut names = std::collections::BTreeSet::new();
        for deal in deals {
            assert!(names.insert(deal.key()));
            assert_eq!(Deal::from_key(deal.key()).map(Deal::key), Some(deal.key()));
        }
    }
}
