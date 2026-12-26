//! One versioned journal per campaign. Replay through the same command boundaries
//! as live play. No Bevy entities or mutable simulation internals on disk.
mod attempt;
mod decision;
mod restore;
mod slot;
mod versions;

use attempt::Attempt;
use decision::Decision;
pub(crate) use decision::{Deal, Pact};
pub(crate) use slot::Slot;
pub use versions::VERSION;
pub(crate) use versions::is_first_secret;

use crate::battle_view::{BattlePaused, BattleSim};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim::{
    city::{MissionPlan, PROTOTYPE_SEED},
    replay::{Command, apply},
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Journal {
    version: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    morning_shift: bool,
    /// This campaign lost Tomas in the lift. Set once, when an older save is first loaded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    lost_tomas: bool,
    #[serde(default)]
    seed: Option<u64>,
    // Freeze the migration boundary. Recomputing it every time would
    // silently replay new days under the single-incident schedule.
    #[serde(default)]
    original_days: u64,
    // Replay these completed dispatches before offering the new investigation.
    #[serde(default)]
    pre_taps_days: u64,
    // Completed history of journals that predate the B42 call.
    #[serde(default)]
    pre_shift_days: u64,
    #[serde(default)]
    pre_ward_days: u64,
    // The old bid and escort rules apply to this many regular dispatch days.
    #[serde(default)]
    pre_contract_days: Option<u64>,
    #[serde(default)]
    pre_team_days: Option<u64>,
    #[serde(default)]
    escape_from: Option<u64>,
    #[serde(default)]
    breach_from: Option<u64>,
    /// The first day a raid can be planned, in a journal older than raids.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raids_from: Option<u64>,
    /// The first day of tip-offs, in a journal older than them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tips_from: Option<u64>,
    /// How many decisions were taken before anyone could be an ally.
    #[serde(default, skip_serializing_if = "is_zero")]
    pre_alliances: usize,
    /// How many decisions were taken before friendly factions gave better terms.
    #[serde(default, skip_serializing_if = "is_zero")]
    pre_friends: usize,
    /// Whether the campaign began before helmets, so the Ferrymen never have one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pre_helmets: bool,
    history: Vec<Decision>,
    active: Option<Attempt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    explored: Vec<(u16, u16, u8)>,
    #[serde(default)]
    terrain: Vec<crate::fog::Observation>,
    #[serde(default)]
    bookmarks: crate::city::Bookmarks,
    /// Loadouts saved by name. Giving one is recorded as equip orders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    kits: Vec<crate::city::Kit>,
}
fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

/// A seed for a new campaign, from the operating system's randomness. The simulation
/// never draws one: the save stores it, so every replay starts from the same value.
pub fn fresh_seed() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(())
}

/// Open the campaign at `path`, or start one there from `seed`. An existing save keeps
/// its own seed. Reject broken or incompatible files before starting any autosave system.
pub fn install_seeded(app: &mut App, path: PathBuf, opening: bool, seed: u64) -> io::Result<()> {
    let journal = match read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => fresh(opening, seed),
        other => other?,
    };
    activate(app.world_mut(), path, journal, opening)?;
    register(app);
    Ok(())
}

pub(crate) fn register(app: &mut App) {
    crate::battle_view::morning::register(app);
    app.add_systems(Last, slot::autosave.run_if(resource_exists::<Slot>));
}

fn fresh(opening: bool, seed: u64) -> Journal {
    Journal {
        version: VERSION,
        morning_shift: opening,
        lost_tomas: false,
        seed: Some(seed),
        original_days: 0,
        pre_shift_days: 0,
        pre_ward_days: 0,
        pre_taps_days: 0,
        pre_contract_days: Some(0),
        pre_team_days: Some(0),
        escape_from: Some(sim::city::ESCAPE_DAY),
        breach_from: Some(sim::city::BREACH_DAY),
        raids_from: None,
        tips_from: None,
        pre_friends: 0,
        pre_helmets: false,
        pre_alliances: 0,
        history: vec![],
        active: None,
        explored: Vec::new(),
        terrain: Vec::new(),
        bookmarks: Default::default(),
        kits: Vec::new(),
    }
}

/// Campaign journals larger than this are refused before they are parsed.
const MAX_SAVE_BYTES: u64 = 32 * 1024 * 1024;

fn read(path: &Path) -> io::Result<Journal> {
    let meta = fs::metadata(path)?;
    if meta.len() > MAX_SAVE_BYTES {
        return Err(invalid(&format!(
            "{}: save is larger than {MAX_SAVE_BYTES} bytes",
            path.display()
        )));
    }
    serde_json::from_slice(&fs::read(path)?)
        .map_err(|e| invalid(&format!("{}: {e}", path.display())))
}

/// Unlike the CLI, a vanished selection must never silently create a campaign.
pub(crate) fn load(world: &mut World, path: PathBuf) -> io::Result<()> {
    let journal = read(&path)?;
    activate(world, path, journal, false)
}

pub(crate) fn new_opening(world: &mut World, directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let journal = fresh(true, fresh_seed());
    let data = serde_json::to_vec(&journal)?;
    for number in 1u64.. {
        let path = directory.join(format!("daymark-{number:03}.json"));
        match fs::File::create_new(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
            Ok(mut file) => {
                if let Err(e) = file.write_all(&data).and_then(|_| file.sync_all()) {
                    drop(file);
                    let _ = fs::remove_file(path);
                    return Err(e);
                }
                return activate(world, path, journal, true);
            }
        }
    }
    Err(io::Error::other("No free campaign slot"))
}

pub(crate) struct Listing {
    pub path: PathBuf,
    pub description: &'static str,
}

/// Read the journal shape without replaying every campaign at startup.
/// The selected file still goes through full replay validation before activation.
pub(crate) fn listings(directory: &Path) -> io::Result<Vec<Listing>> {
    let entries = match fs::read_dir(directory) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
        other => other?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "json") || !entry.file_type()?.is_file() {
            continue;
        }
        let description = match read(&path) {
            Ok(journal) => match (
                journal.morning_shift,
                journal.active.is_some(),
                journal.history.is_empty(),
            ) {
                (_, true, _) => "In mission",
                (true, false, true) => "The Morning Shift",
                _ => "Daymark",
            },
            Err(_)
                if path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("daymark-")) =>
            {
                "Unreadable save"
            }
            Err(_) => continue,
        };
        files.push((entry.metadata()?.modified()?, Listing { path, description }));
    }
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    Ok(files.into_iter().map(|(_, save)| save).collect())
}

fn activate(
    world: &mut World,
    path: PathBuf,
    mut journal: Journal,
    opening: bool,
) -> io::Result<()> {
    if opening && !journal.morning_shift {
        return Err(invalid(
            "ordinary campaign already exists here, choose a fresh path for --opening",
        ));
    }
    let mut city = journal.restore()?;
    city.bookmarks = journal.bookmarks.clone();
    city.kits = journal.kits.clone();
    if let (Some(plan), Some(attempt)) = (city.campaign.mission(), &journal.active) {
        let mut fog = crate::fog::FogMemory::restore(std::mem::take(&mut journal.terrain));
        let legacy_cells = std::mem::take(&mut journal.explored);
        world
            .resource_mut::<BattleSim>()
            .resume(plan, &attempt.layout, &attempt.commands);
        // Version 2 stored only coordinates. Recover their last observable
        // appearance from the log without revealing additional cells.
        if !legacy_cells.is_empty() {
            let mut state = attempt.layout.start(plan);
            let known = legacy_cells
                .into_iter()
                .map(|(x, y, z)| sim::grid::GridPos { x, y, z })
                .collect();
            fog.recover(&state, &known);
            for entry in &attempt.commands {
                let _ = apply(&mut state, &Command::Battle(entry.0));
                fog.recover(&state, &known);
            }
        }
        world.insert_resource(fog);
        world.remove_resource::<BattlePaused>();
    } else if city.campaign.mission().is_some_and(MissionPlan::is_opening) {
        crate::battle_view::morning::start(world);
        world.remove_resource::<BattlePaused>();
    } else if city.campaign.opening_file().is_some() && city.campaign.day() == 1 {
        crate::city::show_headquarters(world);
    }
    world.insert_resource(city);
    world.insert_resource(Slot::new(path, journal));
    Ok(())
}

/// `install_seeded` with the fixed prototype seed, for tests and previews.
pub fn install(app: &mut App, path: PathBuf) -> io::Result<()> {
    install_seeded(app, path, false, PROTOTYPE_SEED)
}

pub fn install_opening(app: &mut App, path: PathBuf) -> io::Result<()> {
    install_seeded(app, path, true, PROTOTYPE_SEED)
}

/// Write a small settings file in one step, so a crash never leaves half of one.
pub(crate) fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    replace(path, &serde_json::to_vec_pretty(value)?)
}

fn replace(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{versions::ALLIANCES, *};
    use crate::{
        city::CityLayer,
        playtest::{Entry, Layout},
    };
    use sim::{
        city::Campaign, grid::GridPos, headquarters::Room, heat::DistrictId, orchard::LIFT,
        turn::UnitId,
    };

    #[test]
    fn laboratory_orders_keep_the_price_paid_across_upgrades() {
        for (version, upgrade_before_bay, house, bay) in [
            (66, false, 90, 90),
            (66, true, 90, 60),
            (67, false, 90, 90),
            (67, true, 90, 60),
            (68, false, 90, 90),
            (68, true, 90, 60),
            (VERSION, false, 60, 60),
        ] {
            let mut journal = fresh(false, PROTOTYPE_SEED);
            journal.version = version;
            journal.history.extend([
                Decision::Restore(Room::Quarters.name().into()),
                Decision::Wait,
                Decision::Restore(Room::Laboratory.name().into()),
            ]);
            if upgrade_before_bay {
                assert_eq!(
                    journal.restore().unwrap().campaign.funding(),
                    200 - 50 + 10 - house
                );
            }
            // Finish the room, dig a level and wait until either price is affordable.
            journal
                .history
                .extend([Decision::Wait, Decision::Wait, Decision::Dig]);
            journal.history.extend((0..6).map(|_| Decision::Wait));
            journal.history.push(Decision::Build {
                depth: 1,
                room: Room::Laboratory.name().into(),
            });
            let expected = 200 + 9 * 10 - 50 - house - 60 - bay;
            assert_eq!(journal.restore().unwrap().campaign.funding(), expected);
            let mut loaded: Journal =
                serde_json::from_slice(&serde_json::to_vec(&journal).unwrap()).unwrap();
            assert_eq!(loaded.restore().unwrap().campaign.funding(), expected);
        }
    }

    /// Before the shutters were solid, Sera could walk through the dead lift.
    /// A campaign saved after doing that must still load.
    #[test]
    fn an_opening_saved_inside_the_open_lift_still_loads() {
        let mut city = CityLayer::new(Campaign::opening_without_tomas(PROTOTYPE_SEED), Vec::new());
        let plan = city.campaign.mission().unwrap();
        let old = Layout::capture(
            plan.city_seed,
            &plan.start_unguarded_opening().with_extraction(None),
        );
        let unit = UnitId(1);
        let route = [LIFT, GridPos { x: 9, y: 4, z: 1 }];
        let walk = route.map(|to| Entry(sim::battle::Command::Move { unit, to }));
        let mut sim = BattleSim::new(plan.start());
        sim.resume(plan, &old, &walk);
        assert_eq!(sim.refusal(), None);
        let mut saved = Attempt::capture(sim.dispatch(plan).unwrap());
        assert_eq!(saved.commands.len(), 2);
        let (_, state) = saved.replay(&mut city, VERSION).unwrap();
        assert_eq!(state.battle().unwrap().unit(unit).unwrap().pos(), route[1]);

        // The same walk is refused in a new campaign.
        let new = Layout::capture(plan.city_seed, &city.campaign.start_operation(plan));
        sim.resume(plan, &new, &walk[..1]);
        assert!(sim.refusal().is_some());
    }

    #[test]
    fn a_journal_keeps_every_answer_to_a_faction_and_older_ones_had_none() {
        let faction = sim::sites::PAX;
        let ward = Some(DistrictId(2));
        let favours = sim::city::Favour::ALL.map(|favour| Pact::Favour(favour, ward));
        let answers = [
            Pact::Grant(faction),
            Pact::Refuse(faction),
            Pact::Leave(faction),
            Pact::Favour(sim::city::Favour::LendCrew, None),
            Pact::Vatborn(DistrictId(2)),
        ];
        for pact in favours.into_iter().chain(answers) {
            let text = serde_json::to_string(&Decision::from(pact)).unwrap();
            let read: Decision = serde_json::from_str(&text).unwrap();
            assert_eq!(read.pact(), Some(pact), "{text}");
        }
        let mut journal = fresh(false, PROTOTYPE_SEED);
        let mut city = journal.restore().unwrap();
        // Three quiet days in an old journal are replayed without alliances.
        journal.version = ALLIANCES - 1;
        journal.history = (0..3).map(|_| Decision::Wait).collect();
        let restored = journal.restore().unwrap();
        city.campaign.preserve_pre_helmets();
        city.campaign.preserve_tips_from(5);
        for _ in 0..3 {
            city.campaign.wait().unwrap();
        }
        assert_eq!(restored.campaign, city.campaign);
        assert_eq!((journal.version, journal.pre_alliances), (VERSION, 3));
        // Tip-offs begin on the next new day, and the journal keeps saying so.
        assert_eq!(journal.tips_from, Some(5));
        assert_eq!(journal.restore().unwrap().campaign, city.campaign);
        assert_eq!(journal.tips_from, Some(5));
        let honest = journal.tips_from.replace(6);
        assert!(journal.restore().is_err());
        journal.tips_from = honest;
        // A request nobody made cannot be answered.
        journal.history.push(Pact::Refuse(faction).into());
        assert!(journal.restore().is_err());
    }

    #[test]
    fn an_unreadable_journal_stays_in_the_save_list() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("daymark-001.json"), b"{").unwrap();
        std::fs::write(dir.path().join("controls.json"), b"{}").unwrap();
        let listed = listings(dir.path()).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].description, "Unreadable save");
        assert_eq!(listed[0].path.file_name().unwrap(), "daymark-001.json");
    }
}
