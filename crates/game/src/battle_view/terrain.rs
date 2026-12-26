//! Actions on a deck edge pick the plane the agent stands on, even over air.
use super::icons::Icon;
use super::*;
use sim::grid::Device;

pub(super) fn label(d: Device) -> &'static str {
    use Device::*;
    match d {
        Door => "Open / close door",
        Locked => "Locked door · use keypad",
        Keypad(_) => "Toggle secure door",
        Shutoff(_) => "Toggle line · first outage +1 scrutiny",
        Hydrant => "Open hydrant",
        Hatch(_) => "Open / close service hatch",
        Bridge(_) => "Retract / extend walkway",
        Load(_) => "Release suspended load",
        Barrel => "Move barrel",
        Sprinkler(_) => "Set off the sprinkler · works once",
        Cart => "Move cart",
        Curtain => "Draw / open privacy curtain",
        Shelf(_) => "Slide shelving",
        Drain => "Drain connected spills",
        Address => "Direct nearby civilians to exits",
    }
}

use sim::ap::UNITS_PER_AP;
use sim::battle::goods::{LIFT_AP, Place};
use sim::battle::{ATTACK_AP, DIAGONAL_STEP_UNITS, SHOVE_AP, STRAIGHT_STEP_UNITS, Unit, rescue};
use sim::grid::Fixture;
use sim::ranged::ShotMode;
use sim::soldiers::Knack;

#[derive(Clone, PartialEq)]
pub(super) struct Choices {
    pub cursor: Option<Vec2>,
    pub selected: usize,
    pub chosen: bool,
    /// The order that waits for a second click, because its blast would hit civilians.
    pub asked: Option<usize>,
    pub at: GridPos,
    pub revision: (u64, u64),
    pub heading: String,
    pub owner: String,
    pub items: Vec<Item>,
}
#[derive(Clone, PartialEq)]
pub(super) struct Item {
    pub icon: Icon,
    pub name: &'static str,
    pub detail: String,
    pub enabled: bool,
    commands: Vec<Command>,
}

impl Choices {
    pub fn has_shots(&self) -> bool {
        self.items.iter().any(|item| item.mode().is_some())
    }
}

impl Item {
    fn title(&self) -> String {
        format!("{}  ·  {}", self.name, self.detail)
    }

    pub fn mode(&self) -> Option<ShotMode> {
        self.commands[0].unit_shot().map(|(_, _, mode)| mode)
    }

    /// How many civilians in sight its blast would reach.
    pub fn blast_crowd(&self, sim: &BattleSim, memory: &FogMemory) -> usize {
        targeting::blast_crowd(sim, memory, self.commands[0])
    }

    pub fn departure(&self, sim: &BattleSim) -> Option<Command> {
        let cmd = self.commands[0];
        (sim.battle()?.extraction_enabled()
            && matches!(
                cmd,
                Command::Extract { .. }
                    | Command::Secure { .. }
                    | Command::Abandon { .. }
                    | Command::Trial {
                        order: sim::battle::trial::TrialOrder::Extract,
                        ..
                    }
            ))
        .then_some(cmd)
    }

    pub fn issue(&self, sim: &mut BattleSim) {
        if self.enabled {
            issue_commands(sim, &self.commands);
        }
    }
    pub fn preview(
        &self,
        sim: &BattleSim,
        memory: &FogMemory,
        names: &FactionNames,
        aim: &mut ShotHover,
    ) {
        let Some(b) = sim.battle() else { return };
        let Some(actor) = squad_active(sim).and_then(|u| b.unit(u)) else {
            return;
        };
        let g = sim.state().grid();
        let cmd = self.commands[0];
        aim.revision = Some((sim.generation(), sim.version()));
        aim.text = Some(self.title());
        if let Some((_, id, mode)) = cmd.unit_shot()
            && let Some(target) = b.unit(id)
        {
            aim.mode = mode;
            targeting::target(aim, sim, memory, names, actor, target);
        } else {
            match cmd {
                Command::StabiliseCivilian { civilian, .. }
                    if b.crowd().get(civilian).is_some_and(|c| {
                        g.surface(c.pos()).is_some_and(sim::grid::Surface::burns)
                    }) =>
                {
                    aim.text = Some(format!(
                        "{} · Tile on fire · Move patient to prevent relapse",
                        self.title()
                    ));
                }
                Command::PullCivilian { unit, civilian } if self.enabled => {
                    if let Ok(to) = b.pull_destination(g, unit, civilian)
                        && memory.visible.contains(&to)
                    {
                        aim.landing = Some(to);
                    }
                    aim.text = Some(format!(
                        "{} · Step back and pull C{} onto your tile",
                        self.title(),
                        civilian.0
                    ));
                }
                Command::CarryAgent { target, .. } => {
                    let status = if b
                        .unit(target)
                        .is_some_and(|p| matches!(p.down(), Some(sim::soldiers::Down::Bleeding(_))))
                    {
                        "Bleeding continues"
                    } else {
                        "Set down to wake or extract together"
                    };
                    aim.text = Some(format!(
                        "{} · {}{} · {status}",
                        self.title(),
                        field_name(b, target),
                        if actor.grafted() {
                            ""
                        } else {
                            " · 2× movement"
                        }
                    ));
                }
                Command::CarryCivilian { civilian, .. } => {
                    let hint =
                        if b.crowd().get(civilian).is_some_and(|c| {
                            matches!(c.down(), Some(sim::soldiers::Down::Bleeding(_)))
                        }) {
                            "Bleeding continues"
                        } else {
                            "Set down to wake"
                        };
                    aim.text = Some(format!(
                        "{} · C{} · Double move cost · {hint}",
                        self.title(),
                        civilian.0
                    ));
                }
                Command::SetDownCivilian { to, .. } if self.enabled && to != actor.pos() => {
                    aim.landing = Some(to);
                    aim.text = Some(format!("{} · Patient stays on this tile", self.title()));
                }
                Command::Trial { order, .. } => {
                    aim.text = Some(crate::trial::warning(sim, actor, order));
                }
                Command::Watch { .. } => {
                    aim.overlay.inspect = true;
                    aim.overlay.watch = true;
                    aim.text = Some(format!("{} · ends turn", self.title()));
                }
                Command::Delay { .. } => {
                    aim.text = Some("Move to the back of this round’s queue".to_string())
                }
                Command::TerrainShot { at, .. } => {
                    targeting::part(aim, sim, memory, names, actor, at);
                }
                Command::AttackPart { at, .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::consequences(
                        &mut aim.overlay,
                        sim,
                        memory,
                        at,
                        actor.part_damage(),
                        0,
                        &mut text,
                    );
                    aim.text = Some(text);
                }
                Command::Throw { at, .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::steam(&mut aim.overlay, sim, memory, at, &mut text);
                    aim.landing = Some(at);
                    aim.text = Some(text);
                }
                Command::Toss { at, item, .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::toss(
                        &mut aim.overlay,
                        sim,
                        memory,
                        actor.id(),
                        at,
                        item,
                        &mut text,
                    );
                    aim.landing = Some(at);
                    aim.text = Some(text);
                }
                Command::Hail { .. } if self.enabled => {
                    let radius = sim::battle::HAIL_RADIUS;
                    let heeds = |c: &&sim::civilians::Civilian| {
                        memory.visible.contains(&c.pos())
                            && b.crowd().would_heed(c.id(), actor.pos(), radius)
                    };
                    let people = b.crowd().present().iter().filter(heeds).count();
                    aim.overlay.sound(actor.pos(), sim::civilians::Noise::Crash);
                    aim.text = Some(format!(
                        "{} · Sends everyone within {radius} tiles to an exit\nIn sight · {people} would go · Enemies hear it too",
                        self.title()
                    ));
                }
                Command::Reload { .. } if self.enabled => {
                    aim.text = Some(format!(
                        "{} · {} of {} shots left now · Used up",
                        self.title(),
                        actor.charge().unwrap_or_default(),
                        sim::ranged::CELL_SHOTS
                    ));
                }
                Command::Dose { .. } if self.enabled => {
                    let cost = sim::battle::DOSE_HP;
                    let warning = if actor.hp() <= cost {
                        "This will put the agent down"
                    } else {
                        "Armour does not help"
                    };
                    aim.text = Some(format!(
                        "{} · +{} AP now · −{cost} HP when this turn ends\n{warning}",
                        self.title(),
                        sim::battle::DOSE_AP
                    ));
                }
                Command::PlaceCharge { at, .. } | Command::PlaceHomeCharge { at, .. }
                    if self.enabled =>
                {
                    let mut text = self.title();
                    let blast = match cmd {
                        Command::PlaceCharge { .. } => sim::grid::CHARGE_BLAST,
                        _ => sim::grid::HOME_CHARGE_BLAST,
                    };
                    let shaped = actor.has_knack(Knack::Breacher);
                    if shaped {
                        aim.knacks.push(Knack::Breacher);
                    }
                    let blast = (!shaped).then_some(blast);
                    targeting::charge(&mut aim.overlay, sim, memory, at, blast, &mut text);
                    aim.text = Some(text);
                }
                Command::PlaceShaped { at, .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::charge(&mut aim.overlay, sim, memory, at, None, &mut text);
                    aim.text = Some(text);
                }
                Command::Cut { at, .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::cut(&mut aim.overlay, sim, memory, at, &mut text);
                    aim.text = Some(text);
                }
                Command::Leap { to, .. } if self.enabled => {
                    aim.landing = Some(to);
                    aim.overlay.sound(actor.pos(), sim::civilians::Noise::Crash);
                    let left = actor.pack_uses().saturating_sub(1);
                    let leaps = if left == 1 { "leap" } else { "leaps" };
                    aim.text = Some(format!(
                        "{} · {left} {leaps} left after this\nEnemies on guard can shoot as you land · Take-off is loud",
                        self.title()
                    ));
                }
                Command::Gag { civilian, .. } if self.enabled => {
                    aim.text = Some(format!(
                        "{} · C{} will not count as a witness\nThe order is spent for good",
                        self.title(),
                        civilian.0
                    ));
                }
                Command::Fly { to, .. } if self.enabled => {
                    aim.landing = Some(to);
                    aim.text = Some(format!(
                        "{} · Shows the squad all it can see from there\nUntil this agent’s next turn · Gunmen can shoot it down",
                        self.title()
                    ));
                }
                Command::Chalk { at, .. } if self.enabled => {
                    aim.overlay.risks.insert(at);
                    aim.text = Some(format!(
                        "{} · No horror walks through for {} rounds\nPeople still can · +{} spread in this district",
                        self.title(),
                        sim::battle::CHALK_ROUNDS,
                        sim::battle::CHALK_SPREAD
                    ));
                }
                Command::Stun { .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::stun(&mut aim.overlay, sim, memory, actor, &mut text);
                    aim.text = Some(text);
                }
                Command::TurnKey { flow, .. } if self.enabled => {
                    let mut text = self.title();
                    let from = actor.pos();
                    targeting::turn_key(&mut aim.overlay, sim, memory, from, flow, &mut text);
                    aim.text = Some(text);
                }
                Command::PlaceKeystone { at, storey, .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::keystone(&mut aim.overlay, sim, memory, at, storey, &mut text);
                    aim.text = Some(text);
                }
                Command::Seal { at, .. } if self.enabled => {
                    if g.latch(at) == Some(sim::grid::Latch::Unlock) {
                        aim.overlay.opens.insert(at);
                        aim.text = Some(format!("{} · Opens it from here", self.title()));
                    } else {
                        aim.overlay.closes.insert(at);
                        aim.text = Some(format!(
                            "{} · Shuts and holds until somebody breaks it\nFor everyone, your squad too",
                            self.title()
                        ));
                    }
                }
                Command::Project { at, .. } if self.enabled => {
                    aim.landing = Some(at);
                    aim.text = Some(format!(
                        "{} · People who see it take it for this agent\nUntil this agent’s next turn · Horrors are not fooled",
                        self.title()
                    ));
                }
                Command::PlayLitany { .. } if self.enabled => {
                    let mut text = self.title();
                    targeting::litany(&mut aim.overlay, sim, memory, actor.pos(), &mut text);
                    aim.text = Some(text);
                }
                Command::Stim { target, .. } => {
                    aim.text = Some(format!(
                        "{} · {} · up at once at {} HP\nUsed up · Still needs days to recover",
                        self.title(),
                        field_name(b, target),
                        sim::battle::STIM_HP
                    ));
                }
                Command::Heal { target, .. } => {
                    let patient = b.unit(target);
                    let (hp, full) = patient.map_or((0, 0), |u| (u.hp(), u.full_hp()));
                    let who = field_name(b, target);
                    aim.text = Some(treatment(actor, &self.title(), &who, hp, full));
                }
                Command::HealCivilian { civilian, .. } => {
                    let hp = b.crowd().get(civilian).map_or(0, |c| c.hp());
                    let who = format!("C{}", civilian.0);
                    let text =
                        treatment(actor, &self.title(), &who, hp, sim::civilians::CIVILIAN_HP);
                    aim.text = Some(format!("{text}\nThe injury still counts at the debrief"));
                }
                Command::Take { at, item, .. } => {
                    aim.text = Some(taking(b, actor, at, item, &self.title()));
                }
                Command::Interact { at, .. } => {
                    if self.enabled {
                        inspection::fixture(g, memory, at, aim);
                    }
                }
                Command::Move { .. } => {
                    if let Some(Command::Move { to, .. }) = self.commands.last() {
                        targeting::WalkCache::default().preview(aim, sim, memory, *to, false);
                    }
                }
                Command::Attack { target, .. } => {
                    if let Some(t) = b.unit(target) {
                        let (from, at) = actor.contact(g, t).unwrap_or((actor.pos(), t.pos()));
                        let chance = t.melee_chance(from, at);
                        let mut text = if t.is_shell() {
                            format!("{} · {}", self.title(), super::SHELL_NOTE)
                        } else if t.plated_from(from) {
                            format!("{} · Front plate · 0 damage", self.title())
                        } else {
                            let gaps = actor.finds_gaps() && t.armour() > 0;
                            let harm = if gaps && t.down().is_none() {
                                aim.knacks.push(Knack::Knifework);
                                format!("{} damage · Knifework · past armour", actor.melee_damage())
                            } else {
                                targeting::loss(t, actor.melee_damage(), "")
                            };
                            format!("{} · {chance}% hit · {harm}", self.title())
                        };
                        if let Some(risk) =
                            targeting::fling_risk(&mut aim.overlay, g, b, memory, actor, t)
                        {
                            text.push('\n');
                            text.push_str(&risk);
                        }
                        aim.text = Some(text);
                    }
                }
                Command::Subdue { target, .. } => {
                    if let Some(t) = b.unit(target) {
                        let (from, at) = actor.contact(g, t).unwrap_or((actor.pos(), t.pos()));
                        let effect = if b.takedown(g, actor.id(), target) {
                            aim.knacks.push(Knack::QuietHands);
                            format!(
                                "{}% hit · Quiet hands · unconscious for {} turns",
                                t.melee_chance(from, at),
                                sim::soldiers::WAKE_TURNS
                            )
                        } else if t.plated_from(from) {
                            "Front plate · 0 damage".into()
                        } else if t.hp() <= t.past_armour(sim::battle::SUBDUE_DAMAGE) {
                            format!(
                                "{}% hit · unconscious for {} turns",
                                t.melee_chance(from, at),
                                sim::soldiers::WAKE_TURNS
                            )
                        } else {
                            format!(
                                "{}% hit · {}",
                                t.melee_chance(from, at),
                                targeting::loss(t, sim::battle::SUBDUE_DAMAGE, ", never kills")
                            )
                        };
                        aim.text = Some(format!("{} · {effect}", self.title()));
                    }
                }
                Command::SubdueCivilian { .. } => {
                    // Harm is charged once a person, so ask the rules what this blow adds.
                    let mut after = sim.state().clone();
                    let _ = sim::events::apply_with_events_decided(
                        &mut after,
                        &SimCommand::Battle(cmd),
                        true,
                    );
                    let added = after
                        .event_scrutiny()
                        .saturating_sub(sim.state().event_scrutiny());
                    aim.text = Some(format!(
                        "{} · {}% hit · unconscious for {} turns\nCivilian · deliberate harm · +{added} scrutiny",
                        self.title(),
                        sim::battle::BASE_HIT_CHANCE,
                        sim::soldiers::WAKE_TURNS
                    ));
                }
                Command::RestrainCivilian { .. } => {
                    aim.text = Some(format!(
                        "{} · Stays down · Released when the mission ends",
                        self.title()
                    ));
                }
                Command::Restrain { .. } => {
                    aim.text = Some(format!("{} · Stays down · Taken alive", self.title()));
                }
                _ => {
                    forecast(sim, memory, aim, cmd, &self.title());
                }
            }
        }
        if self.enabled {
            let armed = matches!(
                cmd,
                Command::SidearmShot { .. } | Command::Attack { .. } | Command::Subdue { .. }
            );
            if armed && b.carrying(actor.id()) {
                aim.knacks.push(Knack::Bearer);
            }
            match cmd {
                Command::Shove { at, .. } | Command::Judo { at, .. }
                    if actor.has_knack(Knack::Bouncer)
                        && b.occupant(at).is_some_and(|u| u.side() == Side::Enemy) =>
                {
                    aim.knacks.push(Knack::Bouncer);
                }
                cmd if streetcraft::source(cmd).is_some() => {
                    aim.knacks.extend(streetcraft::source(cmd));
                    if let Some(note) = streetcraft::note(b, cmd) {
                        aim.text = Some(format!("{}\n{note}", self.title()));
                    }
                    if let Command::Climb { to, .. } = cmd {
                        aim.landing = Some(to);
                    }
                }
                Command::Watch { .. } if actor.has_knack(Knack::Sentinel) => {
                    aim.knacks.push(Knack::Sentinel);
                    aim.text = Some(format!(
                        "{} · Sentinel · two reactions · ends turn",
                        self.title()
                    ));
                }
                Command::Stabilise { target, .. } if b.medic_revives(actor.id(), target) => {
                    aim.knacks.push(Knack::Medic);
                    aim.text = Some(format!(
                        "{} · Medic · revive at {} HP",
                        self.title(),
                        sim::soldiers::WAKE_HP
                    ));
                }
                Command::Evacuate { unit, civilian } => {
                    let count = 1 + b.usher_group(g, unit, civilian).len();
                    if count > 1 {
                        aim.knacks.push(Knack::Usher);
                        aim.text = Some(format!("{} · Usher · {count} civilians", self.title()));
                    }
                }
                _ => {}
            }
        }
        if !self.enabled
            && self.mode().is_none()
            && let Err(e) = b.check(g, cmd)
        {
            aim.text = Some(format!(
                "{}\n{}",
                self.title(),
                match (cmd, e) {
                    // A teammate may see the tile when the thrower does not.
                    (Command::Throw { .. } | Command::Toss { .. }, BattleError::Blocked) => {
                        "This agent cannot see that tile from here."
                    }
                    (Command::Chalk { .. }, BattleError::Unavailable) => {
                        "This doorway has just been marked."
                    }
                    (Command::Seal { .. }, BattleError::Blocked) => {
                        "This agent cannot see that door from here."
                    }
                    (Command::Project { .. }, BattleError::Blocked) => {
                        "This agent cannot see that tile from here."
                    }
                    (Command::Fly { .. }, BattleError::Unavailable) => {
                        "The drone is already there."
                    }
                    (
                        Command::TurnKey {
                            flow: sim::grid::Flow::Flood,
                            ..
                        },
                        BattleError::Unavailable,
                    ) if g.mains_off() => "The water is shut off in this district.",
                    (Command::TurnKey { .. }, BattleError::Unavailable) => {
                        "It would change nothing here."
                    }
                    (Command::Reload { .. }, BattleError::Unavailable) => "The cell is still full.",
                    (Command::Dose { .. }, BattleError::Unavailable) => {
                        "One is already at work, or there is no room for more AP."
                    }
                    _ => explain(StepError::Battle(e)),
                }
            ));
        }
    }
}

/// What a treatment does, and how many are left after it.
fn treatment(actor: &Unit, title: &str, who: &str, hp: u16, full: u16) -> String {
    let after = full.min(hp + sim::battle::HEAL_HP);
    let left = actor.pack_uses().saturating_sub(1);
    let uses = if left == 1 { "use" } else { "uses" };
    format!("{title} · {who} · {hp} HP → {after} HP\n{left} {uses} left after this")
}

/// What an agent would gain and leave behind.
fn taking(
    b: &Battle,
    actor: &Unit,
    at: GridPos,
    item: sim::equipment::Item,
    title: &str,
) -> String {
    use crate::symbols::item_name;
    use sim::equipment::{Belt, Item as Gear};
    let mut text = title.to_owned();
    let Some(kit) = actor.loadout() else {
        return text;
    };
    let old = match item {
        Gear::Belt(pouch, _) if actor.belt_slot(pouch) == Belt::None => None,
        _ => Some(kit.item(item.slot())).filter(|old| !old.is_empty()),
    };
    if let Some(old) = old {
        // A standard helmet is not worth a mark on the floor.
        if old.is_dropped() {
            text.push_str(&format!("\nLeaves {} here", item_name(old).to_lowercase()));
        }
        for line in crate::city::gear_difference(old, item) {
            text.push_str(&format!("\n{line}"));
        }
    }
    if item == Gear::Main(sim::equipment::MainWeapon::HeavyGun) {
        let second = actor.belt_slot(sim::equipment::Pouch::Second);
        if second != Belt::None {
            text.push_str(&format!(
                "\nIt fills Belt 2, so the {} stays here too",
                crate::symbols::belt_name(second).to_lowercase()
            ));
        }
    }
    if let Gear::Armour(_) = item {
        let points = b.dropped().iter().filter(|d| d.at == at && d.item == item);
        text.push_str(&format!(
            "\nIt can still stop {}. Yours can stop {}",
            points.map(|d| d.points).max().unwrap_or_default(),
            actor.armour()
        ));
    }
    if let Gear::Main(main) = item
        && main.weapon().shots().is_some()
        && !(main.weapon().electric && actor.briefing().has(sim::projects::Project::HeatCell))
    {
        let shots = b.dropped().iter().filter(|d| d.at == at && d.item == item);
        text.push_str(&format!(
            "\nShots left in it {}",
            shots.map(|d| d.points).max().unwrap_or_default()
        ));
    }
    if item == Gear::Backpack(sim::equipment::Backpack::MedicalPack) {
        let uses = b.dropped().iter().filter(|d| d.at == at && d.item == item);
        text.push_str(&format!(
            "\nUses left in it {}",
            uses.map(|d| d.points).max().unwrap_or_default()
        ));
    }
    text.push_str("\nComes home with this agent, or if the squad holds the field");
    text
}

pub(super) fn ap(units: u16) -> String {
    format!("{} AP", f32::from(units) / f32::from(UNITS_PER_AP))
}

// Never inspect the far end of a hidden link, even just to choose a glyph.
fn fixture_action(
    g: &TileGrid,
    memory: &FogMemory,
    at: GridPos,
    fixture: Fixture,
) -> (Icon, &'static str) {
    let hidden = inspection::hidden_link(g, memory, at);
    let icon = match fixture {
        Fixture::Door => Icon::OpenShutter,
        Fixture::Console { .. } => Icon::UseConsole,
        Fixture::Lift => Icon::RideLift,
        Fixture::Vent => Icon::PurgeSteam,
        Fixture::Device(device) => match device {
            Device::Door => {
                return if g.walk_door(at) {
                    (Icon::OpenDoor, "Open door")
                } else {
                    (Icon::CloseDoor, "Close door")
                };
            }
            Device::Curtain => {
                return if g.screened(at) {
                    (Icon::OpenCurtain, "Open curtain")
                } else {
                    (Icon::DrawCurtain, "Draw curtain")
                };
            }
            Device::Bridge(_) if hidden => Icon::ToggleBridge,
            Device::Bridge(q) => {
                return if g.folded(q) {
                    (Icon::ExtendBridge, "Extend bridge")
                } else {
                    (Icon::RetractBridge, "Retract bridge")
                };
            }
            Device::Hatch(_) if hidden => Icon::ToggleHatch,
            Device::Hatch(q) => {
                return if g.folded(q) {
                    (Icon::CloseHatch, "Close hatch")
                } else {
                    (Icon::OpenHatch, "Open hatch")
                };
            }
            Device::Shutoff(_) if hidden => Icon::ToggleLine,
            Device::Shutoff(q) => {
                return if g.switched(q) {
                    (Icon::RestoreLine, "Restore line")
                } else {
                    (Icon::IsolateLine, "Isolate line")
                };
            }
            Device::Keypad(_) | Device::Locked => Icon::UseKeypad,
            Device::Hydrant | Device::Sprinkler(_) => Icon::OpenHydrant,
            Device::Load(_) => Icon::ReleaseLoad,
            Device::Barrel | Device::Cart => Icon::Shove,
            Device::Shelf(_) => Icon::SlideShelves,
            Device::Drain => Icon::DrainSpills,
            Device::Address => Icon::DirectCivilians,
        },
    };
    (icon, fixture_label(fixture))
}

fn item(sim: &BattleSim, memory: &FogMemory, actor: &Unit, cmd: Command) -> Item {
    let g = sim.state().grid();
    let b = sim.battle().unwrap();
    let attack = u16::from(ATTACK_AP) * UNITS_PER_AP;
    let shot = |mode: ShotMode| actor.gun(mode).map_or(0, |w| mode.cost_for(w, actor));
    let (icon, name, cost) = match cmd {
        Command::Talent {
            unit,
            knack,
            at,
            choice,
        } => {
            let name = if knack == Knack::Wrestler && choice == 1 {
                "Release hold"
            } else if knack == Knack::IOweYou && b.assisting(unit, UnitId(choice.into())) {
                "Cancel aid"
            } else {
                knack.name()
            };
            let cost = match knack {
                Knack::Doorman
                | Knack::IOweYou
                | Knack::OldRoutine
                | Knack::Matador
                | Knack::Slipstream
                | Knack::FollowThrough
                | Knack::Sidestep
                | Knack::FiremansLift
                | Knack::LastOneOut => 0,
                Knack::Wrestler if choice == 1 => 0,
                Knack::FurnitureMover | Knack::Wrestler => SHOVE_AP * UNITS_PER_AP,
                Knack::Leapfrog => b
                    .unit(UnitId(choice.into()))
                    .and_then(|ally| {
                        Some(
                            b.movement_cost(g, unit, actor.pos(), ally.pos())?
                                + b.movement_cost(g, unit, ally.pos(), at)?
                                + b.rise_units(unit),
                        )
                    })
                    .unwrap_or_default(),
                _ => UNITS_PER_AP,
            };
            (Icon::Confirm, name, cost)
        }
        Command::Passage { order, .. } => {
            use sim::battle::taps::{ACTION_AP, Order};
            let (icon, title) = match order {
                Order::Follow => (Icon::ToPanorama, "Follow signal"),
                Order::Copy => (Icon::CollectRegister, "Secure ledger"),
                Order::Hold => (Icon::Confirm, "Hold lift"),
            };
            (icon, title, ACTION_AP * UNITS_PER_AP)
        }
        Command::Trial { order, .. } => (
            match order {
                sim::battle::trial::TrialOrder::Collect => Icon::CollectRegister,
                sim::battle::trial::TrialOrder::Return => Icon::ToAmarant,
                sim::battle::trial::TrialOrder::Transmit
                | sim::battle::trial::TrialOrder::SendList => Icon::ToPanorama,
                sim::battle::trial::TrialOrder::Extract => Icon::ExtractAgent,
            },
            crate::trial::label(b.trial().map(|t| t.kind()), order),
            order.ap_units(),
        ),
        Command::PullCivilian { unit, civilian } => {
            if b.pull_step(unit, civilian)
                .is_some_and(|to| g.in_bounds(to) && !memory.visible.contains(&to))
            {
                return Item {
                    icon: Icon::PullBack,
                    name: "Pull back",
                    detail: "Unseen step".into(),
                    enabled: true,
                    commands: vec![cmd],
                };
            }
            let step = b
                .pull_destination(g, unit, civilian)
                .ok()
                .and_then(|to| b.movement_cost(g, unit, actor.pos(), to))
                .unwrap_or(STRAIGHT_STEP_UNITS);
            (
                Icon::PullBack,
                "Pull back",
                step + rescue::PULL_EXTRA_AP * UNITS_PER_AP,
            )
        }
        Command::Extract { .. } => (Icon::ExtractAgent, "Extract agent", 0),
        Command::Secure { .. } => (Icon::Confirm, "Recover field and finish", 0),
        Command::Abandon { .. } => (Icon::ExtractAgent, "Abandon operation", 0),
        Command::CarryAgent { .. } => (
            Icon::PickUp,
            "Carry agent",
            rescue::PICK_UP_AP * UNITS_PER_AP,
        ),
        Command::CarryCivilian { .. } => {
            (Icon::PickUp, "Pick up", rescue::PICK_UP_AP * UNITS_PER_AP)
        }
        Command::LiftGoods { .. } => (Icon::PickUp, "Take crate", LIFT_AP * UNITS_PER_AP),
        Command::LowerGoods { .. } => (Icon::SetDown, "Set crate down", LIFT_AP * UNITS_PER_AP),
        Command::SetDownCivilian { to, .. } if to == actor.pos() => {
            (Icon::EvacuatePatient, "Evacuate patient", 0)
        }
        Command::SetDownAgent { .. } | Command::SetDownCivilian { .. } => (
            Icon::SetDown,
            "Set down",
            rescue::SET_DOWN_AP * UNITS_PER_AP,
        ),
        Command::Shove { .. } => (Icon::Shove, "Shove", SHOVE_AP * UNITS_PER_AP),
        Command::Judo { .. } => (Icon::Shove, "Judo shove", SHOVE_AP * UNITS_PER_AP),
        Command::Swap { .. } => (
            Icon::PullBack,
            "Swap places",
            sim::battle::SWAP_AP * UNITS_PER_AP,
        ),
        Command::Climb { .. } => (
            Icon::Stairs,
            "Climb up",
            sim::battle::CLIMB_AP * UNITS_PER_AP,
        ),
        Command::Shelter { .. } => (
            Icon::DirectCivilians,
            "Send into shelter",
            sim::battle::SHELTER_AP * UNITS_PER_AP,
        ),
        Command::LeadPress { .. } => (
            Icon::Evacuate,
            "Lead the press",
            sim::battle::BRIEF_PRESS_AP * UNITS_PER_AP,
        ),
        Command::DelayAfter { .. } => (Icon::DelayTurn, "Act after", 0),
        Command::BreakRail { .. } => (Icon::BreakRail, "Break rail", attack),
        Command::ShootRail { .. } => (Icon::ShootRail, "Shoot rail", shot(ShotMode::Standard)),
        Command::Drop { to, .. } => (
            Icon::Drop,
            "Drop",
            if actor.pos().x != to.x && actor.pos().y != to.y {
                DIAGONAL_STEP_UNITS
            } else {
                STRAIGHT_STEP_UNITS
            },
        ),
        Command::Interact { at, .. } => {
            let fixture = g.fixture(at).unwrap();
            let (icon, name) = fixture_action(g, memory, at, fixture);
            (icon, name, b.interaction_cost(actor.id(), fixture))
        }
        Command::Throw { .. } => (
            Icon::ThrowCanister,
            "Throw steam canister",
            sim::battle::THROW_AP * UNITS_PER_AP,
        ),
        Command::Toss { item, .. } => (
            Icon::ThrowCanister,
            match item {
                sim::equipment::Belt::FoamCanister => "Throw foam canister",
                sim::equipment::Belt::FlashCanister => "Throw flash canister",
                sim::equipment::Belt::GasCanister => "Throw gas canister",
                sim::equipment::Belt::WaterCanister => "Throw water canister",
                sim::equipment::Belt::DaylightLamp => "Throw daylight lamp",
                _ => "Throw decoy speaker",
            },
            sim::battle::THROW_AP * UNITS_PER_AP,
        ),
        Command::Hail { .. } => (
            Icon::DirectCivilians,
            "Use loudhailer",
            sim::battle::HAIL_AP * UNITS_PER_AP,
        ),
        Command::Reload { .. } => (
            Icon::Reload,
            "Put in spare cell",
            sim::battle::RELOAD_AP * UNITS_PER_AP,
        ),
        Command::Dose { .. } => (Icon::Tonic, "Take tonic", 0),
        Command::PlaceCharge { .. } => (
            Icon::PlaceCharge,
            "Place breaching charge",
            sim::battle::PLACE_AP * UNITS_PER_AP,
        ),
        Command::PlaceShaped { .. } => (
            Icon::PlaceCharge,
            "Place shaped charge",
            sim::battle::PLACE_AP * UNITS_PER_AP,
        ),
        Command::PlaceHomeCharge { .. } => (
            Icon::PlaceCharge,
            "Place home-made charge",
            sim::battle::PLACE_AP * UNITS_PER_AP,
        ),
        Command::Cut { .. } => (Icon::Cut, "Cut through", sim::battle::CUT_AP * UNITS_PER_AP),
        Command::Leap { to, .. } => (
            Icon::Leap,
            match to.z.cmp(&actor.pos().z) {
                std::cmp::Ordering::Greater => "Leap up here",
                std::cmp::Ordering::Equal => "Leap here",
                std::cmp::Ordering::Less => "Leap down here",
            },
            sim::battle::LEAP_AP * UNITS_PER_AP,
        ),
        Command::Gag { .. } => (
            Icon::GagOrder,
            "Serve gag order",
            sim::battle::GAG_AP * UNITS_PER_AP,
        ),
        Command::Fly { .. } => (
            Icon::FlyDrone,
            "Send drone here",
            sim::battle::FLY_AP * UNITS_PER_AP,
        ),
        Command::Chalk { .. } => (
            Icon::ChalkDoor,
            "Ward doorway",
            sim::battle::CHALK_AP * UNITS_PER_AP,
        ),
        Command::Stun { .. } => (
            Icon::Stun,
            "Set off crowd stunner",
            sim::battle::STUN_AP * UNITS_PER_AP,
        ),
        Command::TurnKey { flow, .. } => (
            Icon::TurnKey,
            match flow {
                sim::grid::Flow::Flood => "Flood this area",
                sim::grid::Flow::Drain => "Drain this area",
            },
            sim::battle::KEY_AP * UNITS_PER_AP,
        ),
        Command::Seal { at, .. } => (
            Icon::Seal,
            match (g.latch(at), g.device(at)) {
                (Some(sim::grid::Latch::Unlock), Some(_)) => "Unlock door",
                (Some(sim::grid::Latch::Unlock), None) => "Unlock shutter",
                (_, Some(_)) => "Lock door",
                (_, None) => "Lock shutter",
            },
            sim::battle::SEAL_AP * UNITS_PER_AP,
        ),
        Command::Project { .. } => (
            Icon::Project,
            "Project stand-in here",
            sim::battle::PROJECT_AP * UNITS_PER_AP,
        ),
        Command::PlayLitany { .. } => (
            Icon::Litany,
            "Play the litany",
            sim::battle::LITANY_AP * UNITS_PER_AP,
        ),
        Command::PlaceKeystone { storey, .. } => (
            Icon::PlaceCharge,
            match storey {
                sim::grid::Storey::Above => "Drop the floor above",
                sim::grid::Storey::Below => "Drop this floor",
            },
            sim::battle::PLACE_AP * UNITS_PER_AP,
        ),
        Command::Stim { .. } => (
            Icon::Stabilise,
            "Field stim",
            sim::battle::STIM_AP * UNITS_PER_AP,
        ),
        Command::Heal { .. } | Command::HealCivilian { .. } => (
            Icon::Stabilise,
            "Medical pack",
            sim::battle::HEAL_AP * UNITS_PER_AP,
        ),
        Command::Take { .. } => (Icon::PickUp, "Take", sim::battle::TAKE_AP * UNITS_PER_AP),
        Command::Watch { .. } => (Icon::Guard, "Guard", shot(ShotMode::Standard)),
        Command::Delay { .. } => (Icon::DelayTurn, "Delay turn", 0),
        Command::AttackPart { at, .. } if g.device(at).is_some() => {
            (Icon::StrikeFixture, "Strike fixture", attack)
        }
        Command::AttackPart { .. } => (Icon::StrikeCover, "Strike cover", attack),
        Command::TerrainShot { .. } => (Icon::ShootPart, "Shoot part", shot(ShotMode::Standard)),
        Command::Attack { .. } => {
            use sim::equipment::Secondary;
            let name = match actor.loadout().map(|l| l.secondary) {
                None => "Melee",
                Some(Secondary::Knife) => "Knife",
                Some(Secondary::Hammer) => "Hammer",
                Some(_) => "Unarmed strike",
            };
            (Icon::Melee, name, attack)
        }
        Command::Subdue { .. } | Command::SubdueCivilian { .. } => (
            Icon::Subdue,
            "Subdue",
            sim::battle::SUBDUE_AP * UNITS_PER_AP,
        ),
        Command::Restrain { .. } | Command::RestrainCivilian { .. } => (
            Icon::Restrain,
            "Restrain",
            sim::soldiers::RESTRAIN_AP * UNITS_PER_AP,
        ),
        Command::Evacuate { .. } => (
            Icon::Evacuate,
            "Evacuate",
            u16::from(sim::civilians::EVACUATE_AP) * UNITS_PER_AP,
        ),
        Command::Stabilise { .. } | Command::StabiliseCivilian { .. } => (
            Icon::Stabilise,
            "Stabilise",
            sim::soldiers::STABILISE_AP * UNITS_PER_AP,
        ),
        Command::Move { to, .. } => (
            if actor.pos().z == to.z {
                Icon::Move
            } else {
                Icon::Stairs
            },
            "Move",
            b.movement_cost(g, actor.id(), actor.pos(), to)
                .map_or(0, |cost| cost + b.rise_units(actor.id())),
        ),
        _ => {
            let (_, _, mode) = cmd.unit_shot().expect("context action");
            (Icon::mode(mode), targeting::mode_name(mode), shot(mode))
        }
    };
    // Like the F shortcut, let the simulation resolve a blocked lift on
    // selection. A grey row would reveal an occupied landing through fog.
    let enabled = match b.check(g, cmd) {
        Ok(()) => true,
        Err(BattleError::Occupied | BattleError::Unavailable) if matches!(cmd, Command::Interact{at,..} if inspection::hidden_link(g,memory,at)) => {
            true
        }
        // Nobody in earshot. A grey row would tell the squad so before it asks.
        Err(BattleError::Unavailable) if matches!(cmd, Command::Hail { .. }) => true,
        Err(BattleError::Occupied) => {
            matches!(cmd, Command::Interact { at, .. } if g.fixture(at) == Some(Fixture::Lift))
        }
        Err(_) => false,
    };
    let detail = if let Some((_, id, mode)) = cmd.unit_shot() {
        let target = b.unit(id).expect("visible target");
        let chance = sim::ranged::shot_details(g, actor, target, mode)
            .filter(|_| sim::ranged::aim_at(g, b, actor, target, mode).is_ok())
            .map_or_else(
                || "—".to_owned(),
                |(preview, _)| {
                    if actor.gun(mode).is_some_and(|g| g.sedative) {
                        if target.can_be_sedated() {
                            format!("{}%", preview.chance)
                        } else {
                            "No effect".to_owned()
                        }
                    } else if preview.damage == 0 {
                        "Plate".to_owned()
                    } else {
                        format!("{}%", preview.chance)
                    }
                },
            );
        format!("{chance}   ·   {}", ap(cost))
    } else {
        format!("{}{}", ap(cost), if enabled { "" } else { "  ×" })
    };
    Item {
        icon,
        name,
        detail: if let Command::Talent { knack, choice, .. } = cmd {
            if knack == Knack::TrafficWarden
                && let Some(exit) = g.exits().get(usize::from(choice))
            {
                format!("Exit {}, {} · {detail}", exit.x, exit.y)
            } else if knack.shared() {
                format!("{} · {detail}", field_name(b, UnitId(choice.into())))
            } else {
                detail
            }
        } else if let Command::CarryAgent { target, .. } = cmd {
            format!("{} · {detail}", field_name(b, target))
        } else if let Command::DelayAfter { after, .. } = cmd {
            format!("{} · {detail}", streetcraft::queue_name(b, after))
        } else if let Command::Judo { at, to, .. } = cmd {
            format!("{} · {detail}", streetcraft::way(actor.pos(), at, to))
        } else if let Command::Climb { to, .. } = cmd {
            format!("{}, {} · {detail}", to.x, to.y)
        } else if let Command::Take { item, .. } = cmd {
            format!("{} · {detail}", crate::symbols::item_name(item))
        } else {
            detail
        },
        enabled,
        commands: vec![cmd],
    }
}

// Aim at the edge itself. The centre of a railed tile remains available
// for selecting its occupant or fixture, even with Shift held.
pub(super) fn edge(
    g: &TileGrid,
    at: GridPos,
    point: Vec2,
    visible: impl Fn(GridPos) -> bool,
) -> Option<(GridPos, GridPos)> {
    sim::grid::neighbours_on_level(at)
        .filter_map(|q| {
            let (deck, to) = if g.get(at).is_some() {
                (at, q)
            } else {
                (q, at)
            };
            if !visible(deck) || g.rail_hp(deck, to) == 0 {
                return None;
            }
            let mid = Vec2::new(f32::from(at.x + q.x) + 1., f32::from(at.y + q.y) + 1.) * 0.5;
            let delta = (point - mid).abs();
            let distance = if at.x == q.x { delta.y } else { delta.x };
            (distance <= 0.19).then_some((deck, to, distance))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(deck, to, _)| (deck, to))
}

pub(super) fn choices(
    sim: &BattleSim,
    memory: &FogMemory,
    names: &FactionNames,
    at: GridPos,
    cursor: Option<Vec2>,
    rail: Option<(GridPos, GridPos)>,
    mode: ShotMode,
) -> Option<Choices> {
    let unit = squad_active(sim)?;
    let b = sim.battle()?;
    let actor = b.unit(unit)?;
    let from = actor.pos();
    let g = sim.state().grid();
    let near = at.z == from.z && in_melee_reach(g, from, at);
    let walk = || {
        let path = b.route(g, at)?;
        if !path
            .iter()
            .all(|&p| memory.visible.contains(&p) || memory.knows(p))
        {
            return None;
        }
        let mut prev = from;
        let cost = path
            .iter()
            .map(|&to| {
                let cost = b.movement_cost(g, unit, prev, to)?;
                prev = to;
                Some(cost)
            })
            .sum::<Option<u16>>()?
            + b.rise_units(unit);
        Some(Item {
            icon: Icon::Move,
            name: "Move here",
            detail: ap(cost),
            enabled: true,
            commands: path
                .into_iter()
                .map(|to| Command::Move { unit, to })
                .collect(),
        })
    };
    let mut items = vec![];
    let mut add = |cmd| items.push(item(sim, memory, actor, cmd));
    let (heading, owner) = if let Some((deck, to)) = rail {
        if !memory.visible.contains(&deck) {
            return None;
        }
        add(Command::BreakRail { unit, deck, to });
        if actor.gun(ShotMode::Standard).is_some() {
            add(Command::ShootRail { unit, deck, to });
        }
        (
            format!("Rail  ·  {} HP", g.rail_hp(deck, to)),
            g.get(deck)?.owner,
        )
    } else if !memory.visible.contains(&at) && memory.knows(at) && g.get(at).is_some() {
        // Just as for a normal click, remembered cells only permit walking.
        // Never inspect a hidden occupant, device or current property details.
        items.extend(walk());
        // A drone is for looking where nobody can see now. If the way has been shut since,
        // the order is refused then, so that the menu gives nothing away.
        if b.drone_reach(&targeting::as_known(g, memory), unit)
            .contains(&at)
            && !b.carrying(unit)
        {
            let mut fly = item(sim, memory, actor, Command::Fly { unit, to: at });
            fly.enabled |= b.check(g, Command::Fly { unit, to: at }) == Err(BattleError::Blocked);
            items.push(fly);
        }
        if items.is_empty() {
            return None;
        }
        ("Remembered tile".to_owned(), None)
    } else if let Some(part) = g.get(at) {
        if !memory.visible.contains(&at) {
            return None;
        }
        let fixture = g.fixture(at);
        let device = g.device(at);
        let occupant = b.occupant(at);
        let person = b.crowd().present().iter().find(|c| c.pos() == at);
        let civilian = person.is_some();
        let carrying = b.crowd().passenger(unit);
        if let Some(patient) = b.agent_passenger(unit) {
            if at == from && matches!(patient.down(), Some(sim::soldiers::Down::Bleeding(_))) {
                add(Command::Stabilise {
                    unit,
                    target: patient.id(),
                });
            } else if near && !civilian && occupant.is_none() && sim::path::is_standable(g, at) {
                add(Command::SetDownAgent { unit, to: at });
            }
        }
        if let Some(c) = carrying {
            if at == from {
                if g.is_exit(from) {
                    add(Command::SetDownCivilian { unit, to: from });
                }
                if matches!(c.down(), Some(sim::soldiers::Down::Bleeding(_))) {
                    add(Command::StabiliseCivilian {
                        unit,
                        civilian: c.id(),
                    });
                }
            } else if near && !civilian && occupant.is_none() && sim::path::is_standable(g, at) {
                add(Command::SetDownCivilian { unit, to: at });
            }
        }
        if fixture.is_some()
            && !matches!(device, Some(Device::Cart | Device::Barrel | Device::Locked))
            && !g.sealed(at)
        {
            add(Command::Interact { unit, at });
        }
        // Tab and model picking can focus a distant corner of an adjacent body.
        if let Some(enemy) = occupant.filter(|u| u.side().hostile_to(actor.side()))
            && actor.contact(g, enemy).is_some()
        {
            use sim::soldiers::Down;
            let target = enemy.id();
            if matches!(enemy.down(), Some(Down::Unconscious(_))) {
                add(Command::Restrain { unit, target });
            }
            add(Command::Attack { unit, target });
            if enemy.down() != Some(Down::Restrained) && actor.has_baton() {
                add(Command::Subdue { unit, target });
            }
        } else if let Some(
            cmd @ (Command::Stabilise { .. }
            | Command::StabiliseCivilian { .. }
            | Command::Evacuate { .. }),
        ) = command_for_click(g, b, at)
        {
            add(cmd);
        }
        if near && b.extraction_enabled() && !b.carrying(unit) {
            for patient in b.units().filter(|u| {
                u.pos() == at
                    && u.side() == Side::Squad
                    && u.down().is_some()
                    && u.carrier().is_none()
            }) {
                add(Command::CarryAgent {
                    unit,
                    target: patient.id(),
                });
            }
        }
        if near
            && !b.carrying(unit)
            && occupant.is_none()
            && let Some(c) = person.filter(|c| c.carrier().is_none())
        {
            use sim::soldiers::Down;
            let civilian = c.id();
            if matches!(c.down(), Some(Down::Unconscious(_))) {
                add(Command::RestrainCivilian { unit, civilian });
            }
            if actor.has_baton() && matches!(c.down(), None | Some(Down::Unconscious(_))) {
                add(Command::SubdueCivilian { unit, civilian });
            }
        }
        if near
            && !b.carrying(unit)
            && let Some(c) = person.filter(|c| c.down().is_some())
        {
            let civilian = c.id();
            if c.carrier().is_some() && matches!(c.down(), Some(sim::soldiers::Down::Bleeding(_))) {
                add(Command::StabiliseCivilian { unit, civilian });
            }
            if c.carrier().is_none()
                || occupant.is_some_and(|u| {
                    u.down().is_some() || b.has_status(u.id(), sim::battle::Status::KnockedDown)
                })
            {
                add(Command::PullCivilian { unit, civilian });
                add(Command::CarryCivilian { unit, civilian });
            }
        }
        if let Some(u) = occupant
            && free_to_shoot(b, actor)
            && u.side() == Side::Enemy
        {
            for (_, shot) in targeting::MODES {
                // Only a sidearm works one-handed.
                let free = shot == ShotMode::Sidearm || !b.carrying(unit);
                if free && actor.gun(shot).is_some() {
                    add(shot.command(unit, u.id()));
                }
            }
        }
        if near
            && !b.carrying(unit)
            && occupant.is_none_or(|u| u.footprint() == sim::battle::Footprint::Single)
            && (occupant.is_some()
                || person.is_some_and(|c| c.down().is_none())
                || matches!(device, Some(Device::Cart | Device::Barrel)))
        {
            add(Command::Shove { unit, at });
        }
        if at == from {
            for order in b.two_taps().into_iter().flat_map(|t| t.actions(from)) {
                add(Command::Passage { unit, order });
            }
            for order in b.trial().into_iter().flat_map(|w| w.actions(g, actor)) {
                add(Command::Trial { unit, order });
            }
            if b.extraction_enabled() && b.trial().is_none() && g.is_exit(at) {
                add(Command::Extract { unit });
            }
            if !b.carrying(unit) && actor.gun(ShotMode::Standard).is_some() {
                add(Command::Watch { unit });
            }
            add(Command::Delay { unit });
            if b.extraction_enabled() {
                add(if b.holds_field() {
                    Command::Secure { unit }
                } else {
                    Command::Abandon { unit }
                });
            }
        }
        if at == from
            && fixture != Some(Fixture::Lift)
            && let Some(c) = cross_level(sim)
        {
            add(c);
        }
        if !b.carrying(unit) && g.targetable(at) && occupant.is_none() && !civilian {
            if near {
                add(Command::AttackPart { unit, at });
            }
            if actor.gun(ShotMode::Standard).is_some() {
                add(Command::TerrainShot { unit, at });
            }
        }
        if occupant.is_none()
            && !civilian
            && let Some(order) = walk()
        {
            items.push(order);
        }
        // A knack's own orders are never the default, so a plain click means what it did.
        let orders = streetcraft::offers(sim, actor, at).into_iter();
        items.extend(orders.map(|cmd| item(sim, memory, actor, cmd)));
        // Never the default order, so a click still walks onto the tile.
        if (near || at == from) && !b.carrying(unit) {
            let orders = b.takings(unit, at).into_iter();
            items.extend(orders.map(|cmd| item(sim, memory, actor, cmd)));
        }
        if !b.carrying(unit)
            && b.goods().is_some_and(|g| g.place() == Place::Floor(at))
            && b.beside_goods(g, unit)
        {
            items.push(item(sim, memory, actor, Command::LiftGoods { unit }));
        }
        if at == from && b.has_goods(unit) {
            items.push(item(sim, memory, actor, Command::LowerGoods { unit }));
        }
        // Belt items are used up, so they never come first in the menu.
        if !b.carrying(unit) {
            use sim::equipment::Belt;
            let wall = near && part.blocks();
            // A raised floor can be blown out, even from on top of it.
            let floor = (near || at == from) && g.breaks_through(at);
            let charge = Command::PlaceCharge { unit, at };
            let charge = ((wall || floor) && actor.holds(Belt::BreachingCharge)).then_some(charge);
            let throw = Command::Throw { unit, at };
            let throw = (!part.blocks()
                && actor.holds(Belt::SteamCanister)
                && b.check(g, throw) != Err(BattleError::OutOfRange))
            .then_some(throw);
            let orders = charge.into_iter().chain(throw);
            items.extend(orders.map(|cmd| item(sim, memory, actor, cmd)));
            if (wall || floor) && actor.holds(Belt::ShapedCharge) {
                let place = Command::PlaceShaped { unit, at };
                items.push(item(sim, memory, actor, place));
            }
            if (wall || floor) && actor.holds(Belt::HomeCharge) {
                let place = Command::PlaceHomeCharge { unit, at };
                items.push(item(sim, memory, actor, place));
            }
            if (wall || floor) && actor.backpack() == sim::equipment::Backpack::CuttingRig {
                items.push(item(sim, memory, actor, Command::Cut { unit, at }));
            }
            if b.leap_reach(g, unit).contains(&at) {
                items.push(item(sim, memory, actor, Command::Leap { unit, to: at }));
            }
            if near && actor.holds(Belt::KeystoneCharge) {
                use sim::grid::Storey;
                let orders = [Storey::Above, Storey::Below]
                    .map(|storey| Command::PlaceKeystone { unit, at, storey })
                    .into_iter()
                    .filter(|cmd| {
                        !matches!(
                            b.check(g, *cmd),
                            Err(BattleError::NotTargetable | BattleError::Unavailable)
                        )
                    });
                items.extend(orders.map(|cmd| item(sim, memory, actor, cmd)));
            }
            if (near || at == from) && actor.holds(Belt::MainsKey) && g.has_main(at) {
                use sim::grid::Flow;
                let orders = [Flow::Flood, Flow::Drain];
                let orders = orders.map(|flow| Command::TurnKey { unit, at, flow });
                items.extend(orders.map(|cmd| item(sim, memory, actor, cmd)));
            }
            if (near || at == from) && actor.holds(Belt::WardingChalk) && g.is_doorway(at) {
                items.push(item(sim, memory, actor, Command::Chalk { unit, at }));
            }
            if actor.holds(Belt::MasterSeal) && g.latch(at).is_some() {
                items.push(item(sim, memory, actor, Command::Seal { unit, at }));
            }
            if actor.holds(Belt::StandInProjector) && at != from {
                let project = Command::Project { unit, at };
                if !matches!(
                    b.check(g, project),
                    Err(BattleError::NotTargetable
                        | BattleError::Occupied
                        | BattleError::OutOfRange)
                ) {
                    items.push(item(sim, memory, actor, project));
                }
            }
            if near
                && actor.holds(Belt::GagOrder)
                && let Some(c) = person.filter(|c| c.can_be_gagged())
            {
                let civilian = c.id();
                items.push(item(sim, memory, actor, Command::Gag { unit, civilian }));
            }
            if b.drone_reach(g, unit).contains(&at) {
                items.push(item(sim, memory, actor, Command::Fly { unit, to: at }));
            }
            let kinds = [
                Belt::FoamCanister,
                Belt::WaterCanister,
                Belt::GasCanister,
                Belt::FlashCanister,
                Belt::DecoySpeaker,
                Belt::DaylightLamp,
            ];
            let tosses = kinds
                .into_iter()
                .filter(|&kind| !part.blocks() && actor.holds(kind))
                .map(|item| Command::Toss { unit, at, item })
                .filter(|&cmd| b.check(g, cmd) != Err(BattleError::OutOfRange));
            items.extend(tosses.map(|cmd| item(sim, memory, actor, cmd)));
            if at == from {
                use sim::equipment::Secondary;
                let armed = |kind| actor.loadout().is_some_and(|l| l.secondary == kind);
                let orders = [
                    (armed(Secondary::Loudhailer), Command::Hail { unit }),
                    (
                        actor.holds(Belt::SpareCell)
                            && actor.charge().is_some()
                            && actor.weapon().is_some_and(|w| w.electric),
                        Command::Reload { unit },
                    ),
                    (actor.holds(Belt::Tonic), Command::Dose { unit }),
                    (actor.holds(Belt::CrowdStunner), Command::Stun { unit }),
                    (actor.holds(Belt::Litany), Command::PlayLitany { unit }),
                ];
                let orders = orders.into_iter().filter(|(held, _)| *held);
                items.extend(orders.map(|(_, cmd)| item(sim, memory, actor, cmd)));
            }
            if actor.holds(Belt::FieldStim) {
                let patients = b.units().filter(|u| u.pos() == at);
                let stims = patients
                    .map(|u| Command::Stim {
                        unit,
                        target: u.id(),
                    })
                    .filter(|&cmd| {
                        !matches!(
                            b.check(g, cmd),
                            Err(BattleError::NotSquad
                                | BattleError::Unavailable
                                | BattleError::NotAdjacent)
                        )
                    });
                items.extend(stims.map(|cmd| item(sim, memory, actor, cmd)));
            }
            if actor.backpack() == sim::equipment::Backpack::MedicalPack && actor.pack_uses() > 0 {
                let agents = b.units().filter(|u| u.pos() == at).map(|u| Command::Heal {
                    unit,
                    target: u.id(),
                });
                let people = b.crowd().present().iter().filter(|c| c.pos() == at);
                let people = people.map(|c| Command::HealCivilian {
                    unit,
                    civilian: c.id(),
                });
                // Short of AP, the order stays in the menu and says so.
                let orders = agents.chain(people).filter(|&cmd| {
                    matches!(b.check(g, cmd), Ok(()) | Err(BattleError::NotEnoughAp))
                });
                items.extend(orders.map(|cmd| item(sim, memory, actor, cmd)));
            }
        }
        let heading = match fixture {
            Some(Fixture::Device(Device::Cart)) => "Trolley",
            Some(Fixture::Device(Device::Barrel)) => match part.embedded.map(|e| e.system) {
                Some(sim::grid::EmbeddedSystem::OilBarrel) => "Oil barrel",
                Some(_) => "Gas barrel",
                None => "Empty barrel",
            },
            Some(Fixture::Device(Device::Sprinkler(_))) => "Sprinkler control",
            Some(Fixture::Device(Device::Shelf(_))) => "Sliding shelves",
            Some(Fixture::Device(Device::Shutoff(_))) => "Utility control",
            Some(Fixture::Door) => "Shutter",
            Some(Fixture::Console { .. }) => "Console",
            Some(Fixture::Lift) => "Lift",
            Some(Fixture::Vent) => "Steam vent",
            Some(Fixture::Device(Device::Door)) if g.sealed(at) => "Sealed door",
            Some(Fixture::Device(Device::Door)) => "Door",
            Some(Fixture::Device(Device::Locked)) => "Locked door",
            Some(Fixture::Device(Device::Keypad(_))) => "Keypad",
            Some(Fixture::Device(Device::Hydrant)) => "Hydrant",
            Some(Fixture::Device(Device::Hatch(_))) => "Service hatch",
            Some(Fixture::Device(Device::Bridge(_))) => "Retractable walkway",
            Some(Fixture::Device(Device::Load(_))) => "Suspended load",
            Some(Fixture::Device(Device::Curtain)) => "Privacy curtain",
            Some(Fixture::Device(Device::Drain)) => "Drain",
            Some(Fixture::Device(Device::Address)) => "Public address terminal",
            None => part_name(part.kind),
        };
        let title = if let Some(station) = crate::trial::station(b, at) {
            station.into()
        } else if let Some(u) = occupant {
            format!(
                "{} {}  ·  {} HP",
                if b.is_lent(u.id()) {
                    "Vatborn on loan   ·   A"
                } else if u.kind() == sim::battle::UnitKind::Vatborn {
                    "Vatborn   ·   E"
                } else if u.kind() == sim::battle::UnitKind::Borer {
                    "Borer   ·   E"
                } else if u.is_shell() {
                    "Shell   ·   E"
                } else if matches!(u.kind(), sim::battle::UnitKind::Husk(_)) {
                    "Husk   ·   E"
                } else if u.kind() == sim::battle::UnitKind::Murmuration {
                    "Murmuration   ·   E"
                } else if u.kind() == sim::battle::UnitKind::Bulwark {
                    "Bulwark 2×2   ·   E"
                } else if u.footprint() == sim::battle::Footprint::Square {
                    "Stoker 2×2   ·   E"
                } else {
                    super::unit_role(u)
                },
                u.id().0,
                u.hp()
            )
        } else if let Some(c) = person {
            let status = inspection::civilian_status(sim, c);
            match protection_hint(sim, memory, at) {
                Some(info) => format!("C{} · {status} · {info}", c.id().0),
                None => format!("C{} · {status}", c.id().0),
            }
        } else {
            format!("{heading}  ·  {} HP", part.hp)
        };
        (title, part.owner)
    } else if near && g.in_bounds(at) && g.rail_to(from, at).is_none() {
        add(Command::Drop { unit, to: at });
        ("Open edge".to_string(), None)
    } else {
        return None;
    };
    let mut owner = owner.map_or_else(
        || {
            format!(
                "{}  ·  {}, {}",
                hud::floor_label(sim, Some(at.z)),
                at.x,
                at.y
            )
        },
        |o| {
            format!(
                "Property · {}  ·  value {}",
                names.name(o),
                if rail.is_some() {
                    5
                } else {
                    g.get(at).map_or(0, |p| p.value)
                }
            )
        },
    );
    if sim.is_orchard()
        && rail.is_none()
        && memory.visible.contains(&at)
        && let Some(trace) = crate::city::fittings::traces::inspect(sim, at)
    {
        owner.push('\n');
        owner.push_str(trace);
    }
    let selected = items
        .iter()
        .position(|item| item.mode() == Some(mode))
        .or_else(|| items.iter().position(|item| item.enabled))
        .unwrap_or(0);
    Some(Choices {
        chosen: false,
        asked: None,
        selected,
        at,
        cursor,
        revision: (sim.generation(), sim.version()),
        heading,
        owner,
        items,
    })
}

pub(super) fn shortcut(
    sim: &mut BattleSim,
    memory: &FogMemory,
    aim: &mut ShotHover,
    cmd: Command,
    click: bool,
) {
    let Some(actor) = squad_active(sim).and_then(|u| sim.battle()?.unit(u)) else {
        return;
    };
    let i = item(sim, memory, actor, cmd);
    if forecast(sim, memory, aim, cmd, &i.title()) && click {
        i.issue(sim);
    }
}

fn forecast(
    sim: &BattleSim,
    memory: &FogMemory,
    aim: &mut ShotHover,
    command: Command,
    title: &str,
) -> bool {
    let g = sim.state().grid();
    let Some(b) = sim.battle() else { return false };
    aim.revision = Some((sim.generation(), sim.version()));
    let mut text = title.to_owned();
    if let Command::ShootRail { unit, deck, .. } = command
        && let Some(actor) = b.unit(unit)
    {
        aim.landing = Some(deck);
        let chance = sim::ranged::terrain_chance(actor, deck).unwrap_or_default();
        text.push_str(&format!(" · {chance}% hit"));
    }
    if let Command::Shove { unit, at } | Command::Judo { unit, at, .. } = command
        && let Some(actor) = b.unit(unit)
    {
        let suffix = if let Some(target) = b.occupant(at) {
            format!(
                "{}%",
                sim::battle::hit_chance(actor.pos(), at, target.facing(), target.helmet().arc())
            )
        } else if matches!(g.device(at), Some(Device::Cart | Device::Barrel)) {
            "no roll".into()
        } else {
            format!("{}%", sim::battle::BASE_HIT_CHANCE)
        };
        text.push_str(&format!(" · {suffix}"));
    }
    // Preview the successful branch through the same commands. Never
    // publish a destination, occupant or outcome outside squad sight.
    let mut scratch = sim.state().clone();
    let result =
        sim::events::apply_with_events_decided(&mut scratch, &SimCommand::Battle(command), true);
    let legal = result.is_ok();
    match result {
        Err(error) => text.push_str(&format!("\n{}", explain(error))),
        Ok(events) => {
            if let Command::ShootRail { unit, .. } = command
                && let Some(actor) = b.unit(unit)
            {
                aim.overlay
                    .sound(actor.pos(), sim::civilians::Noise::Gunfire);
            }
            if let Command::ShootRail { deck, to, .. } | Command::BreakRail { deck, to, .. } =
                command
                && scratch.grid().rail_hp(deck, to) == 0
                && memory.visible.contains(&deck)
            {
                aim.overlay.sound(deck, sim::civilians::Noise::Crash);
            }
            // A hard shove takes several steps. Only where they end is news.
            let mut origin = None;
            for (i, &event) in events.iter().enumerate() {
                use sim::events::Event;
                if let Event::Displaced { from, to, .. } = event {
                    origin.get_or_insert(from);
                    let onward =
                        |e: &Event| matches!(e, Event::Displaced { from, .. } if *from == to);
                    if from.z == to.z && events[i + 1..].iter().any(onward) {
                        continue;
                    }
                }
                match event {
                    Event::Displaced { from, to, damage } if memory.visible.contains(&to) => {
                        aim.landing = Some(to);
                        text.push_str(&format!(
                            "\nLanding {}, {} · level {}",
                            to.x,
                            to.y,
                            to.z + 1
                        ));
                        if from.z != to.z {
                            text.push_str(&format!(" · {damage} damage"));
                        }
                        if let Some(u) = b.units().find(|u| Some(u.pos()) == origin) {
                            text.push_str(&targeting::landing_note(&events, u.id()));
                        }
                        if let Some(surface) = g.surface(to) {
                            text.push_str(&format!(" · {surface:?}"));
                        }
                    }
                    Event::Displaced { .. } => text.push_str("\nLanding out of sight"),
                    Event::Slam { at, damage } if memory.visible.contains(&at) => {
                        text.push_str(&format!("\nCollision · {damage} damage"))
                    }
                    _ => {}
                }
            }
            if let Command::Shove { at, .. } | Command::Judo { at, .. } = command
                && let Some(c) = b.crowd().present().iter().find(|c| c.pos() == at)
                && let Some(after) = scratch
                    .battle()
                    .and_then(|s| s.crowd().present().iter().find(|x| x.id() == c.id()))
                && after.is_hurt()
                && memory.visible.contains(&after.pos())
            {
                text.push_str("\nCivilian harm · deliberate if injured");
            }
        }
    }
    aim.text = Some(text);
    legal
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::grid::{FactionId, MapPart, Material, TileGridBuilder};
    fn cell(x: u16, z: u8) -> GridPos {
        GridPos { x, y: 1, z }
    }
    fn scene() -> BattleSim {
        let mut builder = TileGridBuilder::new(7, 4, 2);
        let floor = MapPart {
            kind: PartKind::Floor,
            material: Material::Metal,
            hp: 8,
            owner: Some(FactionId(1)),
            value: 7,
            embedded: None,
        };
        for x in 0..7 {
            builder.place(cell(x, 0), floor.clone());
        }
        for x in 1..=4 {
            builder.place(cell(x, 1), floor.clone());
        }
        builder
            .place(
                cell(2, 1),
                MapPart {
                    kind: PartKind::Prop,
                    ..floor
                },
            )
            .device(cell(2, 1), Device::Shelf(cell(1, 1)));
        let battle = Battle::new(vec![
            Unit::new(UnitId(1), Side::Squad, cell(4, 1), 10, 10).with_weapon(sim::ranged::CARBINE),
            Unit::new(UnitId(2), Side::Enemy, cell(6, 0), 10, 4),
        ]);
        BattleSim::new(SimState::mission(builder.build(), 1, battle, 0))
    }
    #[test]
    fn hidden_controls_do_not_reveal_the_remote_state_through_their_icons() {
        let control = cell(1, 0);
        let remote = cell(2, 0);
        for (device, neutral, visible) in [
            (Device::Hatch(remote), Icon::ToggleHatch, Icon::OpenHatch),
            (
                Device::Bridge(remote),
                Icon::ToggleBridge,
                Icon::RetractBridge,
            ),
            (Device::Shutoff(remote), Icon::ToggleLine, Icon::IsolateLine),
        ] {
            let mut builder = TileGridBuilder::new(4, 4, 1);
            for at in [control, remote] {
                builder.place(
                    at,
                    MapPart {
                        kind: PartKind::Floor,
                        material: Material::Metal,
                        hp: 8,
                        owner: None,
                        value: 0,
                        embedded: None,
                    },
                );
            }
            builder.device(control, device);
            let grid = builder.build();
            let fixture = grid.fixture(control).unwrap();
            let mut memory = FogMemory::default();
            memory.visible.insert(control);
            assert_eq!(
                fixture_action(&grid, &memory, control, fixture),
                (neutral, fixture_label(fixture))
            );
            memory.visible.insert(remote);
            assert_eq!(fixture_action(&grid, &memory, control, fixture).0, visible);
        }
    }

    #[test]
    fn every_bulwark_corner_offers_the_same_adjacent_melee_action() {
        let names = crate::results::prototype_faction_names();
        let mut sim = BattleSim::new(sim::battle::bulwark_study());
        sim.send(Command::EndTurn);
        sim.send(Command::Move {
            unit: UnitId(2),
            to: GridPos { x: 9, y: 5, z: 0 },
        });
        let body = sim.battle().unwrap().unit(UnitId(10)).unwrap();
        let mut memory = FogMemory::default();
        memory.visible.extend(body.cells());
        for at in body.cells() {
            let menu = choices(&sim, &memory, &names, at, None, None, ShotMode::Standard).unwrap();
            let mut attacks = menu
                .items
                .iter()
                .filter(|i| matches!(i.commands[0], Command::Attack { .. }));
            let melee = attacks.next().unwrap();
            assert!(melee.enabled && attacks.next().is_none());
            let mut aim = ShotHover::default();
            melee.preview(&sim, &memory, &names, &mut aim);
            assert!(aim.text.unwrap().contains("100% hit"));
        }
    }

    #[test]
    fn the_menu_offers_what_each_faction_sells_and_says_what_it_would_do() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        use sim::equipment::{Backpack, Belt, Loadout, MainWeapon, Secondary};
        let mut map = TileGridBuilder::new(14, 3, 1);
        let floor = MapPart {
            kind: PartKind::Floor,
            material: Material::Concrete,
            hp: 20,
            owner: Some(FactionId(1)),
            value: 1,
            embedded: None,
        };
        for x in 0..14 {
            for y in 0..3 {
                map.place(GridPos { x, y, z: 0 }, floor.clone());
            }
        }
        map.exit(cell(0, 0));
        let grid = map.build();
        let names = crate::results::prototype_faction_names();
        let run = |loadout: Loadout, at: GridPos, icon: Icon| {
            let units = vec![
                Unit::with_facing(UnitId(1), Side::Squad, cell(2, 0), 10, 9, Facing::East)
                    .with_loadout(loadout),
                Unit::with_facing(UnitId(2), Side::Enemy, cell(8, 0), 8, 1, Facing::West),
            ];
            let person = Civilian::new(CivilianId(1), cell(4, 0), Affiliation::Public);
            let battle = Battle::with_civilians(units, vec![person]);
            let mut sim = BattleSim::new(SimState::mission(grid.clone(), 0, battle, 0));
            let mut memory = FogMemory::default();
            memory.refresh(&sim);
            let menu = choices(&sim, &memory, &names, at, None, None, ShotMode::Standard).unwrap();
            let index = menu.items.iter().position(|i| i.icon == icon).unwrap();
            assert_ne!(menu.selected, index, "never the default order");
            let item = &menu.items[index];
            let mut aim = ShotHover::default();
            item.preview(&sim, &memory, &names, &mut aim);
            let enabled = item.enabled;
            if enabled {
                item.issue(&mut sim);
            }
            let line = sim.combat_log().all().last().cloned();
            (
                enabled,
                aim.text.unwrap(),
                line.unwrap_or_default().to_string(),
            )
        };
        let belt = |item| Loadout {
            belt: [item, Belt::None],
            ..Loadout::default()
        };
        let there = cell(5, 0);
        let here = cell(2, 0);
        for (kit, at, icon, words, log) in [
            (
                belt(Belt::FoamCanister),
                there,
                Icon::ThrowCanister,
                "Foam on 5 tiles",
                "threw a foam canister",
            ),
            (
                belt(Belt::FlashCanister),
                there,
                Icon::ThrowCanister,
                "In sight · enemies 1 · squad 0",
                "E2 is dazzled",
            ),
            (
                belt(Belt::DecoySpeaker),
                there,
                Icon::ThrowCanister,
                "In sight · enemies 1 · civilians ignore it",
                "threw a decoy speaker",
            ),
            (
                belt(Belt::GasCanister),
                there,
                Icon::ThrowCanister,
                "Gas on 5 tiles",
                "threw a gas canister",
            ),
            (
                belt(Belt::WaterCanister),
                there,
                Icon::ThrowCanister,
                "Water on 5 tiles",
                "threw a water canister",
            ),
            (
                Loadout {
                    backpack: Backpack::SpotterDrone,
                    ..Loadout::default()
                },
                there,
                Icon::FlyDrone,
                "Shows the squad all it can see",
                "sent up a drone",
            ),
            (
                belt(Belt::Tonic),
                here,
                Icon::Tonic,
                "+2 AP now · −2 HP when this turn ends",
                "took a tonic",
            ),
            (
                Loadout {
                    secondary: Secondary::Loudhailer,
                    ..Loadout::default()
                },
                here,
                Icon::DirectCivilians,
                "In sight · 1 would go",
                "sent a civilian to an exit",
            ),
        ] {
            let (enabled, text, line) = run(kit, at, icon);
            assert!(enabled && text.contains(words), "{words} in {text}");
            assert!(line.contains(log), "{log} in {line}");
        }
        let full = Loadout {
            main: MainWeapon::CellCarbine,
            ..belt(Belt::SpareCell)
        };
        let (enabled, text, _) = run(full, here, Icon::Reload);
        assert!(!enabled && text.contains("still full"), "{text}");
    }

    #[test]
    fn the_menu_offers_the_items_for_friends_only_where_they_work() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        use sim::equipment::{Armour, Belt, Loadout, Secondary};
        let part = |kind| MapPart {
            kind,
            material: Material::Concrete,
            hp: 20,
            owner: None,
            value: 0,
            embedded: None,
        };
        let mut map = TileGridBuilder::new(8, 2, 1);
        for x in 0..8 {
            map.place(cell(x, 0), part(PartKind::Floor));
        }
        // A counter to blow open, and the only door.
        let counter = GridPos { x: 1, y: 0, z: 0 };
        map.place(counter, part(PartKind::Prop));
        map.device(cell(1, 0), Device::Door);
        let map = map.build();
        let run = |belt, horror, armour, at, icon| {
            let units = vec![
                Unit::with_facing(UnitId(1), Side::Squad, cell(1, 0), 10, 9, Facing::All)
                    .with_loadout(Loadout {
                        secondary: Secondary::SedativePistol,
                        belt: [belt, Belt::None],
                        ..Loadout::default()
                    }),
                Unit::with_facing(UnitId(2), Side::Enemy, cell(4, 0), 8, 1, Facing::West)
                    .with_loadout(Loadout {
                        armour,
                        ..Loadout::default()
                    }),
            ];
            // Whoever sees a Vatborn is a witness from the start.
            let kind = if horror {
                UnitKind::Vatborn
            } else {
                UnitKind::Standard
            };
            let units = units
                .into_iter()
                .map(|u| match u.side() {
                    Side::Enemy => u.with_kind(kind),
                    _ => u,
                })
                .collect();
            let person = Civilian::new(CivilianId(1), cell(0, 0), Affiliation::Public);
            let battle = Battle::with_civilians(units, vec![person]);
            let sim = BattleSim::new(SimState::mission(map.clone(), 0, battle, 0));
            let mut memory = FogMemory::default();
            memory.visible.extend((0..8).map(|x| cell(x, 0)));
            memory.visible.insert(counter);
            let names = crate::results::prototype_faction_names();
            let menu = choices(&sim, &memory, &names, at, None, None, ShotMode::Standard)?;
            let item = menu.items.into_iter().find(|i| i.icon == icon)?;
            let mut aim = ShotHover::default();
            item.preview(&sim, &memory, &names, &mut aim);
            Some((item.enabled, aim.text.unwrap()))
        };
        let (gag, chalk) = (Belt::GagOrder, Belt::WardingChalk);
        let bare = Armour::None;
        let says = |shown: Option<(bool, String)>, words: &str| {
            let (enabled, text) = shown.expect(words);
            assert!(enabled && text.contains(words), "{words} in {text}");
        };
        says(
            run(gag, true, bare, cell(0, 0), Icon::GagOrder),
            "spent for good",
        );
        assert_eq!(run(gag, false, bare, cell(0, 0), Icon::GagOrder), None);
        says(
            run(chalk, false, bare, cell(1, 0), Icon::ChalkDoor),
            "No horror walks through for 2 rounds",
        );
        assert_eq!(run(chalk, false, bare, cell(0, 0), Icon::ChalkDoor), None);
        says(
            run(Belt::ShapedCharge, false, bare, counter, Icon::PlaceCharge),
            "Spares anyone beside it",
        );
        let dart = |armour| run(Belt::None, false, armour, cell(4, 0), Icon::Sidearm);
        says(dart(bare), "asleep for 3 turns");
        says(dart(Armour::Vest), "armour stops the dart");
    }

    #[test]
    fn the_menu_says_what_the_bureaus_own_inventions_would_do() {
        use sim::equipment::{Backpack, Belt, Loadout};
        let part = |kind| MapPart {
            kind,
            material: Material::Concrete,
            hp: 20,
            owner: None,
            value: 0,
            embedded: None,
        };
        // A room with a wall beside the agent and a gallery along the far side of it.
        let wall = GridPos { x: 1, y: 0, z: 0 };
        let mut map = TileGridBuilder::new(8, 2, 2);
        for x in 0..8 {
            map.place(cell(x, 0), part(PartKind::Floor));
        }
        for x in 3..8 {
            map.place(cell(x, 1), part(PartKind::Floor));
        }
        map.place(wall, part(PartKind::Wall));
        let map = map.build();
        let run = |belt, backpack, at, label: &str| {
            let agent = Unit::with_facing(UnitId(1), Side::Squad, cell(1, 0), 10, 9, Facing::All);
            let agent = agent.with_loadout(Loadout {
                belt: [belt, Belt::None],
                backpack,
                ..Loadout::default()
            });
            let enemy = Unit::with_facing(UnitId(2), Side::Enemy, cell(7, 0), 8, 1, Facing::West);
            let battle = Battle::new(vec![agent, enemy]);
            let sim = BattleSim::new(SimState::mission(map.clone(), 0, battle, 0));
            let mut memory = FogMemory::default();
            memory.visible.extend(map.iter().map(|(p, _)| p));
            let names = crate::results::prototype_faction_names();
            let menu = choices(&sim, &memory, &names, at, None, None, ShotMode::Standard)?;
            let item = menu.items.into_iter().find(|i| i.name == label)?;
            let mut aim = ShotHover::default();
            item.preview(&sim, &memory, &names, &mut aim);
            Some((item.enabled, aim.text.unwrap(), aim.landing))
        };
        let says = |shown: Option<(bool, String, Option<GridPos>)>, words: &str| {
            let (enabled, text, landing) = shown.expect(words);
            assert!(enabled && text.contains(words), "{words} in {text}");
            landing
        };
        let (bare, rig) = (Backpack::None, Backpack::CuttingRig);
        let place = "Place home-made charge";
        says(run(Belt::HomeCharge, bare, wall, place), "within 2 tiles");
        assert_eq!(run(Belt::HomeCharge, bare, cell(2, 0), place), None);
        let cut = "Cut through";
        says(
            run(Belt::None, rig, wall, cut),
            "through the wall · no blast",
        );
        assert_eq!(run(Belt::None, rig, cell(2, 0), cut), None);
        assert_eq!(run(Belt::None, bare, wall, cut), None);
        let harness = Backpack::FlightHarness;
        let up = cell(3, 1);
        let leap = run(Belt::None, harness, up, "Leap up here");
        assert_eq!(says(leap, "2 leaps left after this"), Some(up));
        says(run(Belt::None, harness, cell(4, 0), "Leap here"), "loud");
        assert_eq!(run(Belt::None, harness, cell(6, 0), "Leap here"), None);
        assert_eq!(run(Belt::None, harness, wall, "Leap here"), None);
    }

    #[test]
    fn the_menu_says_what_an_allys_secret_would_do_before_it_does_it() {
        use sim::equipment::{Belt, Loadout};
        use sim::grid::{Embedded, EmbeddedSystem};
        let part = |kind| MapPart {
            kind,
            material: Material::Concrete,
            hp: 20,
            owner: None,
            value: 0,
            embedded: None,
        };
        // A corridor with a floor above it that hangs on one pillar, and a water main.
        let pillar = GridPos { x: 1, y: 0, z: 0 };
        let main = GridPos { x: 0, y: 0, z: 0 };
        let door = GridPos { x: 7, y: 0, z: 0 };
        let mut map = TileGridBuilder::new(8, 2, 2);
        for x in 0..8 {
            map.place(cell(x, 0), part(PartKind::Floor));
        }
        for x in 0..4 {
            map.place(cell(x, 1), part(PartKind::Floor));
        }
        map.place(pillar, part(PartKind::Wall));
        let pipe = Embedded {
            system: EmbeddedSystem::WaterMain,
            owner: None,
            value: 1,
        };
        let main_part = MapPart {
            embedded: Some(pipe),
            ..part(PartKind::Wall)
        };
        map.place(main, main_part);
        map.place(door, part(PartKind::Wall));
        map.device(door, sim::grid::Device::Door);
        let map = map.build();
        let run = |belt, at, label: &str| {
            let agent = Unit::with_facing(UnitId(1), Side::Squad, cell(1, 0), 10, 9, Facing::All);
            let agent = agent.with_loadout(Loadout {
                belt: [belt, Belt::None],
                ..Loadout::default()
            });
            let enemy = Unit::with_facing(UnitId(2), Side::Enemy, cell(3, 0), 8, 1, Facing::West);
            let battle = Battle::new(vec![agent, enemy]);
            let sim = BattleSim::new(SimState::mission(map.clone(), 0, battle, 0));
            let mut memory = FogMemory::default();
            for z in 0..2 {
                memory.visible.extend((0..8).map(|x| cell(x, z)));
            }
            memory.visible.extend([pillar, main, door]);
            let names = crate::results::prototype_faction_names();
            let menu = choices(&sim, &memory, &names, at, None, None, ShotMode::Standard)?;
            let item = menu.items.into_iter().find(|i| i.name == label)?;
            let mut aim = ShotHover::default();
            item.preview(&sim, &memory, &names, &mut aim);
            Some((item.enabled, aim.text.unwrap(), aim.overlay.risks.len()))
        };
        let says = |belt, at, label, words: &str| {
            let (enabled, text, tiles) = run(belt, at, label).expect(label);
            assert!(enabled && text.contains(words), "{words} in {text}");
            assert!(tiles > 0, "{label} marks no tiles");
        };
        let stun = "Set off crowd stunner";
        says(Belt::CrowdStunner, cell(1, 0), stun, "enemies 1 · squad 0");
        assert_eq!(run(Belt::CrowdStunner, cell(2, 0), stun), None);
        says(Belt::MainsKey, main, "Flood this area", "Water on 8 tiles");
        let (dry, why, _) = run(Belt::MainsKey, main, "Drain this area").unwrap();
        assert!(!dry && why.contains("change nothing"), "{why}");
        assert_eq!(run(Belt::MainsKey, pillar, "Flood this area"), None);
        let drop = "Drop the floor above";
        says(Belt::KeystoneCharge, pillar, drop, "drops the floor above");
        // The ground does not fall, and the open floor holds nothing up.
        assert_eq!(run(Belt::KeystoneCharge, pillar, "Drop this floor"), None);
        assert_eq!(run(Belt::KeystoneCharge, cell(2, 0), drop), None);
        let words = |belt, at, label, words: &str| {
            let (enabled, text, _) = run(belt, at, label).expect(label);
            assert!(enabled && text.contains(words), "{words} in {text}");
        };
        let far = cell(6, 0);
        let throw = "Throw daylight lamp";
        words(Belt::DaylightLamp, far, throw, "through walls");
        let stand = "Project stand-in here";
        words(Belt::StandInProjector, far, stand, "Horrors are not fooled");
        assert_eq!(run(Belt::StandInProjector, cell(3, 0), stand), None);
        assert_eq!(run(Belt::StandInProjector, pillar, stand), None);
        let play = "Play the litany";
        words(Belt::Litany, cell(1, 0), play, "In sight · 0");
        assert_eq!(run(Belt::Litany, far, play), None);
        words(
            Belt::MasterSeal,
            door,
            "Lock door",
            "until somebody breaks it",
        );
        assert_eq!(run(Belt::MasterSeal, far, "Lock door"), None);
    }

    #[test]
    fn a_garrison_rifle_aims_through_a_wall_and_says_who_is_behind() {
        use sim::equipment::{Loadout, MainWeapon};
        let mut map = TileGridBuilder::new(8, 2, 1);
        for x in 0..8 {
            for y in 0..2 {
                let kind = if x == 2 {
                    PartKind::Wall
                } else {
                    PartKind::Floor
                };
                let part = MapPart {
                    kind,
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                };
                map.place(GridPos { x, y, z: 0 }, part);
            }
        }
        let map = map.build();
        let [behind, at] = [cell(6, 0), cell(4, 0)];
        let shot = |main| {
            let armed = |id, at, main| {
                Unit::with_facing(UnitId(id), Side::Squad, at, 10, 9 - id as u8, Facing::All)
                    .with_loadout(Loadout {
                        main,
                        ..Loadout::default()
                    })
            };
            let battle = Battle::with_civilians(
                vec![
                    armed(1, cell(0, 0), main),
                    armed(2, GridPos { y: 0, ..at }, MainWeapon::Carbine),
                    Unit::with_facing(UnitId(3), Side::Enemy, at, 8, 1, Facing::West),
                ],
                vec![Civilian::new(
                    CivilianId(1),
                    behind,
                    sim::civilians::Affiliation::Public,
                )],
            );
            let sim = BattleSim::new(SimState::mission(map.clone(), 0, battle, 0));
            let names = crate::results::prototype_faction_names();
            let mut memory = FogMemory::default();
            memory.refresh(&sim);
            let battle = sim.battle().unwrap();
            let [agent, enemy] = [1, 3].map(|id| battle.unit(UnitId(id)).unwrap());
            let mut aim = ShotHover::default();
            let legal = targeting::target(&mut aim, &sim, &memory, &names, agent, enemy);
            (legal, aim.text.unwrap_or_default())
        };
        let (ready, text) = shot(MainWeapon::GarrisonRifle);
        assert!(ready, "{text}");
        for words in ["Through the wall", "civilian ×1", "As loud as a blast"] {
            assert!(text.contains(words), "{words} in {text}");
        }
        let (ready, text) = shot(MainWeapon::Carbine);
        assert!(!ready && text.contains("Wall blocks sight"), "{text}");
    }

    #[test]
    fn a_standing_enemy_offers_subdue_and_one_knocked_out_offers_restrain() {
        let (unit, target) = (UnitId(1), UnitId(2));
        let (here, at) = (cell(1, 0), cell(2, 0));
        let mut map = TileGridBuilder::new(5, 2, 1);
        for x in 0..5 {
            map.place(
                cell(x, 0),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                },
            );
        }
        // The enemy looks away, so the flank bonus makes the baton certain to land.
        let battle = Battle::new(vec![
            Unit::with_facing(unit, Side::Squad, here, 10, 9, Facing::East),
            Unit::with_facing(target, Side::Enemy, at, 3, 2, Facing::East),
            Unit::with_facing(UnitId(3), Side::Enemy, cell(4, 0), 8, 1, Facing::East),
        ]);
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let menu = |sim: &BattleSim| {
            choices(sim, &memory, &names, at, None, None, ShotMode::Standard)
                .map(|m| m.items)
                .unwrap_or_default()
        };
        let find = |sim: &BattleSim, icon| menu(sim).into_iter().find(|i| i.icon == icon);
        let preview = |sim: &BattleSim, item: &Item| {
            let mut aim = ShotHover::default();
            item.preview(sim, &memory, &names, &mut aim);
            aim.text.unwrap()
        };

        assert!(find(&sim, Icon::Melee).unwrap().enabled);
        assert!(find(&sim, Icon::Restrain).is_none());
        let subdue = find(&sim, Icon::Subdue).unwrap();
        assert!(subdue.enabled && subdue.title().contains("2 AP"));
        assert!(preview(&sim, &subdue).contains("100% hit · unconscious for 3 turns"));
        subdue.issue(&mut sim);

        // A plain click holds someone who is out, and only the menu can kill them.
        let restrain = Command::Restrain { unit, target };
        assert_eq!(
            command_for_click(sim.state().grid(), sim.battle().unwrap(), at),
            Some(restrain)
        );
        assert!(find(&sim, Icon::Melee).is_some());
        let item = find(&sim, Icon::Restrain).unwrap();
        assert_eq!(item.commands, vec![restrain]);
        assert!(item.title().contains("1 AP"));
        assert!(preview(&sim, &item).contains("Taken alive"));
        assert_eq!(
            sim.combat_log().all().last().unwrap(),
            "E2 knocked out · wakes in 3 turns"
        );

        // Nothing but a killing blow is left to offer once they are held.
        item.issue(&mut sim);
        assert!(find(&sim, Icon::Restrain).is_none() && find(&sim, Icon::Subdue).is_none());
        assert_eq!(
            command_for_click(sim.state().grid(), sim.battle().unwrap(), at),
            None
        );
        assert_eq!(sim.combat_log().all().last().unwrap(), "S1 restrained E2");
    }

    #[test]
    fn the_menu_says_what_knocking_out_a_civilian_costs_and_a_click_never_does_it() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        let (unit, civilian) = (UnitId(1), CivilianId(1));
        let (here, at) = (cell(1, 0), cell(2, 0));
        let mut map = TileGridBuilder::new(5, 2, 1);
        for x in 0..5 {
            map.place(
                cell(x, 0),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                },
            );
        }
        let battle = Battle::with_civilians(
            vec![
                Unit::with_facing(unit, Side::Squad, here, 10, 9, Facing::East),
                Unit::with_facing(UnitId(3), Side::Enemy, cell(4, 0), 8, 1, Facing::East),
            ],
            vec![Civilian::new(civilian, at, Affiliation::Public)],
        );
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let find = |sim: &BattleSim, icon| {
            choices(sim, &memory, &names, at, None, None, ShotMode::Standard)
                .and_then(|m| m.items.into_iter().find(|i| i.icon == icon))
        };
        let preview = |sim: &BattleSim, item: &Item| {
            let mut aim = ShotHover::default();
            item.preview(sim, &memory, &names, &mut aim);
            aim.text.unwrap()
        };

        // Only the menu offers it, and it names the price first.
        let subdue = Command::SubdueCivilian { unit, civilian };
        let clicked =
            |sim: &BattleSim| command_for_click(sim.state().grid(), sim.battle().unwrap(), at);
        assert_ne!(clicked(&sim), Some(subdue));
        assert!(find(&sim, Icon::Restrain).is_none());
        let item = find(&sim, Icon::Subdue).unwrap();
        assert_eq!(item.commands, vec![subdue]);
        let text = preview(&sim, &item);
        assert!(text.contains("80% hit · unconscious for 3 turns"));
        assert!(text.contains("Civilian · deliberate harm · +2 scrutiny"));

        for _ in 0..3 {
            if sim.battle().unwrap().crowd().present()[0].down().is_none() {
                sim.send(subdue);
            }
        }
        assert!(sim.battle().unwrap().crowd().present()[0].down().is_some());
        let restrain = find(&sim, Icon::Restrain).unwrap();
        assert!(preview(&sim, &restrain).contains("Released when the mission ends"));
        // A second blow costs no more, so the price is not quoted twice.
        let again = find(&sim, Icon::Subdue).unwrap();
        assert!(preview(&sim, &again).contains("+0 scrutiny"));
        restrain.issue(&mut sim);
        assert!(find(&sim, Icon::Restrain).is_none() && find(&sim, Icon::Subdue).is_none());
        assert_eq!(
            sim.combat_log().all().last().unwrap(),
            "S1 restrained a civilian"
        );
    }

    #[test]
    fn attack_forecasts_take_armour_off_first() {
        use sim::equipment::{Item as Gear, Loadout, Secondary};
        let (unit, target) = (UnitId(1), UnitId(2));
        let mut map = TileGridBuilder::new(5, 3, 1);
        for x in 0..5 {
            map.place(
                cell(x, 0),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                },
            );
        }
        let baton = Loadout::default().with(Gear::Secondary(Secondary::Baton));
        // The target looks away, so every blow lands, and could be knocked out but for the vest.
        let battle = Battle::new(vec![
            Unit::with_facing(unit, Side::Squad, cell(1, 0), 10, 9, Facing::East)
                .with_loadout(baton),
            Unit::with_facing(target, Side::Enemy, cell(2, 0), 3, 2, Facing::East)
                .with_loadout(Loadout::default()),
            Unit::with_facing(UnitId(3), Side::Enemy, cell(4, 0), 8, 1, Facing::East),
        ]);
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let forecast = |sim: &BattleSim, icon| {
            let menu = choices(
                sim,
                &memory,
                &names,
                cell(2, 0),
                None,
                None,
                ShotMode::Standard,
            );
            let items = menu.unwrap().items;
            let mut aim = ShotHover::default();
            let item = items.iter().find(|i| i.icon == icon).unwrap();
            item.preview(sim, &memory, &names, &mut aim);
            aim.text.unwrap()
        };
        let shot = forecast(&sim, Icon::mode(ShotMode::Standard));
        assert!(shot.contains("1 damage · armour stops 3"), "{shot}");
        let strike = forecast(&sim, Icon::Melee);
        assert!(
            strike.contains("100% hit · 0 damage · armour stops 2"),
            "{strike}"
        );
        let subdue = forecast(&sim, Icon::Subdue);
        assert!(
            subdue.contains("100% hit · 0 damage, never kills · armour stops 3"),
            "{subdue}"
        );
        // The first blow only empties the vest, as forecast. The next one tells.
        sim.send(Command::Subdue { unit, target });
        let victim = sim.battle().unwrap().unit(target).unwrap();
        assert_eq!((victim.hp(), victim.armour()), (3, 0));
        assert!(forecast(&sim, Icon::Subdue).contains("100% hit · unconscious for 3 turns"));
        assert!(forecast(&sim, Icon::Melee).ends_with("100% hit · 2 damage"));
    }

    #[test]
    fn a_field_stim_is_offered_beside_a_downed_agent() {
        use sim::equipment::{Belt, Loadout};
        let (medic, patient, foe) = (UnitId(1), UnitId(2), UnitId(3));
        let mut map = TileGridBuilder::new(9, 3, 1);
        for x in 0..9 {
            for y in 0..3 {
                map.place(
                    GridPos { x, y, z: 0 },
                    MapPart {
                        kind: PartKind::Floor,
                        material: Material::Concrete,
                        hp: 20,
                        owner: None,
                        value: 0,
                        embedded: None,
                    },
                );
            }
        }
        let kit = Loadout {
            belt: [Belt::FieldStim, Belt::None],
            ..Loadout::default()
        };
        let battle = Battle::new(vec![
            // The enemy goes first, from behind.
            Unit::with_facing(foe, Side::Enemy, cell(4, 0), 8, 9, Facing::West),
            Unit::with_facing(medic, Side::Squad, cell(2, 0), 10, 5, Facing::East)
                .with_loadout(kit),
            Unit::with_facing(patient, Side::Squad, cell(3, 0), 1, 4, Facing::West),
        ]);
        let state = SimState::mission(map.build(), 0, battle, 0).with_extraction(None);
        let mut sim = BattleSim::new(state);
        let names = crate::results::prototype_faction_names();
        let menu = |sim: &BattleSim| {
            let mut memory = FogMemory::default();
            memory.refresh(sim);
            let menu = choices(
                sim,
                &memory,
                &names,
                cell(3, 0),
                None,
                None,
                ShotMode::Standard,
            );
            let menu = menu.unwrap();
            let stim = menu.items.iter().position(|i| i.name == "Field stim");
            stim.map(|i| {
                let mut aim = ShotHover::default();
                menu.items[i].preview(sim, &memory, &names, &mut aim);
                (
                    i,
                    menu.selected,
                    menu.items[i].commands[0],
                    aim.text.unwrap(),
                )
            })
        };
        sim.send(Command::Attack {
            unit: foe,
            target: patient,
        });
        assert!(
            sim.battle()
                .unwrap()
                .unit(patient)
                .unwrap()
                .down()
                .is_some()
        );
        sim.send(Command::EndTurn);
        let (at, first, order, text) = menu(&sim).expect("a downed agent beside the medic");
        assert_ne!(at, first, "never the default order");
        assert!(text.contains("up at once at 4 HP"), "{text}");
        sim.send(order);
        assert_eq!(sim.refusal(), None);
        assert!(
            sim.battle()
                .unwrap()
                .unit(patient)
                .unwrap()
                .down()
                .is_none()
        );
        assert!(menu(&sim).is_none(), "used up");
    }

    #[test]
    fn a_medical_pack_is_offered_beside_anyone_hurt_and_counts_its_uses() {
        use sim::civilians::{Affiliation, Civilian, CivilianId};
        use sim::equipment::{Backpack, Loadout};
        let (medic, patient, foe) = (UnitId(1), UnitId(2), UnitId(3));
        let mut map = TileGridBuilder::new(9, 3, 1);
        for x in 0..9 {
            for y in 0..3 {
                let floor = MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                };
                map.place(GridPos { x, y, z: 0 }, floor);
            }
        }
        let kit = Loadout {
            backpack: Backpack::MedicalPack,
            ..Loadout::default()
        };
        let person = CivilianId(1);
        let battle = Battle::with_civilians(
            vec![
                // The enemy goes first, from behind.
                Unit::with_facing(foe, Side::Enemy, cell(4, 0), 8, 9, Facing::West),
                Unit::with_facing(medic, Side::Squad, cell(2, 0), 10, 5, Facing::All)
                    .with_loadout(kit),
                Unit::with_facing(patient, Side::Squad, cell(3, 0), 10, 4, Facing::West),
            ],
            vec![Civilian::new(person, cell(1, 0), Affiliation::Public)],
        );
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let names = crate::results::prototype_faction_names();
        let menu = |sim: &BattleSim, at| {
            let mut memory = FogMemory::default();
            memory.refresh(sim);
            let menu = choices(sim, &memory, &names, at, None, None, ShotMode::Standard);
            let menu = menu.unwrap();
            let found = menu.items.iter().position(|i| i.name == "Medical pack")?;
            let mut aim = ShotHover::default();
            menu.items[found].preview(sim, &memory, &names, &mut aim);
            assert_ne!(found, menu.selected, "never the default order");
            Some((menu.items[found].commands[0], aim.text.unwrap()))
        };
        for _ in 0..2 {
            sim.send(Command::Attack {
                unit: foe,
                target: patient,
            });
        }
        sim.send(Command::EndTurn);
        assert_eq!(sim.battle().unwrap().active(), Some(medic));
        let hp = |sim: &BattleSim| sim.battle().unwrap().unit(patient).unwrap().hp();
        assert_eq!(hp(&sim), 6);
        assert!(
            menu(&sim, cell(1, 0)).is_none(),
            "nothing is wrong with them"
        );
        let (order, text) = menu(&sim, cell(3, 0)).expect("a hurt agent beside the medic");
        assert!(
            text.contains("6 HP → 10 HP\n1 use left after this"),
            "{text}"
        );
        sim.send(order);
        assert_eq!((sim.refusal(), hp(&sim)), (None, 10));
        assert!(menu(&sim, cell(3, 0)).is_none(), "well again");
    }

    #[test]
    fn belt_items_come_last_in_the_menu_and_say_what_they_will_do() {
        use sim::battle::THROW_RANGE;
        use sim::equipment::{Belt, Loadout};
        let unit = UnitId(1);
        let mut map = TileGridBuilder::new(12, 3, 1);
        for x in 0..12 {
            for y in 0..3 {
                map.place(
                    GridPos { x, y, z: 0 },
                    MapPart {
                        kind: if (x, y) == (2, 2) {
                            PartKind::Wall
                        } else {
                            PartKind::Floor
                        },
                        material: Material::Concrete,
                        hp: 20,
                        owner: Some(FactionId(1)),
                        value: 15,
                        embedded: None,
                    },
                );
            }
        }
        let battle = Battle::new(vec![
            Unit::with_facing(unit, Side::Squad, cell(2, 0), 10, 9, Facing::East).with_loadout(
                Loadout {
                    belt: [Belt::SteamCanister, Belt::BreachingCharge],
                    ..Loadout::default()
                },
            ),
            Unit::with_facing(UnitId(2), Side::Enemy, cell(11, 0), 8, 1, Facing::East),
            // Sees the tiles behind the thrower.
            Unit::with_facing(UnitId(3), Side::Squad, cell(7, 0), 10, 2, Facing::West),
        ]);
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let menu = |sim: &BattleSim, at| {
            let menu = choices(sim, &memory, &names, at, None, None, ShotMode::Standard);
            menu.unwrap()
        };
        let preview = |sim: &BattleSim, item: &Item| {
            let mut aim = ShotHover::default();
            item.preview(sim, &memory, &names, &mut aim);
            (aim.text.unwrap(), aim.overlay.risks.len())
        };
        let find = |menu: &Choices, icon| menu.items.iter().position(|i| i.icon == icon);

        let near = menu(&sim, cell(4, 0));
        assert_eq!(near.items[near.selected].icon, Icon::Move);
        let throw = &near.items[find(&near, Icon::ThrowCanister).unwrap()];
        assert!(throw.enabled && throw.title().contains("2 AP"));
        let (text, tiles) = preview(&sim, throw);
        assert!(
            text.contains("Steam on 5 tiles · blocks sight for 2 rounds"),
            "{text}"
        );
        assert_eq!(tiles, 5);
        let behind = menu(&sim, cell(0, 0));
        let blind = &behind.items[find(&behind, Icon::ThrowCanister).unwrap()];
        assert!(!blind.enabled);
        let (text, _) = preview(&sim, blind);
        assert!(text.contains("cannot see that tile"), "{text}");
        let far = menu(&sim, cell(2 + THROW_RANGE + 1, 0));
        assert_eq!(find(&far, Icon::ThrowCanister), None);

        let wall = GridPos { x: 2, y: 2, z: 0 };
        let beside = menu(&sim, wall);
        assert_eq!(
            find(&beside, Icon::PlaceCharge),
            Some(beside.items.len() - 1)
        );
        let place = beside.items.last().unwrap();
        let (text, tiles) = preview(&sim, place);
        for line in [
            "1 AP",
            "Goes off at the start of your next turn",
            "20 HP → 0 HP",
            "4 damage to anyone beside it · +2 scrutiny",
            "Destroyed · property 15",
            "In area · civilians 0 · squad 1",
        ] {
            assert!(text.contains(line), "{line} in {text}");
        }
        assert_eq!(tiles, 3, "the open tiles beside the wall");
        // Looking changed nothing. The order uses the charge up.
        assert!(sim.battle().unwrap().charges().is_empty());
        place.issue(&mut sim);
        let b = sim.battle().unwrap();
        assert_eq!(b.charges().len(), 1);
        let line = super::super::charge_line(b, &b.charges()[0]);
        assert_eq!(line, "Charge · next round, S1's turn");
        assert_eq!(find(&menu(&sim, wall), Icon::PlaceCharge), None);
        assert_eq!(
            sim.combat_log().all().last().unwrap(),
            "S1 placed a charge · goes off next turn"
        );
    }

    #[test]
    fn dropped_gear_can_be_taken_from_the_menu_but_never_by_default() {
        use sim::equipment::{Armour, Loadout, MainWeapon};
        let mut map = TileGridBuilder::new(6, 2, 1);
        for x in 0..6 {
            map.place(
                cell(x, 0),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                },
            );
        }
        let agent = |id, x, loadout| {
            Unit::with_facing(UnitId(id), Side::Squad, cell(x, 0), 10, 9, Facing::East)
                .with_loadout(loadout)
        };
        let plated = Loadout {
            armour: Armour::Plate,
            ..Loadout::default()
        };
        let enemy = Unit::with_facing(UnitId(2), Side::Enemy, cell(3, 0), 4, 1, Facing::West)
            .with_weapon(sim::ranged::MARKSMAN_RIFLE);
        let far = Unit::with_facing(UnitId(3), Side::Enemy, cell(5, 0), 8, 1, Facing::West);
        let battle = Battle::new(vec![agent(1, 2, plated), enemy, far]).with_salvage();
        let mut sim = BattleSim::new(SimState::mission(map.build(), 0, battle, 0));
        let strike = Command::Attack {
            unit: UnitId(1),
            target: UnitId(2),
        };
        sim.send(strike);
        assert!(sim.battle().unwrap().unit(UnitId(2)).is_none());
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        memory.refresh(&sim);
        let at = cell(3, 0);
        assert_eq!(
            super::super::dropped::summary(sim.battle().unwrap(), at).unwrap(),
            "On the floor · Marksman rifle"
        );
        let menu = choices(&sim, &memory, &names, at, None, None, ShotMode::Standard).unwrap();
        assert_eq!(menu.items[menu.selected].icon, Icon::Move);
        let take = menu.items.iter().find(|i| i.icon == Icon::PickUp).unwrap();
        assert!(take.enabled, "{}", take.title());
        assert!(
            take.title().contains("Marksman rifle · 1 AP"),
            "{}",
            take.title()
        );
        let mut aim = ShotHover::default();
        take.preview(&sim, &memory, &names, &mut aim);
        let text = aim.text.unwrap();
        for line in ["Leaves carbine here", "Comes home with this agent"] {
            assert!(text.contains(line), "{line} in {text}");
        }
        take.issue(&mut sim);
        let b = sim.battle().unwrap();
        let kit = b.unit(UnitId(1)).unwrap().loadout().unwrap();
        assert_eq!(kit.main, MainWeapon::MarksmanRifle);
        assert_eq!(
            super::super::dropped::summary(b, at).unwrap(),
            "On the floor · Carbine"
        );
        assert_eq!(
            sim.combat_log().all().last().unwrap(),
            "S1 took marksman rifle · left carbine"
        );
    }

    #[test]
    fn click_and_tile_menu_offer_the_same_civilian_first_aid() {
        let at = cell(2, 0);
        let unit = UnitId(1);
        let civilian = CivilianId(1);
        let mut map = TileGridBuilder::new(7, 4, 1);
        for x in 0..7 {
            map.place(
                cell(x, 0),
                MapPart {
                    kind: if x == 3 {
                        PartKind::Wall
                    } else {
                        PartKind::Floor
                    },
                    material: Material::Concrete,
                    hp: 20,
                    owner: None,
                    value: 0,
                    embedded: None,
                },
            );
        }
        let mut grid = map.build();
        let mut b = Battle::with_civilians(
            vec![
                Unit::new(unit, Side::Squad, cell(1, 0), 10, 9),
                Unit::new(UnitId(2), Side::Enemy, cell(6, 0), 10, 1),
            ],
            vec![Civilian::new(civilian, at, Affiliation::Public)],
        );
        for cmd in [
            Command::Shove { unit, at },
            Command::Shove { unit, at },
            Command::EndTurn,
            Command::EndTurn,
        ] {
            b.apply(&mut grid, cmd).unwrap();
        }
        let save = Command::StabiliseCivilian { unit, civilian };
        assert_eq!(command_for_click(&grid, &b, at), Some(save));
        let mut sim = BattleSim::new(SimState::mission(grid, 0, b, 0));
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        let menu =
            |memory: &FogMemory| choices(&sim, memory, &names, at, None, None, ShotMode::Standard);
        assert!(menu(&memory).is_none());
        memory.refresh(&sim);
        let options = menu(&memory).unwrap();
        assert_eq!(
            options.items.iter().map(|i| i.icon).collect::<Vec<_>>(),
            [Icon::Stabilise, Icon::PullBack, Icon::PickUp]
        );
        assert!(options.items[1].enabled && options.items[1].title().contains("Pull back"));
        assert!(options.items[2].enabled && options.items[2].title().contains("Pick up"));
        let item = &options.items[0];
        assert_eq!(item.commands, vec![save]);
        assert!(item.title().contains("Stabilise") && item.title().contains("2 AP"));
        item.issue(&mut sim);
        assert!(
            sim.combat_log()
                .all()
                .iter()
                .any(|line| line.contains("stabilised"))
        );
        assert!(matches!(
            sim.battle().unwrap().crowd().get(civilian).unwrap().down(),
            Some(sim::soldiers::Down::Unconscious(3))
        ));
        let menu_at = |sim: &BattleSim, at| {
            choices(sim, &memory, &names, at, None, None, ShotMode::Standard).unwrap()
        };
        let options = menu_at(&sim, at);
        let pick = options
            .items
            .iter()
            .find(|i| i.title().contains("Pick up"))
            .unwrap();
        pick.issue(&mut sim);
        assert_eq!(
            sim.battle().unwrap().crowd().passenger(unit).unwrap().id(),
            civilian
        );
        let options = menu_at(&sim, at);
        let drop = options
            .items
            .iter()
            .find(|i| i.title().contains("Set down"))
            .unwrap();
        drop.issue(&mut sim);
        assert_eq!(
            sim.battle().unwrap().crowd().get(civilian).unwrap().pos(),
            at
        );
        assert_eq!(sim.battle().unwrap().ap(unit), 0);
    }
    #[test]
    fn shelf_menu_shows_owner_and_separates_movement_from_damage() {
        let mut sim = scene();
        sim.send(Command::Move {
            unit: UnitId(1),
            to: cell(3, 1),
        });
        let names = crate::results::prototype_faction_names();
        let at = cell(2, 1);
        let mut memory = FogMemory::default();
        let menu = |sim: &BattleSim, memory: &FogMemory| {
            choices(sim, memory, &names, at, None, None, ShotMode::Standard)
        };
        assert!(menu(&sim, &memory).is_none());
        memory.visible.extend([at, cell(1, 1)]);
        let c = menu(&sim, &memory).unwrap();
        assert!(c.owner.contains("value 7"));
        assert!(
            c.items
                .iter()
                .any(|i| matches!(i.commands[0], Command::AttackPart { .. }))
        );
        let slide = &c.items[0];
        assert_eq!(slide.icon, Icon::SlideShelves);
        assert_eq!(slide.detail, "1 AP");
        let mut aim = ShotHover::default();
        slide.preview(&sim, &memory, &names, &mut aim);
        assert_eq!(aim.landing, Some(cell(1, 1)));
        assert!(aim.overlay.opens.contains(&at));
        assert!(aim.overlay.closes.contains(&cell(1, 1)));
        let mut hidden = memory.clone();
        hidden.visible.remove(&cell(1, 1));
        let mut unseen = ShotHover::default();
        slide.preview(&sim, &hidden, &names, &mut unseen);
        assert!(unseen.landing.is_none() && unseen.overlay.closes.is_empty());
        assert!(unseen.text.unwrap().contains("outside view"));
        assert_eq!(sim.log().len(), 1);
        assert_eq!(
            command_for_click(sim.state().grid(), sim.battle().unwrap(), at),
            Some(slide.commands[0])
        );
        slide.issue(&mut sim);
        assert_eq!(
            sim.state().grid().device(cell(1, 1)),
            Some(Device::Shelf(at))
        );
        assert_eq!(sim.log().len(), 2);
    }
    #[test]
    fn selecting_a_rail_and_then_the_open_edge_drops_exactly_one_level() {
        let mut sim = scene();
        let deck = cell(4, 1);
        let air = cell(5, 1);
        let names = crate::results::prototype_faction_names();
        let mut memory = FogMemory::default();
        memory.visible.extend([deck, cell(5, 0)]);
        let point = Vec2::new(4.97, 1.5);
        let g = sim.state().grid();
        assert!(edge(g, deck, point, |_| false).is_none());
        assert!(edge(g, deck, Vec2::new(4.5, 1.5), |_| true).is_none());
        let rail = edge(g, deck, point, |_| true);
        assert_eq!(rail, Some((deck, air)));
        let menu = choices(
            &sim,
            &memory,
            &names,
            deck,
            Some(point),
            rail,
            ShotMode::Standard,
        )
        .unwrap();
        assert!(matches!(
            menu.items[1].commands[0],
            Command::ShootRail { .. }
        ));
        menu.items[0].issue(&mut sim);
        assert_eq!(sim.state().grid().rail_hp(deck, air), 0);
        let drop = choices(
            &sim,
            &memory,
            &names,
            air,
            Some(point),
            None,
            ShotMode::Standard,
        )
        .unwrap();
        assert_eq!(drop.items.len(), 1);
        drop.items[0].issue(&mut sim);
        assert_eq!(
            sim.battle().unwrap().unit(UnitId(1)).unwrap().pos(),
            cell(5, 0)
        );
        assert_eq!(sim.log().len(), 2);
    }
}
