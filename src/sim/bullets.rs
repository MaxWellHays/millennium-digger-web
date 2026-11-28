//! Grenades and monster bullets (`docs/spec/bullets.md`).

use super::field::{self, CELL, DOWN, LEFT, RIGHT, UP};
use super::{overlap, Event, Sound, World};

pub const SPEED: f64 = 2.0;
pub const SIZE: i32 = 40;
pub const CAPACITY: usize = 50;
pub const EXPLOSION_FRAMES: i32 = 17;
pub const EXPLOSION_PERIOD: i32 = 10;

pub struct Bullet {
    pub x: f64,
    pub y: f64,
    pub dir: u8,
    pub from_monster: bool,
    pub exploding: bool,
    pub frame: i32,
    pub anim_tick: i32,
    pub cell: (i32, i32),
    pub gone: bool,
}

impl Bullet {
    fn new(x: f64, y: f64, dir: u8, from_monster: bool) -> Bullet {
        let cell = ((x as i32 + SIZE / 2).div_euclid(CELL), (y as i32 + SIZE / 2).div_euclid(CELL));
        Bullet { x, y, dir, from_monster, exploding: false, frame: 0, anim_tick: 0, cell, gone: false }
    }

    pub fn ipos(&self) -> (i32, i32) {
        (self.x.round() as i32, self.y.round() as i32)
    }

    fn explode(&mut self, events: &mut Vec<Event>) {
        if self.exploding {
            return;
        }
        if !self.from_monster {
            events.push(Event::StopLoop(Sound::FirePlay));
        }
        events.push(Event::Play(Sound::Explode));
        self.exploding = true;
        self.frame = 0;
        self.anim_tick = 0;
        self.x = self.x.max(0.0);
        self.y = self.y.max(0.0);
    }
}

/// The digger fires from its own position (hitbox top-left − 4 to centre the
/// 40×40 sprite on it).
pub fn fire_digger(world: &mut World, x: f64, y: f64, dir: u8) {
    if world.bullets.len() >= CAPACITY {
        return;
    }
    world.bullets.push(Bullet::new(x - 4.0, y - 4.0, dir, false));
    world.events.push(Event::Play(Sound::FireBegin));
    world.events.push(Event::StartLoop(Sound::FirePlay));
}

pub fn fire_monster(world: &mut World, x: f64, y: f64, dir: u8) {
    if world.bullets.len() >= CAPACITY - 2 {
        return;
    }
    world.bullets.push(Bullet::new(x - 4.0, y - 4.0, dir, true));
    world.events.push(Event::Play(Sound::FireGun));
}

pub fn tick(world: &mut World) {
    let fw = world.field.w * CELL;
    let fh = world.field.h * CELL;
    for i in 0..world.bullets.len() {
        let b = &mut world.bullets[i];
        if b.exploding {
            b.anim_tick += 1;
            if b.anim_tick % EXPLOSION_PERIOD == 0 {
                b.frame += 1;
                if b.frame >= EXPLOSION_FRAMES {
                    b.gone = true;
                }
            }
            continue;
        }
        b.anim_tick += 1;
        if b.anim_tick % 15 == 0 {
            b.frame = (b.frame + 1) % 4;
        }
        match b.dir {
            LEFT => b.x -= SPEED,
            RIGHT => b.x += SPEED,
            UP => b.y -= SPEED,
            DOWN => b.y += SPEED,
            _ => {}
        }
        let (x, y) = b.ipos();
        let mut hit = x < 0 || y < 0 || x > fw - SIZE - 1 || y > fh - SIZE - 1;
        // Sacks stop grenades.
        if !hit {
            hit = world.sacks.iter().any(|s| {
                let (sx, sy) = s.ipos();
                overlap(sx + 4, sy + 4, 32, 32, x + 8, y + 8, 24, 24)
            });
        }
        // Entering a new cell through a wall or into earth.
        let cell = ((x + SIZE / 2).div_euclid(CELL), (y + SIZE / 2).div_euclid(CELL));
        if !hit && cell != world.bullets[i].cell {
            let prev = world.bullets[i].cell;
            let dir = world.bullets[i].dir;
            let blocked_exit = world.field.walls(prev.0, prev.1).map_or(true, |w| w != 0xf && w & field::side_bit(dir) != 0);
            let blocked_entry = world.field.walls(cell.0, cell.1).map_or(true, |w| w == 0xf || w & field::side_bit(field::opposite(dir)) != 0);
            if blocked_exit || blocked_entry {
                hit = true;
            }
            world.bullets[i].cell = cell;
        }
        let from_monster = world.bullets[i].from_monster;
        if !hit && !from_monster {
            hit = super::monsters::kill_near(world, x + 4, y + 4);
        }
        if from_monster && !hit && !world.digger.dead && world.digger.invisible < 1 {
            let (dx, dy) = world.digger.ipos();
            if (dx - (x + 4)).abs() <= 32 && (dy - (y + 4)).abs() <= 32 {
                hit = true;
                world.kill_digger();
            }
        }
        if hit {
            let b = &mut world.bullets[i];
            b.explode(&mut world.events);
        }
    }
    world.bullets.retain(|b| !b.gone);
}
