//! Bonuses (`docs/spec/bonuses.md`).

use super::field::{self, CELL};
use super::monsters::Kind;
use super::{Event, Outcome, Sound, World, NEVER};

pub const CAPACITY: usize = 100;
pub const ANIM_PERIOD: i32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusKind {
    Cherry,
    Life,
    KillAll,
    KillNear,
    Invisible,
    KeyInvert,
    Madness,
    Slow,
    Teleport,
}

pub const ALL: [BonusKind; 9] = [
    BonusKind::Cherry,
    BonusKind::Life,
    BonusKind::KillAll,
    BonusKind::KillNear,
    BonusKind::Invisible,
    BonusKind::KeyInvert,
    BonusKind::Madness,
    BonusKind::Slow,
    BonusKind::Teleport,
];

pub struct Bonus {
    pub kind: BonusKind,
    pub cx: i32,
    pub cy: i32,
    pub life: i32,
    pub max_life: i32,
    pub frame: i32,
    anim: i32,
}

impl Bonus {
    #[cfg(test)]
    pub fn test(kind: BonusKind, cx: i32, cy: i32) -> Bonus {
        Bonus { kind, cx, cy, life: 1000, max_life: 1000, frame: 0, anim: 0 }
    }
}

#[derive(Default)]
pub struct Bonuses {
    pub list: Vec<Bonus>,
    pub t: i32,
    pub key_invert: i32,
}

fn timing(world: &World, kind: BonusKind) -> (i32, i32) {
    let p = &world.params;
    match kind {
        BonusKind::Cherry => (p.cherry_start, p.cherry_per),
        BonusKind::Life => (p.life_start, p.life_per),
        BonusKind::KillAll => (p.killall_start, p.killall_per),
        BonusKind::KillNear => (p.kill_start, p.kill_per),
        BonusKind::Invisible => (p.invisible_start, p.invisible_per),
        BonusKind::KeyInvert => (p.key_start, p.key_per),
        BonusKind::Madness => (p.madness_start, p.madness_per),
        BonusKind::Slow => (p.slow_start, p.slow_per),
        BonusKind::Teleport => (p.teleport_start, p.teleport_per),
    }
}

fn random_cell(world: &mut World) -> (i32, i32) {
    let w = world.field.w - 2;
    let h = world.field.h - 2;
    let x = if w > 0 { world.rng.below(w) } else { 0 };
    let y = if h > 0 { world.rng.below(h) } else { 0 };
    (x + 1, y + 1)
}

fn spawn(world: &mut World, kind: BonusKind) {
    if world.bonuses.list.len() >= CAPACITY {
        return;
    }
    let (cx, cy) = if kind == BonusKind::KeyInvert {
        let (dcx, dcy) = world.digger.cell;
        let (dx, dy) = field::dir_delta(world.digger.dir);
        let c = (dcx + dx * 4, dcy + dy * 4);
        if world.field.inside(c.0, c.1) { c } else { random_cell(world) }
    } else {
        random_cell(world)
    };
    let life = timing(world, kind).1.max(1);
    world.bonuses.list.push(Bonus { kind, cx, cy, life, max_life: life, frame: 0, anim: 0 });
    world.events.push(Event::Play(Sound::BonusBegin));
}

pub fn tick(world: &mut World) {
    world.bonuses.t += 1;
    let t = world.bonuses.t;
    if world.bonuses.key_invert > 0 {
        world.bonuses.key_invert -= 1;
    }
    for b in &mut world.bonuses.list {
        b.life -= 1;
        b.anim += 1;
        if b.anim % ANIM_PERIOD == 0 {
            b.frame += 1;
        }
    }
    world.bonuses.list.retain(|b| b.life > 0);

    // Pickup by Digger (corners of his box inset by 4 px).
    if !world.digger.dead {
        let (x, y) = world.digger.ipos();
        for (px, py) in [(x + 4, y + 4), (x + 24, y + 4), (x + 4, y + 24), (x + 24, y + 24)] {
            let c = (px.div_euclid(CELL), py.div_euclid(CELL));
            if let Some(i) = world.bonuses.list.iter().position(|b| (b.cx, b.cy) == c) {
                let b = world.bonuses.list.remove(i);
                world.events.push(Event::Play(Sound::DigBonus));
                apply(world, b.kind);
            }
        }
    }

    // Spawning.
    if world.classic {
        let (start, _) = timing(world, BonusKind::Cherry);
        if world.bonuses.list.is_empty() && start > 0 && t % start == start - 2 {
            spawn(world, BonusKind::Cherry);
        }
        return;
    }
    for kind in ALL {
        let (start, _) = timing(world, kind);
        if start > 0 && start != NEVER && t % start == start - 2 {
            spawn(world, kind);
        }
    }
}

fn apply(world: &mut World, kind: BonusKind) {
    match kind {
        BonusKind::Cherry => {
            world.score += 1000;
            for m in &mut world.monsters.list {
                if m.alive() {
                    m.replace = Some(Some(Kind::Weak));
                }
            }
        }
        BonusKind::Life => {
            world.lives += 1;
            world.score += 500;
        }
        BonusKind::KillAll => {
            for m in &mut world.monsters.list {
                if m.alive() {
                    m.kill();
                }
            }
        }
        BonusKind::KillNear => {
            world.score += 500;
            world.monsters.max = (world.monsters.max - 1).max(3);
            let (dx, dy) = world.digger.ipos();
            let nearest = world
                .monsters
                .list
                .iter()
                .enumerate()
                .filter(|(_, m)| m.alive())
                .min_by_key(|(_, m)| {
                    let (mx, my) = m.ipos();
                    (mx - dx).abs() + (my - dy).abs()
                })
                .map(|(i, _)| i);
            if let Some(i) = nearest {
                world.monsters.list[i].kill();
                world.monster_killed();
            }
        }
        BonusKind::Invisible => world.digger.invisible = 2500,
        BonusKind::KeyInvert => world.bonuses.key_invert = 1000 + world.rng.below(1000),
        BonusKind::Madness => {
            world.score += 500;
            let n = 2000 + world.rng.below(1000);
            for m in &mut world.monsters.list {
                m.madness = n;
            }
        }
        BonusKind::Slow => {
            world.score += 200;
            for m in &mut world.monsters.list {
                m.slow = 2000;
            }
        }
        BonusKind::Teleport => {
            world.score += 500;
            world.outcome = Outcome::LevelComplete;
        }
    }
}

/// Fraction (0..1) of time left of the longest-lived bonus on the field.
pub fn gauge(world: &World) -> f32 {
    world
        .bonuses
        .list
        .iter()
        .map(|b| b.life as f32 / b.max_life.max(1) as f32)
        .fold(0.0, f32::max)
}
