//! What a friendly faction gives the Bureau (ADR 0057, `docs/design/alliances.md`): lower
//! prices, licences to make its gear, and one good offer of its own.
use super::*;
use crate::equipment::{Armour, Item};
use crate::makers;
use crate::projects::Track;
use crate::sites::{SENATE, SKYWARD};
use std::collections::BTreeSet;

/// Percent off gear, rent and deposits from a friend.
pub const FRIEND_DISCOUNT: i32 = 20;
/// Standing never goes above this, or below its negative.
pub const STANDING_LIMIT: i32 = 20;
/// A maker takes its licence back below this standing.
pub const LICENCE_STANDING: i32 = 0;
/// Days that the University takes off the Bureau's own work while the Senate is a friend.
pub const UNIVERSITY_DAYS: u64 = 1;

const SEALED: Item = Item::Armour(Armour::SealedSuit);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Friends {
    /// False while replaying days from before friends gave anything.
    active: bool,
    /// Patterns that a maker lets the Bureau use.
    licences: BTreeSet<Project>,
    /// Studies begun with Skyward's notes, which spare the laboratory.
    noted: BTreeSet<Knowledge>,
    /// Who was a friend this morning.
    known: BTreeSet<FactionId>,
}

impl Default for Friends {
    fn default() -> Self {
        Self {
            active: true,
            licences: BTreeSet::new(),
            noted: BTreeSet::new(),
            known: BTreeSet::new(),
        }
    }
}

/// `full` less `percent`, rounded up.
fn discounted(full: i32, percent: i32) -> i32 {
    (full * (100 - percent) + 99) / 100
}

impl Campaign {
    /// Replay a campaign from before friends gave anything, until `begin_friendships`.
    pub fn preserve_pre_friends(&mut self) {
        self.friends.active = false;
    }

    /// Keep standing within `STANDING_LIMIT`, except in days from before the limit, and a
    /// rival of an ally at `RIVAL_LIMIT`.
    pub(super) fn limited(&self, faction: FactionId, standing: i32) -> i32 {
        if self.held_back_by(faction).is_some() {
            standing.clamp(-STANDING_LIMIT, RIVAL_LIMIT)
        } else if self.friends.active {
            standing.clamp(-STANDING_LIMIT, STANDING_LIMIT)
        } else {
            standing
        }
    }

    /// Bring an older campaign up to date.
    pub fn begin_friendships(&mut self) {
        self.friends.active = true;
        for standing in self.standing.values_mut() {
            *standing = (*standing).clamp(-STANDING_LIMIT, STANDING_LIMIT);
        }
    }

    pub fn is_friend(&self, faction: FactionId) -> bool {
        self.friends.active && self.standing(faction) >= FRIENDLY
    }

    /// What `faction` charges today for something that costs `full`.
    fn charged(&self, faction: FactionId, full: i32) -> i32 {
        if self.is_ally(faction) {
            discounted(full, ALLY_DISCOUNT)
        } else if self.is_friend(faction) {
            discounted(full, FRIEND_DISCOUNT)
        } else {
            full
        }
    }

    /// Who sells one more `item`, and for how much, or `None` if nobody does.
    pub fn price(&self, item: Item) -> Option<(makers::Maker, i32)> {
        if item.is_secret() {
            // One of each, and nobody gets it cheaper.
            let maker = makers::maker(item)?;
            let lends = self.is_ally(maker.faction()?) && !self.on_loan(item);
            return lends.then_some((maker, makers::price(item)?));
        }
        let conservancy = makers::Maker::Conservancy;
        let (seller, full) = match makers::price(item) {
            Some(_)
                if item.is_for_friends() && !self.is_friend(makers::maker(item)?.faction()?) =>
            {
                return None;
            }
            Some(full) => (makers::maker(item)?, full),
            // The Conservancy sells its suit to friends, until the Bureau makes its own.
            None if item == SEALED
                && self.is_friend(conservancy.faction()?)
                && !self.researched(Project::SealedSuit) =>
            {
                (conservancy, makers::PRICE)
            }
            None => return None,
        };
        Some((seller, self.charged(seller.faction()?, full)))
    }

    pub fn deposit(&self, outpost: Outpost) -> i32 {
        self.charged(outpost.landlord(), outpost.deposit())
    }

    pub fn weekly_rent(&self, outpost: Outpost) -> i32 {
        self.charged(outpost.landlord(), outpost.weekly_rent())
    }

    /// Whether a maker lets the Bureau use this pattern today.
    pub fn licensed(&self, pattern: Project) -> bool {
        self.friends.licences.contains(&pattern)
    }

    /// The Bureau has the pattern, for good or on licence.
    pub(super) fn can_make(&self, pattern: Project) -> bool {
        self.researched(pattern) || self.licensed(pattern)
    }

    /// Whose gear a licence for `pattern` would copy. Only makers' gear has one.
    pub fn licensor(pattern: Project) -> Option<FactionId> {
        (pattern.track() == Track::Conventional)
            .then(|| Knowledge::Project(pattern).owner())
            .flatten()
    }

    /// What a licence costs a friend: half of what working the pattern out would. An ally
    /// gives it away.
    pub fn licence_fee(&self, pattern: Project) -> i32 {
        if Self::licensor(pattern).is_some_and(|maker| self.is_ally(maker)) {
            0
        } else {
            pattern.cost() / 2
        }
    }

    /// What `maker` has licensed is the Bureau's for good.
    pub(super) fn keep_licences_of(&mut self, maker: FactionId) {
        let given: Vec<_> = self
            .friends
            .licences
            .iter()
            .copied()
            .filter(|&p| Self::licensor(p) == Some(maker))
            .collect();
        for pattern in given {
            self.keep_licence(pattern);
        }
    }

    /// Whether the Bureau can license `pattern` today, and for how much. The error is the
    /// first thing in the way.
    pub fn can_license(&self, pattern: Project) -> Result<i32, CityError> {
        self.office_available()?;
        let maker = Self::licensor(pattern).ok_or(CityError::NoProject)?;
        if self.can_make(pattern) || matches!(self.project(pattern), ProjectStatus::Working(_)) {
            return Err(CityError::NoProject);
        }
        if !self.is_friend(maker) {
            return Err(CityError::SupplierRefuses);
        }
        let fee = self.licence_fee(pattern);
        if self.funding < fee {
            return Err(CityError::InsufficientFunds);
        }
        Ok(fee)
    }

    /// Pay for the use of a maker's pattern. It starts at once and lasts until standing
    /// falls below `LICENCE_STANDING`, or for good if an ally gives it.
    pub fn license_pattern(&mut self, pattern: Project) -> Result<(), CityError> {
        let fee = self.can_license(pattern)?;
        self.funding -= fee;
        self.friends.licences.insert(pattern);
        if Self::licensor(pattern).is_some_and(|maker| self.is_ally(maker)) {
            self.keep_licence(pattern);
        }
        // The engineers have now had one in their hands.
        if let Some(item) = pattern.opened_by() {
            self.web.receive(item, 0);
        }
        Ok(())
    }

    /// What a project costs today.
    pub fn project_cost(&self, project: Project) -> i32 {
        if project.track() == Track::Unknown {
            self.study_cost()
        } else {
            project.cost()
        }
    }

    /// What one creature study costs today. Skyward's notes halve it.
    pub fn study_cost(&self) -> i32 {
        if self.is_friend(SKYWARD) {
            STUDY_COST / 2
        } else {
            STUDY_COST
        }
    }

    /// Remember whether a study that starts now has Skyward's notes.
    pub(super) fn take_notes(&mut self, study: Knowledge) {
        if self.is_friend(SKYWARD) {
            self.friends.noted.insert(study);
        } else {
            self.friends.noted.remove(&study);
        }
    }

    pub(super) fn has_notes(&self, study: Knowledge) -> bool {
        self.friends.noted.contains(&study)
    }

    /// Days the University takes off `project`.
    pub(super) fn university_help(&self, project: Project) -> u64 {
        if Outpost::Annex.takes(project.track()) && self.is_friend(SENATE) {
            UNIVERSITY_DAYS
        } else {
            0
        }
    }

    /// Say who has become a friend or stopped being one, and take back licences from makers
    /// who have had enough.
    pub(super) fn advance_friends(&mut self, events: &mut Vec<CityEvent>) {
        if !self.friends.active {
            return;
        }
        for faction in crate::factions::TEAMS {
            let friend = self.is_friend(faction);
            if friend && self.friends.known.insert(faction) {
                events.push(CityEvent::FriendMade(faction));
            } else if !friend && self.friends.known.remove(&faction) {
                events.push(CityEvent::FriendLost(faction));
            }
        }
        let lapsed: Vec<_> = self
            .friends
            .licences
            .iter()
            .filter_map(|&p| Some((p, Self::licensor(p)?)))
            .filter(|&(p, maker)| {
                self.standing(maker) < LICENCE_STANDING && !self.licence_is_kept(p)
            })
            .collect();
        for (pattern, maker) in lapsed {
            self.friends.licences.remove(&pattern);
            events.push(CityEvent::PatternWithdrawn { pattern, maker });
            let copied = Item::all().filter(|i| i.pattern() == Some(pattern));
            for item in copied.collect::<Vec<_>>() {
                self.recall(item.stored(), &[], events);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::{Belt, MainWeapon, Pouch, Secondary, Slot};
    use crate::makers::Maker;
    use crate::sites::{CAISSON, PAX, RESERVE};

    const RIFLE: Item = Item::Main(MainWeapon::MarksmanRifle);
    const CELL: Item = Item::Main(MainWeapon::CellCarbine);
    const PLATE: Item = Item::Armour(Armour::Plate);
    const SUIT: Item = Item::Armour(Armour::SealedSuit);
    const QUIET: Item = Item::Secondary(Secondary::SuppressedPistol);
    const STIM: Item = Item::Belt(Pouch::First, Belt::FieldStim);

    /// A campaign before and after `faction` becomes a friend, with money to spend.
    fn befriend(faction: FactionId) -> (Campaign, Campaign) {
        let (mut before, _) = Campaign::prototype();
        before.funding = 1_000;
        let mut after = before.clone();
        after.add_standing(faction, FRIENDLY);
        (before, after)
    }

    fn overnight(c: &mut Campaign) -> Vec<CityEvent> {
        let mut events = Vec::new();
        c.advance_friends(&mut events);
        events
    }

    #[test]
    fn friends_sell_for_a_fifth_less_and_everyone_else_at_full_price() {
        for (faction, item, full, reduced) in [
            (RESERVE, RIFLE, 15, 12),
            (PAX, QUIET, 15, 12),
            (PAX, CELL, 30, 24),
            (CAISSON, PLATE, 15, 12),
            (BIOTECH_HOUSE, STIM, 30, 24),
        ] {
            let (before, mut c) = befriend(faction);
            assert_eq!(before.price(item).map(|(_, p)| p), Some(full));
            assert_eq!(c.price(item).map(|(_, p)| p), Some(reduced));
            let funds = c.funding();
            assert_eq!(c.can_buy(item), Ok(reduced));
            c.buy(item).unwrap();
            assert_eq!(c.funding(), funds - reduced);
        }
    }

    #[test]
    fn a_friendly_landlord_takes_less_rent_and_a_smaller_deposit() {
        for (outpost, deposit, rent) in [
            (Outpost::Annex, 32, 10),
            (Outpost::Workshop, 24, 8),
            (Outpost::Clinic, 24, 7),
        ] {
            let (before, mut c) = befriend(outpost.landlord());
            assert_eq!(before.deposit(outpost), outpost.deposit());
            assert_eq!(before.weekly_rent(outpost), outpost.weekly_rent());
            assert_eq!(
                (c.deposit(outpost), c.weekly_rent(outpost)),
                (deposit, rent)
            );
            let funds = c.funding();
            c.lease(outpost).unwrap();
            assert_eq!(c.funding(), funds - deposit);
            assert_eq!(c.weekly_bill(), rent);
        }
    }

    #[test]
    fn a_licence_makes_the_gear_at_once_without_a_workshop() {
        for (faction, pattern, item, fee) in [
            (RESERVE, Project::GunPattern, RIFLE, 20),
            (PAX, Project::QuietRounds, QUIET, 20),
            (PAX, Project::CellCarbine, CELL, 20),
            (CAISSON, Project::PlatePattern, PLATE, 25),
            (BIOTECH_HOUSE, Project::FieldStims, STIM, 20),
        ] {
            let (before, mut c) = befriend(faction);
            assert_eq!(before.can_license(pattern), Err(CityError::SupplierRefuses));
            assert_eq!(Campaign::licensor(pattern), Some(faction));
            let funds = c.funding();
            assert_eq!(c.can_license(pattern), Ok(fee));
            c.license_pattern(pattern).unwrap();
            assert_eq!(c.funding(), funds - fee);
            assert_eq!(c.supply(item), Supply::Unlimited);
            assert_eq!(c.can_buy(item), Err(CityError::NotForSale));
            // It is theirs, so it cannot be traded, and the engineers can still work it out.
            assert!(!c.researched(pattern));
            assert!(!c.findings().any(|f| f == Knowledge::Project(pattern)));
            assert_eq!(c.can_license(pattern), Err(CityError::NoProject));
            if pattern.parents().is_empty() {
                assert_eq!(c.project(pattern), ProjectStatus::Open);
            }
        }
    }

    #[test]
    fn only_a_makers_gear_has_a_licence() {
        for pattern in Project::ALL {
            let copied = pattern.track() == Track::Conventional;
            assert_eq!(Campaign::licensor(pattern).is_some(), copied);
        }
    }

    #[test]
    fn every_faction_keeps_something_for_its_friends() {
        let first = |item: &Item| !matches!(item, Item::Belt(Pouch::Second, _));
        let range: Vec<_> = Item::all()
            .filter(|i| i.is_for_friends() && first(i))
            .collect();
        let sellers: BTreeSet<_> = range
            .iter()
            .map(|&item| makers::maker(item).unwrap().faction().unwrap())
            .collect();
        assert_eq!(sellers, crate::factions::TEAMS.into_iter().collect());
        // One item each, and Wellspring a helmet as well.
        let helmets = range.iter().filter(|i| i.slot() == Slot::Helmet).count();
        assert_eq!((range.len() - helmets, helmets), (sellers.len(), 1));

        for item in range {
            let maker = makers::maker(item).unwrap();
            let faction = maker.faction().unwrap();
            let (before, mut c) = befriend(faction);
            assert_eq!(item.stock(), Some(0), "{item:?}");
            assert_eq!(before.can_buy(item), Err(CityError::NotForSale), "{item:?}");
            assert_ne!(before.spare(faction), Some(item), "{item:?}");
            assert_eq!(c.price(item), Some((maker, 24)), "{item:?}");
            c.buy(item).unwrap();
            // What is bought stays ours when the friendship cools.
            c.add_standing(faction, -FRIENDLY);
            overnight(&mut c);
            assert_eq!(c.can_buy(item), Err(CityError::NotForSale));
            assert_eq!(c.supply(item), Supply::Limited { free: 1, owned: 1 });
            c.equip(SoldierId(1), item).unwrap();
        }
    }

    #[test]
    fn a_heavy_gunner_has_no_room_for_a_second_belt_item() {
        let (_, mut c) = befriend(RESERVE);
        let gun = Item::Main(MainWeapon::HeavyGun);
        let second = Item::Belt(Pouch::Second, Belt::BreachingCharge);
        c.equip(SoldierId(1), second).unwrap();
        c.buy(gun).unwrap();
        c.equip(SoldierId(1), gun).unwrap();
        assert_eq!(c.supply(second), Supply::Limited { free: 2, owned: 2 });
        assert_eq!(c.equip(SoldierId(1), second), Err(CityError::NoRoom));
        c.equip(SoldierId(1), Item::Belt(Pouch::Second, Belt::None))
            .unwrap();
    }

    #[test]
    fn each_agent_carries_one_gag_order_at_most() {
        let (_, mut c) = befriend(SENATE);
        let [first, second] = Pouch::ALL.map(|pouch| Item::Belt(pouch, Belt::GagOrder));
        c.buy(first).unwrap();
        c.buy(first).unwrap();
        c.equip(SoldierId(1), first).unwrap();
        assert_eq!(c.equip(SoldierId(1), second), Err(CityError::NoRoom));
        c.equip(SoldierId(2), second).unwrap();
    }

    #[test]
    fn the_conservancy_sells_its_suit_to_friends_only() {
        let (before, mut c) = befriend(WATER_MONOPOLY);
        assert_eq!(before.price(SUIT), None);
        assert_eq!(before.can_buy(SUIT), Err(CityError::NotForSale));
        assert_eq!(c.price(SUIT), Some((Maker::Conservancy, 12)));
        c.buy(SUIT).unwrap();
        assert_eq!(c.supply(SUIT), Supply::Limited { free: 1, owned: 1 });
        assert_eq!(c.maker(SUIT), Some(Maker::Conservancy));
        c.equip(SoldierId(1), SUIT).unwrap();
        // The Bureau's own replaces it.
        c.web.complete(Project::SealedSuit);
        assert_eq!(c.price(SUIT), None);
    }

    #[test]
    fn the_university_takes_a_day_off_our_own_work() {
        let (before, c) = befriend(SENATE);
        assert_eq!(before.project_days(Project::Signals), 2);
        assert_eq!(c.project_days(Project::Signals), 1);
        assert_eq!(c.project_days(Project::SealedSuit), 3);
        // Copied gear and creatures are not the University's subject.
        assert_eq!(c.project_days(Project::GunPattern), 3);
        assert_eq!(c.project_days(Project::SiltSample), 1);
    }

    #[test]
    fn skyward_halves_the_price_of_a_creature_study() {
        let (before, c) = befriend(SKYWARD);
        for study in Project::ALL {
            let halved = study.track() == Track::Unknown;
            let cost = if halved { STUDY_COST / 2 } else { study.cost() };
            assert_eq!(before.project_cost(study), study.cost());
            assert_eq!(c.project_cost(study), cost);
        }
        assert_eq!(before.study_cost(), STUDY_COST);
        assert_eq!(c.study_cost(), STUDY_COST / 2);
    }

    #[test]
    fn a_licence_outlasts_the_friendship_but_not_a_quarrel() {
        let (_, mut c) = befriend(CAISSON);
        c.license_pattern(Project::PlatePattern).unwrap();
        for id in 1..=4 {
            c.equip(SoldierId(id), PLATE).unwrap();
        }
        overnight(&mut c);
        c.add_standing(CAISSON, LICENCE_STANDING - FRIENDLY);
        assert_eq!(overnight(&mut c), [CityEvent::FriendLost(CAISSON)]);
        assert!(c.licensed(Project::PlatePattern));
        assert_eq!(c.price(PLATE), Some((Maker::Caisson, makers::PRICE)));

        c.add_standing(CAISSON, -1);
        let news = overnight(&mut c);
        assert!(news.contains(&CityEvent::PatternWithdrawn {
            pattern: Project::PlatePattern,
            maker: CAISSON,
        }));
        assert!(!c.licensed(Project::PlatePattern));
        // The stores hold one plate again, so three agents hand theirs back.
        assert_eq!(c.supply(PLATE), Supply::Limited { free: 0, owned: 1 });
        let reissued = |e: &&CityEvent| matches!(e, CityEvent::Reissued { lost: PLATE, .. });
        assert_eq!(news.iter().filter(reissued).count(), 3);
        assert_eq!(overnight(&mut c), []);
    }

    #[test]
    fn a_pattern_the_bureau_worked_out_is_never_taken_back() {
        let (_, mut c) = befriend(CAISSON);
        c.license_pattern(Project::PlatePattern).unwrap();
        c.web.complete(Project::PlatePattern);
        c.add_standing(CAISSON, -STANDING_LIMIT);
        overnight(&mut c);
        assert_eq!(c.supply(PLATE), Supply::Unlimited);
    }

    #[test]
    fn a_licence_lets_the_engineers_see_what_they_would_copy() {
        let (_, mut c) = befriend(PAX);
        assert_eq!(c.project(Project::CellCarbine), ProjectStatus::Hidden);
        c.license_pattern(Project::CellCarbine).unwrap();
        assert_eq!(c.project(Project::CellCarbine), ProjectStatus::Open);
        c.web.complete(Project::GunPattern);
        // A licence is not the Bureau's own work, so nothing is built on it.
        c.heat_research = Research::Complete(DistrictId(0));
        assert_eq!(c.project(Project::HeatCell), ProjectStatus::Hidden);
    }

    #[test]
    fn a_letter_says_once_who_has_become_a_friend() {
        let (_, mut c) = befriend(CAISSON);
        assert_eq!(overnight(&mut c), [CityEvent::FriendMade(CAISSON)]);
        assert_eq!(overnight(&mut c), []);
        c.add_standing(CAISSON, -1);
        assert_eq!(overnight(&mut c), [CityEvent::FriendLost(CAISSON)]);
    }

    #[test]
    fn notes_from_skyward_spare_the_laboratory() {
        for friend in [true, false] {
            let (mut stranger, mut c) = befriend(SKYWARD);
            let c = if friend { &mut c } else { &mut stranger };
            for room in [Room::Quarters, Room::Laboratory] {
                c.restore(room).unwrap();
                for _ in 0..room.days() {
                    c.wait().unwrap();
                }
            }
            c.heat_research = Research::Recovered(DistrictId(0));
            let (funds, exposure) = (c.funding(), c.researcher_exposure());
            c.study_heat_organ().unwrap();
            let price = if friend { STUDY_COST / 2 } else { STUDY_COST };
            assert_eq!(c.funding(), funds - price);
            let more = if friend { 0 } else { STUDY_EXPOSURE };
            assert_eq!(c.researcher_exposure(), exposure + more);
            // Falling out later does not undo a study that was done safely.
            c.add_standing(SKYWARD, -STANDING_LIMIT);
            assert_eq!(c.researcher_exposure(), exposure + more);
        }
    }

    #[test]
    fn standing_stops_at_the_limit_both_ways() {
        for sign in [1, -1] {
            let (mut c, _) = Campaign::prototype();
            let mut old = c.clone();
            old.preserve_pre_friends();
            for c in [&mut c, &mut old] {
                c.add_standing(CAISSON, sign * 15);
                c.add_standing(CAISSON, sign * 15);
            }
            assert_eq!(c.standing(CAISSON), sign * STANDING_LIMIT);
            // Older days keep the rules they were played by.
            assert_eq!(old.standing(CAISSON), sign * 30);
            assert!(!old.is_friend(CAISSON));
            assert_eq!(overnight(&mut old), []);
            old.begin_friendships();
            assert_eq!(old.standing(CAISSON), sign * STANDING_LIMIT);
            assert_eq!(old.is_friend(CAISSON), sign > 0);
        }
    }
}
