//! Photograph the running miniature without advancing the campaign.
use super::*;
use bevy::camera::visibility::VisibilitySystems;
use megacity_tactics::city::CityPanel;

pub(super) fn setup(app: &mut App) {
    app.add_plugins(CityPlugin)
        .add_systems(
            PostUpdate,
            hide_cards.before(VisibilitySystems::VisibilityPropagate),
        )
        .add_systems(
            PostUpdate,
            reel.after(TransformSystems::Propagate)
                .before(VisibilitySystems::UpdateFrusta),
        );
}

fn hide_cards(mut panels: Query<&mut Visibility, Added<CityPanel>>) {
    for mut v in &mut panels {
        *v = Visibility::Hidden;
    }
}

fn reel(
    mut frame: Local<usize>,
    mut camera: Single<(&mut GlobalTransform, &RenderTarget), With<Camera3d>>,
    mut commands: Commands,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let Some(n) = frame.checked_sub(45) else {
        return;
    };
    let v = Vec3::new;
    let (eye, focus) = match n {
        0..120 => {
            let t = n as f32 / 120.;
            (
                v(8.8 - 4.8 * t, 5.4 - 0.75 * t, 11.7),
                v(3.9 + 1.6 * t, 2.1, 4.9),
            )
        }
        120..240 => {
            let t = (n - 120) as f32 / 120.;
            (v(-13.7 + 5.1 * t, 6.4 + t, 10.7), v(-10.4, 2.0, 1.45))
        }
        240..420 => {
            let t = (n - 240) as f32 / 179.;
            let a = 0.42 * (1. - t);
            let r = 21. + 13.6 * t;
            (
                v(r * a.sin(), 8.2 + 5.97 * t, r * a.cos()),
                v(0., 3.56 - 1.89 * t, 1.),
            )
        }
        _ => {
            if pending.is_empty() {
                exit.write(AppExit::Success);
            }
            return;
        }
    };
    // Only override the photographic camera after the normal city systems run.
    let mut pose = Transform::from_translation(eye).looking_at(focus, Vec3::Y);
    pose.translation.x += camera.0.translation().x;
    *camera.0 = pose.into();
    capture(&mut commands, camera.1, &out, n);
}
