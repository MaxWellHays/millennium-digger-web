//! Gold sacks (`docs/spec/gold.md`).

use super::field::{CELL, DOWN, LEFT, NONE, RIGHT, UP};
use super::monsters::Kind;
use super::rng::Rng;
use super::{overlap, Event, Sound, World};

pub const SIZE: i32 = 40;
pub const ANIM_PERIOD: i32 = 45;
pub const FALL_SPEED: f64 = 3.0;
pub const PUSH_SPEED: f64 = 0.5;
pub const PILE_TUNNEL_LIFE: i32 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Resting,
    Wobbling,
    Falling,
    Pile,
}

pub struct Sack {
    pub x: f64,
    pub y: f64,
    pub state: State,
    /// Push direction while resting (LEFT/RIGHT) or NONE.
    pub push_dir: u8,
    pub timer: i32,
    pub fall_dist: f64,
    pub frame: i32,
    pub anim_tick: i32,
    pub pile_life: i32,
    pub row: i32,
    pub gone: bool,
}

impl Sack {
    pub fn new(cx: i32, cy: i32, classic: bool, level_index: i32, rng: &mut Rng) -> Sack {
        Sack {
            x: (cx * CELL) as f64,
            y: (cy * CELL) as f64,
            state: State::Resting,
            push_dir: NONE,
            timer: 0,
            fall_dist: 0.0,
            frame: 0,
            anim_tick: rng.below(ANIM_PERIOD),
            pile_life: if classic { (2000 - 100 * level_index).max(400) } else { i32::MAX },
            row: cy,
            gone: false,
        }
    }

    pub fn ipos(&self) -> (i32, i32) {
        (self.x.round() as i32, self.y.round() as i32)
    }

    pub fn cell(&self) -> (i32, i32) {
        let (x, y) = self.ipos();
        ((x + SIZE / 2).div_euclid(CELL), y.div_euclid(CELL))
    }

    pub fn is_resting(&self) -> bool {
        self.state == State::Resting
    }

    fn set_state(&mut self, s: State) {
        self.state = s;
        self.frame = 0;
    }
}

pub fn frames(state: State) -> i32 {
    match state {
        State::Resting => 4,
        State::Wobbling => 3,
        State::Falling => 3,
        State::Pile => 11,
    }
}

/// `fn_gold_tick`.
pub fn tick(world: &mut World) {
    for i in 0..world.sacks.len() {
        tick_one(world, i);
    }
    world.sacks.retain(|s| !s.gone);
}

fn tick_one(world: &mut World, i: usize) {
    let fw = (world.field.w * CELL) as f64;
    let s = &mut world.sacks[i];
    s.anim_tick += 1;
    if s.anim_tick % ANIM_PERIOD == 0 {
        s.frame = (s.frame + 1) % frames(s.state);
    }
    match s.state {
        State::Resting => {
            if s.push_dir == LEFT {
                s.x = (s.x - PUSH_SPEED).max(0.0);
            } else if s.push_dir == RIGHT {
                s.x = (s.x + PUSH_SPEED).min(fw - SIZE as f64);
            }
            let x = s.x.round() as i32;
            if s.x.fract() == 0.0 && x.rem_euclid(CELL) == 0 {
                s.push_dir = NONE;
                let (cx, cy) = (x / CELL, s.y.round() as i32 / CELL);
                s.row = cy;
                if !world.field.solid_for_sack(cx, cy + 1) {
                    let below_top_open = world.field.walls(cx, cy + 1).map_or(false, |w| w & 8 == 0);
                    s.timer = if below_top_open { 66 } else { 200 };
                    s.set_state(State::Wobbling);
                    world.events.push(Event::Play(Sound::GoldBump));
                }
            }
        }
        State::Wobbling => {
            s.timer -= 1;
            if s.timer < 1 {
                s.set_state(State::Falling);
                s.fall_dist = 0.0;
            }
        }
        State::Falling => {
            let cx = (s.x.round() as i32 + SIZE / 2).div_euclid(CELL);
            let cur_bottom = (s.y.round() as i32 + SIZE - 1).div_euclid(CELL);
            let next_y = s.y + FALL_SPEED;
            let next_bottom = (next_y.round() as i32 + SIZE - 1).div_euclid(CELL);
            if next_bottom != cur_bottom && world.field.solid_for_sack(cx, next_bottom) {
                // Land on top of the solid cell.
                s.y = ((next_bottom - 1) * CELL) as f64;
                let row = next_bottom - 1;
                s.row = row;
                if s.fall_dist > (CELL + 3) as f64 {
                    s.set_state(State::Pile);
                    if world.field.walls(cx, row).map_or(false, |w| w != 0xf) {
                        s.pile_life = s.pile_life.min(PILE_TUNNEL_LIFE);
                    }
                    world.events.push(Event::Play(Sound::Gold0));
                } else {
                    s.set_state(State::Resting);
                }
                s.fall_dist = 0.0;
            } else {
                s.y = next_y;
                s.fall_dist += FALL_SPEED;
                if next_bottom != cur_bottom {
                    // Entered a new row: open the walls between the cells.
                    if !world.field.is_earth(cx, cur_bottom) {
                        world.field.and_cell(cx, cur_bottom, !super::field::D);
                    }
                    if !world.field.is_earth(cx, next_bottom) {
                        world.field.and_cell(cx, next_bottom, !super::field::U);
                    }
                }
            }
        }
        State::Pile => {
            s.pile_life -= 1;
            if s.pile_life < 1 {
                s.gone = true;
            }
        }
    }
    collide_monsters(world, i);
}

/// Try to push resting sack `i` in `dir`; false if blocked.
fn try_push(world: &mut World, i: usize, dir: u8) -> bool {
    let fw = world.field.w * CELL;
    let s = &world.sacks[i];
    let (x, y) = s.ipos();
    let nx = if dir == LEFT { x - 1 } else { x + 1 };
    if nx < 0 || nx + SIZE > fw {
        return false;
    }
    // Earth in the way blocks.
    let edge = if dir == LEFT { nx } else { nx + SIZE - 1 };
    if world.field.is_earth(edge.div_euclid(CELL), (y + SIZE / 2).div_euclid(CELL)) {
        return false;
    }
    // Chain-push another resting sack.
    for j in 0..world.sacks.len() {
        if j == i || world.sacks[j].state != State::Resting {
            continue;
        }
        let (ox, oy) = world.sacks[j].ipos();
        if (oy - y).abs() < SIZE && overlap(nx, y, SIZE, SIZE, ox, oy, SIZE, SIZE) && ((dir == LEFT && ox < x) || (dir == RIGHT && ox > x)) {
            if !try_push(world, j, dir) {
                return false;
            }
        }
    }
    world.sacks[i].push_dir = dir;
    true
}

/// `fn_collide_digger_gold`.
pub fn collide_digger(world: &mut World) {
    if world.digger.dead {
        return;
    }
    let fw = (world.field.w * CELL) as f64;
    let fh = (world.field.h * CELL) as f64;
    for i in 0..world.sacks.len() {
        let (dx, dy) = world.digger.ipos();
        let (sx, sy) = world.sacks[i].ipos();
        if !overlap(sx + 4, sy + 4, SIZE - 8, SIZE - 8, dx, dy, 32, 32) {
            continue;
        }
        let ddir = world.digger.dir;
        match world.sacks[i].state {
            State::Resting => {
                if ddir == LEFT || ddir == RIGHT {
                    if try_push(world, i, ddir) {
                        world.digger.push(super::field::opposite(ddir), 1.0, fw, fh);
                    } else {
                        world.digger.push(super::field::opposite(ddir), 8.0, fw, fh);
                    }
                } else if (dx - sx).abs() < 10 + 4 {
                    world.digger.push(super::field::opposite(ddir), 8.0, fw, fh);
                }
            }
            State::Wobbling => {
                world.digger.push(super::field::opposite(ddir), 4.0, fw, fh);
                if ddir == UP {
                    world.sacks[i].timer = 100;
                }
            }
            State::Falling => {
                if sy + 8 < dy {
                    world.kill_digger();
                    return;
                }
            }
            State::Pile => {
                world.score += 500;
                world.events.push(Event::Play(Sound::DigGold));
                world.sacks[i].gone = true;
            }
        }
    }
    let _ = DOWN;
}

/// `fn_collide_monster_gold` for sack `i`.
fn collide_monsters(world: &mut World, i: usize) {
    let (sx, sy) = world.sacks[i].ipos();
    let state = world.sacks[i].state;
    for j in 0..world.monsters.list.len() {
        let m = &world.monsters.list[j];
        if !m.alive() {
            continue;
        }
        let (mx, my) = m.ipos();
        if !overlap(sx + 3, sy, SIZE - 6, SIZE - 6, mx + 3, my, 26, 26) {
            continue;
        }
        match state {
            State::Falling => {
                if (mx - sx).abs() <= SIZE * 3 / 4 && my > sy + 8 {
                    world.monsters.list[j].kill();
                    world.monster_killed();
                }
            }
            State::Pile => {
                if world.monsters.list[j].kind != Kind::Weak || true {
                    world.sacks[i].gone = true;
                }
            }
            _ => {
                let m = &mut world.monsters.list[j];
                m.dir = super::field::opposite(m.dir);
            }
        }
    }
}
