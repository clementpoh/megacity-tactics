//! Which level the player is looking at.
//!
//! This is presentation state, not game state: it never changes the map and nothing
//! in the rules depends on it, so it lives in the game crate, not `sim` (ADR 0006).

use bevy::prelude::Vec3;
use sim::{grid::GridPos, sites::Area};

/// World units per tactical level. Grid distances, AP and sight stay in cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Storey {
    #[default]
    Domestic,
    Workplace,
    Industrial,
    Hall,
    Monumental,
}
impl Storey {
    pub(crate) const ALL: [Self; 5] = [
        Self::Domestic,
        Self::Workplace,
        Self::Industrial,
        Self::Hall,
        Self::Monumental,
    ];
    pub fn for_area(area: Area) -> Self {
        use Area::*;
        match area {
            Residence | Shop | Market => Self::Domestic,
            Hospital | Offices | Archives | Laboratory | Security | Detention => Self::Workplace,
            Factory | Tunnels | Excavation | Treatment | Substation | Vault | Transmission
            | Control => Self::Industrial,
            Banking | Concourse | Observatory | Glasshouse | Beds | Plaza | Reservoir
            | Aqueduct | Access | Studio | Halls => Self::Hall,
            Assembly | Nave => Self::Monumental,
        }
    }
    pub fn rise(self) -> f32 {
        match self {
            Self::Domestic => 1.6,
            Self::Workplace => 1.8,
            Self::Industrial => 2.2,
            Self::Hall => 2.5,
            Self::Monumental => 3.5,
        }
    }
    pub(crate) const TREAD_ANGLE: f32 = std::f32::consts::TAU / 16.;
    pub(crate) const STAIR_RADIUS: f32 = 0.274;
    pub(crate) fn stair_rotation(self) -> f32 {
        // The last half turn rises through the opening toward positive Z.
        (4. - self.steps() as f32) * Self::TREAD_ANGLE
    }

    pub(crate) fn steps(self) -> usize {
        (self.rise() * 10.).round() as usize
    }
    pub fn base(self, z: u8) -> f32 {
        f32::from(z) * self.rise()
    }
    pub fn floor(self, z: u8) -> f32 {
        self.base(z) + 0.2
    }
    pub fn centre(self, p: GridPos) -> Vec3 {
        Vec3::new(
            f32::from(p.x) + 0.5,
            self.base(p.z) + 0.6,
            f32::from(p.y) + 0.5,
        )
    }
}

/// The level the camera is showing. Levels run from 0 (ground) up to `levels - 1`.
///
/// Holding a `LevelView` means the level is always in range for the map it was made
/// for: the only ways to change it are `new`, `at`, `up` and `down`, and all of them clamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelView {
    focus: Option<u8>,
    levels: u8,
}

impl LevelView {
    /// Start on the top level, so the whole map is visible at first.
    ///
    /// # Panics
    /// Does not panic. A map with no levels gives a view with `level` 0; callers
    /// should not build one (grids always have at least one level in practice).
    pub fn new(levels: u8) -> Self {
        Self {
            focus: None,
            levels,
        }
    }

    pub fn at(self, level: u8) -> Self {
        Self {
            focus: Some(level.min(self.levels.saturating_sub(1))),
            ..self
        }
    }

    pub fn level(self) -> u8 {
        self.focus.unwrap_or(self.levels.saturating_sub(1))
    }

    pub fn automatic(self) -> Self {
        Self::new(self.levels)
    }

    pub fn focused_level(self) -> Option<u8> {
        self.focus
    }

    /// Move one level up (toward the sky). Stops at the top level.
    pub fn up(self) -> Self {
        self.at(self.level().saturating_add(1))
    }

    /// Move one level down (toward the ground). Stops at level 0.
    pub fn down(self) -> Self {
        self.at(self.level().saturating_sub(1))
    }

    /// Whether a cell on `cell_level` should be drawn. Levels above the view are
    /// hidden so the player can see down into the map; levels at or below it show.
    pub fn shows(self, cell_level: u8) -> bool {
        cell_level <= self.level()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_on_the_top_level() {
        assert_eq!(LevelView::new(2).level(), 1);
    }

    #[test]
    fn up_and_down_move_one_level() {
        let v = LevelView::new(3); // top level is 2
        assert_eq!(v.down().level(), 1);
        assert_eq!(v.down().down().level(), 0);
    }

    #[test]
    fn up_stops_at_the_top_level() {
        let v = LevelView::new(2);
        assert_eq!(v.up().level(), 1);
    }

    #[test]
    fn down_stops_at_ground() {
        let v = LevelView::new(2).down().down();
        assert_eq!(v.level(), 0);
    }

    #[test]
    fn shows_levels_at_or_below_the_view_only() {
        let v = LevelView::new(3).down(); // view on level 1
        assert!(v.shows(0));
        assert!(v.shows(1));
        assert!(!v.shows(2));
    }
}
