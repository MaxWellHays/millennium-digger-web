//! Borland C++ `rand()`: the original game's random number generator.
//! `seed = seed * 22695477 + 1; return (seed >> 16) & 0x7fff`.

#[derive(Clone, Debug)]
pub struct Rng {
    seed: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng { seed }
    }

    /// 0..=32767, like the original `rand()`.
    pub fn next(&mut self) -> i32 {
        self.seed = self.seed.wrapping_mul(22_695_477).wrapping_add(1);
        ((self.seed >> 16) & 0x7fff) as i32
    }

    /// `rand() % n` (n > 0), with the original's slight bias.
    pub fn below(&mut self, n: i32) -> i32 {
        if n <= 0 { 0 } else { self.next() % n }
    }

    /// True with probability `per10000 / 10000` (as `rand() % 10000 < p`).
    pub fn chance(&mut self, per10000: i32) -> bool {
        self.next() % 10000 < per10000
    }
}
