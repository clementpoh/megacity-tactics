//! Real commands up to, but excluding, the decision. Check the final state
//! before replacing a battle or opening a new recording.
use super::{TrialKind, trial_commands};
use crate::{battle_view::BattleSim, fog::FogMemory};
use TrialKind::*;

pub(crate) struct Start {
    pub kind: TrialKind,
    pub label: &'static str,
    recording: Option<(&'static [u8], u64)>,
}

impl Start {
    const fn full(kind: TrialKind) -> Self {
        Self {
            kind,
            label: "Full mission",
            recording: None,
        }
    }

    const fn at(kind: TrialKind, label: &'static str, bytes: &'static [u8], hash: u64) -> Self {
        Self {
            kind,
            label,
            recording: Some((bytes, hash)),
        }
    }

    pub fn launch(&self, sim: &mut BattleSim) -> std::io::Result<FogMemory> {
        let (commands, health) = match self.recording {
            Some((bytes, hash)) => trial_commands(bytes, self.kind, Some(hash))?,
            None => (Vec::new(), true),
        };
        sim.start_trial(self.kind, commands, health)
    }
}

pub(crate) const STARTS: [Start; 9] = [
    Start::full(EastWard),
    Start::at(
        EastWard,
        "Return the sealed register?",
        include_bytes!("checkpoints/ward-return.jsonl"),
        0xf33e06b112da9788,
    ),
    Start::at(
        EastWard,
        "Send Panorama a copy?",
        include_bytes!("checkpoints/ward-send.jsonl"),
        0x1513b5fe59d6ed60,
    ),
    Start::at(
        EastWard,
        "File after the leak",
        include_bytes!("checkpoints/ward-file.jsonl"),
        0x68940cca4e8909ea,
    ),
    Start::full(LastTram),
    Start::at(
        LastTram,
        "Leave or wait for Mira?",
        include_bytes!("checkpoints/tram-exit.jsonl"),
        0x5398a60ad9eeb8fd,
    ),
    Start::full(DryLedger),
    Start::at(
        DryLedger,
        "Send Caisson the list?",
        include_bytes!("checkpoints/ledger-desk.jsonl"),
        0x6b374baa6102b0f7,
    ),
    Start::at(
        DryLedger,
        "File with the list withheld",
        include_bytes!("checkpoints/ledger-file.jsonl"),
        0x8621ff1d74490aa4,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_checkpoint_cannot_replace_the_battle_or_start_a_recording() {
        let mut sim = BattleSim::new(sim::prototype_map::prototype_state());
        let before = sim::replay::state_hash(sim.state());
        let dir = tempfile::tempdir().unwrap();
        sim.record_to(dir.path().to_owned());
        // A shorter, well-formed recording passes the initial dispatch checks.
        let (bytes, hash) = STARTS[5].recording.unwrap();
        let end = bytes[..bytes.len() - 1]
            .iter()
            .rposition(|&b| b == b'\n')
            .unwrap();
        let stale = Start::at(LastTram, "Truncated", &bytes[..=end], hash);
        assert!(stale.launch(&mut sim).is_err());
        assert_eq!(sim::replay::state_hash(sim.state()), before);
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    }
}
