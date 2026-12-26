//! The squad in a recording: who they are, what they carry and what they have learned.
use super::{header::Header, versions::*};
use serde::{Deserialize, Serialize};
use sim::{
    ap::Endurance,
    equipment::{Item, Loadout, Slot},
    projects::{Briefing, Project},
    soldiers::{
        FIELD_SIZE, Knack, Knacks, LEGACY_FIELD_SIZE, Lineup, Proficiency, Soldier, SoldierId,
        UNCANNY_CAP,
    },
    turn::UnitId,
};
use std::collections::BTreeSet;

// Keep the v6 prefix intact. Later versions append fields in recording order.
#[derive(Serialize, Deserialize)]
pub(super) struct RecordedSoldier(
    pub(super) u64,
    u8,
    u8,
    u8,
    #[serde(default)] Option<[u8; 3]>, // Quick, Aimed, Guard since v7
    #[serde(default)] Option<[u8; 4]>, // Quickdraw, Sentinel, Medic, Usher since v9
    #[serde(default)] Option<u8>,      // Spotter since v10
    #[serde(default)] Option<[u8; 2]>, // Deadeye, Anatomist since v12
    #[serde(default)] Option<u8>,      // Reflex since v17
    // Main, secondary and armour since v29, and two belt items since v33 and a
    // backpack since v43. None for the standard issue.
    #[serde(default, skip_serializing_if = "Option::is_none")] Option<Vec<String>>,
);

/// The first version that can record `item`. The three version 29 slots are the oldest.
fn introduced(item: Item) -> u8 {
    [
        (item.is_open_range(), OPEN_RANGE),
        (item.is_for_friends(), FRIENDS_RANGE),
        (item.is_secret(), SECRETS),
        (
            item.is_secret() && !crate::saves::is_first_secret(item),
            MORE_SECRETS,
        ),
        (
            item.is_secret() && matches!(item, Item::Main(_)),
            LAST_SECRETS,
        ),
    ]
    .into_iter()
    .filter_map(|(newer, version)| newer.then_some(version))
    .max()
    .unwrap_or(29)
}

/// Read a kit by the slots its version had.
fn loadout(keys: &[String], version: u8) -> Option<Loadout> {
    let slots = match version {
        ..BELTS => 3,
        BELTS..BACKPACKS => 5,
        BACKPACKS..HELMETS => 6,
        _ => Slot::ALL.len(),
    };
    let items = keys.iter().map(|key| Item::from_key(key));
    let items = items.collect::<Option<Vec<_>>>()?;
    let known = items.iter().all(|&item| version >= introduced(item));
    Loadout::from_items(&items).filter(|_| known && items.len() == slots)
}

fn counts<const N: usize>(lineup: Lineup, set: [Knack; N]) -> Vec<[u8; N]> {
    let count = |s: Soldier| set.map(|k| s.knacks.count(k));
    lineup.members().map(count).collect()
}

/// One agent's entry in a list kept in squad order.
fn seat<T: Copy + Default>(all: Option<&Vec<T>>, seat: usize) -> T {
    all.and_then(|all| all.get(seat))
        .copied()
        .unwrap_or_default()
}

fn distinct(mut ids: impl Iterator<Item = u64>) -> bool {
    let mut seen = BTreeSet::new();
    ids.all(|id| seen.insert(id))
}

impl Header {
    pub(super) fn record_squad(&mut self, l: Lineup) {
        let soldier = |(i, s): (usize, Soldier)| {
            let p = s.proficiency;
            RecordedSoldier(
                s.id.0,
                s.aim,
                s.toughness,
                s.credit,
                l.tracks_proficiency()
                    .then_some([p.quick, p.aimed, p.guard]),
                l.tracks_knacks()
                    .then(|| std::array::from_fn(|i| s.knacks.count(Knack::ALL[i]))),
                l.tracks_spotting().then(|| s.knacks.count(Knack::Spotter)),
                l.tracks_specialists()
                    .then(|| [Knack::Deadeye, Knack::Anatomist].map(|k| s.knacks.count(k))),
                Some(s.reflex),
                l.loadout(UnitId(i as u16 + 1))
                    .map(|kit| kit.items().map(|item| item.key().into()).into()),
            )
        };
        self.squad = Some(l.members().enumerate().map(soldier).collect());
        self.research = (l.briefing().projects()).map(|p| p.code().into()).collect();
        self.grafted = (l.members().filter(|s| s.grafted))
            .map(|s| s.id.0)
            .collect();
        self.endurance = l
            .members()
            .map(|s| (s.id.0, s.endurance.returns()))
            .filter(|&(_, returns)| returns != 0)
            .collect();
        self.veterans = l
            .members()
            .filter(|s| l.tracks_veterans() && s.knacks.uncanny_cap() > UNCANNY_CAP)
            .map(|s| s.id.0)
            .collect();
        self.fieldcraft = l.tracks_fieldcraft().then(|| counts(l, Knack::FIELDCRAFT));
        self.streetcraft = l
            .tracks_streetcraft()
            .then(|| counts(l, Knack::STREETCRAFT));
        self.talents = l
            .tracks_talents()
            .then(|| (counts(l, Knack::TALENTS), l.pairs()));
        self.reflexes = l
            .tracks_reflexes()
            .then(|| l.members().map(|s| s.reflex_credit).collect());
        self.legacy_growth = l.tracks_reflexes() && !l.tracks_veterans();
        self.legacy_uncanny = l.tracks_veterans() && !l.tracks_uncanny_deeds();
    }

    /// The finished research the squad was told about. `None` if this version had none.
    pub(super) fn briefing(&self) -> Option<Briefing> {
        let taught = self.research.iter().map(|code| Project::from_code(code));
        taught
            .collect::<Option<Vec<_>>>()
            .filter(|taught| taught.is_empty() || (self.version >= 30 && self.squad.is_some()))
            .map(Briefing::of)
    }

    fn fielded(&self, id: u64) -> bool {
        self.squad.iter().flatten().any(|s| s.0 == id)
    }

    pub(super) fn grafts_fit(&self) -> bool {
        self.grafted.is_empty()
            || (self.version >= GRAFTS && self.grafted.iter().all(|&id| self.fielded(id)))
    }

    /// Whether each set of deeds has an entry for everyone, and the version and the earlier
    /// set that it needs.
    pub(super) fn growth_fits(&self) -> bool {
        let seats = self.squad.as_ref().map(Vec::len);
        let fieldcraft = self.fieldcraft.as_ref().map(Vec::len);
        let streetcraft = self.streetcraft.as_ref().map(Vec::len);
        let talents = self.talents.as_ref().map(|(all, _)| all.len());
        let reflexes = self.reflexes.as_ref().map(Vec::len);
        let veterans = reflexes.is_some() && !self.legacy_growth;
        let sets = [
            (fieldcraft, FIELDCRAFT, true),
            (streetcraft, STREETCRAFT, fieldcraft.is_some()),
            (talents, TALENTS, streetcraft.is_some()),
            (reflexes, REFLEXES, talents.is_some()),
        ];
        sets.into_iter().all(|(set, since, earlier)| {
            set.is_none() || (self.version >= since && earlier && set == seats)
        }) && (!self.legacy_growth || reflexes.is_some())
            && (!self.legacy_uncanny || (self.version >= UNCANNY_DEEDS && veterans))
            && (self.veterans.is_empty() || (self.version >= VETERANS && veterans))
            && self.veterans.iter().all(|&id| self.fielded(id))
            && distinct(self.veterans.iter().copied())
            && (self.endurance.iter()).all(|(id, n)| *n != 0 && self.veterans.contains(id))
            && distinct(self.endurance.iter().map(|&(id, _)| id))
    }

    /// The squad with exactly the growth rules that `entries` were recorded under.
    pub(super) fn lineup(&self, entries: &[RecordedSoldier], briefing: Briefing) -> Option<Lineup> {
        let version = self.version;
        if version < 17 && entries.len() > LEGACY_FIELD_SIZE {
            return None;
        }
        let first = entries.first();
        let trained = first.is_some_and(|s| s.4.is_some());
        let has_deeds = first.is_some_and(|s| s.5.is_some());
        let spotting = first.is_some_and(|s| s.6.is_some());
        let specialists = first.is_some_and(|s| s.7.is_some());
        let supported = [
            (trained, 7, true),
            (has_deeds, 9, trained),
            (spotting, 10, has_deeds),
            (specialists, 12, spotting),
            (self.fieldcraft.is_some(), FIELDCRAFT, specialists),
        ];
        if (supported.iter()).any(|&(used, since, earlier)| used && !(version >= since && earlier))
        {
            return None;
        }
        let mut slots = [None; FIELD_SIZE];
        let mut kits = Vec::new();
        for (i, entry) in entries.iter().enumerate() {
            let &RecordedSoldier(
                id,
                aim,
                toughness,
                credit,
                points,
                deeds,
                assists,
                extra,
                reflex,
                ref kit,
            ) = entry;
            if reflex.is_some() != (version >= 17)
                || extra.is_some() != specialists
                || assists.is_some() != spotting
                || points.is_some() != trained
                || deeds.is_some() != has_deeds
            {
                return None;
            }
            if let Some(keys) = kit {
                kits.push(loadout(keys, version)?);
            }
            // The counts are in the order of `Knack::ALL`.
            let recorded = (deeds.unwrap_or_default().into_iter())
                .chain([assists.unwrap_or_default()])
                .chain(extra.unwrap_or_default())
                .chain(seat(self.fieldcraft.as_ref(), i))
                .chain(seat(self.streetcraft.as_ref(), i))
                .chain(seat(self.talents.as_ref().map(|(all, _)| all), i));
            let mut counts = [0; Knack::ALL.len()];
            for (slot, count) in counts.iter_mut().zip(recorded) {
                *slot = count;
            }
            let [quick, aimed, guard] = points.unwrap_or_default();
            let mut returns = self.endurance.iter().filter(|&&(who, _)| who == id);
            *slots.get_mut(i)? = Some(Soldier {
                id: SoldierId(id),
                reflex: reflex.unwrap_or_default(),
                aim,
                toughness,
                credit,
                reflex_credit: seat(self.reflexes.as_ref(), i),
                grafted: self.grafted.contains(&id),
                endurance: Endurance::checked(returns.next().map_or(0, |&(_, n)| n))?,
                knacks: Knacks::checked_for_service(counts, self.veterans.contains(&id))?,
                proficiency: Proficiency {
                    quick,
                    aimed,
                    guard,
                },
            });
        }
        let mut lineup = Lineup::checked(slots)?;
        if !kits.is_empty() {
            if version < 29 || !specialists || kits.len() != entries.len() {
                return None;
            }
            kits.resize(FIELD_SIZE, Loadout::default());
            lineup = lineup.with_loadouts(std::array::from_fn(|i| kits[i]));
        }
        let lineup = lineup.briefed(briefing);
        if let Some((_, flags)) = &self.talents {
            let lineup = lineup.with_pairs(*flags)?;
            if self.reflexes.is_none() {
                lineup.pre_reflexes()
            } else if version < VETERANS || self.legacy_growth {
                lineup.pre_veterans()
            } else if version < UNCANNY_DEEDS || self.legacy_uncanny {
                Some(lineup.pre_uncanny_deeds())
            } else {
                Some(lineup)
            }
        } else if self.streetcraft.is_some() {
            lineup.pre_talents()
        } else if self.fieldcraft.is_some() {
            lineup.pre_streetcraft()
        } else if specialists {
            lineup.pre_fieldcraft()
        } else if spotting {
            lineup.pre_specialists()
        } else if has_deeds {
            lineup.pre_spotting()
        } else if trained {
            lineup.pre_knacks()
        } else {
            lineup.pre_proficiency()
        }
    }
}
