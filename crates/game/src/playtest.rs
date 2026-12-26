//! Disk recording for the prototype battle. I/O and the file format live outside `sim`.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sim::battle::{Command, trial::TrialKind};
use sim::city::MissionPlan;
use sim::orchard::Party;
use sim::replay::{SimState, state_hash};

mod header;
mod layout;
mod orders;
mod read;
mod squad;
mod studies;
mod versions;
mod visitors;
pub use crate::city::fittings::{
    caisson::ClockPart, market::ScalePart, residence::FlatKey, senate::VotingLight,
};
use header::Header;
pub(crate) use layout::Layout;
use layout::Rules;
pub(crate) use orders::Entry;
use read::read_recording;
pub use studies::{Study, areas, early_ward, sections, third_shift, two_taps};
pub use visitors::Visitors;

pub(crate) mod checkpoints;
#[cfg(test)]
mod tests;

pub(crate) struct Recorder {
    directory: PathBuf,
    header: Option<Header>,
    file: Option<File>,
}

impl Recorder {
    pub(crate) fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            header: None,
            file: None,
        }
    }

    pub(crate) fn set_study(&mut self, study: Study, party: Party, start: &SimState) {
        self.header = Some(Header::study(study, party, start));
    }

    pub(crate) fn set_mission(&mut self, mission: MissionPlan, start: &SimState) {
        self.header = Some(Header::mission(mission, start));
    }

    pub(crate) fn restart(&mut self) {
        self.file = None;
        if let Some(header) = &self.header {
            match create_recording(&self.directory, header) {
                Ok((path, file)) => {
                    bevy::log::info!("Recording playtest to {}", path.display());
                    self.file = Some(file);
                }
                Err(error) => bevy::log::warn!("Could not start playtest recording: {error}"),
            }
        }
    }

    /// Write before applying the command so a simulation panic still leaves its input.
    pub(crate) fn append(&mut self, command: Command) {
        if let Some(file) = self.file.as_mut()
            && let Err(error) = write_line(file, &Entry(command))
        {
            self.file = None;
            bevy::log::warn!("Playtest recording stopped: {error}");
        }
    }
}

fn create_recording(directory: &Path, header: &Header) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(directory)?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut suffix = 0u64;
    loop {
        let path = directory.join(format!("{timestamp}-{suffix}.jsonl"));
        match File::create_new(&path) {
            Ok(mut file) => {
                write_line(&mut file, header)?;
                return Ok((path, file));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => suffix += 1,
            Err(error) => return Err(error),
        }
    }
}

fn write_line(file: &mut File, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    file.write_all(&line)
}

/// Replay a battle recording using its site and the current rules.
pub fn replay_file(path: &Path) -> io::Result<SimState> {
    read_recording(BufReader::new(File::open(path)?), |_| {})
}

/// The orders that lead to a decision in a standalone trial, and the rules they need.
pub(crate) struct TrialStart {
    pub rules: Rules,
    pub commands: Vec<Command>,
    pub health: bool,
    pub extraction: bool,
}

impl TrialStart {
    pub fn fresh(kind: TrialKind) -> Self {
        Self {
            rules: Rules::CURRENT,
            commands: vec![],
            health: true,
            extraction: kind == TrialKind::LastTram,
        }
    }
}

pub(crate) fn trial_commands(
    reader: impl BufRead,
    kind: TrialKind,
    expected: Option<u64>,
) -> io::Result<TrialStart> {
    let mut commands = Vec::new();
    let state = read_recording(reader, |cmd| commands.push(cmd))?;
    if state.battle().and_then(|b| b.trial()).map(|t| t.kind()) != Some(kind) {
        return Err(io::Error::other("recording belongs to another mission"));
    }
    if expected.is_some_and(|hash| state_hash(&state) != hash) {
        return Err(io::Error::other(
            "checkpoint no longer reaches its decision",
        ));
    }
    Ok(TrialStart {
        rules: Rules::of(&state),
        commands,
        health: state.civilian_health(),
        extraction: state.battle().is_some_and(|b| b.extraction_enabled()),
    })
}
