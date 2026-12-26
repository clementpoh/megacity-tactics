//! Player preferences that outlast a mission, kept in `saves/settings.json` beside the key
//! bindings. They change only what is shown and how fast, never a rule or a journal.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// How fast enemy turns play out. A shot the squad can see is always shown in full.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum EnemySpeed {
    #[default]
    Normal,
    Fast,
    Instant,
}

impl EnemySpeed {
    pub fn title(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Fast => "Fast",
            Self::Instant => "Instant",
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Normal => Self::Fast,
            Self::Fast => Self::Instant,
            Self::Instant => Self::Normal,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Resource, Serialize)]
#[serde(default)]
pub struct Settings {
    pub enemy_speed: EnemySpeed,
    /// Glide to each agent's turn, and to enemy actions in sight.
    pub camera_follow: bool,
    /// Pan when the pointer rests on the window edge.
    pub edge_scroll: bool,
    /// Camera pan speed: 0 slow, 1 normal, 2 fast.
    pub pan_speed: u8,
    /// Camera ease speed: 0 slow, 1 normal, 2 fast.
    pub ease_speed: u8,
    /// Where changes are saved. A session without a file keeps them in memory.
    #[serde(skip)]
    file: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enemy_speed: EnemySpeed::Normal,
            camera_follow: true,
            edge_scroll: false,
            pan_speed: 1,
            ease_speed: 1,
            file: None,
        }
    }
}

impl Settings {
    /// Read the file. A missing file is a first run and gives the defaults. An unreadable one
    /// also gives them, with the reason, and is left alone until the player changes a setting.
    pub fn load(file: PathBuf) -> (Self, Option<String>) {
        let (read, problem) = match std::fs::read(&file) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(settings) => (settings, None),
                Err(e) => (Self::default(), Some(e.to_string())),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Self::default(), None),
            Err(e) => (Self::default(), Some(e.to_string())),
        };
        let file = Some(file);
        (Self { file, ..read }, problem)
    }

    pub(crate) fn next_speed(&mut self) {
        self.enemy_speed = self.enemy_speed.next();
        self.save();
    }

    pub(crate) fn toggle_follow(&mut self) {
        self.camera_follow = !self.camera_follow;
        self.save();
    }

    pub(crate) fn toggle_edge(&mut self) {
        self.edge_scroll = !self.edge_scroll;
        self.save();
    }

    pub(crate) fn next_pan(&mut self) {
        self.pan_speed = (self.pan_speed + 1) % 3;
        self.save();
    }

    pub(crate) fn next_ease(&mut self) {
        self.ease_speed = (self.ease_speed + 1) % 3;
        self.save();
    }

    pub fn pan_scale(&self) -> f32 {
        match self.pan_speed {
            0 => 0.6,
            2 => 1.5,
            _ => 1.0,
        }
    }

    pub fn ease_scale(&self) -> f32 {
        match self.ease_speed {
            0 => 0.6,
            2 => 1.5,
            _ => 1.0,
        }
    }

    pub fn speed_title(step: u8) -> &'static str {
        match step {
            0 => "Slow",
            2 => "Fast",
            _ => "Normal",
        }
    }

    /// The change holds for this session even when the file cannot be written.
    fn save(&self) {
        let Some(file) = &self.file else { return };
        if let Err(e) = crate::saves::write_json(file, self) {
            warn!("Cannot save {}: {e}", file.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_restart_and_a_damaged_file() {
        let dir = std::env::temp_dir().join(format!("daymark-settings-{}", std::process::id()));
        let file = dir.join("settings.json");
        let (mut settings, problem) = Settings::load(file.clone());
        assert!(problem.is_none() && settings.camera_follow);
        settings.next_speed();
        settings.toggle_follow();
        settings.toggle_edge();
        settings.next_pan();
        let (again, problem) = Settings::load(file.clone());
        assert!(problem.is_none() && !again.camera_follow && again.edge_scroll);
        assert_eq!(again.enemy_speed, EnemySpeed::Fast);
        assert_eq!(again.pan_speed, 2);
        std::fs::write(&file, "{").unwrap();
        let (damaged, problem) = Settings::load(file);
        assert!(problem.is_some() && damaged.camera_follow);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
