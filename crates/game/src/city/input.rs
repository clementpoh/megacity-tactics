//! What a key or a click does on the city map and the pages over it. Shortcuts and buttons go
//! through the same campaign commands, and each accepted order is written to the save.
mod debrief;
mod office;
mod sheet;

use super::hud::{self, Action, Errand, OfficePage, Rack, Screen, Selection};
use super::{CityLayer, PlayingTrial, day, title, view};
use crate::battle_view::{BattlePaused, BattleSim, Menu};
use crate::controls::{BACK, Bind, Bindings, CONFIRM, DISTRICTS};
use crate::fog::FogMemory;
use crate::results::MissionResults;
use crate::saves::Slot;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use sim::city::{Campaign, CityError, Goal, Graft, MissionPlan};
use sim::heat::DistrictId;
use sim::sites::Building;
use sim::soldiers::SoldierId;

/// Everything an order can read or change. A rendered trip holds BattlePaused until after the
/// final frame. A headless game can switch modes immediately.
#[derive(SystemParam)]
pub(super) struct Input<'w, 's> {
    commands: Commands<'w, 's>,
    elapsed: Local<'s, std::time::Duration>,
    time: Option<Res<'w, Time<Real>>>,
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    mouse: Option<ResMut<'w, ButtonInput<MouseButton>>>,
    bindings: Res<'w, Bindings>,
    selection: ResMut<'w, Selection>,
    city: ResMut<'w, CityLayer>,
    sim: Option<ResMut<'w, BattleSim>>,
    results: ResMut<'w, MissionResults>,
    fog: Option<ResMut<'w, FogMemory>>,
    roots: Query<'w, 's, (), With<view::CityRoot>>,
    save: Option<ResMut<'w, Slot>>,
    preferences: Option<Res<'w, title::Preferences>>,
}

pub(super) fn city_keys(In(click): In<Option<Action>>, menu: Option<Res<Menu>>, mut input: Input) {
    if !menu.is_some_and(|m| m.active()) {
        input.act(click);
    }
}

/// The next index, or the one before it, going round at either end.
fn step(index: usize, count: usize, next: bool) -> usize {
    let count = count.max(1);
    (index + if next { 1 } else { count - 1 }) % count
}

impl Input<'_, '_> {
    // Wall time only schedules existing journalled day orders. A suspended window cannot
    // silently spend several days. Fractional hours are presentation state.
    fn run_clock(&mut self, click: Option<Action>) -> bool {
        if let Some(Action::Speed(speed)) = click
            && self.city.campaign.signed()
        {
            if matches!(speed, 0 | 1 | 4 | 12) {
                self.selection.speed = speed;
                self.selection.screen = Screen::Map;
            }
            return true;
        }
        if self.selection.speed == 0 {
            return false;
        }
        if click.is_some()
            || self.keys.get_just_pressed().next().is_some()
            || self.selection.screen != Screen::Map
        {
            self.selection.speed = 0;
            return false;
        }
        let Some(time) = self.time.as_ref() else {
            return false;
        };
        if time.delta() > std::time::Duration::from_secs(1) {
            self.selection.speed = 0;
            return true;
        }
        *self.elapsed += time.delta() * u32::from(self.selection.speed);
        let ticks = self.elapsed.as_secs();
        if ticks == 0 {
            return true;
        }
        *self.elapsed -= std::time::Duration::from_secs(ticks);
        self.selection.hour += ticks as u8;
        if self.selection.hour >= 24 {
            self.selection.hour = 0;
            let before = self.city.campaign.charter_notice().to_owned();
            self.wait();
            use sim::city::CityEvent::*;
            if self.city.refusal.is_some()
                || before != self.city.campaign.charter_notice()
                || self
                    .city
                    .news
                    .iter()
                    .any(|e| !matches!(e, GrantPaid { .. } | LicencePaid { .. }))
            {
                self.selection.speed = 0;
            }
        }
        true
    }
    /// Hand the key or click to whatever is on top.
    fn act(&mut self, click: Option<Action>) {
        if self.city.campaign.ending().is_some() {
            return;
        }
        if let Some(plan) = self.city.campaign.mission() {
            return self.debrief(click, plan);
        }
        if self.run_clock(click) {
            return;
        }
        if matches!(self.selection.screen, Screen::Playtests { .. }) {
            return self.playtests(click);
        }
        // The sheet covers the page it opened from, so it takes every key first.
        if let Some(id) = self.selection.loadout {
            return self.sheet(click, id);
        }
        if self.open_sheet(click) || self.open_screen(click) {
            return;
        }
        match self.selection.screen {
            Screen::Squad(errand) => self.squad(click, errand),
            Screen::Map => self.map(click),
            _ if self.pressed(Bind::Landmarks) || self.back(click) => self.close(),
            Screen::Office => self.office(click),
            screen => self.reader(click, screen),
        }
    }

    fn pressed(&self, bind: Bind) -> bool {
        self.bindings.pressed(&self.keys, bind)
    }

    fn confirm(&self) -> bool {
        self.keys.just_pressed(CONFIRM)
    }

    fn back(&self, click: Option<Action>) -> bool {
        self.keys.just_pressed(BACK) || click == Some(Action::Back)
    }

    /// Which number key was pressed, from 0.
    fn number(&self) -> Option<usize> {
        DISTRICTS.iter().position(|&key| self.pressed(key))
    }

    /// Whether the player turned to the next page or the one before, if either.
    fn turn(&self, click: Option<Action>) -> Option<bool> {
        if self.pressed(Bind::Next) || click == Some(Action::Next) {
            Some(true)
        } else if self.pressed(Bind::Previous) || click == Some(Action::Previous) {
            Some(false)
        } else {
            None
        }
    }

    /// Give the campaign an order. Write it to the save if it was accepted, and keep the
    /// refusal to show if it was not.
    fn order<T>(
        &mut self,
        order: impl FnOnce(&mut Campaign) -> Result<T, CityError>,
        log: impl FnOnce(&mut Slot, T),
    ) -> bool {
        let outcome = order(&mut self.city.campaign);
        self.settle(outcome, log)
    }

    fn settle<T>(&mut self, outcome: Result<T, CityError>, log: impl FnOnce(&mut Slot, T)) -> bool {
        match outcome {
            Ok(value) => {
                self.city.refusal = None;
                if let Some(slot) = &mut self.save {
                    log(slot, value);
                }
                true
            }
            Err(error) => {
                self.city.refusal = Some(error);
                false
            }
        }
    }

    fn still(&self) -> bool {
        self.preferences.as_ref().is_some_and(|p| p.still)
    }

    fn show(&mut self, screen: Screen) {
        self.selection.screen = screen;
        self.city.refusal = None;
    }

    fn playtests(&mut self, click: Option<Action>) {
        if self.back(click) {
            self.selection.screen = Screen::Map;
            return;
        }
        let index = match click {
            Some(Action::Play(i)) => Some(i),
            _ => self.number(),
        };
        let Some(start) = index.and_then(|i| crate::playtest::checkpoints::STARTS.get(i)) else {
            return;
        };
        let Some(sim) = &mut self.sim else { return };
        match start.launch(sim) {
            Ok(memory) => {
                let trial = PlayingTrial(sim.location());
                // Neither a key nor the click that chose a checkpoint may
                // also issue an order or file a report on the first frame.
                self.keys.clear();
                if let Some(mouse) = &mut self.mouse {
                    mouse.clear();
                }
                self.results.0 = None;
                self.selection.screen = Screen::Playtests { failed: false };
                self.commands.insert_resource(memory);
                self.commands.insert_resource(trial);
                self.commands.remove_resource::<BattlePaused>();
            }
            Err(error) => {
                warn!("Cannot open {}: {error}", start.label);
                self.selection.screen = Screen::Playtests { failed: true };
            }
        }
    }

    /// The keys and buttons that open a page from anywhere on the map.
    fn open_screen(&mut self, click: Option<Action>) -> bool {
        let screen = self.selection.screen;
        let on_roster = screen == Screen::Office
            && matches!(
                self.selection.office,
                OfficePage::Roster | OfficePage::Knacks
            );
        if let Some(Action::Charter(tab, page)) = click {
            self.selection.office = OfficePage::Charter(tab, page);
            self.show(Screen::Office);
        } else if screen == Screen::Map && (self.confirm() || click == Some(Action::Playtests)) {
            self.selection.screen = Screen::Playtests { failed: false };
        } else if let Some(Action::File(site)) = click {
            self.show(Screen::File(site));
        } else if self.pressed(Bind::Office) || click == Some(Action::Office) {
            self.selection.knack_view = hud::KnackView::Rewards;
            self.selection.office = OfficePage::Roster;
            self.show(if screen == Screen::Office {
                Screen::Map
            } else {
                Screen::Office
            });
        } else if click == Some(Action::Senate) || (on_roster && self.pressed(Bind::Two)) {
            self.selection.office = OfficePage::Senate;
            self.show(Screen::Office);
        } else if let Some(Action::Faction(faction)) = click {
            self.selection.office = OfficePage::Factions(faction);
            self.show(Screen::Office);
        } else if let Some(Action::Catalogue(topic)) = click {
            self.selection.screen = Screen::Office;
            self.selection.office = OfficePage::Catalogue(topic);
            self.city.open_page(topic);
        } else if self.pressed(Bind::Mail) || click == Some(Action::Mail) {
            self.selection.screen = if matches!(screen, Screen::Mail(_)) {
                Screen::Map
            } else {
                Screen::Mail(0)
            };
        } else if self.pressed(Bind::Incident) && screen == Screen::Map {
            let c = &self.city.campaign;
            let district = c.districts().get(self.selection.selected(c));
            if let Some(case) = district.and_then(|d| c.incident(d.id)) {
                self.selection.screen = Screen::File(case.location.building());
            }
        } else if let Screen::File(site) = screen {
            return self.plan_raid(click, site);
        } else {
            return false;
        }
        true
    }

    /// Pick a squad to raid the building on the open file.
    fn plan_raid(&mut self, click: Option<Action>, site: Building) -> bool {
        let goal = match click {
            Some(Action::Raid(goal)) => Some(goal),
            _ => self.number().and_then(|i| Goal::ALL.into_iter().nth(i)),
        };
        let Some(goal) = goal else { return false };
        let c = &self.city.campaign;
        let refusal = c.can_raid(site, goal).err();
        if refusal.is_none()
            && let Some(lineup) = c.roster().lineup(c.day())
        {
            self.selection.squad = lineup.members().map(|s| s.id).collect();
            self.selection.screen = Screen::Squad(Errand::Raid(site, goal));
        }
        self.city.refusal = refusal;
        true
    }

    fn squad(&mut self, click: Option<Action>, errand: Errand) {
        if self.back(click) {
            self.show(match errand {
                Errand::Case(_) => Screen::Map,
                Errand::Raid(site, _) => Screen::File(site),
            });
            return;
        }
        let members = self.city.campaign.roster().members();
        let toggle = match click {
            Some(Action::Toggle(id)) => Some(id),
            _ => self
                .number()
                .and_then(|i| members.get(i))
                .map(|m| m.soldier.id),
        };
        if let Some(id) = toggle {
            self.toggle(id);
            return;
        }
        if self.selection.squad.is_empty() || !(self.confirm() || click == Some(Action::Deploy)) {
            return;
        }
        let ids = std::mem::take(&mut self.selection.squad);
        self.selection.screen = Screen::Map;
        match errand {
            Errand::Case(index) => self.launch(index, |c, d| c.launch_with_squad(d, &ids)),
            Errand::Raid(site, goal) => {
                let mut districts = self.city.campaign.districts().iter();
                if let Some(index) = districts.position(|d| d.id == site.district()) {
                    self.launch(index, |c, _| c.raid(site, goal, &ids));
                }
            }
        }
    }

    /// Add an agent to the squad under review, or take them out of it.
    fn toggle(&mut self, id: SoldierId) {
        let c = &self.city.campaign;
        if let Some(at) = self.selection.squad.iter().position(|&s| s == id) {
            self.selection.squad.remove(at);
        } else if self.selection.squad.len() < sim::soldiers::FIELD_SIZE
            && c.roster()
                .members()
                .iter()
                .any(|m| m.soldier.id == id && m.ready_day <= c.day())
        {
            self.selection.squad.push(id);
        }
    }

    /// Leave a page for the one behind it.
    fn close(&mut self) {
        if self.selection.screen != Screen::Office {
            self.selection.screen = Screen::Map;
            return;
        }
        let c = &self.city.campaign;
        self.selection.office = match self.selection.office {
            OfficePage::Roster
            | OfficePage::Knacks
            | OfficePage::Fieldwork
            | OfficePage::Streetcraft
            | OfficePage::Talents(_) => {
                self.selection.screen = Screen::Map;
                return;
            }
            OfficePage::History(id, _) => {
                let changed =
                    id == sim::soldiers::TOMAS && c.changed() == sim::city::Changed::Tomas;
                if changed || c.roster().missing().iter().any(|(s, _)| s.id == id) {
                    OfficePage::Roster
                } else {
                    c.memorial()
                        .position(|entry| entry.agent == id)
                        .map_or(OfficePage::Person(id), |i| {
                            OfficePage::Memorial(i / hud::MEMORIAL_PAGE)
                        })
                }
            }
            _ => OfficePage::Roster,
        };
    }

    /// The tour, the letters and the building files.
    fn reader(&mut self, click: Option<Action>, screen: Screen) {
        if let Some(next) = self.turn(click) {
            self.selection.screen = match screen {
                Screen::Tour(i) => Screen::Tour(step(i, Building::LANDMARKS.len(), next)),
                Screen::File(site) => {
                    let sites: Vec<_> = Building::all()
                        .filter(|b| b.district() == site.district())
                        .collect();
                    let index = sites
                        .iter()
                        .position(|b| *b == site)
                        .expect("registered building");
                    Screen::File(sites[step(index, sites.len(), next)])
                }
                Screen::Mail(i) => Screen::Mail(step(i, self.city.news.len(), next)),
                Screen::Map | Screen::Office | Screen::Squad(_) | Screen::Playtests { .. } => {
                    Screen::Map
                }
            };
            return;
        }
        if click == Some(Action::StandAside) {
            let outcome = self.city.campaign.stand_aside();
            if outcome.is_ok()
                && let Some(slot) = &mut self.save
            {
                slot.stand_aside();
            }
            self.city.record(outcome);
            *self.selection = Selection::default();
            return;
        }
        // Dossiers can only dispatch to the incident shown on the open file.
        if let (Screen::File(site), Some(Action::Launch(index) | Action::Review(index))) =
            (screen, click)
            && let Some(d) = self.city.campaign.districts().get(index)
            && let Some(case) = self.city.campaign.incident(d.id)
            && case.location.building() == site
        {
            self.selection.screen = Screen::Map;
            self.answer(index, matches!(click, Some(Action::Review(_))));
        }
    }

    fn map(&mut self, click: Option<Action>) {
        if self.pressed(Bind::Landmarks) || click == Some(Action::Landmarks) {
            self.selection.screen = Screen::Tour(0);
            return;
        }
        let action = match click {
            Some(Action::Launch(_) | Action::Review(_)) => click,
            _ if self.pressed(Bind::Wait) => Some(Action::Wait),
            _ => self.number().map(Action::Launch).or(click),
        };
        match action {
            Some(Action::Select(i)) => {
                self.selection.index = Some(i);
                self.city.refusal = None;
            }
            Some(Action::Wait) => {
                if let Some(passing) = self.wait()
                    && !self.still()
                    && !self.roots.is_empty()
                {
                    self.commands.insert_resource(passing);
                }
                *self.selection = Selection::default();
            }
            Some(Action::News) => {
                self.selection.news = step(self.selection.news, self.city.news.len(), true);
            }
            Some(Action::Heat) => self.selection.heat = !self.selection.heat,
            Some(Action::Launch(i)) => self.answer(i, false),
            Some(Action::Review(i)) => self.answer(i, true),
            _ => {}
        }
    }

    /// Let a day go by. The night to show on the map comes back, unless the order was refused.
    fn wait(&mut self) -> Option<day::Passing> {
        self.selection.hour = 0;
        *self.elapsed = Default::default();
        let outcome = self.city.campaign.wait();
        let passing = outcome.as_deref().ok().map(day::Passing::new);
        if passing.is_some()
            && let Some(slot) = &mut self.save
        {
            slot.wait();
        }
        self.city.record(outcome);
        passing
    }

    /// Answer the case in a district. Some cases open the squad review first.
    fn answer(&mut self, index: usize, review: bool) {
        let c = &self.city.campaign;
        let Some(district) = c.districts().get(index) else {
            return;
        };
        self.selection.index = Some(index);
        if self.sim.is_none() {
            return;
        }
        if let Some(case) = c.incident(district.id)
            && let Some(lineup) = c.roster().lineup(c.day())
            && (review
                || case.early_ward.is_some()
                || case.third_shift.is_some()
                || case.two_taps.is_some()
                || case.graft == Some(Graft::Bulwark)
                || case.contact.is_some()
                // Keep the opportunity to hold back a reserve on larger teams.
                || lineup.members().count() > sim::soldiers::STARTING_AGENTS)
        {
            self.selection.squad = lineup.members().map(|s| s.id).collect();
            self.show(Screen::Squad(Errand::Case(index)));
            return;
        }
        self.launch(index, |c, district| c.launch(district));
    }

    /// Send a squad to a district and hand the window to the battle.
    fn launch(
        &mut self,
        index: usize,
        order: impl FnOnce(&mut Campaign, DistrictId) -> Result<MissionPlan, CityError>,
    ) {
        let district = self.city.campaign.districts().get(index).map(|d| d.id);
        let Some(district) = district else { return };
        self.selection.index = Some(index);
        let Some(sim) = &mut self.sim else { return };
        let plan = match order(&mut self.city.campaign, district) {
            Ok(plan) => plan,
            Err(error) => {
                self.city.refusal = Some(error);
                return;
            }
        };
        self.city.refusal = None;
        self.city.news.clear();
        // Headless dispatch can enable battle input in this same frame.
        // Consume the district shortcut before it can select a shot mode.
        if let Some(&key) = DISTRICTS.get(index) {
            self.keys.clear_just_pressed(self.bindings.key(key));
        }
        self.selection.hour = 0;
        *self.elapsed = Default::default();
        sim.launch_campaign(plan, &self.city.campaign);
        if let Some(fog) = &mut self.fog {
            **fog = FogMemory::default();
        }
        self.results.0 = None;
        if self.roots.is_empty() {
            self.commands.remove_resource::<BattlePaused>();
        } else {
            let flight = view::Flight::new(plan.location.building());
            self.commands.insert_resource(flight);
        }
    }
}
