//! Drawing the game frame (800×600: HUD + playfield).

use macroquad::prelude::*;

use crate::assets::{Assets, Sheet};
use crate::earth::EarthLayer;
use crate::sim::field::{CELL, DOWN, LEFT, RIGHT, UP};
use crate::sim::monsters::Kind;
use crate::sim::sacks::State as SackState;
use crate::sim::{self, World};

pub const VIEW_W: f32 = 800.0;
pub const VIEW_H: f32 = 600.0;
pub const HUD_H: f32 = 40.0;

/// Column inside a 4-direction group of the original sheets: right, up, left, down.
pub fn dir_col(dir: u8) -> i32 {
    match dir {
        RIGHT => 0,
        UP => 1,
        LEFT => 2,
        DOWN => 3,
        _ => 0,
    }
}

pub fn draw_number(assets: &Assets, mut n: i32, x: f32, y: f32) {
    let mut digits = Vec::new();
    loop {
        digits.push(n.rem_euclid(10));
        n /= 10;
        if n <= 0 {
            break;
        }
    }
    for (i, d) in digits.iter().rev().enumerate() {
        assets.numbers.draw(0, *d, x + i as f32 * 20.0, y);
    }
}

/// Camera: centre on Digger, clamped to the level (centred if smaller).
pub fn camera_for(world: &World) -> Vec2 {
    let (cx, cy) = world.digger.centre();
    let ww = (world.field.w * CELL) as f32;
    let wh = (world.field.h * CELL) as f32;
    let vh = VIEW_H - HUD_H;
    let x = if ww <= VIEW_W { (ww - VIEW_W) / 2.0 } else { (cx as f32 - VIEW_W / 2.0).clamp(0.0, ww - VIEW_W) };
    let y = if wh <= vh { (wh - vh) / 2.0 } else { (cy as f32 - vh / 2.0).clamp(0.0, wh - vh) };
    vec2(x, y)
}

/// The sprites for the current mode (Classic has its own set).
struct Sprites<'a> {
    digger: &'a Sheet,
    digger_dead: &'a Sheet,
    common: &'a Sheet,
    digging: &'a Sheet,
    weak: &'a Sheet,
    gunner: &'a Sheet,
    crystal: &'a Sheet,
    sack_rest: &'a Sheet,
    sack_wobble: &'a Sheet,
    sack_fall: &'a Sheet,
    gold: &'a Sheet,
    bullet: &'a Sheet,
    bullet_m: &'a Sheet,
    expl: &'a Sheet,
    expl_m: &'a Sheet,
}

fn sprites(a: &Assets, classic: bool) -> Sprites<'_> {
    if classic {
        let c = &a.classic;
        Sprites {
            digger: &c.digger, digger_dead: &c.digger_dead, common: &c.monsters[0], digging: &c.monsters[1],
            weak: &c.monsters[2], gunner: &c.monsters[0], crystal: &c.crystal, sack_rest: &c.sack_rest,
            sack_wobble: &c.sack_wobble, sack_fall: &c.sack_fall, gold: &c.gold, bullet: &c.bullet,
            bullet_m: &c.bullet, expl: &c.expl, expl_m: &c.expl,
        }
    } else {
        Sprites {
            digger: &a.digger, digger_dead: &a.digger_dead, common: &a.monsters[0], digging: &a.monsters[1],
            weak: &a.monsters[2], gunner: &a.monsters[3], crystal: &a.crystal, sack_rest: &a.sack_rest,
            sack_wobble: &a.sack_wobble, sack_fall: &a.sack_fall, gold: &a.gold, bullet: &a.bullet,
            bullet_m: &a.bullet_m, expl: &a.expl, expl_m: &a.expl_m,
        }
    }
}

pub fn draw_world(assets: &Assets, world: &World, earth: &mut EarthLayer, cam: Vec2) {
    let oy = HUD_H;
    let sp = sprites(assets, world.classic);
    earth.draw(cam, 0.0, oy, VIEW_W, VIEW_H - HUD_H);
    let at = |x: f64, y: f64| (x as f32 - cam.x, y as f32 - cam.y + oy);
    let w = world;

    for d in &w.diamonds {
        let (x, y) = at((d.cx * CELL) as f64, (d.cy * CELL) as f64);
        sp.crystal.draw_strip((d.anim / 15) % sp.crystal.frames(), x, y);
    }
    for b in &w.bonuses.list {
        let (x, y) = at((b.cx * CELL) as f64, (b.cy * CELL) as f64);
        let i = sim::bonuses::ALL.iter().position(|k| *k == b.kind).unwrap_or(0);
        let sheet = if world.classic && i == 0 { &assets.classic.cherry } else { &assets.bonus[i] };
        sheet.draw_strip(b.frame % sheet.frames().max(1), x, y);
    }
    // Classic mode has no visible portal (its setup never loads `monstr_exit`).
    for &(cx, cy) in w.monsters.portals.iter().filter(|_| !world.classic) {
        let (x, y) = at((cx * CELL) as f64, (cy * CELL) as f64);
        assets.portal.draw_strip(w.monsters.portal_frame, x, y);
    }
    let d = &w.digger;
    let (x, y) = at(d.x - 4.0, d.y - 4.0);
    if d.dead {
        sp.digger_dead.draw_strip(d.frame, x, y);
    } else {
        let alpha = if d.invisible > 0 { 0.35 } else { 1.0 };
        sp.digger.draw_tinted(dir_col(d.dir), d.frame % sp.digger.rows, x, y, Color::new(1.0, 1.0, 1.0, alpha));
    }
    for m in &w.monsters.list {
        let (x, y) = at(m.x - 4.0, m.y - 4.0);
        let sheet = match (m.kind, m.flash) {
            (Kind::Weak, true) | (Kind::Common, _) => sp.common,
            (Kind::Digger, _) => sp.digging,
            (Kind::Weak, false) => sp.weak,
            (Kind::Gunner, _) => sp.gunner,
        };
        let a = if m.dying > 0 { (m.dying as f32 / sim::monsters::DYING_TICKS as f32).clamp(0.0, 1.0) } else { 1.0 };
        sheet.draw_tinted(dir_col(m.dir), m.frame % sheet.rows, x, y, Color::new(1.0, 1.0, 1.0, a));
    }
    for sk in &w.sacks {
        let (x, y) = at(sk.x, sk.y);
        let sheet = match sk.state {
            SackState::Resting => sp.sack_rest,
            SackState::Wobbling => sp.sack_wobble,
            SackState::Falling => sp.sack_fall,
            SackState::Pile => sp.gold,
        };
        sheet.draw_strip(sk.frame, x, y);
    }
    for b in &w.bullets {
        let (x, y) = at(b.x, b.y);
        if b.exploding {
            let sheet = if b.from_monster { sp.expl_m } else { sp.expl };
            sheet.draw_strip(b.frame, x, y);
        } else {
            let sheet = if b.from_monster { sp.bullet_m } else { sp.bullet };
            sheet.draw(dir_col(b.dir), b.frame % sheet.rows, x, y);
        }
    }
}

pub fn draw_hud(assets: &Assets, world: &World, level_number: i32) {
    draw_texture(&assets.title, 0.0, 0.0, WHITE);
    draw_number(assets, world.score, 60.0, 4.0);
    let reload = world.params.gun_reload.max(1) as f32;
    let progress = (1.0 - world.digger.reload.max(0) as f32 / reload).clamp(0.0, 1.0);
    assets.guntime.draw(0, (progress * 6.0).round() as i32, 311.0, 6.0);
    let g = sim::bonuses::gauge(world);
    assets.bonustime.draw(0, 6 - (g * 6.0).round() as i32, 477.0, 6.0);
    draw_number(assets, level_number, 610.0, 4.0);
    draw_number(assets, world.lives, 742.0, 4.0);
    if world.bonuses.key_invert > 0 {
        // The original swaps the controls silently; a faint tint helps players.
        draw_rectangle(0.0, HUD_H, VIEW_W, VIEW_H - HUD_H, Color::new(0.6, 0.0, 0.8, 0.08));
    }
}

/// Brightness overlay: 50 = unchanged.
pub fn draw_brightness(brightness: i32, w: f32, h: f32) {
    let b = (brightness - 50) as f32 / 50.0;
    if b > 0.0 {
        draw_rectangle(0.0, 0.0, w, h, Color::new(1.0, 1.0, 1.0, b * 0.25));
    } else if b < 0.0 {
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, -b * 0.5));
    }
}
