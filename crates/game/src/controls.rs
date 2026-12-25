//! Physical keyboard bindings. Only commands enter mission journals.
use bevy::{ecs::system::SystemParam, prelude::*};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Battle,
    City,
    Menu,
}

macro_rules! bindings {
    ($($scope:ident { $($name:ident: $key:ident => $text:literal,)* })*) => {
        #[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialOrd, Ord, PartialEq, Eq)]
        pub enum Bind { $($($name,)*)* }
        impl Bind {
            pub const ALL: &'static [Self] = &[$($(Self::$name,)*)*];
            pub fn default_key(self) -> KeyCode { match self { $($(Self::$name => KeyCode::$key,)*)* } }
            pub fn title(self) -> &'static str { match self { $($(Self::$name => $text,)*)* } }
            pub fn scope(self) -> Scope { match self { $($(Self::$name => Scope::$scope,)*)* } }
        }
    }
}
bindings! {
    Battle {
        Use: KeyF => "Use fixture",
        Shove: KeyR => "Shove · hold + click",
        Cross: KeyX => "Stairs or lift",
        Delay: KeyT => "Delay turn",
        Watch: KeyG => "Guard",
        Kneel: KeyK => "Kneel or stand",
        End: Space => "End turn",
        Left: KeyQ => "Face left",
        Right: KeyE => "Face right",
        Quick: Digit1 => "Quick",
        Standard: Digit2 => "Standard",
        Aimed: Digit3 => "Aimed",
        Sidearm: Digit4 => "Sidearm",
        Fire: ShiftLeft => "Force shot · hold + click",
        Sight: AltLeft => "Preview sight · hold",
        Target: Tab => "Next visible enemy",
        Focus: KeyY => "Focus agent",
        Objective: KeyO => "Next objective",
        Up: PageUp => "Floor up",
        Down: PageDown => "Floor down",
        UpAlt: Comma => "Floor up · alternate",
        DownAlt: Period => "Floor down · alternate",
        Floors: ControlLeft => "Floors · hold + wheel",
        Auto: Home => "Auto cutaway",
        North: KeyW => "Pan up",
        South: KeyS => "Pan down",
        West: KeyA => "Pan left",
        East: KeyD => "Pan right",
        NorthAlt: ArrowUp => "Pan up · alternate",
        SouthAlt: ArrowDown => "Pan down · alternate",
        WestAlt: ArrowLeft => "Pan left · alternate",
        EastAlt: ArrowRight => "Pan right · alternate",
        RotateLeft: KeyZ => "Rotate left",
        RotateRight: KeyC => "Rotate right",
        ZoomIn: Equal => "Zoom in",
        ZoomOut: Minus => "Zoom out",
        Overview: KeyM => "Map overview",
        Help: KeyH => "Controls",
        Log: KeyL => "Combat log",
        Older: BracketLeft => "Older entries",
        Newer: BracketRight => "Newer entries",
        Mute: KeyV => "Mute",
        Steady: KeyN => "Steady lighting",
    }
    City {
        Office: KeyB => "Headquarters",
        Mail: KeyM => "Mail",
        Incident: KeyI => "Incident file",
        Landmarks: KeyL => "Landmarks",
        Equipment: KeyE => "Equipment",
        Buy: KeyP => "Buy an item",
        Kits: KeyK => "Saved kits",
        DropKit: KeyX => "Delete a kit",
        Wait: Space => "Wait a day",
        Previous: ArrowLeft => "Previous page",
        Next: ArrowRight => "Next page",
        Above: ArrowUp => "Slot or card above",
        Below: ArrowDown => "Slot or card below",
        One: Digit1 => "District 1 / suppress",
        Two: Digit2 => "District 2 / selective",
        Three: Digit3 => "District 3 / publish",
        Four: Digit4 => "District 4",
        Five: Digit5 => "District 5",
        Six: Digit6 => "District 6",
        Seven: Digit7 => "District 7",
        Eight: Digit8 => "District 8",
        Nine: Digit9 => "District 9",
    }
    Menu {
        Restart: KeyR => "Restart mission…",
        Settings: KeyB => "Key bindings",
        Speed: KeyE => "Enemy turns",
        Follow: KeyC => "Camera follows turns",
    }
}
use Bind::*;
pub const DISTRICTS: [Bind; 9] = [One, Two, Three, Four, Five, Six, Seven, Eight, Nine];
pub const BACK: KeyCode = KeyCode::Escape;
pub const CONFIRM: KeyCode = KeyCode::Enter;
// The title screen has fixed navigation, independent of in-mission bindings.
pub(crate) const TITLE_NEXT: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::Tab];
pub(crate) const TITLE_PREVIOUS: KeyCode = KeyCode::ArrowUp;
// The briefing puts its choices side by side.
pub(crate) const BRIEFING_NEXT: KeyCode = KeyCode::ArrowRight;
pub(crate) const BRIEFING_PREVIOUS: KeyCode = KeyCode::ArrowLeft;
pub(crate) const TITLE_ACCEPT: [KeyCode; 2] = [CONFIRM, KeyCode::Space];
pub const SELECT: MouseButton = MouseButton::Left;
pub const CONTEXT: MouseButton = MouseButton::Right;

// Use stable physical key names in the settings file. Both sides of a modifier
// always travel together. Keep system, cancel and confirm keys out of capture.
macro_rules! names {
    ($($key:ident),*) => { const KEYS: &[(KeyCode,&str)] = &[$((KeyCode::$key,stringify!($key))),*]; };
}
names!(
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Tab,
    Space,
    Home,
    End,
    PageUp,
    PageDown,
    ShiftLeft,
    AltLeft,
    ControlLeft,
    Comma,
    Period,
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Backquote,
    Backslash,
    Slash,
    Quote,
    Semicolon,
    Backspace,
    Insert,
    Delete,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9
);

pub(crate) fn pair(key: KeyCode) -> [KeyCode; 2] {
    use KeyCode::*;
    match key {
        ShiftLeft | ShiftRight => [ShiftLeft, ShiftRight],
        ControlLeft | ControlRight => [ControlLeft, ControlRight],
        AltLeft | AltRight => [AltLeft, AltRight],
        _ => [key, key],
    }
}
fn code(key: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(k, _)| *k == key).map(|(_, name)| *name)
}
pub(crate) fn arrow_rotation(key: KeyCode) -> Option<f32> {
    use KeyCode::*;
    match key {
        ArrowRight => Some(0.),
        ArrowDown => Some(90.),
        ArrowLeft => Some(180.),
        ArrowUp => Some(-90.),
        _ => None,
    }
}

/// Only `keycap.rs` may draw this. Screens pass the key itself to a keycap.
pub(crate) fn label(key: KeyCode) -> &'static str {
    use KeyCode::*;
    match key {
        Escape => "Esc",
        Enter => "Enter",
        Backquote => "`",
        Backslash => "\\",
        Slash => "/",
        Quote => "'",
        Semicolon => ";",
        PageUp => "PgUp",
        PageDown => "PgDn",
        Comma => ",",
        Period => ".",
        BracketLeft => "[",
        BracketRight => "]",
        Minus => "-",
        Equal => "=",
        ShiftLeft => "Shift",
        AltLeft => "Alt",
        ControlLeft => "Ctrl",
        ArrowUp => "↑",
        ArrowDown => "↓",
        ArrowLeft => "←",
        ArrowRight => "→",
        _ => {
            let name = code(key).unwrap_or("?");
            name.strip_prefix("Key")
                .or_else(|| name.strip_prefix("Digit"))
                .unwrap_or(name)
        }
    }
}

#[derive(Resource, Default, Clone, PartialEq, Eq)]
pub struct Bindings {
    overrides: BTreeMap<Bind, KeyCode>,
    file: Option<PathBuf>,
}
impl Bindings {
    pub fn key(&self, b: Bind) -> KeyCode {
        self.overrides
            .get(&b)
            .copied()
            .unwrap_or_else(|| b.default_key())
    }
    pub fn pressed(&self, keys: &ButtonInput<KeyCode>, b: Bind) -> bool {
        keys.any_just_pressed(pair(self.key(b)))
    }
    pub fn held(&self, keys: &ButtonInput<KeyCode>, b: Bind) -> bool {
        keys.any_pressed(pair(self.key(b)))
    }
    fn validate(&self) -> Result<(), String> {
        for &b in Bind::ALL {
            if let Some(&other) = Bind::ALL
                .iter()
                .find(|&&o| o != b && o.scope() == b.scope() && self.key(o) == self.key(b))
            {
                return Err(format!(
                    "Key already used · {} / {}",
                    b.title(),
                    other.title()
                ));
            }
        }
        Ok(())
    }
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let mut map = Self {
            file: Some(path.clone()),
            ..default()
        };
        match std::fs::read(&path) {
            Ok(bytes) => {
                let entries: BTreeMap<Bind, String> =
                    serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                for (b, name) in entries {
                    let key = KEYS
                        .iter()
                        .find(|(_, n)| *n == name)
                        .ok_or_else(|| format!("Unknown key {name}"))?
                        .0;
                    map.overrides.insert(b, key);
                }
                map.validate()?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
        Ok(map)
    }
    fn commit(&mut self, next: Self) -> Result<(), String> {
        next.validate()?;
        if let Some(path) = &self.file {
            let data: BTreeMap<_, _> = next
                .overrides
                .iter()
                .map(|(b, k)| (b, code(*k).unwrap()))
                .collect();
            let write = || -> std::io::Result<()> {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                let temp = path.with_extension("json.tmp");
                std::fs::write(&temp, serde_json::to_vec_pretty(&data)?)?;
                std::fs::rename(temp, path)
            };
            write().map_err(|e| format!("Could not save keys · {e}"))?;
        }
        *self = next;
        Ok(())
    }
    pub fn rebind(&mut self, b: Bind, key: KeyCode) -> Result<(), String> {
        let key = pair(key)[0];
        code(key).ok_or("Reserved or unsupported key")?;
        let mut next = self.clone();
        if key == b.default_key() {
            next.overrides.remove(&b);
        } else {
            next.overrides.insert(b, key);
        }
        self.commit(next)
    }
    pub fn reset(&mut self) -> Result<(), String> {
        self.commit(Self {
            file: self.file.clone(),
            ..default()
        })
    }
}

// Some headless systems are used independently of the plugins.
#[derive(SystemParam)]
pub struct Keyboard<'w> {
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    map: Option<Res<'w, Bindings>>,
}
impl Keyboard<'_> {
    pub fn pressed(&self, b: Bind) -> bool {
        self.keys
            .as_ref()
            .is_some_and(|k| k.any_just_pressed(pair(self.key(b))))
    }
    pub fn held(&self, b: Bind) -> bool {
        self.keys
            .as_ref()
            .is_some_and(|k| k.any_pressed(pair(self.key(b))))
    }
    fn key(&self, b: Bind) -> KeyCode {
        self.map
            .as_ref()
            .map_or_else(|| b.default_key(), |m| m.key(b))
    }
    pub fn back(&self) -> bool {
        self.keys.as_ref().is_some_and(|k| k.just_pressed(BACK))
    }
}
