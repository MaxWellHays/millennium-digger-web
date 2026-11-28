//! Screen layout and on-screen touch controls.
//!
//! - Desktop (no touch seen): the 800×600 game frame is scaled to fit.
//! - Touch, portrait: game at the top, d-pad and fire button below it.
//! - Touch, landscape: game centred, d-pad on the left, fire on the right.

use macroquad::prelude::*;

use crate::sim::field::{DOWN, LEFT, RIGHT, UP};
use crate::sim::Input;
use crate::{VIEW_H, VIEW_W};

pub struct Layout {
    pub game: Rect,
    pub show_controls: bool,
    pub pad_centre: Vec2,
    pub pad_radius: f32,
    pub fire_centre: Vec2,
    pub fire_radius: f32,
}

impl Layout {
    pub fn compute(sw: f32, sh: f32, touch: bool) -> Layout {
        let aspect = VIEW_W / VIEW_H;
        if !touch {
            let scale = (sw / VIEW_W).min(sh / VIEW_H);
            let (w, h) = (VIEW_W * scale, VIEW_H * scale);
            return Layout {
                game: Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h),
                show_controls: false,
                pad_centre: Vec2::ZERO,
                pad_radius: 0.0,
                fire_centre: Vec2::ZERO,
                fire_radius: 0.0,
            };
        }
        let short = sw.min(sh);
        if sh > sw {
            // Portrait: game on top, controls below.
            let min_controls = short * 0.55;
            let mut w = sw;
            let mut h = w / aspect;
            if sh - h < min_controls {
                h = (sh - min_controls).max(sh * 0.4);
                w = h * aspect;
            }
            let game = Rect::new((sw - w) / 2.0, 0.0, w, h);
            let area_top = h;
            let area_h = sh - h;
            let pad_radius = (area_h * 0.36).min(sw * 0.26);
            Layout {
                game,
                show_controls: true,
                pad_centre: vec2(sw * 0.3, area_top + area_h * 0.5),
                pad_radius,
                fire_centre: vec2(sw * 0.78, area_top + area_h * 0.5),
                fire_radius: pad_radius * 0.55,
            }
        } else {
            // Landscape: controls on both sides.
            let side_min = short * 0.3;
            let mut h = sh;
            let mut w = h * aspect;
            if sw - w < 2.0 * side_min {
                w = (sw - 2.0 * side_min).max(sw * 0.5);
                h = w / aspect;
            }
            let game = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);
            let side_w = (sw - w) / 2.0;
            let pad_radius = (side_w * 0.42).min(sh * 0.22);
            Layout {
                game,
                show_controls: true,
                pad_centre: vec2(side_w * 0.5, sh * 0.62),
                pad_radius,
                fire_centre: vec2(sw - side_w * 0.5, sh * 0.62),
                fire_radius: pad_radius * 0.6,
            }
        }
    }
}

pub struct Controls {
    touch_seen: bool,
    dir: Option<u8>,
    fire: bool,
}

impl Controls {
    pub fn new() -> Controls {
        Controls { touch_seen: false, dir: None, fire: false }
    }

    pub fn touch_seen(&self) -> bool {
        self.touch_seen
    }

    pub fn update(&mut self, layout: &Layout) {
        let touches = touches();
        if !touches.is_empty() {
            self.touch_seen = true;
        }
        self.dir = None;
        self.fire = false;
        if !layout.show_controls {
            return;
        }
        for t in touches {
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                continue;
            }
            let p = t.position;
            let d = p - layout.pad_centre;
            if d.length() <= layout.pad_radius * 1.6 && d.length() > layout.pad_radius * 0.12 {
                self.dir = Some(if d.x.abs() > d.y.abs() {
                    if d.x < 0.0 { LEFT } else { RIGHT }
                } else if d.y < 0.0 {
                    UP
                } else {
                    DOWN
                });
            }
            if (p - layout.fire_centre).length() <= layout.fire_radius * 1.5 {
                self.fire = true;
            }
        }
    }

    pub fn input(&self) -> Input {
        Input { dir: self.dir, fire: self.fire }
    }

    pub fn draw(&self, layout: &Layout) {
        if !layout.show_controls {
            return;
        }
        let c = layout.pad_centre;
        let r = layout.pad_radius;
        let base = Color::new(1.0, 1.0, 1.0, 0.12);
        let edge = Color::new(1.0, 1.0, 1.0, 0.35);
        let on = Color::new(1.0, 0.75, 0.2, 0.55);
        draw_circle(c.x, c.y, r, base);
        draw_circle_lines(c.x, c.y, r, 2.0, edge);
        for (dir, v) in [(LEFT, vec2(-1.0, 0.0)), (RIGHT, vec2(1.0, 0.0)), (UP, vec2(0.0, -1.0)), (DOWN, vec2(0.0, 1.0))] {
            let tip = c + v * r * 0.85;
            let back = c + v * r * 0.45;
            let side = vec2(-v.y, v.x) * r * 0.22;
            let col = if self.dir == Some(dir) { on } else { edge };
            draw_triangle(tip, back + side, back - side, col);
        }
        let f = layout.fire_centre;
        let fr = layout.fire_radius;
        draw_circle(f.x, f.y, fr, if self.fire { on } else { base });
        draw_circle_lines(f.x, f.y, fr, 2.0, edge);
        let size = fr * 0.5;
        let dims = measure_text("FIRE", None, size as u16, 1.0);
        draw_text("FIRE", f.x - dims.width / 2.0, f.y + dims.offset_y / 2.0, size, edge);
    }
}
