//! Deterministic game simulation, following `docs/spec/`. No graphics or
//! platform code here: the frontend feeds input, calls `tick()` at the fixed
//! rate and reads the state and events back.

pub mod bonuses;
pub mod bullets;
pub mod digger;
pub mod field;
pub mod monsters;
pub mod rng;
pub mod sacks;

use crate::level::Level;
use bullets::Bullet;
use digger::Digger;
use field::{Field, CELL};
use monsters::Monsters;
use rng::Rng;
use sacks::Sack;

/// Level parameters (level struct +0x14 onward) with the original defaults.
#[derive(Clone, Debug)]
pub struct Params {
    pub digger_delay: i32,
    pub cherry_per: i32,
    pub cherry_start: i32,
    pub unknown20: i32,
    pub gun_reload: i32,
    pub monster_max: i32,
    pub monster_red: i32,
    pub monster_gun: i32,
    pub texture: String,
    pub life_start: i32,
    pub life_per: i32,
    pub killall_start: i32,
    pub killall_per: i32,
    pub kill_start: i32,
    pub kill_per: i32,
    pub invisible_start: i32,
    pub invisible_per: i32,
    pub key_start: i32,
    pub key_per: i32,
    pub madness_start: i32,
    pub madness_per: i32,
    pub slow_start: i32,
    pub slow_per: i32,
    pub teleport_start: i32,
    pub teleport_per: i32,
}

pub const NEVER: i32 = 0x7fff_ffff;

impl Params {
    pub fn defaults() -> Params {
        Params {
            digger_delay: 50,
            cherry_per: 3000,
            cherry_start: 10000,
            unknown20: 100,
            gun_reload: 800,
            monster_max: 5,
            monster_red: 11,
            monster_gun: 21,
            texture: "00.bmp".into(),
            life_start: 12400,
            life_per: 1400,
            killall_start: NEVER,
            killall_per: 1000,
            kill_start: NEVER,
            kill_per: 800,
            invisible_start: NEVER,
            invisible_per: 1000,
            key_start: 17899,
            key_per: 1000,
            madness_start: NEVER,
            madness_per: 1000,
            slow_start: 7890,
            slow_per: 1234,
            teleport_start: 80000,
            teleport_per: 1000,
        }
    }

    /// Normal modes: defaults overridden by the level's `Key=Value` lines.
    pub fn from_level(level: &Level) -> Params {
        let mut p = Params::defaults();
        let get = |k: &str, d: i32| level.param_i32(k).unwrap_or(d);
        p.digger_delay = get("DiggerZadergka", p.digger_delay);
        p.monster_max = get("MonstrMax", p.monster_max);
        p.monster_gun = get("MonstrGun", p.monster_gun);
        p.monster_red = get("MonstrRed", p.monster_red);
        p.killall_start = get("KillAllStart", p.killall_start);
        p.killall_per = get("KillAllPer", p.killall_per);
        p.kill_start = get("KillStart", p.kill_start);
        p.kill_per = get("KillPer", p.kill_per);
        p.cherry_start = get("CherryStart", p.cherry_start);
        p.cherry_per = get("CherryPer", p.cherry_per);
        p.life_start = get("LifeStart", p.life_start);
        p.life_per = get("LifePer", p.life_per);
        p.invisible_start = get("InvisibleStart", p.invisible_start);
        p.invisible_per = get("InvisiblePer", p.invisible_per);
        p.key_start = get("KeyStart", p.key_start);
        p.key_per = get("KeyPer", p.key_per);
        p.madness_start = get("MadnessStart", p.madness_start);
        p.madness_per = get("MadnessPer", p.madness_per);
        p.slow_start = get("SlowStart", p.slow_start);
        p.slow_per = get("SlowPer", p.slow_per);
        p.teleport_start = get("TeleportStart", p.teleport_start);
        p.teleport_per = get("TeleportPer", p.teleport_per);
        p.texture = level.texture();
        p
    }

    /// Classic mode computes difficulty from the level index `n`.
    pub fn classic(n: i32) -> Params {
        let mut p = Params::defaults();
        p.digger_delay = (30 * n + 30).clamp(30, 1000);
        p.cherry_per = (3000 - 100 * n).max(1000);
        p.cherry_start = (10000 + 1000 * n).min(40000);
        p.gun_reload = (800 + 10 * n).min(3000);
        p.monster_max = if n < 3 { n + 3 } else { 5 };
        p
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Explode,
    DigDiamond,
    DigBonus,
    Gold0,
    DigStep,
    DigKill,
    DigVictory,
    DigGold,
    FireBegin,
    FirePlay,
    FireGun,
    MonstrBegin,
    MonstrEnd,
    GoldBump,
    BonusBegin,
    MonstrConversion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Play(Sound),
    StartLoop(Sound),
    StopLoop(Sound),
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// 0 left, 1 right, 2 up, 3 down; `None` = no direction held.
    pub dir: Option<u8>,
    pub fire: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    LevelComplete,
    GameOver,
}

pub struct Diamond {
    pub cx: i32,
    pub cy: i32,
    pub anim: i32,
}

pub struct World {
    pub field: Field,
    pub params: Params,
    pub rng: Rng,
    pub digger: Digger,
    pub monsters: Monsters,
    pub sacks: Vec<Sack>,
    pub bullets: Vec<Bullet>,
    pub diamonds: Vec<Diamond>,
    pub bonuses: bonuses::Bonuses,
    pub score: i32,
    pub lives: i32,
    pub classic: bool,
    pub classic_kills_left: i32,
    pub nonstop: bool,
    pub extra_life_mark: i32,
    pub tick_count: u64,
    pub events: Vec<Event>,
    /// Centres where a digging mover was this tick (renderer carves tunnels).
    pub carves: Vec<(f64, f64)>,
    pub outcome: Outcome,
}

/// Axis-aligned overlap test with inclusive edges, like the original's
/// "union span <= sum of sizes" checks.
pub fn overlap(ax: i32, ay: i32, aw: i32, ah: i32, bx: i32, by: i32, bw: i32, bh: i32) -> bool {
    let span_x = (ax + aw).max(bx + bw) - ax.min(bx);
    let span_y = (ay + ah).max(by + bh) - ay.min(by);
    span_x <= aw + bw && span_y <= ah + bh
}

impl World {
    pub fn new(level: &Level, level_index: i32, classic: bool, score: i32, lives: i32, seed: u32) -> World {
        let params = if classic { Params::classic(level_index) } else { Params::from_level(level) };
        let field = Field::from_level(level);
        let mut diamonds = Vec::new();
        for (cx, cy) in field.find_kind(field::KIND_DIAMOND) {
            diamonds.push(Diamond { cx, cy, anim: 0 });
        }
        let mut rng = Rng::new(seed);
        let sacks = field
            .find_kind(field::KIND_SACK)
            .into_iter()
            .map(|(cx, cy)| Sack::new(cx, cy, classic, level_index, &mut rng))
            .collect();
        let digger = Digger::new(&field, params.digger_delay);
        let mut w = World {
            monsters: Monsters::new(params.monster_max),
            field,
            params,
            rng,
            digger,
            sacks,
            bullets: Vec::new(),
            diamonds,
            bonuses: bonuses::Bonuses::default(),
            score,
            lives,
            classic,
            classic_kills_left: level_index + 10,
            nonstop: false,
            extra_life_mark: score / 20000,
            tick_count: 0,
            events: Vec::new(),
            carves: Vec::new(),
            outcome: Outcome::Playing,
        };
        w.monsters.place_from_field(&mut w.field, &mut w.events);
        w
    }

    pub fn play(&mut self, s: Sound) {
        self.events.push(Event::Play(s));
    }

    /// One simulation tick (`fn_game_tick`).
    pub fn tick(&mut self, input: Input) {
        if self.outcome != Outcome::Playing {
            return;
        }
        self.tick_count += 1;
        self.carves.clear();
        if self.classic && self.score / 20000 > self.extra_life_mark {
            self.extra_life_mark = self.score / 20000;
            self.lives = (self.lives + 1).min(7);
        }
        if self.lives < 1 {
            self.outcome = Outcome::GameOver;
            return;
        }
        monsters::tick(self);
        sacks::tick(self);
        digger::tick(self, input);
        bullets::tick(self);
        bonuses::tick(self);
        self.diamonds_tick();
        if self.diamonds.is_empty() || (self.classic && self.classic_kills_left < 1) || self.outcome == Outcome::LevelComplete {
            self.events.push(Event::StopLoop(Sound::FirePlay));
            self.events.push(Event::StopLoop(Sound::DigStep));
            self.events.push(Event::StopLoop(Sound::GoldBump));
            self.play(Sound::DigVictory);
            self.outcome = Outcome::LevelComplete;
        }
    }

    /// Digger died: the game's "reset level" (`fn_game_reset_level`).
    pub fn kill_digger(&mut self) {
        if self.digger.dead {
            return;
        }
        self.events.push(Event::StopLoop(Sound::DigStep));
        self.play(Sound::DigKill);
        self.digger.die();
        self.monsters.clear();
        self.bullets.iter_mut().for_each(|b| b.gone = true);
        self.classic_kills_left = self.classic_kills_left.max(0);
    }

    /// Diamond pickup for one actor box (`FUN_0041adb0`): each corner of the
    /// box inset by 4 px that lies on a diamond collects it (+25).
    fn pick_diamonds(&mut self, x: i32, y: i32, w: i32, h: i32) -> bool {
        let (x0, y0, x1, y1) = (x + 4, y + 4, x + w - 8 + 4, y + h - 8 + 4);
        let mut any = false;
        for (px, py) in [(x0, y0), (x1 - 4, y0), (x0, y1 - 4), (x1 - 4, y1 - 4)] {
            let (cx, cy) = (px.div_euclid(CELL), py.div_euclid(CELL));
            if let Some(i) = self.diamonds.iter().position(|d| d.cx == cx && d.cy == cy) {
                self.diamonds.remove(i);
                self.score += 25;
                any = true;
            }
        }
        any
    }

    fn diamonds_tick(&mut self) {
        for d in &mut self.diamonds {
            d.anim += 1;
        }
        if !self.digger.dead {
            let (x, y) = self.digger.ipos();
            if self.pick_diamonds(x, y, 32, 32) {
                self.play(Sound::DigDiamond);
            }
        }
        let boxes: Vec<(i32, i32)> = self.monsters.list.iter().filter(|m| m.alive()).map(|m| m.ipos()).collect();
        for (x, y) in boxes {
            self.pick_diamonds(x, y, 32, 32);
        }
        let sboxes: Vec<(i32, i32)> = self.sacks.iter().map(|s| s.ipos()).collect();
        for (x, y) in sboxes {
            self.pick_diamonds(x, y, 40, 40);
        }
    }

    pub fn monster_killed(&mut self) {
        self.classic_kills_left -= 1;
        self.play(Sound::MonstrEnd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level;

    fn levels(file: &str) -> Vec<Level> {
        let text = std::fs::read(format!("assets/data/levels/{file}")).unwrap();
        level::parse(&String::from_utf8_lossy(&text))
    }

    #[test]
    fn all_levels_simulate_without_panics() {
        for file in ["def_baby.dlv", "def_cool.dlv", "classic.dlv"] {
            for (i, lv) in levels(file).iter().enumerate() {
                let mut w = World::new(lv, i as i32, file == "classic.dlv", 0, 5, 12345);
                let mut rng = rng::Rng::new(7);
                for t in 0..3000 {
                    let dir = if t % 200 < 150 { Some((rng.below(4)) as u8) } else { None };
                    w.tick(Input { dir, fire: t % 300 == 0 });
                    if w.outcome != Outcome::Playing {
                        break;
                    }
                }
            }
        }
    }

    /// Deterministic replay: a scripted session must always end in the same
    /// state. If gameplay changes on purpose, update `EXPECTED` (the test
    /// prints the new value).
    #[test]
    fn replay_is_deterministic() {
        fn run() -> String {
            let lv = &levels("def_baby.dlv")[0];
            let mut w = World::new(lv, 0, false, 0, 5, 2024);
            let script = [(field::DOWN, 300), (field::RIGHT, 500), (field::UP, 200), (field::LEFT, 400), (field::DOWN, 600)];
            let mut t = 0;
            for (dir, n) in script.iter().cycle().take(25) {
                for i in 0..*n {
                    w.tick(Input { dir: Some(*dir), fire: (t + i) % 900 == 0 });
                }
                t += n;
            }
            let mut field_hash: u64 = 1469598103934665603;
            for y in 0..w.field.h {
                for x in 0..w.field.w {
                    field_hash = (field_hash ^ w.field.get(x, y).unwrap() as u64).wrapping_mul(1099511628211);
                }
            }
            format!(
                "score={} lives={} digger=({:.0},{:.0}) monsters={} sacks={} diamonds={} outcome={:?} field={:x}",
                w.score, w.lives, w.digger.x, w.digger.y, w.monsters.list.len(), w.sacks.len(), w.diamonds.len(), w.outcome, field_hash
            )
        }
        let a = run();
        assert_eq!(a, run(), "simulation must be deterministic");
        const EXPECTED: &str = "score=225 lives=0 digger=(4,324) monsters=0 sacks=10 diamonds=37 outcome=GameOver field=30a28422655b402b";
        if EXPECTED == "UPDATE_ME" {
            println!("replay summary: {a}");
        } else {
            assert_eq!(a, EXPECTED, "replay summary changed");
        }
    }

    #[test]
    fn cherry_makes_monsters_weak() {
        let lv = &levels("def_baby.dlv")[0];
        let mut w = World::new(lv, 0, false, 0, 5, 3);
        let (cx, cy) = w.digger.cell;
        for _ in 0..1200 {
            w.tick(Input::default());
        }
        assert!(!w.monsters.list.is_empty(), "monsters should have spawned");
        w.bonuses.list.push(bonuses::Bonus::test(bonuses::BonusKind::Cherry, cx, cy));
        let before = w.score;
        w.tick(Input::default());
        assert_eq!(w.score - before, 1000);
        w.tick(Input::default());
        assert!(w.monsters.list.iter().all(|m| m.kind == monsters::Kind::Weak || m.dying > 0));
    }

    #[test]
    fn digger_moves_and_digs() {
        let lv = &levels("def_baby.dlv")[0];
        let mut w = World::new(lv, 0, false, 0, 5, 1);
        w.params.digger_delay = 0;
        w.digger.delay = 0;
        let (x0, y0) = (w.digger.x, w.digger.y);
        for _ in 0..200 {
            w.tick(Input { dir: Some(field::DOWN), fire: false });
        }
        assert!(w.digger.y > y0 + 100.0, "digger should move down: {} -> {}", y0, w.digger.y);
        assert_eq!(w.digger.x, x0);
        // The cells it went through are now tunnels.
        let (cx, cy) = w.digger.cell;
        assert!(!w.field.is_earth(cx, cy - 1));
    }
}
