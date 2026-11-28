//! Millennium Digger: The Artful Machine – browser port.

mod app;
mod assets;
mod bmp;
mod controls;
mod earth;
mod level;
mod music;
mod password;
mod platform;
mod render;
mod settings;
mod sim;
mod storage;
mod ui;

use macroquad::audio::{play_sound, stop_sound, PlaySoundParams};
use macroquad::prelude::*;

use app::{App, Frame};
use assets::{Assets, SoundKey};
use controls::{Controls, Layout};
use render::{VIEW_H, VIEW_W};
use sim::field::{DOWN, LEFT, RIGHT, UP};
use sim::{Event, Input};
use ui::{Ui, MENU_H, MENU_W};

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

fn handle_events(assets: &Assets, events: &mut Vec<Event>, volume: f32) {
    for e in events.drain(..) {
        match e {
            Event::Play(s) => {
                if let Some(snd) = assets.sounds.get(&SoundKey::from(s)) {
                    play_sound(snd, PlaySoundParams { looped: false, volume });
                }
            }
            Event::StartLoop(s) => {
                if let Some(snd) = assets.sounds.get(&SoundKey::from(s)) {
                    play_sound(snd, PlaySoundParams { looped: true, volume: volume * 0.8 });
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

fn stop_loops(assets: &Assets) {
    for s in [sim::Sound::DigStep, sim::Sound::FirePlay] {
        if let Some(snd) = assets.sounds.get(&SoundKey::from(s)) {
            stop_sound(snd);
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

fn present(target: &RenderTarget, rect: Rect) {
    draw_texture_ex(&target.texture, rect.x, rect.y, WHITE, DrawTextureParams {
        dest_size: Some(vec2(rect.w, rect.h)),
        flip_y: true,
        ..Default::default()
    });
}

#[macroquad::main(window_conf)]
async fn main() {
    let ui_total = ui::FILES.len();
    let base_total = 32 + 3 + 28 + 13 + assets::ALL_SOUNDS.len();
    let mut last = 0.0;
    let assets = match assets::load(|done, _| {
        let now = get_time();
        if now - last > 0.05 {
            last = now;
            draw_loading(done, base_total + ui_total);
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
    let mut ui_done = 0;
    let start_lang = settings::Settings::load().effective_language();
    let lang_dir = |l: &str| if l == "ru" { Some("assets/lang/ru") } else { None };
    let mut ui = match Ui::load(lang_dir(start_lang), || {
        ui_done += 1;
        draw_loading(base_total + ui_done, base_total + ui_total);
    })
    .await
    {
        Ok(u) => u,
        Err(e) => loop {
            clear_background(BLACK);
            draw_text(&format!("Failed to load interface: {e}"), 20.0, 40.0, 24.0, RED);
            next_frame().await;
        },
    };

    // Music: SoundFont + the original MIDI files.
    draw_loading(base_total + ui_total, base_total + ui_total);
    next_frame().await;
    let soundfont = load_file("assets/soundfont/TimGM6mb.sf2").await.ok();
    let mut midis = Vec::new();
    for name in ["menu", "g_1", "g_2", "g_3", "g_4", "g_5", "c_classic", "c_remix7"] {
        if let Ok(b) = assets::load_bytes(&format!("music/{name}.mid")).await {
            midis.push((name.to_string(), b));
        }
    }
    let mut music = music::Music::new(soundfont, midis);

    let mut app = App::new();
    let mut controls = Controls::new();
    let game_target = render_target(VIEW_W as u32, VIEW_H as u32);
    game_target.texture.set_filter(FilterMode::Linear);
    let menu_target = render_target(MENU_W as u32, MENU_H as u32);
    menu_target.texture.set_filter(FilterMode::Linear);
    let mut acc = 0.0f64;
    let mut prev_pad = platform::Pad::default();

    // Native dev convenience: `cargo run -- <level>` starts Baby at that level.
    if let Some(n) = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok()) {
        let s = app::start_session(&assets, 1, n.saturating_sub(1), 0, 5).await;
        app.begin_game(s);
    }

    loop {
        let dt = get_frame_time().min(0.25);
        let in_play = app.in_play();
        let layout = Layout::compute(screen_width(), screen_height(), controls.touch_seen() && in_play);
        controls.update(&layout, in_play);
        let (fw, fh) = match app.frame() {
            Frame::Game => (VIEW_W, VIEW_H),
            Frame::Menu => (MENU_W, MENU_H),
        };
        let pointer = if controls.consumed_touch() { ui::Pointer::default() } else { ui::pointer(layout.game, fw, fh) };

        // Gamepad (Options → Game settings → Joystick).
        let pad = if app.settings.gamepad { platform::gamepad() } else { platform::Pad::default() };
        if controls.menu_pressed() || (pad.menu && !prev_pad.menu) {
            app.pause();
        }
        if let Some((mode, level, score, lives)) = app.update(&ui, pointer, dt) {
            stop_loops(&assets);
            let s = app::start_session(&assets, mode, level, score, lives).await;
            app.begin_game(s);
            acc = 0.0;
        }
        if !app.in_play() {
            stop_loops(&assets);
        }
        if app.reload_ui {
            app.reload_ui = false;
            let lang = app.settings.effective_language();
            if let Ok(u) = Ui::load(lang_dir(lang), || {}).await {
                ui = u;
            }
        }

        // Fixed-rate simulation.
        let speed = app.settings.game_speed as f64 / 100.0;
        acc += dt as f64 * TICKS_PER_SECOND * speed;
        let ticks = (acc.floor() as i32).clamp(0, MAX_TICKS_PER_FRAME);
        acc -= acc.floor();
        let mut input = keyboard_input();
        if input.dir.is_none() {
            input.dir = if pad.left { Some(LEFT) } else if pad.right { Some(RIGHT) } else if pad.up { Some(UP) } else if pad.down { Some(DOWN) } else { None };
        }
        input.fire |= pad.fire;
        prev_pad = pad;
        let t = controls.input();
        if t.dir.is_some() {
            input.dir = t.dir;
        }
        input.fire |= t.fire;
        app.tick_game(&assets, ticks, input);
        let volume = app.settings.sound_volume as f32 / 255.0;
        if let Some(s) = app.game_session() {
            // Short vibration on phones when Digger dies or the level ends.
            if s.world.events.iter().any(|e| matches!(e, Event::Play(sim::Sound::DigKill))) {
                platform::vibrate(120);
            }
            if s.world.events.iter().any(|e| matches!(e, Event::Play(sim::Sound::DigVictory))) {
                platform::vibrate(60);
            }
            handle_events(&assets, &mut s.world.events, volume);
        }

        // Music follows the screen: menu theme in menus, the level's track in game.
        music.set_volume(app.settings.music_volume as f32 / 255.0);
        let track = match app.frame() {
            Frame::Menu => Some("menu".to_string()),
            Frame::Game => app.game_session().map(|s| s.music.clone()),
        };
        if let Some(t) = track {
            if music.has(&t) {
                music.play(&t);
            }
        }

        match app.frame() {
            Frame::Game => {
                let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIEW_W, VIEW_H));
                cam.render_target = Some(game_target.clone());
                set_camera(&cam);
                app.draw_game_frame(&assets, &ui, pointer);
            }
            Frame::Menu => {
                let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, MENU_W, MENU_H));
                cam.render_target = Some(menu_target.clone());
                set_camera(&cam);
                app.draw_menu_frame(&ui, pointer);
            }
        }
        set_default_camera();
        clear_background(BLACK);
        match app.frame() {
            Frame::Game => present(&game_target, layout.game),
            Frame::Menu => present(&menu_target, layout.game),
        }
        controls.draw(&layout, app.in_play());

        next_frame().await;
    }
}
