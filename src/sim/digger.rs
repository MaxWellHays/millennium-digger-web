//! Digger (`docs/spec/digger.md`).

use super::field::{self, Field, CELL, DOWN, LEFT, NONE, RIGHT, UP};
use super::{Event, Input, Sound, World};

pub const SIZE: f64 = 32.0;
pub const ANIM_PERIOD: i32 = 15;
pub const WALK_FRAMES: i32 = 6;
pub const DEATH_FRAMES: i32 = 15;

pub struct Digger {
    pub x: f64,
    pub y: f64,
    pub dir: u8,
    pub speed: f64,
    pub pending: Option<u8>,
    pub frame: i32,
    pub anim_tick: i32,
    pub reload: i32,
    pub dead: bool,
    pub invisible: i32,
    /// Cell the digger is in and the direction it entered with.
    pub cell: (i32, i32),
    pub entry_dir: u8,
    pub start: (i32, i32),
    /// Trail: visit order per cell (0 = never), used by monsters.
    pub trail: Vec<i32>,
    pub trail_next: i32,
    pub trail_w: i32,
    pub moving: bool,
    pub stepping: bool,
    last_pos: (f64, f64),
    pub delay: i32,
}

impl Digger {
    pub fn new(field: &Field, delay: i32) -> Digger {
        let start = field
            .find_kind(field::KIND_START)
            .first()
            .copied()
            .unwrap_or((0, 0));
        let mut d = Digger {
            x: 0.0,
            y: 0.0,
            dir: LEFT,
            speed: 1.0,
            pending: None,
            frame: 0,
            anim_tick: 0,
            reload: 0,
            dead: false,
            invisible: 0,
            cell: start,
            entry_dir: LEFT,
            start,
            trail: vec![0; (field.w * field.h) as usize],
            trail_next: 1,
            trail_w: field.w,
            moving: false,
            stepping: false,
            last_pos: (0.0, 0.0),
            delay: delay.min(1000),
        };
        d.respawn_position();
        d
    }

    fn respawn_position(&mut self) {
        self.x = (self.start.0 * CELL + 4) as f64;
        self.y = (self.start.1 * CELL + 4) as f64;
        self.cell = self.start;
        self.dir = LEFT;
        self.entry_dir = LEFT;
        self.pending = None;
        self.trail.iter_mut().for_each(|t| *t = 0);
        self.trail_next = 1;
        self.last_pos = (self.x, self.y);
    }

    pub fn ipos(&self) -> (i32, i32) {
        (self.x.round() as i32, self.y.round() as i32)
    }

    pub fn centre(&self) -> (f64, f64) {
        (self.x + SIZE / 2.0, self.y + SIZE / 2.0)
    }

    pub fn trail_at(&self, cx: i32, cy: i32) -> i32 {
        if cx < 0 || cy < 0 || cx >= self.trail_w {
            return -1;
        }
        self.trail.get((cy * self.trail_w + cx) as usize).copied().unwrap_or(-1)
    }

    pub fn die(&mut self) {
        self.dead = true;
        self.dir = NONE;
        self.frame = 0;
        self.anim_tick = 0;
        self.y -= 0.0;
    }

    /// One step; positions stay within the grid-aligned extremes
    /// (4 px from each edge) so turns are always possible at the border.
    fn step(&mut self, dir: u8, w: f64, h: f64) {
        match dir {
            LEFT => self.x = (self.x - self.speed).max(4.0),
            RIGHT => self.x = (self.x + self.speed).min(w - SIZE - 4.0),
            UP => self.y = (self.y - self.speed).max(4.0),
            DOWN => self.y = (self.y + self.speed).min(h - SIZE - 4.0),
            _ => {}
        }
    }

    /// Push the digger `px` pixels in a direction (`fn_mover_push`).
    pub fn push(&mut self, dir: u8, px: f64, w: f64, h: f64) {
        match dir {
            LEFT => self.x = (self.x - px).max(4.0),
            RIGHT => self.x = (self.x + px).min(w - SIZE - 4.0),
            UP => self.y = (self.y - px).max(4.0),
            DOWN => self.y = (self.y + px).min(h - SIZE - 4.0),
            _ => {}
        }
    }

    fn snap(&mut self) {
        let align = |v: f64| (((v - 4.0) / CELL as f64).round() * CELL as f64) + 4.0;
        self.x = align(self.x);
        self.y = align(self.y);
    }

    /// `fn_mover_apply_turn`: a pending perpendicular turn waits until the
    /// digger is aligned with the grid.
    fn apply_turn(&mut self, w: f64, h: f64) {
        let Some(target) = self.pending else { return };
        let horizontal = |d: u8| d < 2;
        if target == self.dir {
            self.pending = None;
            return;
        }
        if horizontal(target) == horizontal(self.dir) {
            self.dir = target;
            self.pending = None;
            return;
        }
        let off = |v: f64| (v.round() as i32 - 4).rem_euclid(CELL) as f64;
        let aligned = match self.dir {
            LEFT => off(self.x) <= self.speed,
            RIGHT => ((off(self.x) + 1.0) as i32 % CELL) as f64 <= self.speed,
            UP => off(self.y) <= self.speed,
            DOWN => ((off(self.y) + 1.0) as i32 % CELL) as f64 <= self.speed,
            _ => true,
        };
        if aligned {
            self.snap();
            self.dir = target;
            self.pending = None;
        } else {
            let d = self.dir;
            self.step(d, w, h);
        }
    }
}

/// `fn_digger_tick`.
pub fn tick(world: &mut World, input: Input) {
    let fw = (world.field.w * CELL) as f64;
    let fh = (world.field.h * CELL) as f64;
    let inverted = world.bonuses.key_invert > 0;
    let d = &mut world.digger;

    // Animation.
    d.anim_tick += 1;
    if d.anim_tick % ANIM_PERIOD == 0 {
        d.frame += 1;
        let frames = if d.dead { DEATH_FRAMES } else { WALK_FRAMES };
        if d.frame >= frames {
            d.frame = 0;
            if d.dead {
                respawn(world);
                return;
            }
        }
    }
    if d.dead {
        return;
    }

    // Random stall (DiggerZadergka).
    if world.rng.chance(d.delay) {
        return;
    }

    if d.invisible > 0 {
        d.invisible -= 1;
        if d.invisible < 1 {
            d.trail.iter_mut().for_each(|t| *t = 0);
        }
    }

    // Gun.
    d.reload -= 1;
    if d.reload < 0 && input.fire {
        let (x, y, dir) = (d.x, d.y, if d.dir == NONE { LEFT } else { d.dir });
        d.reload = world.params.gun_reload;
        super::bullets::fire_digger(world, x, y, dir);
    }
    let d = &mut world.digger;

    // Cell tracking and digging.
    let (cx, cy) = ((d.x.round() as i32).div_euclid(CELL), (d.y.round() as i32).div_euclid(CELL));
    if (cx, cy) == d.cell {
        let fx = (d.x.round() as i32).rem_euclid(CELL);
        let fy = (d.y.round() as i32).rem_euclid(CELL);
        if fx > 4 && d.dir == RIGHT {
            world.field.and_cell(cx, cy, !field::R);
            world.field.dig_ahead(cx + 1, cy, RIGHT);
        }
        if fy > 7 && d.dir == DOWN {
            world.field.and_cell(cx, cy, !field::D);
            world.field.dig_ahead(cx, cy + 1, DOWN);
        }
    } else {
        // Leaving d.cell: dig it for this pass, record the trail.
        let (pcx, pcy) = d.cell;
        world.field.dig_pass(pcx, pcy, d.entry_dir, d.dir);
        if d.invisible < 1 {
            if let Some(t) = d.trail.get_mut((pcy * d.trail_w + pcx) as usize) {
                *t = d.trail_next;
                d.trail_next += 1;
            }
        }
        d.entry_dir = d.dir;
        d.cell = (cx, cy);
        world.field.dig_ahead(cx, cy, d.dir);
    }

    // Input → direction (inverted while the Key invert bonus is active).
    let mut req = input.dir;
    if inverted {
        req = req.map(field::opposite);
    }
    if req.is_none() && world.nonstop {
        req = Some(d.dir);
    }
    if let Some(r) = req {
        if r == field::opposite(d.dir) && d.dir != NONE {
            d.push(r, 3.0, fw, fh);
        }
    }
    let mut moving = world.nonstop;
    if let Some(r) = req {
        if r == d.dir {
            moving = true;
        } else {
            d.pending = Some(r);
        }
    }
    if moving {
        let dir = d.dir;
        d.step(dir, fw, fh);
    }
    d.apply_turn(fw, fh);
    d.moving = moving || d.pending.is_some();

    // Dig-step loop sound follows actual movement.
    let moved = (d.x - d.last_pos.0).abs() >= 1.0 || (d.y - d.last_pos.1).abs() >= 1.0;
    if moved != d.stepping {
        d.stepping = moved;
        world.events.push(if moved { Event::StartLoop(Sound::DigStep) } else { Event::StopLoop(Sound::DigStep) });
    }
    d.last_pos = (d.x, d.y);
    let c = d.centre();
    world.carves.push(c);

    super::sacks::collide_digger(world);
    super::monsters::collide_digger(world);
}

fn respawn(world: &mut World) {
    world.digger.dead = false;
    world.digger.respawn_position();
    world.digger.frame = 0;
    world.lives = (world.lives - 1).max(0);
}
