//! Callouts: a stamped word over the place where something changed state, gone in a moment
//! (docs/design/interface/tactical-ux.md, "Callouts"). They never carry a number. The combat
//! log holds the exact figures.
use super::{feedback::Before, hud::HudAssets, *};
use sim::equipment::Belt;
use sim::grid::{Flow, Latch};
use sim::{
    battle::raid::Custody,
    events::Event,
    grid::{EmbeddedSystem, Surface},
    soldiers::Down,
};
use std::collections::BTreeSet;

/// Seconds a stamp stays up. It fades over the last `FADE` of them.
const LIFE: f32 = 1.5;
const FADE: f32 = 0.45;
/// How far a stamp drifts up while it shows, and the step between two on one cell, in pixels.
const RISE: f32 = 12.;
const STEP: f32 = 23.;
/// Broken parts named one by one before a command counts as general wreckage.
const BREAKS_NAMED: usize = 3;
/// New fire or live water this close to the old is the same hazard spreading.
const SPREAD: u16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Plain,
    Help,
    Harm,
    Hazard,
    Witness,
}

impl Tone {
    fn ink(self) -> Color {
        match self {
            Tone::Plain => hud::WHITE,
            Tone::Help => hud::MINT,
            Tone::Harm => hud::CORAL,
            Tone::Hazard => hud::GOLD,
            Tone::Witness => Color::srgb(0.83, 0.68, 1.),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Callout {
    pub at: GridPos,
    pub word: &'static str,
    pub tone: Tone,
}

/// Where a stamp for an event belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Over {
    Unit(UnitId),
    Cell(GridPos),
}

/// A change of a unit's state outranks the smaller ones the same command caused, so a unit
/// that is hit, falls and dies gets one stamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Weight {
    Note,
    Fallen,
    Out,
    Gone,
}

/// The stamp for an event, or `None` for one the map already shows, such as a step. The match
/// names every event, so a new one does not compile until someone decides.
fn stamp(event: &Event) -> Option<(Over, &'static str, Tone, Weight)> {
    use Weight::*;
    Some(match *event {
        Event::Missed { target, .. } => (Over::Unit(target), "Miss", Tone::Plain, Note),
        Event::HaymakerMiss { unit } => (Over::Unit(unit), "Miss", Tone::Plain, Note),
        Event::TerrainMiss { at, .. } => (Over::Cell(at), "Miss", Tone::Plain, Note),
        Event::CivilianMissed { at, .. } => (Over::Cell(at), "Miss", Tone::Plain, Note),
        Event::HitCover(part) => (Over::Cell(part.at), "Hit cover", Tone::Plain, Note),
        Event::StrayPart(part) => (Over::Cell(part.at), "Stray", Tone::Plain, Note),
        Event::StrayUnit { at, .. } => (Over::Cell(at), "Stray", Tone::Harm, Note),
        Event::Hit {
            target, damage: 0, ..
        } => (Over::Unit(target), "Blocked", Tone::Plain, Note),
        Event::ArmourHit { unit, left: 0, .. } => {
            (Over::Unit(unit), "Armour gone", Tone::Harm, Note)
        }
        Event::ArmourHit { unit, .. } => (Over::Unit(unit), "Armour holds", Tone::Plain, Note),
        Event::Rail { at } => (Over::Cell(at), "Railing gone", Tone::Hazard, Note),
        Event::GasLeak { at } => (Over::Cell(at), "Gas leak", Tone::Hazard, Note),
        Event::Sprinkler { at } => (Over::Cell(at), "Foam", Tone::Help, Note),
        Event::Collapsed { to, .. } => (Over::Cell(to), "Collapsed", Tone::Hazard, Note),
        Event::Dug { at, through } => {
            let word = if through { "Dug through" } else { "Digging" };
            (Over::Cell(at), word, Tone::Hazard, Note)
        }
        Event::Slam { at, .. } => (Over::Cell(at), "Slammed", Tone::Harm, Note),
        Event::Displaced { from, to, .. } if from.z != to.z => {
            (Over::Cell(to), "Fell", Tone::Harm, Note)
        }
        Event::Sheltering { at, .. } => (Over::Cell(at), "Sheltering", Tone::Help, Note),
        Event::PressFollows { at, .. } => (Over::Cell(at), "Following", Tone::Plain, Note),
        Event::Vented { unit } => (Over::Unit(unit), "Steam", Tone::Hazard, Note),
        Event::Threw { at, .. } => (Over::Cell(at), "Steam", Tone::Hazard, Note),
        Event::Tossed { at, item, .. } => match item {
            Belt::FoamCanister => (Over::Cell(at), "Foam", Tone::Help, Note),
            Belt::FlashCanister => (Over::Cell(at), "Flash", Tone::Hazard, Note),
            Belt::GasCanister => (Over::Cell(at), "Gas", Tone::Hazard, Note),
            Belt::WaterCanister => (Over::Cell(at), "Water", Tone::Plain, Note),
            Belt::DaylightLamp => (Over::Cell(at), "Daylight", Tone::Help, Note),
            _ => (Over::Cell(at), "Decoy", Tone::Plain, Note),
        },
        Event::Dazzled { unit } => (Over::Unit(unit), "Dazzled", Tone::Harm, Note),
        Event::EarsRung { unit } => (Over::Unit(unit), "Ears ring", Tone::Harm, Note),
        Event::Hailed { unit, .. } => (Over::Unit(unit), "Calls out", Tone::Help, Note),
        Event::Reloaded { unit } => (Over::Unit(unit), "Reloaded", Tone::Help, Note),
        Event::Dosed { unit } => (Over::Unit(unit), "Tonic", Tone::Help, Note),
        Event::WoreOff { unit, .. } => (Over::Unit(unit), "Tonic wears off", Tone::Harm, Note),
        Event::Gagged { at, .. } => (Over::Cell(at), "Gagged", Tone::Plain, Note),
        // Whoever it puts out is stamped "Knocked out".
        Event::Darted { asleep: true, .. } => return None,
        Event::Darted { target, .. } => (Over::Unit(target), "No effect", Tone::Plain, Note),
        Event::Flew { to, .. } => (Over::Cell(to), "Drone", Tone::Help, Note),
        Event::ShotDrone { at, down: true, .. } => {
            (Over::Cell(at), "Drone shot down", Tone::Harm, Note)
        }
        Event::ShotDrone { at, .. } => (Over::Cell(at), "Miss", Tone::Plain, Note),
        Event::Chalked { at, .. } => (Over::Cell(at), "Warded", Tone::Help, Note),
        Event::Stunned { unit, .. } => (Over::Unit(unit), "Stun", Tone::Hazard, Note),
        Event::TurnedKey { unit, flow, .. } => match flow {
            Flow::Flood => (Over::Unit(unit), "Floods", Tone::Hazard, Note),
            Flow::Drain => (Over::Unit(unit), "Drains", Tone::Help, Note),
        },
        Event::Sealed { at, latch, .. } => match latch {
            Latch::Lock => (Over::Cell(at), "Locked", Tone::Help, Note),
            Latch::Unlock => (Over::Cell(at), "Unlocked", Tone::Help, Note),
        },
        Event::Projected { at, .. } => (Over::Cell(at), "Stand-in", Tone::Help, Note),
        Event::StruckStandIn { at, .. } => (Over::Cell(at), "Goes through", Tone::Help, Note),
        Event::PlayedLitany { unit } => (Over::Unit(unit), "Litany", Tone::Help, Note),
        Event::PlacedCharge { at, .. } => (Over::Cell(at), "Charge set", Tone::Hazard, Note),
        Event::ChargeWentOff { at } => (Over::Cell(at), "Charge", Tone::Hazard, Note),
        Event::Watching { unit } => (Over::Unit(unit), "On guard", Tone::Plain, Note),
        Event::Prone { unit } => (Over::Unit(unit), "Prone", Tone::Harm, Fallen),
        Event::KnockedDown { unit } => (Over::Unit(unit), "Down", Tone::Harm, Fallen),
        Event::KnockedOut { unit } => (Over::Unit(unit), "Knocked out", Tone::Harm, Out),
        Event::Bleeding { unit } => (Over::Unit(unit), "Bleeding out", Tone::Harm, Out),
        Event::Killed { unit } => (Over::Unit(unit), "Killed", Tone::Harm, Gone),
        Event::Scattered { unit, .. } => (Over::Unit(unit), "Scattered", Tone::Hazard, Gone),
        Event::Cut { at, .. } => (Over::Cell(at), "Cut through", Tone::Plain, Note),
        Event::Stands { unit } => (Over::Unit(unit), "Last stand", Tone::Harm, Note),
        Event::WalksOn { unit } => (Over::Unit(unit), "Still walking", Tone::Hazard, Gone),
        Event::WalkedOut { unit } => (Over::Unit(unit), "Walked out", Tone::Plain, Gone),
        Event::Sabotage {
            at, burst: false, ..
        } => (Over::Cell(at), "Breaking in", Tone::Hazard, Note),
        // The map says "Main burst".
        Event::Sabotage { .. } => return None,
        Event::TookHold { unit, .. } => (Over::Unit(unit), "Took hold", Tone::Harm, Note),
        Event::Freed { at } => (Over::Cell(at), "Freed", Tone::Help, Note),
        Event::LiftedGoods { unit, .. } => (Over::Unit(unit), "Has the crate", Tone::Plain, Note),
        Event::LeftGoods { at } => (Over::Cell(at), "Crate", Tone::Plain, Note),
        Event::ShippedGoods { unit } => (Over::Unit(unit), "Crate gone", Tone::Plain, Gone),
        Event::TakenAway { unit } => (Over::Unit(unit), "Taken away", Tone::Harm, Gone),
        Event::Drying { unit, remaining: 0 } => (Over::Unit(unit), "Dried out", Tone::Harm, Gone),
        Event::Stabilised { target, .. } => (Over::Unit(target), "Stabilised", Tone::Help, Out),
        Event::Revived { target, .. } => (Over::Unit(target), "Back up", Tone::Help, Out),
        Event::Healed { target, .. } => (Over::Unit(target), "Treated", Tone::Help, Note),
        Event::HealedCivilian { at, .. } => (Over::Cell(at), "Treated", Tone::Help, Note),
        Event::Restrained { target, .. } => (Over::Unit(target), "Restrained", Tone::Help, Out),
        Event::Woke { unit } => (Over::Unit(unit), "Awake", Tone::Help, Out),
        Event::Prize { custody, .. } => match custody {
            Custody::Taken { by, .. } => (Over::Unit(by), "Has it", Tone::Harm, Note),
            Custody::Dropped(at) => (Over::Cell(at), "Dropped", Tone::Plain, Note),
            // The log says the rest: nobody in particular took it back or got away.
            Custody::Kept(_) | Custody::Recovered | Custody::Lost => return None,
        },
        // The crowd's own change says who was hurt, and the grid's says what broke.
        Event::StrayCivilian { .. }
        | Event::CivilianKnockedOut { .. }
        | Event::CivilianRestrained { .. }
        | Event::WaterLive { .. }
        | Event::ShotPart(_) => return None,
        Event::Hit { .. }
        // The picture on the floor says it.
        | Event::DroppedGear { .. }
        | Event::Took { .. }
        | Event::RaiderLeft { .. }
        | Event::Displaced { .. }
        | Event::Moved { .. }
        | Event::Swapped { .. }
        | Event::Climbed { .. }
        | Event::Swooped { .. }
        | Event::Leapt { .. }
        | Event::Stood { .. }
        | Event::Knelt { .. }
        | Event::Rose { .. }
        | Event::Drying { .. }
        | Event::Reaction { .. }
        | Event::Operated { .. }
        | Event::Visitors(_) => return None,
    })
}

/// Everything a command changed that the squad can see. `events` are already the visible ones,
/// and `visible` is what the squad saw before the command.
pub(super) fn collect(
    before: &Before,
    state: &SimState,
    events: &[Event],
    visible: &BTreeSet<GridPos>,
) -> Vec<Callout> {
    let Some(battle) = state.battle() else {
        return vec![];
    };
    let seen = |p: GridPos| {
        visible.contains(&p) || crate::battle_input::squad_sees(state.grid(), battle, p)
    };
    let mut out = broken(&before.grid, state.grid(), &seen);
    out.extend(hazards(&before.grid, state.grid(), &seen));
    // A break is the bigger news on a cell that also took the shot.
    let wrecked: BTreeSet<GridPos> = out.iter().map(|c| c.at).collect();
    out.extend(unit_stamps(before, events, &seen).into_iter().filter(|c| {
        !wrecked.contains(&c.at) || !matches!(c.word, "Hit cover" | "Stray" | "Dug through")
    }));
    out.extend(people(before, battle, &seen));
    out
}

fn unit_stamps(before: &Before, events: &[Event], seen: &impl Fn(GridPos) -> bool) -> Vec<Callout> {
    let mut cells: BTreeMap<UnitId, GridPos> =
        before.units.iter().map(|u| (u.id(), u.pos())).collect();
    let squad = |id: UnitId| {
        before
            .units
            .iter()
            .any(|u| u.id() == id && u.side() == Side::Squad)
    };
    let mut out: Vec<(Callout, Option<UnitId>, Weight)> = Vec::new();
    for (i, event) in events.iter().enumerate() {
        match *event {
            Event::Moved { unit, to } => {
                cells.insert(unit, to);
            }
            Event::Reaction { target, at, .. } => {
                cells.insert(target, at);
            }
            // The stray or the cover it struck says it better.
            Event::Missed { .. } | Event::TerrainMiss { .. }
                if matches!(
                    events.get(i + 1),
                    Some(
                        Event::HitCover(_)
                            | Event::StrayPart(_)
                            | Event::StrayCivilian { .. }
                            | Event::StrayUnit { .. }
                    )
                ) =>
            {
                continue;
            }
            _ => {}
        }
        let Some((over, word, tone, weight)) = stamp(event) else {
            continue;
        };
        let (at, unit) = match over {
            Over::Cell(at) => (at, None),
            Over::Unit(id) => match cells.get(&id) {
                Some(&at) => (at, Some(id)),
                None => continue,
            },
        };
        // The sound of digging says where it is, whoever can see it.
        let heard = matches!(event, Event::Dug { .. });
        if !seen(at) && !heard && !unit.is_some_and(squad) {
            continue;
        }
        // One stamp speaks for a whole deck.
        let deck = |c: &Callout| c.word == word && near(c.at, at);
        if matches!(event, Event::Collapsed { .. }) && out.iter().any(|(c, ..)| deck(c)) {
            continue;
        }
        if let Some(id) = unit {
            if out.iter().any(|(_, u, w)| *u == Some(id) && *w > weight) {
                continue;
            }
            out.retain(|(_, u, w)| *u != Some(id) || *w > weight);
        }
        out.push((Callout { at, word, tone }, unit, weight));
    }
    out.into_iter().map(|(c, _, _)| c).collect()
}

/// Parts that turned to rubble. A blast speaks for whatever it flattened.
fn broken(old: &TileGrid, new: &TileGrid, seen: &impl Fn(GridPos) -> bool) -> Vec<Callout> {
    let mut systems = Vec::new();
    let mut plain = Vec::new();
    let mut blasts = 0;
    for (at, part) in old.iter() {
        let Some(part) = part.filter(|p| p.kind != PartKind::Rubble) else {
            continue;
        };
        if new.get(at).is_some_and(|p| p.kind != PartKind::Rubble) || !seen(at) {
            continue;
        }
        let (list, word) = match part.embedded.map(|e| e.system) {
            Some(EmbeddedSystem::GasLine | EmbeddedSystem::GasTank) => {
                blasts += 1;
                (&mut systems, if blasts == 1 { "Explodes" } else { "Chain" })
            }
            Some(EmbeddedSystem::WaterMain) => (&mut systems, "Main burst"),
            Some(EmbeddedSystem::WaterTank) => (&mut systems, "Tank burst"),
            Some(EmbeddedSystem::PowerConduit) => (&mut systems, "Conduit cut"),
            Some(EmbeddedSystem::OilLine | EmbeddedSystem::OilBarrel) => {
                (&mut systems, "Oil spill")
            }
            Some(EmbeddedSystem::Sprinkler) => (&mut systems, "Foam"),
            None if part.kind == PartKind::Wall => (&mut plain, "Breached"),
            None => (&mut plain, "Destroyed"),
        };
        list.push(Callout {
            at,
            word,
            tone: Tone::Hazard,
        });
    }
    if blasts == 0 {
        plain.truncate(BREAKS_NAMED);
        systems.extend(plain);
    }
    systems
}

/// A fire or live water that started somewhere new, one stamp for each.
fn hazards(old: &TileGrid, new: &TileGrid, seen: &impl Fn(GridPos) -> bool) -> Vec<Callout> {
    type Kind = fn(Surface) -> bool;
    let kinds: [(&str, Kind); 2] = [
        ("On fire", Surface::burns),
        ("Electrified", |s| {
            matches!(s, Surface::ElectrifiedWater { .. })
        }),
    ];
    let cells = |grid: &TileGrid, is: Kind| -> Vec<GridPos> {
        grid.iter()
            .map(|(p, _)| p)
            .filter(|p| grid.surface(*p).is_some_and(is))
            .collect()
    };
    kinds
        .into_iter()
        .filter_map(|(word, is)| {
            let at = outbreak(&cells(old, is), &cells(new, is), seen)?;
            Some(Callout {
                at,
                word,
                tone: Tone::Hazard,
            })
        })
        .collect()
}

fn near(p: GridPos, q: GridPos) -> bool {
    q.z == p.z && q.x.abs_diff(p.x).max(q.y.abs_diff(p.y)) <= SPREAD
}

/// The first cell in sight that is clear of the old hazard. One spreading from cell to cell is
/// not news.
fn outbreak(old: &[GridPos], new: &[GridPos], seen: &impl Fn(GridPos) -> bool) -> Option<GridPos> {
    new.iter()
        .copied()
        .find(|&p| !old.iter().any(|&q| near(p, q)) && seen(p))
}

/// One stamp per civilian: an injury first, then what they saw, then fear.
fn people(before: &Before, battle: &Battle, seen: &impl Fn(GridPos) -> bool) -> Vec<Callout> {
    let crowd = battle.crowd();
    let mut out = Vec::new();
    for old in &before.civilians {
        let find = |list: &[Civilian]| list.iter().find(|c| c.id() == old.id()).copied();
        let left = find(crowd.evacuated());
        let Some(now) = find(crowd.present())
            .or(left)
            .or_else(|| find(crowd.dead()))
        else {
            continue;
        };
        let turned = |state| now.movement() == state && old.movement() != state;
        let (word, tone) = match (old.down(), now.down()) {
            (_, None) if now.hp() == 0 => ("Killed", Tone::Harm),
            (None | Some(Down::Unconscious(_)), Some(Down::Bleeding(_))) => {
                ("Bleeding out", Tone::Harm)
            }
            (Some(Down::Bleeding(_)), Some(Down::Unconscious(_))) => ("Stabilised", Tone::Help),
            (None, Some(Down::Unconscious(_))) => ("Knocked out", Tone::Harm),
            (Some(Down::Unconscious(_)), Some(Down::Restrained)) => ("Restrained", Tone::Plain),
            (Some(_), None) => ("Awake", Tone::Help),
            (None, None) if now.hp() < old.hp() => ("Hurt", Tone::Harm),
            _ if now.awareness() == Awareness::Witness && old.awareness() != Awareness::Witness => {
                ("Witness", Tone::Witness)
            }
            _ if left.is_some() && now.movement() == Movement::Fleeing && now.down().is_none() => {
                ("Fled", Tone::Hazard)
            }
            _ if turned(Movement::Fleeing) => ("Panic", Tone::Hazard),
            _ => continue,
        };
        // Somebody who ran out of sight is not announced there.
        let at = now.pos();
        if seen(at) {
            out.push(Callout { at, word, tone });
        }
    }
    let press = |c: &&Civilian| c.role() == Role::Press;
    if !before.civilians.iter().any(|c| press(&c)) {
        let first = crowd.present().iter().filter(press).map(Civilian::pos);
        out.extend(first.into_iter().find(|p| seen(*p)).map(|at| Callout {
            at,
            word: "Press arrives",
            tone: Tone::Plain,
        }));
    }
    out
}

/// A stamp on screen.
#[derive(Component)]
pub(super) struct Stamp {
    callout: Callout,
    slot: usize,
    age: f32,
    generation: u64,
}

/// Bring out the stamps once the shot or blow that caused them has landed, then lift and fade
/// them. They sit under the HUD panels and take no clicks.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    mut commands: Commands,
    mut sim: ResMut<BattleSim>,
    playback: Res<CombatPlayback>,
    time: Res<Time>,
    assets: Res<HudAssets>,
    view: Option<Res<View>>,
    covered: Covered,
    cameras: Query<(&Camera, &Transform), With<Camera3d>>,
    mut stamps: Query<(
        Entity,
        &mut Stamp,
        &mut Node,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut inks: Query<&mut TextColor>,
) {
    let storey = sim.storey();
    let covered = covered.get();
    let mut taken = Vec::new();
    for (entity, mut stamp, mut node, mut back, mut edge, children) in &mut stamps {
        stamp.age += time.delta_secs();
        if stamp.age >= LIFE || stamp.generation != sim.generation || covered {
            commands.entity(entity).despawn();
            continue;
        }
        taken.push((stamp.callout.at, stamp.slot));
        let at = stamp.callout.at;
        let shown = view.as_ref().is_none_or(|v| v.0.shows(at.z));
        let place = cameras.single().ok().filter(|_| shown).and_then(|(c, t)| {
            c.world_to_viewport(
                &GlobalTransform::from(*t),
                storey.centre(at) + Vec3::Y * 1.05,
            )
            .ok()
        });
        node.display = if let Some(p) = place {
            node.left = px(p.x);
            node.top = px(p.y - 30. - RISE * stamp.age / LIFE - STEP * stamp.slot as f32);
            Display::Flex
        } else {
            Display::None
        };
        let alpha = ((LIFE - stamp.age) / FADE).clamp(0., 1.);
        let ink = stamp.callout.tone.ink().with_alpha(alpha);
        back.0 = hud::INK.with_alpha(0.88 * alpha);
        *edge = BorderColor::all(ink);
        for child in children {
            if let Ok(mut text) = inks.get_mut(*child) {
                text.0 = ink;
            }
        }
    }
    if sim.pending.callouts.is_empty()
        || !sim.pending.combat_cues.is_empty()
        || playback.awaiting_contact()
    {
        return;
    }
    for callout in std::mem::take(&mut sim.pending.callouts) {
        if covered {
            continue;
        }
        let slot = (0..)
            .find(|s| !taken.contains(&(callout.at, *s)))
            .unwrap_or_default();
        taken.push((callout.at, slot));
        commands
            .spawn((
                Name::new(format!("{} callout", callout.word)),
                Stamp {
                    callout,
                    slot,
                    age: 0.,
                    generation: sim.generation,
                },
                Node {
                    position_type: PositionType::Absolute,
                    display: Display::None,
                    padding: UiRect::axes(px(6), px(1)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50., 0.)),
                GlobalZIndex(-1),
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ))
            .with_children(|p| {
                p.spawn((
                    assets.label(callout.word.to_uppercase(), 13., Color::NONE, true),
                    TextLayout::no_wrap(),
                ));
            });
    }
}

/// Whether another screen is over the battle, so nothing should be drawn on the map.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Covered<'w> {
    paused: Option<Res<'w, BattlePaused>>,
    results: Option<Res<'w, crate::results::MissionResults>>,
    inquiry: Option<Res<'w, morning::Inquiry>>,
    menu: Option<Res<'w, Menu>>,
}

impl Covered<'_> {
    pub fn get(&self) -> bool {
        self.paused.is_some()
            || self.inquiry.is_some()
            || self.menu.as_ref().is_some_and(|m| m.overview().is_some())
            || self.results.as_ref().is_some_and(|r| r.0.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::battle::Unit;
    use sim::grid::{Embedded, MapPart, Material, TileGridBuilder};
    use sim::prototype_map::{DISTRICT_OWNER, prototype_mission};

    const EXIT: GridPos = GridPos { x: 9, y: 0, z: 0 };

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    fn part(kind: PartKind, system: Option<EmbeddedSystem>) -> MapPart {
        MapPart {
            kind,
            material: Material::Concrete,
            owner: None,
            value: 0,
            hp: 4,
            embedded: system.map(|system| Embedded {
                system,
                owner: None,
                value: 0,
            }),
        }
    }

    /// A 10 x 5 floor with an exit in the corner and `parts` standing on it.
    fn floor(parts: &[(GridPos, MapPart)]) -> TileGrid {
        let mut b = TileGridBuilder::new(10, 5, 1);
        for (x, y) in (0..5).flat_map(|y| (0..10).map(move |x| (x, y))) {
            b.place(at(x, y), part(PartKind::Floor, None));
        }
        for (p, part) in parts {
            b.place(*p, part.clone());
        }
        b.exit(EXIT);
        b.build()
    }

    fn game(grid: TileGrid, people: Vec<Civilian>) -> BattleSim {
        let units = vec![
            Unit::new(UnitId(1), Side::Squad, at(2, 2), 10, 9),
            Unit::new(UnitId(2), Side::Enemy, at(3, 2), 2, 5),
            Unit::new(UnitId(3), Side::Enemy, at(0, 4), 9, 1),
        ];
        BattleSim::new(SimState::mission(
            grid,
            3,
            Battle::with_civilians(units, people),
            0,
        ))
    }

    fn words(sim: &mut BattleSim) -> Vec<(&'static str, GridPos)> {
        std::mem::take(&mut sim.pending.callouts)
            .into_iter()
            .map(|c| (c.word, c.at))
            .collect()
    }

    #[test]
    fn a_change_of_state_gets_one_stamp_and_a_step_gets_none() {
        let mut sim = game(floor(&[]), vec![]);
        let (unit, target) = (UnitId(1), UnitId(2));
        sim.send(Command::Subdue { unit, target });
        assert_eq!(words(&mut sim), [("Knocked out", at(3, 2))]);
        sim.send(Command::Restrain { unit, target });
        assert_eq!(words(&mut sim), [("Restrained", at(3, 2))]);
        sim.send(Command::Move { unit, to: at(2, 1) });
        assert_eq!(sim.refusal(), None);
        assert_eq!(words(&mut sim), []);
    }

    /// A walkway of four tiles held up by one wall, with an enemy at its far end.
    fn walkway(lookout: bool) -> (BattleSim, GridPos) {
        let mut b = TileGridBuilder::new(10, 5, 2);
        for (x, y) in (0..5).flat_map(|y| (0..10).map(move |x| (x, y))) {
            b.place(at(x, y), part(PartKind::Floor, None));
        }
        let wall = at(4, 4);
        b.place(wall, part(PartKind::Wall, None));
        for x in 4..8 {
            b.place(GridPos { x, y: 4, z: 1 }, part(PartKind::Floor, None));
        }
        b.exit(EXIT);
        let mut units = vec![
            Unit::with_facing(
                UnitId(1),
                Side::Squad,
                at(4, 3),
                10,
                9,
                sim::fog::Facing::South,
            ),
            Unit::new(UnitId(2), Side::Enemy, GridPos { x: 7, y: 4, z: 1 }, 10, 5),
        ];
        // Someone on the walkway sees what it rests on.
        if lookout {
            let post = GridPos { x: 5, y: 4, z: 1 };
            units.push(Unit::new(UnitId(3), Side::Squad, post, 10, 10));
        }
        let state = SimState::mission(b.build(), 3, Battle::new(units), 0);
        (BattleSim::new(state), wall)
    }

    #[test]
    fn a_falling_deck_gets_one_line_and_one_stamp() {
        let (mut sim, wall) = walkway(false);
        sim.send(Command::AttackPart {
            unit: UnitId(1),
            at: wall,
        });
        assert_eq!(sim.refusal(), None);
        assert_eq!(sim.battle().unwrap().unit(UnitId(2)).unwrap().pos().z, 0);
        let stamps = words(&mut sim);
        let count = |word| stamps.iter().filter(|(w, _)| *w == word).count();
        // Tiles more than two apart get a stamp of their own.
        assert!((1..=2).contains(&count("Collapsed")), "{stamps:?}");
        let lines = sim.combat_log().all();
        let fallen: Vec<_> = lines.iter().filter(|l| l.contains("collapsed")).collect();
        assert_eq!(fallen, ["Floor collapsed · 4 tiles fell 1 level"]);
    }

    #[test]
    fn a_charge_on_a_walkway_warns_about_the_fall() {
        use super::super::targeting;
        use sim::fog::Facing;
        let (mut sim, wall) = walkway(true);
        let mut memory = crate::fog::FogMemory::default();
        let forecast = |sim: &BattleSim, memory: &crate::fog::FogMemory| {
            let mut text = String::new();
            let mut overlay = targeting::Overlay::default();
            targeting::charge(
                &mut overlay,
                sim,
                memory,
                wall,
                Some(sim::grid::CHARGE_BLAST),
                &mut text,
            );
            text
        };
        // Nothing is said about floors nobody has looked at.
        assert!(!forecast(&sim, &memory).contains("Collapses"));
        for facing in [Facing::East, Facing::West, Facing::North] {
            memory.refresh(&sim);
            let unit = UnitId(3);
            sim.send(Command::Turn { unit, facing });
            assert_eq!(sim.refusal(), None);
        }
        memory.refresh(&sim);
        let text = forecast(&sim, &memory);
        assert!(text.contains("Collapses · 4 tiles"), "{text}");
        assert!(text.contains("Falls → "), "{text}");
    }

    #[test]
    fn the_gravest_change_speaks_for_a_unit() {
        let sim = game(floor(&[]), vec![]);
        let before = Before::capture(sim.battle(), sim.state().grid(), Command::EndTurn);
        let unit = UnitId(2);
        let fall = [
            Event::KnockedDown { unit },
            Event::Killed { unit },
            Event::Prone { unit },
        ];
        let stamps = unit_stamps(&before, &fall, &|_| true);
        assert_eq!(
            stamps.iter().map(|c| c.word).collect::<Vec<_>>(),
            ["Killed"]
        );
        // The same fall out of sight says nothing.
        assert!(unit_stamps(&before, &fall, &|_| false).is_empty());
    }

    #[test]
    fn armour_gets_a_stamp_when_it_holds_or_is_worn_through() {
        let sim = game(floor(&[]), vec![]);
        let before = Before::capture(sim.battle(), sim.state().grid(), Command::EndTurn);
        let unit = UnitId(1);
        let word = |left| {
            let hit = [Event::ArmourHit {
                unit,
                soaked: 1,
                left,
            }];
            let stamps = unit_stamps(&before, &hit, &|_| true);
            stamps.first().map(|c| c.word)
        };
        assert_eq!(word(2), Some("Armour holds"));
        assert_eq!(word(0), Some("Armour gone"));
    }

    #[test]
    fn a_blast_speaks_for_the_wreckage_and_a_second_one_is_a_chain() {
        let tank = || part(PartKind::Prop, Some(EmbeddedSystem::GasTank));
        let stall = || part(PartKind::Prop, None);
        let old = floor(&[(at(4, 2), tank()), (at(5, 2), tank()), (at(3, 2), stall())]);
        let mut new = old.clone();
        new.damage_chain(at(4, 2), 99);
        let found = broken(&old, &new, &|_| true);
        let mut found: Vec<_> = found.iter().map(|c| c.word).collect();
        found.sort_unstable();
        assert_eq!(found, ["Chain", "Explodes"]);

        let old = floor(&[(at(4, 2), part(PartKind::Wall, None)), (at(6, 2), stall())]);
        let mut new = old.clone();
        new.damage_chain(at(4, 2), 99);
        new.damage_chain(at(6, 2), 99);
        let found = broken(&old, &new, &|p| p != at(6, 2));
        assert_eq!(
            found.iter().map(|c| c.word).collect::<Vec<_>>(),
            ["Breached"]
        );
    }

    #[test]
    fn a_new_fire_is_news_and_a_spreading_one_is_not() {
        let (fire, next, far) = (at(2, 2), at(3, 2), at(8, 2));
        let news = |old: &[GridPos], new: &[GridPos]| outbreak(old, new, &|_| true);
        assert_eq!(news(&[], &[fire]), Some(fire));
        assert_eq!(news(&[fire], &[fire, next]), None);
        assert_eq!(news(&[fire], &[fire, far]), Some(far));
        assert_eq!(outbreak(&[fire], &[fire, far], &|p| p != far), None);
    }

    #[test]
    fn a_frightened_bystander_panics_then_flees_the_map() {
        let who = CivilianId(7);
        let bystander = Civilian::new(who, at(6, 1), Affiliation::Public);
        let mut sim = game(floor(&[]), vec![bystander]);
        // Knocking someone out in plain view is violence (ADR 0025).
        sim.send(Command::Subdue {
            unit: UnitId(1),
            target: UnitId(2),
        });
        let mut seen = words(&mut sim);
        for _ in 0..12 {
            sim.send(Command::EndTurn);
            seen.extend(words(&mut sim));
        }
        let crowd: Vec<_> = seen
            .iter()
            .filter(|(w, _)| matches!(*w, "Panic" | "Fled"))
            .collect();
        assert_eq!(crowd, [&("Panic", at(6, 1)), &("Fled", EXIT)]);
        assert!(sim.combat_log().all().contains(&"C7 · fled".to_string()));
    }

    #[test]
    fn played_missions_stamp_only_what_the_squad_can_see_and_never_a_number() {
        let mut kinds = BTreeSet::new();
        for seed in 1..=3 {
            let mut sim = BattleSim::new(prototype_mission(DISTRICT_OWNER, 0, seed));
            for _ in 0..60 {
                let Some(battle) = sim.battle().filter(|b| b.outcome().is_none()) else {
                    break;
                };
                for command in plan_turn(sim.state().grid(), battle) {
                    let battle = sim.battle().unwrap();
                    let mut view = sim::fog::squad_view(sim.state().grid(), battle);
                    view.extend(
                        battle
                            .units()
                            .filter(|u| u.side() == Side::Squad)
                            .map(Unit::pos),
                    );
                    sim.send(command);
                    let now = sim.battle().unwrap();
                    view.extend(sim::fog::squad_view(sim.state().grid(), now));
                    for (word, at) in words(&mut sim) {
                        assert!(view.contains(&at), "{word} at {at:?} was out of sight");
                        assert!(!word.contains(|c: char| c.is_ascii_digit()), "{word}");
                        kinds.insert(word);
                    }
                }
            }
        }
        for word in ["Miss", "Killed", "Panic"] {
            assert!(kinds.contains(word), "nothing to check: {kinds:?}");
        }
    }

    /// Everyone on the map can hear a Borer, so its bites are marked even out of sight.
    #[test]
    fn digging_is_stamped_out_of_sight() {
        let sim = game(floor(&[]), vec![]);
        let before = Before::capture(sim.battle(), sim.state().grid(), Command::EndTurn);
        let heard = |through| {
            let events = [Event::Dug {
                at: at(8, 4),
                through,
            }];
            let stamps = unit_stamps(&before, &events, &|_| false);
            stamps.iter().map(|c| (c.word, c.at)).collect::<Vec<_>>()
        };
        assert_eq!(heard(false), [("Digging", at(8, 4))]);
        assert_eq!(heard(true), [("Dug through", at(8, 4))]);
    }
}
