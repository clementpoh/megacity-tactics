//! City controls share the street HUD's typography and hit-test the rendered controls.
use super::{
    CityLayer, CityPanel, day, days_text, event_line, explain, hub,
    landmarks::{HOUSE, PALACE, SITES},
    signed, view,
};
use crate::controls::{Bind, DISTRICTS};
use crate::keycap::{self, ENTER, ESC, KeyButton, Keycap};
use crate::results::{FactionNames, MissionResults};
use crate::symbols::{Crest, Mark, Symbol, Symbols};
use bevy::prelude::*;
use sim::sites::Building;
mod files;
pub(crate) use files::difference as gear_difference;
mod standing;
pub use files::{Bookmarks, Kit};
pub(super) use files::{Desk, give, type_name};
pub(super) use files::{GREEN, RULE, SEAL, STOCK};
pub(super) use files::{Rack, SLOT_ORDER, Shelf, Topic, adjacent_topic, from_ferrymen, step};
pub(super) use files::{
    allies, board, bureau, discovery, lender, live_finding, raid, research, senate, sharing,
};
use sim::soldiers::SoldierId;
use sim::{
    city::{Campaign, CityEvent, District, Goal, Incident},
    disclosure::{
        Filing, PANORAMA_CREDIT, PAX_ASSISTANCE, Route, SENATE_PROTECTION, SENATE_STIPEND, Support,
    },
    heat::{DECAY_PER_DAY, EXPOSE_AT, INQUIRY_AT},
    results::{Disclosure, Stance},
};

const INK: Color = Color::srgb(0.045, 0.115, 0.15);
const PANEL: Color = Color::srgba(0.04, 0.105, 0.14, 0.96);
const RIM: Color = Color::srgba(0.58, 0.83, 0.84, 0.48);
const WHITE: Color = Color::srgb(0.98, 0.99, 0.95);
const MUTED: Color = Color::srgb(0.69, 0.80, 0.82);
const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
const GOLD: Color = Color::srgb(1., 0.79, 0.39);
const CORAL: Color = Color::srgb(1., 0.57, 0.49);

#[derive(Default, Copy, Clone, PartialEq, Eq, Debug)]
pub(super) enum Screen {
    #[default]
    Map,
    Squad(Errand),
    Playtests {
        failed: bool,
    },
    Office,
    Mail(usize),
    Tour(usize),
    File(Building),
}

/// What the squad under review is being sent to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Errand {
    /// The case in this district, by its place in the list.
    Case(usize),
    Raid(Building, Goal),
}

impl OfficePage {
    /// The knacks listed on this page. Keep each page to at most eight rows.
    pub(super) fn knacks(self) -> Option<&'static [sim::soldiers::Knack]> {
        use sim::soldiers::Knack::*;
        match self {
            Self::Knacks => Some(&[
                Quickdraw, Deadeye, Sentinel, Steady, Spotter, Knifework, Anatomist,
            ]),
            Self::Fieldwork => Some(&[
                Medic, Bearer, Usher, Breacher, QuietHands, Bouncer, Breakfall,
            ]),
            Self::Streetcraft => Some(&[
                Guardian,
                AfterYou,
                Scrambler,
                Judo,
                LoadBearer,
                Discretion,
                PressLiaison,
                BorrowedEyes,
            ]),
            Self::Talents(0) => Some(&[
                Catfoot,
                Slipstream,
                Sidestep,
                FollowThrough,
                Wrestler,
                Counterweight,
                Opportunist,
            ]),
            Self::Talents(1) => Some(&[
                FiremansLift,
                Relay,
                SecondPairOfHands,
                LastOneOut,
                StayWithMe,
                FamiliarFace,
                TrafficWarden,
                SteadyVoice,
            ]),
            Self::Talents(2) => Some(&[
                Plumber,
                LiveWire,
                Doorman,
                FurnitureMover,
                Locksmith,
                Improviser,
            ]),
            Self::Talents(3) => Some(&[
                WaterReader,
                ColdReader,
                HeatSense,
                Matador,
                Undertow,
                BadFeeling,
                DejaVu,
            ]),
            Self::Talents(_) => Some(&sim::soldiers::Knack::PAIRS),
            _ => None,
        }
    }
}

#[derive(Default, Copy, Clone, PartialEq, Eq, Debug)]
pub(super) enum OfficePage {
    Charter(u8, usize),
    #[default]
    Roster,
    Directory,
    Returnees,
    Knacks,
    /// The second page of knacks.
    Fieldwork,
    /// The third, which ends with the uncanny one.
    Streetcraft,
    Talents(usize),
    OneAway(usize),
    Rooms(usize),
    Laboratory,
    Research(Shelf),
    Staff(usize),
    Outposts,
    /// A finding to trade, and the faction it would go to.
    Sharing(sim::city::Knowledge, Option<sim::grid::FactionId>),
    Board {
        board: sim::boards::Board,
        /// The chosen question.
        question: usize,
        page: usize,
    },
    Captives(usize),
    Statements(usize),
    Lender,
    /// Where the Bureau stands with one faction.
    Factions(sim::grid::FactionId),
    Memorial(usize),
    Inspectors,
    Senate,
    Catalogue(files::Topic),
    Person(SoldierId),
    History(SoldierId, usize),
}

pub(super) const HISTORY_PAGE: usize = 5;
pub(super) const MEMORIAL_PAGE: usize = 4;

pub(super) fn adjacent_file(c: &Campaign, id: SoldierId, next: bool) -> OfficePage {
    let roster = c.roster();
    let ids: Vec<_> = roster
        .members()
        .iter()
        .map(|m| m.soldier.id)
        .chain(roster.candidate(c.day()).map(|s| s.id))
        .collect();
    let Some(i) = ids.iter().position(|other| *other == id) else {
        return OfficePage::Roster;
    };
    let step = if next { 1 } else { ids.len() - 1 };
    OfficePage::Person(ids[(i + step) % ids.len()])
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum KnackView {
    #[default]
    Rewards,
    Deed(sim::soldiers::Knack),
    Deeds,
}

#[derive(Resource, Default)]
pub(super) struct Selection {
    pub speed: u8,
    pub hour: u8,
    pub knack_view: KnackView,
    pub specimen: Option<sim::city::SpecimenChoice>,
    pub recipients: bool,
    pub index: Option<usize>,
    pub news: usize,
    pub heat: bool,
    pub office: OfficePage,
    pub squad: Vec<SoldierId>,
    /// The equipment sheet, open over the squad or personnel page it came from.
    pub loadout: Option<SoldierId>,
    pub rack: Rack,
    /// The saved kits, open beside the slots.
    pub kits: Option<Desk>,
    pub screen: Screen,
}

impl Selection {
    pub(super) fn selected(&self, c: &Campaign) -> usize {
        self.index.unwrap_or_else(|| {
            c.districts()
                .iter()
                .enumerate()
                .filter_map(|(i, d)| c.incident(d.id).map(|a| (a.days_left, i)))
                .min()
                .map_or(0, |(_, i)| i)
        })
    }
    pub fn reset_news(&mut self) {
        self.news = 0;
        self.heat = false;
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Speed(u8),
    Charter(u8, usize),
    CharterOrder(&'static str, u64),
    Select(usize),
    Playtests,
    Play(usize),
    Landmarks,
    Office,
    Mail,
    Recruit,
    Review(usize),
    Toggle(SoldierId),
    Deploy,
    Memorial,
    OneAway,
    KnackRow(sim::soldiers::Knack),
    ToggleDeeds,
    Inspectors,
    Senate,
    Catalogue(files::Topic),
    History(SoldierId, usize),
    Personnel(SoldierId),
    Loadout(SoldierId),
    Slot(sim::equipment::Slot),
    Slots,
    Equip(sim::equipment::Item),
    Buy(sim::equipment::Item),
    /// Buy it from the Ferrymen instead.
    Smuggle(sim::equipment::Item),
    /// Open the saved kits.
    Kits,
    /// Give a saved kit to the agent on the sheet.
    Kit(usize),
    NameKit,
    SaveKit,
    DropKit,
    Roster,
    Directory,
    Rooms,
    Visit,
    Laboratory,
    ResearchDesk,
    Research(sim::projects::Project),
    License(sim::projects::Project),
    Staff,
    Outposts,
    Employ(sim::staff::Profession),
    LetGo(SoldierId),
    Lease(sim::outposts::Outpost),
    EndLease(sim::outposts::Outpost),
    Sharing(sim::city::Knowledge),
    Recipients(sim::city::Knowledge, sim::grid::FactionId),
    Share(
        sim::city::Knowledge,
        sim::grid::FactionId,
        sim::city::Payment,
    ),
    Graft(SoldierId),
    /// Open the case board at the current act.
    CaseBoard,
    Board(sim::boards::Board),
    Thread(sim::boards::Thread),
    MoreEvidence,
    TestLink(sim::city::Link),
    Captives,
    Settle(sim::city::CaptiveId, sim::city::Fate),
    Question(sim::city::CaptiveId),
    Statements,
    /// The page about whichever faction matters most today.
    Factions,
    Faction(sim::grid::FactionId),
    Ally(crate::saves::Pact),
    Lender,
    Borrow,
    Repay,
    Expose(sim::city::LenderVerdict),
    UseStatement(sim::city::StatementId, sim::city::StatementUse),
    Returnees,
    SuppressLink,
    ScreenPatients,
    AssessExposure,
    StudyHeatOrgan,
    StudyVatborn,
    Specimen(sim::city::SpecimenChoice),
    ChangeSpecimen,
    Restore(sim::headquarters::Room),
    /// Let raiders take what they came for.
    StandAside,
    Dig,
    Build(u8, sim::headquarters::Room),
    File(Building),
    Previous,
    Next,
    Back,
    Wait,
    Launch(usize),
    /// Choose a squad to raid the building on the open file.
    Raid(Goal),
    News,
    Heat,
    Debrief(Disclosure),
    Recipient(Route),
}

impl Action {
    pub fn background(self, over: bool) -> Color {
        match (self, over) {
            (Self::Launch(_) | Self::Debrief(_) | Self::Recipient(_), true) => WHITE,
            (Self::Launch(_) | Self::Debrief(_) | Self::Recipient(_), false) => MINT,
            (Self::Slot(_) | Self::Equip(_) | Self::Thread(_), true) => files::CARD_LIT,
            (Self::Slot(_) | Self::Equip(_) | Self::Thread(_), false) => files::CARD,
            (Self::KnackRow(_), true) => Color::srgba(0.12, 0.45, 0.35, 0.14),
            (Self::KnackRow(_), false) => Color::NONE,
            (Self::Select(_), false) => PANEL,
            (_, true) => Color::srgb(0.16, 0.35, 0.39),
            _ => Color::srgb(0.12, 0.23, 0.27),
        }
    }
}

fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}
fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}
#[derive(Component)]
pub(super) struct BlocksMap;

fn plate(node: Node) -> impl Bundle {
    (
        CityPanel,
        GlobalZIndex(10),
        BlocksMap,
        Node {
            position_type: PositionType::Absolute,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            ..node
        },
        BackgroundColor(PANEL),
        BorderColor::all(RIM),
    )
}

impl Mark {
    fn recipient(route: Route) -> Option<Self> {
        use sim::sites::{PANORAMA, PAX, SENATE};
        match route {
            Route::Pax => Self::of(PAX),
            Route::Panorama => Self::of(PANORAMA),
            Route::Senate => Self::of(SENATE),
            Route::Suppress => Some(Self::Symbol(Symbol::Suppress)),
            Route::Publish => Some(Self::Symbol(Symbol::Publish)),
        }
    }
}

struct Layout {
    portraits: crate::portraits::Portraits,
    icons: crate::knack_icons::KnackIcons,
    pictures: Option<AssetServer>,
    symbols: Symbols,
    keys: crate::controls::Bindings,
    size: Vec2,
    margin: f32,
    small: bool,
    regular: Handle<Font>,
    bold: Handle<Font>,
}

impl Layout {
    fn label(&self, text: impl Into<String>, size: f32, color: Color, bold: bool) -> impl Bundle {
        let font = if bold { &self.bold } else { &self.regular };
        (
            Text::new(text),
            TextFont::from_font_size(if self.small {
                (size * 0.85).max(12.)
            } else {
                size
            })
            .with_font(font.clone()),
            TextColor(color),
        )
    }
    fn mark(&self, p: &mut ChildSpawnerCommands, mark: Mark, size: f32, color: Color) {
        self.symbols.mark(p, mark, size, color);
    }

    /// A line of text that opens with the symbol for what it counts.
    fn tally(
        &self,
        p: &mut ChildSpawnerCommands,
        symbol: Symbol,
        text: impl Into<String>,
        size: f32,
        color: Color,
        bold: bool,
    ) {
        self.noted(p, Some(Mark::Symbol(symbol)), text, size, color, bold);
    }

    /// A line of text that opens with a picture, if there is one for it.
    fn noted(
        &self,
        p: &mut ChildSpawnerCommands,
        mark: Option<Mark>,
        text: impl Into<String>,
        size: f32,
        color: Color,
        bold: bool,
    ) {
        p.spawn(row(4.)).with_children(|p| {
            if let Some(mark) = mark {
                self.mark(p, mark, size + 2., color);
            }
            p.spawn(self.label(text, size, color, bold));
        });
    }

    fn button(&self, parent: &mut ChildSpawnerCommands, action: Action, text: impl Into<String>) {
        self.choice(parent, action, text, None);
    }

    /// A button with a picture between its key and its words.
    fn choice(
        &self,
        parent: &mut ChildSpawnerCommands,
        action: Action,
        text: impl Into<String>,
        mark: Option<Mark>,
    ) {
        let key = match action {
            Action::Rooms if self.size.x >= 1100. => Some(ENTER),
            Action::Playtests if self.size.x > 1080. => Some(ENTER),
            Action::Office if self.size.x > 1140. => Some(self.keys.key(Bind::Office).into()),
            Action::Mail if self.size.x > 1140. => Some(self.keys.key(Bind::Mail).into()),
            Action::Landmarks if self.size.x > 1020. => Some(self.keys.key(Bind::Landmarks).into()),
            Action::Wait if self.size.x > 815. => Some(self.keys.key(Bind::Wait).into()),
            Action::Back | Action::ChangeSpecimen => Some(ESC),
            Action::Specimen(sim::city::SpecimenChoice::Return) => {
                Some(self.keys.key(Bind::One).into())
            }
            Action::Specimen(sim::city::SpecimenChoice::Retain) => {
                Some(self.keys.key(Bind::Two).into())
            }
            Action::Play(i) | Action::Launch(i) => Some(self.keys.key(DISTRICTS[i]).into()),
            Action::Raid(goal) => Goal::ALL
                .iter()
                .position(|&g| g == goal)
                .map(|i| self.keys.key(DISTRICTS[i]).into()),
            Action::Recipient(route) => Route::RECIPIENTS
                .iter()
                .position(|&r| r == route)
                .map(|i| self.keys.key(DISTRICTS[i]).into()),
            Action::Loadout(_) => Some(self.keys.key(Bind::Equipment).into()),
            Action::OneAway | Action::ToggleDeeds => Some(self.keys.key(Bind::Three).into()),
            Action::Senate => Some(self.keys.key(Bind::Two).into()),
            Action::Returnees => Some(self.keys.key(Bind::One).into()),
            Action::SuppressLink | Action::ScreenPatients | Action::AssessExposure => Some(ENTER),
            Action::Deploy | Action::Debrief(Disclosure::Suppress) => Some(ENTER),
            Action::Debrief(Disclosure::Selective) => Some(self.keys.key(Bind::Two).into()),
            Action::Debrief(Disclosure::Publish) => Some(self.keys.key(Bind::Three).into()),
            _ => None,
        };
        self.marked(parent, action, text, key, mark);
    }

    fn control(
        &self,
        parent: &mut ChildSpawnerCommands,
        action: Action,
        text: impl Into<String>,
        key: Option<Keycap>,
    ) {
        self.marked(parent, action, text, key, None);
    }

    fn marked(
        &self,
        parent: &mut ChildSpawnerCommands,
        action: Action,
        text: impl Into<String>,
        key: Option<Keycap>,
        mark: Option<Mark>,
    ) {
        let primary = matches!(
            action,
            Action::Launch(_) | Action::Debrief(_) | Action::Recipient(_)
        );
        let pad = if self.small { 7. } else { 13. };
        parent
            .spawn((
                action,
                KeyButton,
                Node {
                    flex_shrink: 0.,
                    justify_content: if matches!(action, Action::Toggle(_)) {
                        JustifyContent::Center
                    } else {
                        default()
                    },
                    padding: UiRect::axes(
                        px(pad),
                        px(match action {
                            // Keep these controls compact on long lists.
                            Action::Sharing(_) | Action::OneAway | Action::ToggleDeeds => 3.,
                            _ if primary => pad,
                            _ => pad * 0.65,
                        }),
                    ),
                    border_radius: BorderRadius::all(px(7)),
                    ..row(if self.small { 5. } else { 7. })
                },
                BackgroundColor(action.background(false)),
            ))
            .with_children(|p| {
                if let Some(key) = key {
                    if self.small {
                        keycap::compact(p, &self.bold, key);
                    } else {
                        keycap::cap(p, &self.bold, key);
                    }
                }
                let color = if primary { INK } else { WHITE };
                if let Some(mark) = mark {
                    self.mark(p, mark, if self.small { 18. } else { 22. }, color);
                }
                p.spawn(self.label(text, if primary { 17. } else { 15. }, color, true));
            });
    }

    fn header(&self, commands: &mut Commands, c: &Campaign, selection: &Selection) {
        let m = self.margin;
        let count = c
            .districts()
            .iter()
            .filter(|d| c.incident(d.id).is_some())
            .count();
        let pad = UiRect::axes(px(m), px(m * 0.55));
        commands
            .spawn(plate(Node {
                top: px(m),
                left: px(m),
                padding: pad,
                ..row(m)
            }))
            .with_children(|p| {
                if self.size.x > 850. {
                    // The three landmarks of the Hub.
                    p.spawn(row(3.)).with_children(|p| {
                        for (w, h) in [(6., 12.), (4., 27.), (7., 15.)] {
                            p.spawn((
                                Node {
                                    width: px(w),
                                    height: px(h),
                                    align_self: AlignSelf::FlexEnd,
                                    border_radius: BorderRadius::all(px(2)),
                                    ..default()
                                },
                                BackgroundColor(GOLD),
                            ));
                        }
                    });
                }
                if self.size.x > 760. {
                    p.spawn(self.label("DAYMARK", 25., WHITE, true));
                }
                p.spawn(self.label(format!("Day {}", c.day()), 17., GOLD, true));
                let funds = format!("Funding  {}", c.funding());
                self.tally(p, Symbol::Funds, funds, 16., MINT, true);
                if self.size.x > 1100. {
                    self.tally(
                        p,
                        Symbol::Secrecy,
                        format!("Secrecy  {}", c.secrecy()),
                        16.,
                        if c.secrecy() <= sim::pressure::PANIC_LEVEL {
                            CORAL
                        } else {
                            WHITE
                        },
                        true,
                    );
                }
            });
        commands
            .spawn(plate(Node {
                top: px(m),
                right: px(m),
                padding: pad,
                ..row(8.)
            }))
            .with_children(|p| {
                if self.size.x > 1340. {
                    p.spawn(self.label(
                        format!("{count} open incident{}", if count == 1 { "" } else { "s" }),
                        16.,
                        GOLD,
                        true,
                    ));
                }
                for (action, label) in [
                    (
                        Action::Charter(0, 0),
                        if c.expedition().is_some() || (c.signed() && (29..=30).contains(&c.day()))
                        {
                            "Charter !"
                        } else {
                            "Charter"
                        },
                    ),
                    (Action::Playtests, "Playtests"),
                    (Action::Office, if c.on_probation() { "HQ !" } else { "HQ" }),
                    (Action::Mail, "Mail"),
                    (Action::Landmarks, "Landmarks"),
                    (Action::Wait, "Wait a day"),
                ] {
                    if action == Action::Wait && selection.speed > 0 {
                        self.button(
                            p,
                            Action::Speed(0),
                            format!("Pause · {:02}h ×{}", selection.hour, selection.speed),
                        );
                    } else {
                        self.button(p, action, label);
                    }
                }
            });
    }

    /// The caption while a day goes by: the date, then each new case as the camera finds it.
    fn passing(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        caption: day::Caption,
        names: &FactionNames,
    ) {
        let m = self.margin;
        commands
            .spawn(plate(Node {
                bottom: px(m),
                left: px(m),
                right: px(m),
                padding: UiRect::all(px(m)),
                ..row(m)
            }))
            .with_children(|p| {
                p.spawn(self.label(format!("Day {}", c.day()), 23., GOLD, true));
                let fill = Node {
                    flex_grow: 1.,
                    min_width: px(0),
                    ..row(m * 0.7)
                };
                p.spawn(fill).with_children(|p| {
                    let day::Caption::Case(event, building) = caption else {
                        return;
                    };
                    let district = building.district();
                    if let Some(case) = c.incident(district) {
                        let symbol = incident_symbol(c, district, case);
                        p.spawn(self.symbols.symbol(symbol, 26., GOLD));
                    }
                    let line = Node {
                        flex_grow: 1.,
                        min_width: px(0),
                        ..default()
                    };
                    p.spawn((
                        line,
                        self.label(event_line(&event, c, names), 17., WHITE, true),
                    ));
                });
                p.spawn(self.label("Any key to skip", 14., MUTED, false));
            });
    }

    fn playtests(&self, commands: &mut Commands, failed: bool) {
        use crate::playtest::checkpoints::STARTS;
        use sim::battle::trial::TrialKind::*;
        let width = (self.size.x - self.margin * 2.).min(540.);
        commands
            .spawn(plate(Node {
                width: px(width),
                left: px((self.size.x - width) / 2.),
                top: px(((self.size.y - if self.small { 458. } else { 588. }) / 2.).max(4.)),
                padding: UiRect::all(px(self.margin)),
                ..column(if self.small { 3. } else { 5. })
            }))
            .with_children(|p| {
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(5.)
                })
                .with_children(|p| {
                    p.spawn(self.label("PLAYTESTS", 21., MINT, true));
                    self.button(p, Action::Back, "Back");
                });
                p.spawn(self.label(
                    "Standalone    ·    Each choice starts a new attempt",
                    15.,
                    MUTED,
                    false,
                ));
                let mut previous = None;
                for (i, start) in STARTS.iter().enumerate() {
                    if previous != Some(start.kind) {
                        previous = Some(start.kind);
                        let title = match start.kind {
                            EastWard => "EAST WARD    /    Rescue the nurse",
                            LastTram => "THE LAST TRAM    /    Evacuate three people",
                            DryLedger => "THE DRY LEDGER    /    Investigate both sites",
                        };
                        p.spawn(self.label(title, 16., GOLD, true));
                    }
                    self.button(p, Action::Play(i), start.label);
                }
                if failed {
                    p.spawn(self.label(
                        "Could not load this start. Try another.",
                        15.,
                        CORAL,
                        true,
                    ));
                } else {
                    p.spawn(row(6.)).with_children(|p| {
                        keycap::compact(p, &self.bold, ESC);
                        p.spawn(self.label("then", 14., MUTED, false));
                        keycap::compact(p, &self.bold, ENTER);
                        p.spawn(self.label("Return here from a playtest", 14., MUTED, false));
                    });
                }
            });
    }

    fn landmark(&self, commands: &mut Commands, index: usize) {
        let m = self.margin;
        commands
            .spawn(plate(Node {
                left: px(m),
                right: px(m),
                bottom: px(m),
                padding: UiRect::all(px(m)),
                justify_content: JustifyContent::SpaceBetween,
                ..row(5.)
            }))
            .with_children(|p| {
                p.spawn(column(2.)).with_children(|p| {
                    p.spawn(self.label(
                        format!(
                            "DAYMARK    /    LANDMARKS    {} of {}",
                            index + 1,
                            SITES.len()
                        ),
                        14.,
                        GOLD,
                        true,
                    ));
                    p.spawn(self.label(Building::LANDMARKS[index].name(), 23., WHITE, true));
                });
                p.spawn(row(6.)).with_children(|p| {
                    self.button(p, Action::File(Building::LANDMARKS[index]), "File");
                    self.button(p, Action::Previous, "Previous");
                    self.button(p, Action::Next, "Next");
                    self.button(p, Action::Back, if self.small { "Map" } else { "City map" });
                });
            });
    }

    fn marker(
        &self,
        commands: &mut Commands,
        c: &Campaign,
        d: &District,
        i: usize,
        selected: bool,
    ) {
        let incident = c.incident(d.id);
        let raided = raid::at_door(c, d.id).is_some();
        let closed = c.closed_for(d.id);
        let (status, tint) = if raided {
            ("Raid today".to_owned(), CORAL)
        } else if let Some(days) = closed {
            (format!("Closed  {days}d"), CORAL)
        } else if let Some(a) = incident {
            if a.early_ward.is_some() {
                (format!("Early Ward · {}d", a.days_left), MINT)
            } else if a.third_shift.is_some() {
                (format!("B42 · {}d", a.days_left), MINT)
            } else if a.two_taps.is_some() {
                (format!("Two Taps · {}d", a.days_left), MINT)
            } else if let Some(contact) = a.contact {
                (format!("{} · {}d", contact.name(), a.days_left), MINT)
            } else if a.graft == Some(sim::city::Graft::Bulwark) {
                (format!("Bulwark  {}d", a.days_left), CORAL)
            } else if a.graft == Some(sim::city::Graft::Vatborn) {
                (format!("Vatborn  {}d", a.days_left), CORAL)
            } else if c.stoker_intel(d.id).is_some() {
                let label = if a.days_left == 1 {
                    "Stoker today".into()
                } else {
                    format!("Stoker  {}d", a.days_left)
                };
                (label, CORAL)
            } else if a.days_left == 1 {
                ("Due today".to_owned(), CORAL)
            } else {
                (format!("{}d", a.days_left), GOLD)
            }
        } else {
            ("Quiet".to_owned(), MUTED)
        };
        let heat = c.heat(d.id);
        let size = marker_size(self.small);
        let pos = label_position(self.size, size, d);
        let action = Action::Select(i);
        let tip = projected(self.size, view::landmark(d.id));
        let edge = tip.clamp(pos, pos + size);
        let line = edge - tip;
        let middle = (edge + tip) * 0.5;
        let accent = if selected { MINT } else { tint };
        commands.spawn((
            CityPanel,
            GlobalZIndex(7),
            Node {
                position_type: PositionType::Absolute,
                left: px(middle.x - line.length() * 0.5),
                top: px(middle.y - 1.),
                width: px(line.length()),
                height: px(2),
                ..default()
            },
            UiTransform::from_rotation(Rot2::radians(line.to_angle())),
            BackgroundColor(accent),
        ));
        commands.spawn((
            CityPanel,
            GlobalZIndex(8),
            Node {
                position_type: PositionType::Absolute,
                left: px(tip.x - 6.),
                top: px(tip.y - 6.),
                width: px(12),
                height: px(12),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BorderColor::all(INK),
            BackgroundColor(accent),
        ));
        let border = if selected {
            MINT
        } else if incident.is_some() {
            GOLD
        } else {
            RIM
        };
        commands
            .spawn((
                CityPanel,
                GlobalZIndex(9),
                action,
                KeyButton,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(pos.x),
                    top: px(pos.y),
                    width: px(size.x),
                    height: px(size.y),
                    border_radius: BorderRadius::all(px(10)),
                    border: UiRect::all(px(if selected { 2. } else { 1. })),
                    padding: UiRect::horizontal(px(if self.small { 7. } else { 11. })),
                    ..row(if self.small { 6. } else { 10. })
                },
                BackgroundColor(action.background(false)),
                BorderColor::all(border),
            ))
            .with_children(|p| {
                keycap::cap(p, &self.bold, self.keys.key(DISTRICTS[i]));
                if let Some(crest) = Crest::of(d.owner) {
                    p.spawn(
                        self.symbols
                            .crest(crest, if self.small { 24. } else { 32. }),
                    );
                }
                p.spawn(column(2.)).with_children(|p| {
                    p.spawn(self.label(d.name, 17., if selected { MINT } else { WHITE }, true));
                    p.spawn(row(9.)).with_children(|p| {
                        p.spawn(row(5.)).with_children(|p| {
                            if let Some(a) = incident.filter(|_| closed.is_none()) {
                                let symbol = incident_symbol(c, d.id, a);
                                p.spawn(self.symbols.symbol(symbol, 18., tint));
                            }
                            p.spawn(self.label(status, 13., tint, true));
                        });
                        let hot = if heat >= c.press_threshold() {
                            CORAL
                        } else {
                            MUTED
                        };
                        p.spawn(row(4.)).with_children(|p| {
                            p.spawn(self.symbols.symbol(Symbol::Heat, 15., hot));
                            p.spawn(self.label(heat.to_string(), 13., hot, false));
                        });
                    });
                });
            });
    }

    fn brief(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        selection: &Selection,
        names: &FactionNames,
    ) {
        let c = &city.campaign;
        let m = self.margin;
        let i = selection.selected(c);
        let panel = Node {
            bottom: px(m),
            left: px(m),
            right: px(m),
            padding: UiRect::axes(px(m), px(m * 0.69)),
            ..column(if self.small { 5. } else { 10. })
        };
        commands.spawn(plate(panel)).with_children(|p| {
            if let Some(d) = c.districts().get(i) {
                p.spawn(row(m)).with_children(|p| {
                    if let Some(raid) = raid::at_door(c, d.id) {
                        self.raid_details(p, city, raid);
                        self.button(p, Action::File(Building::Office), "Go to the door");
                        return;
                    }
                    self.details(p, city, d, names);
                    if let Some(site) = c
                        .incident(d.id)
                        .map(|a| a.location.building())
                        .or_else(|| Building::all().find(|b| b.district() == d.id))
                    {
                        self.button(p, Action::File(site), "Dossier");
                    }
                    if c.incident(d.id).is_some() {
                        self.button(p, Action::Launch(i), "Deploy");
                    }
                });
            }
            p.spawn((
                Node {
                    height: px(1),
                    ..default()
                },
                BackgroundColor(RIM),
            ));
            p.spawn(row(m * 0.7))
                .with_children(|p| self.news(p, city, selection, names));
        });
    }

    fn details(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        d: &District,
        names: &FactionNames,
    ) {
        let c = &city.campaign;
        let incident = c.incident(d.id);
        let faction = incident.map_or(d.owner, |a| a.location.building().owner(d.owner));
        let standing = c.standing(faction);
        let owner = names.name(faction);
        let name = owner.strip_suffix(" (unnamed)").unwrap_or(&owner);
        let summary = if let Some(error) = city.refusal {
            format!("Unavailable  /  {}", explain(error))
        } else if let Some(a) = incident {
            let stance = match a.stance {
                Stance::Requested => "Owner requested assistance",
                Stance::Uninvited | Stance::Raid(_) => "Uninvited intervention",
            };
            format!(
                "{}   /   {} left",
                if a.early_ward.is_some() {
                    "The Early Ward".into()
                } else if a.third_shift.is_some() {
                    "Below · The Third Shift".into()
                } else if a.two_taps.is_some() {
                    "Two Taps · Caisson".into()
                } else if let Some(contact) = a.contact {
                    format!(
                        "Rescue {} · {}’s contact",
                        contact.name(),
                        contact.agent.name()
                    )
                } else if a.graft == Some(sim::city::Graft::Bulwark) {
                    "Bulwark breach".into()
                } else if a.graft == Some(sim::city::Graft::Vatborn) {
                    "Vatborn escape".into()
                } else if c.stoker_intel(d.id).is_some() {
                    format!("{} · Stoker", a.task.name())
                } else if self.size.x < 720. {
                    stance.into()
                } else {
                    a.task.name().into()
                },
                days_text(a.days_left)
            )
        } else if let Some(days) = c.closed_for(d.id) {
            format!("Pax Mutual inquiry   /   Closed for {}", days_text(days))
        } else {
            "No incident reported".into()
        };
        let narrow = self.size.x < 720.;
        let layout = if narrow {
            column(2.)
        } else {
            row(self.margin * 1.5)
        };
        p.spawn(Node {
            flex_grow: 1.,
            ..layout
        })
        .with_children(|p| {
            if let Some(crest) = Crest::of(faction).filter(|_| !narrow) {
                p.spawn(
                    self.symbols
                        .crest(crest, if self.small { 36. } else { 48. }),
                );
            }
            p.spawn(column(2.)).with_children(|p| {
                p.spawn(self.label(
                    incident.map_or_else(|| d.name.to_string(), |a| a.location.building().name()),
                    21.,
                    WHITE,
                    true,
                ));
                let label = if incident.is_some_and(|a| a.location.building().name() == name) {
                    d.name
                } else {
                    name
                };
                let conditions = c.conditions(d.id);
                let relationship = match sim::city::invitation(standing) {
                    Some(Stance::Requested) => "Friendly",
                    Some(Stance::Uninvited | Stance::Raid(_)) => "Hostile",
                    None => "Standing",
                };
                let owner_line = format!("{label}    /    {relationship} {}", signed(standing));
                p.spawn(self.label(
                    owner_line,
                    15.,
                    if standing < 0 { CORAL } else { MUTED },
                    false,
                ));
                // Name the newspaper symbol that the ward labels show alone.
                let warm = conditions.spread >= sim::pressure::INFILTRATED
                    || c.heat(d.id) >= c.press_threshold();
                let tint = if warm { CORAL } else { MUTED };
                p.spawn(row(4.)).with_children(|p| {
                    p.spawn(self.symbols.symbol(Symbol::Heat, 14., tint));
                    p.spawn(self.label(
                        format!(
                            "Heat {} · Spread {} · {}",
                            c.heat(d.id),
                            conditions.spread,
                            conditions.district_status()
                        ),
                        13.,
                        tint,
                        false,
                    ));
                });
            });
            p.spawn(column(2.)).with_children(|p| {
                let tint = if city.refusal.is_some() { CORAL } else { GOLD };
                p.spawn(row(6.)).with_children(|p| {
                    if let Some(a) = incident.filter(|_| city.refusal.is_none()) {
                        let symbol = incident_symbol(c, d.id, a);
                        p.spawn(self.symbols.symbol(symbol, 20., tint));
                    }
                    p.spawn(self.label(summary, 16., tint, true));
                });
                p.spawn(self.label(
                    format!(
                        "Secrecy {} · {} · Base fee {}",
                        c.secrecy(),
                        c.conditions(d.id).public_status(),
                        c.victory_fee()
                    ),
                    13.,
                    MINT,
                    false,
                ));
                if let Some(support) = c.support() {
                    p.spawn(self.label(super::support_text(support), 13., GOLD, true));
                }
                if !narrow {
                    let line = if let Some(a) = incident {
                        format!(
                            "{}   /   −1 standing per {} damage",
                            if a.stance == Stance::Requested {
                                "Requested"
                            } else {
                                "Uninvited"
                            },
                            a.stance.tolerance()
                        )
                    } else {
                        "Click any building to open its file or raid it.".into()
                    };
                    p.spawn(self.label(line, 14., MUTED, false));
                }
            });
        });
    }

    fn news(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        selection: &Selection,
        names: &FactionNames,
    ) {
        let fill = Node {
            flex_grow: 1.,
            min_width: px(0),
            ..default()
        };
        if selection.heat {
            let guide = format!(
                "Heat falls {DECAY_PER_DAY} daily. Press at {}. Funding cut at {EXPOSE_AT}, closure at {INQUIRY_AT}. Ignored cases add {} spread. Investigation removes {}, containment {}.",
                city.campaign.press_threshold(),
                sim::pressure::IGNORED_SPREAD,
                sim::pressure::INVESTIGATION_REDUCTION + city.campaign.revelation_relief(),
                sim::pressure::CONTAINMENT_REDUCTION + city.campaign.revelation_relief()
            );
            p.spawn((fill, self.label(guide, 14., WHITE, false)));
        } else {
            if self.size.x >= 720. {
                p.spawn(self.label("CITY NEWS", 13., MINT, true));
            }
            let story = city.news.get(selection.news).map_or_else(
                || "No new reports".to_owned(),
                |e| event_line(e, &city.campaign, names),
            );
            p.spawn((fill, self.label(story, 15., WHITE, false)));
            if city.news.len() > 1 {
                self.button(
                    p,
                    Action::News,
                    format!("Next  {}/{}", selection.news + 1, city.news.len()),
                );
            }
        }
        self.button(
            p,
            Action::Heat,
            if selection.heat {
                "Back to news"
            } else {
                "Heat guide"
            },
        );
    }
}

/// Project the same overview as the main camera. Put the middle labels to
/// the right of the spire and market dome, and the outer ones above the wards.
fn projected(size: Vec2, target: Vec3) -> Vec2 {
    let camera = view::overview(size);
    let p = camera.rotation.inverse() * (target - camera.translation);
    let focal = size.y * 0.5 / (PerspectiveProjection::default().fov * 0.5).tan();
    size * 0.5 + Vec2::new(p.x, -p.y) * focal / (-p.z)
}

/// A creature the label already names, or else the contract.
fn incident_symbol(c: &Campaign, district: sim::heat::DistrictId, a: Incident) -> Symbol {
    use sim::city::Graft;
    match a.graft {
        Some(Graft::Bulwark) => Symbol::Bulwark,
        Some(Graft::Vatborn) => Symbol::Vatborn,
        None if a.third_shift.is_none()
            && a.two_taps.is_none()
            && a.contact.is_none()
            && c.stoker_intel(district).is_some() =>
        {
            Symbol::Stoker
        }
        None => Symbol::contract(a.task),
    }
}

fn marker_size(small: bool) -> Vec2 {
    if small {
        Vec2::new(184., 51.)
    } else {
        Vec2::new(226., 63.)
    }
}

fn label_position(size: Vec2, label: Vec2, d: &District) -> Vec2 {
    let target = view::landmark(d.id);
    let center = projected(size, target);
    let min = Vec2::new(
        7.,
        if size.y < 625. || size.x < 985. {
            52.
        } else {
            78.
        },
    );
    let max = (size - label - Vec2::new(7., if size.x < 720. { 147. } else { 124. })).max(min);
    // Reserve two rows above the palace and glasshouse so the Hub
    // card can share their horizontal space even in square windows.
    let hub_y = (size.y * 0.115)
        .min(size.y * 0.35 - 2. * label.y - 13.)
        .max(min.y);
    let pos = if target.x == 0. {
        let y = if target.z == 0. {
            hub_y
        } else {
            center.y - label.y * 0.5
        };
        Vec2::new(center.x + size.y * 0.105, y)
    } else {
        let row = (size.y * 0.285 - label.y).max(hub_y + label.y + 7.);
        Vec2::new(center.x - label.x * 0.5, row)
    };
    pos.clamp(min, max)
}

pub(super) fn pointer(
    selection: Res<Selection>,
    city: Res<CityLayer>,
    windows: Query<&Window>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    mut buttons: Query<(
        &ComputedNode,
        &UiGlobalTransform,
        &Action,
        &mut BackgroundColor,
    )>,
    panels: Query<(&ComputedNode, &UiGlobalTransform), With<BlocksMap>>,
) -> Option<Action> {
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    let pressed = mouse.is_some_and(|m| m.just_pressed(crate::controls::SELECT));
    let mut click = None;
    for (node, transform, &action, mut color) in &mut buttons {
        let hovered = cursor.is_some_and(|p| node.contains_point(*transform, p));
        color.set_if_neq(BackgroundColor(action.background(hovered)));
        if hovered && pressed {
            click = Some(action);
        }
    }
    if city.campaign.mission().is_none()
        && selection.screen == Screen::Map
        && pressed
        && click.is_none()
        && let Ok(window) = windows.single()
        && let Some(p) = cursor
        && !panels
            .iter()
            .any(|(node, transform)| node.contains_point(*transform, p))
        && let Some(point) = window.cursor_position()
    {
        click = files::building_at(window.size(), point)
            .map(Action::File)
            .or_else(|| pick(window.size(), point, &city.campaign).map(Action::Select));
    }
    click
}

/// Moving the mouse onto an equipment card puts the cursor there, as an arrow key would.
pub(super) fn point_at_card(
    mut moved: MessageReader<CursorMoved>,
    windows: Query<&Window>,
    cards: Query<(&ComputedNode, &UiGlobalTransform, &Action)>,
    mut selection: ResMut<Selection>,
    mut city: ResMut<CityLayer>,
) {
    if moved.read().count() == 0 || selection.loadout.is_none() {
        return;
    }
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);
    let under = cursor.and_then(|p| {
        cards.iter().find_map(|(node, transform, action)| {
            let row = matches!(action, Action::Equip(_) | Action::Kit(_));
            (row && node.contains_point(*transform, p)).then_some(*action)
        })
    });
    if let Some(Action::Kit(at)) = under
        && selection
            .kits
            .as_ref()
            .is_some_and(|desk| desk.at != at && desk.naming.is_none())
        && let Some(desk) = &mut selection.kits
    {
        desk.select(at);
    }
    let item = match under {
        Some(Action::Equip(item)) => Some(item),
        _ => None,
    };
    if let Some(item) = item
        && selection.rack.card != Some(item)
    {
        selection.rack.card = Some(item);
        city.look_at(item);
    }
}

fn pick(size: Vec2, point: Vec2, c: &Campaign) -> Option<usize> {
    c.districts().iter().position(|d| {
        let top = view::landmark(d.id);
        let base = projected(size, top.with_y(0.6));
        let crown = projected(size, top);
        let near = point.y.clamp(crown.y.min(base.y), base.y.max(crown.y));
        point.distance(Vec2::new(base.x, near)) < size.y * 0.085
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show_city(
    mut commands: Commands,
    windows: Query<&Window>,
    city: Res<CityLayer>,
    bindings: Res<crate::controls::Bindings>,
    results: Res<MissionResults>,
    names: Res<FactionNames>,
    selection: Res<Selection>,
    (flight, passing): (Option<Res<view::Flight>>, Option<Res<day::Passing>>),
    trial: Option<Res<super::PlayingTrial>>,
    panels: Query<Entity, With<CityPanel>>,
    (icons, symbols): (Res<crate::knack_icons::KnackIcons>, Res<Symbols>),
    portraits: Res<crate::portraits::Portraits>,
    server: Option<Res<AssetServer>>,
    fonts: Option<Res<Assets<Font>>>,
    images: Option<Res<Assets<Image>>>,
    mut last: Local<Option<(Vec2, bool, Option<day::Caption>)>>,
) {
    let size = windows
        .single()
        .map_or(Vec2::new(1280., 720.), Window::size);
    let caption = passing.map(|p| p.caption());
    let state = (size, flight.is_some() || trial.is_some(), caption);
    if *last == Some(state)
        && !bindings.is_changed()
        && !city.is_changed()
        && !results.is_changed()
        && !names.is_changed()
        && !selection.is_changed()
    {
        return;
    }
    *last = Some(state);
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    if trial.is_some()
        || flight.is_some()
        || (city.campaign.mission().is_some() && results.0.is_none())
    {
        return;
    }
    let small = size.x < 985. || size.y < 625.;
    let font = |path: &'static str| {
        server
            .as_ref()
            .filter(|_| fonts.is_some())
            .map(|s| s.load(path))
            .unwrap_or_default()
    };
    let ui = Layout {
        portraits: portraits.assigned(&city.campaign),
        icons: icons.clone(),
        pictures: server.as_deref().filter(|_| images.is_some()).cloned(),
        symbols: symbols.clone(),
        keys: bindings.clone(),
        size,
        small,
        margin: if small { 8. } else { 16. },
        regular: font("fonts/FiraSans-Regular.ttf"),
        bold: font("fonts/FiraSans-Bold.ttf"),
    };
    if city.campaign.ending().is_some() {
        ui.charter(&mut commands, &city, 0, 0);
        return;
    }
    if let Some(caption) = caption {
        ui.passing(&mut commands, &city.campaign, caption, &names);
        return;
    }
    if let Some(plan) = city.campaign.mission() {
        let Some(report) = results.0.as_ref() else {
            return;
        };
        commands
            .spawn(plate(Node {
                bottom: px(ui.margin),
                left: px(ui.margin),
                right: px(ui.margin),
                padding: UiRect::all(px(6)),
                justify_content: JustifyContent::SpaceEvenly,
                ..row(4.)
            }))
            .with_children(|p| {
                if selection.recipients {
                    ui.button(p, Action::Back, "Back");
                } else if plan.raid.is_some() {
                    let mut after = city.campaign.clone();
                    let events = after
                        .file_report(report, Disclosure::Suppress, None)
                        .unwrap_or_default();
                    p.spawn(column(3.)).with_children(|p| {
                        for event in &events {
                            use CityEvent::*;
                            if matches!(
                                event,
                                RaidOver { .. } | StaffKilled(_) | StaffWounded(_) | RoomWrecked(_)
                            ) {
                                let line = super::event_line(event, &after, &names);
                                p.spawn(ui.label(line, 14., WHITE, false));
                            }
                        }
                    });
                    ui.button(p, Action::Debrief(Disclosure::Suppress), "Close the file");
                    return;
                } else if plan.recovers_vatborn(report) {
                    use sim::city::SpecimenChoice::*;
                    // Taken alive, it is a prisoner rather than a body.
                    let alive = report
                        .captives
                        .iter()
                        .any(|c| c.kind == sim::battle::UnitKind::Vatborn);
                    if let Some(choice) = selection.specimen {
                        p.spawn(column(3.)).with_children(|p| {
                            ui.button(
                                p,
                                Action::ChangeSpecimen,
                                match (choice, alive) {
                                    (Return, false) => "Return body",
                                    (Retain, false) => "Keep body",
                                    (Return, true) => "Return Vatborn",
                                    (Retain, true) => "Keep Vatborn",
                                },
                            );
                            p.spawn(ui.label("Change decision", 14., WHITE, false));
                        });
                    } else {
                        for (choice, label, detail) in [
                            (
                                Return,
                                if alive {
                                    "Return it to Amarant alive"
                                } else {
                                    "Return body to Amarant"
                                },
                                format!("+{} funds · No sample", Return.payment()),
                            ),
                            (
                                Retain,
                                if alive {
                                    "Keep it alive for research"
                                } else {
                                    "Keep body for research"
                                },
                                if alive {
                                    "Unlock U3 · Needs a place at HQ".to_owned()
                                } else {
                                    "Unlock U3 · Vatborn tissue".to_owned()
                                },
                            ),
                        ] {
                            let house = sim::prototype_map::BIOTECH_HOUSE;
                            p.spawn(column(3.)).with_children(|p| {
                                let mark = match choice {
                                    Return => Mark::of(house),
                                    Retain => Some(Mark::Symbol(Symbol::Vatborn)),
                                };
                                ui.choice(p, Action::Specimen(choice), label, mark);
                                p.spawn(ui.label(detail, 14., WHITE, true));
                                p.spawn(ui.label(
                                    format!(
                                        "Amarant {:+} for custody alone", choice.standing()
                                    ),
                                    14.,
                                    GOLD,
                                    true,
                                ));
                            });
                        }
                        return;
                    }
                }
                let options: &[(Action, &str)] = if selection.recipients {
                    &[
                        (Action::Recipient(Route::Pax), "Pax Mutual"),
                        (Action::Recipient(Route::Panorama), "Panorama"),
                        (Action::Recipient(Route::Senate), "Senate"),
                    ]
                } else if report.cover_up_cost == 0 {
                    &[(Action::Debrief(Disclosure::Suppress), "File report")]
                } else {
                    &[
                        (Action::Debrief(Disclosure::Suppress), "Suppress"),
                        (Action::Debrief(Disclosure::Selective), "Selective"),
                        (Action::Debrief(Disclosure::Publish), "Publish"),
                    ]
                };
                for &(action, label) in options {
                    let filing = match action {
                        Action::Recipient(route) => Filing::Testimony(route),
                        // Preview only the common price and pressure until the
                        // player picks a recipient. The Senate also pays a stipend.
                        Action::Debrief(policy) => Filing::from_policy(report, policy)
                            .unwrap_or(Filing::Account(policy)),
                        _ => continue,
                    };
                    let mut after = city.campaign.clone();
                    let Ok(events) = after.file_report(report, filing, selection.specimen) else {
                        continue;
                    };
                    let Some((payment, charge, heat)) = events.iter().find_map(|e| match *e {
                        CityEvent::MissionDebriefed {
                            payment,
                            cover_up_paid,
                            heat_added,
                            ..
                        } => Some((payment, cover_up_paid, heat_added)),
                        _ => None,
                    }) else {
                        continue;
                    };
                    let expose = events
                        .iter()
                        .any(|e| matches!(e, sim::city::CityEvent::Expose { .. }));
                    let inquiry = events
                        .iter()
                        .any(|e| matches!(e, sim::city::CityEvent::InquiryOpened { .. }));
                    let warning = match (expose, inquiry) {
                        (true, true) => "Exposé + inquiry",
                        (true, false) => "Exposé",
                        (false, true) => "Inquiry",
                        _ => "",
                    };
                    p.spawn(column(3.)).with_children(|p| {
                        let mark = match action {
                            Action::Recipient(route) => Mark::recipient(route),
                            // An uneventful report has nothing to suppress.
                            Action::Debrief(policy) if report.cover_up_cost > 0 => {
                                Some(Mark::Symbol(Symbol::filing(policy)))
                            }
                            _ => None,
                        };
                        ui.choice(p, action, label, mark);
                        let choosing = report.has_testimony() && filing == Filing::Account(Disclosure::Selective);
                        if choosing {
                            p.spawn(ui.label("Choose a recipient", 14., GOLD, true));
                            p.spawn(ui.label("Pax · Panorama · Senate", 14., WHITE, false));
                        }
                        if let Filing::Testimony(route) = filing {
                            let effect = match route {
                                Route::Suppress => "Private account".into(),
                                Route::Publish => "Public testimony".into(),
                                Route::Pax => format!("Named · Next mission heat −{PAX_ASSISTANCE} max"),
                                Route::Panorama => {
                                    format!("Anonymous · Next witness bill −{PANORAMA_CREDIT} max")
                                }
                                Route::Senate => format!(
                                    "Sealed +{SENATE_STIPEND} · Next exposé cut −{SENATE_PROTECTION} max"
                                ),
                            };
                            p.spawn(ui.label(effect, 13., GOLD, false));
                        }
                        if !choosing {
                            let changes = standing::forecast(&names, &city.campaign, &after, report.standing.faction);
                            ui.tally(p, Symbol::Standing, changes, 13., WHITE, false);
                            let bonus = report.outcome.map_or(0, |outcome| city.campaign.board_standing(plan.task,plan.context.stance,outcome));
                            if bonus > 0 {
                                p.spawn(ui.label(format!("Includes +{bonus} for requested {}",plan.task.name()),13.,MINT,false));
                            }
                            for note in events.iter().filter_map(|e| standing::consequence(&after, e)) {
                                p.spawn(ui.label(note,13.,GOLD,false));
                            }
                        }
                        for event in &events {
                            if let CityEvent::SupportSettled { support, saved } = *event {
                                let credit = match support {
                                    Support::PaxLead => format!("Pax · {saved} heat avoided"),
                                    Support::SourceProtection => {
                                        format!("Panorama · {saved} covered")
                                    }
                                    Support::SenateCover => format!("Senate · {saved} protected"),
                                };
                                p.spawn(ui.label(credit, 13., MINT, false));
                            }
                        }
                        p.spawn(row(9.)).with_children(|p| {
                            let money = if choosing {
                                format!("Filing {charge}")
                            } else {
                                format!("Filing {charge} · Pay +{payment}")
                            };
                            ui.tally(p, Symbol::Funds, money, 14., WHITE, false);
                            ui.tally(p, Symbol::Heat, format!("Heat +{heat}"), 14., WHITE, false);
                        });
                        if !choosing {
                            p.spawn(ui.label(
                                format!(
                                    "{}: {} funds · Heat {}",
                                    if plan.is_opening() {
                                        "Day 1"
                                    } else {
                                        "After day"
                                    },
                                    after.funding(),
                                    after.heat(plan.district)
                                ),
                                14.,
                                MINT,
                                true,
                            ));
                        }
                        p.spawn(row(9.)).with_children(|p| {
                            let secrecy = format!("Secrecy {}", after.secrecy());
                            ui.tally(p, Symbol::Secrecy, secrecy, 14., GOLD, false);
                            let spread = after.conditions(plan.district).spread;
                            ui.tally(p, Symbol::Spread, format!("Spread {spread}"), 14., GOLD, false);
                        });
                        if after.victory_fee() < city.campaign.victory_fee() {
                            p.spawn(ui.label(
                                format!("Alarm · Next base fee {}", after.victory_fee()),
                                14.,
                                CORAL,
                                true,
                            ));
                        }
                        if !warning.is_empty() {
                            p.spawn(ui.label(warning, 14., CORAL, true));
                        }
                        let (used, places) = after.containment();
                        if used > places {
                            p.spawn(ui.label("Captives · Decide at HQ", 14., GOLD, true));
                        }
                    });
                }
            });
        return;
    }
    if let Some(id) = selection.loadout
        && ui.loadout(
            &mut commands,
            &city,
            id,
            selection.rack,
            selection.kits.as_ref(),
        )
    {
        return;
    }
    if let Screen::Squad(i) = selection.screen {
        ui.squad(&mut commands, &city, &names, i, &selection.squad);
        return;
    }
    if let Screen::Playtests { failed } = selection.screen {
        ui.playtests(&mut commands, failed);
        return;
    }
    if selection.screen == Screen::Office {
        if let OfficePage::Charter(tab, page) = selection.office {
            ui.charter(&mut commands, &city, tab, page);
            return;
        }
        if selection.office == OfficePage::Directory {
            ui.directory(&mut commands, &city);
            return;
        }
        if let OfficePage::Rooms(index) = selection.office {
            ui.rooms(&mut commands, &city.campaign, index);
            return;
        }
        if selection.office == OfficePage::Laboratory {
            ui.laboratory(&mut commands, &city.campaign);
            return;
        }
        if let OfficePage::Research(shelf) = selection.office {
            ui.research(&mut commands, &city, &names, shelf);
            return;
        }
        if let OfficePage::Staff(page) = selection.office {
            ui.staff(&mut commands, &city, page);
            return;
        }
        if selection.office == OfficePage::Outposts {
            ui.outposts(&mut commands, &city, &names);
            return;
        }
        if let OfficePage::Sharing(finding, with) = selection.office {
            ui.sharing(&mut commands, &city, &names, finding, with);
            return;
        }
        if let OfficePage::Board {
            board,
            question,
            page,
        } = selection.office
        {
            ui.board(&mut commands, &city, board, question, page);
            return;
        }
        if let OfficePage::Captives(index) = selection.office {
            ui.captives(&mut commands, &city.campaign, &names, index);
            return;
        }
        if let OfficePage::Statements(index) = selection.office {
            ui.statements(&mut commands, &city.campaign, &names, index);
            return;
        }
        if let OfficePage::Factions(faction) = selection.office {
            ui.factions(&mut commands, &city, &names, faction);
            return;
        }
        if selection.office == OfficePage::Lender {
            ui.lender(&mut commands, &city, &names);
            return;
        }
        if selection.office == OfficePage::Returnees
            && let Some(account) = city.campaign.returnees()
        {
            ui.returnees(&mut commands, &city.campaign, account);
            return;
        }
        if selection.office == OfficePage::Senate {
            ui.senate(&mut commands, &city.campaign);
            return;
        }
        if selection.office == OfficePage::Inspectors {
            ui.inspectors(&mut commands, &city.campaign);
            return;
        }
        if let OfficePage::OneAway(page) = selection.office {
            ui.one_away(&mut commands, city.campaign.roster(), page);
            return;
        }
        if let OfficePage::Memorial(page) = selection.office {
            ui.memorial(&mut commands, &city.campaign, page);
            return;
        }
        if let OfficePage::Catalogue(topic) = selection.office {
            ui.catalogue(&mut commands, &city, topic);
            return;
        }
        if let OfficePage::History(id, page) = selection.office {
            ui.history(&mut commands, &city.campaign, id, page);
            return;
        }
        if let OfficePage::Person(id) = selection.office
            && ui.personnel(&mut commands, &city, id)
        {
            return;
        }
        ui.office(&mut commands, &city, &selection);
        return;
    }
    if let Screen::Mail(index) = selection.screen {
        ui.mail(&mut commands, &city, &names, index);
        return;
    }
    if let Screen::File(site) = selection.screen {
        ui.file(&mut commands, &city, &names, site);
        return;
    }
    if let Screen::Tour(index) = selection.screen {
        ui.landmark(&mut commands, index);
        return;
    }
    let c = &city.campaign;
    ui.header(&mut commands, c, &selection);
    for (i, d) in c.districts().iter().enumerate() {
        ui.marker(&mut commands, c, d, i, i == selection.selected(c));
    }
    ui.brief(&mut commands, &city, &selection, &names);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overview_keeps_ward_cards_above_the_palace_and_glasshouse_roofs() {
        let (campaign, _) = Campaign::prototype();
        for (w, h) in [(1280., 720.), (1440., 810.), (1920., 1080.)] {
            let size = Vec2::new(w, h);
            let label = marker_size(false);
            for (index, roof) in [(1, PALACE + Vec3::Y * 6.1), (2, HOUSE + Vec3::Y * 5.42)] {
                let card = label_position(size, label, &campaign.districts()[index]);
                assert!(
                    card.y + label.y < projected(size, roof).y,
                    "{w} x {h}: {roof}"
                );
            }
        }
    }

    #[test]
    fn the_four_districts_are_selectable_and_their_controls_do_not_overlap() {
        let (campaign, _) = Campaign::prototype();
        for (w, h) in [
            (640., 480.),
            (800., 500.),
            (1024., 640.),
            (1280., 720.),
            (1440., 844.),
            (1920., 1080.),
            (800., 800.),
        ] {
            let size = Vec2::new(w, h);
            use Building::*;
            for (building, site, x, y) in [
                (Senate, hub::SENATE, -1.4, 1.5),
                (Reserve, hub::RESERVE, 1.6, 2.8),
                (Wellspring, hub::WELLSPRING, 0.6, 7.9),
                (Palace, PALACE, -2.17, 4.1),
                (Palace, PALACE, 0., 5.7),
                (Amarant, HOUSE, 2.26, 4.9),
            ] {
                let point = projected(size, site + Vec3::new(x, y, 0.));
                assert_eq!(
                    files::building_at(size, point),
                    Some(building),
                    "{w} x {h}: {site}"
                );
            }
            let label = marker_size(w < 985. || h < 625.);
            let mut labels = Vec::new();
            for (i, d) in campaign.districts().iter().enumerate() {
                let point = projected(size, view::landmark(d.id));
                assert_eq!(pick(size, point, &campaign), Some(i));
                let pos = label_position(size, label, d);
                assert!(pos.x >= 0. && pos.x + label.x <= w && pos.y >= 0. && pos.y + label.y <= h);
                for &other in &labels {
                    let delta: Vec2 = pos - other;
                    assert!(
                        delta.x.abs() >= label.x || delta.y.abs() >= label.y,
                        "{w} x {h}: {pos} and {other}"
                    );
                }
                labels.push(pos);
            }
        }
    }
}
