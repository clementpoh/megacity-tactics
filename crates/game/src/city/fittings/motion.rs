//! Moving subassemblies share the fitting's local origin.
//! The parent owns fog, level visibility and destruction.
use super::*;
use crate::{
    CellPos, MapAssets, battle_view::UnitMarker, fog::FogMemory, models::motion::WalkMotion,
};

#[derive(Component)]
pub(crate) enum Moving {
    Fitting(Piece),
    Irrigation,
    TeaSteam(u8),
    Scale(market::ScalePart),
}

pub(super) const TRAVEL: f32 = 0.25;

const SWAY: f32 = 0.061;
const GUST: f32 = 0.32;
const TILT: f32 = 0.027;
#[cfg(test)]
pub(super) const MAX_BEND: f32 = SWAY * (1. + GUST) + TILT;

impl Moving {
    fn pose(&self, p: GridPos, t: f32) -> Transform {
        let phase = 0.63 * f32::from(p.x) + 0.38 * f32::from(p.y);
        let piece = match *self {
            Self::Fitting(piece) => piece,
            Self::Irrigation => return glasshouse::drip(t + phase),
            Self::Scale(part) => {
                return part.pose(
                    0.88 + 0.026 * (t * 3.4).sin(),
                    0.979 + 0.017 * (t * 2.1).sin(),
                );
            }
            Self::TeaSteam(i) => return residence::steam(i, t),
        };
        match piece {
            Fern | Planter => {
                let gust = (1.7 * t - phase).sin() + GUST * (3.2 * t - phase).sin();
                let pivot = up(if piece == Fern {
                    plants::FERN_PIVOT
                } else {
                    plants::PLANTER_PIVOT
                });
                let bend = Quat::from_rotation_z(SWAY * gust)
                    * Quat::from_rotation_x(TILT * (t + phase).sin());
                Transform::from_translation(pivot - bend * pivot).with_rotation(bend)
            }
            BondPress => reserve::stamp(t),
            Typewriter => reserve::carriage(t),
            CustodyBox => reserve::rattle(t),
            SlideBench => amarant::index(t),
            SeedTray => amarant::sway(t),
            WeddingPress => depths::stroke(t),
            FreightCrate => depths::swing(t),
            ShiftMeter => wellspring::reading(t),
            // The intake hand trembles just above the red zero.
            WaterGauge => Transform::from_rotation(Quat::from_rotation_y(
                -2.15 + 0.118 * (t * 1.7).sin() + 0.017 * (t * 9.).sin(),
            )),
            MaskedCamera => panorama::pan(t),
            SignalRack => panorama::music(t),
            Machine => Transform::from_rotation(Quat::from_rotation_y(phase + 3.5 * t)),
            Press => Transform::from_translation(up(
                -0.078 * (0.5 + 0.5 * (3. * t + phase).cos()).powi(3)
            )),
            Rollers | ParcelTable => Transform::from_xyz(TRAVEL * (1.5 * t + phase).sin(), 0., 0.),
            _ => Transform::IDENTITY,
        }
    }
}

pub(crate) fn animate(
    time: Res<Time>,
    memory: Option<Res<FogMemory>>,
    cells: Query<(&CellPos, &Visibility)>,
    mut parts: Query<(&ChildOf, &Moving, &mut Transform)>,
) {
    for (parent, motion, mut pose) in &mut parts {
        let Ok((cell, visibility)) = cells.get(parent.parent()) else {
            continue;
        };
        if *visibility != Visibility::Hidden
            && memory.as_ref().is_none_or(|f| f.visible.contains(&cell.0))
        {
            *pose = motion.pose(cell.0, time.elapsed_secs());
        }
    }
}

#[derive(Component)]
pub(crate) struct Platform;

// The moving deck belongs to the passenger, so a descent stays visible as
// the level changes. Both stationary sockets remain attached to the map.
pub(crate) fn lifts(
    mut commands: Commands,
    assets: Res<MapAssets>,
    riders: Query<(Entity, &WalkMotion, Option<&Children>), With<UnitMarker>>,
    platforms: Query<(), With<Platform>>,
) {
    for (entity, walk, children) in &riders {
        let platform = children
            .into_iter()
            .flatten()
            .find(|id| platforms.contains(**id));
        match (walk.riding_lift(), platform) {
            (true, None) => {
                commands.spawn((
                    ChildOf(entity),
                    Platform,
                    Name::new("Lift carriage"),
                    Mesh3d(assets.fittings.models[&LiftPad].clone()),
                    MeshMaterial3d(assets.fittings.palette.piece(Skin::Steel)),
                    Transform::from_xyz(0., -0.6, 0.),
                ));
            }
            (false, Some(&id)) => commands.entity(id).despawn(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_parts_hold_their_pivots_and_freeze_out_of_sight() {
        let mut app = App::new();
        let pos = GridPos { x: 3, y: 4, z: 0 };
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(750));
        let mut memory = FogMemory::default();
        memory.visible.insert(pos);
        app.insert_resource(memory)
            .insert_resource(time)
            .add_systems(Update, animate);
        let cell = app
            .world_mut()
            .spawn((CellPos(pos), Visibility::Inherited))
            .id();
        let ids = [
            Moving::Fitting(Fern),
            Moving::Fitting(Planter),
            Moving::Fitting(Press),
            Moving::Fitting(WaterGauge),
            Moving::Fitting(BondPress),
            Moving::Fitting(Typewriter),
            Moving::Fitting(CustodyBox),
            Moving::Fitting(SlideBench),
            Moving::Fitting(SeedTray),
            Moving::Fitting(WeddingPress),
            Moving::Fitting(FreightCrate),
            Moving::Fitting(ShiftMeter),
            Moving::Fitting(MaskedCamera),
            Moving::Fitting(SignalRack),
            Moving::Fitting(Machine),
            Moving::Fitting(Rollers),
            Moving::Fitting(ParcelTable),
            Moving::Irrigation,
            Moving::TeaSteam(0),
            Moving::Scale(market::ScalePart::Needle),
            Moving::Scale(market::ScalePart::Receipt),
        ]
        .map(|motion| {
            app.world_mut()
                .spawn((ChildOf(cell), motion, Transform::IDENTITY))
                .id()
        });
        app.update();
        let poses = |app: &App| ids.map(|id| *app.world().get::<Transform>(id).unwrap());
        let first = poses(&app);
        assert!(first.iter().all(|pose| *pose != Transform::IDENTITY));
        for (pose, pivot) in first.iter().zip([up(0.46), up(0.53)]) {
            assert!(pose.transform_point(pivot).distance(pivot) < 0.00001);
        }
        app.world_mut().resource_mut::<FogMemory>().visible.clear();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(1));
        app.update();
        assert_eq!(poses(&app), first);
        app.world_mut()
            .resource_mut::<FogMemory>()
            .visible
            .insert(pos);
        app.update();
        for (resumed, frozen) in poses(&app).into_iter().zip(first) {
            assert_ne!(resumed, frozen);
        }
    }
}
