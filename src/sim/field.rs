//! Playfield cells, as in the original (`docs/spec/digger.md`).
//!
//! One `u32` per cell. Low byte:
//! - low nibble = walls of a tunnel cell (1 = closed): U=8, D=4, L=2, R=1;
//!   `0xf` means the cell is earth;
//! - high nibble (earth cells) = intact sides of the earth.
//!
//! High 16 bits: object kind (diamond, sack, portal, start, ...).

use crate::level::Level;

pub const CELL: i32 = 40;

pub const U: u32 = 8;
pub const D: u32 = 4;
pub const L: u32 = 2;
pub const R: u32 = 1;

/// Direction codes used everywhere: 0 left, 1 right, 2 up, 3 down.
pub const LEFT: u8 = 0;
pub const RIGHT: u8 = 1;
pub const UP: u8 = 2;
pub const DOWN: u8 = 3;
pub const NONE: u8 = 4;

pub fn dir_delta(dir: u8) -> (i32, i32) {
    match dir {
        LEFT => (-1, 0),
        RIGHT => (1, 0),
        UP => (0, -1),
        DOWN => (0, 1),
        _ => (0, 0),
    }
}

pub fn opposite(dir: u8) -> u8 {
    match dir {
        LEFT => RIGHT,
        RIGHT => LEFT,
        UP => DOWN,
        DOWN => UP,
        d => d,
    }
}

/// Wall bit on the side a direction points to.
pub fn side_bit(dir: u8) -> u32 {
    match dir {
        LEFT => L,
        RIGHT => R,
        UP => U,
        DOWN => D,
        _ => 0,
    }
}

pub const KIND_MASK: u32 = 0xffff_0000;
pub const KIND_DIAMOND: u32 = 0x8000_0000;
pub const KIND_PORTAL: u32 = 0x8100_0000;
pub const KIND_MON_COMMON: u32 = 0x8110_0000;
pub const KIND_MON_DIGGER: u32 = 0x8120_0000;
pub const KIND_MON_GUNNER: u32 = 0x8130_0000;
pub const KIND_MON_WEAK: u32 = 0x8140_0000;
pub const KIND_START: u32 = 0x8200_0000;
pub const KIND_START2: u32 = 0x8210_0000;
pub const KIND_SACK: u32 = 0x8300_0000;

#[derive(Clone)]
pub struct Field {
    pub w: i32,
    pub h: i32,
    cells: Vec<u32>,
    /// Cells whose value changed since the renderer last looked.
    pub dirty: Vec<(i32, i32)>,
}

impl Field {
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    pub fn get(&self, x: i32, y: i32) -> Option<u32> {
        self.inside(x, y).then(|| self.cells[(y * self.w + x) as usize])
    }

    /// Low nibble (walls), or `None` outside the field.
    pub fn walls(&self, x: i32, y: i32) -> Option<u32> {
        self.get(x, y).map(|v| v & 0xf)
    }

    pub fn is_earth(&self, x: i32, y: i32) -> bool {
        self.walls(x, y) == Some(0xf)
    }

    fn set(&mut self, x: i32, y: i32, v: u32) {
        if self.inside(x, y) {
            self.cells[(y * self.w + x) as usize] = v;
            self.dirty.push((x, y));
        }
    }

    pub fn and_cell(&mut self, x: i32, y: i32, mask: u32) -> bool {
        match self.get(x, y) {
            Some(v) => {
                self.set(x, y, v & mask);
                true
            }
            None => false,
        }
    }

    /// Turn an earth cell into a tunnel keeping the walls it still has
    /// (`cell &= hi_nibble >> 4`; clears the object kind too, as the original).
    fn earth_to_tunnel(&mut self, x: i32, y: i32) {
        if let Some(v) = self.get(x, y) {
            if v & 0xf == 0xf {
                self.set(x, y, v & ((v & 0xf0) >> 4));
            }
        }
    }

    /// `fn_field_dig_pass`: a mover passes through a cell, entering while
    /// moving `prev` and leaving moving `new`.
    pub fn dig_pass(&mut self, x: i32, y: i32, prev: u8, new: u8) {
        if !self.inside(x, y) || prev > 3 || new > 3 {
            return;
        }
        let horizontal = |d: u8| d < 2;
        let keep = if horizontal(prev) != horizontal(new) {
            // Turning: keep the walls except the entry and exit sides.
            const ENTRY: [u32; 4] = [L, R, U, D]; // walls kept by entry dir
            const EXIT: [u32; 4] = [R, L, D, U];
            ENTRY[prev as usize] | EXIT[new as usize]
        } else if prev == new {
            const STRAIGHT: [u32; 4] = [U | D, U | D, L | R, L | R];
            STRAIGHT[prev as usize]
        } else {
            return; // reversing inside the cell: no change
        };
        self.earth_to_tunnel(x, y);
        let v = self.get(x, y).unwrap();
        self.set(x, y, v & (keep | !0xf));
    }

    /// `fn_field_dig_ahead`: the cell in front of a mover becomes tunnel and
    /// opens the side facing the mover. Returns true if it was earth.
    pub fn dig_ahead(&mut self, x: i32, y: i32, dir: u8) -> bool {
        if !self.inside(x, y) || dir > 3 {
            return false;
        }
        let was_earth = self.is_earth(x, y);
        self.earth_to_tunnel(x, y);
        let facing = side_bit(opposite(dir));
        let v = self.get(x, y).unwrap();
        self.set(x, y, v & !facing);
        was_earth
    }

    /// `fn_field_dig_full`: open a whole cell (portals, monster spawns) and
    /// erode/open the neighbours towards it.
    pub fn dig_full(&mut self, x: i32, y: i32) {
        if !self.inside(x, y) {
            return;
        }
        let mut walls = 0;
        if x == 0 { walls |= L; }
        if x == self.w - 1 { walls |= R; }
        if y == 0 { walls |= U; }
        if y == self.h - 1 { walls |= D; }
        self.set(x, y, walls);
        // Neighbour on our left loses its right side, etc.
        for (nx, ny, side) in [(x - 1, y, R), (x + 1, y, L), (x, y - 1, D), (x, y + 1, U)] {
            if let Some(v) = self.get(nx, ny) {
                if v & 0xf == 0xf {
                    self.set(nx, ny, v & ((side << 4) ^ 0xffff_ffff) | 0xf);
                } else {
                    self.set(nx, ny, v & !side);
                }
            }
        }
    }

    /// Solid for a falling sack: outside, or earth whose top edge is intact.
    pub fn solid_for_sack(&self, x: i32, y: i32) -> bool {
        match self.get(x, y) {
            None => true,
            Some(v) if v & 0xf == 0xf => v & 0x80 != 0,
            Some(_) => false,
        }
    }

    pub fn kind(&self, x: i32, y: i32) -> u32 {
        self.get(x, y).map_or(0, |v| v & KIND_MASK)
    }

    /// `fn_field_from_level`.
    pub fn from_level(level: &Level) -> Field {
        let (w, h) = (level.width as i32, level.height as i32);
        let mut f = Field { w, h, cells: vec![0xff; (w * h) as usize], dirty: Vec::new() };
        let ch = |x: i32, y: i32| -> Option<char> {
            if x < 0 || y < 0 || x >= w || y >= h { None } else { Some(level.raw(x as usize, y as usize)) }
        };
        let open = |c: Option<char>| matches!(c, Some('M') | Some('0') | Some('*'));
        // Same iteration order as the original: x outer, y inner.
        for x in 0..w {
            for y in 0..h {
                let c = ch(x, y).unwrap();
                let v = match c {
                    'M' => { f.dig_full(x, y); KIND_PORTAL }
                    'B' => { f.dig_full(x, y); KIND_MON_COMMON }
                    'R' => { f.dig_full(x, y); KIND_MON_DIGGER }
                    'P' => { f.dig_full(x, y); KIND_MON_GUNNER }
                    'V' => { f.dig_full(x, y); KIND_MON_WEAK }
                    '*' => KIND_START,
                    'S' => KIND_START2,
                    '0' => {
                        let mut walls = 0;
                        if !open(ch(x - 1, y)) { walls |= L; }
                        if !open(ch(x + 1, y)) { walls |= R; }
                        if !open(ch(x, y - 1)) { walls |= U; }
                        if !open(ch(x, y + 1)) { walls |= D; }
                        walls
                    }
                    'D' => KIND_DIAMOND | 0xf,
                    'G' => KIND_SACK | 7,
                    'g' => KIND_SACK | 0xf,
                    _ => 0xf,
                };
                f.cells[(y * w + x) as usize] = v | 0xf0;
            }
        }
        f.dirty.clear();
        f
    }

    /// Mask file index (`fon_*.bmp`) for drawing a cell from scratch:
    /// bit 4 set = tunnel (`fon_x....`), low 4 bits = open/eroded sides (U D L R).
    pub fn mask_index(&self, x: i32, y: i32) -> usize {
        let v = self.get(x, y).unwrap_or(0xff);
        if v & 0xf == 0xf {
            (!(v >> 4) & 0xf) as usize
        } else {
            0x10 | (!v & 0xf) as usize
        }
    }

    pub fn find_kind(&self, kind: u32) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for x in 0..self.w {
            for y in 0..self.h {
                if self.kind(x, y) == kind {
                    out.push((x, y));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level;

    fn field(rows: &str) -> Field {
        Field::from_level(&level::parse(&format!("#1\n{rows}"))[0])
    }

    #[test]
    fn tunnel_walls_from_neighbours() {
        let f = field("x0x\n000\nx*x\n");
        assert_eq!(f.walls(1, 1), Some(0)); // open on all sides
        assert_eq!(f.walls(0, 1), Some(L | U | D));
        assert!(f.is_earth(0, 0));
        assert_eq!(f.kind(1, 2), KIND_START);
    }

    #[test]
    fn straight_pass_opens_both_ends() {
        let mut f = field("xxx\nxxx\n");
        f.dig_pass(1, 0, RIGHT, RIGHT);
        assert_eq!(f.walls(1, 0), Some(U | D));
        let mut f = field("xxx\nxxx\n");
        f.dig_pass(1, 0, RIGHT, DOWN); // entered moving right, leaves down
        assert_eq!(f.walls(1, 0), Some(U | R));
    }

    #[test]
    fn dig_ahead_opens_facing_side() {
        let mut f = field("xx\n");
        assert!(f.dig_ahead(1, 0, RIGHT));
        assert_eq!(f.walls(1, 0), Some(0xf & !L));
        assert!(!f.dig_ahead(1, 0, RIGHT));
    }

    #[test]
    fn mask_index_matches_files() {
        let f = field("x0x\nx0x\n");
        assert_eq!(f.mask_index(0, 0), 0); // fon_0000: intact earth
        assert_eq!(f.mask_index(1, 0), 0x10 | D as usize); // fon_x0100: open downwards
    }
}
