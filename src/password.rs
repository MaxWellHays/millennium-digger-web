//! Level passwords, compatible with the original (`fn_password_decode`,
//! docs/spec/menus.md).
//!
//! Five bytes, each written either as one letter `G`..`Z` (its own code) or as
//! two hex digits. With key `k` = byte 4 and `s = (b0^k) + (b1^k)` (8 bit):
//! level = `b2^k^s`, `b3^k^s` = `lives << 2 | mode`, score = `((b0^k) << 8 | (b1^k)) * 25`,
//! and the check `(s + level + b3') & 0xff == k ^ s`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    pub level: u8,
    pub lives: u8,
    pub mode: u8,
    pub score: u32,
}

fn put(out: &mut String, b: u8) {
    if (0x47..=0x5a).contains(&b) {
        out.push(b as char);
    } else {
        out.push_str(&format!("{b:02X}"));
    }
}

pub fn encode(c: Code) -> String {
    let units = (c.score / 25).min(0xffff);
    let (hi, lo) = ((units >> 8) as u8, (units & 0xff) as u8);
    let s = hi.wrapping_add(lo);
    let m = (c.lives.min(63) << 2) | (c.mode & 3);
    let k = s.wrapping_add(c.level).wrapping_add(m) ^ s;
    let mut out = String::new();
    for b in [hi ^ k, lo ^ k, c.level ^ k ^ s, m ^ k ^ s, k] {
        put(&mut out, b);
    }
    out
}

pub fn decode(text: &str) -> Option<Code> {
    let bytes: Vec<u8> = text.trim().to_ascii_uppercase().bytes().collect();
    let mut i = 0;
    let mut vals = [0u8; 5];
    let hex = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    for v in &mut vals {
        let c = *bytes.get(i)?;
        if (0x47..=0x5a).contains(&c) {
            *v = c;
            i += 1;
        } else {
            *v = (hex(c)? << 4) | hex(*bytes.get(i + 1)?)?;
            i += 2;
        }
    }
    let k = vals[4];
    let (a, b) = (vals[0] ^ k, vals[1] ^ k);
    let s = a.wrapping_add(b);
    let level = vals[2] ^ k ^ s;
    let m = vals[3] ^ k ^ s;
    if s.wrapping_add(level).wrapping_add(m) != k ^ s {
        return None;
    }
    Some(Code { level, lives: m >> 2, mode: m & 3, score: ((a as u32) << 8 | b as u32) * 25 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for (level, lives, mode, score) in [(1, 5, 1, 0), (17, 3, 0, 12_350), (49, 7, 2, 400_000)] {
            let c = Code { level, lives, mode, score };
            let pw = encode(c);
            assert_eq!(decode(&pw), Some(c), "{pw}");
        }
        assert_eq!(decode("ZZZZZ"), None);
    }
}
