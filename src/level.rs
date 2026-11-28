//! Parser for the original `.dlv` level files.
//!
//! Format (Windows-1251 / ASCII text, CRLF):
//! ```text
//! #1
//!
//! MonstrMax=3
//! ...
//! Fon=00.bmp
//!
//! DDxxxxMxxxxxxDxxxxDD
//! Dxxxxg0gxxxxxDxxxxxD
//! ```
//! Each level starts with `#N`, then `Key=Value` parameters, then a grid of
//! cell characters. Grids vary in size (up to 63 wide / 127 tall).

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// `x` – undug earth.
    Earth,
    /// `0` – dug tunnel.
    Tunnel,
    /// `D` – diamond embedded in earth.
    Diamond,
    /// `g` – gold sack embedded in earth.
    Gold,
    /// `M` – monster portal (tunnel).
    MonsterSpawn,
    /// `*` – Digger start position (tunnel).
    DiggerStart,
    /// Characters only seen in v1.6 levels (`P`, `B`, `G`, `R`) – meaning still
    /// to be reverse-engineered. `P` replaces `0` (tunnel) cells of the v1.02
    /// levels, so it is a tunnel cell carrying some object.
    Special(char),
}

impl Cell {
    fn from_char(c: char) -> Cell {
        match c {
            'x' => Cell::Earth,
            '0' => Cell::Tunnel,
            'D' => Cell::Diamond,
            'g' => Cell::Gold,
            'M' => Cell::MonsterSpawn,
            '*' => Cell::DiggerStart,
            other => Cell::Special(other),
        }
    }

    /// Whether this cell starts out dug (no earth drawn over it).
    pub fn is_open(self) -> bool {
        matches!(self, Cell::Tunnel | Cell::MonsterSpawn | Cell::DiggerStart | Cell::Special('P'))
    }
}

#[derive(Debug, Clone)]
pub struct Level {
    pub number: String,
    pub params: HashMap<String, String>,
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
    /// Original characters, row-major (ragged rows padded with 'x').
    pub chars: Vec<char>,
}

impl Level {
    pub fn cell(&self, x: i32, y: i32) -> Option<Cell> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }
        Some(self.cells[y as usize * self.width + x as usize])
    }

    pub fn raw(&self, x: usize, y: usize) -> char {
        self.chars[y * self.width + x]
    }

    pub fn param_i32(&self, key: &str) -> Option<i32> {
        self.params.get(key).and_then(|v| v.trim().parse().ok())
    }

    /// Texture file used for the earth (`Fon=`), lowercased to match the
    /// asset tree.
    pub fn texture(&self) -> String {
        self.params
            .get("Fon")
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_else(|| "00.bmp".into())
    }
}

pub fn parse(text: &str) -> Vec<Level> {
    let mut levels = Vec::new();
    let mut current: Option<(String, HashMap<String, String>, Vec<String>)> = None;

    let mut flush = |cur: Option<(String, HashMap<String, String>, Vec<String>)>| {
        if let Some((number, params, rows)) = cur {
            if rows.is_empty() {
                return;
            }
            let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
            let height = rows.len();
            let mut chars = Vec::with_capacity(width * height);
            for r in &rows {
                let mut n = 0;
                for c in r.chars() {
                    chars.push(c);
                    n += 1;
                }
                // Pad ragged rows with earth.
                chars.extend(std::iter::repeat_n('x', width - n));
            }
            let cells = chars.iter().map(|&c| Cell::from_char(c)).collect();
            levels.push(Level { number, params, width, height, cells, chars });
        }
    };

    for raw in text.lines() {
        let line = raw.trim_end();
        if let Some(rest) = line.strip_prefix('#') {
            flush(current.take());
            current = Some((rest.trim().to_string(), HashMap::new(), Vec::new()));
            continue;
        }
        let Some((_, params, rows)) = current.as_mut() else { continue };
        if line.trim().is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            params.insert(k.trim().to_string(), v.trim().to_string());
        } else {
            rows.push(line.trim().to_string());
        }
    }
    flush(current.take());
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_first_level() {
        let text = "#1\r\n\r\nMonstrMax=3\r\nFon=00.bmp\r\n\r\nDx0\r\ng*M\r\n\r\n#2\r\nFon=1.bmp\r\nxx\r\n";
        let levels = parse(text);
        assert_eq!(levels.len(), 2);
        let l = &levels[0];
        assert_eq!((l.width, l.height), (3, 2));
        assert_eq!(l.param_i32("MonstrMax"), Some(3));
        assert_eq!(l.texture(), "00.bmp");
        assert_eq!(l.cell(0, 0), Some(Cell::Diamond));
        assert_eq!(l.cell(1, 1), Some(Cell::DiggerStart));
        assert_eq!(l.cell(3, 0), None);
    }
}
