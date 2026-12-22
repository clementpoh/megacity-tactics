//! Tactical room tone. Only the interactive app installs the audio players.
//! Replays, render studies and headless tests don't need an output device.
mod synth;

use crate::{
    battle_view::{BattlePaused, BattleSim},
    lighting::{Disturbance, observe},
};
use bevy::{
    audio::{AddAudioSource, Volume},
    prelude::*,
};
use synth::Track;

pub struct AmbiencePlugin;

/// A single playback of the inspection lift's service recording.
#[derive(Resource)]
pub(crate) struct LiftCall;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::city::title::Preferences>()
            .add_audio_source::<Track>()
            .add_systems(
                Update,
                select
                    .pipe(mix)
                    .after(observe)
                    .after(crate::battle_view::advance_combat_playback),
            );
    }
}

#[derive(Component)]
struct Layer {
    track: Track,
    gain: f32,
}

#[allow(clippy::too_many_arguments)]
fn select(
    sim: Res<BattleSim>,
    paused: Option<Res<BattlePaused>>,
    keys: crate::controls::Keyboard,
    menu: Option<Res<crate::battle_view::Menu>>,
    title: Option<Res<crate::city::title::Menu>>,
    mut preferences: ResMut<crate::city::title::Preferences>,
    disturbance: Res<Disturbance>,
) -> Option<(Track, f32)> {
    if paused.is_none()
        && crate::battle_view::free(menu)
        && keys.pressed(crate::controls::Bind::Mute)
    {
        preferences.muted = !preferences.muted;
    }
    if preferences.muted {
        return None;
    }
    if title.is_some() {
        return Some((Track::Evening, 0.));
    }
    if paused.is_some() || sim.battle()?.outcome().is_some() {
        return None;
    }
    Some((Track::Room(sim.location()), disturbance.amount()))
}

fn mix(
    In(selection): In<Option<(Track, f32)>>,
    mut commands: Commands,
    call: Option<Res<LiftCall>>,
    combat: Option<Res<crate::models::motion::CombatPlayback>>,
    mut assets: ResMut<Assets<Track>>,
    time: Res<Time>,
    mut playing: Query<(Entity, &mut Layer, Option<&mut AudioSink>)>,
) {
    if selection.is_some() && combat.is_some_and(|c| c.fist_contact) {
        commands.spawn((
            AudioPlayer(assets.add(Track::Fist)),
            PlaybackSettings::DESPAWN,
        ));
    }
    if call.is_some() {
        commands.remove_resource::<LiftCall>();
        if selection.is_some() {
            commands.spawn((
                AudioPlayer(assets.add(Track::LiftCall)),
                PlaybackSettings::DESPAWN,
            ));
        }
    }
    let mut wanted =
        selection.map(|(room, amount)| [(room, 1. - 0.64 * amount), (Track::Chorus, amount)]);
    for (entity, mut layer, sink) in &mut playing {
        let target = wanted
            .iter_mut()
            .flatten()
            .find(|(track, _)| *track == layer.track)
            .map_or(0., |(_, gain)| std::mem::take(gain));
        let step = time.delta_secs() * if target == 0. { 3. } else { 1.25 };
        layer.gain += (target - layer.gain).clamp(-step, step);
        if target == 0. && layer.gain == 0. {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(layer.gain));
        }
    }
    for (track, gain) in wanted.into_iter().flatten() {
        if gain > 0. {
            commands.spawn((
                Layer { track, gain: 0. },
                AudioPlayer(assets.add(track)),
                PlaybackSettings::ONCE.with_volume(Volume::Linear(0.)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_view::UnitMarker;
    use sim::prototype_map::prototype_state;

    #[test]
    fn sound_fades_and_cleans_up_without_an_output_device() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        let sim = BattleSim::new(prototype_state());
        let battle = sim.battle().unwrap();
        let silt = battle
            .unit_ids()
            .into_iter()
            .filter_map(|id| battle.unit(id))
            .find(|u| u.kind().is_horror())
            .unwrap();
        let marker = app
            .world_mut()
            .spawn((UnitMarker(silt.id(), silt.pos()), Visibility::Hidden))
            .id();
        app.insert_resource(time)
            .insert_resource(sim)
            .init_resource::<crate::city::title::Preferences>()
            .init_resource::<Disturbance>()
            .init_resource::<Assets<Track>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (observe, select.pipe(mix)).chain());
        let mut layers = app.world_mut().query::<&Layer>();
        for _ in 0..12 {
            app.update();
        }
        assert_eq!(layers.single(app.world()).unwrap().gain, 1.);
        app.world_mut()
            .entity_mut(marker)
            .insert(Visibility::Inherited);
        for _ in 0..15 {
            app.update();
        }
        assert_eq!(layers.iter(app.world()).count(), 2);
        for expected in [0, 2] {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(crate::controls::Bind::Mute.default_key());
            app.update();
            assert_eq!(layers.iter(app.world()).count(), 2);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
            for _ in 0..5 {
                app.update();
            }
            assert_eq!(layers.iter(app.world()).count(), expected);
        }
        assert_eq!(layers.iter(app.world()).count(), 2);
        app.world_mut().insert_resource(BattlePaused);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(layers.iter(app.world()).count(), 0);
    }
}
