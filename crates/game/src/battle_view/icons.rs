//! Tactical pictograms. One white mask shared by menus, shortcuts and the HUD.
use crate::controls::Bind;
use bevy::prelude::*;
use sim::ranged::ShotMode;

// Row-major order in art/ui/tactical.svg. The test checks each named cell.
macro_rules! sheet {
    ($($name:ident),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Icon { $($name),+ }

        #[cfg(test)]
        const CELLS: &[Icon] = &[$(Icon::$name),+];
    };
}

sheet! {
    Quick,
    Standard,
    Aimed,
    Guard,
    NextTarget,
    PreviewSight,
    DelayTurn,
    EndTurn,
    Move,
    FaceLeft,
    FaceRight,
    Stairs,
    RideLift,
    Drop,
    Shove,
    Melee,
    Stabilise,
    PullBack,
    PickUp,
    SetDown,
    EvacuatePatient,
    Evacuate,
    DirectCivilians,
    ExtractAgent,
    StrikeCover,
    StrikeFixture,
    ShootPart,
    BreakRail,
    ShootRail,
    ForceShot,
    UseFixture,
    UseConsole,
    OpenDoor,
    CloseDoor,
    OpenShutter,
    UseKeypad,
    OpenCurtain,
    DrawCurtain,
    OpenHatch,
    CloseHatch,
    ExtendBridge,
    RetractBridge,
    SlideShelves,
    ReleaseLoad,
    PurgeSteam,
    OpenHydrant,
    DrainSpills,
    IsolateLine,
    RestoreLine,
    ToggleLine,
    ToggleBridge,
    ToggleHatch,
    CollectRegister,
    ToAmarant,
    ToPanorama,
    NextObjective,
    FocusAgent,
    FloorUp,
    FloorDown,
    AutoCutaway,
    Pan,
    RotateLeft,
    RotateRight,
    SteadyLight,
    ZoomIn,
    ZoomOut,
    Controls,
    CombatLog,
    OlderEntries,
    NewerEntries,
    Mute,
    Confirm,
    Subdue,
    Restrain,
    Sidearm,
    Kneel,
    Stand,
    ThrowCanister,
    PlaceCharge,
    Overview,
    Reload,
    Tonic,
    GagOrder,
    FlyDrone,
    ChalkDoor,
    Stun,
    TurnKey,
    Seal,
    Project,
    Litany,
    Cut,
    Leap,
}

impl Icon {
    pub fn rect(self) -> Rect {
        // 2× menu resolution with two clear pixels around each cell.
        let index = self as usize;
        let min = Vec2::new((index % 8) as f32, (index / 8) as f32) * 44. + 2.;
        Rect::from_corners(min, min + 40.)
    }

    pub fn mode(mode: ShotMode) -> Self {
        match mode {
            ShotMode::Quick => Self::Quick,
            ShotMode::Standard => Self::Standard,
            ShotMode::Aimed => Self::Aimed,
            ShotMode::Sidearm => Self::Sidearm,
        }
    }

    pub fn binding(bind: Bind) -> Option<Self> {
        use Bind::*;
        Some(match bind {
            Use => Self::UseFixture,
            Shove => Self::Shove,
            Cross => Self::Stairs,
            Delay => Self::DelayTurn,
            Watch => Self::Guard,
            Kneel => Self::Kneel,
            End => Self::EndTurn,
            Left => Self::FaceLeft,
            Right => Self::FaceRight,
            Quick => Self::Quick,
            Standard => Self::Standard,
            Aimed => Self::Aimed,
            Sidearm => Self::Sidearm,
            Fire => Self::ForceShot,
            Sight => Self::PreviewSight,
            Target => Self::NextTarget,
            Focus => Self::FocusAgent,
            Objective => Self::NextObjective,
            Up | UpAlt => Self::FloorUp,
            Down | DownAlt => Self::FloorDown,
            Floors | Auto => Self::AutoCutaway,
            North | South | West | East | NorthAlt | SouthAlt | WestAlt | EastAlt => Self::Pan,
            RotateLeft => Self::RotateLeft,
            RotateRight => Self::RotateRight,
            ZoomIn => Self::ZoomIn,
            ZoomOut => Self::ZoomOut,
            Overview => Self::Overview,
            Help => Self::Controls,
            Log => Self::CombatLog,
            Older => Self::OlderEntries,
            Newer => Self::NewerEntries,
            Mute => Self::Mute,
            Steady => Self::SteadyLight,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{CompressedImageFormats, ImageType};

    #[test]
    fn every_battle_binding_has_a_symbol() {
        for &b in Bind::ALL {
            assert_eq!(
                Icon::binding(b).is_some(),
                b.scope() == crate::controls::Scope::Battle,
                "{b:?}"
            );
        }
    }

    #[test]
    fn sheet_matches_the_named_vectors_and_has_clear_gutters() {
        let svg = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../art/ui/tactical.svg"
        ));
        let image = Image::from_buffer(
            include_bytes!("../../assets/ui/tactical.png"),
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            default(),
            default(),
        )
        .unwrap();
        assert_eq!(image.width(), 352);
        assert_eq!(image.height(), CELLS.len().div_ceil(8) as u32 * 44);
        assert_eq!(svg.matches("<g id=").count(), CELLS.len());
        let pixels = image.data.as_ref().unwrap();
        for &icon in CELLS {
            let min = icon.rect().min.as_uvec2();
            assert!(svg.contains(&format!(
                r#"<g id="{icon:?}" transform="translate({} {}) "#,
                min.x, min.y
            )));
            let mut visible = false;
            for y in 0..44 {
                for x in 0..44 {
                    let offset = (min.y + y - 2) * image.width() + min.x + x - 2;
                    let alpha = pixels[offset as usize * 4 + 3];
                    visible |= alpha > 128;
                    if !(2..42).contains(&x) || !(2..42).contains(&y) {
                        assert_eq!(alpha, 0, "{icon:?} bleeds outside its cell");
                    }
                }
            }
            assert!(visible, "{icon:?} is empty");
        }
    }
}
