//! The Bureau's research (ADR 0016): what is open, what it costs and what it gives.
//! A project that nothing has opened yet is not listed.
use super::*;
use sim::{
    battle::{GRAFTED_SHOVE_TILES, LEAP_RANGE, STAND_TURNS},
    city::{CityError, Knowledge, LICENCE_STANDING, ProjectStatus},
    equipment::{Armour, Backpack, Belt, Item, Pouch},
    headquarters::Room,
    projects::{GRAFT_STANDING, Project, SIGNALS_DAYS, Track},
};

pub(in crate::city) fn name(project: Project) -> &'static str {
    match project {
        Project::Composites => "Lean composites",
        Project::Signals => "Signals",
        Project::Training => "Training doctrine",
        Project::GunPattern => "Carbine pattern",
        Project::QuietRounds => "Quiet rounds",
        Project::PlatePattern => "Plate pattern",
        Project::WindowAutopsy => "Window autopsy",
        Project::SiltSample => "Silt sample",
        Project::PlateGraft => "Plate graft",
        Project::LinkedSights => "Linked sights",
        Project::SealedSuit => "Sealed suit",
        Project::BulwarkPlate => "Bulwark plate",
        Project::CellCarbine => "Cell pattern",
        Project::FieldStims => "Field stims",
        Project::HeatCell => "Heat cell",
        Project::MuscleGrafts => "Muscle grafts",
        Project::HomeCharges => "Home-made charges",
        Project::SedativeDarts => "Sedative darts",
        Project::SpotterDrone => "Drone pattern",
        Project::GutStone => "Gut stone",
        Project::HuskTissue => "Husk tissue",
        Project::FlockDissection => "Flock dissection",
        Project::CuttingRig => "Cutting rig",
        Project::LastStand => "Last stand",
        Project::FlightHarness => "Flight harness",
    }
}

/// What finishing it gives, in one line.
pub(in crate::city) fn gives(project: Project) -> String {
    let made = |item: Item| match item.stock() {
        Some(n) => format!("{n} made"),
        None => "Made to order".into(),
    };
    let armour = |a: Armour, extra: &str| {
        let made = made(Item::Armour(a));
        format!("Stops the first {} damage{extra} · {made}", a.points())
    };
    match project {
        Project::Composites => format!("A tougher vest · {}", armour(Armour::Composite, "")),
        Project::Signals => format!("New cases wait {} longer", days_text(SIGNALS_DAYS)),
        Project::Training => "Green agents gain Aim and Toughness twice as fast".into(),
        Project::GunPattern => "A marksman rifle for anyone who wants one".into(),
        Project::QuietRounds => "A suppressed pistol for anyone who wants one".into(),
        Project::PlatePattern => "Plate armour for anyone who wants it".into(),
        Project::WindowAutopsy => "Marks a Window before it turns, once an agent sees it".into(),
        Project::SiltSample => "Marks the flooded cells where Silt wait".into(),
        Project::PlateGraft => "Aimed shots get through a Bulwark's front plates".into(),
        Project::LinkedSights => "Shoot at what a teammate sees, if the bullet can reach".into(),
        Project::SealedSuit => armour(Armour::SealedSuit, " · Live water does not knock you down"),
        Project::BulwarkPlate => armour(Armour::BulwarkPlate, " · Does not slow the wearer"),
        Project::CellCarbine => "A cell carbine for anyone who wants one".into(),
        Project::FieldStims => "Field stims for every belt".into(),
        Project::HeatCell => "Cell carbines never run out of shots".into(),
        Project::HomeCharges => "Charges of our own for every belt, with a wider blast".into(),
        Project::SedativeDarts => "A sedative pistol for anyone who wants one".into(),
        Project::SpotterDrone => "A spotter drone for anyone who wants one".into(),
        Project::GutStone => "Marks a Borer through any number of walls".into(),
        Project::HuskTissue => "Marks the tiles a Husk’s shell will walk next".into(),
        Project::FlockDissection => "An Aimed shot that hits scatters a whole Murmuration".into(),
        Project::CuttingRig => {
            format!(
                "Cut through a wall or floor beside you, with no blast · {}",
                made(Item::Backpack(Backpack::CuttingRig))
            )
        }
        Project::LastStand => format!(
            "At 0 HP an agent fights on for {STAND_TURNS} turns · {}",
            made(Item::Belt(Pouch::First, Belt::LastStand))
        ),
        Project::FlightHarness => format!(
            "Leap {LEAP_RANGE} tiles, over gaps or up a floor · {}",
            made(Item::Backpack(Backpack::FlightHarness))
        ),
        Project::MuscleGrafts => format!(
            "Operate on an agent: plate and a carried person no longer slow them, and they shove {GRAFTED_SHOVE_TILES} tiles · House Amarant {GRAFT_STANDING}"
        ),
    }
}

/// The pages of the research sheet. Every project at once is taller than the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::city) enum Shelf {
    #[default]
    Gear,
    Creatures,
    Technology,
}

impl Shelf {
    const ALL: [Self; 3] = [Self::Gear, Self::Creatures, Self::Technology];

    fn tracks(self) -> &'static [Track] {
        match self {
            Self::Gear => &[Track::Starting, Track::Conventional],
            Self::Creatures => &[Track::Unknown],
            Self::Technology => &[Track::Hybrid],
        }
    }

    fn listed(self, c: &Campaign) -> impl Iterator<Item = Project> {
        Project::ALL.into_iter().filter(move |p| {
            self.tracks().contains(&p.track())
                && (c.project(*p) != ProjectStatus::Hidden || on_offer(c, *p) || c.licensed(*p))
        })
    }

    /// The page to turn to: the next one that something has opened a project on.
    pub(in crate::city) fn next(self, c: &Campaign) -> Option<Self> {
        let pages = Self::ALL.into_iter().cycle().skip(self as usize + 1);
        pages
            .take(Self::ALL.len() - 1)
            .find(|page| page.listed(c).next().is_some())
    }

    /// The button that turns to this page, and how much is waiting there.
    fn label(self, c: &Campaign) -> String {
        let title = match self {
            Self::Gear => "Gear and training",
            Self::Creatures => "Creatures",
            Self::Technology => "New technology",
        };
        match self
            .listed(c)
            .filter(|p| c.project(*p) == ProjectStatus::Open)
            .count()
        {
            0 => title.into(),
            open => format!("{title} · {open} to do"),
        }
    }
}

/// Whether its maker is a friend who would license it to the Bureau.
fn on_offer(c: &Campaign, project: Project) -> bool {
    matches!(
        c.can_license(project),
        Ok(_) | Err(CityError::InsufficientFunds)
    )
}

/// What the field team brought back to open a study.
pub(super) fn sample(study: Project) -> &'static str {
    match study {
        Project::WindowAutopsy => "a Window's body",
        Project::SiltSample => "a sample of Silt",
        Project::PlateGraft => "a fragment of a Bulwark's plate",
        Project::GutStone => "the stone from a Borer's gut",
        Project::HuskTissue => "a Husk's body",
        Project::FlockDissection => "birds from a Murmuration",
        _ => "a sample",
    }
}

pub(super) fn desk(track: Track) -> &'static str {
    match track {
        Track::Starting | Track::Conventional => "Engineers",
        Track::Unknown | Track::Hybrid => "Laboratory",
    }
}

fn heading(track: Track) -> (&'static str, Symbol) {
    match track {
        Track::Starting => ("OUR OWN WORK", Symbol::BriefingRoom),
        Track::Conventional => ("GEAR WE CAN COPY", Symbol::room(Room::Workshop)),
        Track::Unknown => ("CREATURE STUDIES", Symbol::LaboratoryRoom),
        Track::Hybrid => ("NEW TECHNOLOGY", Symbol::LaboratoryRoom),
    }
}

/// The price in the lab and the city, read from a copy that has already started the work.
fn risk(c: &Campaign, project: Project) -> Option<String> {
    let source = c.project_source(project)?;
    let mut after = c.clone();
    after.research(project).ok()?;
    let district = c.district(source).map_or("Source district", |d| d.name);
    Some(format!(
        "{district} spread {} → {} · Lab exposure +{}",
        c.conditions(source).spread,
        after.conditions(source).spread,
        after.researcher_exposure() - c.researcher_exposure()
    ))
}

impl Layout {
    pub(in crate::city::hud) fn research(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        names: &FactionNames,
        shelf: Shelf,
    ) {
        let c = &city.campaign;
        self.wide_sheet(commands, 820., |p| {
            p.spawn(row(8.)).with_children(|p| {
                p.spawn(Node {
                    flex_grow: 1.,
                    ..default()
                })
                .with_children(|p| {
                    self.tally(p, Symbol::LaboratoryRoom, "RESEARCH", 18., GREEN, true);
                });
                // Up here, a long list can never push them off a small window.
                self.control(p, Action::Wait, "Wait a day", None);
                self.button(p, Action::Laboratory, "Field evidence");
                self.button(p, Action::Back, "Ledger");
            });
            let mut work = c.workbench().map_or("Engineers free".into(), |project| {
                format!("Engineers on {}", name(project))
            });
            for outpost in c.leases() {
                if let Some(project) = c.outpost_work(outpost) {
                    let place = bureau::premises(outpost);
                    work += &format!("    ·    {place} on {}", name(project));
                }
            }
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(8.)
            })
            .with_children(|p| {
                p.spawn(self.label(
                    format!("Day {}    ·    {} funds    ·    {work}", c.day(), c.funding()),
                    15.,
                    INK,
                    true,
                ));
                if let Some(next) = shelf.next(c) {
                    self.button(p, Action::Next, next.label(c));
                }
            });
            for &track in shelf.tracks() {
                let listed: Vec<_> = shelf.listed(c).filter(|p| p.track() == track).collect();
                if listed.is_empty() {
                    continue;
                }
                rule(p);
                let (title, symbol) = heading(track);
                self.tally(p, symbol, title, 14., GREEN, true);
                for project in listed {
                    self.project(p, c, names, project);
                }
            }
            rule(p);
            let note = city.refusal.map_or(
                "The engineers finish one project at a time. Studies run beside them. Bring down a new creature and hold the ground to recover a sample.",
                explain,
            );
            p.spawn(self.label(note, 14., INK, false));
        });
    }

    fn project(
        &self,
        p: &mut ChildSpawnerCommands,
        c: &Campaign,
        names: &FactionNames,
        project: Project,
    ) {
        let status = c.project(project);
        let done = status == ProjectStatus::Complete;
        p.spawn(row(if self.small { 6. } else { 12. }))
            .with_children(|p| {
                // The same picture as its card on the equipment slip.
                let width = if self.small { 28. } else { 36. };
                let gear = Item::all()
                    .find(|i| i.invention() == Some(project) || i.pattern() == Some(project));
                match gear {
                    Some(item) => p.spawn(self.symbols.gear(item, width)),
                    None => p.spawn(Node {
                        width: px(width),
                        flex_shrink: 0.,
                        ..default()
                    }),
                };
                p.spawn((
                    Node {
                        width: px(if self.small { 112. } else { 150. }),
                        flex_shrink: 0.,
                        ..default()
                    },
                    self.label(name(project), 15., if done { GREEN } else { INK }, true),
                ));
                p.spawn(Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    ..column(0.)
                })
                .with_children(|p| {
                    p.spawn(self.label(gives(project), 14., INK, false));
                    if on_offer(c, project)
                        && let Some(maker) = Campaign::licensor(project)
                    {
                        let name = names.name(maker);
                        let terms = if c.is_ally(maker) {
                            format!("{name} gives us a licence, ours for good")
                        } else {
                            format!(
                                "{name} offers a licence: make it at once, until standing falls below {LICENCE_STANDING}"
                            )
                        };
                        p.spawn(self.label(terms, 13., GREEN, false));
                    }
                    if let Some(risk) = risk(c, project) {
                        p.spawn(self.label(risk, 13., SEAL, false));
                    }
                    if status == ProjectStatus::Open
                        && let Some(reader) = bureau::reader(c, names, project)
                    {
                        p.spawn(self.label(reader, 13., SEAL, false));
                    }
                });
                if c.licensed(project) && !done {
                    p.spawn(self.label("On licence", 14., GREEN, true));
                } else if on_offer(c, project) {
                    let text = match c.licence_fee(project) {
                        0 => "Free licence".into(),
                        fee => format!("Licence / {fee} funds"),
                    };
                    if c.can_license(project).is_ok() {
                        self.button(p, Action::License(project), text);
                    } else {
                        p.spawn(self.label(text, 14., RULE, true));
                    }
                }
                let quote = format!(
                    "{} funds / {}d",
                    c.project_cost(project),
                    c.project_days(project)
                );
                match status {
                    ProjectStatus::Complete => {
                        self.share_button(p, c, Knowledge::Project(project));
                    }
                    ProjectStatus::Working(days) => {
                        let left = format!("{} left", days_text(days));
                        p.spawn(self.label(left, 14., SEAL, true));
                    }
                    ProjectStatus::Hidden => {}
                    ProjectStatus::Open => match c.can_research(project) {
                        Ok(()) => self.button(p, Action::Research(project), quote),
                        Err(CityError::WorkshopClosed) => {
                            p.spawn(self.label("Needs Workshop", 14., SEAL, true));
                        }
                        Err(CityError::LabClosed) => {
                            p.spawn(self.label("Needs Laboratory", 14., SEAL, true));
                        }
                        Err(_) => {
                            p.spawn(self.label(quote, 14., RULE, true));
                        }
                    },
                }
            });
    }
}

/// What a faction gives its friends, in the letter that says the Bureau is one (ADR 0057).
pub(in crate::city) fn friend_terms(faction: sim::grid::FactionId) -> String {
    use sim::{city::FRIEND_DISCOUNT, prototype_map::*, sites::*};
    let off = |what: &str| format!("{FRIEND_DISCOUNT}% off {what}");
    match faction {
        SENATE => format!(
            "The University takes a day off our own work, with {}.",
            off("its annex")
        ),
        RESERVE => format!(
            "{}, and a licence for its marksman rifle.",
            off("everything from Greaves Ordnance")
        ),
        PAX => format!(
            "{}, and licences for its suppressed pistol and cell carbine.",
            off("its gear")
        ),
        CAISSON => format!(
            "{}, and a licence for its plate.",
            off("its gear and workshop")
        ),
        BIOTECH_HOUSE => format!(
            "{}, and licences for its field stims and sedative pistol.",
            off("its gear and clinic")
        ),
        WATER_MONOPOLY => "It will sell us the sealed suit its own crews wear.".into(),
        SKYWARD => {
            "Its watchers’ notes halve the cost of creature studies and spare the laboratory."
                .into()
        }
        PANORAMA => format!("{}, and a licence for its spotter drone.", off("its gear")),
        _ => "It will always ask for us, and forgive more damage.".into(),
    }
}
