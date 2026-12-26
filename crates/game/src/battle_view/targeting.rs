//! Read-only tactical forecasts. Only a real click can send a command.
use super::*;
use crate::view::Storey;
use sim::ap::UNITS_PER_AP;
use sim::battle::Unit;
use sim::civilians::{Noise, noise_distance};
use sim::events::Event;
use sim::grid::{BlastProfile, CHARGE_BLAST, HOME_CHARGE_BLAST};
use sim::los::Obstruction;
use sim::ranged::{self, AimError, Cover, ShotMode};
use sim::soldiers::Knack;
use std::collections::BTreeSet;

const CLEAR: Color = Color::srgb(0.3, 1., 0.55);
const COVERED: Color = Color::srgb(1., 0.72, 0.19);
const STOP: Color = Color::srgb(1., 0.3, 0.24);
const THREAT: Color = Color::srgba(1., 0.24, 0.18, 0.9);
const SIGHT: Color = Color::srgb(0.38, 0.87, 1.);

#[derive(Clone, Default)]
pub(super) struct Overlay {
    pub(super) aim: Option<(UnitId, GridPos)>,
    pub(super) inspect: bool,
    pub(super) watch: bool,
    field_colour: Option<Color>,
    route: Vec<GridPos>,
    /// Steps of the route that an enemy on Guard, in sight of the squad, covers.
    guarded: BTreeSet<GridPos>,
    /// Steps that cost double because the floor is oil.
    oil: BTreeSet<GridPos>,
    pub(super) origin: Option<(GridPos, Facing)>,
    pub(super) field: BTreeSet<GridPos>,
    pub(super) opens: BTreeSet<GridPos>,
    pub(super) closes: BTreeSet<GridPos>,
    sounds: Vec<(GridPos, u16)>,
    pub(super) lines: Vec<Line>,
    blocks: Vec<GridPos>,
    pub(super) risks: BTreeSet<GridPos>,
    people: Vec<GridPos>,
}

#[derive(Clone)]
pub(super) struct Line {
    from: GridPos,
    to: GridPos,
    colour: Color,
    dashed: bool,
    end: ShotEnd,
}

// Keyboard commands and enemy actions run after mouse input in the same frame.
pub(super) fn clear_stale(sim: Res<BattleSim>, mut hover: ResMut<ShotHover>) {
    if hover
        .revision
        .is_some_and(|key| key != (sim.generation(), sim.version()))
    {
        *hover = default();
    }
}

/// Whether a part beside this cell gives cover, from the rule that a shot and the edge bars read.
pub(super) fn beside_cover(grid: &TileGrid, at: GridPos) -> bool {
    neighbours(at).any(|p| p.z == at.z && ranged::cover_at(grid, p) != Cover::None)
}

pub(super) fn mode_name(mode: ShotMode) -> &'static str {
    match mode {
        ShotMode::Quick => "Quick",
        ShotMode::Standard => "Standard",
        ShotMode::Aimed => "Aimed",
        ShotMode::Sidearm => "Sidearm",
    }
}

pub(in crate::battle_view) const MODES: [(Bind, ShotMode); 4] = [
    (Bind::Quick, ShotMode::Quick),
    (Bind::Standard, ShotMode::Standard),
    (Bind::Aimed, ShotMode::Aimed),
    (Bind::Sidearm, ShotMode::Sidearm),
];

pub(super) fn mode_hint(actor: &Unit) -> Vec<(Prompt, String)> {
    let proficiency = actor.soldier().map(|s| s.proficiency).unwrap_or_default();
    let mut lines = vec![(Prompt::Action(Bind::Target), "Cycle visible enemies".into())];
    for (key, mode) in MODES {
        let Some(weapon) = actor.gun(mode) else {
            continue;
        };
        let cost = f32::from(mode.cost_for(weapon, actor)) / f32::from(UNITS_PER_AP);
        let mut hint = format!(
            "{} · {cost} AP · {}% base",
            mode_name(mode),
            mode.base_accuracy(weapon)
        );
        if mode == ShotMode::Quick && actor.quickdraw_ready() {
            hint.push_str(" · Quickdraw");
        }
        let bonus = proficiency.bonus(mode);
        if bonus > 0 {
            hint.push_str(&format!(" · +{bonus} practice"));
        }
        lines.push((Prompt::Action(key), hint));
    }
    lines
}

pub(super) fn watch_field(
    grid: &TileGrid,
    memory: &FogMemory,
    watcher: &Unit,
    preview: bool,
) -> Overlay {
    let field = memory
        .visible
        .iter()
        .copied()
        .filter(|&p| {
            grid.get(p).is_some_and(|part| !part.blocks()) && ranged::guards(grid, watcher, p)
        })
        .collect();
    Overlay {
        field,
        field_colour: Some(if watcher.side() == Side::Enemy {
            THREAT
        } else if preview {
            COVERED
        } else {
            Color::srgba(1., 0.76, 0.22, 0.5)
        }),
        ..default()
    }
}

fn aim_line(
    hover: &mut ShotHover,
    sim: &BattleSim,
    memory: &FogMemory,
    agent: &Unit,
    to: GridPos,
    end: ShotEnd,
    command: Command,
) -> Option<(Line, ranged::Weapon)> {
    let grid = sim.state().grid();
    let battle = sim.battle()?;
    let from = agent.pos();
    let overlay = &mut hover.overlay;
    let mut line = Line {
        from,
        to,
        colour: SIGHT,
        dashed: true,
        end,
    };
    let victim = command
        .unit_shot()
        .and_then(|(_, id, mode)| Some((battle.unit(id)?, mode)));
    let aim = match victim {
        Some((victim, mode)) => ranged::aim_at(grid, battle, agent, victim, mode),
        None => ranged::sight_with(grid, agent, to, ShotMode::Standard),
    };
    let weapon = match aim {
        Err(reason) => {
            let message = match reason {
                AimError::Range { distance, limit } => {
                    format!("Out of range · {distance} cells / max {limit}")
                }
                AimError::TooClose => "Too close · a heavy gun cannot fire beside itself".into(),
                AimError::Facing => "Outside facing · turn toward the target".into(),
                AimError::Cold => "Unseen · a thermal visor does not show Silt".into(),
                AimError::Unarmed if agent.charge() == Some(0) => "No shots left".into(),
                AimError::Unarmed => "No ranged attack".into(),
                AimError::Blocked(block) => {
                    let (label, cells) = match block {
                        Obstruction::Wall(p) => ("Wall", vec![p]),
                        Obstruction::Corner(a, b) => ("Sealed corner", vec![a, b]),
                        Obstruction::Deck(p) => ("Floor crossing", vec![p]),
                        Obstruction::Steam(p) => ("Steam", vec![p]),
                        Obstruction::Smoke(p) => ("Smoke", vec![p]),
                        Obstruction::OutsideMap => ("Map edge", vec![]),
                    };
                    if !cells.is_empty() && cells.iter().all(|p| memory.visible.contains(p)) {
                        line.to = cells[0];
                        line.end = ShotEnd::Cover(PartKind::Wall);
                        line.colour = STOP;
                        line.dashed = false;
                        overlay.blocks = cells;
                        format!("{label} blocks sight")
                    } else {
                        "Obstructed outside view".into()
                    }
                }
            };
            overlay.lines.push(line);
            hover.text = Some(format!("Squad sight only\n{message}"));
            return None;
        }
        Ok(weapon) => weapon,
    };
    if let Err(error) = battle.check(grid, command) {
        line.colour = STOP;
        overlay.lines.push(line);
        hover.text = Some(
            if error == BattleError::NotEnoughAp && command.unit_shot().is_some() {
                let cost = f32::from(hover.mode.cost_for(weapon, agent)) / f32::from(UNITS_PER_AP);
                format!("{} · needs {cost} AP", mode_name(hover.mode))
            } else {
                explain(StepError::Battle(error)).to_owned()
            },
        );
        return None;
    }
    line.dashed = false;
    overlay.sound(from, weapon.noise());
    overlay.aim = Some((agent.id(), to));
    Some((line, weapon))
}

fn gunfire(weapon: ranged::Weapon) -> &'static str {
    if weapon.sedative {
        "Quiet"
    } else if weapon.suppressed {
        "Suppressed"
    } else if weapon.boring {
        "As loud as a blast"
    } else {
        "Gunfire"
    }
}

fn shot_knacks(
    agent: &Unit,
    victim: &Unit,
    mode: ShotMode,
    parts: &ranged::Modifiers,
) -> impl Iterator<Item = Knack> {
    [
        (mode == ShotMode::Quick && agent.quickdraw_ready()).then_some(Knack::Quickdraw),
        (mode == ShotMode::Standard && agent.targets_heat_organ(victim, mode))
            .then_some(Knack::Anatomist),
        (parts.deadeye > 0).then_some(Knack::Deadeye),
        (parts.spotting > 0).then_some(Knack::Spotter),
    ]
    .into_iter()
    .flatten()
}

pub(super) fn landing_note(events: &[sim::events::Event], id: UnitId) -> String {
    use sim::events::Event;
    for event in events.iter().rev() {
        match *event {
            Event::Killed { unit } | Event::Bleeding { unit } if unit == id => {
                return " · lethal".into();
            }
            Event::WalksOn { unit } if unit == id => return " · leaves a shell".into(),
            Event::KnockedDown { unit } if unit == id => {
                return " · knocked down · lose turn".into();
            }
            Event::Prone { unit } if unit == id => {
                return format!(" · prone · {} AP to stand", sim::battle::STAND_AP);
            }
            _ => {}
        }
    }
    String::new()
}

/// Forecast only a hit from the Vatborn's current cell. Do not infer a
/// future approach direction, or expose an unseen wall or second victim.
pub(super) fn fling_risk(
    overlay: &mut Overlay,
    grid: &TileGrid,
    battle: &Battle,
    memory: &FogMemory,
    agent: &Unit,
    enemy: &Unit,
) -> Option<String> {
    use sim::events::Event;
    if enemy.kind() != UnitKind::Vatborn || !memory.visible.contains(&enemy.pos()) {
        return None;
    }
    let events = battle.vatborn_impact(grid, enemy.id(), agent.id())?;
    let mut destination = agent.pos();
    let mut loss = 0u32;
    let mut collision = false;
    let mut previous = enemy.pos();
    let attack = if enemy.haymaker_target().is_some() {
        "Haymaker"
    } else {
        "Punch"
    };
    let hidden = || Some(format!("{attack} · landing out of sight"));
    for event in &events {
        match *event {
            Event::Hit { target, damage, .. } if target == agent.id() => loss += u32::from(damage),
            Event::Slam { at, damage } if at == destination => {
                if sim::battle::beyond(previous, at).is_some_and(|p| !memory.visible.contains(&p)) {
                    return hidden();
                }
                loss += u32::from(damage);
                collision = true;
            }
            Event::Displaced { from, to, damage } if from == destination => {
                if !memory.visible.contains(&to) {
                    return hidden();
                }
                previous = from;
                destination = to;
                loss += u32::from(damage);
            }
            _ => {}
        }
    }
    overlay.risks.insert(destination);
    if destination != agent.pos() {
        overlay.lines.push(Line {
            from: agent.pos(),
            to: destination,
            colour: STOP,
            dashed: true,
            end: ShotEnd::Unit(agent.kind()),
        });
    }
    let extra = if collision {
        " + collision"
    } else if destination.z != agent.pos().z {
        " + fall"
    } else if destination == agent.pos()
        && agent.knockback_distance(1) == 0
        && battle.impact_rules() == sim::battle::ImpactRules::Current
    {
        " · resisted"
    } else {
        ""
    };
    Some(format!(
        "{attack}{extra} · {loss} damage{}",
        landing_note(&events, agent.id())
    ))
}

/// What a hit of `damage` takes off hit points, then `rule`, then what armour stops.
pub(super) fn loss(victim: &Unit, damage: u16, rule: &str) -> String {
    let left = victim.past_armour(damage);
    let mut text = format!("{left} damage{rule}");
    if left < damage {
        text.push_str(&format!(" · armour stops {}", damage - left));
    }
    text
}

/// What a sedative dart would do to `victim`.
pub(super) fn dart_effect(victim: &Unit) -> String {
    if victim.can_be_sedated() {
        format!("asleep for {} turns", sim::soldiers::WAKE_TURNS)
    } else if victim.armour() > 0 {
        "armour stops the dart".into()
    } else {
        "a dart has no effect on it".into()
    }
}

pub(super) fn target(
    hover: &mut ShotHover,
    sim: &BattleSim,
    memory: &FogMemory,
    names: &FactionNames,
    agent: &Unit,
    victim: &Unit,
) -> bool {
    let grid = sim.state().grid();
    let Some(battle) = sim.battle() else {
        return false;
    };
    let from = agent.pos();
    let to = ranged::target_cell(grid, agent, victim);
    let command = hover.mode.command(agent.id(), victim.id());
    let Some((mut line, weapon)) = aim_line(
        hover,
        sim,
        memory,
        agent,
        to,
        ShotEnd::Unit(victim.kind()),
        command,
    ) else {
        return false;
    };
    let overlay = &mut hover.overlay;
    let Some((mut preview, parts)) = ranged::shot_details(grid, agent, victim, hover.mode) else {
        return false;
    };
    let dart = weapon.sedative.then(|| dart_effect(victim));
    let harmless = preview.damage == 0 && !(weapon.sedative && victim.can_be_sedated());
    line.colour = if harmless {
        STOP
    } else if preview.cover.is_some() {
        COVERED
    } else {
        CLEAR
    };
    overlay.lines.push(line);
    preview.cover = preview.cover.filter(|at| memory.visible.contains(at));
    hover.cover = preview.cover;
    let hint = shot_hint(preview, grid, names);
    let (title, risk) = hint.split_once('\n').unwrap_or((&hint, ""));
    hover
        .knacks
        .extend(shot_knacks(agent, victim, hover.mode, &parts));
    let label = if hover.knacks.contains(&Knack::Quickdraw) {
        "Quickdraw"
    } else {
        mode_name(hover.mode)
    };
    let label = if agent.targets_heat_organ(victim, hover.mode) {
        if hover.mode == ShotMode::Standard {
            "Anatomist · Heat organ"
        } else {
            "Heat organ"
        }
    } else {
        label
    };
    let title = title.replacen(
        "Shoot",
        if victim.is_shell() {
            super::SHELL_NOTE
        } else if preview.damage == 0 && dart.is_none() {
            "Front plate"
        } else {
            label
        },
        1,
    );
    let scrutiny = sim.state().shot_scrutiny_of(weapon);
    let label = match parts.cover {
        Cover::None => "In the open".to_string(),
        Cover::Half => format!("Half cover −{}", parts.cover.penalty()),
        Cover::Full => format!("Full cover −{}", parts.cover.penalty()),
    };
    let clamp = if parts.raw() == i32::from(preview.chance) {
        ""
    } else {
        " · capped"
    };
    let risk = if dart.is_some() {
        "A dart that misses does no harm".to_owned()
    } else if !risk.is_empty() {
        let mut risk = risk.to_owned();
        if let Some(at) = preview.cover {
            let damage = weapon.damage_at(ranged::distance(from, to));
            consequences(overlay, sim, memory, at, damage, scrutiny, &mut risk);
        }
        risk
    } else if parts.cover == Cover::None {
        stray_warning(overlay, sim, memory, weapon, from, to)
    } else {
        "Cover outside view".to_owned()
    };
    let mut risk = risk;
    let struck = victim.cells().collect::<Vec<_>>();
    live_water(overlay, sim, memory, agent, hover.mode, &struck, &mut risk);
    let mut practice = if parts.proficiency > 0 {
        format!("   {} +{}", mode_name(hover.mode), parts.proficiency)
    } else {
        String::new()
    };
    if parts.deadeye > 0 {
        practice.push_str(&format!("   Deadeye +{}", parts.deadeye));
    }
    if parts.spotting > 0 {
        practice.push_str(&format!("   Spotter +{}", parts.spotting));
    }
    if victim.leads_flock(agent, hover.mode) {
        practice.push_str("   Lead bird · scatters the flock");
    }
    if parts.kneeling > 0 {
        practice.push_str(&format!("   Kneeling +{}", parts.kneeling));
    }
    if ranged::sight_with(grid, agent, to, hover.mode).is_err() {
        practice.push_str(if agent.feels_heat(grid, to) {
            "   Thermal visor"
        } else if weapon.boring {
            "   Through the wall"
        } else {
            "   Linked sights"
        });
    }
    if let Some(throw) = fling_risk(overlay, grid, battle, memory, agent, victim) {
        risk.push('\n');
        risk.push_str(&throw);
    }
    if weapon.push_at(ranged::distance(from, to)) > 0 {
        let (landing, push) = knock_back(sim, memory, command, victim.pos());
        hover.landing = landing;
        risk.push('\n');
        risk.push_str(&push);
    }
    let gun = match (hover.mode, agent.loadout()) {
        (ShotMode::Sidearm, Some(load)) => {
            crate::symbols::item_name(sim::equipment::Item::Secondary(load.secondary))
        }
        (_, Some(load)) => crate::symbols::item_name(sim::equipment::Item::Main(load.main)),
        _ => "Weapon",
    };
    let marks = crate::battle_view::orders::target_marks(
        victim.hp(),
        victim.full_hp(),
        victim.armour(),
        victim.loadout().map_or(victim.armour(), |load| {
            load.armour.points().max(victim.armour())
        }),
        victim.down().is_some(),
    );
    let condition = unit_condition(battle, victim);
    hover.text = Some(format!(
        "{gun} · {title} · {}\nBase {}   Aim +{}{practice}   Range −{}   Height +{}\n{label}{clamp}   ·   Target {condition} · {marks}\n{risk}\n{} +{scrutiny} scrutiny",
        dart.unwrap_or_else(|| loss(victim, preview.damage, "")),
        parts.accuracy,
        parts.aim,
        parts.range_cost,
        parts.height,
        gunfire(weapon)
    ));
    true
}

fn stray_warning(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    gun: ranged::Weapon,
    from: GridPos,
    to: GridPos,
) -> String {
    use ranged::Stray;
    let Some(battle) = sim.battle() else {
        return String::new();
    };
    let grid = sim.state().grid();
    let seen = |p| memory.visible.contains(&p);
    let mut risks = BTreeMap::new();
    let mut units = BTreeSet::new();
    for contact in ranged::misses(grid, battle, Some(gun), from, to, seen) {
        let Some(at) = contact.at() else { continue };
        if !overlay.risks.insert(at) {
            continue;
        }
        let label = match contact {
            Stray::Lost => continue,
            Stray::Combatant(_, id) if !units.insert(id) => continue,
            Stray::Combatant(_, id)
                if battle.is_lent(id)
                    || battle.unit(id).is_some_and(|u| u.side() == Side::Squad) =>
            {
                "ally"
            }
            Stray::Combatant(_, id)
                if battle
                    .unit(id)
                    .is_some_and(|u| matches!(u.side(), Side::Faction(_))) =>
            {
                "responder"
            }
            Stray::Combatant(..) => "enemy",
            Stray::Civilian(_) => "civilian",
            Stray::Part(p) => {
                let Some(part) = grid.get(p) else { continue };
                part.embedded
                    .map_or(part_name(part.kind), |e| utility_name(e.system))
            }
        };
        *risks.entry(label).or_insert(0) += 1;
    }
    if risks.is_empty() {
        return "Miss · no known contacts".into();
    }
    let labels = risks
        .into_iter()
        .map(|(name, n)| format!("{name} ×{n}"))
        .collect::<Vec<_>>();
    format!("Miss may hit · {}", labels.join(", "))
}

/// The water in sight that a hit from a cell carbine would make live, and who stands in it.
fn live_water(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    agent: &Unit,
    mode: ShotMode,
    struck: &[GridPos],
    text: &mut String,
) {
    let Some(battle) = sim.battle() else { return };
    let struck = struck.iter().copied();
    let mut pool = battle.live_water(sim.state().grid(), agent.id(), mode, struck);
    pool.retain(|p| memory.visible.contains(p));
    if pool.is_empty() {
        return;
    }
    let people = battle.crowd().present().iter();
    let people = people.filter(|c| pool.contains(&c.pos())).count();
    let squad = battle.units().filter(|u| u.side() == Side::Squad);
    let allies = squad.filter(|u| pool.contains(&u.pos())).count();
    let (tiles, s) = (pool.len(), if pool.len() == 1 { "" } else { "s" });
    text.push_str(&format!("\nHit makes water live · {tiles} tile{s}"));
    if allies + people > 0 {
        text.push_str(&format!(" · civilians {people} · squad {allies}"));
    }
    overlay.risks.extend(pool);
}

/// Where a hit from a close shotgun would leave its target, as far as the squad can see.
fn knock_back(
    sim: &BattleSim,
    memory: &FogMemory,
    command: Command,
    from: GridPos,
) -> (Option<GridPos>, String) {
    let mut after = sim.state().clone();
    let order = sim::replay::Command::Battle(command);
    let events =
        sim::events::apply_with_events_decided(&mut after, &order, true).unwrap_or_default();
    for event in events {
        match event {
            Event::Displaced { from: at, to, .. } if at == from => {
                return if memory.visible.contains(&to) {
                    (Some(to), "Hit pushes it back 1 tile".into())
                } else {
                    (None, "Hit pushes it out of sight".into())
                };
            }
            Event::Slam { at, damage } if at == from => {
                return (
                    None,
                    format!("Hit pushes it into an obstacle · {damage} damage"),
                );
            }
            _ => {}
        }
    }
    (None, "Hit does not push it back".into())
}

/// What a canister or a decoy speaker would do on `at`. Someone out of
/// sight never changes the words.
pub(super) fn toss(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    thrower: UnitId,
    at: GridPos,
    item: sim::equipment::Belt,
    text: &mut String,
) {
    use sim::equipment::Belt;
    let Some(battle) = sim.battle() else { return };
    let grid = sim.state().grid();
    match item {
        Belt::FoamCanister => {
            let known = grid.observed_terrain(memory.visible.iter().copied());
            let area = known.foam_reach(at, sim::battle::FOAM_CANISTER_RADIUS);
            let area = area.into_iter().filter(|p| memory.visible.contains(p));
            overlay.risks.extend(area);
            let tiles = overlay.risks.len();
            text.push_str(&format!(
                "\nFoam on {tiles} tiles · puts out fire and burning people"
            ));
            in_area(overlay, sim, text);
            area_hits(overlay, sim, memory, 0, text);
        }
        Belt::GasCanister => {
            let known = grid.observed_terrain(memory.visible.iter().copied());
            let radius = sim::battle::GAS_CANISTER_RADIUS;
            let burst = known.gas_burst(at, radius);
            let lit = !burst.is_empty();
            let area = if lit {
                burst
            } else {
                known.foam_reach(at, radius)
            };
            let area = area.into_iter().filter(|p| memory.visible.contains(p));
            overlay.risks.extend(area);
            let tiles = overlay.risks.len();
            let damage = sim::grid::GAS_FLASH.unit_damage;
            text.push_str(&if lit {
                format!("\nGoes off at once on {tiles} tiles · {damage} damage to everyone there")
            } else {
                format!(
                    "\nGas on {tiles} tiles for {} rounds · {damage} damage there once a flame reaches it",
                    sim::grid::GAS_ROUNDS
                )
            });
            in_area(overlay, sim, text);
            area_hits(overlay, sim, memory, if lit { damage } else { 0 }, text);
        }
        Belt::WaterCanister => {
            let known = grid.observed_terrain(memory.visible.iter().copied());
            let area = known.foam_reach(at, sim::battle::WATER_CANISTER_RADIUS);
            let area = area.into_iter().filter(|p| memory.visible.contains(p));
            overlay.risks.extend(area);
            let tiles = overlay.risks.len();
            text.push_str(&format!(
                "\nWater on {tiles} tiles · puts out burning people · Silt can cross it"
            ));
            in_area(overlay, sim, text);
            area_hits(overlay, sim, memory, 0, text);
        }
        Belt::FlashCanister => {
            let seen = battle.flashed(grid, thrower, at).into_iter();
            let seen: Vec<_> = seen
                .filter_map(|id| battle.unit(id))
                .filter(|u| memory.visible.contains(&u.pos()))
                .collect();
            overlay.risks.extend(seen.iter().map(|u| u.pos()));
            let squad = seen.iter().filter(|u| u.side() == Side::Squad).count();
            let enemies = seen.iter().filter(|u| u.side() == Side::Enemy).count();
            text.push_str(&format!(
                "\nDazzles whoever sees it · −{} AP next turn · Guard ends\nIn sight · enemies {enemies} · squad {squad}",
                sim::battle::FLASH_AP
            ));
            overlay.sound(at, Noise::Crash);
        }
        Belt::DaylightLamp => {
            overlay.field.extend(lamp_area(grid, at));
            text.push_str(&format!(
                "\nShows everyone within {} tiles for {} rounds, through walls\nNot a line of fire · +{} spread in this district",
                sim::battle::LAMP_RADIUS,
                sim::battle::LAMP_ROUNDS,
                sim::battle::LAMP_SPREAD
            ));
        }
        _ => {
            let radius = sim::battle::DECOY_RADIUS;
            let hears = |u: &&Unit| {
                u.side() == Side::Enemy
                    && u.down().is_none()
                    && memory.visible.contains(&u.pos())
                    && noise_distance(at, u.pos()) <= radius
            };
            let enemies = battle.units().filter(hears).count();
            text.push_str(&format!(
                "\nPlays gunfire · draws enemies within {radius} tiles\nIn sight · enemies {enemies} · civilians ignore it"
            ));
        }
    }
}

/// Where a steam canister's cloud would hang, and who would be in it.
pub(super) fn steam(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    text: &mut String,
) {
    let mut scratch = sim
        .state()
        .grid()
        .observed_terrain(memory.visible.iter().copied());
    let cloud = scratch.release_steam(at, sim::battle::CANISTER_RADIUS);
    overlay
        .risks
        .extend(cloud.iter().filter(|p| memory.visible.contains(p)));
    text.push_str(&format!(
        "\nSteam on {} tiles · blocks sight for {} rounds",
        overlay.risks.len(),
        sim::grid::STEAM_ROUNDS
    ));
    in_area(overlay, sim, text);
    area_hits(overlay, sim, memory, 0, text);
}

/// The blast of the charge that `order` places, or `None` when it spares whoever is beside it.
pub(super) fn charge_blast(actor: &Unit, order: Command) -> Option<BlastProfile> {
    let blast = match order {
        Command::PlaceCharge { .. } => CHARGE_BLAST,
        Command::PlaceHomeCharge { .. } => HOME_CHARGE_BLAST,
        _ => return None,
    };
    (!actor.has_knack(Knack::Breacher)).then_some(blast)
}

/// What a charge would do if everyone stood where they stand now. One that is shaped, or was set
/// by a Breacher, has no `blast`.
pub(super) fn charge(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    blast: Option<BlastProfile>,
    text: &mut String,
) {
    let source = blast.unwrap_or(CHARGE_BLAST).source_damage;
    let grid = sim.state().grid();
    let Some(part) = grid.get(at) else { return };
    let (kind, hp) = (part.kind, part.hp);
    let left = hp.saturating_sub(source);
    text.push_str(&format!(
        "\nGoes off at the start of your next turn\n{} · {hp} HP → {left} HP",
        part_name(kind)
    ));
    overlay.risks.extend(charge_area(grid, memory, at, blast));
    let harm = match blast {
        None => "Spares anyone beside it".to_owned(),
        Some(b) if b.radius > 1 => format!(
            "{} damage to walls and {} to anyone within {} tiles",
            b.area_damage, b.unit_damage, b.radius
        ),
        Some(b) => format!("{} damage to anyone beside it", b.unit_damage),
    };
    text.push_str(&format!(
        "\n{harm} · +{} scrutiny",
        sim::scrutiny::EXPLOSION_ROUND
    ));
    overlay.sound(at, Noise::Explosion);
    let before = text.len();
    let blow = match blast {
        None => Blow::Shaped,
        Some(blast) if grid.breaks_through(at) => Blow::Charge(blast),
        Some(_) => Blow::Hit(source),
    };
    aftermath(overlay, sim, memory, at, (blow, source), 0, text);
    // `aftermath` counts people itself when the part breaks.
    if text.len() == before {
        in_area(overlay, sim, text);
    }
    area_hits(
        overlay,
        sim,
        memory,
        blast.map_or(0, |b| b.unit_damage),
        text,
    );
}

/// What a cutting rig would open, and what comes with it.
pub(super) fn cut(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    text: &mut String,
) {
    let Some(part) = sim.state().grid().get(at) else {
        return;
    };
    text.push_str(&format!(
        "\nStraight through the {} · no blast · heard within {} tiles",
        part_name(part.kind).to_lowercase(),
        sim::civilians::MUFFLED_RADIUS
    ));
    overlay.risks.insert(at);
    aftermath(overlay, sim, memory, at, (Blow::Cut, u16::MAX), 0, text);
}

/// What a keystone charge would bring down, and who is on it or under it.
pub(super) fn keystone(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    storey: sim::grid::Storey,
    text: &mut String,
) {
    use sim::grid::Storey;
    let (gone, events) = collapse(sim, memory, at, Blow::Keystone(storey));
    let which = match storey {
        Storey::Above => "the floor above it",
        Storey::Below => "the floor it stands on",
    };
    text.push_str(&format!(
        "\nAt the start of your next turn drops {which} · {} tiles\nNo blast to the sides · +{} scrutiny",
        gone.len(),
        sim::scrutiny::EXPLOSION_ROUND
    ));
    overlay.sound(at, Noise::Explosion);
    overlay.risks.extend(gone);
    overlay.risks.extend(events.iter().filter_map(debris_at));
    in_area(overlay, sim, text);
}

/// Who a crowd stunner would put on the floor, among those the squad can see.
pub(super) fn stun(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    bearer: &Unit,
    text: &mut String,
) {
    let Some(battle) = sim.battle() else { return };
    let grid = sim.state().grid();
    let radius = sim::battle::STUN_RADIUS;
    let area = grid.observed_terrain(memory.visible.iter().copied());
    let area = area.foam_reach(bearer.pos(), radius);
    overlay
        .risks
        .extend(area.into_iter().filter(|p| memory.visible.contains(p)));
    overlay.sound(bearer.pos(), Noise::Crash);
    let struck = battle.stunned(grid, bearer.id()).into_iter();
    let struck: Vec<_> = struck
        .filter_map(|id| battle.unit(id))
        .filter(|u| u.cells().any(|p| memory.visible.contains(&p)))
        .collect();
    let of = |side| struck.iter().filter(|u| u.side() == side).count();
    let people = battle.crowd().present().iter();
    let people = people
        .filter(|c| c.down().is_none() && overlay.risks.contains(&c.pos()))
        .count();
    text.push_str(&format!(
        "\nKnocks down everyone within {radius} tiles but you · nobody is hurt · not horrors\nIn area · enemies {} · squad {} · civilians {people}",
        of(Side::Enemy),
        of(Side::Squad)
    ));
}

/// Every tile that a daylight lamp at `at` shows, hidden ones too, so that the outline gives
/// nothing away.
pub(super) fn lamp_area(grid: &TileGrid, at: GridPos) -> Vec<GridPos> {
    around(grid, at, sim::battle::LAMP_RADIUS)
}

fn around(grid: &TileGrid, at: GridPos, radius: u16) -> Vec<GridPos> {
    let (wide, deep, _) = grid.dims();
    let xs = at.x.saturating_sub(radius)..=(at.x + radius).min(wide - 1);
    xs.flat_map(|x| {
        let ys = at.y.saturating_sub(radius)..=(at.y + radius).min(deep - 1);
        ys.map(move |y| GridPos { x, y, z: at.z })
    })
    .collect()
}

/// Where the litany reaches on its carrier's level.
pub(super) fn litany_area(grid: &TileGrid, from: GridPos) -> Vec<GridPos> {
    around(grid, from, sim::battle::LITANY_RADIUS)
}

/// Which horrors in sight the litany would hold back.
pub(super) fn litany(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    from: GridPos,
    text: &mut String,
) {
    let Some(battle) = sim.battle() else { return };
    overlay.field.extend(litany_area(sim.state().grid(), from));
    let held = battle
        .units()
        .filter(|u| u.side() == Side::Enemy && u.kind().is_horror() && u.down().is_none())
        .filter(|u| u.cells().any(|p| memory.visible.contains(&p)))
        .filter(|u| sim::battle::in_litany(from, u))
        .count();
    text.push_str(&format!(
        "\nHorrors within {} tiles leave the squad alone until this agent’s next turn\nIn sight · {held} · any you attack stop listening · +{} spread in this district",
        sim::battle::LITANY_RADIUS,
        sim::battle::LITANY_SPREAD
    ));
}

/// The tiles in sight that a mains key would flood or drain.
pub(super) fn turn_key(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    from: GridPos,
    flow: sim::grid::Flow,
    text: &mut String,
) {
    let known = sim
        .state()
        .grid()
        .observed_terrain(memory.visible.iter().copied());
    let area = known.key_reach(from, flow);
    overlay
        .risks
        .extend(area.into_iter().filter(|p| memory.visible.contains(p)));
    let tiles = overlay.risks.len();
    text.push_str(&match flow {
        sim::grid::Flow::Flood => format!(
            "\nWater on {tiles} tiles in sight · puts out fire · carries current · Silt can cross it"
        ),
        sim::grid::Flow::Drain => format!("\nTakes the water off {tiles} tiles in sight"),
    });
    in_area(overlay, sim, text);
}

/// The cells in sight that a charge at `at` reaches. Its own blast hurts people even if the
/// part it is fixed to holds.
pub(super) fn charge_area(
    grid: &TileGrid,
    memory: &FogMemory,
    at: GridPos,
    blast: Option<BlastProfile>,
) -> Vec<GridPos> {
    let Some(blast) = blast else {
        return Vec::new();
    };
    let mut scratch = grid.observed_terrain(memory.visible.iter().copied());
    let blasts = scratch.explode(at, blast).blasts;
    blasts
        .into_iter()
        .flat_map(|blast| blast.area)
        .filter(|p| memory.visible.contains(p))
        .collect()
}

/// Civilians in sight whom the blast from `command` would reach. An order that would hit
/// any of them asks to be confirmed. Someone out of sight never changes the answer.
pub(super) fn blast_crowd(sim: &BattleSim, memory: &FogMemory, command: Command) -> usize {
    let Some(battle) = sim.battle() else { return 0 };
    let actor = |id| battle.unit(id);
    let crowd = |hit: &dyn Fn(&GridPos) -> bool| {
        let people = battle.crowd().present().iter().map(|c| c.pos());
        people
            .filter(|p| memory.visible.contains(p) && hit(p))
            .count()
    };
    let (at, blow) = match command {
        Command::Toss {
            at,
            item: sim::equipment::Belt::GasCanister,
            ..
        } => {
            let grid = sim.state().grid();
            let known = grid.observed_terrain(memory.visible.iter().copied());
            let burst = known.gas_burst(at, sim::battle::GAS_CANISTER_RADIUS);
            return crowd(&|p| burst.contains(p));
        }
        Command::PlaceShaped { at, .. } => (at, Blow::Shaped),
        Command::PlaceKeystone { at, storey, .. } => (at, Blow::Keystone(storey)),
        Command::PlaceCharge { unit, at } | Command::PlaceHomeCharge { unit, at } => {
            let Some(actor) = actor(unit) else { return 0 };
            (
                at,
                charge_blast(actor, command).map_or(Blow::Shaped, Blow::Charge),
            )
        }
        Command::Cut { at, .. } => (at, Blow::Cut),
        Command::TerrainShot { unit, at } => {
            let Some((from, weapon)) = actor(unit).and_then(|u| Some((u.pos(), u.weapon()?)))
            else {
                return 0;
            };
            (at, Blow::Hit(weapon.damage_at(ranged::distance(from, at))))
        }
        Command::AttackPart { unit, at } => {
            let Some(actor) = actor(unit) else { return 0 };
            (at, Blow::Hit(actor.part_damage()))
        }
        _ => return 0,
    };
    let grid = sim.state().grid();
    let mut scratch = grid.observed_terrain(memory.visible.iter().copied());
    let changes = blow.land(&mut scratch, at);
    let mut hit: BTreeSet<_> = changes.blasts.into_iter().flat_map(|b| b.area).collect();
    // Anyone on a floor that gives way, or under it, is hit too (ADR 0055).
    let (gone, events) = collapse(sim, memory, at, blow);
    hit.extend(gone);
    hit.extend(events.iter().filter_map(debris_at));
    crowd(&|p| hit.contains(p))
}

/// How a part is struck, for a forecast.
#[derive(Clone, Copy)]
enum Blow {
    Hit(u16),
    Charge(BlastProfile),
    /// A Breacher's charge, which only touches the part it is on.
    Shaped,
    Keystone(sim::grid::Storey),
    /// A cutting rig, which goes through whatever is there.
    Cut,
}

impl Blow {
    fn land(self, grid: &mut TileGrid, at: GridPos) -> sim::grid::Damage {
        match self {
            Self::Hit(damage) => grid.damage_chain(at, damage),
            Self::Charge(blast) => grid.explode(at, blast),
            Self::Shaped => grid.breach(at, CHARGE_BLAST),
            Self::Keystone(storey) => grid.drop_keystone(at, storey, CHARGE_BLAST),
            Self::Cut => grid.cut(at),
        }
    }
}

/// The map as the squad knows it: what it sees now, and what it saw that has not changed.
pub(super) fn as_known(grid: &TileGrid, memory: &FogMemory) -> TileGrid {
    let same = |p: &GridPos| {
        memory.visible.contains(p)
            || (memory.knows(*p) && memory.remembered_hp(*p) == grid.get(*p).map(|part| part.hp))
    };
    grid.observed_terrain(grid.iter().map(|(p, _)| p).filter(same))
}

/// What a blow would bring down. Floors out of sight count while they are as the squad last
/// saw them. Any other unseen floor is taken to stand and to hold its neighbours up.
/// Returns the tiles that go and what follows, as far as the squad knows what is below.
fn collapse(
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    blow: Blow,
) -> (BTreeSet<GridPos>, Vec<Event>) {
    let (Some(battle), grid) = (sim.battle(), sim.state().grid()) else {
        return default();
    };
    let mut scratch = as_known(grid, memory);
    let changes = blow.land(&mut scratch, at);
    let mut gone: BTreeSet<_> = changes.fallen.iter().map(|f| f.at).collect();
    gone.extend(scratch.loose());
    if gone.is_empty() {
        return default();
    }
    let events = battle.blast_motion(&scratch, &changes);
    gone.extend(events.iter().filter_map(|event| match event {
        Event::Collapsed { at, .. } => Some(*at),
        _ => None,
    }));
    (gone, events)
}

/// Where a piece of floor comes down.
fn debris_at(event: &Event) -> Option<GridPos> {
    match event {
        Event::Collapsed { to, .. } => Some(*to),
        _ => None,
    }
}

/// What the panel asks before an order goes ahead with civilians in its blast.
pub(super) fn ask(people: usize) -> String {
    let who = if people == 1 { "civilian" } else { "civilians" };
    format!("\n{people} {who} in danger · choose again to go ahead")
}

fn in_area(overlay: &Overlay, sim: &BattleSim, text: &mut String) {
    let Some(battle) = sim.battle() else { return };
    let people = battle.crowd().present().iter();
    let people = people.filter(|c| overlay.risks.contains(&c.pos())).count();
    let squad = battle.units().filter(|u| u.side() == Side::Squad);
    let allies = squad.filter(|u| overlay.risks.contains(&u.pos())).count();
    if allies + people > 0 {
        text.push_str(&format!("\nIn area · civilians {people} · squad {allies}"));
    }
}

/// Whether `event` is someone going down with one of the `gone` floors.
fn falls_from(event: &Event, gone: &BTreeSet<GridPos>) -> bool {
    matches!(event, Event::Displaced { from, .. } if gone.contains(from))
}

/// Resolve on a disposable grid to project visible chain reactions and
/// surface changes. Only count people the squad can currently identify.
pub(super) fn consequences(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    damage: u16,
    shot: u32,
    text: &mut String,
) {
    let floor = sim.state().grid().breaks_through(at);
    let blow = if floor {
        Blow::Charge(CHARGE_BLAST)
    } else {
        Blow::Hit(damage)
    };
    aftermath(overlay, sim, memory, at, (blow, damage), shot, text);
}

/// `consequences` of a given blow, which does `damage` to the part it strikes.
fn aftermath(
    overlay: &mut Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    at: GridPos,
    (blow, damage): (Blow, u16),
    shot: u32,
    text: &mut String,
) {
    use sim::grid::{DamageOutcome, EmbeddedSystem::*};
    let grid = sim.state().grid();
    let Some(part) = grid.get(at) else { return };
    // Only an explosion aims at a floor, and one can blow away what is already rubble.
    let floor = grid.breaks_through(at);
    if part.hp > damage || (part.kind == PartKind::Rubble && !floor) {
        let gas = part
            .embedded
            .is_some_and(|e| matches!(e.system, GasLine | GasTank));
        if gas && part.hp > damage && grid.spills() && !grid.switched(at) {
            text.push_str(&format!(
                "\nLeaks gas for {} rounds · any flame sets it off",
                sim::grid::GAS_LEAK_ROUNDS
            ));
        }
        return;
    }
    let mut scratch = grid.observed_terrain(memory.visible.iter().copied());
    let changes = blow.land(&mut scratch, at);
    let scrutiny = sim.state().impact_scrutiny(&changes, shot);
    let mut loss = changes
        .isolated
        .iter()
        .filter(|e| e.owner.is_some())
        .fold(0u32, |n, e| n.saturating_add(e.value));
    let mut releases = Vec::new();
    for (cell, outcome) in &changes.outcomes {
        let (cell, outcome) = (*cell, outcome.clone());
        if !memory.visible.contains(&cell) {
            continue;
        }
        let noise = match (blow, sim::battle::noise_of(&outcome)) {
            (Blow::Cut, Noise::Crash) => Noise::Muffled,
            (_, noise) => noise,
        };
        overlay.sound(cell, noise);
        if cell != at {
            overlay.risks.insert(cell);
        }
        if let DamageOutcome::Destroyed {
            owner,
            value,
            released,
        } = outcome
        {
            if owner.is_some() {
                loss = loss.saturating_add(value);
            }
            if let Some(system) = released {
                if system.owner.is_some() {
                    loss = loss.saturating_add(system.value);
                }
                releases.push(match system.system {
                    WaterMain | WaterTank => "flood",
                    GasTank => "blast",
                    GasLine => "fire",
                    PowerConduit => "power discharge",
                    OilLine | OilBarrel => "oil spill",
                    Sprinkler => "foam",
                });
            }
        }
    }
    // The whole body is one property loss. Use only newly charged, visible
    // cells, so a hidden water connection cannot change this forecast.
    if let Some(battle) = sim.battle() {
        for u in battle
            .units()
            .filter(|u| u.kind() == sim::battle::UnitKind::Bulwark)
        {
            if u.cells().any(|p| {
                memory.visible.contains(&p)
                    && !sim::silt::is_live(grid, p)
                    && sim::silt::is_live(&scratch, p)
            }) {
                loss = loss.saturating_add(sim::battle::BULWARK_VALUE);
                text.push_str("\nLive water · Bulwark defeated");
            }
        }
    }
    text.push_str(&format!("\nDestroyed · property {loss}"));
    if !releases.is_empty() {
        text.push_str(&format!(
            "\nRelease · {} · +{scrutiny} scrutiny",
            releases.join(" + ")
        ));
    }
    if changes.blasts.len() > 1 {
        let tanks = changes.blasts.len();
        text.push_str(&format!("\nChain: {tanks} tanks"));
        if let Some(second) = changes.blasts.get(1) {
            overlay.risks.extend(
                second
                    .area
                    .iter()
                    .copied()
                    .filter(|p| memory.visible.contains(p)),
            );
        }
    }
    let (gone, fallen) = collapse(sim, memory, at, blow);
    if !gone.is_empty() {
        let below = fallen.iter().filter_map(debris_at);
        let cells = gone.iter().copied().chain(below);
        overlay
            .risks
            .extend(cells.filter(|p| memory.visible.contains(p)));
        let s = if gone.len() == 1 { "" } else { "s" };
        text.push_str(&format!("\nCollapses · {} tile{s}", gone.len()));
        if let Some(battle) = sim.battle() {
            let people = battle.crowd().present().iter().map(|c| c.pos());
            let standing = battle.units().map(Unit::pos).chain(people);
            let on = standing
                .filter(|p| gone.contains(p) && memory.visible.contains(p))
                .count();
            if on > 0 {
                text.push_str(&format!(" · {on} standing there"));
            }
        }
    }
    if let Some(battle) = sim.battle() {
        let motion = if changes.blasts.is_empty() {
            Vec::new()
        } else {
            battle.blast_motion(&scratch, &changes)
        };
        let thrown = motion.iter().filter(|e| !falls_from(e, &gone));
        let dropped = fallen.iter().filter(|e| falls_from(e, &gone));
        for (event, verb, all) in thrown
            .map(|e| (e, "Knockback", &motion))
            .chain(dropped.map(|e| (e, "Falls", &fallen)))
        {
            match *event {
                Event::Displaced { from, to, damage }
                    if memory.visible.contains(&from) && memory.visible.contains(&to) =>
                {
                    overlay.risks.insert(to);
                    text.push_str(&format!(
                        "\n{verb} → {}, {} · level {}",
                        to.x,
                        to.y,
                        to.z + 1
                    ));
                    if damage > 0 {
                        text.push_str(&format!(" · fall {damage}"))
                    }
                    if let Some(unit) = battle.units().find(|u| u.pos() == from) {
                        text.push_str(&landing_note(all, unit.id()));
                    }
                }
                Event::Slam { at, damage } if memory.visible.contains(&at) => {
                    text.push_str(&format!("\nCollision · {damage} damage"))
                }
                _ => {}
            }
        }
    }
    for blast in changes.blasts {
        overlay.risks.extend(
            blast
                .area
                .into_iter()
                .filter(|p| memory.visible.contains(p)),
        );
    }
    overlay.risks.extend(
        memory.visible.iter().copied().filter(|&p| {
            grid.surface(p) != scratch.surface(p) || grid.cloud(p) != scratch.cloud(p)
        }),
    );
    in_area(overlay, sim, text);
}

/// Who a throw or charge would hit, the damage, and any fire already in the area.
/// Only people and cells in sight are named.
pub(super) fn area_hits(
    overlay: &Overlay,
    sim: &BattleSim,
    memory: &FogMemory,
    damage: u16,
    text: &mut String,
) {
    let Some(battle) = sim.battle() else { return };
    let grid = sim.state().grid();
    for unit in battle.units() {
        if !unit
            .cells()
            .any(|p| overlay.risks.contains(&p) && memory.visible.contains(&p))
        {
            continue;
        }
        let who = if unit.side() == Side::Squad {
            format!("S{}", unit.id().0)
        } else {
            format!("E{}", unit.id().0)
        };
        if damage > 0 {
            text.push_str(&format!("\n{who} · {damage} damage"));
        } else {
            text.push_str(&format!("\n{who} in the area"));
        }
    }
    for person in battle.crowd().present() {
        if overlay.risks.contains(&person.pos()) && memory.visible.contains(&person.pos()) {
            if damage > 0 {
                text.push_str(&format!("\nC{} · {damage} damage", person.id().0));
            } else {
                text.push_str(&format!("\nC{} in the area", person.id().0));
            }
        }
    }
    let fires = overlay
        .risks
        .iter()
        .filter(|p| grid.surface(**p).is_some_and(sim::grid::Surface::burns))
        .count();
    if fires > 0 {
        let word = if fires == 1 { "cell" } else { "cells" };
        text.push_str(&format!("\nFire · {fires} {word}"));
    }
}

pub(super) fn part(
    hover: &mut ShotHover,
    sim: &BattleSim,
    memory: &FogMemory,
    names: &FactionNames,
    agent: &Unit,
    at: GridPos,
) -> bool {
    let grid = sim.state().grid();
    let Some(part) = grid
        .get(at)
        .filter(|_| grid.targetable(at) && memory.visible.contains(&at))
    else {
        return false;
    };
    let command = Command::TerrainShot {
        unit: agent.id(),
        at,
    };
    let Some((mut line, weapon)) = aim_line(
        hover,
        sim,
        memory,
        agent,
        at,
        ShotEnd::Cover(part.kind),
        command,
    ) else {
        return false;
    };
    line.colour = COVERED;
    hover.overlay.lines.push(line);
    hover.cover = Some(at);
    let damage = weapon.damage_at(ranged::distance(agent.pos(), at));
    let mut text = format!(
        "Shoot {} · {}% hit · {} AP\n{} HP → {} HP · {:?}",
        part_name(part.kind),
        sim::ranged::terrain_chance(agent, at).unwrap_or_default(),
        weapon.ap,
        part.hp,
        part.hp.saturating_sub(damage),
        part.material
    );
    if let Some(owner) = part.owner {
        text.push_str(&format!("\n{} · value {}", names.name(owner), part.value));
        if let Some(standing) = hover.standing {
            let stance = if standing >= sim::city::FRIENDLY {
                "friendly"
            } else if standing < 0 {
                "hostile"
            } else {
                "wary"
            };
            text.push_str(&format!(" · standing {standing} · {stance}"));
        }
    }
    if let Some(system) = part.embedded {
        text.push_str(&format!("\nAt risk · {}", utility_name(system.system)));
        if let Some(owner) = system.owner {
            text.push_str(&format!(" · {} ({})", names.name(owner), system.value));
        }
    }
    let scrutiny = sim.state().shot_scrutiny_of(weapon);
    consequences(
        &mut hover.overlay,
        sim,
        memory,
        at,
        damage,
        scrutiny,
        &mut text,
    );
    let overlay = &mut hover.overlay;
    live_water(
        overlay,
        sim,
        memory,
        agent,
        ShotMode::Standard,
        &[at],
        &mut text,
    );
    text.push_str(&format!("\n{} +{scrutiny} scrutiny", gunfire(weapon)));
    hover.text = Some(text);
    true
}

#[derive(Default)]
pub(super) struct WalkCache {
    key: Option<(u64, u64, GridPos, bool, ShotMode)>,
    overlay: Overlay,
    knacks: Vec<Knack>,
    text: Option<String>,
}

impl WalkCache {
    pub(super) fn preview(
        &mut self,
        hover: &mut ShotHover,
        sim: &BattleSim,
        memory: &FogMemory,
        cell: GridPos,
        inspect: bool,
    ) {
        let key = (sim.generation(), sim.version(), cell, inspect, hover.mode);
        if self.key != Some(key) {
            self.key = Some(key);
            self.overlay = default();
            self.knacks.clear();
            self.text = self.forecast(sim, memory, cell, inspect, hover.mode);
        }
        if self.text.is_some() {
            hover.text.clone_from(&self.text);
            hover.knacks.clone_from(&self.knacks);
            hover.overlay.clone_from(&self.overlay);
        }
    }

    /// Mark the steps that a guard in sight covers, and name those guards. One out of sight is
    /// never hinted at.
    fn guards(&mut self, grid: &TileGrid, battle: &Battle, memory: &FogMemory) -> Vec<String> {
        let steps = self.overlay.route.get(1..).unwrap_or_default();
        let mut names = Vec::new();
        for guard in battle.units().filter(|u| {
            u.side() == Side::Enemy
                && u.watching()
                && u.cells().any(|p| memory.visible.contains(&p))
        }) {
            let covered: Vec<_> = steps
                .iter()
                .copied()
                .filter(|&p| ranged::guards(grid, guard, p))
                .collect();
            if !covered.is_empty() {
                names.push(format!("E{}", guard.id().0));
                self.overlay.guarded.extend(covered);
            }
        }
        names
    }

    fn forecast(
        &mut self,
        sim: &BattleSim,
        memory: &FogMemory,
        cell: GridPos,
        inspect: bool,
        mode: ShotMode,
    ) -> Option<String> {
        let id = squad_active(sim)?;
        let battle = sim.battle()?;
        let grid = sim.state().grid();
        let me = battle.unit(id)?;
        let round = battle.round_number();
        let after;
        let mut guards = Vec::new();
        let (grid, battle) = if cell == me.pos() && inspect {
            (grid, battle)
        } else {
            after = crate::hover::after_walk(grid, battle, cell)?;
            if !after.0.iter().all(|&p| memory.knows(p)) {
                return None;
            }
            self.overlay.route.push(me.pos());
            self.overlay.route.extend(&after.0);
            self.overlay.oil =
                crate::battle_view::orders::oil_steps(sim.state().grid(), &self.overlay.route);
            guards = self.guards(grid, battle, memory);
            (&after.2, &after.1)
        };
        let agent = battle.unit(id)?;
        let units = if battle.same_turn(round, id) {
            battle.ap_units(id)
        } else {
            0
        };
        let left = f32::from(units) / f32::from(UNITS_PER_AP);
        let mut hint = format!("{left} AP left");
        if !guards.is_empty() {
            hint.push_str(&format!("\nMay draw a Guard shot · {}", guards.join(", ")));
        }
        for enemy in battle.units().filter(|u| u.kind() == UnitKind::Vatborn) {
            if let Some(risk) = fling_risk(&mut self.overlay, grid, battle, memory, agent, enemy) {
                hint.push('\n');
                hint.push_str(&risk);
            }
        }
        if !inspect {
            return Some(format!("Move · {hint}"));
        }
        let overlay = &mut self.overlay;
        overlay.inspect = true;
        overlay.origin = Some((cell, agent.facing()));
        overlay.field = memory
            .visible
            .iter()
            .copied()
            .filter(|&p| grid.get(p).is_some() && agent.sees_cell_from(grid, cell, p))
            .collect();
        overlay.people = battle
            .crowd()
            .present()
            .iter()
            .map(|c| c.pos())
            .filter(|p| overlay.field.contains(p))
            .collect();
        let mut shots = Vec::new();
        for enemy in battle
            .units()
            .filter(|u| u.side() == Side::Enemy && u.cells().any(|p| overlay.field.contains(&p)))
        {
            let shot = mode.command(id, enemy.id());
            let legal = units > 0 && battle.check(grid, shot).is_ok();
            let Some((preview, parts)) = ranged::shot_details(grid, agent, enemy, mode) else {
                continue;
            };
            let dart = agent.gun(mode).is_some_and(|g| g.sedative);
            let harmless = preview.damage == 0 && !(dart && enemy.can_be_sedated());
            let colour = if !legal {
                SIGHT
            } else if harmless {
                STOP
            } else if preview.cover.is_some() {
                COVERED
            } else {
                CLEAR
            };
            overlay.lines.push(Line {
                from: cell,
                to: ranged::target_cell(grid, agent, enemy),
                colour,
                dashed: !legal,
                end: ShotEnd::Unit(enemy.kind()),
            });
            let result = if legal && harmless {
                if dart {
                    "no effect".to_owned()
                } else {
                    let why = if enemy.is_shell() { "shell" } else { "plate" };
                    format!("{why} · 0 damage")
                }
            } else if legal {
                let mut result = format!("{}%", preview.chance);
                for k in shot_knacks(agent, enemy, mode, &parts) {
                    if !self.knacks.contains(&k) {
                        self.knacks.push(k);
                    }
                    result.push_str(&format!(" · {}", k.name()));
                }
                result
            } else {
                "sight only".to_owned()
            };
            shots.push(format!("E{}  {result}", enemy.id().0));
        }
        hint.push_str(&format!(" · Known sight · {}", mode_name(mode)));
        if shots.is_empty() {
            hint.push_str("\nNo visible enemies")
        } else {
            for pair in shots.chunks(2) {
                hint.push('\n');
                hint.push_str(&pair.join("     "));
            }
        }
        Some(hint)
    }
}

fn ground(storey: Storey, p: GridPos) -> Vec3 {
    storey.centre(p).with_y(storey.floor(p.z) + 0.075)
}

pub(super) fn draw_cover(
    g: &mut Brush,
    storey: Storey,
    grid: &TileGrid,
    memory: &FogMemory,
    cell: GridPos,
) {
    for p in neighbours(cell).filter(|p| p.z == cell.z && memory.visible.contains(p)) {
        let cover = ranged::cover_at(grid, p);
        if cover == Cover::None {
            continue;
        }
        let toward = storey.centre(p) - storey.centre(cell);
        let side = toward.cross(Vec3::Y) * 0.23;
        let base = ground(storey, cell) + toward * 0.43;
        for n in 0..if cover == Cover::Full { 2 } else { 1 } {
            let c = base + Vec3::Y * (0.05 + n as f32 * 0.11);
            g.bar(c - side, c + side, 0.065, COVERED);
        }
    }
}

/// Short corners leave adjacent risks visually separate and keep the model visible.
pub(super) fn brackets(g: &mut Brush, storey: Storey, p: GridPos, colour: Color) {
    body_brackets(g, storey, p, colour, false);
}

pub(super) fn body_brackets(g: &mut Brush, storey: Storey, p: GridPos, colour: Color, large: bool) {
    let (centre, r, h) = if large {
        (
            storey.centre(p).with_y(storey.floor(p.z) + 0.95) + Vec3::new(0.5, 0., 0.5),
            0.98,
            0.90,
        )
    } else {
        (
            storey.centre(p).with_y(storey.floor(p.z) + 0.55),
            0.485,
            0.5,
        )
    };
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            for y in [-1., 1.] {
                let corner = centre + Vec3::new(x * r, y * h, z * r);
                for axis in [Vec3::X * x, Vec3::Y * y, Vec3::Z * z] {
                    g.bar(corner, corner - axis * 0.2, 0.035, colour);
                }
            }
        }
    }
}

pub(super) fn sound_hint(
    sim: Res<BattleSim>,
    memory: Res<FogMemory>,
    mut hover: ResMut<ShotHover>,
) {
    let Some(b) = sim.battle() else { return };
    if hover.overlay.sounds.is_empty() {
        return;
    }
    let hint = hover.overlay.hearing(b, &memory);
    if let Some(text) = hover.text.as_mut()
        && !text.ends_with(&hint)
    {
        text.push_str(&hint);
    }
}

impl Overlay {
    pub(super) fn sound(&mut self, p: GridPos, noise: Noise) {
        if let Some(r) = noise.radius() {
            self.sounds.push((p, r));
        }
    }

    fn hearing(&self, b: &Battle, memory: &FogMemory) -> String {
        let inside = |p| {
            memory.visible.contains(&p)
                && self
                    .sounds
                    .iter()
                    .any(|&(at, r)| noise_distance(at, p) <= r)
        };
        let people = b
            .crowd()
            .present()
            .iter()
            .filter(|c| inside(c.pos()))
            .count();
        let enemies = b
            .units()
            .filter(|u| u.side() == Side::Enemy && inside(u.pos()))
            .count();
        let noun = if enemies == 1 { "enemy" } else { "enemies" };
        let people_noun = if people == 1 { "civilian" } else { "civilians" };
        format!("\nPossible noise · in sight · {people} {people_noun} · {enemies} {noun}")
    }

    pub(super) fn draw(
        &self,
        paint: &mut Paint,
        storey: Storey,
        grid: &TileGrid,
        view: Option<&View>,
        cut: &crate::cutaway::Cutaway,
    ) {
        let shown = |p: GridPos| !cut.hides(p) && view.is_none_or(|v| v.0.shows(p.z));
        for (set, colour) in [(&self.opens, CLEAR), (&self.closes, STOP)] {
            for &p in set {
                if shown(p) {
                    brackets(&mut paint.marks, storey, p, colour);
                }
            }
        }
        // Manhattan hearing distance forms a diamond, reduced at each
        // storey. Draw the union once even for overlapping chain reactions.
        if !self.sounds.is_empty() {
            let (w, h, levels) = grid.dims();
            for z in (0..levels).filter(|&z| view.is_none_or(|v| v.0.shows(z))) {
                let heard: BTreeSet<_> = (0..h)
                    .flat_map(|y| (0..w).map(move |x| GridPos { x, y, z }))
                    .filter(|&p| {
                        !cut.hides(p)
                            && self
                                .sounds
                                .iter()
                                .any(|&(at, r)| noise_distance(at, p) <= r)
                    })
                    .map(column)
                    .collect();
                let y = storey.floor(z) + 0.075;
                paint.marks.dashes(&heard, y, 1, 0.045, COVERED);
            }
        }
        self.draw_field(paint, storey, &shown);
        self.draw_route(&mut paint.marks, storey, &shown);
        if let Some((at, facing)) = self.origin
            && shown(at)
        {
            let c = ground(storey, at);
            paint.marks.ring(c, 0.36, 0.05, SIGHT);
            if let Some((x, z)) = facing.step() {
                let ahead = Vec3::new(x as f32, 0., z as f32).normalize();
                paint
                    .marks
                    .pointer(c + ahead * 0.4, ahead * 0.17, 0.26, SIGHT);
            }
        }
        for &p in self.people.iter().filter(|&&p| shown(p)) {
            let c = ground(storey, p);
            paint.marks.ring(c, 0.34, 0.05, Color::WHITE);
        }
        for &p in self.risks.iter().filter(|&&p| shown(p)) {
            if grid.get(p).is_some_and(|part| part.blocks()) {
                brackets(&mut paint.marks, storey, p, STOP);
            } else {
                draw_cell(storey, paint, p, STOP);
                paint.marks.disc(ground(storey, p), 0.13, STOP);
            }
        }
        for &p in self.blocks.iter().filter(|&&p| shown(p)) {
            brackets(&mut paint.marks, storey, p, STOP);
        }
        for line in self.lines.iter().filter(|line| shown(line.to)) {
            draw_aim(&mut paint.marks, storey, line);
        }
    }

    /// Sight has an unbroken edge. A Guard area has a dashed one and a light wash.
    fn draw_field(&self, paint: &mut Paint, storey: Storey, shown: &impl Fn(GridPos) -> bool) {
        let mut levels: BTreeMap<u8, BTreeSet<(i32, i32)>> = BTreeMap::new();
        for &p in self.field.iter().filter(|&&p| shown(p)) {
            levels.entry(p.z).or_default().insert(column(p));
        }
        for (z, cells) in levels {
            let y = storey.floor(z) + 0.075;
            let tint = self.field_colour.unwrap_or(SIGHT);
            let fade = tint.with_alpha(0.);
            paint
                .marks
                .region(&cells, y, 0.42, tint.with_alpha(0.28), fade);
            if self.field_colour.is_some() {
                paint.marks.dashes(&cells, y, 3, 0.05, tint);
            } else {
                paint.marks.region(&cells, y, 0.05, tint, tint);
            }
        }
    }

    /// One path with a dot at each step and a pointer at the end.
    fn draw_route(&self, marks: &mut Brush, storey: Storey, shown: &impl Fn(GridPos) -> bool) {
        let up = Vec3::Y * 0.01;
        for (width, bright) in [(0.13, false), (0.075, true)] {
            for pair in self.route.windows(2) {
                let tint = match (
                    bright,
                    self.guarded.contains(&pair[1]),
                    self.oil.contains(&pair[1]),
                ) {
                    (false, _, _) => paint::INK,
                    (true, true, _) => STOP,
                    (true, false, true) => hud::GOLD,
                    (true, false, false) => hud::MINT,
                };
                if shown(pair[0]) && shown(pair[1]) {
                    let (from, to) = (ground(storey, pair[0]), ground(storey, pair[1]));
                    marks.strip(from + up, to + up, width, tint);
                    marks.disc(from + up, width / 2., tint);
                    marks.disc(to + up, width / 2., tint);
                }
            }
        }
        for &p in self.route.iter().filter(|&&p| shown(p)) {
            if self.guarded.contains(&p) && self.route.last() != Some(&p) {
                // Ringed like a sight, so the warning does not rest on its colour.
                marks.disc(ground(storey, p) + up, 0.1, STOP);
                marks.ring(ground(storey, p) + up, 0.24, 0.05, STOP);
            } else {
                marks.disc(ground(storey, p) + up, 0.075, hud::MINT);
            }
        }
        if let [.., before, last] = self.route[..]
            && shown(last)
        {
            let to = ground(storey, last) + up;
            let ahead = (to - ground(storey, before)).with_y(0.).normalize_or_zero();
            let tint = if self.guarded.contains(&last) {
                STOP
            } else {
                hud::MINT
            };
            if ahead == Vec3::ZERO {
                marks.disc(to, 0.17, tint);
            } else {
                marks.pointer(to - ahead * 0.02, ahead * 0.3, 0.36, tint);
            }
        }
    }
}

/// A line of short beads for a shot, or longer dashes for a throw or a fall, and a sight on
/// the place it reaches. The gaps keep it distinct from the solid tracer of a real shot.
fn draw_aim(marks: &mut Brush, storey: Storey, line: &Line) {
    let start = storey.centre(line.from) + Vec3::Y * 0.17;
    let end = impact_point(storey, line.to, line.end);
    let (spacing, filled) = if line.dashed {
        (0.36, 0.6)
    } else {
        (0.17, 0.42)
    };
    let n = (start.distance(end) / spacing).ceil().max(1.);
    let half = (end - start) * (filled / 2. / n);
    for i in 0..n as usize {
        let p = start.lerp(end, (i as f32 + 0.5) / n);
        marks.bar(p - half, p + half, 0.032, line.colour);
    }
    let centre = ground(storey, line.to);
    marks.ring(centre, 0.40, 0.05, line.colour);
    for d in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z] {
        marks.strip(centre + d * 0.40, centre + d * 0.49, 0.06, line.colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::grid::{MapPart, Material, TileGridBuilder};
    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }
    fn scenario(wall: Option<GridPos>, facing: Facing) -> (BattleSim, FogMemory) {
        let mut grid = TileGridBuilder::new(14, 5, 2);
        for x in 0..14 {
            for y in 0..5 {
                let kind = if Some(at(x, y)) == wall {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                grid.place(
                    at(x, y),
                    MapPart {
                        kind,
                        material: Material::Concrete,
                        owner: None,
                        value: 0,
                        hp: 5,
                        embedded: None,
                    },
                );
            }
        }
        let battle = Battle::new(vec![
            Unit::with_facing(UnitId(1), Side::Squad, at(1, 2), 10, 9, facing)
                .with_weapon(ranged::CARBINE),
            Unit::with_facing(UnitId(2), Side::Squad, at(6, 0), 10, 8, Facing::SouthWest),
            Unit::new(UnitId(3), Side::Enemy, at(7, 2), 8, 5),
            Unit::new(UnitId(4), Side::Enemy, at(10, 2), 8, 4),
        ]);
        let sim = BattleSim::new(SimState::mission(grid.build(), 2, battle, 0));
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        (sim, memory)
    }

    fn inspect(sim: &BattleSim, memory: &FogMemory) -> (ShotHover, bool) {
        let b = sim.battle().unwrap();
        let mut aim = ShotHover::default();
        let legal = target(
            &mut aim,
            sim,
            memory,
            &FactionNames::default(),
            b.unit(UnitId(1)).unwrap(),
            b.unit(UnitId(3)).unwrap(),
        );
        (aim, legal)
    }
    #[test]
    fn punch_preview_is_read_only_and_hides_unseen_landings() {
        let mut sim = BattleSim::new(sim::battle::vatborn_study());
        sim.send(Command::EndTurn);
        sim.send(Command::EndTurn);
        for command in sim::enemy_ai::plan_turn(sim.state().grid(), sim.battle().unwrap()) {
            if matches!(command, Command::Attack { .. }) {
                break;
            }
            sim.send(command);
        }
        let hash = sim::replay::state_hash(sim.state());
        let battle = sim.battle().unwrap();
        let agent = battle.unit(UnitId(1)).unwrap();
        let enemy = battle.unit(UnitId(10)).unwrap();
        let mut memory = FogMemory::default();
        memory.visible.extend([agent.pos(), enemy.pos()]);
        let preview = |overlay: &mut Overlay, memory: &FogMemory| {
            fling_risk(overlay, sim.state().grid(), battle, memory, agent, enemy).unwrap()
        };
        let mut overlay = Overlay::default();
        assert_eq!(
            preview(&mut overlay, &memory),
            "Punch · landing out of sight"
        );
        assert!(overlay.lines.is_empty() && overlay.risks.is_empty());
        memory.visible.insert(at(3, 5));
        assert_eq!(
            preview(&mut overlay, &memory),
            "Punch · 4 damage · prone · 1 AP to stand"
        );
        assert!(overlay.risks.contains(&at(3, 5)));
        assert!(
            overlay
                .lines
                .iter()
                .any(|l| l.dashed && l.from == agent.pos() && l.to == at(3, 5))
        );
        assert_eq!(hash, sim::replay::state_hash(sim.state()));
    }

    #[test]
    fn a_cell_shot_forecast_counts_the_live_water_in_sight() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        use sim::equipment::{Item, Loadout, MainWeapon};
        let (agent, foe) = (UnitId(1), UnitId(3));
        let scene = |main| {
            let mut grid = TileGridBuilder::new(9, 3, 1);
            for (x, y) in (0..9).flat_map(|x| (0..3).map(move |y| (x, y))) {
                let floor = MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 5,
                    embedded: None,
                };
                grid.place(at(x, y), floor);
            }
            for x in 4..7 {
                grid.water(at(x, 1));
            }
            let kit = Loadout::default().with(Item::Main(main));
            let battle = Battle::with_civilians(
                vec![
                    Unit::with_facing(agent, Side::Squad, at(1, 1), 10, 9, Facing::East)
                        .with_loadout(kit),
                    Unit::new(foe, Side::Enemy, at(4, 1), 8, 5),
                ],
                vec![Civilian::new(CivilianId(1), at(6, 1), Affiliation::Public)],
            );
            BattleSim::new(SimState::mission(grid.build(), 2, battle, 0))
        };
        let sim = scene(MainWeapon::CellCarbine);
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let (aim, legal) = inspect(&sim, &memory);
        let text = aim.text.unwrap();
        assert!(legal, "{text}");
        let line = "Hit makes water live · 3 tiles · civilians 1 · squad 0";
        assert!(text.contains(line), "{text}");
        assert!((4..7).all(|x| aim.overlay.risks.contains(&at(x, 1))));
        // Water nobody can see is not counted.
        memory.visible.remove(&at(6, 1));
        let text = inspect(&sim, &memory).0.text.unwrap();
        assert!(text.contains("live · 2 tiles\n"), "{text}");

        let sim = scene(MainWeapon::Carbine);
        memory.refresh(&sim);
        let text = inspect(&sim, &memory).0.text.unwrap();
        assert!(!text.contains("water"), "{text}");
    }

    #[test]
    fn a_route_warns_of_a_guard_in_sight_and_stays_quiet_about_a_hidden_one() {
        let (sim, mut memory) = scenario(None, Facing::East);
        let state = sim.state();
        let units = sim.battle().unwrap().units().cloned();
        let units: Vec<_> = units
            .map(|u| match u.id() {
                UnitId(3) => {
                    Unit::with_facing(UnitId(3), Side::Enemy, at(7, 2), 8, 20, Facing::West)
                        .with_weapon(ranged::CARBINE)
                }
                _ => u,
            })
            .collect();
        let state = SimState::mission(state.grid().clone(), 2, Battle::new(units), 0);
        let mut sim = BattleSim::new(state);
        sim.send(Command::Watch { unit: UnitId(3) });
        assert_eq!(sim.battle().unwrap().active(), Some(UnitId(1)));
        memory.refresh(&sim);

        let forecast = |memory: &FogMemory| {
            let mut cache = WalkCache::default();
            let mut hover = ShotHover::default();
            cache.preview(&mut hover, &sim, memory, at(3, 2), false);
            (hover.text.unwrap(), hover.overlay.guarded)
        };
        let (text, guarded) = forecast(&memory);
        assert!(text.contains("May draw a Guard shot · E3"), "{text}");
        assert!(guarded.contains(&at(2, 2)) && guarded.contains(&at(3, 2)));

        memory.visible.remove(&at(7, 2));
        let (text, guarded) = forecast(&memory);
        assert!(!text.contains("Guard shot") && guarded.is_empty(), "{text}");
    }

    #[test]
    fn the_shot_card_says_what_kneeling_changes() {
        let (mut sim, memory) = scenario(None, Facing::East);
        let (aim, _) = inspect(&sim, &memory);
        assert!(!aim.text.unwrap().contains("Kneeling"));
        sim.send(Command::Kneel { unit: UnitId(1) });
        let (aim, _) = inspect(&sim, &memory);
        assert!(aim.text.unwrap().contains("Kneeling +10"));
    }

    #[test]
    fn linked_sights_turn_squad_sight_into_a_shot_and_say_so() {
        use sim::projects::{Briefing, Project};
        let (sim, _) = scenario(None, Facing::West);
        let state = sim.state();
        let units = sim.battle().unwrap().units().cloned();
        let units = units.map(|u| match u.side() {
            Side::Squad => u.with_briefing(Briefing::of([Project::LinkedSights])),
            _ => u,
        });
        let battle = Battle::new(units.collect());
        let sim = BattleSim::new(SimState::mission(state.grid().clone(), 2, battle, 0));
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let (aim, legal) = inspect(&sim, &memory);
        assert!(legal && !aim.overlay.lines[0].dashed);
        assert!(aim.text.unwrap().contains("Linked sights"));
    }

    #[test]
    fn targeting_distinguishes_squad_sight_cover_and_obstruction() {
        let (sim, memory) = scenario(None, Facing::West);
        let (aim, legal) = inspect(&sim, &memory);
        assert!(!legal && aim.overlay.lines[0].dashed);
        assert!(aim.overlay.sounds.is_empty());
        assert!(aim.text.unwrap().contains("turn toward"));
        let (sim, memory) = scenario(Some(at(3, 2)), Facing::East);
        let (aim, legal) = inspect(&sim, &memory);
        assert!(!legal);
        assert_eq!(aim.overlay.blocks, [at(3, 2)]);
        assert_eq!(aim.overlay.lines[0].to, at(3, 2));
        let (sim, memory) = scenario(Some(at(6, 3)), Facing::East);
        let (aim, legal) = inspect(&sim, &memory);
        assert!(legal);
        assert_eq!(aim.cover, None);
        assert!(aim.overlay.risks.contains(&at(6, 3)));
        assert_eq!(aim.overlay.aim, Some((UnitId(1), at(7, 2))));
        let text = aim.text.unwrap();
        for expected in [
            "70% hit",
            "4 damage",
            "Range −5",
            "Miss may hit",
            "Gunfire +1",
        ] {
            assert!(text.contains(expected), "{text}");
        }
        assert_eq!(sim.state().tick(), 0);
        assert!(sim.log().is_empty());
    }

    #[test]
    fn overlapping_noise_counts_only_visible_listeners_once() {
        let (sim, mut memory) = scenario(None, Facing::East);
        let b = sim.battle().unwrap();
        let (mut aim, ok) = inspect(&sim, &memory);
        assert!(ok);
        memory.visible.extend([at(7, 2), at(10, 2)]);
        assert!(aim.overlay.hearing(b, &memory).contains("1 enemy"));
        aim.overlay.sound(at(6, 2), Noise::Crash);
        assert!(aim.overlay.hearing(b, &memory).contains("2 enemies"));
        memory.visible.remove(&at(7, 2));
        assert!(aim.overlay.hearing(b, &memory).contains("1 enemy"));
        assert!(sim.log().is_empty());
    }

    #[test]
    fn specialist_icons_follow_mode_cover_and_exposure() {
        use sim::battle::{HeatOrgan, UnitKind};
        use sim::soldiers::{Knacks, Lineup, Roster};
        let mut plan = crate::playtest::areas().next().unwrap();
        let mut veteran = Roster::default().members()[0].soldier;
        veteran.knacks = Knacks::checked([6, 0, 0, 0, 0, 6, 2]).unwrap();
        plan.lineup = Lineup::checked([Some(veteran), None, None, None]);
        let state = plan.start();
        let actor = state.battle().unwrap().unit(UnitId(1)).unwrap();
        let target = |organ| {
            Unit::new(UnitId(10), Side::Enemy, at(3, 2), 20, 5).with_kind(UnitKind::Stoker(organ))
        };
        let check = |mode, organ, cover| {
            let enemy = target(organ);
            let mut parts = ranged::shot_details(state.grid(), actor, &enemy, mode)
                .unwrap()
                .1;
            parts.deadeye = cover;
            shot_knacks(actor, &enemy, mode, &parts).collect::<Vec<_>>()
        };
        use HeatOrgan::{Disabled, Exposed, Unknown};
        use ShotMode::{Aimed, Quick, Standard};
        assert_eq!(check(Quick, Exposed, 0), [Knack::Quickdraw]);
        assert_eq!(check(Standard, Exposed, 0), [Knack::Anatomist]);
        assert!(check(Standard, Unknown, 0).is_empty());
        assert!(check(Standard, Disabled, 0).is_empty());
        assert!(check(Aimed, Exposed, 0).is_empty());
        assert_eq!(check(Aimed, Exposed, 20), [Knack::Deadeye]);
    }

    #[test]
    fn spotter_icon_matches_target_and_cached_destination_then_clears() {
        let mut sim = BattleSim::new(sim::battle::stoker_study());
        sim.send(Command::EndTurn);
        sim.send(Command::Turn {
            unit: UnitId(2),
            facing: Facing::SouthEast,
        });
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let b = sim.battle().unwrap();
        let agent = b.unit(UnitId(2)).unwrap();
        let mut aim = ShotHover::default();
        assert!(target(
            &mut aim,
            &sim,
            &memory,
            &FactionNames::default(),
            agent,
            b.unit(UnitId(10)).unwrap()
        ));
        assert_eq!(aim.knacks, [Knack::Spotter]);
        let mut cache = WalkCache::default();
        for _ in 0..2 {
            aim.knacks.clear();
            cache.preview(&mut aim, &sim, &memory, agent.pos(), true);
            assert_eq!(aim.knacks, [Knack::Spotter]);
        }
        cache.preview(&mut aim, &sim, &memory, at(4, 6), false);
        assert!(aim.knacks.is_empty());
    }

    #[test]
    fn destination_sight_uses_arrival_facing_budget_and_current_knowledge() {
        let (mut sim, mut memory) = scenario(None, Facing::North);
        sim.send(Command::Turn {
            unit: UnitId(1),
            facing: Facing::West,
        });
        memory.refresh(&sim);
        let mut cache = WalkCache::default();
        let mut aim = ShotHover::default();
        let before = sim.state().rng_position();
        cache.preview(&mut aim, &sim, &memory, at(2, 2), true);
        let text = aim.text.as_deref().unwrap();
        assert!(
            text.contains("2.5 AP left") && text.contains("E3  75%"),
            "{text}"
        );
        assert!(!text.contains("E4"));
        assert_eq!(aim.overlay.origin, Some((at(2, 2), Facing::East)));
        assert_eq!(aim.overlay.lines.len(), 1);
        assert!(
            aim.overlay
                .field
                .iter()
                .all(|&p| sim.state().grid().get(p).is_some())
        );
        assert!(!aim.overlay.lines[0].dashed);
        cache.preview(&mut aim, &sim, &memory, at(3, 2), true);
        assert!(aim.text.as_deref().unwrap().contains("sight only"));
        assert!(aim.overlay.lines[0].dashed);
        // Without moving the cursor, the remaining 1.5 AP now buys a Quick shot.
        aim.mode = ShotMode::Quick;
        cache.preview(&mut aim, &sim, &memory, at(3, 2), true);
        assert!(aim.text.unwrap().contains("E3  55%"));
        assert!(!aim.overlay.lines[0].dashed);
        assert_eq!(sim.state().rng_position(), before);
        assert_eq!(sim.log().len(), 1);
        assert_eq!(
            sim.battle().unwrap().unit(UnitId(1)).unwrap().pos(),
            at(1, 2)
        );
    }

    #[test]
    fn crouch_follows_the_cover_rule_without_a_command() {
        let (sim, _) = scenario(Some(at(1, 1)), Facing::East);
        let mut grid = sim.state().grid().clone();
        assert!(beside_cover(&grid, at(1, 2)));
        assert!(!beside_cover(&grid, at(2, 2)));
        // Rubble still gives half cover, so the agent stays down behind it.
        grid.damage(at(1, 1), 99);
        assert_eq!(ranged::cover_at(&grid, at(1, 1)), Cover::Half);
        assert!(beside_cover(&grid, at(1, 2)));
        for (kind, covered) in [
            (PartKind::Prop, true),
            (PartKind::Wall, true),
            (PartKind::Floor, false),
        ] {
            let mut b = TileGridBuilder::new(2, 1, 1);
            for (x, kind) in [(0, PartKind::Floor), (1, kind)] {
                b.place(
                    at(x, 0),
                    MapPart {
                        kind,
                        material: Material::Wood,
                        owner: None,
                        value: 0,
                        hp: 4,
                        embedded: None,
                    },
                );
            }
            assert_eq!(beside_cover(&b.build(), at(0, 0)), covered, "{kind:?}");
        }
    }
}

#[cfg(test)]
mod impact_tests {
    use super::*;
    use sim::prototype_map::{WATER_MAIN_AT, prototype_map};
    use sim::ranged::CARBINE;

    #[test]
    fn a_stray_in_fog_stays_out_of_the_forecast_log_and_tracer() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        let at = |x| GridPos { x, y: 5, z: 0 };
        for x in [8, 9] {
            let victim = at(x + 1);
            let battle = Battle::with_civilians(
                vec![
                    Unit::new(UnitId(1), Side::Squad, at(1), 10, 9).with_weapon(CARBINE),
                    Unit::new(UnitId(2), Side::Enemy, at(x), 8, 1),
                ],
                vec![Civilian::new(CivilianId(1), victim, Affiliation::Public)],
            );
            // Seed 4 misses and continues east. Only the nearer civilian is in view.
            let mut sim = BattleSim::new(SimState::mission(prototype_map(), 4, battle, 0));
            let mut memory = FogMemory::default();
            memory.refresh(&sim);
            let visible = x == 8;
            assert_eq!(memory.visible.contains(&victim), visible);
            let mut aim = ShotHover::default();
            let battle = sim.battle().unwrap();
            assert!(target(
                &mut aim,
                &sim,
                &memory,
                &FactionNames::default(),
                battle.unit(UnitId(1)).unwrap(),
                battle.unit(UnitId(2)).unwrap()
            ));
            assert_eq!(aim.overlay.risks.contains(&victim), visible);
            assert_eq!(aim.text.unwrap().contains("civilian"), visible);
            sim.send(Command::Shoot {
                unit: UnitId(1),
                target: UnitId(2),
            });
            assert_eq!(sim.battle().unwrap().crowd().hurt(), 1);
            assert_eq!(
                sim.combat_log()
                    .all()
                    .iter()
                    .any(|s| s.contains("civilian")),
                visible
            );
            let shot = sim.pending.combat_cues[0].shot.unwrap();
            assert_eq!(shot.to, if visible { victim } else { at(x) });
            assert_eq!(matches!(shot.end, ShotEnd::Miss(_)), !visible);
        }
    }

    #[test]
    fn live_water_forecast_counts_a_visible_bulwark_once_without_exposing_hidden_tiles() {
        let mut sim = BattleSim::new(sim::battle::bulwark_study());
        let at = |x| GridPos { x, y: 3, z: 0 };
        let shot = |x| Command::TerrainShot {
            unit: UnitId(1),
            at: at(x),
        };
        let mut memory = FogMemory::default();
        memory
            .visible
            .extend(sim.state().grid().iter().map(|(p, _)| p));
        let forecast = |sim: &BattleSim, memory: &FogMemory| {
            let mut text = String::new();
            consequences(&mut Overlay::default(), sim, memory, at(5), 4, 0, &mut text);
            text
        };
        assert!(!forecast(&sim, &memory).contains("Bulwark"));
        sim.send(shot(7));
        let mut hidden = memory.clone();
        for p in sim.battle().unwrap().unit(UnitId(10)).unwrap().cells() {
            hidden.visible.remove(&p);
        }
        assert!(!forecast(&sim, &hidden).contains("Bulwark"));
        let text = forecast(&sim, &memory);
        assert_eq!(text.matches("Bulwark defeated").count(), 1, "{text}");
        assert_eq!(sim.log().len(), 1);
        sim.send(shot(5));
        let loss = sim.state().collateral().values().sum::<u32>();
        assert_eq!(loss, sim::battle::BULWARK_VALUE);
        assert!(text.contains(&format!("property {loss}")), "{text}");
    }

    #[test]
    fn map_preview_marks_the_same_flood_as_the_command_and_preserves_fog() {
        let at = WATER_MAIN_AT;
        let from = GridPos { x: 11, y: 7, z: 0 };
        let battle = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, from, 10, 9).with_weapon(CARBINE),
            Unit::new(UnitId(2), Side::Enemy, GridPos { x: 10, y: 7, z: 0 }, 8, 1),
        ]);
        let mut sim = BattleSim::new(SimState::mission(prototype_map(), 1, battle, 0));
        let command = Command::ShootPart {
            unit: UnitId(1),
            at,
        };
        sim.send(command);
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let mut aim = ShotHover::default();
        let me = sim.battle().unwrap().unit(UnitId(1)).unwrap();
        let names = crate::results::prototype_faction_names();
        assert!(part(&mut aim, &sim, &memory, &names, me, at));
        let text = aim.text.as_deref().unwrap();
        for label in [
            "% hit",
            "water main",
            "flood · +2 scrutiny",
            "property 250",
            "Gunfire +0",
        ] {
            assert!(text.contains(label), "{text}");
        }
        assert_eq!(sim.log().len(), 1);
        let mut hidden = memory.clone();
        hidden.visible.remove(&at);
        assert!(!part(
            &mut ShotHover::default(),
            &sim,
            &hidden,
            &names,
            me,
            at
        ));
        let before = sim.state().grid().clone();
        sim.send(command);
        assert!(aim.overlay.risks.contains(&at));
        for &cell in &aim.overlay.risks {
            assert!(memory.visible.contains(&cell));
            assert_ne!(before.surface(cell), sim.state().grid().surface(cell));
        }
        assert!(
            sim.combat_log()
                .all()
                .last()
                .unwrap()
                .contains("water main ruptured")
        );
    }
}
