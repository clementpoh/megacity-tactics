//! Writes `docs/design/reference.md` from the Catalogue's facts (ADR 0050).
//! Run `cargo run -p sim --example reference` after changing a number or a card.

use sim::{
    ap::UNITS_PER_AP,
    catalogue::{Card, Fact, Learned, Subject},
    ranged::ShotMode,
};
use std::{
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn page_path() -> PathBuf {
    docs().join("design/reference.md")
}

fn main() -> io::Result<()> {
    fs::write(page_path(), page()?)
}

const INTRO: &str = "# Rules reference

[Design guide](README.md) · [Catalogue design](interface/catalogue.md) · [Rules ledger](implemented.md)

**Generated from the simulation, so do not edit it by hand.** After changing a number or a card, run `cargo run -p sim --example reference`. A test fails while this page is out of date.

This page says what the numbers are now, **including spoilers**. Each card links to the decision record that explains why. **On the player's card** says what adds the line to the in-game Catalogue. The last column is the row in the [rules ledger](implemented.md) that names the code and its test.

Ordinary human enemies have no card yet. The [Catalogue design](interface/catalogue.md#first-version) lists what may come next.
";

fn page() -> io::Result<String> {
    let mut out = INTRO.to_owned();
    for subject in [Subject::Weapon, Subject::Creature, Subject::Surface] {
        let heading = match subject {
            Subject::Weapon => "Weapons",
            Subject::Creature => "Creatures",
            Subject::Surface => "Surfaces and clouds",
        };
        let _ = write!(out, "\n## {heading}\n");
        for &card in Card::ALL.iter().filter(|c| c.subject() == subject) {
            let number = card.decision();
            let _ = write!(
                out,
                "\n### {}\n\n[ADR {number}](../decisions/{})\n\n| Fact | Value | On the player's card | Rule |\n| --- | --- | --- | --- |\n",
                name(card),
                record(number)?
            );
            for line in card.lines() {
                let (label, value) = words(line.fact);
                let _ = writeln!(
                    out,
                    "| {label} | {value} | {} | {} |",
                    earned(card, line.learned),
                    line.rule
                );
            }
        }
    }
    Ok(out)
}

/// The file name of a decision record, found by its number.
fn record(number: &str) -> io::Result<String> {
    fs::read_dir(docs().join("decisions"))?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .find(|name| name.starts_with(&format!("{number}-")))
        .ok_or_else(|| io::Error::other(format!("no decision record {number}")))
}

fn earned(card: Card, learned: Learned) -> String {
    let defeats = card.experience();
    match learned {
        Learned::Issued => "Day one".into(),
        Learned::Sight => "On sight".into(),
        Learned::Experience => format!("{defeats} defeated"),
        Learned::Study => "Study".into(),
        Learned::Finding(project) => format!("Study ({})", project.code()),
        Learned::ExperienceOrStudy => format!("{defeats} defeated or study"),
    }
}

fn name(card: Card) -> &'static str {
    match card {
        Card::Carbine => "Carbine",
        Card::Silt => "Silt",
        Card::Window => "Window",
        Card::Stoker => "Stoker",
        Card::Bulwark => "Bulwark",
        Card::Vatborn => "Vatborn",
        Card::Borer => "Borer",
        Card::Husk => "Husk",
        Card::Murmuration => "Murmuration",
        Card::Water => "Water",
        Card::LiveWater => "Live water",
        Card::Fire => "Fire",
        Card::Steam => "Steam",
        Card::Oil => "Oil",
        Card::Foam => "Foam",
        Card::Gas => "Leaking gas",
    }
}

fn ap(units: u16) -> String {
    let whole = units / UNITS_PER_AP;
    match (units % UNITS_PER_AP) * 100 / UNITS_PER_AP {
        0 => format!("{whole} AP"),
        hundredths => format!(
            "{} AP",
            format!("{whole}.{hundredths:02}").trim_end_matches('0')
        ),
    }
}

fn count(n: impl Into<u64>, unit: &str) -> String {
    let n = n.into();
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

fn words(fact: Fact) -> (&'static str, String) {
    match fact {
        Fact::Hp(hp) => ("Hit points", hp.to_string()),
        Fact::Initiative(n) => ("Initiative", n.to_string()),
        Fact::Melee {
            ap_units,
            damage,
            front,
            flank,
        } => (
            "Melee attack",
            format!(
                "{}, {damage} damage, {front}% from the front, {flank}% from a flank",
                ap(ap_units)
            ),
        ),
        Fact::LargeBody => ("Body", "2×2 cells".into()),
        Fact::AmarantLoss(value) => (
            "Collateral when destroyed",
            format!("{value}, House Amarant"),
        ),
        Fact::KilledByLiveWater => ("Live water", "Kills it".into()),
        Fact::ShotDamage(damage) => ("Damage", damage.to_string()),
        Fact::Range { optimal, max } => (
            "Range",
            format!("Best up to {optimal} cells, {max} at most"),
        ),
        Fact::Shot {
            mode,
            ap_units,
            accuracy,
        } => (
            match mode {
                ShotMode::Quick => "Quick shot",
                ShotMode::Standard => "Standard shot",
                ShotMode::Aimed => "Aimed shot",
                ShotMode::Sidearm => "Sidearm shot",
            },
            format!("{}, {accuracy} accuracy", ap(ap_units)),
        ),
        Fact::DryStepFactor(n) => ("Steps on dry ground", format!("{n}× AP")),
        Fact::DryTurnsToLive(n) => (
            "Out of water",
            format!("Dies after ending {} dry in a row", count(n, "turn")),
        ),
        Fact::TurnsOnWitnessingHorror => (
            "Turning",
            "A hidden Window turns after it witnesses a horror".into(),
        ),
        Fact::SharesSight => (
            "Sight",
            "Every enemy knows where the squad units it sees are".into(),
        ),
        Fact::BreaksWalls => (
            "Movement",
            "Breaks through walls when its body has no clear route".into(),
        ),
        Fact::HealsOnDryGround(hp) => (
            "Healing",
            format!("{hp} HP at the end of each round on dry ground"),
        ),
        Fact::VentsSteam { every, rounds } => (
            "Steam",
            format!(
                "Vents every {}, lasting {}",
                count(every, "round"),
                count(rounds, "round")
            ),
        ),
        Fact::CooledByWater => (
            "Water under any part",
            "Stops healing and steam while it stands there".into(),
        ),
        Fact::OrganNeedsObservers(n) => (
            "Finding the heat organ",
            format!("{n} agents see it at once, or the laboratory study is done"),
        ),
        Fact::OrganStoppedByAimedHit => (
            "Exposed heat organ",
            "An Aimed hit stops healing and steam for good. Anatomist can use Standard".into(),
        ),
        Fact::FrontPlate => ("Front plate", "Hits from the front do no damage".into()),
        Fact::AimedShotFindsGap => (
            "Gap in the plates",
            "Once studied, an Aimed shot does full damage from the front".into(),
        ),
        Fact::MarkedInACrowd => (
            "In a crowd",
            "Once studied, a hidden Window an agent can see is marked".into(),
        ),
        Fact::MarkedUnderWater => (
            "In the water",
            "Once studied, flooded cells where Silt wait show on the map".into(),
        ),
        Fact::MarkedThroughWalls => (
            "Behind walls",
            "Once studied, it is marked wherever it is on the map".into(),
        ),
        Fact::ShellStepsMarked => (
            "The shell's path",
            "Once studied, the tiles that a shell in sight will walk next are marked".into(),
        ),
        Fact::AimedShotFindsLead => (
            "The lead bird",
            "Once studied, an Aimed shot that hits scatters the whole flock".into(),
        ),
        Fact::PunchTiles(n) => ("Punch", format!("Throws {}", count(n, "tile"))),
        Fact::HaymakerTiles(n) => (
            "Haymaker",
            format!("Throws {}, a turn after marking the tile", count(n, "tile")),
        ),
        Fact::WallSlamDamage(n) => ("Victim thrown into a wall", format!("{n} extra damage")),
        Fact::ResistsDisplacement => ("Shoves and throws", "Moves one tile less".into()),
        Fact::HideStops(n) => ("Hide", format!("Takes {n} off each hit, down to 1")),
        Fact::HideFailsOffItsFeet => (
            "Off its feet",
            "Knocked down or prone, it takes every hit in full".into(),
        ),
        Fact::Digs { ap_units, damage } => (
            "Bite",
            format!(
                "{}, {damage} damage to a wall, a prop or the raised floor under it",
                ap(ap_units)
            ),
        ),
        Fact::WalksOn => (
            "Killed",
            "Gets up as a shell with no hit points. No hit hurts it".into(),
        ),
        Fact::ShellPace(times) => ("Shell's pace", format!("{times}x AP for a step")),
        Fact::ShellNotCounted => (
            "Shell and the mission",
            "Does not count as an enemy left".into(),
        ),
        Fact::ShellBreaks => ("Shell stopped by", "Fire or live water".into()),
        Fact::ShellWalksIntoHazards => (
            "Shell's way",
            "The shortest, through fire and live water".into(),
        ),
        Fact::FliesOverWalls {
            ap_units,
            tiles,
            level,
        } => (
            "Flight",
            format!(
                "{}, to any clear tile within {tiles}, over walls and through floors. A level counts as {level}",
                ap(ap_units)
            ),
        ),
        Fact::OneBirdPerHit => (
            "Birds",
            "One for each hit point. A hit takes one, and a shotgun or a blast takes more".into(),
        ),
        Fact::WeakensWithLosses => (
            "Losing birds",
            "Its damage is half the birds left, rounded up".into(),
        ),
        Fact::ScatteredByFire => ("Fire", "Scatters the whole flock".into()),
        Fact::KeepsFromFire(n) => (
            "Landing",
            format!("Never within {n} tiles of a fire on the same level"),
        ),
        Fact::OffTheGround => (
            "In the air",
            "Water, live water, shoves and falls do nothing to it".into(),
        ),
        Fact::DoesNotBurn => ("Fire", "Does nothing to it".into()),
        Fact::CarriesCurrent => (
            "Electricity",
            "Turns the whole connected pool into live water".into(),
        ),
        Fact::BoilsToSteam => ("Fire", "Boils it to steam".into()),
        Fact::StepFactor(n) => ("Steps onto it", format!("{n}× AP")),
        Fact::LightsAllAtOnce => ("Fire or a spark", "Lights every joined cell at once".into()),
        Fact::BurnsFor(rounds) => ("Once lit", format!("Burns for {}", count(rounds, "round"))),
        Fact::WaterLeavesItBurning => ("Water", "Does not put it out. Foam does".into()),
        Fact::PutsOutFire => ("Fire and oil", "Smothers both, without steam".into()),
        Fact::CoversLiveWater => ("Live water", "Safe to cross where foam covers it".into()),
        Fact::FlashDamage(n) => ("When lit", format!("{n} damage to everyone in the cloud")),
        Fact::HangsAfterLeak(rounds) => (
            "After the leak stops",
            format!("Hangs for {}", count(rounds, "round")),
        ),
        Fact::Lasts(rounds) => ("Lasts", count(rounds, "round")),
        Fact::KnocksDown { turns } => (
            "Anyone in it",
            format!("Knocked down, losing {}", count(turns, "turn")),
        ),
        Fact::Burns { damage, turns } => (
            "Anyone in it",
            format!("Burns for {damage} damage a turn, {}", count(turns, "turn")),
        ),
        Fact::DamagesFlammableParts(damage) => (
            "Flammable parts in or beside it",
            format!("{damage} damage a round"),
        ),
        Fact::BlocksSight => ("Sight", "Blocked".into()),
        Fact::SmokeBlocksSight => ("Sight", "Blocked by its smoke while it burns".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_reference_matches_the_simulation() {
        let committed = fs::read_to_string(page_path()).unwrap();
        assert!(
            committed.replace("\r\n", "\n") == page().unwrap(),
            "docs/design/reference.md is out of date: run `cargo run -p sim --example reference`"
        );
    }

    /// Facts about behaviour cannot be read from a constant, so each needs a tested rule.
    #[test]
    fn every_fact_cites_a_built_rule_in_the_ledger() {
        let ledger = fs::read_to_string(docs().join("design/implemented.md")).unwrap();
        for &card in Card::ALL {
            assert!(!card.lines().is_empty(), "{card:?} has no facts");
            for line in card.lines() {
                let row = ledger
                    .lines()
                    .find(|row| row.starts_with(&format!("| {} |", line.rule)))
                    .unwrap_or_else(|| panic!("{card:?} cites unknown rule {}", line.rule));
                assert!(row.contains("| Built |"), "{} is not built", line.rule);
            }
        }
    }
}
