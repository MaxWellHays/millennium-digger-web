//! Loading the original game files (from `assets/data`).

use std::collections::HashMap;

use macroquad::audio::{load_sound_from_bytes, Sound as MqSound};
use macroquad::prelude::*;

use crate::bmp::{self, Bitmap};
use crate::earth;
use crate::sim::Sound;

pub const ROOT: &str = "assets/data";

pub async fn load_bytes(path: &str) -> Result<Vec<u8>, String> {
    load_file(&format!("{ROOT}/{path}")).await.map_err(|e| format!("{path}: {e}"))
}

pub async fn load_bitmap(path: &str) -> Result<Bitmap, String> {
    bmp::decode(&load_bytes(path).await?).map_err(|e| format!("{path}: {e}"))
}

pub fn texture(b: &Bitmap) -> Texture2D {
    let t = Texture2D::from_rgba8(b.width as u16, b.height as u16, &b.rgba);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Sprite sheet of `fw`×`fh` frames.
pub struct Sheet {
    pub tex: Texture2D,
    pub fw: f32,
    pub fh: f32,
    pub cols: i32,
    pub rows: i32,
}

impl Sheet {
    fn new(b: &Bitmap, fw: u32, fh: u32) -> Sheet {
        Sheet { tex: texture(b), fw: fw as f32, fh: fh as f32, cols: (b.width / fw) as i32, rows: (b.height / fh) as i32 }
    }

    pub fn draw(&self, col: i32, row: i32, x: f32, y: f32) {
        self.draw_tinted(col, row, x, y, WHITE);
    }

    pub fn draw_tinted(&self, col: i32, row: i32, x: f32, y: f32, color: Color) {
        let col = col.clamp(0, self.cols - 1);
        let row = row.clamp(0, self.rows - 1);
        draw_texture_ex(&self.tex, x, y, color, DrawTextureParams {
            source: Some(Rect::new(col as f32 * self.fw, row as f32 * self.fh, self.fw, self.fh)),
            ..Default::default()
        });
    }

    /// Frame `i` counting along a single strip (horizontal or vertical).
    pub fn draw_strip(&self, i: i32, x: f32, y: f32) {
        if self.cols >= self.rows {
            self.draw(i % self.cols, 0, x, y)
        } else {
            self.draw(0, i % self.rows, x, y)
        }
    }

    pub fn frames(&self) -> i32 {
        self.cols * self.rows
    }
}

/// Classic mode's own sprites (`data/classic/`).
pub struct ClassicSprites {
    pub digger: Sheet,
    pub digger_dead: Sheet,
    pub monsters: [Sheet; 3],
    pub crystal: Sheet,
    pub sack_rest: Sheet,
    pub sack_wobble: Sheet,
    pub sack_fall: Sheet,
    pub gold: Sheet,
    pub bullet: Sheet,
    pub expl: Sheet,
    pub cherry: Sheet,
}

pub struct Assets {
    pub classic: ClassicSprites,
    pub masks: Vec<Vec<bool>>,
    pub level_files: HashMap<String, String>,
    pub digger: Sheet,
    pub digger_dead: Sheet,
    pub monsters: [Sheet; 4],
    pub portal: Sheet,
    pub crystal: Sheet,
    pub sack_rest: Sheet,
    pub sack_wobble: Sheet,
    pub sack_fall: Sheet,
    pub gold: Sheet,
    pub bullet: Sheet,
    pub bullet_m: Sheet,
    pub expl: Sheet,
    pub expl_m: Sheet,
    pub title: Texture2D,
    pub numbers: Sheet,
    pub guntime: Sheet,
    pub bonustime: Sheet,
    /// Bonus icons in `sim::bonuses::ALL` order.
    pub bonus: Vec<Sheet>,
    pub sounds: HashMap<SoundKey, MqSound>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SoundKey(pub u8);

impl From<Sound> for SoundKey {
    fn from(s: Sound) -> Self {
        SoundKey(s as u8)
    }
}

pub fn sound_file(s: Sound) -> &'static str {
    match s {
        Sound::Explode => "explode",
        Sound::DigDiamond => "dig_diamond",
        Sound::DigBonus => "dig_bonus",
        Sound::Gold0 => "gold0",
        Sound::DigStep => "dig_step",
        Sound::DigKill => "dig_kill",
        Sound::DigVictory => "dig_victory",
        Sound::DigGold => "dig_gold",
        Sound::FireBegin => "fire_begin",
        Sound::FirePlay => "fire_play",
        Sound::FireGun => "fire_gun",
        Sound::MonstrBegin => "monstr_begin",
        Sound::MonstrEnd => "monstr_end",
        Sound::GoldBump => "gold_bump",
        Sound::BonusBegin => "bonus_begin",
        Sound::MonstrConversion => "monstr_conversion",
    }
}

pub const ALL_SOUNDS: [Sound; 16] = [
    Sound::Explode, Sound::DigDiamond, Sound::DigBonus, Sound::Gold0, Sound::DigStep, Sound::DigKill,
    Sound::DigVictory, Sound::DigGold, Sound::FireBegin, Sound::FirePlay, Sound::FireGun,
    Sound::MonstrBegin, Sound::MonstrEnd, Sound::GoldBump, Sound::BonusBegin, Sound::MonstrConversion,
];

/// Loading progress callback: (done, total).
pub async fn load(mut progress: impl FnMut(usize, usize)) -> Result<Assets, String> {
    let key = [0u8, 0, 0];
    let sheet = |b: Bitmap, w: u32, h: u32| Sheet::new(&b.with_color_key(key), w, h);
    let total = 32 + 3 + 28 + 13 + ALL_SOUNDS.len();
    let mut done = 0;
    let mut tick = |p: &mut dyn FnMut(usize, usize)| {
        done += 1;
        p(done, total);
    };

    let mut mask_files = Vec::new();
    for i in 0..32 {
        mask_files.push(load_bytes(&format!("image/{}", earth::mask_file_name(i))).await?);
        tick(&mut progress);
    }
    let masks = earth::decode_masks(&mask_files)?;

    let mut level_files = HashMap::new();
    for f in ["def_baby.dlv", "def_cool.dlv", "classic.dlv"] {
        let bytes = load_bytes(&format!("levels/{f}")).await?;
        level_files.insert(f.to_string(), String::from_utf8_lossy(&bytes).into_owned());
        tick(&mut progress);
    }

    macro_rules! img {
        ($name:expr) => {{
            let b = load_bitmap(&format!("image/{}.bmp", $name)).await?;
            tick(&mut progress);
            b
        }};
    }
    let digger = sheet(img!("digger"), 40, 40);
    let digger_dead = sheet(img!("ddead_1"), 40, 40);
    let monsters = [
        sheet(img!("monst_1"), 40, 40),
        sheet(img!("monst_2"), 40, 40),
        sheet(img!("monst_3"), 40, 40),
        sheet(img!("monst_4"), 40, 40),
    ];
    let portal = sheet(img!("monstr_exit"), 40, 40);
    let crystal = sheet(img!("crystal1"), 40, 40);
    let sack_rest = sheet(img!("dollar"), 40, 40);
    let sack_wobble = sheet(img!("dollar2"), 40, 40);
    let sack_fall = sheet(img!("dollar3"), 40, 40);
    let gold = sheet(img!("gold"), 40, 40);
    let bullet = sheet(img!("bullet"), 40, 40);
    let bullet_m = sheet(img!("bulletm"), 40, 40);
    let expl = sheet(img!("expl"), 40, 40);
    let expl_m = sheet(img!("explm"), 40, 40);
    let title = texture(&img!("title"));
    let numbers = sheet(img!("numbers"), 20, 30);
    let guntime = sheet(img!("guntime"), 50, 27);
    let bonustime = sheet(img!("bonustime"), 50, 27);
    let mut bonus = Vec::new();
    for name in ["cherry", "life", "killall", "killnear", "invis", "keyinvert", "madness", "lowspeed", "teleport"] {
        bonus.push(sheet(img!(name), 40, 40));
    }

    macro_rules! cimg {
        ($name:expr) => {{
            let b = load_bitmap(&format!("classic/{}.bmp", $name)).await?;
            tick(&mut progress);
            b
        }};
    }
    let classic = ClassicSprites {
        digger: sheet(cimg!("digger"), 40, 40),
        digger_dead: sheet(cimg!("ddead_1"), 40, 40),
        monsters: [sheet(cimg!("monst_1"), 40, 40), sheet(cimg!("monst_2"), 40, 40), sheet(cimg!("monst_3"), 40, 40)],
        crystal: sheet(cimg!("crystal1"), 40, 40),
        sack_rest: sheet(cimg!("dollar"), 40, 40),
        sack_wobble: sheet(cimg!("dollar2"), 40, 40),
        sack_fall: sheet(cimg!("dollar3"), 40, 40),
        gold: sheet(cimg!("gold"), 40, 40),
        bullet: sheet(cimg!("bullet"), 40, 40),
        expl: sheet(cimg!("expl"), 40, 40),
        cherry: sheet(cimg!("cherry"), 40, 40),
    };

    let mut sounds = HashMap::new();
    for s in ALL_SOUNDS {
        let bytes = load_bytes(&format!("sounds/{}.wav", sound_file(s))).await?;
        if let Ok(snd) = load_sound_from_bytes(&bytes).await {
            sounds.insert(SoundKey::from(s), snd);
        }
        tick(&mut progress);
    }

    Ok(Assets {
        classic,
        masks,
        level_files,
        digger,
        digger_dead,
        monsters,
        portal,
        crystal,
        sack_rest,
        sack_wobble,
        sack_fall,
        gold,
        bullet,
        bullet_m,
        expl,
        expl_m,
        title,
        numbers,
        guntime,
        bonustime,
        bonus,
        sounds,
    })
}

