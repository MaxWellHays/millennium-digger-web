//! Minimal Windows BMP decoder for the original game assets.
//!
//! The game ships uncompressed BMPs in three flavours: 1-bit masks, 8-bit
//! palettised sprites/textures and 24-bit textures. That is all we support.

#[derive(Debug, Clone)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    /// RGBA8, top-down rows.
    pub rgba: Vec<u8>,
}

impl Bitmap {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    /// Make every pixel of the given colour fully transparent
    /// (the original game uses DirectDraw source colour keys, usually black).
    pub fn with_color_key(mut self, key: [u8; 3]) -> Self {
        for px in self.rgba.chunks_exact_mut(4) {
            if px[0] == key[0] && px[1] == key[1] && px[2] == key[2] {
                px[3] = 0;
            }
        }
        self
    }
}

fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

pub fn decode(data: &[u8]) -> Result<Bitmap, String> {
    if data.len() < 54 || &data[0..2] != b"BM" {
        return Err("not a BMP file".into());
    }
    let pixel_offset = u32_at(data, 10) as usize;
    let header_size = u32_at(data, 14) as usize;
    let width = u32_at(data, 18) as i32;
    let raw_height = u32_at(data, 22) as i32;
    let bpp = u16_at(data, 28);
    let compression = u32_at(data, 30);
    if compression != 0 {
        return Err(format!("compressed BMP (type {compression}) not supported"));
    }
    let top_down = raw_height < 0;
    let (width, height) = (width as u32, raw_height.unsigned_abs());

    // Palette (BGRX entries) follows the info header.
    let palette: Vec<[u8; 3]> = if bpp <= 8 {
        let mut count = u32_at(data, 46) as usize;
        if count == 0 {
            count = 1 << bpp;
        }
        let start = 14 + header_size;
        (0..count)
            .map(|i| {
                let o = start + i * 4;
                [data[o + 2], data[o + 1], data[o]]
            })
            .collect()
    } else {
        Vec::new()
    };

    let stride = ((width as usize * bpp as usize + 31) / 32) * 4;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for y in 0..height as usize {
        let src_row = if top_down { y } else { height as usize - 1 - y };
        let row = data
            .get(pixel_offset + src_row * stride..pixel_offset + (src_row + 1) * stride)
            .ok_or("truncated BMP")?;
        for x in 0..width as usize {
            let rgb = match bpp {
                1 => palette[((row[x / 8] >> (7 - x % 8)) & 1) as usize],
                4 => palette[((row[x / 2] >> if x % 2 == 0 { 4 } else { 0 }) & 0xf) as usize],
                8 => *palette.get(row[x] as usize).unwrap_or(&[0, 0, 0]),
                24 => [row[x * 3 + 2], row[x * 3 + 1], row[x * 3]],
                32 => [row[x * 4 + 2], row[x * 4 + 1], row[x * 4]],
                _ => return Err(format!("unsupported bit depth {bpp}")),
            };
            let o = (y * width as usize + x) * 4;
            rgba[o..o + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    Ok(Bitmap { width, height, rgba })
}
