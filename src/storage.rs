use charges::core::game::SavedGame;
use charges::core::generator::{Difficulty, Seed};
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub difficulty: Difficulty,
    pub show_timer: bool,
    pub window_width: i32,
    pub window_height: i32,
    pub maximized: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Easy,
            show_timer: false,
            window_width: 420,
            window_height: 760,
            maximized: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub seed: Seed,
    pub difficulty: Difficulty,
    pub time_ms: u64,
    pub hints: u32,
    pub completed: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub completed: BTreeMap<String, Record>,
}

fn data_dir() -> PathBuf {
    glib::user_data_dir().join("charges")
}

fn load<T: for<'de> Deserialize<'de>>(name: &str) -> Option<T> {
    std::fs::read(data_dir().join(name))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
}

fn save<T: Serialize>(name: &str, value: &T) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_vec_pretty(value) {
        let tmp = dir.join(format!("{name}.tmp"));
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(tmp, dir.join(name));
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        load("settings.json").unwrap_or_default()
    }

    pub fn save(&self) {
        save("settings.json", self);
    }
}

impl Progress {
    pub fn load() -> Self {
        load("progress.json").unwrap_or_default()
    }

    pub fn save(&self) {
        save("progress.json", self);
    }
}

pub fn load_current() -> Option<SavedGame> {
    load("current.json")
}

pub fn save_current(game: Option<&SavedGame>) {
    match game {
        Some(g) => save("current.json", g),
        None => {
            let _ = std::fs::remove_file(data_dir().join("current.json"));
        }
    }
}
