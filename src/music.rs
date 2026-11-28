//! Live MIDI music: the original `.mid` files played through a General MIDI
//! SoundFont with `rustysynth`.
//!
//! On the web a small Web Audio plugin (`web/music.js`) pulls samples by
//! calling `md_music_render` from its audio callback, so the music is
//! synthesized while it plays. Native builds (development only) stay silent.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use rustysynth::{MidiFile, MidiFileSequencer, SoundFont, Synthesizer, SynthesizerSettings};

pub const SAMPLE_RATE: i32 = 22050;

struct Player {
    seq: MidiFileSequencer,
    left: Vec<f32>,
    right: Vec<f32>,
    out: Vec<f32>,
}

thread_local! {
    static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
    static VOLUME: RefCell<f32> = const { RefCell::new(0.6) };
}

#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    fn md_music_start(rate: i32);
    fn md_music_sample_rate() -> i32;
}

/// Called by the audio plugin: render `frames` stereo frames and return a
/// pointer to interleaved f32 samples (null when silent).
#[unsafe(no_mangle)]
pub extern "C" fn md_music_render(frames: u32) -> *const f32 {
    let volume = VOLUME.with(|v| *v.borrow());
    PLAYER.with(|p| {
        let mut p = p.borrow_mut();
        let Some(pl) = p.as_mut() else { return std::ptr::null() };
        let n = frames as usize;
        pl.left.resize(n, 0.0);
        pl.right.resize(n, 0.0);
        pl.out.resize(n * 2, 0.0);
        pl.seq.render(&mut pl.left, &mut pl.right);
        for i in 0..n {
            pl.out[2 * i] = pl.left[i] * volume;
            pl.out[2 * i + 1] = pl.right[i] * volume;
        }
        pl.out.as_ptr()
    })
}

pub struct Music {
    soundfont: Option<Arc<SoundFont>>,
    midis: HashMap<String, Arc<MidiFile>>,
    current: Option<String>,
    started: bool,
}

impl Music {
    pub fn new(soundfont: Option<Vec<u8>>, midis: Vec<(String, Vec<u8>)>) -> Music {
        let soundfont = soundfont.and_then(|b| SoundFont::new(&mut Cursor::new(b)).ok()).map(Arc::new);
        let midis = midis
            .into_iter()
            .filter_map(|(name, b)| MidiFile::new(&mut Cursor::new(b)).ok().map(|m| (name, Arc::new(m))))
            .collect();
        Music { soundfont, midis, current: None, started: false }
    }

    pub fn has(&self, name: &str) -> bool {
        self.midis.contains_key(name)
    }

    pub fn set_volume(&self, v: f32) {
        VOLUME.with(|x| *x.borrow_mut() = v.clamp(0.0, 1.0) * 0.9);
    }

    fn sample_rate(&mut self) -> i32 {
        #[cfg(target_arch = "wasm32")]
        {
            if !self.started {
                unsafe { md_music_start(SAMPLE_RATE) };
                self.started = true;
            }
            let r = unsafe { md_music_sample_rate() };
            if (16000..=192000).contains(&r) { r } else { 44100 }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.started = true;
            SAMPLE_RATE
        }
    }

    /// Play a track (looping); does nothing if it is already playing.
    pub fn play(&mut self, name: &str) {
        if self.current.as_deref() == Some(name) {
            return;
        }
        self.current = Some(name.to_string());
        let (Some(sf), Some(midi)) = (self.soundfont.clone(), self.midis.get(name).cloned()) else {
            return;
        };
        let rate = self.sample_rate();
        let Ok(synth) = Synthesizer::new(&sf, &SynthesizerSettings::new(rate)) else { return };
        let mut seq = MidiFileSequencer::new(synth);
        seq.play(&midi, true);
        PLAYER.with(|p| *p.borrow_mut() = Some(Player { seq, left: Vec::new(), right: Vec::new(), out: Vec::new() }));
    }

    pub fn stop(&mut self) {
        self.current = None;
        PLAYER.with(|p| *p.borrow_mut() = None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_menu_music() {
        let sf = std::fs::read("assets/soundfont/TimGM6mb.sf2").unwrap();
        let mid = std::fs::read("assets/data/music/menu.mid").unwrap();
        let mut m = Music::new(Some(sf), vec![("menu".into(), mid)]);
        m.play("menu");
        let mut energy = 0.0f64;
        for _ in 0..(SAMPLE_RATE as u32 / 1024) * 3 {
            let p = md_music_render(1024);
            assert!(!p.is_null());
            let s = unsafe { std::slice::from_raw_parts(p, 2048) };
            energy += s.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
        }
        assert!(energy > 1.0, "music should not be silent (energy {energy})");
    }
}
