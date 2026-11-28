//! Earth rendering, reproducing the original technique.
//!
//! Each level names an 80x40 texture (`Fon=`). Its two 40x40 halves are the
//! "earth" and "tunnel" looks of a cell. For every cell the game picks one of
//! 32 one-bit 40x40 masks and copies, pixel by pixel, from one half or the other:
//!
//! * `fon_UDLR.bmp`  – for an undug cell,
//! * `fon_XUDLR.bmp` – for a dug (tunnel) cell,
//!
//! where U/D/L/R are `1` when the neighbour above/below/left/right is dug.
//! Black mask pixels show earth, white ones show tunnel.

use crate::bmp::{self, Bitmap};
use crate::level::Level;

pub const CELL: u32 = 40;

/// Index into the 32 mask variants: bit 4 = dug cell, bits 3..0 = U, D, L, R.
pub fn mask_index(open: bool, up: bool, down: bool, left: bool, right: bool) -> usize {
    (open as usize) << 4 | (up as usize) << 3 | (down as usize) << 2 | (left as usize) << 1 | right as usize
}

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

/// Build the 32 cell images (RGBA, 40x40) for a level texture.
pub fn compose_cells(texture: &Bitmap, masks: &[Vec<bool>]) -> Vec<Bitmap> {
    masks
        .iter()
        .map(|mask| {
            let mut rgba = Vec::with_capacity((CELL * CELL * 4) as usize);
            for y in 0..CELL {
                for x in 0..CELL {
                    let earth = mask[(y * CELL + x) as usize];
                    let sx = if earth { x } else { x + CELL };
                    let sx = sx.min(texture.width - 1);
                    let sy = y.min(texture.height - 1);
                    rgba.extend_from_slice(&texture.pixel(sx, sy));
                }
            }
            Bitmap { width: CELL, height: CELL, rgba }
        })
        .collect()
}

/// Which of the 32 cell images to draw at (x, y).
pub fn cell_variant(level: &Level, dug: &[bool], x: i32, y: i32) -> usize {
    let open_at = |cx: i32, cy: i32| -> bool {
        if cx < 0 || cy < 0 || cx as usize >= level.width || cy as usize >= level.height {
            return false;
        }
        dug[cy as usize * level.width + cx as usize]
    };
    mask_index(
        open_at(x, y),
        open_at(x, y - 1),
        open_at(x, y + 1),
        open_at(x - 1, y),
        open_at(x + 1, y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_names_match_original_files() {
        assert_eq!(mask_file_name(mask_index(false, false, false, false, false)), "fon_0000.bmp");
        assert_eq!(mask_file_name(mask_index(false, true, false, false, false)), "fon_1000.bmp");
        assert_eq!(mask_file_name(mask_index(true, false, false, false, true)), "fon_x0001.bmp");
        assert_eq!(mask_file_name(mask_index(true, true, true, true, true)), "fon_x1111.bmp");
    }
}
