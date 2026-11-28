//! Original interface graphics: menu buttons, dialogs, fonts.
//!
//! Menus are laid out in the original 640×480 menu frame; dialogs are drawn
//! over the 800×600 game frame. Buttons are 2-state images (normal on top,
//! highlighted below).

use std::collections::HashMap;

use macroquad::audio::{load_sound_from_bytes, Sound};
use macroquad::prelude::*;

use crate::assets::{self, load_bytes};

pub const MENU_W: f32 = 640.0;
pub const MENU_H: f32 = 480.0;

/// Interface files (without extension) and their format.
pub const FILES: &[(&str, &str)] = &[
    ("alp1", "bmp"), ("alp2", "bmp"), ("digit1", "bmp"), ("digit2", "bmp"),
    ("hsc_baby", "bmp"), ("hsc_cool", "bmp"), ("hsc_classic", "bmp"),
    ("m_adv_baby", "bmp"), ("m_adv_cool", "bmp"), ("m_audio", "bmp"), ("m_brightness", "bmp"),
    ("m_check", "bmp"), ("m_classic", "bmp"), ("m_exit_game", "bmp"), ("m_fon", "bmp"),
    ("m_fon_help1", "bmp"), ("m_fon_help2", "bmp"), ("m_fon_help3", "bmp"), ("m_fon_help4", "bmp"),
    ("m_fon_help5", "bmp"), ("m_fon_highscores", "bmp"), ("m_fon_password", "bmp"),
    ("m_full_800", "bmp"), ("m_game_speed", "bmp"), ("m_help", "bmp"), ("m_help_next", "bmp"),
    ("m_help_ok", "bmp"), ("m_help_prev", "bmp"), ("m_high_scores", "bmp"), ("m_joy", "bmp"),
    ("m_music", "bmp"), ("m_new_game", "bmp"), ("m_options", "bmp"), ("m_pasword", "bmp"),
    ("m_return", "bmp"), ("m_scrl", "bmp"), ("m_scrl_sdv", "bmp"), ("m_setting", "bmp"),
    ("m_sound", "bmp"), ("m_style_nonstop", "bmp"), ("m_style_normal", "bmp"), ("m_video", "bmp"),
    ("m_window_mode", "bmp"), ("qm_cancel", "bmp"), ("qm_no", "bmp"), ("qm_ok", "bmp"), ("qm_yes", "bmp"),
    ("logo", "jpg"), ("qmf_enter_name", "jpg"), ("qmf_exit_game2", "jpg"), ("qmf_game_over", "jpg"),
    ("qmf_inc_pasword", "jpg"), ("qmf_level_complete", "jpg"), ("qmf_pause", "jpg"),
];

pub struct Ui {
    tex: HashMap<String, Texture2D>,
    pub click: Option<Sound>,
    pub select: Option<Sound>,
}

fn decode_any(bytes: &[u8], ext: &str) -> Result<(u32, u32, Vec<u8>), String> {
    if ext == "jpg" {
        let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
            .map_err(|e| e.to_string())?
            .to_rgba8();
        Ok((img.width(), img.height(), img.into_raw()))
    } else {
        let b = crate::bmp::decode(bytes)?;
        // Black is transparent for buttons and sliders (colour key), like the original.
        Ok((b.width, b.height, b.with_color_key([0, 0, 0]).rgba))
    }
}

impl Ui {
    pub async fn load(lang_dir: Option<&str>, mut progress: impl FnMut()) -> Result<Ui, String> {
        let mut tex = HashMap::new();
        for (name, ext) in FILES {
            let mut bytes = None;
            if let Some(dir) = lang_dir {
                // Language override (same name; the RU files are BMP). Some
                // v1.6 images map to their v1.02 Russian equivalents.
                let file = match *name {
                    "m_adv_baby" => "m_normal_style",
                    "m_adv_cool" => "m_advanced_style",
                    "hsc_cool" => "hsc_advanced",
                    "m_fon_highscores" => "m_fon",
                    n => n,
                };
                for e in ["bmp", "jpg"] {
                    if let Ok(b) = load_file(&format!("{dir}/interface/{file}.{e}")).await {
                        bytes = Some((b, e));
                        break;
                    }
                }
            }
            let (data, e) = match bytes {
                Some(x) => x,
                None => (load_bytes(&format!("interface/{name}.{ext}")).await?, *ext),
            };
            let (w, h, mut rgba) = decode_any(&data, e)?;
            if name.starts_with("m_fon") || name.starts_with("qmf_") || *name == "logo" || name.starts_with("hsc_") {
                // Backgrounds and dialogs are opaque.
                rgba.chunks_exact_mut(4).for_each(|p| p[3] = 255);
            }
            let t = Texture2D::from_rgba8(w as u16, h as u16, &rgba);
            t.set_filter(FilterMode::Linear);
            tex.insert(name.to_string(), t);
            progress();
        }
        let snd = |b: Vec<u8>| async move { load_sound_from_bytes(&b).await.ok() };
        let click = snd(load_bytes("sounds/m_click.wav").await.unwrap_or_default()).await;
        let select = snd(load_bytes("sounds/m_select.wav").await.unwrap_or_default()).await;
        Ok(Ui { tex, click, select })
    }

    pub fn tex(&self, name: &str) -> &Texture2D {
        self.tex.get(name).unwrap_or_else(|| panic!("missing interface image {name}"))
    }

    pub fn draw(&self, name: &str, x: f32, y: f32) {
        draw_texture(self.tex(name), x, y, WHITE);
    }

    /// Two-state image (normal top half, highlighted bottom half).
    pub fn draw_button(&self, name: &str, x: f32, y: f32, highlighted: bool) {
        let t = self.tex(name);
        let h = t.height() / 2.0;
        draw_texture_ex(t, x, y, WHITE, DrawTextureParams {
            source: Some(Rect::new(0.0, if highlighted { h } else { 0.0 }, t.width(), h)),
            ..Default::default()
        });
    }

    pub fn button_size(&self, name: &str) -> Vec2 {
        let t = self.tex(name);
        vec2(t.width(), t.height() / 2.0)
    }

    /// Text in the original fonts (A–Z in `alp*`, 0–9 in `digit*`), 22 px per
    /// glyph; other characters leave a gap. `bright` picks the second colour.
    pub fn draw_text(&self, text: &str, x: f32, y: f32, bright: bool) -> f32 {
        let (alp, dig) = if bright { ("alp2", "digit2") } else { ("alp1", "digit1") };
        let mut cx = x;
        for c in text.chars() {
            let c = c.to_ascii_uppercase();
            let (tex, i) = match c {
                'A'..='Z' => (alp, c as u32 - 'A' as u32),
                '0'..='9' => (dig, c as u32 - '0' as u32),
                _ => {
                    cx += 14.0;
                    continue;
                }
            };
            draw_texture_ex(self.tex(tex), cx, y, WHITE, DrawTextureParams {
                source: Some(Rect::new(i as f32 * 22.0, 0.0, 22.0, 26.0)),
                ..Default::default()
            });
            cx += 22.0;
        }
        cx - x
    }

    pub fn text_width(text: &str) -> f32 {
        text.chars().map(|c| if c.is_ascii_alphanumeric() { 22.0 } else { 14.0 }).sum()
    }
}

/// Unify mouse, touch and keyboard for menus. Pointer positions are given in
/// frame coordinates (the caller maps screen → frame).
#[derive(Default, Clone, Copy)]
pub struct Pointer {
    pub pos: Option<Vec2>,
    pub pressed: bool,
}

pub fn pointer(game: Rect, frame_w: f32, frame_h: f32) -> Pointer {
    let map = |p: Vec2| vec2((p.x - game.x) / game.w * frame_w, (p.y - game.y) / game.h * frame_h);
    let mut out = Pointer::default();
    for t in touches() {
        out.pos = Some(map(t.position));
        if t.phase == TouchPhase::Started {
            out.pressed = true;
        }
    }
    if out.pos.is_none() {
        let (mx, my) = mouse_position();
        out.pos = Some(map(vec2(mx, my)));
        out.pressed = is_mouse_button_pressed(MouseButton::Left);
    }
    out
}

pub fn hit(p: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    p.x >= x && p.y >= y && p.x < x + w && p.y < y + h
}

pub fn _unused() -> &'static str {
    assets::ROOT
}
