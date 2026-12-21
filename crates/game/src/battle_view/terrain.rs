//! Actions on a deck edge pick the plane the agent stands on, even over air.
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
        Barrel => "Move gas barrel",
        Cart => "Move cart",
        Curtain => "Draw / open privacy curtain",
        Shelf(_) => "Slide shelving",
        Drain => "Drain connected spills",
        Address => "Direct nearby civilians to exits",
    }
}

use sim::ap::UNITS_PER_AP;
use sim::battle::{
    ATTACK_AP, DIAGONAL_STEP_UNITS, INTERACT_AP, SHOVE_AP, STRAIGHT_STEP_UNITS, Unit,
};
use sim::grid::Fixture;
use sim::ranged::ShotMode;

#[derive(Clone, PartialEq)]
pub(super) struct Choices {
    pub cursor: Option<Vec2>,
    pub selected: usize,
    pub chosen: bool,
    pub at: GridPos,
    pub revision: (u64, u64),
    pub heading: String,
    pub owner: String,
    pub items: Vec<Item>,
}
#[derive(Clone, PartialEq)]
pub(super) struct Item {
    pub title: String,
    pub enabled: bool,
    commands: Vec<Command>,
}

impl Choices {
    pub fn has_shots(&self) -> bool {
        self.items.iter().any(|item| item.mode().is_some())
    }
}

impl Item {
    pub fn mode(&self) -> Option<ShotMode> {
        self.commands[0].unit_shot().map(|(_, _, mode)| mode)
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
        aim.text = Some(self.title.clone());
        if let Some((_, id, mode)) = cmd.unit_shot()
            && let Some(target) = b.unit(id)
        {
            aim.mode = mode;
            targeting::target(aim, sim, memory, names, actor, target);
        } else {
            match cmd {
                Command::Trial { order, .. } => {
                    aim.text = Some(crate::trial::warning(b, actor, order));
                }
                Command::Watch { .. } => {
                    aim.overlay.inspect = true;
                    aim.overlay.watch = true;
                    aim.text = Some(format!("{} · ends turn", self.title));
                }
                Command::Delay { .. } => {
                    aim.text = Some("Move to the back of this round’s queue".to_string())
                }
                Command::TerrainShot { at, .. } => {
                    targeting::part(aim, sim, memory, names, actor, at);
                }
                Command::AttackPart { at, .. } if self.enabled => {
                    let mut text = self.title.clone();
                    targeting::consequences(
                        &mut aim.overlay,
                        sim,
                        memory,
                        at,
                        sim::battle::ATTACK_DAMAGE,
                        &mut text,
                    );
                    aim.text = Some(text);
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
                        aim.text = Some(if t.plated_from(from) {
                            format!("{} · Front plate · 0 damage", self.title)
                        } else {
                            format!("{} · {chance}% hit", self.title)
                        });
                    }
                }
                _ => {
                    forecast(sim, memory, aim, cmd, &self.title);
                }
            }
        }
        if self.enabled {
            use sim::soldiers::Knack;
            match cmd {
                Command::Watch { .. } if actor.has_knack(Knack::Sentinel) => {
                    aim.knacks.push(Knack::Sentinel);
                    aim.text = Some(format!(
                        "{} · Sentinel · two reactions · ends turn",
                        self.title
                    ));
                }
                Command::Stabilise { .. } if actor.has_knack(Knack::Medic) => {
                    aim.knacks.push(Knack::Medic);
                    aim.text = Some(format!(
                        "{} · Medic · revive at {} HP",
                        self.title,
                        sim::soldiers::WAKE_HP
                    ));
                }
                Command::Evacuate { unit, civilian } => {
                    let count = 1 + b.usher_group(g, unit, civilian).len();
                    if count > 1 {
                        aim.knacks.push(Knack::Usher);
                        aim.text = Some(format!("{} · Usher · {count} civilians", self.title));
                    }
                }
                _ => {}
            }
        }
        if !self.enabled
            && self.mode().is_none()
            && let Err(e) = b.check(g, cmd)
        {
            aim.text = Some(format!("{}\n{}", self.title, explain(StepError::Battle(e))));
        }
    }
}

fn ap(units: u16) -> String {
    format!("{} AP", f32::from(units) / f32::from(UNITS_PER_AP))
}

fn item(sim: &BattleSim, memory: &FogMemory, actor: &Unit, cmd: Command) -> Item {
    let g = sim.state().grid();
    let b = sim.battle().unwrap();
    let attack = u16::from(ATTACK_AP) * UNITS_PER_AP;
    let shot = |mode: ShotMode| actor.weapon().map_or(0, |w| mode.cost_for(w, actor));
    let (name, cost) = match cmd {
        Command::Trial { order, .. } => (
            crate::trial::label(b.trial().map(|t| t.kind()), order),
            order.ap_units(),
        ),
        Command::Shove { .. } => ("Shove", SHOVE_AP * UNITS_PER_AP),
        Command::BreakRail { .. } => ("Break rail", attack),
        Command::ShootRail { .. } => ("Shoot rail", shot(ShotMode::Standard)),
        Command::Drop { to, .. } => (
            "Drop",
            if actor.pos().x != to.x && actor.pos().y != to.y {
                DIAGONAL_STEP_UNITS
            } else {
                STRAIGHT_STEP_UNITS
            },
        ),
        Command::Interact { at, .. } => {
            let name = if inspection::hidden_link(g, memory, at) {
                fixture_label(g.fixture(at).unwrap())
            } else {
                match g.device(at) {
                    Some(Device::Door) => {
                        if g.walk_door(at) {
                            "Open door"
                        } else {
                            "Close door"
                        }
                    }
                    Some(Device::Curtain) => {
                        if g.screened(at) {
                            "Open curtain"
                        } else {
                            "Draw curtain"
                        }
                    }
                    Some(Device::Bridge(q)) => {
                        if g.folded(q) {
                            "Extend bridge"
                        } else {
                            "Retract bridge"
                        }
                    }
                    Some(Device::Hatch(q)) => {
                        if g.folded(q) {
                            "Close hatch"
                        } else {
                            "Open hatch"
                        }
                    }
                    Some(Device::Shutoff(q)) => {
                        if g.switched(q) {
                            "Restore line"
                        } else {
                            "Isolate line"
                        }
                    }
                    _ => fixture_label(g.fixture(at).unwrap()),
                }
            };
            (name, INTERACT_AP * UNITS_PER_AP)
        }
        Command::Watch { .. } => ("Guard", shot(ShotMode::Standard)),
        Command::Delay { .. } => ("Delay turn", 0),
        Command::AttackPart { at, .. } => (
            if g.device(at).is_some() {
                "Strike fixture"
            } else {
                "Strike cover"
            },
            attack,
        ),
        Command::TerrainShot { .. } => ("Shoot part", shot(ShotMode::Standard)),
        Command::Attack { .. } => ("Melee", attack),
        Command::Evacuate { .. } => (
            "Evacuate",
            u16::from(sim::civilians::EVACUATE_AP) * UNITS_PER_AP,
        ),
        Command::Stabilise { .. } => ("Stabilise", sim::soldiers::STABILISE_AP * UNITS_PER_AP),
        Command::Move { to, .. } => (
            "Move",
            sim::battle::step_cost(g, actor.pos(), to).unwrap_or(0),
        ),
        _ => {
            let (_, _, mode) = cmd.unit_shot().expect("context action");
            (targeting::mode_name(mode), shot(mode))
        }
    };
    // Like the F shortcut, let the simulation resolve a blocked lift on
    // selection. A grey row would reveal an occupied landing through fog.
    let enabled = match b.check(g, cmd) {
        Ok(()) => true,
        Err(BattleError::Occupied | BattleError::Unavailable) if matches!(cmd, Command::Interact{at,..} if inspection::hidden_link(g,memory,at)) => {
            true
        }
        Err(BattleError::Occupied) => {
            matches!(cmd, Command::Interact { at, .. } if g.fixture(at) == Some(Fixture::Lift))
        }
        Err(_) => false,
    };
    let title = if let Some((_, id, mode)) = cmd.unit_shot() {
        let target = b.unit(id).expect("visible target");
        let chance = sim::ranged::shot_details(g, actor, target, mode)
            .filter(|_| {
                sim::ranged::sight(g, actor, sim::ranged::target_cell(g, actor, target)).is_ok()
            })
            .map_or_else(
                || "—".to_owned(),
                |(preview, _)| {
                    if preview.damage == 0 {
                        "Plate".to_owned()
                    } else {
                        format!("{}%", preview.chance)
                    }
                },
            );
        format!("{chance}   ·   {}", ap(cost))
    } else {
        format!(
            "{name}  ·  {}{}",
            ap(cost),
            if enabled { "" } else { "  ×" }
        )
    };
    Item {
        title,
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
                let cost = sim::battle::step_cost(g, prev, to)?;
                prev = to;
                Some(cost)
            })
            .sum::<Option<u16>>()?;
        Some(Item {
            title: format!("Move here  ·  {}", ap(cost)),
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
        if actor.weapon().is_some() {
            add(Command::ShootRail { unit, deck, to });
        }
        (
            format!("Rail  ·  {} HP", g.rail_hp(deck, to)),
            g.get(deck)?.owner,
        )
    } else if !memory.visible.contains(&at) && memory.knows(at) && g.get(at).is_some() {
        // Just as for a normal click, remembered cells only permit walking.
        // Never inspect a hidden occupant, device or current property details.
        items.push(walk()?);
        ("Remembered tile".to_owned(), None)
    } else if let Some(part) = g.get(at) {
        if !memory.visible.contains(&at) {
            return None;
        }
        let fixture = g.fixture(at);
        let device = g.device(at);
        let occupant = b.units().find(|u| u.occupies(at));
        let civilian = b.crowd().present().iter().any(|c| c.pos() == at);
        if fixture.is_some()
            && !matches!(device, Some(Device::Cart | Device::Barrel | Device::Locked))
        {
            add(Command::Interact { unit, at });
        }
        // Tab and model picking can focus a distant corner of an adjacent body.
        if let Some(enemy) = occupant.filter(|u| u.side() != actor.side())
            && actor.contact(g, enemy).is_some()
        {
            add(Command::Attack {
                unit,
                target: enemy.id(),
            });
        } else if let Some(cmd @ (Command::Stabilise { .. } | Command::Evacuate { .. })) =
            command_for_click(g, b, at)
        {
            add(cmd);
        }
        if let Some(u) = occupant
            && u.side() != Side::Squad
            && actor.weapon().is_some()
        {
            for shot in [ShotMode::Quick, ShotMode::Standard, ShotMode::Aimed] {
                add(shot.command(unit, u.id()));
            }
        }
        if near
            && occupant.is_none_or(|u| u.footprint() == sim::battle::Footprint::Single)
            && (occupant.is_some()
                || civilian
                || matches!(device, Some(Device::Cart | Device::Barrel)))
        {
            add(Command::Shove { unit, at });
        }
        if at == from {
            for order in b.trial().into_iter().flat_map(|w| w.actions(g, actor)) {
                add(Command::Trial { unit, order });
            }
            if actor.weapon().is_some() {
                add(Command::Watch { unit });
            }
            add(Command::Delay { unit });
        }
        if at == from
            && fixture != Some(Fixture::Lift)
            && let Some(c) = cross_level(sim)
        {
            add(c);
        }
        if g.targetable(at) && occupant.is_none() && !civilian {
            if near {
                add(Command::AttackPart { unit, at });
            }
            if actor.weapon().is_some() {
                add(Command::TerrainShot { unit, at });
            }
        }
        if occupant.is_none()
            && !civilian
            && let Some(order) = walk()
        {
            items.push(order);
        }
        let heading = match fixture {
            Some(Fixture::Device(Device::Cart)) => "Trolley",
            Some(Fixture::Device(Device::Barrel)) => "Gas barrel",
            Some(Fixture::Device(Device::Shelf(_))) => "Sliding shelves",
            Some(Fixture::Device(Device::Shutoff(_))) => "Utility control",
            Some(Fixture::Door) => "Shutter",
            Some(Fixture::Console { .. }) => "Console",
            Some(Fixture::Lift) => "Lift",
            Some(Fixture::Vent) => "Steam vent",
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
                if u.kind() == sim::battle::UnitKind::Bulwark {
                    "Bulwark 2×2   ·   E"
                } else if u.footprint() == sim::battle::Footprint::Square {
                    "Stoker 2×2   ·   E"
                } else if u.side() == Side::Squad {
                    "Agent"
                } else {
                    "Enemy"
                },
                u.id().0,
                u.hp()
            )
        } else if civilian {
            "Civilian".into()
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
    let owner = owner.map_or_else(
        || {
            format!(
                "{}  ·  {}, {}",
                hud::floor_label(sim.location(), Some(at.z)),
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
    let selected = items
        .iter()
        .position(|item| item.mode() == Some(mode))
        .or_else(|| items.iter().position(|item| item.enabled))
        .unwrap_or(0);
    Some(Choices {
        chosen: false,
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
    if forecast(sim, memory, aim, cmd, &i.title) && click {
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
    if let Command::Shove { unit, at } = command
        && let Some(actor) = b.unit(unit)
    {
        let suffix = if let Some(target) = b.units().find(|u| u.occupies(at)) {
            format!(
                "{}%",
                sim::battle::hit_chance(actor.pos(), at, target.facing())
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
            for event in events {
                use sim::events::Event;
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
            if let Command::Shove { at, .. } = command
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
        assert!(slide.title.contains("1 AP"));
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
