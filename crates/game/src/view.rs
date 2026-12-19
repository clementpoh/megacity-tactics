//! Which level the player is looking at.
//!
//! This is presentation state, not game state: it never changes the map and nothing
//! in the rules depends on it, so it lives in the game crate, not `sim` (ADR 0006).

/// The level the camera is showing. Levels run from 0 (ground) up to `levels - 1`.
///
/// Holding a `LevelView` means the level is always in range for the map it was made
/// for: the only ways to change it are `new`, `at`, `up` and `down`, and all of them clamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelView {
    level: u8,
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
            level: levels.saturating_sub(1),
            levels,
        }
    }

    pub fn at(self, level: u8) -> Self {
        Self {
            level: level.min(self.levels.saturating_sub(1)),
            ..self
        }
    }

    pub fn level(self) -> u8 {
        self.level
    }

    /// Move one level up (toward the sky). Stops at the top level.
    pub fn up(self) -> Self {
        Self {
            level: self
                .level
                .saturating_add(1)
                .min(self.levels.saturating_sub(1)),
            ..self
        }
    }

    /// Move one level down (toward the ground). Stops at level 0.
    pub fn down(self) -> Self {
        Self {
            level: self.level.saturating_sub(1),
            ..self
        }
    }

    /// Whether a cell on `cell_level` should be drawn. Levels above the view are
    /// hidden so the player can see down into the map; levels at or below it show.
    pub fn shows(self, cell_level: u8) -> bool {
        cell_level <= self.level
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
