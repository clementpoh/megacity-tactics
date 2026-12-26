//! ADR 0048. The v1 tables and draw order are part of the campaign journal.
//! A service number identifies a person within a campaign, even off the roster.
use super::{Knack, Soldier, SoldierId};
use crate::{
    replay::Rng,
    sites::{Area, Building},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Career {
    pub occupation: &'static str,
    pub employer: Building,
    pub training: &'static str,
    pub recollection: &'static str,
    pub motive: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Biography {
    pub surname: &'static str,
    pub age: u8,
    residence: usize,
    pub household: &'static str,
    pub interest: &'static str,
    pub career: Career,
    pub years: u8,
    pub contact: &'static str,
    pub temperament: &'static str,
    pub values: [&'static str; 2],
    pub flaw: Option<&'static str>,
    pub strength: u8,
    pub resolve: u8,
}

// Each piece of testimony belongs to a specific job. It predates Bureau service.
const CAREERS: [Career; 6] = [
    Career {
        occupation: "Lift technician",
        employer: Building::Caisson,
        training: "Mechanical apprenticeship",
        recollection: "I used to ride the last lift down. You could hear a bad bearing when the shift was over.",
        motive: "I want to get people out of the lower levels when the lifts stop.",
    },
    Career {
        occupation: "Ward orderly",
        employer: Building::Amarant,
        training: "Clinical placement",
        recollection: "We moved a whole ward one morning. The last thing we packed was a child's paper aquarium.",
        motive: "I want a say in where the patients go next.",
    },
    Career {
        occupation: "Emergency dispatcher",
        employer: Building::Pax,
        training: "Dispatch traineeship",
        recollection: "A caller once kept a platform clear for twelve minutes on my instructions.",
        motive: "I'd like to be there when the doors open.",
    },
    Career {
        occupation: "Sound archivist",
        employer: Building::Panorama,
        training: "Broadcast apprenticeship",
        recollection: "I found a second distress call underneath a recording of the Founding Day choir.",
        motive: "I want to find out who answered it.",
    },
    Career {
        occupation: "Water inspector",
        employer: Building::Palace,
        training: "Water quality diploma",
        recollection: "The market porters knew about the leak three days before it reached my desk.",
        motive: "I want to work somewhere that takes a porter's word seriously.",
    },
    Career {
        occupation: "Substation operator",
        employer: Building::Wellspring,
        training: "Electrical apprenticeship",
        recollection: "When we lost power, the neighbours lit the stairwell with festival lanterns.",
        motive: "I want to help the next block prepare.",
    },
];

const HOUSEHOLDS: [&str; 6] = [
    "Lives with a spouse and two children.",
    "Shares a flat with a younger sister.",
    "Lives alone above a courtyard garden.",
    "Has dinner with both parents every Friday.",
    "Shares a flat with two childhood friends.",
    "Lives with a grandfather who teaches music.",
];
const INTERESTS: [&str; 8] = [
    "Repairs miniature trams on weekends.",
    "Runs the neighbourhood seed swap.",
    "Collects transit maps with printing errors.",
    "Sings bass in the market choir.",
    "Makes paper lanterns for each new baby in the building.",
    "Keeps the scorebook for a children's cricket club.",
    "Draws the same skyline every year on Founding Day.",
    "Bakes bread for the night shift.",
];
const CONTACTS: [&str; 4] = [
    "Former supervisor",
    "Shift partner",
    "Mentor",
    "Former trainee",
];
const TEMPERAMENTS: [&str; 5] = [
    "Patient",
    "Outspoken",
    "Reserved",
    "Inquisitive",
    "Cheerful",
];
const VALUES: [&str; 6] = [
    "duty",
    "fairness",
    "loyalty",
    "candour",
    "independence",
    "kindness",
];
const FLAWS: [Option<&str>; 5] = [
    None,
    None,
    Some("Takes criticism personally."),
    Some("Rarely asks for help."),
    Some("Holds a grudge."),
];

impl Biography {
    pub fn home(self) -> Option<Building> {
        Building::all()
            .filter(|site| site.areas().contains(&Area::Residence))
            .nth(self.residence)
    }
}

// The four prototype staff use the same facts and vocabulary as applications.
const STARTERS: [Biography; super::STARTING_AGENTS] = [
    Biography {
        surname: "Venn",
        age: 36,
        years: 14,
        residence: 2,
        household: HOUSEHOLDS[0],
        interest: INTERESTS[2],
        career: Career {
            recollection: "We took calls from the whole ward, even when the client only paid for one street.",
            motive: "I want to be able to send help to all of them.",
            ..CAREERS[2]
        },
        contact: CONTACTS[1],
        temperament: TEMPERAMENTS[1],
        values: [VALUES[0], VALUES[1]],
        flaw: Some("Finds it hard to delegate."),
        strength: 1,
        resolve: 2,
    },
    Biography {
        surname: "Costa",
        age: 32,
        years: 10,
        residence: 7,
        household: HOUSEHOLDS[1],
        interest: INTERESTS[0],
        career: Career {
            recollection: "Our lifts kept a record of every stop. The night a crew went missing, nobody asked for it.",
            motive: "I'll bring the logbook.",
            ..CAREERS[0]
        },
        contact: CONTACTS[0],
        temperament: TEMPERAMENTS[2],
        values: [VALUES[2], VALUES[4]],
        flaw: FLAWS[3],
        strength: 3,
        resolve: 0,
    },
    Biography {
        surname: "Okafor",
        age: 28,
        years: 6,
        residence: 11,
        household: HOUSEHOLDS[3],
        interest: INTERESTS[1],
        career: Career {
            recollection: "One of my patients taught me to use a mirror to see who was knocking.",
            motive: "I'd like to teach that trick to a few more people.",
            ..CAREERS[1]
        },
        contact: CONTACTS[2],
        temperament: TEMPERAMENTS[0],
        values: [VALUES[5], VALUES[3]],
        flaw: None,
        strength: 2,
        resolve: 1,
    },
    Biography {
        surname: "Lin",
        age: 41,
        years: 18,
        residence: 16,
        household: HOUSEHOLDS[4],
        interest: INTERESTS[3],
        career: Career {
            recollection: "I've spent eighteen years cutting background noise out of broadcasts.",
            motive: "I think it's time somebody listened to it.",
            ..CAREERS[3]
        },
        contact: CONTACTS[3],
        temperament: TEMPERAMENTS[3],
        values: [VALUES[3], VALUES[1]],
        flaw: FLAWS[2],
        strength: 0,
        resolve: 3,
    },
];

fn pick<T: Copy, const N: usize>(rng: &mut Rng, pool: &[T; N]) -> T {
    pool[(rng.next_u64() % N as u64) as usize]
}

fn stream(seed: u64, id: SoldierId) -> Rng {
    Rng::new(seed ^ Rng::new(id.0).next_u64())
}

// Deal each pool once per group, in its own seeded order. Looking up a
// skipped application never requires replaying previous draws.
fn deal<T: Copy, const N: usize>(seed: u64, index: u64, mut pool: [T; N]) -> T {
    let mut rng = stream(seed, SoldierId(index / N as u64));
    for i in (1..N).rev() {
        pool.swap(i, (rng.next_u64() % (i + 1) as u64) as usize);
    }
    pool[(index % N as u64) as usize]
}

// Two for each profession, in the order of `Profession::ALL`.
const PROFESSIONS: [[Career; 2]; 3] = [
    [
        Career {
            occupation: "Tool designer",
            employer: Building::Caisson,
            training: "Mechanical engineering degree",
            recollection: "They kept my first winch in service for nine years. I still go and listen to it.",
            motive: "I want to build things for people who tell me when they break.",
        },
        Career {
            occupation: "Control engineer",
            employer: Building::Wellspring,
            training: "Electrical engineering degree",
            recollection: "I drew the board for a substation that was never on any public plan.",
            motive: "I'd like to know what the things I draw are for.",
        },
    ],
    [
        Career {
            occupation: "Tissue biologist",
            employer: Building::Amarant,
            training: "Doctorate in cell biology",
            recollection: "A sample came back with a new label and an old date. I had written the old date myself.",
            motive: "I want to sign my own results.",
        },
        Career {
            occupation: "Water chemist",
            employer: Building::Palace,
            training: "Doctorate in chemistry",
            recollection: "One reservoir always read a little warm. We were told to round it down.",
            motive: "I'd like to stop rounding.",
        },
    ],
    [
        Career {
            occupation: "Ward doctor",
            employer: Building::Amarant,
            training: "Medical degree",
            recollection: "I kept a night clinic for people who had missed a payment. It was always full.",
            motive: "I want to treat whoever comes through the door.",
        },
        Career {
            occupation: "Trauma nurse",
            employer: Building::Pax,
            training: "Emergency nursing diploma",
            recollection: "On my last shift we were sent past two addresses to reach the third.",
            motive: "I'd rather stop at all of them.",
        },
    ],
];

pub(super) fn biography(seed: u64, id: SoldierId) -> Biography {
    let mut bio = background(seed, id);
    if let Some(n) = id.application() {
        let careers = PROFESSIONS[(n % PROFESSIONS.len() as u64) as usize];
        bio.career = deal(seed ^ 4, n / PROFESSIONS.len() as u64, careers);
        // A degree takes longer than an apprenticeship.
        bio.age += 4;
    }
    if let Some(i) = id.founder() {
        // The six authored histories predate the player's first dispatch.
        bio.age = [38, 34, 31, 46, 29, 23][i];
        bio.years = [14, 11, 9, 22, 6, 0][i];
        bio.household = [
            "Lives with a spouse and daughter near the Hub.",
            "His sister works for Wellspring.",
            "Visits her mother, a retired teacher, every week.",
            "His husband teaches. Their son is considering an off-world post.",
            "Helps at the family food stall.",
            "Shares a flat with two classmates.",
        ][i];
        bio.interest = [
            "Coaches the neighbourhood relay team.",
            "Restores old machinery.",
            "Bakes bread for the night shift.",
            INTERESTS[2],
            "Organises neighbourhood festivals.",
            "Collects postcards from the other enclaves.",
        ][i];
        bio.contact = if i == 5 {
            "Instructor"
        } else {
            "Former supervisor"
        };
        bio.career = match i {
            0 => Career {
                occupation: "Pax officer",
                training: "Patrol academy",
                recollection: "I used to sign for a whole building at handover.",
                motive: "I want to know who takes responsibility when a shift goes missing.",
                ..CAREERS[2]
            },
            1 => CAREERS[0],
            2 => CAREERS[1],
            3 => Career {
                occupation: "Municipal surveyor",
                employer: Building::Senate,
                training: "Civic surveying",
                recollection: "The survey showed a service stair where the plans showed a wall.",
                motive: "I want our crews to have a way back.",
            },
            4 => Career {
                occupation: "Garden marshal",
                employer: Building::Amarant,
                training: "Crowd safety",
                recollection: "Once we moved a whole street market before the tram came through.",
                motive: "I know how to make space for people who move slowly.",
            },
            5 => Career {
                occupation: "Bureau trainee",
                employer: Building::Senate,
                training: "Field certification",
                recollection: "On my first exercise I wrote down every call twice.",
                motive: "I want to answer the calls that everyone else misses.",
            },
            _ => bio.career,
        };
    }
    bio
}

fn background(seed: u64, id: SoldierId) -> Biography {
    if let Some(starter) = id.0.checked_sub(1).and_then(|n| STARTERS.get(n as usize)) {
        return *starter;
    }
    let mut rng = stream(seed, id);
    let residence = (rng.next_u64() % 64) as usize;
    let index = id.0.saturating_sub(STARTERS.len() as u64 + 1);
    let household = deal(seed ^ 1, index, HOUSEHOLDS);
    let career = deal(seed ^ 2, index, CAREERS);
    // Training finishes at 21 or later. Allow time to train someone else.
    let age = 24 + (rng.next_u64() % 25) as u8;
    let years = 3 + (rng.next_u64() % u64::from(age - 23)) as u8;
    let mut values = VALUES;
    let first = (rng.next_u64() % values.len() as u64) as usize;
    values.swap(0, first);
    let second = 1 + (rng.next_u64() % (values.len() - 1) as u64) as usize;
    let strength = (rng.next_u64() % 3) as u8;
    Biography {
        age,
        years,
        residence,
        household,
        career,
        interest: deal(seed ^ 3, index, INTERESTS),
        contact: pick(&mut rng, &CONTACTS),
        temperament: pick(&mut rng, &TEMPERAMENTS),
        values: [values[0], values[second]],
        flaw: pick(&mut rng, &FLAWS),
        strength,
        resolve: 2 - strength,
        surname: pick(
            &mut rng,
            &[
                "Koh", "Vega", "Sato", "Rao", "Mensah", "Park", "Ng", "Aziz", "Tan", "Reyes",
                "Chen", "Bello",
            ],
        ),
    }
}

pub(super) fn applicant(seed: u64, id: SoldierId, experienced: bool) -> Soldier {
    let mut soldier = Soldier::green(id.0);
    // One field bonus. Prior work favours one of the three, without fixing it.
    let employer = biography(seed, id).career.employer;
    if experienced {
        // Each field career has its own employer in CAREERS. No extra draw.
        let knack = match employer {
            Building::Caisson => Some(Knack::Locksmith),
            Building::Amarant => Some(Knack::SecondPairOfHands),
            Building::Pax => Some(Knack::SteadyVoice),
            Building::Panorama => Some(Knack::Spotter),
            Building::Palace => Some(Knack::Plumber),
            Building::Wellspring => Some(Knack::LiveWire),
            _ => None,
        };
        let Some(knack) = knack else {
            return soldier;
        };
        for _ in 0..knack.threshold() {
            soldier.knacks.record(knack);
        }
    }
    let experience = match employer {
        Building::Caisson | Building::Amarant => 1,
        Building::Pax | Building::Wellspring => 2,
        _ => 0,
    };
    match pick(&mut stream(!seed, id), &[0, 1, 2, experience]) {
        0 => soldier.aim = 3,
        1 => soldier.toughness = 1,
        _ => soldier.reflex = 1,
    }
    soldier
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::soldiers::{AIM_CAP, Roster, TOUGHNESS_CAP};

    #[test]
    fn applications_have_plausible_dates_homes_and_distinct_values() {
        for seed in [0, 1, 2, u64::MAX] {
            let roster = Roster::new(seed);
            for id in 1..=256 {
                let bio = roster.biography(SoldierId(id));
                assert!(bio.age >= 21 + bio.years);
                assert_ne!(bio.values[0], bio.values[1]);
                assert!(bio.home().unwrap().areas().contains(&Area::Residence));
                assert!(Building::all().any(|b| b == bio.career.employer));
            }
            let group: Vec<_> = (5..=10).map(|n| roster.biography(SoldierId(n))).collect();
            for (i, b) in group.iter().enumerate() {
                for other in &group[..i] {
                    assert_ne!(other.career, b.career);
                    assert_ne!(other.household, b.household);
                    assert_ne!(other.interest, b.interest);
                }
            }
        }
    }

    #[test]
    fn late_applicants_bring_one_knack_from_each_of_the_six_careers() {
        use crate::soldiers::{EXPERIENCED_RECRUIT_DAY, Knacks};
        let roster = Roster::default();
        let day = EXPERIENCED_RECRUIT_DAY;
        assert_eq!(roster.candidate(day - 1).unwrap().knacks, Knacks::default());
        assert_eq!(
            Roster::founders(1, crate::orchard::Party::Four)
                .candidate(day)
                .unwrap()
                .knacks,
            Knacks::default()
        );
        let mut seen = std::collections::BTreeSet::new();
        for d in day..day + 12 {
            let s = roster.candidate(d).unwrap();
            let occupation = roster.biography(s.id).career.occupation;
            let k = match occupation {
                "Lift technician" => Knack::Locksmith,
                "Ward orderly" => Knack::SecondPairOfHands,
                "Emergency dispatcher" => Knack::SteadyVoice,
                "Sound archivist" => Knack::Spotter,
                "Water inspector" => Knack::Plumber,
                "Substation operator" => Knack::LiveWire,
                _ => panic!("unmapped job"),
            };
            seen.insert(occupation);
            assert!(s.knacks.has(k));
            assert_eq!((s.knacks.earned(), s.knacks.uncanny()), (1, 0));
            let old = roster.applicant(d, false).unwrap();
            assert_eq!(
                old,
                Soldier {
                    knacks: Knacks::default(),
                    ..s
                }
            );
        }
        assert_eq!(seen.len(), CAREERS.len());
    }

    #[test]
    fn applicants_trade_starting_bonuses_and_share_growth_limits() {
        let roster = Roster::default();
        let mut seen = std::collections::BTreeSet::new();
        for day in 1..=128 {
            let s = roster.candidate(day).unwrap();
            let bio = roster.biography(s.id);
            assert_eq!(bio.strength + bio.resolve, 2);
            seen.insert((s.aim, s.toughness, s.reflex));
            let veteran = (0..10).fold(s, |s, _| s.veteran(8, false));
            assert_eq!((veteran.aim, veteran.toughness), (AIM_CAP, TOUGHNESS_CAP));
        }
        assert_eq!(seen, [(3, 0, 0), (0, 1, 0), (0, 0, 1)].into());
    }

    #[test]
    fn preview_and_hire_keep_the_same_file_without_moving_the_city_rng() {
        use crate::city::Campaign;
        let (mut c, _) = Campaign::prototype();
        let mut control = c.clone();
        let offer = c.roster().candidate(c.day()).unwrap();
        let bio = c.roster().biography(offer.id);
        // Journal v15 regenerates these facts from the prototype seed and ID.
        assert_eq!(
            (offer.id.given_name(), bio.surname, bio.age),
            ("Rin", "Aziz", 47)
        );
        assert_eq!((bio.career, bio.years), (CAREERS[0], 14));
        assert_eq!(bio.home().unwrap().name(), "Residential tower 4-51");
        assert_eq!((bio.household, bio.interest), (HOUSEHOLDS[2], INTERESTS[6]));
        assert_eq!(
            (
                bio.strength,
                offer.aim,
                offer.reflex,
                offer.toughness,
                bio.resolve
            ),
            (1, 0, 0, 1, 1)
        );
        assert_ne!(Roster::new(2).biography(offer.id), bio);
        assert_eq!(c, control);
        assert_eq!(c.recruit(), Ok(offer));
        assert_eq!(c.roster().biography(offer.id), bio);
        let district = c
            .districts()
            .iter()
            .find(|d| c.incident(d.id).is_some())
            .unwrap()
            .id;
        // Keep the team identical now that the new hire can also deploy.
        assert_eq!(
            c.launch_with_squad(district, &[1, 2, 3, 4].map(SoldierId)),
            control.launch(district)
        );
    }
}
