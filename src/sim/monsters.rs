//! Monsters (`docs/spec/monsters.md`).

use super::field::{self, Field, CELL, DOWN, LEFT, NONE, RIGHT, UP};
use super::{overlap, Event, Sound, World};

pub const SIZE: f64 = 32.0;
pub const SPAWN_PERIOD: i32 = 400;
pub const DYING_TICKS: i32 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Common,
    Digger,
    Weak,
    Gunner,
}

impl Kind {
    pub fn life(self) -> i32 {
        match self {
            Kind::Common => i32::MAX,
            Kind::Digger => 1500,
            Kind::Weak => 3000,
            Kind::Gunner => 4000,
        }
    }
}

pub struct Monster {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    pub dir: u8,
    pub moving: bool,
    pub frame: i32,
    pub anim_tick: i32,
    pub life: i32,
    pub dying: i32,
    pub slow: i32,
    pub madness: i32,
    pub stuck: i32,
    /// Replacement type when this form ends (None = keep).
    pub replace: Option<Option<Kind>>,
    pub cell: (i32, i32),
    pub entry_dir: u8,
    /// Weak monsters flash in their last 500 ticks.
    pub flash: bool,
}

impl Monster {
    pub fn new(kind: Kind, x: f64, y: f64, field: &mut Field) -> Monster {
        let (cx, cy) = ((x as i32).div_euclid(CELL), (y as i32).div_euclid(CELL));
        field.dig_full(cx, cy);
        Monster {
            kind,
            x,
            y,
            dir: LEFT,
            moving: false,
            frame: 0,
            anim_tick: 0,
            life: kind.life(),
            dying: 0,
            slow: 0,
            madness: 0,
            stuck: 0,
            replace: None,
            cell: (cx, cy),
            entry_dir: LEFT,
            flash: false,
        }
    }

    pub fn alive(&self) -> bool {
        self.dying == 0 && self.replace.is_none()
    }

    pub fn ipos(&self) -> (i32, i32) {
        (self.x.round() as i32, self.y.round() as i32)
    }

    fn aligned(&self) -> bool {
        let (x, y) = self.ipos();
        x.rem_euclid(CELL) == 4 && y.rem_euclid(CELL) == 4
    }

    pub fn kill(&mut self) {
        self.dying = DYING_TICKS;
        self.frame = 0;
    }
}

pub struct Monsters {
    pub list: Vec<Monster>,
    pub portals: Vec<(i32, i32)>,
    pub max: i32,
    pub spawn_timer: i32,
    pub portal_frame: i32,
    portal_tick: i32,
}

impl Monsters {
    pub fn new(max: i32) -> Monsters {
        Monsters { list: Vec::new(), portals: Vec::new(), max, spawn_timer: SPAWN_PERIOD, portal_frame: 0, portal_tick: 0 }
    }

    /// `fn_monsters_place_from_field`: portals and pre-placed monsters.
    pub fn place_from_field(&mut self, field: &mut Field, events: &mut Vec<Event>) {
        for cx in 0..field.w {
            for cy in 0..field.h {
                let (x, y) = ((cx * CELL + 4) as f64, (cy * CELL + 4) as f64);
                let kind = match field.kind(cx, cy) {
                    field::KIND_PORTAL => {
                        self.portals.push((cx, cy));
                        continue;
                    }
                    field::KIND_MON_COMMON => Kind::Common,
                    field::KIND_MON_DIGGER => Kind::Digger,
                    field::KIND_MON_WEAK => Kind::Weak,
                    field::KIND_MON_GUNNER => Kind::Gunner,
                    _ => continue,
                };
                self.list.push(Monster::new(kind, x, y, field));
                events.push(Event::Play(Sound::MonstrBegin));
            }
        }
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn tick_portal_anim(&mut self) {
        self.portal_tick -= 1;
        if self.portal_tick < 0 {
            self.portal_tick = 15;
            self.portal_frame += 1;
            if self.portal_frame > 12 {
                self.portal_frame = 0;
            }
        }
    }
}

/// `fn_monsters_tick`.
pub fn tick(world: &mut World) {
    world.monsters.tick_portal_anim();
    // Spawning.
    let count = world.monsters.list.len() as i32;
    if count < world.monsters.max {
        world.monsters.spawn_timer -= 1;
        if world.monsters.spawn_timer < 1 && !world.monsters.portals.is_empty() {
            world.monsters.spawn_timer = SPAWN_PERIOD;
            let n = world.monsters.portals.len() as i32;
            let i = if n > 1 { world.rng.below(n) } else { 0 } as usize;
            let (cx, cy) = world.monsters.portals[i];
            let m = Monster::new(Kind::Common, (cx * CELL + 4) as f64, (cy * CELL + 4) as f64, &mut world.field);
            world.monsters.list.push(m);
            world.play(Sound::MonstrBegin);
        }
    }

    let mut i = 0;
    while i < world.monsters.list.len() {
        if let Some(rep) = world.monsters.list[i].replace {
            let old = world.monsters.list.remove(i);
            if let Some(kind) = rep {
                let mut m = Monster::new(kind, old.x, old.y, &mut world.field);
                m.dir = old.dir;
                m.moving = old.moving;
                m.cell = old.cell;
                m.entry_dir = old.entry_dir;
                world.monsters.list.insert(i, m);
                world.play(Sound::MonstrConversion);
                i += 1;
            }
            continue;
        }
        tick_one(world, i);
        i += 1;
    }
}

fn tick_one(world: &mut World, i: usize) {
    let m = &mut world.monsters.list[i];
    // Dying.
    if m.dying > 0 {
        m.dying -= 1;
        m.anim_tick += 1;
        if m.anim_tick % 10 == 0 {
            m.frame += 1;
        }
        if m.dying < 2 {
            m.replace = Some(None);
        }
        return;
    }
    // Animation.
    m.anim_tick += 1;
    if m.anim_tick % 15 == 0 {
        m.frame = (m.frame + 1) % 6;
    }
    // Slow bonus: move only on even counter values.
    if m.slow > 0 {
        m.slow -= 1;
        if m.slow > 0 && m.slow % 2 != 0 {
            return;
        }
    }
    // Madness: random direction every 40 ticks.
    if m.madness > 0 {
        m.madness -= 1;
        if m.madness % 40 == 0 {
            m.dir = world.rng.below(4) as u8;
        }
        step(world, i);
        return;
    }

    let kind = m.kind;
    match kind {
        Kind::Weak => {
            let m = &mut world.monsters.list[i];
            m.flash = m.life < 500 && (m.anim_tick % 150) < 75;
            m.life -= 1;
            if m.life < 1 {
                m.replace = Some(Some(Kind::Common));
                return;
            }
            if m.life % 3 == 0 {
                return;
            }
        }
        Kind::Digger | Kind::Gunner => {
            let m = &mut world.monsters.list[i];
            m.life -= 1;
            if kind == Kind::Gunner && m.stuck > 740 {
                m.replace = Some(Some(Kind::Digger));
                return;
            }
            if m.life < 1 && !m.moving {
                m.replace = Some(Some(Kind::Common));
                return;
            }
            if kind == Kind::Gunner && world.rng.chance(10) {
                let (x, y, dir) = (m.x, m.y, m.dir);
                super::bullets::fire_monster(world, x, y, dir);
            }
        }
        Kind::Common => {
            let m = &world.monsters.list[i];
            if !m.moving && m.slow < 1 {
                if m.stuck > 740 {
                    world.monsters.list[i].replace = Some(Some(Kind::Digger));
                    return;
                }
                if world.rng.chance(world.params.monster_red) {
                    world.monsters.list[i].replace = Some(Some(Kind::Digger));
                    return;
                }
                if world.rng.chance(world.params.monster_gun) && !world.classic {
                    world.monsters.list[i].replace = Some(Some(Kind::Gunner));
                    return;
                }
            }
        }
    }

    let m = &world.monsters.list[i];
    if !m.moving || m.aligned() && !m.moving {
        let dir = match m.kind {
            Kind::Digger => choose_digger(world, i),
            Kind::Weak => choose_tunnel(world, i, false),
            _ => choose_tunnel(world, i, true),
        };
        let m = &mut world.monsters.list[i];
        m.stuck = 0;
        if dir == NONE {
            m.moving = false;
        } else {
            m.dir = dir;
            m.moving = true;
        }
    } else {
        step(world, i);
    }
}

/// Move one step; stop moving when the next grid position is reached.
fn step(world: &mut World, i: usize) {
    let fw = (world.field.w * CELL) as f64;
    let fh = (world.field.h * CELL) as f64;
    let m = &mut world.monsters.list[i];
    m.stuck += 1;
    match m.dir {
        LEFT => m.x = (m.x - 1.0).max(4.0),
        RIGHT => m.x = (m.x + 1.0).min(fw - SIZE - 4.0),
        UP => m.y = (m.y - 1.0).max(4.0),
        DOWN => m.y = (m.y + 1.0).min(fh - SIZE - 4.0),
        _ => {}
    }
    let (x, y) = m.ipos();
    let along = if m.dir < 2 { x } else { y };
    if along.rem_euclid(CELL) == 4 {
        m.moving = false;
    }
    if m.kind == Kind::Weak {
        // Snap the cross axis to the grid line.
        if m.dir < 2 {
            m.y = ((y / CELL) * CELL + 4) as f64;
        } else {
            m.x = ((x / CELL) * CELL + 4) as f64;
        }
    }
    if m.kind == Kind::Digger {
        dig(world, i);
    }
}

/// Digger monsters dig like Digger.
fn dig(world: &mut World, i: usize) {
    let m = &mut world.monsters.list[i];
    let (x, y) = m.ipos();
    let (cx, cy) = (x.div_euclid(CELL), y.div_euclid(CELL));
    if (cx, cy) == m.cell {
        if (x + 4).rem_euclid(CELL) > 4 && m.dir == RIGHT {
            world.field.and_cell(cx, cy, !field::R);
            world.field.dig_ahead(cx + 1, cy, RIGHT);
        }
        if (y + 4).rem_euclid(CELL) > 7 && m.dir == DOWN {
            world.field.and_cell(cx, cy, !field::D);
            world.field.dig_ahead(cx, cy + 1, DOWN);
        }
    } else {
        let (pcx, pcy) = m.cell;
        let (entry, dir) = (m.entry_dir, m.dir);
        world.field.dig_pass(pcx, pcy, entry, dir);
        let m = &mut world.monsters.list[i];
        m.entry_dir = dir;
        m.cell = (cx, cy);
        world.field.dig_ahead(cx, cy, dir);
    }
    let m = &world.monsters.list[i];
    world.carves.push((m.x + SIZE / 2.0, m.y + SIZE / 2.0));
}

fn cell_of(m: &Monster) -> (i32, i32) {
    let (x, y) = m.ipos();
    (x.div_euclid(CELL), y.div_euclid(CELL))
}

/// Directions a tunnel monster can take from its cell.
fn tunnel_candidates(world: &World, m: &Monster) -> (Vec<u8>, u32) {
    let (cx, cy) = cell_of(m);
    let walls = world.field.walls(cx, cy).unwrap_or(0xf);
    let mut out = Vec::new();
    for dir in [LEFT, RIGHT, UP, DOWN] {
        if walls & field::side_bit(dir) != 0 {
            continue;
        }
        let (dx, dy) = field::dir_delta(dir);
        match world.field.walls(cx + dx, cy + dy) {
            Some(w) if w != 0xf => {}
            _ => continue,
        }
        // A resting sack in the way blocks the direction.
        let (nx, ny) = (cx + dx, cy + dy);
        if world.sacks.iter().any(|s| s.cell() == (nx, ny) && s.is_resting()) {
            continue;
        }
        out.push(dir);
    }
    (out, walls)
}

/// Common/gunner (`follow_trail`) and weak monsters in tunnels.
fn choose_tunnel(world: &mut World, i: usize, follow_trail: bool) -> u8 {
    let m = &world.monsters.list[i];
    let (cands, walls) = tunnel_candidates(world, m);
    let cur = m.dir;
    let (cx, cy) = cell_of(m);
    match cands.len() {
        0 => return NONE,
        1 => return cands[0],
        _ => {}
    }
    let horiz_wall = walls & (field::L | field::R) != 0;
    let vert_wall = walls & (field::U | field::D) != 0;
    let corner = horiz_wall && vert_wall;
    let random = |world: &mut World| cands[world.rng.below(cands.len() as i32) as usize];
    if corner {
        return random(world);
    }
    let keep_or_random = |world: &mut World| if cands.contains(&cur) { cur } else { cands[world.rng.below(cands.len() as i32) as usize] };
    if !follow_trail || world.rng.next() % 10000 < 2000 {
        return keep_or_random(world);
    }
    let mut best = -1;
    let mut best_dir = cands[0];
    for &dir in &cands {
        let (dx, dy) = field::dir_delta(dir);
        let v = world.digger.trail_at(cx + dx, cy + dy);
        if best <= v {
            best = v;
            best_dir = dir;
        }
    }
    if best == 0 { keep_or_random(world) } else { best_dir }
}

/// Digger monsters: head for Digger through anything.
fn choose_digger(world: &mut World, i: usize) -> u8 {
    let m = &world.monsters.list[i];
    let (cx, cy) = cell_of(m);
    let mut cands = Vec::new();
    if cx > 0 { cands.push(LEFT); }
    if cx < world.field.w - 1 { cands.push(RIGHT); }
    if cy > 0 { cands.push(UP); }
    if cy < world.field.h - 1 { cands.push(DOWN); }
    if cands.is_empty() {
        return NONE;
    }
    let (tx, ty) = (world.digger.x, world.digger.y);
    let mut best = f64::MAX;
    let mut best_dir = cands[0];
    for &dir in &cands {
        let (dx, dy) = field::dir_delta(dir);
        let (nx, ny) = (m.x + dx as f64, m.y + dy as f64);
        let dist = ((ny - ty).powi(2) + (nx - tx).powi(2)).sqrt();
        if dist < best {
            best = dist;
            best_dir = dir;
        }
    }
    let random = world.digger.invisible > 0 || world.rng.next() % 10000 < 2000;
    if random { cands[world.rng.below(cands.len() as i32) as usize] } else { best_dir }
}

/// `fn_collide_digger_monsters`: weak monsters get eaten, others kill Digger.
pub fn collide_digger(world: &mut World) {
    if world.digger.dead || world.digger.invisible > 0 {
        return;
    }
    let (dx, dy) = world.digger.ipos();
    for i in 0..world.monsters.list.len() {
        let m = &world.monsters.list[i];
        if !m.alive() {
            continue;
        }
        let (mx, my) = m.ipos();
        if overlap(mx + 10, my + 10, 22, 22, dx + 10, dy + 10, 22, 22) {
            if m.kind == Kind::Weak {
                world.monsters.list[i].kill();
                world.score += 500;
                world.monster_killed();
            } else {
                world.kill_digger();
                return;
            }
        }
    }
}

/// Monsters within 31 px of a point die (grenades). Returns true if any.
pub fn kill_near(world: &mut World, x: i32, y: i32) -> bool {
    for i in 0..world.monsters.list.len() {
        let m = &world.monsters.list[i];
        if !m.alive() {
            continue;
        }
        let (mx, my) = m.ipos();
        if (mx - x).abs() < 31 && (my - y).abs() < 31 {
            world.monsters.list[i].kill();
            world.score += 500;
            world.monster_killed();
            return true;
        }
    }
    false
}
