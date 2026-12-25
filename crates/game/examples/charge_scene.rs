//! Plays a mission against the Old Garrison until their charge is set, or has gone off, to
//! check how it looks by eye (ADR 0053):
//!   cargo run -p megacity-tactics --example charge_scene -- <output-dir> set
//! The other key is `bang`.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::camera::CameraTarget;
use sim::battle::{Battle, Command, Side};
use sim::city::{Campaign, MissionPlan};
use sim::grid::GridPos;
use sim::path::find_path;
use sim::replay::{self, SimState, apply};

#[derive(Resource)]
struct Out(String);

/// The squad walks towards the nearest of them, and waits once anything solid is beside it.
fn order(state: &SimState, battle: &Battle) -> Command {
    let done = Command::EndTurn;
    let Some(me) = battle.active().and_then(|id| battle.unit(id)) else {
        return done;
    };
    let grid = state.grid();
    let solid = |p: GridPos| grid.get(p).is_some_and(|part| part.blocks());
    let gap = |p: GridPos| p.x.abs_diff(me.pos().x) + p.y.abs_diff(me.pos().y);
    let them = battle.units().filter(|u| u.side() == Side::Enemy);
    let Some(at) = them.map(|u| u.pos()).min_by_key(|&p| gap(p)) else {
        return done;
    };
    if gap(at) < 8 && sim::grid::neighbours_on_level(me.pos()).any(solid) {
        return done;
    }
    let path = find_path(grid, me.pos(), at, |p| p != at && !battle.grid_free(p));
    let step = path.and_then(|p| p.steps.first().copied());
    step.filter(|&to| battle.grid_free(to))
        .map_or(done, |to| Command::Move { unit: me.id(), to })
}

/// Play one mission. `None` if nobody set a charge.
fn play(plan: MissionPlan, bang: bool) -> Option<(SimState, GridPos)> {
    let mut state = plan.start();
    let mut set = None;
    for _ in 0..400 {
        let battle = state.battle()?;
        if battle.outcome().is_some() {
            return None;
        }
        let active = battle.active().and_then(|id| battle.unit(id))?;
        let ours = active.side() != Side::Enemy;
        match battle.charges().iter().find(|c| c.theirs) {
            Some(charge) => set = Some(charge.at),
            None if set.is_some() => return set.map(|at| (state, at)),
            None => {}
        }
        if let Some(at) = set.filter(|_| ours && !bang) {
            return Some((state, at));
        }
        let command = if ours {
            order(&state, battle)
        } else {
            let plan = sim::enemy_ai::plan_turn(state.grid(), battle);
            plan.first().copied().unwrap_or(Command::EndTurn)
        };
        if apply(&mut state, &replay::Command::Battle(command)).is_err() {
            let _ = apply(&mut state, &replay::Command::Battle(Command::EndTurn));
        }
    }
    None
}

fn scene(bang: bool) -> (SimState, GridPos) {
    let (mut campaign, _) = Campaign::prototype();
    for _ in 0..90 {
        for d in campaign.districts() {
            let plan = campaign.clone().launch(d.id).ok().filter(|p| p.breach);
            if let Some(found) = plan.and_then(|plan| play(plan, bang)) {
                return found;
            }
        }
        campaign.wait().expect("another day");
    }
    panic!("nobody set a charge");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let key = args.next().unwrap_or_else(|| "set".into());
    let (state, at) = scene(key == "bang");
    println!("{key}: {at:?}");
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MapViewPlugin {
            grid: state.grid().clone(),
            focus: (f32::from(at.x), f32::from(at.y)),
        })
        .add_plugins(BattlePlugin {
            state,
            enemy_delay: std::time::Duration::from_secs(600),
        })
        .insert_resource(Out(format!("{out}/{key}")))
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .run();
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut camera: ResMut<CameraTarget>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        60 => shoot(&mut commands, &out.0, "1-play"),
        61 => camera.rig.zoom(-14.),
        90 => shoot(&mut commands, &out.0, "2-near"),
        100 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn shoot(commands: &mut Commands, out: &str, name: &str) {
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{out}-{name}.png")));
}
