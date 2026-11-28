//! Player settings and high-score tables, persisted via `storage`.

use crate::storage;

#[derive(Clone, Debug)]
pub struct Settings {
    /// 0..=255 like the original `SoundVolume`.
    pub sound_volume: i32,
    pub music_volume: i32,
    /// 10..=255, default 100 (`GameSpeed`).
    pub game_speed: i32,
    pub nonstop: bool,
    pub gamepad: bool,
    /// 0..=100 (50 = original brightness).
    pub brightness: i32,
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sound_volume: 225,
            music_volume: 149,
            game_speed: 100,
            nonstop: false,
            gamepad: true,
            brightness: 50,
            language: String::new(),
        }
    }
}

impl Settings {
    /// "ru" or "en": the saved choice, else the browser's language.
    pub fn effective_language(&self) -> &'static str {
        match self.language.as_str() {
            "ru" => "ru",
            "en" => "en",
            _ if storage::browser_prefers_russian() => "ru",
            _ => "en",
        }
    }

    pub fn load() -> Settings {
        let mut s = Settings::default();
        if let Some(text) = storage::get("settings") {
            for line in text.lines() {
                let Some((k, v)) = line.split_once('=') else { continue };
                let n = v.parse::<i32>().ok();
                match (k, n) {
                    ("sound", Some(n)) => s.sound_volume = n.clamp(0, 255),
                    ("music", Some(n)) => s.music_volume = n.clamp(0, 255),
                    ("speed", Some(n)) => s.game_speed = n.clamp(10, 255),
                    ("nonstop", Some(n)) => s.nonstop = n != 0,
                    ("gamepad", Some(n)) => s.gamepad = n != 0,
                    ("brightness", Some(n)) => s.brightness = n.clamp(0, 100),
                    ("language", _) => s.language = v.to_string(),
                    _ => {}
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let text = format!(
            "sound={}\nmusic={}\nspeed={}\nnonstop={}\ngamepad={}\nbrightness={}\nlanguage={}\n",
            self.sound_volume,
            self.music_volume,
            self.game_speed,
            self.nonstop as i32,
            self.gamepad as i32,
            self.brightness,
            self.language
        );
        storage::set("settings", &text);
    }
}

pub const TABLE_SIZE: usize = 10;
pub const NAME_LEN: usize = 17;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub score: i32,
}

/// One table per mode: 0 = Cool, 1 = Baby, 2 = Classic (as `g_game_mode`).
pub struct HighScores {
    pub tables: [Vec<Entry>; 3],
}

impl HighScores {
    pub fn load() -> HighScores {
        let mut hs = HighScores { tables: [Vec::new(), Vec::new(), Vec::new()] };
        for (i, t) in hs.tables.iter_mut().enumerate() {
            if let Some(text) = storage::get(&format!("scores{i}")) {
                for line in text.lines() {
                    if let Some((name, score)) = line.rsplit_once('\t') {
                        if let Ok(score) = score.parse() {
                            t.push(Entry { name: name.to_string(), score });
                        }
                    }
                }
            }
            t.truncate(TABLE_SIZE);
        }
        hs
    }

    pub fn qualifies(&self, mode: usize, score: i32) -> bool {
        let t = &self.tables[mode.min(2)];
        score > 0 && (t.len() < TABLE_SIZE || t.iter().any(|e| score > e.score))
    }

    pub fn insert(&mut self, mode: usize, name: &str, score: i32) {
        let mode = mode.min(2);
        let t = &mut self.tables[mode];
        let pos = t.iter().position(|e| score > e.score).unwrap_or(t.len());
        t.insert(pos, Entry { name: name.chars().take(NAME_LEN).collect(), score });
        t.truncate(TABLE_SIZE);
        let text: String = t.iter().map(|e| format!("{}\t{}\n", e.name, e.score)).collect();
        storage::set(&format!("scores{mode}"), &text);
    }
}
