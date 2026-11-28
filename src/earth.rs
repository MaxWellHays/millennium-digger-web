//! Earth rendering.
//!
//! The level texture (`Fon=`, 80×40) has the earth in its left half and the
//! tunnel floor in its right half, tiled per 40×40 cell. A per-pixel mask says
//! which half shows. It starts from the original 1-bit cell masks
//! (`fon_*.bmp`, chosen from the field cell values) and tunnels are then carved
//! into it as diggers move: a 34 px circle at the digger's centre each tick,
//! which reproduces the original's 34 px wide tunnels with a rounded front.
//!
//! The image is split into chunks so only the changed parts are re-uploaded.

use macroquad::prelude::*;

use crate::bmp::{self, Bitmap};
use crate::sim::field::{Field, CELL};

pub const CHUNK: i32 = 160;
pub const CARVE_RADIUS: f64 = 17.0;

/// Mask file names in index order: 0..15 `fon_UDLR`, 16..31 `fon_xUDLR`.
pub fn mask_file_name(index: usize) -> String {
    let x = if index & 0x10 != 0 { "x" } else { "" };
    format!("fon_{x}{}{}{}{}.bmp", (index >> 3) & 1, (index >> 2) & 1, (index >> 1) & 1, index & 1)
}

/// Decode the 32 masks: `true` = earth pixel (black).
pub fn decode_masks(files: &[Vec<u8>]) -> Result<Vec<Vec<bool>>, String> {
    files
        .iter()
        .map(|d| Ok(bmp::decode(d)?.rgba.chunks_exact(4).map(|p| p[0] < 128).collect()))
        .collect()
}

struct Chunk {
    image: Image,
    texture: Texture2D,
    dirty: bool,
}

pub struct EarthLayer {
    pub w: i32,
    pub h: i32,
    /// true = tunnel.
    tunnel: Vec<bool>,
    texture: Bitmap,
    chunks: Vec<Chunk>,
    cols: i32,
}

impl EarthLayer {
    pub fn new(field: &Field, texture: Bitmap, masks: &[Vec<bool>]) -> EarthLayer {
        let (w, h) = (field.w * CELL, field.h * CELL);
        let mut layer = EarthLayer { w, h, tunnel: vec![false; (w * h) as usize], texture, chunks: Vec::new(), cols: 0 };
        for cy in 0..field.h {
            for cx in 0..field.w {
                layer.apply_mask(cx, cy, &masks[field.mask_index(cx, cy)], false);
            }
        }
        let cols = (w + CHUNK - 1) / CHUNK;
        let rows = (h + CHUNK - 1) / CHUNK;
        layer.cols = cols;
        for r in 0..rows {
            for c in 0..cols {
                let cw = CHUNK.min(w - c * CHUNK) as u16;
                let ch = CHUNK.min(h - r * CHUNK) as u16;
                let image = Image::gen_image_color(cw, ch, BLACK);
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Nearest);
                layer.chunks.push(Chunk { image, texture, dirty: true });
            }
        }
        for i in 0..layer.chunks.len() {
            layer.refresh_chunk_region(i, 0, 0, CHUNK, CHUNK);
        }
        layer
    }

    /// Set the cell's pixels from a mask; with `union` only adds tunnel.
    fn apply_mask(&mut self, cx: i32, cy: i32, mask: &[bool], union: bool) {
        for y in 0..CELL {
            for x in 0..CELL {
                let earth = mask[(y * CELL + x) as usize];
                let i = ((cy * CELL + y) * self.w + cx * CELL + x) as usize;
                if union {
                    self.tunnel[i] |= !earth;
                } else {
                    self.tunnel[i] = !earth;
                }
            }
        }
    }

    fn pixel(&self, x: i32, y: i32) -> [u8; 4] {
        let tunnel = self.tunnel[(y * self.w + x) as usize];
        let tx = (x % CELL) as u32 + if tunnel { CELL as u32 } else { 0 };
        let ty = (y % CELL) as u32;
        self.texture.pixel(tx.min(self.texture.width - 1), ty.min(self.texture.height - 1))
    }

    fn refresh_chunk_region(&mut self, index: usize, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (c, r) = (index as i32 % self.cols, index as i32 / self.cols);
        let (ox, oy) = (c * CHUNK, r * CHUNK);
        let cw = self.chunks[index].image.width as i32;
        let ch = self.chunks[index].image.height as i32;
        for y in y0.max(0)..y1.min(ch) {
            for x in x0.max(0)..x1.min(cw) {
                let p = self.pixel(ox + x, oy + y);
                self.chunks[index].image.set_pixel(x as u32, y as u32, Color::from_rgba(p[0], p[1], p[2], 255));
            }
        }
        self.chunks[index].dirty = true;
    }

    /// Refresh the composed image for a world-space rectangle.
    fn refresh(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (x0, y0) = (x0.max(0), y0.max(0));
        let (x1, y1) = (x1.min(self.w), y1.min(self.h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for r in y0 / CHUNK..=(y1 - 1) / CHUNK {
            for c in x0 / CHUNK..=(x1 - 1) / CHUNK {
                let index = (r * self.cols + c) as usize;
                let (ox, oy) = (c * CHUNK, r * CHUNK);
                self.refresh_chunk_region(index, x0 - ox, y0 - oy, x1 - ox, y1 - oy);
            }
        }
    }

    /// Carve a tunnel circle centred at (cx, cy).
    pub fn carve(&mut self, cx: f64, cy: f64) {
        let r = CARVE_RADIUS;
        let (x0, y0) = ((cx - r).floor() as i32, (cy - r).floor() as i32);
        let (x1, y1) = ((cx + r).ceil() as i32, (cy + r).ceil() as i32);
        let mut changed = false;
        for y in y0.max(0)..y1.min(self.h) {
            for x in x0.max(0)..x1.min(self.w) {
                let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                if dx * dx + dy * dy <= r * r {
                    let i = (y * self.w + x) as usize;
                    if !self.tunnel[i] {
                        self.tunnel[i] = true;
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.refresh(x0, y0, x1, y1);
        }
    }

    /// Apply field changes: eroded earth cells gain tunnel from their mask.
    pub fn apply_field_changes(&mut self, field: &mut Field, masks: &[Vec<bool>]) {
        let dirty = std::mem::take(&mut field.dirty);
        for (cx, cy) in dirty {
            if field.is_earth(cx, cy) {
                let idx = field.mask_index(cx, cy);
                self.apply_mask(cx, cy, &masks[idx], true);
                self.refresh(cx * CELL, cy * CELL, cx * CELL + CELL, cy * CELL + CELL);
            }
        }
    }

    /// Upload changed chunks and draw the part visible from `cam` (world
    /// coordinates of the top-left) at screen offset `(sx, sy)` with size `(vw, vh)`.
    pub fn draw(&mut self, cam: Vec2, sx: f32, sy: f32, vw: f32, vh: f32) {
        for (i, chunk) in self.chunks.iter_mut().enumerate() {
            let (c, r) = (i as i32 % self.cols, i as i32 / self.cols);
            let (ox, oy) = ((c * CHUNK) as f32, (r * CHUNK) as f32);
            let (w, h) = (chunk.image.width as f32, chunk.image.height as f32);
            if ox + w < cam.x || oy + h < cam.y || ox > cam.x + vw || oy > cam.y + vh {
                continue;
            }
            if chunk.dirty {
                chunk.texture.update(&chunk.image);
                chunk.dirty = false;
            }
            draw_texture(&chunk.texture, sx + ox - cam.x, sy + oy - cam.y, WHITE);
        }
    }
}
