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
    /// Where changes are saved. A session without a file keeps them in memory.
    #[serde(skip)]
    file: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enemy_speed: EnemySpeed::Normal,
            camera_follow: true,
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
        let (again, problem) = Settings::load(file.clone());
        assert!(problem.is_none() && !again.camera_follow);
        assert_eq!(again.enemy_speed, EnemySpeed::Fast);
        std::fs::write(&file, "{").unwrap();
        let (damaged, problem) = Settings::load(file);
        assert!(problem.is_some() && damaged.camera_follow);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
