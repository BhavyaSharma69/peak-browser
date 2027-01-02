//! How the top of the window looks: colours, sizes, icons, and what is where.
//! It produces a plain list of shapes. `mac.rs` draws them, and the tests can
//! turn them into an SVG, so the design can be checked without a Mac.
//! All positions count from the top left.

use crate::theme::{self, Theme};

pub const TABS_H: f64 = 40.0;
pub const BAR_H: f64 = 44.0;
pub const FIND_H: f64 = 42.0;
/// Room for the close, minimise and zoom buttons.
pub const LIGHTS_W: f64 = 82.0;
const PIN_W: f64 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u32, pub f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box2 {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub const fn bx(x: f64, y: f64, w: f64, h: f64) -> Box2 {
    Box2 { x, y, w, h }
}

impl Box2 {
    pub fn has(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn middle(&self, size: f64) -> Box2 {
        bx((self.x + (self.w - size) / 2.0).round(), (self.y + (self.h - size) / 2.0).round(), size, size)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Fill { at: Box2, r: f64, color: Rgba },
    /// A one-pixel outline just inside the box.
    Line { at: Box2, r: f64, color: Rgba },
    Text { at: Box2, text: String, size: f64, bold: bool, center: bool, color: Rgba },
    /// Ends at the right edge of its box.
    Right { at: Box2, text: String, size: f64, color: Rgba },
    /// An icon drawn on a 16 by 16 grid. `solid` fills it, otherwise it is stroked.
    Icon { at: Box2, path: &'static str, solid: bool, color: Rgba },
    /// A site's own icon. `mark` is the letter to show until it is known.
    Site { at: Box2, site: String, mark: char },
}

/// Everything that can be hovered or clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Tab(u64),
    CloseTab(u64),
    NewTab,
    Back,
    Forward,
    Reload,
    Site,
    Address,
    Star,
    Reader,
    Speed,
    /// Player alone, or all of YouTube.
    Player,
    /// Files on their way, or just arrived.
    Downloads,
    Moon,
    Memory,
    Settings,
    FindPrev,
    FindNext,
    FindClose,
    /// Fill in a saved password.
    Key,
    /// A button on the question card, from the left.
    Answer(usize),
    /// A line of the command bar.
    Item(usize),
    PeekOpen,
    PeekClose,
    Divider,
    /// The video waiting in a preview.
    Play,
    /// Show the page before it has finished loading.
    Reveal,
    /// Empty space, which moves the window.
    Empty,
}

pub struct TabLook {
    pub id: u64,
    pub title: String,
    pub site: Option<String>,
    pub active: bool,
    pub asleep: bool,
    pub pinned: bool,
    pub private: bool,
    pub sound: bool,
    pub muted: bool,
    /// Place in the play queue, from 1.
    pub queued: Option<usize>,
    /// Tabs stacked under this one.
    pub kids: Vec<TabLook>,
}

impl TabLook {
    /// This tab, or one in its stack, is on screen.
    fn front(&self) -> bool {
        self.active || self.kids.iter().any(|k| k.active)
    }
    fn heard(&self) -> bool {
        self.sound || self.kids.iter().any(|k| k.sound)
    }
}

#[derive(Default)]
pub struct Look {
    pub width: f64,
    pub dark: bool,
    /// Full screen has no window buttons to make room for.
    pub full_screen: bool,
    /// Room for window buttons on the right, which Windows has there.
    pub right: f64,
    pub focused: bool,
    /// The tab on screen is private.
    pub private: bool,
    /// The tab whose stack is showing.
    pub open_stack: Option<u64>,
    pub tabs: Vec<TabLook>,
    pub hover: Option<Spot>,
    pub pressed: Option<Spot>,
    pub can_back: bool,
    pub can_forward: bool,
    pub loading: bool,
    /// 0 to 1 while loading.
    pub progress: f64,
    pub is_site: bool,
    pub insecure: bool,
    pub shield: bool,
    pub js_off: bool,
    pub starred: bool,
    pub dark_sites: bool,
    /// Shown only when the page has a video, or the speed is not normal.
    pub speed: Option<String>,
    pub memory: String,
    pub editing: bool,
    pub finding: bool,
    pub find_note: String,
    /// A password is saved for the sign-in form on this page.
    pub key: bool,
    /// On YouTube: whether this is the player alone, or videos open in it.
    pub player: Option<bool>,
    /// How far the downloads are, from 0 to 1, when there are any.
    pub downloads: Option<f64>,
    /// The answer to a formula being typed.
    pub answer: Option<String>,
    /// How far the highlight still is from the front tab.
    pub slide: f64,
    /// New tabs that are still growing, from 0 to 1.
    pub growing: Vec<(u64, f64)>,
    /// What is under the pointer fades in, and stairs come down: how far they are
    /// from arriving, so that 0 means there.
    pub hover_left: f64,
    pub stairs_left: f64,
}

#[derive(PartialEq)]
pub struct Scene {
    pub shapes: Vec<Shape>,
    pub spots: Vec<(Box2, Spot)>,
    /// Where the address and find text fields go.
    pub address: Box2,
    pub find: Box2,
}

// ---------------------------------------------------------------- colours

pub struct Colors {
    pub strip: u32,
    pub bar: u32,
    pub pill: u32,
    pub text: u32,
    pub dim: u32,
    pub accent: u32,
    pub warn: u32,
    pub line: Rgba,
    pub hover: Rgba,
    pub press: Rgba,
}

pub fn colors(dark: bool, private: bool) -> Colors {
    theme::now().colors(dark, private)
}

/// A steady colour for a site's letter, from its name.
pub fn site_color(site: &str) -> u32 {
    const SET: [u32; 8] = [0x3a78b5, 0x2f8f83, 0x8a63c9, 0xc0603f, 0x4f8a45, 0xb4477a, 0x5a6fc4, 0xa0782a];
    SET[site.bytes().fold(7usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)) % SET.len()]
}

// ---------------------------------------------------------------- icons
// Only M, L, C and Z with absolute positions, so they are easy to draw anywhere.

pub mod icon {
    pub const BACK: &str = "M 9.5 3.5 L 5 8 L 9.5 12.5";
    pub const FORWARD: &str = "M 6.5 3.5 L 11 8 L 6.5 12.5";
    pub const RELOAD: &str = "M 13 8 C 13 10.8 10.8 13 8 13 C 5.2 13 3 10.8 3 8 C 3 5.2 5.2 3 8 3 C 10 3 11.6 4 12.6 5.6 M 13 2.6 L 13 6 L 9.6 6";
    pub const CLOSE: &str = "M 4.5 4.5 L 11.5 11.5 M 11.5 4.5 L 4.5 11.5";
    pub const PLUS: &str = "M 8 3.5 L 8 12.5 M 3.5 8 L 12.5 8";
    pub const SHIELD: &str = "M 8 1.8 L 13 3.6 L 13 7.6 C 13 10.8 10.9 13.2 8 14.3 C 5.1 13.2 3 10.8 3 7.6 L 3 3.6 Z";
    pub const SHIELD_OFF: &str = "M 8 1.8 L 13 3.6 L 13 7.6 C 13 10.8 10.9 13.2 8 14.3 C 5.1 13.2 3 10.8 3 7.6 L 3 3.6 Z M 5.8 5.8 L 10.2 10.2";
    pub const SEARCH: &str = "M 11 7 C 11 9.2 9.2 11 7 11 C 4.8 11 3 9.2 3 7 C 3 4.8 4.8 3 7 3 C 9.2 3 11 4.8 11 7 Z M 10 10 L 13.2 13.2";
    pub const STAR: &str = "M 8 2 L 9.8 5.8 L 14 6.3 L 10.9 9.2 L 11.7 13.4 L 8 11.3 L 4.3 13.4 L 5.1 9.2 L 2 6.3 L 6.2 5.8 Z";
    pub const READER: &str = "M 3 4 L 13 4 M 3 7 L 13 7 M 3 10 L 13 10 M 3 13 L 9 13";
    pub const MOON: &str = "M 13 9.6 C 12.3 9.9 11.6 10 10.9 10 C 8.2 10 6 7.8 6 5.1 C 6 4.2 6.2 3.3 6.7 2.6 C 4.3 3.2 2.6 5.4 2.6 8 C 2.6 11.1 5.1 13.5 8.1 13.5 C 10.4 13.5 12.3 11.9 13 9.6 Z";
    pub const SLIDERS: &str = "M 2.5 5 L 8 5 M 11.5 5 L 13.5 5 M 11.5 5 C 11.5 6 10.7 6.8 9.75 6.8 C 8.8 6.8 8 6 8 5 C 8 4 8.8 3.2 9.75 3.2 C 10.7 3.2 11.5 4 11.5 5 Z M 2.5 11 L 4.5 11 M 8 11 L 13.5 11 M 8 11 C 8 12 7.2 12.8 6.25 12.8 C 5.3 12.8 4.5 12 4.5 11 C 4.5 10 5.3 9.2 6.25 9.2 C 7.2 9.2 8 10 8 11 Z";
    pub const SOUND: &str = "M 2.5 6.2 L 5 6.2 L 8.2 3.5 L 8.2 12.5 L 5 9.8 L 2.5 9.8 Z M 10.5 5.8 C 11.9 7 11.9 9 10.5 10.2 M 12.2 4.2 C 14.5 6.3 14.5 9.7 12.2 11.8";
    pub const MUTED: &str = "M 2.5 6.2 L 5 6.2 L 8.2 3.5 L 8.2 12.5 L 5 9.8 L 2.5 9.8 Z M 10.5 6.2 L 14 9.8 M 14 6.2 L 10.5 9.8";
    pub const UP: &str = "M 3.5 10 L 8 5.5 L 12.5 10";
    pub const DOWN: &str = "M 3.5 6 L 8 10.5 L 12.5 6";
    pub const WARN: &str = "M 8 2.5 L 14.2 13 L 1.8 13 Z M 8 6.5 L 8 9.5 M 8 11 L 8 11.3";
    /// A screen on a stand, with a play mark.
    pub const SCREEN: &str = "M 3.4 2.8 L 12.6 2.8 C 13.6 2.8 14.2 3.4 14.2 4.4 L 14.2 9.6 C 14.2 10.6 13.6 11.2 12.6 11.2 L 3.4 11.2 C 2.4 11.2 1.8 10.6 1.8 9.6 L 1.8 4.4 C 1.8 3.4 2.4 2.8 3.4 2.8 Z M 5.2 13.8 L 10.8 13.8 M 6.8 5 L 10 7 L 6.8 9 Z";
    pub const KEY: &str = "M 13.2 5.5 C 13.2 7 12 8.2 10.5 8.2 C 9 8.2 7.8 7 7.8 5.5 C 7.8 4 9 2.8 10.5 2.8 C 12 2.8 13.2 4 13.2 5.5 Z M 8.6 7.4 L 2.8 13.2 M 5.2 10.8 L 7 12.6 M 2.8 13.2 L 4.4 14.8";
    /// An arrow into a tray.
    pub const DOWNLOAD: &str = "M 8 2.5 L 8 9.6 M 4.8 6.6 L 8 9.8 L 11.2 6.6 M 3 12.6 L 13 12.6";
    pub const CLOCK: &str = "M 8 2.5 C 11 2.5 13.5 5 13.5 8 C 13.5 11 11 13.5 8 13.5 C 5 13.5 2.5 11 2.5 8 C 2.5 5 5 2.5 8 2.5 Z M 8 5 L 8 8.2 L 10.3 9.5";
    pub const TAB: &str = "M 2.5 5 C 2.5 4 3 3.5 4 3.5 L 12 3.5 C 13 3.5 13.5 4 13.5 5 L 13.5 11 C 13.5 12 13 12.5 12 12.5 L 4 12.5 C 3 12.5 2.5 12 2.5 11 Z M 2.5 6.3 L 13.5 6.3";
    pub const BOLT: &str = "M 9 1.8 L 3.5 9 L 7.6 9 L 7 14.2 L 12.5 7 L 8.4 7 Z";
    pub const SUM: &str = "M 3.5 5.5 L 12.5 5.5 M 3.5 10.5 L 12.5 10.5";
    pub const PLAY: &str = "M 5.2 3.2 L 13 8 L 5.2 12.8 Z";
    /// The Peak mountain.
    pub const PEAK: &str = "M 1 13 L 6.5 3.5 L 9.3 8.3 L 10.8 6 L 15 13 Z";
}

// ---------------------------------------------------------------- the scene

/// Widths of the tabs: (x, width), from left to right, and where "+" goes.
fn tab_places(look: &Look) -> (Vec<(f64, f64)>, f64) {
    let start = if look.full_screen || look.right > 0.0 { 10.0 } else { LIGHTS_W };
    let pins = look.tabs.iter().filter(|t| t.pinned).count() as f64;
    let rest = (look.tabs.len() as f64 - pins).max(1.0);
    let each = ((look.width - start - look.right - 48.0 - pins * PIN_W) / rest).clamp(30.0, 220.0).floor();
    let mut x = start;
    let places = look
        .tabs
        .iter()
        .map(|t| {
            let grown = look.growing.iter().find(|g| g.0 == t.id).map_or(1.0, |g| g.1);
            let w = if t.pinned { PIN_W } else { (each * grown).round().max(30.0) };
            x += w;
            (x - w, w)
        })
        .collect();
    (places, x)
}

/// Where a dragged tab belongs: the position in the list under `x`.
pub fn tab_index_at(look: &Look, x: f64) -> usize {
    let (places, _) = tab_places(look);
    places.iter().position(|(px, w)| x < px + w).unwrap_or(places.len().saturating_sub(1))
}

/// The tab on screen and where it starts.
pub fn front(look: &Look) -> Option<(u64, f64)> {
    let i = look.tabs.iter().position(TabLook::front)?;
    Some((look.tabs[i].id, tab_places(look).0[i].0))
}

/// What a theme's tab bar is made of.
fn texture(s: &mut Vec<Shape>, c: &Colors, w: f64, height: f64) {
    let mut fill = |x: f64, y: f64, w: f64, h: f64, v: u32, a: f64| s.push(Shape::Fill { at: bx(x, y, w, h), r: 0.0, color: Rgba(v, a) });
    match theme::now() {
        Theme::Antique => {
            // The double rule of an old title page.
            fill(0.0, 2.0, w, 1.0, c.line.0, 0.35);
            fill(0.0, 4.0, w, 0.5, c.line.0, 0.35);
        }
        Theme::Brainfuck => {
            for i in 0..(height / 3.0) as usize {
                fill(0.0, i as f64 * 3.0, w, 1.0, c.accent, 0.035);
            }
        }
        Theme::Blueprint => {
            for i in 0..=(w / 20.0) as usize {
                fill(i as f64 * 20.0, 0.0, 1.0, height, 0xffffff, if i % 5 == 0 { 0.09 } else { 0.04 });
            }
            for i in 0..=(height / 20.0) as usize {
                fill(0.0, i as f64 * 20.0, w, 1.0, 0xffffff, 0.04);
            }
        }
        Theme::Cockpit => {
            // A scale, like the edge of an instrument.
            for i in 0..=(w / 10.0) as usize {
                let tall = if i % 10 == 0 { 5.0 } else { 2.5 };
                fill(i as f64 * 10.0, 0.0, 1.0, tall, c.accent, if i % 10 == 0 { 0.6 } else { 0.28 });
            }
        }
        Theme::Blackboard => {
            // Grain of the wooden frame.
            for (y, a) in [(3.0, 0.16), (9.0, 0.08), (16.0, 0.13), (24.0, 0.07), (31.0, 0.14)] {
                fill(0.0, y, w, 1.0, 0x1b0e05, a);
            }
            fill(0.0, TABS_H - 2.0, w, 2.0, 0x1b0e05, 0.35);
        }
        Theme::Cool => fill(0.0, TABS_H - 2.0, w, 2.0, 0x111111, 1.0),
        _ => {}
    }
}

/// How far the page has loaded, at the bottom of the toolbar.
fn progress(s: &mut Vec<Shape>, c: &Colors, w: f64, height: f64, p: f64) {
    let long = (w * p).round();
    let mut fill = |x: f64, y: f64, w: f64, h: f64, r: f64, v: u32, a: f64| s.push(Shape::Fill { at: bx(x, y, w, h), r, color: Rgba(v, a) });
    // A bar made of pieces.
    let pieces = |each: f64| (0..(long / each) as usize).map(move |i| i as f64 * each);
    match theme::now() {
        Theme::Brainfuck => pieces(9.0).for_each(|x| fill(x, height - 5.0, 7.0, 5.0, 0.0, c.accent, 1.0)),
        Theme::Cockpit => pieces(14.0).for_each(|x| fill(x, height - 4.0, 11.0, 4.0, 0.0, if x > w * 0.85 { 0x6fe36f } else { c.accent }, 1.0)),
        Theme::Cool => {
            const SET: [u32; 6] = [0xff2e63, 0xff8a00, 0xffd60a, 0x1fc96b, 0x1e9bff, 0x8b3dff];
            for (i, v) in SET.into_iter().enumerate() {
                fill(long / 6.0 * i as f64, height - 5.0, long / 6.0 + 0.5, 5.0, 0.0, v, 1.0);
            }
        }
        Theme::Chill => {
            for i in 0..24 {
                let v = theme::mix(0xff8f7a, 0xb08cff, i as f64 / 23.0);
                fill(long / 24.0 * i as f64, height - 3.0, long / 24.0 + 0.5, 3.0, 0.0, v, 1.0);
            }
        }
        Theme::Antique => {
            fill(0.0, height - 2.0, long, 1.5, 0.0, c.accent, 1.0);
            fill(long - 3.0, height - 6.0, 6.0, 6.0, 9.0, c.accent, 1.0);
        }
        Theme::Blueprint => {
            pieces(16.0).for_each(|x| fill(x, height - 2.0, 10.0, 2.0, 0.0, c.accent, 1.0));
            fill(long - 1.0, height - 7.0, 1.5, 7.0, 0.0, c.accent, 1.0);
        }
        Theme::Blackboard => {
            // Chalk is never quite even.
            for (i, x) in pieces(6.0).enumerate() {
                let n = (i * 7 % 5) as f64;
                fill(x, height - 4.0 + n * 0.22, 6.5, 2.4, 1.0, 0xffffff, 0.6 + n * 0.08);
            }
        }
        _ => fill(0.0, height - 2.0, long, 2.0, 1.0, c.accent, 1.0),
    }
}

/// Moves a shape.
pub fn place(s: &mut Shape, dx: f64, dy: f64) {
    let (Shape::Fill { at, .. } | Shape::Line { at, .. } | Shape::Text { at, .. } | Shape::Right { at, .. } | Shape::Icon { at, .. } | Shape::Site { at, .. }) = s;
    at.x += dx;
    at.y += dy;
}

/// Moves a shape down and fades it.
fn shift(s: &mut Shape, dy: f64, alpha: f64) {
    let (at, color) = match s {
        Shape::Fill { at, color, .. } | Shape::Line { at, color, .. } | Shape::Text { at, color, .. } | Shape::Right { at, color, .. } | Shape::Icon { at, color, .. } => (at, Some(color)),
        Shape::Site { at, .. } => (at, None),
    };
    at.y += dy;
    if let Some(c) = color {
        c.1 *= alpha;
    }
}

pub fn scene(look: &Look) -> Scene {
    let c = colors(look.dark, look.private);
    let solid = |v: u32| Rgba(v, 1.0);
    let w = look.width;
    let mut s: Vec<Shape> = vec![];
    let mut spots: Vec<(Box2, Spot)> = vec![];
    let over = |k: Spot| look.hover == Some(k);
    let back_color = |k: Spot| -> Option<Rgba> {
        let in_now = 1.0 - look.hover_left;
        (look.pressed == Some(k) && over(k)).then_some(c.press).or(over(k).then_some(Rgba(c.hover.0, c.hover.1 * in_now)))
    };
    let height = TABS_H + BAR_H + if look.finding { FIND_H } else { 0.0 };

    s.push(Shape::Fill { at: bx(0.0, 0.0, w, TABS_H), r: 0.0, color: solid(c.strip) });
    s.push(Shape::Fill { at: bx(0.0, TABS_H, w, height - TABS_H), r: 0.0, color: solid(c.bar) });

    texture(&mut s, &c, w, height);

    // ---- tabs
    let (places, end) = tab_places(look);
    let fade = if look.focused { 1.0 } else { 0.75 };
    for (i, (t, &(x, tw))) in look.tabs.iter().zip(&places).enumerate() {
        let at = bx(x + 2.0, 6.0, tw - 4.0, TABS_H - 6.0);
        let front = t.front();
        let near = look.open_stack == Some(t.id) || over(Spot::Tab(t.id)) || over(Spot::CloseTab(t.id));
        if front {
            // Rounded at the top, and flowing into the toolbar below.
            let bar = c.bar;
            let at = bx(at.x + look.slide, at.y, at.w, at.h);
            s.push(Shape::Fill { at, r: 9.0, color: solid(bar) });
            s.push(Shape::Fill { at: bx(at.x, at.y + 12.0, at.w, at.h - 12.0), r: 0.0, color: solid(bar) });
            match theme::now() {
                // A thick outline, open at the bottom.
                Theme::Cool => {
                    for b in [bx(at.x, at.y, at.w, 2.0), bx(at.x, at.y, 2.0, at.h), bx(at.x + at.w - 2.0, at.y, 2.0, at.h)] {
                        s.push(Shape::Fill { at: b, r: 0.0, color: Rgba(0x111111, 1.0) });
                    }
                }
                Theme::Brainfuck | Theme::Cockpit => s.push(Shape::Fill { at: bx(at.x, at.y, at.w, 2.0), r: 0.0, color: solid(c.accent) }),
                Theme::Antique | Theme::Blueprint => s.push(Shape::Fill { at: bx(at.x, at.y, at.w, 1.0), r: 0.0, color: c.line }),
                _ => {}
            }
        } else if near {
            s.push(Shape::Fill { at: bx(at.x, at.y, at.w, 28.0), r: 8.0, color: Rgba(c.hover.0, c.hover.1 * (1.0 - look.hover_left)) });
        } else if !look.tabs.get(i + 1).is_none_or(|n| n.front()) {
            s.push(Shape::Fill { at: bx(x + tw - 0.5, 13.0, 1.0, 14.0), r: 0.0, color: c.line });
        }
        let mid = 20.0;
        let alpha = if front { 1.0 } else if t.asleep { 0.5 } else { 0.85 } * fade;
        let ink = Rgba(if front { c.text } else { c.dim }, if front { 1.0 } else if t.asleep { 0.75 } else { 1.0 });
        let small = tw < 64.0;
        let icon_x = if t.pinned || small { at.x + (at.w - 16.0) / 2.0 } else { at.x + 10.0 };
        let icon_at = bx(icon_x.round(), mid - 8.0, 16.0, 16.0);
        match &t.site {
            Some(site) => s.push(Shape::Site {
                at: icon_at,
                site: site.clone(),
                mark: crate::core::letter(site),
            }),
            None => s.push(Shape::Icon { at: icon_at, path: icon::PEAK, solid: true, color: Rgba(c.accent, alpha) }),
        }
        if t.asleep {
            // A little moon on the corner of the icon.
            let m = bx(icon_at.x + 8.0, icon_at.y + 7.0, 11.0, 11.0);
            s.push(Shape::Fill { at: m, r: 5.5, color: solid(if near { c.bar } else { c.strip }) });
            s.push(Shape::Icon { at: bx(m.x + 1.0, m.y + 1.0, 9.0, 9.0), path: icon::MOON, solid: true, color: solid(c.accent) });
        }
        if !t.kids.is_empty() && (t.pinned || small) {
            // No room for the number, so a dot says there is a stack.
            s.push(Shape::Fill { at: bx(icon_at.x + 5.5, 31.0, 5.0, 3.0), r: 1.5, color: solid(c.accent) });
        }
        spots.push((bx(x, 0.0, tw, TABS_H), Spot::Tab(t.id)));
        if !t.pinned && !small {
            let show_close = front || near;
            let sound = t.heard() || t.muted;
            let right = at.x + at.w - 26.0;
            let text_end = right + if show_close { 0.0 } else { 18.0 } - if sound { 20.0 } else { 0.0 };
            let badge = if t.kids.is_empty() { 0.0 } else { 24.0 };
            s.push(Shape::Text {
                at: bx(icon_at.x + 24.0, mid - 8.0, text_end - badge - icon_at.x - 28.0, 16.0),
                text: t.title.clone(),
                size: 12.0,
                bold: false,
                center: false,
                color: ink,
            });
            if sound {
                let p = if t.muted { icon::MUTED } else { icon::SOUND };
                s.push(Shape::Icon { at: bx(text_end + 1.0, mid - 7.0, 14.0, 14.0), path: p, solid: false, color: solid(c.accent) });
            }
            if badge > 0.0 {
                let b = bx(text_end - badge + 1.0, mid - 8.0, 20.0, 16.0);
                s.push(Shape::Fill { at: b, r: 8.0, color: Rgba(c.accent, if front { 0.22 } else { 0.16 }) });
                s.push(Shape::Text { at: bx(b.x, b.y + 1.5, b.w, 13.0), text: t.kids.len().to_string(), size: 10.0, bold: true, center: true, color: solid(c.accent) });
            }
            if show_close {
                let b = bx(right, mid - 10.0, 20.0, 20.0);
                if let Some(color) = back_color(Spot::CloseTab(t.id)) {
                    s.push(Shape::Fill { at: b, r: 6.0, color });
                }
                s.push(Shape::Icon { at: b.middle(14.0), path: icon::CLOSE, solid: false, color: solid(c.dim) });
                spots.push((b, Spot::CloseTab(t.id)));
            }
        }
    }

    // ---- buttons
    let button = |s: &mut Vec<Shape>, spots: &mut Vec<(Box2, Spot)>, at: Box2, spot: Spot, path: &'static str, filled: bool, color: Rgba, on: bool| {
        if on {
            if let Some(color) = back_color(spot) {
                s.push(Shape::Fill { at, r: 8.0, color });
            }
            spots.push((at, spot));
        }
        let color = if on { color } else { Rgba(color.0, 0.35) };
        s.push(Shape::Icon { at: at.middle(16.0), path, solid: filled, color });
    };
    button(&mut s, &mut spots, bx(end + 6.0, 6.0, 28.0, 28.0), Spot::NewTab, icon::PLUS, false, solid(c.dim), true);

    let top = TABS_H + 7.0;
    let size = 30.0;
    let ink = solid(c.text);
    button(&mut s, &mut spots, bx(8.0, top, size, size), Spot::Back, icon::BACK, false, ink, look.can_back);
    button(&mut s, &mut spots, bx(40.0, top, size, size), Spot::Forward, icon::FORWARD, false, ink, look.can_forward);
    let reload = if look.loading { icon::CLOSE } else { icon::RELOAD };
    button(&mut s, &mut spots, bx(72.0, top, size, size), Spot::Reload, reload, false, ink, true);

    let mut r = w - 8.0 - size;
    button(&mut s, &mut spots, bx(r, top, size, size), Spot::Settings, icon::SLIDERS, false, ink, true);
    r -= size + 2.0;
    let moon = if look.dark_sites { solid(c.accent) } else { ink };
    button(&mut s, &mut spots, bx(r, top, size, size), Spot::Moon, icon::MOON, look.dark_sites, moon, true);
    r -= 72.0;
    let chip = bx(r, top + 3.0, 66.0, 24.0);
    if let Some(color) = back_color(Spot::Memory) {
        s.push(Shape::Fill { at: chip, r: 8.0, color });
    }
    s.push(Shape::Line { at: chip, r: 8.0, color: c.line });
    s.push(Shape::Text {
        at: bx(chip.x, chip.y + 4.5, chip.w, 15.0),
        text: look.memory.clone(),
        size: 11.0,
        bold: true,
        center: true,
        color: solid(c.dim),
    });
    spots.push((chip, Spot::Memory));
    if let Some(part) = look.downloads {
        r -= 36.0;
        let at = bx(r, top, size, size);
        button(&mut s, &mut spots, at, Spot::Downloads, icon::DOWNLOAD, false, if part >= 1.0 { solid(c.accent) } else { ink }, true);
        if part < 1.0 {
            s.push(Shape::Fill { at: bx(at.x + 5.0, at.y + 26.0, 20.0, 3.0), r: 1.5, color: c.line });
            s.push(Shape::Fill { at: bx(at.x + 5.0, at.y + 26.0, (20.0 * part).max(3.0), 3.0), r: 1.5, color: solid(c.accent) });
        }
    }
    if let Some(on) = look.player {
        r -= 36.0;
        let at = bx(r, top, size, size);
        if on {
            s.push(Shape::Fill { at, r: 8.0, color: Rgba(c.accent, 0.18) });
        }
        button(&mut s, &mut spots, at, Spot::Player, icon::SCREEN, false, if on { solid(c.accent) } else { ink }, true);
    }
    if let Some(speed) = &look.speed {
        r -= 52.0;
        let at = bx(r, top + 3.0, 46.0, 24.0);
        s.push(Shape::Fill { at, r: 8.0, color: back_color(Spot::Speed).unwrap_or(c.hover) });
        s.push(Shape::Text { at: bx(at.x, at.y + 4.5, at.w, 15.0), text: speed.clone(), size: 11.0, bold: true, center: true, color: solid(c.accent) });
        spots.push((at, Spot::Speed));
    }

    // ---- address
    let pill = bx(110.0, top, r - 120.0, size);
    s.push(Shape::Fill { at: pill, r: 10.0, color: solid(c.pill) });
    if look.editing {
        s.push(Shape::Line { at: pill, r: 10.0, color: solid(c.accent) });
        s.push(Shape::Line { at: bx(pill.x + 1.0, pill.y + 1.0, pill.w - 2.0, pill.h - 2.0), r: 9.0, color: Rgba(c.accent, 0.35) });
    } else if over(Spot::Address) {
        s.push(Shape::Line { at: pill, r: 10.0, color: c.line });
    }
    spots.push((pill, Spot::Address));
    let left = bx(pill.x + 3.0, pill.y + 3.0, 24.0, 24.0);
    if look.is_site && !look.editing {
        if let Some(color) = back_color(Spot::Site) {
            s.push(Shape::Fill { at: left, r: 7.0, color });
        }
        let (path, color) = if look.insecure {
            (icon::WARN, c.warn)
        } else if look.shield {
            (icon::SHIELD, c.accent)
        } else {
            (icon::SHIELD_OFF, c.warn)
        };
        s.push(Shape::Icon { at: left.middle(16.0), path, solid: false, color: solid(color) });
        spots.push((left, Spot::Site));
    } else {
        s.push(Shape::Icon { at: left.middle(16.0), path: icon::SEARCH, solid: false, color: solid(c.dim) });
    }
    let mut pr = pill.x + pill.w - 3.0;
    if look.is_site && !look.editing {
        for (spot, path, filled, color) in [
            (Spot::Star, icon::STAR, look.starred, if look.starred { c.accent } else { c.dim }),
            (Spot::Reader, icon::READER, false, c.dim),
        ] {
            pr -= 24.0;
            let at = bx(pr, pill.y + 3.0, 24.0, 24.0);
            if let Some(color) = back_color(spot) {
                s.push(Shape::Fill { at, r: 7.0, color });
            }
            s.push(Shape::Icon { at: at.middle(16.0), path, solid: filled, color: solid(color) });
            spots.push((at, spot));
            pr -= 2.0;
        }
        if look.key {
            pr -= 24.0;
            let at = bx(pr, pill.y + 3.0, 24.0, 24.0);
            s.push(Shape::Fill { at, r: 7.0, color: back_color(Spot::Key).unwrap_or(Rgba(c.accent, 0.16)) });
            s.push(Shape::Icon { at: at.middle(16.0), path: icon::KEY, solid: false, color: solid(c.accent) });
            spots.push((at, Spot::Key));
            pr -= 2.0;
        }
        if look.js_off {
            pr -= 40.0;
            let at = bx(pr, pill.y + 7.0, 36.0, 16.0);
            s.push(Shape::Fill { at, r: 5.0, color: Rgba(c.warn, 0.16) });
            s.push(Shape::Text { at: bx(at.x, at.y + 1.5, at.w, 13.0), text: "No JS".into(), size: 9.5, bold: true, center: true, color: solid(c.warn) });
        }
    }
    if let Some(answer) = look.answer.as_ref().filter(|_| look.editing) {
        let w = (answer.chars().count() as f64 * 8.0 + 30.0).min(pill.w / 2.0);
        pr -= w;
        s.push(Shape::Text { at: bx(pr, pill.y + 6.5, w - 8.0, 17.0), text: format!("= {answer}"), size: 13.0, bold: true, center: true, color: solid(c.accent) });
    }
    let address = bx(pill.x + 31.0, pill.y + 6.5, pr - pill.x - 37.0, 18.0);

    // ---- find
    let fy = TABS_H + BAR_H;
    let fbox = bx(w - 380.0, fy + 5.0, 250.0, 28.0);
    if look.finding {
        s.push(Shape::Fill { at: bx(0.0, fy, w, 1.0), r: 0.0, color: c.line });
        s.push(Shape::Fill { at: fbox, r: 9.0, color: solid(c.pill) });
        s.push(Shape::Icon { at: bx(fbox.x + 8.0, fbox.y + 6.0, 16.0, 16.0), path: icon::SEARCH, solid: false, color: solid(c.dim) });
        s.push(Shape::Text { at: bx(fbox.x - 110.0, fbox.y + 6.0, 100.0, 16.0), text: look.find_note.clone(), size: 12.0, bold: false, center: false, color: solid(c.warn) });
        for (i, (spot, path)) in
            [(Spot::FindPrev, icon::UP), (Spot::FindNext, icon::DOWN), (Spot::FindClose, icon::CLOSE)].into_iter().enumerate()
        {
            button(&mut s, &mut spots, bx(w - 122.0 + i as f64 * 38.0, fy + 5.0, 34.0, 28.0), spot, path, false, ink, true);
        }
    }

    // ---- bottom edge, or how far the page has loaded
    let edge = if theme::now() == Theme::Cool { 2.0 } else { 1.0 };
    s.push(Shape::Fill { at: bx(0.0, height - edge, w, edge), r: 0.0, color: c.line });
    if look.loading {
        progress(&mut s, &c, w, height, look.progress.clamp(0.06, 1.0));
    }
    Scene { shapes: s, spots, address, find: bx(fbox.x + 30.0, fbox.y + 5.5, fbox.w - 38.0, 18.0) }
}

// ---------------------------------------------------------------- stacks

const STEP_W: f64 = 270.0;
const STEP_H: f64 = 34.0;
const STEP_GAP: f64 = 5.0;
const STEP_IN: f64 = 16.0;
/// Space around the steps for their shadow.
const EDGE: f64 = 12.0;
const STEPS_MAX: usize = 12;

/// The tabs under `id`, coming down like stairs. Returns where the whole thing
/// goes in the window, and its shapes counted from its own corner.
pub fn stack(look: &Look, id: u64) -> Option<(Box2, Scene)> {
    let i = look.tabs.iter().position(|t| t.id == id)?;
    let t = &look.tabs[i];
    if t.kids.is_empty() {
        return None;
    }
    let c = colors(look.dark, look.private);
    let solid = |v: u32| Rgba(v, 1.0);
    let (places, _) = tab_places(look);
    let shown = t.kids.len().min(STEPS_MAX);
    let hidden = t.kids.len() - shown;
    // Long stacks use shorter steps to the side, so they stay near the tab.
    let side = STEP_IN.min(96.0 / shown as f64);
    let w = EDGE * 2.0 + STEP_W + side * (shown - 1) as f64;
    let h = EDGE + shown as f64 * (STEP_H + STEP_GAP) + if hidden > 0 { 24.0 } else { 0.0 } + EDGE;
    let x = (places[i].0 - EDGE + 8.0).min(look.width - w).max(0.0);
    let at = bx(x, TABS_H - 2.0, w, h);
    let mut s = vec![];
    let mut spots = vec![];
    // The newest is the last step, so show the end of a very long stack.
    for (n, k) in t.kids.iter().skip(hidden).enumerate() {
        let b = bx(EDGE + n as f64 * side, 6.0 + n as f64 * (STEP_H + STEP_GAP), STEP_W, STEP_H);
        // Each step drops a little after the one above it.
        let here = theme::stagger(1.0 - look.stairs_left, n, shown);
        if here <= 0.0 {
            continue;
        }
        let first = s.len();
        let near = look.hover == Some(Spot::Tab(k.id)) || look.hover == Some(Spot::CloseTab(k.id));
        for (grow, a) in [(4.0, 0.05), (2.5, 0.08), (1.0, 0.12)] {
            s.push(Shape::Fill { at: bx(b.x - grow, b.y - grow + 2.0, b.w + grow * 2.0, b.h + grow * 2.0), r: 11.0 + grow, color: Rgba(0x000000, a) });
        }
        s.push(Shape::Fill { at: b, r: 11.0, color: solid(c.bar) });
        if near {
            s.push(Shape::Fill { at: b, r: 11.0, color: c.hover });
        }
        s.push(Shape::Line { at: b, r: 11.0, color: if k.active { Rgba(c.accent, 0.9) } else { c.line } });
        let icon_at = bx(b.x + 11.0, b.y + 9.0, 16.0, 16.0);
        s.push(match &k.site {
            Some(site) => Shape::Site { at: icon_at, site: site.clone(), mark: crate::core::letter(site) },
            None => Shape::Icon { at: icon_at, path: icon::PEAK, solid: true, color: solid(c.accent) },
        });
        if k.asleep {
            let m = bx(icon_at.x + 8.0, icon_at.y + 7.0, 11.0, 11.0);
            s.push(Shape::Fill { at: m, r: 5.5, color: solid(c.bar) });
            s.push(Shape::Icon { at: bx(m.x + 1.0, m.y + 1.0, 9.0, 9.0), path: icon::MOON, solid: true, color: solid(c.accent) });
        }
        spots.push((b, Spot::Tab(k.id)));
        let close = bx(b.x + b.w - 29.0, b.y + 6.0, 22.0, 22.0);
        if look.hover == Some(Spot::CloseTab(k.id)) {
            s.push(Shape::Fill { at: close, r: 6.0, color: c.press });
        }
        s.push(Shape::Icon { at: close.middle(14.0), path: icon::CLOSE, solid: false, color: solid(c.dim) });
        spots.push((close, Spot::CloseTab(k.id)));
        let mut end = close.x - 4.0;
        if let Some(n) = k.queued {
            let (text, w) = if n == 1 { ("Up next".to_string(), 52.0) } else { (format!("#{n}"), 28.0) };
            end -= w + 4.0;
            let p = bx(end + 4.0, b.y + 9.0, w, 16.0);
            s.push(Shape::Fill { at: p, r: 8.0, color: Rgba(c.accent, if n == 1 { 0.24 } else { 0.14 }) });
            s.push(Shape::Text { at: bx(p.x, p.y + 1.5, p.w, 13.0), text, size: 10.0, bold: true, center: true, color: solid(c.accent) });
        }
        if k.sound || k.muted {
            end -= 20.0;
            let p = if k.muted { icon::MUTED } else { icon::SOUND };
            s.push(Shape::Icon { at: bx(end + 2.0, b.y + 10.0, 14.0, 14.0), path: p, solid: false, color: solid(c.accent) });
        }
        s.push(Shape::Text {
            at: bx(b.x + 36.0, b.y + 9.5, end - b.x - 40.0, 16.0),
            text: k.title.clone(),
            size: 12.0,
            bold: k.active,
            center: false,
            color: solid(if k.active || near { c.text } else { c.dim }),
        });
        if here < 1.0 {
            // Icons can't fade, so they join near the end.
            let step: Vec<Shape> = s.drain(first..).filter(|x| here > 0.5 || !matches!(x, Shape::Site { .. })).collect();
            s.extend(step.into_iter().map(|mut x| {
                shift(&mut x, (here - 1.0) * 22.0, here);
                x
            }));
        }
    }
    if hidden > 0 {
        let y = 6.0 + shown as f64 * (STEP_H + STEP_GAP);
        let b = bx(EDGE + (shown - 1) as f64 * side, y, 90.0, 20.0);
        s.push(Shape::Fill { at: b, r: 10.0, color: solid(c.bar) });
        s.push(Shape::Text { at: bx(b.x, b.y + 3.0, b.w, 14.0), text: format!("{hidden} older"), size: 11.0, bold: false, center: true, color: solid(c.dim) });
    }
    let none = bx(0.0, 0.0, 0.0, 0.0);
    Some((at, Scene { shapes: s, spots, address: none, find: none }))
}

// ---------------------------------------------------------------- overlays

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ItemKind {
    Tab,
    Bookmark,
    History,
    Command,
    Search,
    Sum,
}

pub struct Item {
    pub kind: ItemKind,
    pub title: String,
    /// Shown small on the right: a shortcut or a site.
    pub hint: String,
}

const COMMAND_W: f64 = 600.0;
const ITEM_H: f64 = 38.0;

fn shadow(s: &mut Vec<Shape>, b: Box2, r: f64) {
    for (grow, a) in [(10.0, 0.03), (7.0, 0.04), (4.0, 0.06), (1.5, 0.10)] {
        s.push(Shape::Fill { at: bx(b.x - grow, b.y - grow + 4.0, b.w + grow * 2.0, b.h + grow * 2.0), r: r + grow, color: Rgba(0, a) });
    }
}

/// The command bar. Its text field goes at `address`.
pub fn command(items: &[Item], chosen: usize, hover: Option<Spot>, width: f64, dark: bool) -> (Box2, Scene) {
    let c = colors(dark, false);
    let solid = |v: u32| Rgba(v, 1.0);
    let w = COMMAND_W.min(width - 40.0);
    let list = items.len() as f64 * ITEM_H;
    let b = bx(16.0, 12.0, w, 56.0 + if items.is_empty() { 0.0 } else { list + 12.0 });
    let mut s = vec![];
    let mut spots = vec![];
    shadow(&mut s, b, 16.0);
    s.push(Shape::Fill { at: b, r: 16.0, color: solid(c.bar) });
    s.push(Shape::Line { at: b, r: 16.0, color: c.line });
    s.push(Shape::Icon { at: bx(b.x + 18.0, b.y + 19.0, 18.0, 18.0), path: icon::SEARCH, solid: false, color: solid(c.dim) });
    if !items.is_empty() {
        s.push(Shape::Fill { at: bx(b.x, b.y + 55.0, w, 1.0), r: 0.0, color: c.line });
    }
    for (i, item) in items.iter().enumerate() {
        let at = bx(b.x + 6.0, b.y + 62.0 + i as f64 * ITEM_H, w - 12.0, ITEM_H);
        let on = i == chosen;
        if on || hover == Some(Spot::Item(i)) {
            s.push(Shape::Fill { at, r: 10.0, color: if on { Rgba(c.accent, 0.18) } else { c.hover } });
        }
        let path = match item.kind {
            ItemKind::Tab => icon::TAB,
            ItemKind::Bookmark => icon::STAR,
            ItemKind::History => icon::CLOCK,
            ItemKind::Command => icon::BOLT,
            ItemKind::Search => icon::SEARCH,
            ItemKind::Sum => icon::SUM,
        };
        s.push(Shape::Icon { at: bx(at.x + 12.0, at.y + 11.0, 16.0, 16.0), path, solid: false, color: solid(if on { c.accent } else { c.dim }) });
        let hint_w = (item.hint.chars().count() as f64 * 7.0).min(w * 0.35);
        s.push(Shape::Text { at: bx(at.x + 40.0, at.y + 10.5, at.w - 64.0 - hint_w, 17.0), text: item.title.clone(), size: 13.0, bold: item.kind == ItemKind::Sum, center: false, color: solid(c.text) });
        s.push(Shape::Right { at: bx(at.x + at.w - 20.0 - hint_w, at.y + 11.5, hint_w + 6.0, 16.0), text: item.hint.clone(), size: 12.0, color: solid(c.dim) });
        spots.push((at, Spot::Item(i)));
    }
    let size = bx(0.0, 0.0, w + 32.0, b.h + 34.0);
    (size, Scene { shapes: s, spots, address: bx(b.x + 46.0, b.y + 17.0, w - 66.0, 24.0), find: bx(0.0, 0.0, 0.0, 0.0) })
}

/// A question with buttons that does not stop you from using the page.
pub fn ask(title: &str, text: &str, buttons: &[&str], hover: Option<Spot>, dark: bool) -> (f64, f64, Scene) {
    let c = colors(dark, false);
    let solid = |v: u32| Rgba(v, 1.0);
    let b = bx(14.0, 10.0, 330.0, 116.0);
    let mut s = vec![];
    let mut spots = vec![];
    shadow(&mut s, b, 14.0);
    s.push(Shape::Fill { at: b, r: 14.0, color: solid(c.bar) });
    s.push(Shape::Line { at: b, r: 14.0, color: c.line });
    s.push(Shape::Text { at: bx(b.x + 16.0, b.y + 14.0, b.w - 32.0, 18.0), text: title.into(), size: 13.5, bold: true, center: false, color: solid(c.text) });
    s.push(Shape::Text { at: bx(b.x + 16.0, b.y + 37.0, b.w - 32.0, 17.0), text: text.into(), size: 12.0, bold: false, center: false, color: solid(c.dim) });
    let mut x = b.x + b.w - 16.0;
    for (i, label) in buttons.iter().enumerate() {
        let w = label.chars().count() as f64 * 7.2 + 26.0;
        x -= w;
        let at = bx(x, b.y + 72.0, w, 28.0);
        x -= 8.0;
        let near = hover == Some(Spot::Answer(i));
        let (back, ink) = if i == 0 { (Rgba(c.accent, if near { 0.85 } else { 1.0 }), c.bar) } else { (if near { c.press } else { c.hover }, c.text) };
        s.push(Shape::Fill { at, r: 8.0, color: back });
        s.push(Shape::Text { at: bx(at.x, at.y + 6.0, at.w, 16.0), text: (*label).into(), size: 12.0, bold: true, center: true, color: solid(ink) });
        spots.push((at, Spot::Answer(i)));
    }
    let none = bx(0.0, 0.0, 0.0, 0.0);
    (b.w + 28.0, b.h + 30.0, Scene { shapes: s, spots, address: none, find: none })
}

/// Peek: the page is dimmed, with a card on it. The web page goes at `address`.
pub fn peek(title: &str, w: f64, h: f64, hover: Option<Spot>, dark: bool) -> Scene {
    let c = colors(dark, false);
    let solid = |v: u32| Rgba(v, 1.0);
    let cw = (w * 0.82).clamp(460.0, 1100.0).min(w - 32.0);
    let card = bx(((w - cw) / 2.0).round(), 20.0, cw.round(), h - 44.0);
    let mut s = vec![Shape::Fill { at: bx(0.0, 0.0, w, h), r: 0.0, color: Rgba(0x060b10, 0.55) }];
    let mut spots = vec![(bx(0.0, 0.0, w, h), Spot::PeekClose), (card, Spot::Empty)];
    shadow(&mut s, card, 14.0);
    s.push(Shape::Fill { at: card, r: 14.0, color: solid(c.bar) });
    s.push(Shape::Text { at: bx(card.x + 18.0, card.y + 13.0, card.w - 190.0, 17.0), text: title.into(), size: 13.0, bold: true, center: false, color: solid(c.text) });
    let close = bx(card.x + card.w - 40.0, card.y + 8.0, 28.0, 28.0);
    let open = bx(close.x - 102.0, card.y + 9.0, 94.0, 26.0);
    let near = |k: Spot| hover == Some(k);
    s.push(Shape::Fill { at: open, r: 8.0, color: if near(Spot::PeekOpen) { c.press } else { c.hover } });
    s.push(Shape::Text { at: bx(open.x, open.y + 5.5, open.w, 16.0), text: "Open as tab".into(), size: 12.0, bold: true, center: true, color: solid(c.accent) });
    if near(Spot::PeekClose) {
        s.push(Shape::Fill { at: close, r: 8.0, color: c.hover });
    }
    s.push(Shape::Icon { at: close.middle(16.0), path: icon::CLOSE, solid: false, color: solid(c.text) });
    spots.push((open, Spot::PeekOpen));
    spots.push((close, Spot::PeekClose));
    let web = bx(card.x + 1.0, card.y + 44.0, card.w - 2.0, card.h - 56.0);
    Scene { shapes: s, spots, address: web, find: bx(0.0, 0.0, 0.0, 0.0) }
}

/// The name of the thumbnail in the list of icons.
pub const THUMB: &str = "thumb";

/// A video that isn't loaded yet: its picture, its title, and how to start it.
pub fn preview(title: &str, place: &str, other: bool, picture: bool, w: f64, h: f64, hover: Option<Spot>, dark: bool) -> Scene {
    let c = colors(dark, false);
    let solid = |v: u32| Rgba(v, 1.0);
    let all = bx(0.0, 0.0, w, h);
    let mut s = vec![Shape::Fill { at: all, r: 0.0, color: solid(c.pill) }];
    let pw = (w * 0.62).min((h - 190.0).max(90.0) * 16.0 / 9.0).clamp(160.0, 860.0).round();
    let ph = (pw * 9.0 / 16.0).round();
    let p = bx(((w - pw) / 2.0).round(), ((h - ph - 104.0) / 2.0).max(14.0).round(), pw, ph);
    shadow(&mut s, p, 4.0);
    s.push(Shape::Fill { at: p, r: 0.0, color: solid(c.strip) });
    if picture {
        s.push(Shape::Site { at: p, site: THUMB.into(), mark: ' ' });
    }
    let near = hover == Some(Spot::Play);
    let b = bx(p.x + pw / 2.0 - 34.0, p.y + ph / 2.0 - 34.0, 68.0, 68.0);
    s.push(Shape::Fill { at: b, r: 34.0, color: Rgba(0x000000, if near { 0.8 } else { 0.62 }) });
    s.push(Shape::Icon { at: b.middle(30.0), path: icon::PLAY, solid: true, color: Rgba(0xffffff, 1.0) });
    let mut line = |dy: f64, tall: f64, text: &str, size: f64, bold: bool, v: u32| {
        s.push(Shape::Text { at: bx(24.0, p.y + ph + dy, w - 48.0, tall), text: text.into(), size, bold, center: true, color: solid(v) });
    };
    line(18.0, 24.0, title, 17.0, true, c.text);
    line(46.0, 18.0, place, 12.5, false, c.dim);
    line(70.0, 20.0, if other { "Press space to play this and pause the other one" } else { "Press space to play" }, 13.5, true, c.accent);
    let none = bx(0.0, 0.0, 0.0, 0.0);
    Scene { shapes: s, spots: vec![(all, Spot::Play)], address: none, find: none }
}

/// The bar between two pages. The side you are using has a coloured edge.
pub fn divider(h: f64, left: bool, hover: Option<Spot>, dark: bool) -> Scene {
    let c = colors(dark, false);
    let b = bx(0.0, 0.0, 7.0, h);
    let mut s = vec![Shape::Fill { at: b, r: 0.0, color: Rgba(c.strip, 1.0) }];
    s.push(Shape::Fill { at: bx(if left { 0.0 } else { 5.0 }, 0.0, 2.0, h), r: 0.0, color: Rgba(c.accent, 1.0) });
    let grip = if hover == Some(Spot::Divider) { c.text } else { c.dim };
    s.push(Shape::Fill { at: bx(2.5, h / 2.0 - 16.0, 2.0, 32.0), r: 1.0, color: Rgba(grip, 0.8) });
    let none = bx(0.0, 0.0, 0.0, 0.0);
    Scene { shapes: s, spots: vec![(b, Spot::Divider)], address: none, find: none }
}

/// A short message over the page. Returns its size too.
pub fn toast(text: &str, dark: bool) -> (f64, f64, Scene) {
    let w = (text.chars().count() as f64 * 7.0 + 40.0).clamp(120.0, 560.0);
    let c = colors(dark, false);
    let (back, ink) = (c.text, c.bar);
    let shapes = vec![
        Shape::Fill { at: bx(3.0, 4.0, w, 36.0), r: 18.0, color: Rgba(0, 0.18) },
        Shape::Fill { at: bx(3.0, 2.0, w, 36.0), r: 18.0, color: Rgba(back, 1.0) },
        Shape::Text { at: bx(13.0, 11.5, w - 20.0, 17.0), text: text.into(), size: 13.0, bold: false, center: true, color: Rgba(ink, 1.0) },
    ];
    let none = bx(0.0, 0.0, 0.0, 0.0);
    (w + 6.0, 42.0, Scene { shapes, spots: vec![], address: none, find: none })
}

/// The topmost spot at a point.
pub fn spot_at(scene: &Scene, x: f64, y: f64) -> Spot {
    scene.spots.iter().rev().find(|(b, _)| b.has(x, y)).map_or(Spot::Empty, |(_, s)| *s)
}

pub fn height(finding: bool) -> f64 {
    TABS_H + BAR_H + if finding { FIND_H } else { 0.0 }
}

/// One step of an icon path, already placed in its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move(f64, f64),
    Line(f64, f64),
    Curve([f64; 6]),
    Close,
}

pub fn steps(path: &str, at: Box2) -> Vec<Step> {
    let k = at.w / 16.0;
    let mut words = path.split_whitespace();
    let mut out = vec![];
    while let Some(cmd) = words.next() {
        let mut n = |i: usize| {
            let v: f64 = words.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            v * k + if i % 2 == 0 { at.x } else { at.y }
        };
        out.push(match cmd {
            "M" => Step::Move(n(0), n(1)),
            "L" => Step::Line(n(0), n(1)),
            "C" => Step::Curve([n(0), n(1), n(2), n(3), n(4), n(5)]),
            _ => Step::Close,
        });
    }
    out
}

/// Text for the pointer resting on something.
pub fn tip(spot: Spot, look: &Look) -> String {
    let t = match spot {
        Spot::Tab(id) => {
            let mut all = look.tabs.iter().flat_map(|t| std::iter::once(t).chain(&t.kids));
            let Some(t) = all.find(|t| t.id == id).filter(|t| t.kids.is_empty()) else { return String::new() };
            let mut s = t.title.clone();
            if t.private {
                s += "\nPrivate";
            }
            if t.asleep {
                s += "\nAsleep, using no memory. Click to wake.";
            }
            return s;
        }
        Spot::CloseTab(id) => match look.tabs.iter().find(|t| t.id == id).filter(|t| !t.kids.is_empty()) {
            Some(t) if t.site.as_deref().is_some_and(|s| s.ends_with("youtube.com")) => "Close one video: watched ones first, then the oldest.\n⌘-click closes the whole stack.",
            Some(_) => "Close tab (⌘W)\n⌘-click closes the whole stack.",
            None => "Close tab (⌘W)",
        },
        Spot::NewTab => "New tab (⌘T)",
        Spot::Back => "Back (⌘[)",
        Spot::Forward => "Forward (⌘])",
        Spot::Reload if look.loading => "Stop",
        Spot::Reload => "Reload (⌘R)",
        Spot::Site if look.insecure => "Not secure: others on the network can read this page",
        Spot::Site if look.shield => "Ads and trackers blocked. Click for site options",
        Spot::Site => "Ads allowed here. Click for site options",
        Spot::Star if look.starred => "Remove bookmark (⌘D)",
        Spot::Star => "Bookmark (⌘D)",
        Spot::Reader => "Reader mode (⇧⌘R)",
        Spot::Speed => "Video speed. Click to change",
        Spot::Player if look.player == Some(true) => "Player only. Click for full YouTube (⇧⌘Y)",
        Spot::Player => "Full YouTube. Click for the player only (⇧⌘Y)",
        Spot::Downloads if look.downloads.is_some_and(|p| p < 1.0) => "Downloading. Click to see how far it is (⌥⌘L)",
        Spot::Downloads => "Your download is here (⌥⌘L)",
        Spot::Moon if look.dark_sites => "Dark websites are on (⇧⌘D)",
        Spot::Moon => "Make all websites dark (⇧⌘D)",
        Spot::Memory => "Memory used by Peak and its open pages.\nClick to put other tabs to sleep.",
        Spot::Settings => "Settings (⌘,)",
        Spot::FindPrev => "Previous (⇧⌘G)",
        Spot::FindNext => "Next (⌘G)",
        Spot::FindClose | Spot::PeekClose => "Close (Esc)",
        Spot::Key => "Fill in your saved password",
        Spot::PeekOpen => "Open as a tab",
        Spot::Answer(_) | Spot::Item(_) | Spot::Divider | Spot::Play | Spot::Reveal => "",
        Spot::Address | Spot::Empty => "",
    };
    crate::core::words(t)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn svg(scene: &Scene, w: f64, h: f64) -> String {
        let hex = |c: &Rgba| format!("#{:06x}\" {{}}-opacity=\"{}", c.0, c.1);
        let fill = |c: &Rgba| format!("fill=\"{}\"", hex(c).replace("{}", "fill"));
        let stroke = |c: &Rgba| format!("fill=\"none\" stroke=\"{}\"", hex(c).replace("{}", "stroke"));
        let esc = crate::core::escape;
        let mut o = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" font-family=\"Inter,sans-serif\">");
        for (i, s) in scene.shapes.iter().enumerate() {
            o += &match s {
                Shape::Fill { at: b, r, color } => format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" {}/>", b.x, b.y, b.w.max(0.0), b.h, theme::now().round(*r), fill(color)),
                Shape::Line { at: b, r, color } => format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" {}/>", b.x + 0.5, b.y + 0.5, b.w - 1.0, b.h - 1.0, (theme::now().round(*r) - 0.5).max(0.0), stroke(color)),
                Shape::Text { at: b, text, size, bold, center, color } => format!(
                    "<clipPath id=\"c{i}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath><text clip-path=\"url(#c{i})\" x=\"{}\" y=\"{}\" font-size=\"{size}\" {} {} {}>{}</text>",
                    b.x, b.y - 2.0, b.w.max(0.0), b.h + 4.0, if *center { b.x + b.w / 2.0 } else { b.x }, b.y + size, if *center { "text-anchor=\"middle\"" } else { "" },
                    if *bold { "font-weight=\"600\"" } else { "" }, fill(color), esc(text)),
                Shape::Right { at: b, text, size, color } => format!("<text x=\"{}\" y=\"{}\" font-size=\"{size}\" text-anchor=\"end\" {}>{}</text>", b.x + b.w, b.y + size, fill(color), esc(text)),
                Shape::Icon { at, path, solid, color } => {
                    let d: String = steps(path, *at).iter().map(|p| match p {
                        Step::Move(x, y) => format!("M{x} {y}"),
                        Step::Line(x, y) => format!("L{x} {y}"),
                        Step::Curve(c) => format!("C{} {} {} {} {} {}", c[0], c[1], c[2], c[3], c[4], c[5]),
                        Step::Close => "Z".into(),
                    }).collect();
                    let paint = if *solid { fill(color) } else { stroke(color) };
                    format!("<path d=\"{d}\" {paint} stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>")
                }
                Shape::Site { at: b, site, mark } => format!("<rect x=\"{}\" y=\"{}\" width=\"16\" height=\"16\" rx=\"4\" fill=\"#{:06x}\"/><text x=\"{}\" y=\"{}\" font-size=\"10\" font-weight=\"700\" text-anchor=\"middle\" fill=\"#fff\">{mark}</text>", b.x, b.y, site_color(site), b.x + 8.0, b.y + 11.6),
            };
        }
        o + "</svg>"
    }

    /// The toolbar for the website.
    pub fn site_bar(dark: bool) -> String {
        let mut k = sample(1180.0, dark);
        k.tabs[2].active = false;
        k.tabs[2].title = "Lecture notes, week 7".into();
        k.tabs[2].site = Some("github.com".into());
        k.tabs[3].title = "A long talk about telescopes".into();
        k.tabs[4].active = true;
        (k.is_site, k.speed, k.player, k.dark_sites, k.can_back) = (false, None, None, false, false);
        k.memory = "187 MB".into();
        svg(&scene(&k), 1180.0, TABS_H + BAR_H)
    }

    pub fn sample(width: f64, dark: bool) -> Look {
        let t = |id: u64, title: &str, site: Option<&str>| TabLook {
            id, title: title.into(), site: site.map(Into::into), active: false, asleep: false, pinned: false, private: false, sound: false, muted: false, queued: None, kids: vec![],
        };
        Look {
            width, dark, player: Some(true), focused: true, can_back: true, is_site: true, shield: true, dark_sites: dark, memory: "214 MB".into(), speed: Some("1.5×".into()),
            tabs: vec![
                TabLook { pinned: true, ..t(1, "Mail", Some("mail.google.com")) },
                TabLook { asleep: true, ..t(2, "arXiv.org e-Print archive", Some("arxiv.org")) },
                TabLook { active: true, ..t(3, "Griffiths Electrodynamics, Chapter 7 lecture notes", Some("bits-pilani.ac.in")) },
                TabLook { sound: true, ..t(4, "lofi hip hop radio, beats to study to", Some("youtube.com")) },
                t(5, "New Tab", None),
            ],
            ..Default::default()
        }
    }

    #[test]
    fn nothing_overlaps_or_leaves_the_window() {
        for width in [640.0, 900.0, 1440.0] {
            for n in [1usize, 5, 30] {
                let mut l = sample(width, true);
                l.finding = true;
                while l.tabs.len() < n {
                    l.tabs.push(TabLook { id: 100 + l.tabs.len() as u64, title: "x".into(), site: None, active: false, asleep: false, pinned: false, private: false, sound: true, muted: false, queued: None, kids: vec![] });
                }
                l.tabs.truncate(n);
                let sc = scene(&l);
                let bar: Vec<_> = sc.spots.iter().filter(|(b, s)| b.y >= TABS_H && *s != Spot::Address).collect();
                for (i, (a, x)) in bar.iter().enumerate() {
                    assert!(a.x >= 0.0 && a.x + a.w <= width, "{x:?} at {width}");
                    for (b, y) in &bar[i + 1..] {
                        assert!(a.x + a.w <= b.x + 0.01 || b.x + b.w <= a.x + 0.01 || a.y + a.h <= b.y || b.y + b.h <= a.y, "{x:?} {y:?} at {width}");
                    }
                }
                assert!(sc.address.w > 120.0, "address {} at {width}", sc.address.w);
            }
        }
    }

    #[test]
    fn stacks_fit() {
        for (width, n) in [(640.0, 1usize), (640.0, 12), (1440.0, 30)] {
            let mut l = sample(width, true);
            let kids = (0..n as u64).map(|i| TabLook { id: 50 + i, title: "x".into(), site: None, active: i == 0, asleep: false, pinned: false, private: false, sound: false, muted: false, queued: None, kids: vec![] });
            l.tabs[4].kids = kids.collect();
            let (at, s) = stack(&l, 5).unwrap();
            assert!(at.x >= 0.0 && at.x + at.w <= width, "{at:?}");
            for (b, _) in &s.spots {
                assert!(b.x >= 0.0 && b.x + b.w <= at.w && b.y + b.h <= at.h);
            }
            // The newest tab is always reachable.
            assert!(s.spots.iter().any(|(_, k)| *k == Spot::Tab(49 + n as u64)));
        }
        assert!(stack(&sample(900.0, true), 1).is_none());
    }

    #[test]
    fn clicks_land() {
        let l = sample(1200.0, true);
        let s = scene(&l);
        assert_eq!(spot_at(&s, 90.0, 20.0), Spot::Tab(1));
        assert_eq!(spot_at(&s, 20.0, 20.0), Spot::Empty); // window buttons
        assert_eq!(spot_at(&s, 20.0, 60.0), Spot::Back);
        assert_eq!(spot_at(&s, 50.0, 60.0), Spot::Empty); // forward is off
        let (b, _) = s.spots.iter().find(|(_, k)| *k == Spot::CloseTab(3)).unwrap();
        assert_eq!(spot_at(&s, b.x + 5.0, b.y + 5.0), Spot::CloseTab(3));
        assert_eq!(tab_index_at(&l, 90.0), 0);
        assert_eq!(tab_index_at(&l, 5000.0), 4);
        for (_, k) in &s.spots {
            let _ = tip(*k, &l);
        }
    }

    #[test]
    fn preview() {
        let Ok(dir) = std::env::var("PEAK_PREVIEW") else { return };
        let mut all: Vec<(&str, Look)> = vec![("dark", sample(1180.0, true)), ("light", sample(1180.0, false))];
        let mut a = sample(1180.0, true);
        a.hover = Some(Spot::Tab(4));
        a.editing = true;
        a.loading = true;
        a.progress = 0.6;
        a.finding = true;
        a.find_note = "Not found".into();
        a.js_off = true;
        all.push(("busy", a));
        for (n, dark) in [("stack", true), ("stackl", false)] {
            let mut k = sample(1180.0, dark);
            let kid = |id, title: &str, site: &str| TabLook { id, title: title.into(), site: Some(site.into()), active: false, asleep: false, pinned: false, private: false, sound: false, muted: false, queued: None, kids: vec![] };
            k.tabs[2].active = false;
            k.tabs[3].title = "YouTube".into();
            k.tabs[3].kids = vec![
                TabLook { asleep: true, ..kid(21, "Maxwell's equations, visually explained", "youtube.com") },
                TabLook { sound: true, active: true, ..kid(22, "lofi hip hop radio, beats to relax/study to", "youtube.com") },
                TabLook { asleep: true, queued: Some(1), ..kid(23, "Magnetic vector potential in 10 minutes", "youtube.com") },
                TabLook { asleep: true, queued: Some(2), ..kid(25, "Radiation from an oscillating dipole", "youtube.com") },
                kid(24, "ArduPilot documentation", "ardupilot.org"),
            ];
            k.open_stack = Some(4);
            k.hover = Some(Spot::Tab(23));
            let (at, st) = stack(&k, 4).unwrap();
            let base = svg(&scene(&k), k.width, 260.0);
            let over = svg(&st, at.w, at.h).replace("<svg ", &format!("<svg x=\"{}\" y=\"{}\" ", at.x, at.y)).replace("\"c", "\"k").replace("url(#c", "url(#k");
            std::fs::write(format!("{dir}/{n}.svg"), base.replace("</svg>", "") + &over + "</svg>").unwrap();
        }
        for t in theme::ALL {
            for dark in [true, false] {
                theme::set(t);
                let mut k = sample(1180.0, t.is_dark(dark));
                k.loading = true;
                k.progress = 0.55;
                k.hover = Some(Spot::Tab(4));
                let out = svg(&scene(&k), 1180.0, 84.0).replace("id=\"c", &format!("id=\"{}{dark}c", t.key())).replace("url(#c", &format!("url(#{}{dark}c", t.key()));
                std::fs::write(format!("{dir}/t-{}-{dark}.svg", t.key()), out).unwrap();
            }
        }
        theme::set(Theme::Standard);
        for (n, dark, w, h) in [("prev1", true, 1180.0, 640.0), ("prev2", false, 700.0, 420.0)] {
            std::fs::write(format!("{dir}/{n}.svg"), svg(&super::preview("Maxwell's equations, visually explained", "2 of 5 in this stack", dark, false, w, h, None, dark), w, h)).unwrap();
        }
        for (n, dark) in [("over", true), ("overl", false)] {
            let item = |kind, title: &str, hint: &str| Item { kind, title: title.into(), hint: hint.into() };
            let items = [item(ItemKind::Sum, "13.8734350469", "Copy"), item(ItemKind::Tab, "lofi hip hop radio, beats to relax/study to", "Tab"), item(ItemKind::Bookmark, "arXiv.org e-Print archive", "arxiv.org"),
                item(ItemKind::Command, "Split View", "⌥⌘\\"), item(ItemKind::History, "Poynting vector", "en.wikipedia.org"), item(ItemKind::Search, "Search Google for “lo”", "")];
            let (at, cs) = command(&items, 1, Some(Spot::Item(3)), 1180.0, dark);
            let (aw, ah, ask) = ask("Save this password?", "sam for arxiv.org", &["Save", "Not now", "Never"], Some(Spot::Answer(1)), dark);
            let pk = peek("Poynting vector - Wikipedia", 1180.0, 420.0, None, dark);
            let mut k = sample(1180.0, dark);
            k.key = true;
            let put = |s: &Scene, x: f64, y: f64, w: f64, h: f64, n: &str| svg(s, w, h).replace("<svg ", &format!("<svg x=\"{x}\" y=\"{y}\" ")).replace("id=\"c", &format!("id=\"{n}c")).replace("url(#c", &format!("url(#{n}c"));
            let web = pk.address;
            let out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1180\" height=\"860\" font-family=\"Inter,sans-serif\">{}{}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fff\"/>{}{}{}</svg>",
                put(&scene(&k), 0.0, 0.0, 1180.0, 84.0, "a"), put(&pk, 0.0, 440.0, 1180.0, 420.0, "b"), web.x, web.y + 440.0, web.w, web.h, put(&cs, 20.0, 92.0, at.w, at.h, "d"), put(&ask, 780.0, 92.0, aw, ah, "e"), put(&divider(200.0, true, None, dark), 740.0, 230.0, 7.0, 200.0, "f"));
            std::fs::write(format!("{dir}/{n}.svg"), out).unwrap();
        }
        let mut p = sample(1180.0, true);
        p.private = true;
        p.tabs[2].private = true;
        p.insecure = true;
        p.starred = true;
        p.js_off = true;
        p.speed = None;
        p.hover = Some(Spot::Star);
        all.push(("private", p));
        let mut m = sample(700.0, false);
        for i in 10..20 {
            m.tabs.push(TabLook { id: i, title: "Tab".into(), site: Some(format!("{i}site.com")), active: false, asleep: i % 2 == 0, pinned: false, private: false, sound: false, muted: false, queued: None, kids: vec![] });
        }
        all.push(("many", m));
        for (n, l) in all {
            std::fs::write(format!("{dir}/{n}.svg"), svg(&scene(&l), l.width, height(l.finding))).unwrap();
        }
    }
}
