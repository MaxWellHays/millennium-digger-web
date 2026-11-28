//! Screens and flow: splash, menus, help, password, high scores, the game
//! and its dialogs (docs/spec/menus.md).

use macroquad::audio::{play_sound, PlaySoundParams};
use macroquad::prelude::*;

use crate::assets::Assets;
use crate::earth::EarthLayer;
use crate::level::{self, Level};
use crate::password::{self, Code};
use crate::render::{self, VIEW_H, VIEW_W};
use crate::settings::{HighScores, Settings, NAME_LEN};
use crate::sim::{Input, Outcome, World};
use crate::ui::{self, hit, Pointer, Ui, MENU_H, MENU_W};

pub const MENU_X: f32 = 170.0;
/// Measured on the original (button centres at 153 + 50·i in the 640×480 frame).
pub const MENU_Y0: f32 = 133.0;
pub const MENU_STEP: f32 = 50.0;
const SLIDER_X: f32 = 475.0;
const CHECK_X: f32 = 490.0;
const LANG_X: f32 = 520.0;
const LANG_Y: f32 = 436.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    Main,
    NewGame,
    Scores,
    Options,
    Audio,
    Video,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Goto(MenuId),
    Back,
    Start(u8),
    Password,
    Help,
    ScoresOf(usize),
    Exit,
    StyleNormal,
    StyleNonstop,
    Windowed,
    Fullscreen,
    Gamepad,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SliderId {
    Sound,
    Music,
    Speed,
    Brightness,
}

#[derive(Clone, Copy)]
enum Item {
    Button(&'static str, Act),
    Slider(&'static str, SliderId),
    Check(&'static str, Act),
}

fn items(menu: MenuId) -> Vec<Item> {
    use Item::*;
    match menu {
        MenuId::Main => vec![
            Button("m_new_game", Act::Goto(MenuId::NewGame)),
            Button("m_pasword", Act::Password),
            Button("m_high_scores", Act::Goto(MenuId::Scores)),
            Button("m_options", Act::Goto(MenuId::Options)),
            Button("m_help", Act::Help),
            Button("m_exit_game", Act::Exit),
        ],
        MenuId::NewGame => vec![
            Button("m_adv_baby", Act::Start(1)),
            Button("m_adv_cool", Act::Start(0)),
            Button("m_classic", Act::Start(2)),
            Button("m_return", Act::Back),
        ],
        MenuId::Scores => vec![
            Button("m_adv_baby", Act::ScoresOf(1)),
            Button("m_adv_cool", Act::ScoresOf(0)),
            Button("m_classic", Act::ScoresOf(2)),
            Button("m_return", Act::Back),
        ],
        MenuId::Options => vec![
            Button("m_audio", Act::Goto(MenuId::Audio)),
            Button("m_video", Act::Goto(MenuId::Video)),
            Button("m_setting", Act::Goto(MenuId::Settings)),
            Button("m_return", Act::Back),
        ],
        MenuId::Audio => vec![
            Slider("m_sound", SliderId::Sound),
            Slider("m_music", SliderId::Music),
            Button("m_return", Act::Back),
        ],
        MenuId::Video => vec![
            Check("m_window_mode", Act::Windowed),
            Check("m_full_800", Act::Fullscreen),
            Slider("m_brightness", SliderId::Brightness),
            Button("m_return", Act::Back),
        ],
        MenuId::Settings => vec![
            Check("m_style_normal", Act::StyleNormal),
            Check("m_style_nonstop", Act::StyleNonstop),
            Slider("m_game_speed", SliderId::Speed),
            Check("m_joy", Act::Gamepad),
            Button("m_return", Act::Back),
        ],
    }
}

fn parent(menu: MenuId) -> MenuId {
    match menu {
        MenuId::Main => MenuId::Main,
        MenuId::NewGame | MenuId::Scores | MenuId::Options => MenuId::Main,
        MenuId::Audio | MenuId::Video | MenuId::Settings => MenuId::Options,
    }
}

pub struct Session {
    pub levels: Vec<Level>,
    pub mode: u8,
    pub index: usize,
    pub world: World,
    pub earth: EarthLayer,
    pub cam: Vec2,
    /// Music track for this level.
    pub music: String,
}

#[derive(Clone, PartialEq)]
enum GamePhase {
    Playing,
    Paused,
    ConfirmExit(bool),
    LevelDone(f32, String),
    GameOver(f32),
    EnterName(String),
}

pub enum Screen {
    Splash(f32),
    Menu(MenuId, usize),
    Help(usize),
    Password(String, bool),
    Scores(usize),
    Game(Box<Session>, GamePhase),
}

pub struct App {
    pub screen: Screen,
    pub settings: Settings,
    pub scores: HighScores,
    pub fullscreen: bool,
    pending_start: Option<(u8, usize, i32, i32)>,
    last_scores_mode: usize,
    pub quit_to_title: bool,
    last_pointer: Option<Vec2>,
    /// Set when the interface language changed and images must reload.
    pub reload_ui: bool,
}

/// What the frame should show and which virtual size it uses.
pub enum Frame {
    Menu,
    Game,
}

pub fn level_file(mode: u8) -> &'static str {
    match mode {
        0 => "def_cool.dlv",
        2 => "classic.dlv",
        _ => "def_baby.dlv",
    }
}

pub async fn start_session(assets: &Assets, mode: u8, index: usize, score: i32, lives: i32) -> Session {
    let levels = level::parse(&assets.level_files[level_file(mode)]);
    let index = index.min(levels.len().saturating_sub(1));
    let classic = mode == 2;
    let seed = (macroquad::miniquad::date::now() * 1000.0) as u32 ^ (index as u32).wrapping_mul(2_654_435_761);
    let world = World::new(&levels[index], index as i32, classic, score, lives, seed);
    // Classic uses its own nine earth textures, one per level in turn.
    let tex_name = if classic { format!("classic/fon{}.bmp", index % 9) } else { format!("textures/{}", world.params.texture) };
    let texture = match crate::assets::load_bitmap(&tex_name).await {
        Ok(b) => b,
        Err(_) => crate::assets::load_bitmap("textures/00.bmp").await.expect("default texture"),
    };
    let earth = EarthLayer::new(&world.field, texture, &assets.masks);
    let cam = render::camera_for(&world);
    // Classic cycles through the c_* tracks; other modes pick a random g_* track.
    let music = if classic {
        ["c_classic", "c_remix7"][index % 2].to_string()
    } else {
        format!("g_{}", 1 + (seed >> 7) % 5)
    };
    Session { levels, mode, index, world, earth, cam, music }
}

fn click(ui: &Ui, settings: &Settings) {
    if let Some(s) = &ui.click {
        play_sound(s, PlaySoundParams { looped: false, volume: settings.sound_volume as f32 / 255.0 });
    }
}

fn select(ui: &Ui, settings: &Settings) {
    if let Some(s) = &ui.select {
        play_sound(s, PlaySoundParams { looped: false, volume: settings.sound_volume as f32 / 255.0 });
    }
}

/// On-screen keyboard for touch devices (name and password entry).
const KEY_ROWS: [&str; 3] = ["ABCDEFGHIJKLM", "NOPQRSTUVWXYZ", "0123456789<>"];
const KEY: f32 = 44.0;

fn keyboard_origin(frame_w: f32, top: f32) -> Vec2 {
    vec2((frame_w - 13.0 * KEY) / 2.0, top)
}

fn draw_keyboard(ui: &Ui, origin: Vec2, pointer: Pointer) {
    for (r, row) in KEY_ROWS.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            let x = origin.x + c as f32 * KEY;
            let y = origin.y + r as f32 * KEY;
            let over = pointer.pos.is_some_and(|p| hit(p, x, y, KEY, KEY));
            draw_rectangle(x + 2.0, y + 2.0, KEY - 4.0, KEY - 4.0, Color::new(0.0, 0.0, 0.0, if over { 0.75 } else { 0.55 }));
            match ch {
                '<' => {
                    draw_text("DEL", x + 6.0, y + 28.0, 20.0, WHITE);
                }
                '>' => {
                    draw_text("OK", x + 10.0, y + 28.0, 22.0, YELLOW);
                }
                _ => {
                    ui.draw_text(&ch.to_string(), x + 11.0, y + 9.0, over);
                }
            }
        }
    }
}

fn keyboard_key(origin: Vec2, pointer: Pointer) -> Option<char> {
    let p = pointer.pos?;
    if !pointer.pressed {
        return None;
    }
    for (r, row) in KEY_ROWS.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            if hit(p, origin.x + c as f32 * KEY, origin.y + r as f32 * KEY, KEY, KEY) {
                return Some(ch);
            }
        }
    }
    None
}

/// Typed characters (letters/digits), Backspace as '<', Enter as '>'.
fn typed_keys() -> Vec<char> {
    let mut out = Vec::new();
    while let Some(c) = get_char_pressed() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_uppercase());
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        out.push('<');
    }
    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        out.push('>');
    }
    out
}

impl App {
    pub fn new() -> App {
        App {
            screen: Screen::Splash(0.0),
            settings: Settings::load(),
            scores: HighScores::load(),
            fullscreen: false,
            pending_start: None,
            last_scores_mode: 1,
            quit_to_title: false,
            last_pointer: None,
            reload_ui: false,
        }
    }

    pub fn frame(&self) -> Frame {
        match self.screen {
            Screen::Game(..) => Frame::Game,
            _ => Frame::Menu,
        }
    }

    pub fn in_play(&self) -> bool {
        matches!(self.screen, Screen::Game(_, GamePhase::Playing))
    }

    fn slider_value(&self, id: SliderId) -> f32 {
        let s = &self.settings;
        match id {
            SliderId::Sound => s.sound_volume as f32 / 255.0,
            SliderId::Music => s.music_volume as f32 / 255.0,
            SliderId::Speed => (s.game_speed - 10) as f32 / 245.0,
            SliderId::Brightness => s.brightness as f32 / 100.0,
        }
    }

    fn set_slider(&mut self, id: SliderId, v: f32) {
        let v = v.clamp(0.0, 1.0);
        let s = &mut self.settings;
        match id {
            SliderId::Sound => s.sound_volume = (v * 255.0).round() as i32,
            SliderId::Music => s.music_volume = (v * 255.0).round() as i32,
            SliderId::Speed => s.game_speed = 10 + (v * 245.0).round() as i32,
            SliderId::Brightness => s.brightness = (v * 100.0).round() as i32,
        }
        s.save();
    }

    fn checked(&self, act: Act) -> bool {
        match act {
            Act::StyleNormal => !self.settings.nonstop,
            Act::StyleNonstop => self.settings.nonstop,
            Act::Windowed => !self.fullscreen,
            Act::Fullscreen => self.fullscreen,
            Act::Gamepad => self.settings.gamepad,
            _ => false,
        }
    }

    fn activate(&mut self, menu: MenuId, act: Act) {
        match act {
            Act::Goto(m) => self.screen = Screen::Menu(m, 0),
            Act::Back => self.screen = Screen::Menu(parent(menu), 0),
            Act::Start(mode) => self.pending_start = Some((mode, 0, 0, 5)),
            Act::Password => self.screen = Screen::Password(String::new(), false),
            Act::Help => self.screen = Screen::Help(0),
            Act::ScoresOf(m) => {
                self.last_scores_mode = m;
                self.screen = Screen::Scores(m);
            }
            Act::Exit => self.screen = Screen::Splash(0.0),
            Act::StyleNormal => {
                self.settings.nonstop = false;
                self.settings.save();
            }
            Act::StyleNonstop => {
                self.settings.nonstop = true;
                self.settings.save();
            }
            Act::Windowed => {
                self.fullscreen = false;
                set_fullscreen(false);
            }
            Act::Fullscreen => {
                self.fullscreen = true;
                set_fullscreen(true);
            }
            Act::Gamepad => {
                self.settings.gamepad = !self.settings.gamepad;
                self.settings.save();
            }
        }
    }

    /// Per-frame update of non-game screens and game dialogs. Returns a game
    /// start request (mode, level, score, lives) when one is made.
    pub fn update(&mut self, ui: &Ui, pointer: Pointer, dt: f32) -> Option<(u8, usize, i32, i32)> {
        // Hover only counts when the pointer moved (or on a press), so a
        // resting mouse doesn't fight the keyboard selection.
        let moved = match (pointer.pos, self.last_pointer) {
            (Some(a), Some(b)) => a.distance(b) > 0.5,
            (Some(_), None) => true,
            _ => false,
        };
        self.last_pointer = pointer.pos;
        let hover = if moved || pointer.pressed { pointer } else { Pointer { pos: None, pressed: false } };
        let pointer = Pointer { pos: hover.pos, pressed: pointer.pressed };
        let keys_any = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape);
        let screen = std::mem::replace(&mut self.screen, Screen::Splash(0.0));
        self.screen = match screen {
            Screen::Splash(t) => {
                let t = t + dt;
                if t > 0.4 && (keys_any || pointer.pressed || get_last_key_pressed().is_some()) || t > 6.0 {
                    click(ui, &self.settings);
                    Screen::Menu(MenuId::Main, 0)
                } else {
                    Screen::Splash(t)
                }
            }
            Screen::Menu(menu, mut sel) => {
                let list = items(menu);
                let mut next: Option<Screen> = None;
                // Language toggle (main menu, bottom-right; or the L key).
                let lang_hit = menu == MenuId::Main
                    && pointer.pressed
                    && pointer.pos.is_some_and(|p| hit(p, LANG_X, LANG_Y, 110.0, 34.0));
                if lang_hit || is_key_pressed(KeyCode::L) {
                    let now = self.settings.effective_language();
                    self.settings.language = if now == "ru" { "en".into() } else { "ru".into() };
                    self.settings.save();
                    self.reload_ui = true;
                    click(ui, &self.settings);
                }
                if is_key_pressed(KeyCode::Down) {
                    sel = (sel + 1) % list.len();
                    select(ui, &self.settings);
                }
                if is_key_pressed(KeyCode::Up) {
                    sel = (sel + list.len() - 1) % list.len();
                    select(ui, &self.settings);
                }
                // Pointer hover / press.
                let mut pressed_item = None;
                if let Some(p) = pointer.pos {
                    for (i, item) in list.iter().enumerate() {
                        let y = MENU_Y0 + i as f32 * MENU_STEP;
                        if hit(p, MENU_X, y, 300.0, 40.0) {
                            if sel != i {
                                sel = i;
                                select(ui, &self.settings);
                            }
                            if pointer.pressed {
                                pressed_item = Some(i);
                            }
                        }
                        if let Item::Slider(_, id) = item {
                            if pointer.pressed && hit(p, SLIDER_X - 10.0, y, 180.0, 40.0) {
                                self.set_slider(*id, (p.x - SLIDER_X - 10.0) / 140.0);
                                sel = i;
                            }
                        }
                    }
                }
                let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space);
                let target = if enter { Some(sel) } else { pressed_item };
                if let Some(i) = target {
                    match list[i] {
                        Item::Button(_, act) | Item::Check(_, act) => {
                            click(ui, &self.settings);
                            self.screen = Screen::Menu(menu, sel);
                            self.activate(menu, act);
                            next = Some(std::mem::replace(&mut self.screen, Screen::Splash(0.0)));
                        }
                        Item::Slider(..) => {}
                    }
                }
                if let Item::Slider(_, id) = list[sel] {
                    let step = 1.0 / 16.0;
                    if is_key_pressed(KeyCode::Left) {
                        let v = self.slider_value(id) - step;
                        self.set_slider(id, v);
                    }
                    if is_key_pressed(KeyCode::Right) {
                        let v = self.slider_value(id) + step;
                        self.set_slider(id, v);
                    }
                }
                if is_key_pressed(KeyCode::Escape) && next.is_none() {
                    click(ui, &self.settings);
                    next = Some(if menu == MenuId::Main { Screen::Splash(0.0) } else { Screen::Menu(parent(menu), 0) });
                }
                next.unwrap_or(Screen::Menu(menu, sel))
            }
            Screen::Help(page) => {
                let (prev, ok, next) = help_buttons();
                let mut out = Screen::Help(page);
                if let Some(p) = pointer.pos.filter(|_| pointer.pressed) {
                    if hit(p, prev.x, prev.y, 60.0, 40.0) && page > 0 {
                        out = Screen::Help(page - 1);
                    } else if hit(p, next.x, next.y, 60.0, 40.0) && page < 4 {
                        out = Screen::Help(page + 1);
                    } else if hit(p, ok.x, ok.y, 60.0, 40.0) {
                        out = Screen::Menu(MenuId::Main, 4);
                    }
                }
                if is_key_pressed(KeyCode::Right) && page < 4 {
                    out = Screen::Help(page + 1);
                }
                if is_key_pressed(KeyCode::Left) && page > 0 {
                    out = Screen::Help(page - 1);
                }
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                    out = Screen::Menu(MenuId::Main, 4);
                }
                if !matches!(out, Screen::Help(p) if p == page) {
                    click(ui, &self.settings);
                }
                out
            }
            Screen::Password(mut text, mut error) => {
                let origin = keyboard_origin(MENU_W, 345.0);
                let mut keys = typed_keys();
                if let Some(k) = keyboard_key(origin, pointer) {
                    keys.push(k);
                }
                let mut out = None;
                for k in keys {
                    if error {
                        error = false;
                        continue;
                    }
                    match k {
                        '<' => {
                            text.pop();
                        }
                        '>' => match password::decode(&text) {
                            Some(Code { level, lives, mode, score }) if mode <= 2 => {
                                click(ui, &self.settings);
                                self.pending_start = Some((mode, level as usize, score as i32, lives.max(1) as i32));
                                out = Some(Screen::Menu(MenuId::Main, 1));
                            }
                            _ => error = true,
                        },
                        c if text.len() < 10 => text.push(c),
                        _ => {}
                    }
                }
                if is_key_pressed(KeyCode::Escape) {
                    out = Some(Screen::Menu(MenuId::Main, 1));
                }
                out.unwrap_or(Screen::Password(text, error))
            }
            Screen::Scores(m) => {
                if keys_any || pointer.pressed {
                    click(ui, &self.settings);
                    Screen::Menu(MenuId::Scores, 0)
                } else {
                    Screen::Scores(m)
                }
            }
            Screen::Game(session, phase) => self.update_game_dialogs(ui, session, phase, pointer, dt),
        };
        self.pending_start.take()
    }

    fn update_game_dialogs(&mut self, ui: &Ui, mut session: Box<Session>, phase: GamePhase, pointer: Pointer, dt: f32) -> Screen {
        let any = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || pointer.pressed;
        let (dx, dy) = (250.0, 200.0);
        let phase = match phase {
            GamePhase::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    GamePhase::ConfirmExit(false)
                } else if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Pause) {
                    GamePhase::Paused
                } else {
                    match session.world.outcome {
                        Outcome::LevelComplete => {
                            let next = (session.index + 1) % session.levels.len();
                            let code = Code {
                                level: next as u8,
                                lives: session.world.lives.clamp(0, 63) as u8,
                                mode: session.mode,
                                score: session.world.score.max(0) as u32,
                            };
                            GamePhase::LevelDone(0.0, password::encode(code))
                        }
                        Outcome::GameOver => GamePhase::GameOver(0.0),
                        Outcome::Playing => GamePhase::Playing,
                    }
                }
            }
            GamePhase::Paused => {
                if any || is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    GamePhase::Playing
                } else {
                    GamePhase::Paused
                }
            }
            GamePhase::ConfirmExit(mut yes) => {
                let (yb, nb) = (vec2(dx + 25.0, dy + 140.0), vec2(dx + 155.0, dy + 140.0));
                if let Some(p) = pointer.pos {
                    if hit(p, yb.x, yb.y, 120.0, 40.0) {
                        yes = true;
                    }
                    if hit(p, nb.x, nb.y, 120.0, 40.0) {
                        yes = false;
                    }
                }
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right) {
                    yes = !yes;
                }
                let confirm = is_key_pressed(KeyCode::Enter)
                    || pointer.pressed && pointer.pos.is_some_and(|p| hit(p, yb.x, yb.y, 120.0, 40.0) || hit(p, nb.x, nb.y, 120.0, 40.0));
                if is_key_pressed(KeyCode::Escape) {
                    GamePhase::Playing
                } else if confirm {
                    click(ui, &self.settings);
                    if yes {
                        return Screen::Menu(MenuId::Main, 0);
                    }
                    GamePhase::Playing
                } else {
                    GamePhase::ConfirmExit(yes)
                }
            }
            GamePhase::LevelDone(t, pw) => {
                let t = t + dt;
                if t > 4.0 || (t > 0.8 && any) {
                    let next = (session.index + 1) % session.levels.len();
                    self.pending_start = Some((session.mode, next, session.world.score, session.world.lives));
                    GamePhase::LevelDone(t, pw)
                } else {
                    GamePhase::LevelDone(t, pw)
                }
            }
            GamePhase::GameOver(t) => {
                let t = t + dt;
                if t > 5.0 || (t > 1.0 && any) {
                    let mode = session.mode as usize;
                    if self.scores.qualifies(mode, session.world.score) {
                        GamePhase::EnterName(String::new())
                    } else {
                        return Screen::Menu(MenuId::Main, 0);
                    }
                } else {
                    GamePhase::GameOver(t)
                }
            }
            GamePhase::EnterName(mut name) => {
                let origin = keyboard_origin(VIEW_W, 420.0);
                let mut keys = typed_keys();
                if let Some(k) = keyboard_key(origin, pointer) {
                    keys.push(k);
                }
                let mut done = false;
                for k in keys {
                    match k {
                        '<' => {
                            name.pop();
                        }
                        '>' => done = true,
                        c if name.len() < NAME_LEN => name.push(c),
                        _ => {}
                    }
                }
                if done {
                    let name = if name.is_empty() { "DIGGER".to_string() } else { name };
                    let mode = session.mode as usize;
                    self.scores.insert(mode, &name, session.world.score);
                    click(ui, &self.settings);
                    return Screen::Scores(mode);
                }
                GamePhase::EnterName(name)
            }
        };
        session.cam = render::camera_for(&session.world);
        Screen::Game(session, phase)
    }

    /// Simulate the game for `ticks` ticks (only while playing).
    pub fn tick_game(&mut self, assets: &Assets, ticks: i32, input: Input) {
        if let Screen::Game(session, GamePhase::Playing) = &mut self.screen {
            session.world.nonstop = self.settings.nonstop;
            for _ in 0..ticks {
                session.world.tick(input);
                for &(x, y) in &session.world.carves {
                    session.earth.carve(x, y);
                }
                session.earth.apply_field_changes(&mut session.world.field, &assets.masks);
                if session.world.outcome != Outcome::Playing {
                    break;
                }
            }
            session.cam = render::camera_for(&session.world);
        }
    }

    pub fn game_session(&mut self) -> Option<&mut Session> {
        match &mut self.screen {
            Screen::Game(s, _) => Some(s),
            _ => None,
        }
    }

    pub fn begin_game(&mut self, session: Session) {
        self.screen = Screen::Game(Box::new(session), GamePhase::Playing);
    }

    pub fn pause(&mut self) {
        if let Screen::Game(_, phase) = &mut self.screen {
            if *phase == GamePhase::Playing {
                *phase = GamePhase::ConfirmExit(false);
            }
        }
    }

    // ---- drawing ------------------------------------------------------------

    pub fn draw_menu_frame(&self, ui: &Ui, pointer: Pointer) {
        clear_background(BLACK);
        match &self.screen {
            Screen::Splash(_) => ui.draw("logo", 0.0, 0.0),
            Screen::Menu(menu, sel) => {
                ui.draw("m_fon", 0.0, 0.0);
                if *menu == MenuId::Main {
                    let ru = self.settings.effective_language() == "ru";
                    draw_rectangle(LANG_X, LANG_Y, 110.0, 34.0, Color::new(0.0, 0.0, 0.0, 0.5));
                    draw_rectangle_lines(LANG_X, LANG_Y, 110.0, 34.0, 2.0, Color::new(0.6, 0.6, 0.9, 0.8));
                    let (on, off) = (Color::new(1.0, 0.85, 0.4, 1.0), Color::new(0.6, 0.6, 0.7, 1.0));
                    draw_text("EN", LANG_X + 14.0, LANG_Y + 25.0, 26.0, if ru { off } else { on });
                    draw_text("/", LANG_X + 49.0, LANG_Y + 25.0, 26.0, off);
                    draw_text("RU", LANG_X + 66.0, LANG_Y + 25.0, 26.0, if ru { on } else { off });
                }
                for (i, item) in items(*menu).iter().enumerate() {
                    let y = MENU_Y0 + i as f32 * MENU_STEP;
                    let name = match item {
                        Item::Button(n, _) | Item::Slider(n, _) | Item::Check(n, _) => *n,
                    };
                    ui.draw_button(name, MENU_X, y, i == *sel);
                    match item {
                        Item::Slider(_, id) => {
                            ui.draw("m_scrl", SLIDER_X, y);
                            let v = self.slider_value(*id);
                            ui.draw("m_scrl_sdv", SLIDER_X + 10.0 + v * 120.0, y + 10.0);
                        }
                        Item::Check(_, act) if self.checked(*act) => ui.draw("m_check", CHECK_X, y - 20.0),
                        _ => {}
                    }
                }
            }
            Screen::Help(page) => {
                ui.draw(&format!("m_fon_help{}", page + 1), 0.0, 0.0);
                let (prev, ok, next) = help_buttons();
                let over = |r: Vec2| pointer.pos.is_some_and(|p| hit(p, r.x, r.y, 60.0, 40.0));
                if *page > 0 {
                    ui.draw_button("m_help_prev", prev.x, prev.y, over(prev));
                }
                ui.draw_button("m_help_ok", ok.x, ok.y, over(ok));
                if *page < 4 {
                    ui.draw_button("m_help_next", next.x, next.y, over(next));
                }
            }
            Screen::Password(text, error) => {
                ui.draw("m_fon", 0.0, 0.0);
                let (px, py) = (170.0, 130.0);
                ui.draw("m_fon_password", px, py);
                let w = Ui::text_width(text);
                ui.draw_text(text, px + 150.0 - w / 2.0, py + 95.0, true);
                if (get_time() * 2.0) as i64 % 2 == 0 {
                    draw_rectangle(px + 150.0 + w / 2.0 + 2.0, py + 95.0, 3.0, 26.0, YELLOW);
                }
                if *error {
                    ui.draw("qmf_inc_pasword", 170.0, 140.0);
                }
                draw_keyboard(ui, keyboard_origin(MENU_W, 345.0), pointer);
            }
            Screen::Scores(mode) => {
                ui.draw("m_fon_highscores", 0.0, 0.0);
                let header = ["hsc_cool", "hsc_baby", "hsc_classic"][(*mode).min(2)];
                ui.draw(header, 0.0, 130.0);
                let table = &self.scores.tables[(*mode).min(2)];
                if table.is_empty() {
                    let t = "NO SCORES YET";
                    ui.draw_text(t, 320.0 - Ui::text_width(t) / 2.0, 260.0, false);
                }
                for (i, e) in table.iter().enumerate() {
                    let y = 180.0 + i as f32 * 28.0;
                    ui.draw_text(&format!("{}", i + 1), 60.0, y, false);
                    ui.draw_text(&e.name, 110.0, y, i == 0);
                    let s = e.score.to_string();
                    ui.draw_text(&s, 580.0 - Ui::text_width(&s), y, i == 0);
                }
            }
            Screen::Game(..) => {}
        }
    }

    pub fn draw_game_frame(&mut self, assets: &Assets, ui: &Ui, pointer: Pointer) {
        let brightness = self.settings.brightness;
        let Screen::Game(session, phase) = &mut self.screen else { return };
        clear_background(BLACK);
        render::draw_world(assets, &session.world, &mut session.earth, session.cam);
        render::draw_hud(assets, &session.world, session.index as i32 + 1);
        render::draw_brightness(brightness, VIEW_W, VIEW_H);
        let (dx, dy) = (250.0, 200.0);
        match phase {
            GamePhase::Playing => {}
            GamePhase::Paused => ui.draw("qmf_pause", dx, dy),
            GamePhase::ConfirmExit(yes) => {
                ui.draw("qmf_exit_game2", dx, dy);
                ui.draw_button("qm_yes", dx + 25.0, dy + 140.0, *yes);
                ui.draw_button("qm_no", dx + 155.0, dy + 140.0, !*yes);
            }
            GamePhase::LevelDone(_, pw) => {
                ui.draw("qmf_level_complete", dx, dy);
                let w = Ui::text_width(pw);
                ui.draw_text(pw, dx + 150.0 - w / 2.0, dy + 135.0, true);
            }
            GamePhase::GameOver(_) => ui.draw("qmf_game_over", dx, dy),
            GamePhase::EnterName(name) => {
                let (nx, ny) = (180.0, 200.0);
                ui.draw("qmf_enter_name", nx, ny);
                ui.draw_text(name, nx + 34.0, ny + 87.0, true);
                if (get_time() * 2.0) as i64 % 2 == 0 {
                    draw_rectangle(nx + 34.0 + Ui::text_width(name) + 2.0, ny + 87.0, 3.0, 26.0, YELLOW);
                }
                draw_keyboard(ui, keyboard_origin(VIEW_W, 420.0), pointer);
            }
        }
    }
}

fn help_buttons() -> (Vec2, Vec2, Vec2) {
    (vec2(225.0, 425.0), vec2(290.0, 425.0), vec2(355.0, 425.0))
}

pub fn _menu_size() -> (f32, f32) {
    let _ = ui::FILES;
    (MENU_W, MENU_H)
}
