//! Disk recording for the prototype battle. I/O and the file format live outside `sim`.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sim::battle::Command;
use sim::city::MissionPlan;
use sim::civilians::CivilianId;
use sim::fog::Facing;
use sim::grid::{FactionId, GridPos};
use sim::prototype_map::prototype_mission;
use sim::replay::{Command as SimCommand, SimState, apply, state_hash};
use sim::turn::UnitId;

const VERSION: u8 = 1;

#[derive(Serialize, Deserialize)]
struct Header {
    version: u8,
    owner: u8,
    heat: u32,
    seed: u64,
    start_hash: u64,
}

// Remote derives keep serialization out of sim and check the command schema against
// the real Rust types, including exhaustiveness when a command variant is added.
#[derive(Serialize, Deserialize)]
#[serde(remote = "UnitId")]
struct UnitIdDef(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "CivilianId")]
struct CivilianIdDef(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "GridPos")]
struct GridPosDef {
    x: u16,
    y: u16,
    z: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Facing", rename_all = "snake_case")]
enum FacingDef {
    All,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Command", rename_all = "snake_case")]
enum CommandDef {
    Move {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Attack {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Shoot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    AttackPart {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Delay {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Turn {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "FacingDef")]
        facing: Facing,
    },
    Evacuate {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Ignite {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    KnockDown {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    EndTurn,
}

#[derive(Serialize, Deserialize)]
struct Entry(#[serde(with = "CommandDef")] Command);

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

    pub(crate) fn set_mission(&mut self, mission: MissionPlan, start: &SimState) {
        self.header = Some(Header {
            version: VERSION,
            owner: mission.context.district_owner.0,
            seed: mission.seed,
            heat: mission.heat,
            start_hash: state_hash(start),
        });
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

/// Replay a battle recording against the current prototype map and rules.
pub fn replay_file(path: &Path) -> io::Result<SimState> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut line = Vec::new();
    reader.read_until(b'\n', &mut line)?;
    if !line.ends_with(b"\n") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing replay header",
        ));
    }
    let Header {
        version,
        owner,
        heat,
        seed,
        start_hash,
    } = serde_json::from_slice(&line)?;
    if version != VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unsupported replay version {version}"),
        ));
    }
    let mut state = prototype_mission(FactionId(owner), heat, seed);
    if state_hash(&state) != start_hash {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "replay starting state differs from this build",
        ));
    }
    loop {
        line.clear();
        reader.read_until(b'\n', &mut line)?;
        // A crash or write error can leave an incomplete final line.
        if !line.ends_with(b"\n") {
            return Ok(state);
        }
        let Entry(command) = serde_json::from_slice(&line)?;
        let _ = apply(&mut state, &SimCommand::Battle(command));
    }
}
