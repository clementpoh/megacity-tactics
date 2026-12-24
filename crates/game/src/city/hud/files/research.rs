//! The Bureau's research (ADR 0016): what is open, what it costs and what it gives.
//! A project that nothing has opened yet is not listed.
use super::*;
use sim::{
    city::{CityError, Knowledge, ProjectStatus},
    equipment::{Armour, Item},
    headquarters::Room,
    projects::{Project, SIGNALS_DAYS, Track},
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
    }
}

/// What finishing it gives, in one line.
pub(in crate::city) fn gives(project: Project) -> String {
    let armour = |a: Armour, extra: &str| {
        let made = match Item::Armour(a).stock() {
            Some(n) => format!("{n} made"),
            None => "Made to order".into(),
        };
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
    }
}

/// What the field team brought back to open a study.
pub(super) fn sample(study: Project) -> &'static str {
    match study {
        Project::WindowAutopsy => "a Window's body",
        Project::SiltSample => "a sample of Silt",
        Project::PlateGraft => "a fragment of a Bulwark's plate",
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
            p.spawn(self.label(
                format!("Day {}    ·    {} funds    ·    {work}", c.day(), c.funding()),
                15.,
                INK,
                true,
            ));
            for track in Track::ALL {
                let listed: Vec<_> = Project::ALL
                    .into_iter()
                    .filter(|p| p.track() == track && c.project(*p) != ProjectStatus::Hidden)
                    .collect();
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
                    if let Some(risk) = risk(c, project) {
                        p.spawn(self.label(risk, 13., SEAL, false));
                    }
                    if status == ProjectStatus::Open
                        && let Some(reader) = bureau::reader(c, names, project)
                    {
                        p.spawn(self.label(reader, 13., SEAL, false));
                    }
                });
                let quote = format!("{} funds / {}d", project.cost(), c.project_days(project));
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
