//! Earth rendering, reproducing the original technique.
//!
//! Each level names an 80x40 texture (`Fon=`). Its left 40x40 half is the
//! earth, the right half is the tunnel floor. A dug cell is drawn by copying,
//! pixel by pixel, from one half or the other through a one-bit 40x40 mask
//! (black = earth, white = tunnel):
//!
//! * `fon_xUDLR.bmp` – a dug cell. U/D/L/R are `1` when the cell is *connected*
//!   to its neighbour above/below/left/right (Digger passed between them).
//!   Closed sides keep a thin earth lip with rounded ends, which is why two
//!   parallel tunnels in the original are separated by a narrow earth ridge.
//! * `fon_UDLR.bmp` – an undug cell being dug into from the marked sides
//!   (not used yet; ordinary earth is drawn as the plain earth half).
//!
//! Matched against screenshots of the original game.

use crate::bmp::{self, Bitmap};
use crate::level::Level;

pub const CELL: u32 = 40;

pub const UP: u8 = 0b1000;
pub const DOWN: u8 = 0b0100;
pub const LEFT: u8 = 0b0010;
pub const RIGHT: u8 = 0b0001;

/// Index into the 32 mask files: bit 4 = dug cell, bits 3..0 = U, D, L, R.
pub fn mask_file_name(index: usize) -> String {
    let x = if index & 0x10 != 0 { "x" } else { "" };
    format!(
        "fon_{x}{}{}{}{}.bmp",
        (index >> 3) & 1,
        (index >> 2) & 1,
        (index >> 1) & 1,
        index & 1
    )
}

/// Index of the plain-earth tile in the composed tile list.
pub const EARTH_TILE: usize = 32;

/// Load all 32 masks as booleans (`true` = earth pixel).
pub fn decode_masks(files: &[Vec<u8>]) -> Result<Vec<Vec<bool>>, String> {
    files
        .iter()
        .map(|data| {
            let bmp = bmp::decode(data)?;
            Ok(bmp.rgba.chunks_exact(4).map(|p| p[0] < 128).collect())
        })
        .collect()
}

fn compose(texture: &Bitmap, earth_at: impl Fn(u32, u32) -> bool) -> Bitmap {
    let mut rgba = Vec::with_capacity((CELL * CELL * 4) as usize);
    for y in 0..CELL {
        for x in 0..CELL {
            let sx = if earth_at(x, y) { x } else { x + CELL };
            rgba.extend_from_slice(&texture.pixel(sx.min(texture.width - 1), y.min(texture.height - 1)));
        }
    }
    Bitmap { width: CELL, height: CELL, rgba }
}

/// Build the 33 tile images for a level texture: one per mask, then plain earth.
pub fn compose_tiles(texture: &Bitmap, masks: &[Vec<bool>]) -> Vec<Bitmap> {
    let mut tiles: Vec<Bitmap> = masks
        .iter()
        .map(|mask| compose(texture, |x, y| mask[(y * CELL + x) as usize]))
        .collect();
    tiles.push(compose(texture, |_, _| true));
    tiles
}

/// Dug state of the playfield: which cells are tunnel and which sides of each
/// tunnel cell are open towards a neighbour.
#[derive(Clone)]
pub struct Field {
    pub width: usize,
    pub height: usize,
    /// Per cell: `None` = earth, `Some(bits)` = tunnel open on the given sides.
    cells: Vec<Option<u8>>,
}

impl Field {
    /// Initial state from a level: every pre-dug cell is connected to all of its
    /// pre-dug neighbours.
    pub fn from_level(level: &Level) -> Field {
        let (w, h) = (level.width, level.height);
        let dug = |x: i32, y: i32| level.cell(x, y).is_some_and(|c| c.is_open());
        let mut cells = vec![None; w * h];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                if !dug(x, y) {
                    continue;
                }
                let mut bits = 0;
                if dug(x, y - 1) { bits |= UP; }
                if dug(x, y + 1) { bits |= DOWN; }
                if dug(x - 1, y) { bits |= LEFT; }
                if dug(x + 1, y) { bits |= RIGHT; }
                cells[y as usize * w + x as usize] = Some(bits);
            }
        }
        Field { width: w, height: h, cells }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }
        self.cells[y as usize * self.width + x as usize]
    }

    /// Tile to draw at (x, y): a dug-cell mask or plain earth.
    pub fn tile(&self, x: i32, y: i32) -> usize {
        match self.get(x, y) {
            Some(bits) => 0x10 | bits as usize,
            None => EARTH_TILE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level;

    #[test]
    fn mask_names_match_original_files() {
        assert_eq!(mask_file_name(0), "fon_0000.bmp");
        assert_eq!(mask_file_name(UP as usize), "fon_1000.bmp");
        assert_eq!(mask_file_name(0x10 | RIGHT as usize), "fon_x0001.bmp");
        assert_eq!(mask_file_name(0x1f), "fon_x1111.bmp");
    }

    #[test]
    fn initial_tunnels_connect_to_dug_neighbours() {
        let lv = &level::parse("#1\nFon=00.bmp\nx0x\n000\nxMx\n")[0];
        let f = Field::from_level(lv);
        assert_eq!(f.get(1, 1), Some(UP | DOWN | LEFT | RIGHT));
        assert_eq!(f.get(0, 1), Some(RIGHT));
        assert_eq!(f.get(0, 0), None);
        assert_eq!(f.tile(0, 0), EARTH_TILE);
        assert_eq!(f.tile(1, 0), 0x10 | DOWN as usize);
    }
}
