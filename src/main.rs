//! Millennium Digger: The Artful Machine – browser port.

mod assets;
mod bmp;
mod controls;
mod earth;
mod level;
mod password;
mod sim;

use macroquad::audio::{play_sound, stop_sound, PlaySoundParams};
use macroquad::prelude::*;

use assets::{Assets, SoundKey};
use controls::{Controls, Layout};
use earth::EarthLayer;
use level::Level;
use sim::field::{CELL, DOWN, LEFT, RIGHT, UP};
use sim::monsters::Kind;
use sim::sacks::State as SackState;
use sim::{Event, Input, Outcome, World};

/// The original renders an 800×600 frame: 40 px HUD + 800×560 playfield.
pub const VIEW_W: f32 = 800.0;
pub const VIEW_H: f32 = 600.0;
pub const HUD_H: f32 = 40.0;
/// Simulation ticks per second at GameSpeed 100 (the original runs 4 ticks per
/// 60 Hz frame; see docs/spec/game-loop.md).
pub const TICKS_PER_SECOND: f64 = 240.0;
pub const MAX_TICKS_PER_FRAME: i32 = 25;

fn window_conf() -> Conf {
    Conf {
        window_title: "Millennium Digger".to_owned(),
        window_width: 1024,
        window_height: 768,
        high_dpi: true,
        ..Default::default()
    }
}

struct Session {
    levels: Vec<Level>,
    classic: bool,
    index: usize,
    world: World,
    earth: EarthLayer,
    cam: Vec2,
}

enum Phase {
    Playing,
    LevelDone(i32),
    GameOver(i32),
}

async fn start_level(assets: &Assets, levels: Vec<Level>, classic: bool, index: usize, score: i32, lives: i32) -> Session {
    let lv = &levels[index];
    let seed = (macroquad::miniquad::date::now() * 1000.0) as u32 ^ (index as u32).wrapping_mul(2654435761);
    let world = World::new(lv, index as i32, classic, score, lives, seed);
    let tex_name = if classic { "textures/00.bmp".to_string() } else { format!("textures/{}", world.params.texture) };
    let texture = match assets::load_bitmap(&tex_name).await {
        Ok(b) => b,
        Err(_) => assets::load_bitmap("textures/00.bmp").await.expect("default texture"),
    };
    let earth = EarthLayer::new(&world.field, texture, &assets.masks);
    let mut s = Session { levels, classic, index, world, earth, cam: vec2(0.0, 0.0) };
    update_camera(&mut s);
    s
}

fn update_camera(s: &mut Session) {
    let (cx, cy) = s.world.digger.centre();
    let ww = (s.world.field.w * CELL) as f32;
    let wh = (s.world.field.h * CELL) as f32;
    let vh = VIEW_H - HUD_H;
    let x = if ww <= VIEW_W { (ww - VIEW_W) / 2.0 } else { (cx as f32 - VIEW_W / 2.0).clamp(0.0, ww - VIEW_W) };
    let y = if wh <= vh { (wh - vh) / 2.0 } else { (cy as f32 - vh / 2.0).clamp(0.0, wh - vh) };
    s.cam = vec2(x, y);
}

/// Column inside a 4-direction group of the original sheets: right, up, left, down.
fn dir_col(dir: u8) -> i32 {
    match dir {
        RIGHT => 0,
        UP => 1,
        LEFT => 2,
        DOWN => 3,
        _ => 0,
    }
}

fn draw_number(assets: &Assets, mut n: i32, x: f32, y: f32) {
    let digits: Vec<i32> = if n <= 0 {
        vec![0]
    } else {
        let mut v = Vec::new();
        while n > 0 {
            v.push(n % 10);
            n /= 10;
        }
        v.reverse();
        v
    };
    for (i, d) in digits.iter().enumerate() {
        assets.numbers.draw(0, *d, x + i as f32 * 20.0, y);
    }
}

fn draw_world(assets: &Assets, s: &mut Session) {
    let oy = HUD_H;
    let cam = s.cam;
    s.earth.draw(cam, 0.0, oy, VIEW_W, VIEW_H - HUD_H);
    let at = |x: f64, y: f64| (x as f32 - cam.x, y as f32 - cam.y + oy);
    let w = &s.world;

    for d in &w.diamonds {
        let (x, y) = at((d.cx * CELL) as f64, (d.cy * CELL) as f64);
        assets.crystal.draw_strip((d.anim / 15) % assets.crystal.frames(), x, y);
    }
    for b in &w.bonuses.list {
        let (x, y) = at((b.cx * CELL) as f64, (b.cy * CELL) as f64);
        let i = sim::bonuses::ALL.iter().position(|k| *k == b.kind).unwrap_or(0);
        let sheet = &assets.bonus[i];
        sheet.draw_strip(b.frame % sheet.frames().max(1), x, y);
    }
    for &(cx, cy) in &w.monsters.portals {
        let (x, y) = at((cx * CELL) as f64, (cy * CELL) as f64);
        assets.portal.draw_strip(w.monsters.portal_frame, x, y);
    }
    // Digger.
    let d = &w.digger;
    let (x, y) = at(d.x - 4.0, d.y - 4.0);
    if d.dead {
        assets.digger_dead.draw_strip(d.frame, x, y);
    } else {
        let alpha = if d.invisible > 0 { 0.35 } else { 1.0 };
        assets.digger.draw_tinted(dir_col(d.dir), d.frame, x, y, Color::new(1.0, 1.0, 1.0, alpha));
    }
    for m in &w.monsters.list {
        let (x, y) = at(m.x - 4.0, m.y - 4.0);
        let sheet = match (m.kind, m.flash) {
            (Kind::Weak, true) | (Kind::Common, _) => &assets.monsters[0],
            (Kind::Digger, _) => &assets.monsters[1],
            (Kind::Weak, false) => &assets.monsters[2],
            (Kind::Gunner, _) => &assets.monsters[3],
        };
        if m.dying > 0 {
            let a = (m.dying as f32 / sim::monsters::DYING_TICKS as f32).clamp(0.0, 1.0);
            sheet.draw_tinted(dir_col(m.dir), m.frame % sheet.rows, x, y, Color::new(1.0, 1.0, 1.0, a));
        } else {
            sheet.draw(dir_col(m.dir), m.frame % sheet.rows, x, y);
        }
    }
    for sk in &w.sacks {
        let (x, y) = at(sk.x, sk.y);
        let sheet = match sk.state {
            SackState::Resting => &assets.sack_rest,
            SackState::Wobbling => &assets.sack_wobble,
            SackState::Falling => &assets.sack_fall,
            SackState::Pile => &assets.gold,
        };
        sheet.draw_strip(sk.frame, x, y);
    }
    for b in &w.bullets {
        let (x, y) = at(b.x, b.y);
        if b.exploding {
            let sheet = if b.from_monster { &assets.expl_m } else { &assets.expl };
            sheet.draw_strip(b.frame, x, y);
        } else {
            let sheet = if b.from_monster { &assets.bullet_m } else { &assets.bullet };
            sheet.draw(dir_col(b.dir), b.frame, x, y);
        }
    }
}

fn draw_hud(assets: &Assets, s: &Session) {
    draw_texture(&assets.title, 0.0, 0.0, WHITE);
    let w = &s.world;
    draw_number(assets, w.score, 60.0, 4.0);
    let reload = w.params.gun_reload.max(1) as f32;
    let progress = (1.0 - w.digger.reload.max(0) as f32 / reload).clamp(0.0, 1.0);
    assets.guntime.draw(0, (progress * 6.0).round() as i32, 311.0, 6.0);
    let g = sim::bonuses::gauge(w);
    assets.bonustime.draw(0, 6 - (g * 6.0).round() as i32, 477.0, 6.0);
    draw_number(assets, s.index as i32 + 1, 610.0, 4.0);
    draw_number(assets, w.lives, 742.0, 4.0);
}

fn handle_events(assets: &Assets, events: &mut Vec<Event>) {
    for e in events.drain(..) {
        match e {
            Event::Play(s) => {
                if let Some(snd) = assets.sounds.get(&SoundKey::from(s)) {
                    play_sound(snd, PlaySoundParams { looped: false, volume: 0.9 });
                }
            }
            Event::StartLoop(s) => {
                if let Some(snd) = assets.sounds.get(&SoundKey::from(s)) {
                    play_sound(snd, PlaySoundParams { looped: true, volume: 0.7 });
                }
            }
            Event::StopLoop(s) => {
                if let Some(snd) = assets.sounds.get(&SoundKey::from(s)) {
                    stop_sound(snd);
                }
            }
        }
    }
}

fn keyboard_input() -> Input {
    let dir = if is_key_down(KeyCode::Left) {
        Some(LEFT)
    } else if is_key_down(KeyCode::Right) {
        Some(RIGHT)
    } else if is_key_down(KeyCode::Up) {
        Some(UP)
    } else if is_key_down(KeyCode::Down) {
        Some(DOWN)
    } else {
        None
    };
    let fire = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl) || is_key_down(KeyCode::Space);
    Input { dir, fire }
}

fn draw_loading(done: usize, total: usize) {
    clear_background(BLACK);
    let (w, h) = (screen_width(), screen_height());
    let bw = w * 0.6;
    let p = done as f32 / total.max(1) as f32;
    draw_rectangle_lines(w * 0.2, h * 0.5 - 10.0, bw, 20.0, 2.0, GRAY);
    draw_rectangle(w * 0.2 + 3.0, h * 0.5 - 7.0, (bw - 6.0) * p, 14.0, Color::from_rgba(230, 160, 40, 255));
    draw_text("Millennium Digger", w * 0.2, h * 0.5 - 24.0, 28.0, WHITE);
}

#[macroquad::main(window_conf)]
async fn main() {
    // Loading screen while assets arrive.
    let mut last = 0.0;
    let assets = match assets::load(|done, total| {
        let now = get_time();
        if now - last > 0.05 || done == total {
            last = now;
            draw_loading(done, total);
        }
    })
    .await
    {
        Ok(a) => a,
        Err(e) => loop {
            clear_background(BLACK);
            draw_text(&format!("Failed to load game data: {e}"), 20.0, 40.0, 24.0, RED);
            next_frame().await;
        },
    };

    let mode_file = "def_baby.dlv";
    let levels = level::parse(&assets.level_files[mode_file]);
    let start_index = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok()).map_or(0, |n| n.saturating_sub(1).min(levels.len() - 1));
    let mut session = start_level(&assets, levels, false, start_index, 0, 5).await;
    let mut phase = Phase::Playing;
    let mut controls = Controls::new();
    let target = render_target(VIEW_W as u32, VIEW_H as u32);
    target.texture.set_filter(FilterMode::Linear);
    let mut acc = 0.0f64;
    let game_speed = 100.0;

    loop {
        let layout = Layout::compute(screen_width(), screen_height(), controls.touch_seen());
        controls.update(&layout);
        let mut input = keyboard_input();
        let t = controls.input();
        if t.dir.is_some() {
            input.dir = t.dir;
        }
        input.fire |= t.fire;

        // Fixed-rate simulation.
        acc += get_frame_time() as f64 * TICKS_PER_SECOND * game_speed / 100.0;
        let mut ticks = acc.floor() as i32;
        acc -= ticks as f64;
        ticks = ticks.clamp(0, MAX_TICKS_PER_FRAME);
        match &mut phase {
            Phase::Playing => {
                for _ in 0..ticks {
                    session.world.tick(input);
                    for &(x, y) in &session.world.carves {
                        session.earth.carve(x, y);
                    }
                    session.earth.apply_field_changes(&mut session.world.field, &assets.masks);
                    if session.world.outcome != Outcome::Playing {
                        break;
                    }
                }
                handle_events(&assets, &mut session.world.events);
                update_camera(&mut session);
                match session.world.outcome {
                    Outcome::LevelComplete => phase = Phase::LevelDone(2 * TICKS_PER_SECOND as i32),
                    Outcome::GameOver => phase = Phase::GameOver(3 * TICKS_PER_SECOND as i32),
                    Outcome::Playing => {}
                }
            }
            Phase::LevelDone(t) => {
                *t -= ticks;
                if *t <= 0 {
                    let next = (session.index + 1) % session.levels.len();
                    let (score, lives) = (session.world.score, session.world.lives);
                    let levels = std::mem::take(&mut session.levels);
                    session = start_level(&assets, levels, session.classic, next, score, lives).await;
                    phase = Phase::Playing;
                }
            }
            Phase::GameOver(t) => {
                *t -= ticks;
                if *t <= 0 {
                    let levels = std::mem::take(&mut session.levels);
                    session = start_level(&assets, levels, session.classic, 0, 0, 5).await;
                    phase = Phase::Playing;
                }
            }
        }

        // Draw the 800×600 frame.
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIEW_W, VIEW_H));
        cam.render_target = Some(target.clone());
        set_camera(&cam);
        clear_background(BLACK);
        draw_world(&assets, &mut session);
        draw_hud(&assets, &session);
        match phase {
            Phase::LevelDone(_) => { draw_text("LEVEL COMPLETE", 270.0, 320.0, 40.0, YELLOW); }
            Phase::GameOver(_) => { draw_text("GAME OVER", 310.0, 320.0, 40.0, RED); }
            Phase::Playing => {}
        }

        // Present.
        set_default_camera();
        clear_background(BLACK);
        let g = layout.game;
        draw_texture_ex(&target.texture, g.x, g.y, WHITE, DrawTextureParams {
            dest_size: Some(vec2(g.w, g.h)),
            flip_y: true,
            ..Default::default()
        });
        controls.draw(&layout);

        next_frame().await;
    }
}
