//! Millennium Digger: The Artful Machine – browser port.
//!
//! Milestone 1: load the original v1.6 levels and render them with the
//! original earth/tunnel technique. Arrow keys / drag scroll, PageUp/PageDown
//! (or tap the left/right screen edge) switch levels.

mod bmp;
mod sim;
mod earth;
mod level;

use macroquad::prelude::*;

use bmp::Bitmap;
use earth::CELL;
use level::{Cell, Level};

const ASSETS: &str = "assets/data";
/// The original game renders an 800x600 frame: 40 px HUD + 800x560 playfield.
const VIEW_W: f32 = 800.0;
const VIEW_H: f32 = 600.0;
const HUD_H: f32 = 40.0;

async fn load_bytes(path: &str) -> Vec<u8> {
    load_file(&format!("{ASSETS}/{path}"))
        .await
        .unwrap_or_else(|e| panic!("failed to load {path}: {e}"))
}

async fn load_bitmap(path: &str) -> Bitmap {
    bmp::decode(&load_bytes(path).await).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn to_texture(b: &Bitmap) -> Texture2D {
    let t = Texture2D::from_rgba8(b.width as u16, b.height as u16, &b.rgba);
    t.set_filter(FilterMode::Nearest);
    t
}

struct Sprites {
    digger: Texture2D,
    diamond: Texture2D,
    gold: Texture2D,
}

struct LoadedLevel {
    level: Level,
    field: earth::Field,
    tiles: Vec<Texture2D>,
}

async fn load_level(level: &Level, masks: &[Vec<bool>]) -> LoadedLevel {
    let texture = load_bitmap(&format!("textures/{}", level.texture())).await;
    let tiles = earth::compose_tiles(&texture, masks).iter().map(to_texture).collect();
    LoadedLevel { level: level.clone(), field: earth::Field::from_level(level), tiles }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Millennium Digger".to_owned(),
        window_width: 800,
        window_height: 600,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let levels = level::parse(&String::from_utf8_lossy(&load_bytes("levels/def_baby.dlv").await));
    let mut mask_files = Vec::new();
    for i in 0..32 {
        mask_files.push(load_bytes(&format!("image/{}", earth::mask_file_name(i))).await);
    }
    let masks = earth::decode_masks(&mask_files).expect("masks");
    let key = [0, 0, 0];
    let sprites = Sprites {
        digger: to_texture(&load_bitmap("image/digger.bmp").await.with_color_key(key)),
        diamond: to_texture(&load_bitmap("image/crystal1.bmp").await.with_color_key(key)),
        gold: to_texture(&load_bitmap("image/gold.bmp").await.with_color_key(key)),
    };

    // Native dev convenience: `cargo run -- <level number>`.
    let mut index = std::env::args()
        .nth(1)
        .and_then(|a| a.parse::<usize>().ok())
        .map_or(0, |n| n.saturating_sub(1).min(levels.len() - 1));
    let mut current = load_level(&levels[index], &masks).await;
    let mut scroll = vec2(0.0, 0.0);
    let mut last_touch: Option<Vec2> = None;

    let target = render_target(VIEW_W as u32, VIEW_H as u32);
    target.texture.set_filter(FilterMode::Nearest);

    loop {
        // --- input -----------------------------------------------------------
        let mut change: i32 = 0;
        if is_key_pressed(KeyCode::PageDown) || is_key_pressed(KeyCode::N) {
            change = 1;
        }
        if is_key_pressed(KeyCode::PageUp) || is_key_pressed(KeyCode::P) {
            change = -1;
        }
        let speed = 600.0 * get_frame_time();
        if is_key_down(KeyCode::Left) { scroll.x -= speed; }
        if is_key_down(KeyCode::Right) { scroll.x += speed; }
        if is_key_down(KeyCode::Up) { scroll.y -= speed; }
        if is_key_down(KeyCode::Down) { scroll.y += speed; }

        // Touch / mouse drag scrolls; a tap near the left/right edge switches level.
        let (sw, sh) = (screen_width(), screen_height());
        let scale = (sw / VIEW_W).min(sh / VIEW_H);
        let pointer = touches().first().map(|t| t.position).or_else(|| {
            is_mouse_button_down(MouseButton::Left).then(|| mouse_position().into())
        });
        match (pointer, last_touch) {
            (Some(p), Some(prev)) => scroll -= (p - prev) / scale,
            (Some(p), None) if p.y > sh * 0.25 => {
                if p.x < sw * 0.1 { change = -1; }
                if p.x > sw * 0.9 { change = 1; }
            }
            _ => {}
        }
        last_touch = pointer;

        if change != 0 {
            index = (index as i32 + change).rem_euclid(levels.len() as i32) as usize;
            current = load_level(&levels[index], &masks).await;
            scroll = vec2(0.0, 0.0);
        }

        let lvl = &current.level;
        let world = vec2(lvl.width as f32 * CELL as f32, lvl.height as f32 * CELL as f32);
        let field = vec2(VIEW_W, VIEW_H - HUD_H);
        scroll.x = scroll.x.clamp(0.0, (world.x - field.x).max(0.0));
        scroll.y = scroll.y.clamp(0.0, (world.y - field.y).max(0.0));

        // --- draw into the 800x600 virtual screen ---------------------------
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIEW_W, VIEW_H));
        cam.render_target = Some(target.clone());
        set_camera(&cam);
        clear_background(BLACK);

        let origin = vec2(-scroll.x, HUD_H - scroll.y);
        for y in 0..lvl.height as i32 {
            for x in 0..lvl.width as i32 {
                let p = origin + vec2(x as f32, y as f32) * CELL as f32;
                if p.x < -(CELL as f32) || p.y < HUD_H - CELL as f32 || p.x > VIEW_W || p.y > VIEW_H {
                    continue;
                }
                draw_texture(&current.tiles[current.field.tile(x, y)], p.x, p.y, WHITE);
                let frame = |tex: &Texture2D, sx: f32, sy: f32| {
                    draw_texture_ex(tex, p.x, p.y, WHITE, DrawTextureParams {
                        source: Some(Rect::new(sx, sy, CELL as f32, CELL as f32)),
                        ..Default::default()
                    });
                };
                match lvl.cell(x, y) {
                    Some(Cell::Diamond) => frame(&sprites.diamond, 0.0, 0.0),
                    Some(Cell::Gold) => frame(&sprites.gold, 0.0, 0.0),
                    Some(Cell::DiggerStart) => frame(&sprites.digger, 0.0, 0.0),
                    Some(Cell::Special(c)) => {
                        draw_rectangle_lines(p.x + 2.0, p.y + 2.0, 36.0, 36.0, 2.0, MAGENTA);
                        draw_text(&c.to_string(), p.x + 12.0, p.y + 28.0, 30.0, MAGENTA);
                    }
                    _ => {}
                }
            }
        }

        draw_rectangle(0.0, 0.0, VIEW_W, HUD_H, Color::from_rgba(30, 40, 60, 255));
        draw_text(
            &format!("Level {} / {}   {}x{}   Fon={}   monsters={}   [PgUp/PgDn or tap edges]",
                lvl.number, levels.len(), lvl.width, lvl.height, lvl.texture(),
                lvl.param_i32("MonstrMax").unwrap_or(0)),
            10.0, 27.0, 22.0, WHITE,
        );

        // --- present, letterboxed --------------------------------------------
        set_default_camera();
        clear_background(BLACK);
        let size = vec2(VIEW_W, VIEW_H) * scale;
        draw_texture_ex(&target.texture, (sw - size.x) / 2.0, (sh - size.y) / 2.0, WHITE,
            DrawTextureParams { dest_size: Some(size), flip_y: true, ..Default::default() });

        next_frame().await;
    }
}
