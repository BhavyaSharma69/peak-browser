//! The themes: colours, fonts, corners, how things move, and what they say.
//! Nothing here depends on macOS.

use crate::look::{Colors, Rgba};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Theme {
    #[default]
    Standard,
    Basic,
    Antique,
    Brainfuck,
    Chill,
    Cool,
    Blueprint,
    Cockpit,
    Blackboard,
}
use Theme::*;

/// In the order they are listed in Settings.
pub const ALL: [Theme; 9] = [Basic, Standard, Antique, Brainfuck, Chill, Cool, Blueprint, Cockpit, Blackboard];

const PURPLE: u32 = 0x9a6cf0;

thread_local! {
    static NOW: Cell<Theme> = const { Cell::new(Standard) };
    /// The theme being left, and how far the change is from 0 to 1.
    static CHANGE: Cell<Option<(Theme, bool, f64)>> = const { Cell::new(None) };
    static STILL: Cell<bool> = const { Cell::new(false) };
}

pub fn now() -> Theme {
    NOW.with(Cell::get)
}
pub fn set(t: Theme) {
    NOW.with(|n| n.set(t));
}
pub fn set_change(c: Option<(Theme, bool, f64)>) {
    CHANGE.with(|n| n.set(c));
}
/// No animations, in the app and on its own pages.
/// The birds on a new tab.
pub fn birds() -> &'static str {
    match now() {
        Standard => "chough",
        Basic => "pigeon",
        Antique => "swallow",
        Brainfuck => "ascii",
        Chill => "gull",
        Cool => "parrot",
        Blueprint => "crane",
        Cockpit => "goose",
        Blackboard => "chalk",
    }
}

/// The coat of the cat.
pub fn coat() -> &'static str {
    match now() {
        Standard => "grey",
        Basic => "black",
        Antique => "ginger",
        Brainfuck => "hacker",
        Chill => "lilac",
        Cool => "calico",
        Blueprint => "blue",
        Cockpit => "cream",
        Blackboard => "chalk",
    }
}

pub fn still() -> bool {
    STILL.with(Cell::get) || now() == Basic
}
pub fn set_still(on: bool) {
    STILL.with(|n| n.set(on));
}

/// The theme for this hour. `night` is used from 7 pm to 6 am, if there is one.
pub fn pick(day: u8, night: Option<u8>, hour: u32) -> Theme {
    let n = if (6..19).contains(&hour) { day } else { night.unwrap_or(day) };
    Theme::from(n)
}

impl From<u8> for Theme {
    fn from(n: u8) -> Theme {
        ALL.into_iter().find(|t| *t as u8 == n).unwrap_or(Standard)
    }
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Standard => "Standard",
            Basic => "Basic",
            Antique => "Antique",
            Brainfuck => "Brainfuck",
            Chill => "Chill",
            Cool => "Cool",
            Blueprint => "Blueprint",
            Cockpit => "Cockpit",
            Blackboard => "Blackboard",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Standard => "Mountains that follow the time of day",
            Basic => "Flat, grey and perfectly still",
            Antique => "Paper, ink and a brass orrery",
            Brainfuck => "A terminal. It runs the language too",
            Chill => "A slow sunset by the sea",
            Cool => "Loud, with this year's memes",
            Blueprint => "Peak, drawn up by an engineer",
            Cockpit => "Gauges for memory and battery",
            Blackboard => "Chalk, and an equation each day",
        }
    }
    /// The name used in the style sheet.
    pub fn key(self) -> String {
        self.name().to_lowercase()
    }
    /// Some themes only make sense dark.
    pub fn is_dark(self, asked: bool) -> bool {
        asked || matches!(self, Brainfuck | Blueprint | Cockpit | Blackboard)
    }
    /// Regular and bold fonts that come with macOS. None is the system font.
    pub fn fonts(self) -> Option<(&'static str, &'static str)> {
        match self {
            Standard | Basic => None,
            Antique => Some(("Baskerville", "Baskerville-SemiBold")),
            Brainfuck => Some(("Menlo-Regular", "Menlo-Bold")),
            Chill => Some(("AvenirNext-Medium", "AvenirNext-DemiBold")),
            Cool => Some(("Futura-Medium", "Futura-Bold")),
            Blueprint => Some(("Menlo-Regular", "Menlo-Bold")),
            Cockpit => Some(("AvenirNextCondensed-Medium", "AvenirNextCondensed-DemiBold")),
            Blackboard => Some(("ChalkboardSE-Regular", "ChalkboardSE-Bold")),
        }
    }
    /// Some fonts look bigger or wider than others at the same size.
    pub fn size(self, size: f64) -> f64 {
        size * match self {
            Antique => 1.1,
            Brainfuck | Blueprint => 0.92,
            Cool => 0.96,
            Cockpit => 1.1,
            _ => 1.0,
        }
    }
    pub fn round(self, r: f64) -> f64 {
        r * match self {
            Standard => 1.0,
            Basic => 0.6,
            Antique => 0.3,
            Brainfuck | Blueprint => 0.0,
            Chill => 1.5,
            Cool => 0.45,
            Cockpit => 0.35,
            Blackboard => 0.7,
        }
    }
    /// How long things take to move, compared with Standard.
    fn pace(self) -> f64 {
        match self {
            Chill => 1.7,
            Antique => 1.35,
            Brainfuck | Cockpit => 0.85,
            _ => 1.0,
        }
    }
    /// From 0 to 1, in the theme's own way.
    fn ease(self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            // A terminal has no in-between positions.
            Brainfuck => (t * 5.0).floor() / 5.0,
            // Goes a little too far and comes back.
            Cool => {
                let u = t - 1.0;
                1.0 + 2.7 * u * u * u + 1.7 * u * u
            }
            Chill => t * t * (3.0 - 2.0 * t),
            _ => 1.0 - (1.0 - t).powi(3),
        }
    }

    pub fn colors(self, dark: bool, private: bool) -> Colors {
        let c = match (self, dark) {
            (Standard, true) => Colors {
                strip: 0x0f151c, bar: 0x1b242e, pill: 0x111921, text: 0xe6ecf2, dim: 0x8796a6, accent: 0x86bdf0,
                warn: 0xf0a56b, line: Rgba(0xffffff, 0.07), hover: Rgba(0xffffff, 0.08), press: Rgba(0xffffff, 0.14),
            },
            (Standard, false) => Colors {
                strip: 0xd9e2ea, bar: 0xf8fafc, pill: 0xe9eff4, text: 0x17222d, dim: 0x5c6b7a, accent: 0x2468a8,
                warn: 0xb4530f, line: Rgba(0x17222d, 0.10), hover: Rgba(0x17222d, 0.07), press: Rgba(0x17222d, 0.13),
            },
            (Basic, true) => Colors {
                strip: 0x171718, bar: 0x242425, pill: 0x1a1a1b, text: 0xececed, dim: 0x98989d, accent: 0xc4c4ca,
                warn: 0xe8a66a, line: Rgba(0xffffff, 0.08), hover: Rgba(0xffffff, 0.08), press: Rgba(0xffffff, 0.14),
            },
            (Basic, false) => Colors {
                strip: 0xe2e2e4, bar: 0xf8f8f9, pill: 0xebebed, text: 0x1d1d1f, dim: 0x66666b, accent: 0x4a4a50,
                warn: 0xa8500c, line: Rgba(0x000000, 0.10), hover: Rgba(0x000000, 0.06), press: Rgba(0x000000, 0.11),
            },
            (Antique, true) => Colors {
                strip: 0x1c120b, bar: 0x2f2015, pill: 0x22160e, text: 0xecdcb8, dim: 0xb09876, accent: 0xd8a650,
                warn: 0xe58a5c, line: Rgba(0xd8a650, 0.22), hover: Rgba(0xecdcb8, 0.08), press: Rgba(0xecdcb8, 0.15),
            },
            (Antique, false) => Colors {
                strip: 0xd6c39a, bar: 0xf3e9d0, pill: 0xe8dab8, text: 0x35261a, dim: 0x644f32, accent: 0x8c2f22,
                warn: 0xa04a10, line: Rgba(0x35261a, 0.24), hover: Rgba(0x35261a, 0.08), press: Rgba(0x35261a, 0.15),
            },
            (Brainfuck, _) => Colors {
                strip: 0x000000, bar: 0x06100a, pill: 0x000000, text: 0xb4ffc8, dim: 0x3fae62, accent: 0x39ff7a,
                warn: 0xffd24a, line: Rgba(0x39ff7a, 0.28), hover: Rgba(0x39ff7a, 0.12), press: Rgba(0x39ff7a, 0.24),
            },
            (Chill, true) => Colors {
                strip: 0x1d1830, bar: 0x2c2546, pill: 0x211b38, text: 0xf1e8f6, dim: 0xa99bc2, accent: 0xffab91,
                warn: 0xffc76b, line: Rgba(0xffffff, 0.07), hover: Rgba(0xffffff, 0.08), press: Rgba(0xffffff, 0.14),
            },
            (Chill, false) => Colors {
                strip: 0xecd3d6, bar: 0xfff6f2, pill: 0xf7e5e2, text: 0x463149, dim: 0x6e5570, accent: 0xa83e60,
                warn: 0xb05a10, line: Rgba(0x463149, 0.10), hover: Rgba(0x463149, 0.07), press: Rgba(0x463149, 0.13),
            },
            (Cool, true) => Colors {
                strip: 0x4b18d6, bar: 0x15101f, pill: 0x281f3e, text: 0xffffff, dim: 0xcdc3ea, accent: 0xffe14d,
                warn: 0xff9f5a, line: Rgba(0xffffff, 0.22), hover: Rgba(0xffffff, 0.14), press: Rgba(0xffffff, 0.26),
            },
            (Cool, false) => Colors {
                strip: 0xffd60a, bar: 0xffffff, pill: 0xfff3b0, text: 0x111111, dim: 0x574f35, accent: 0xd6006c,
                warn: 0xb33c00, line: Rgba(0x111111, 0.85), hover: Rgba(0x111111, 0.10), press: Rgba(0x111111, 0.2),
            },
            (Blueprint, _) => Colors {
                strip: 0x0a2858, bar: 0x103c80, pill: 0x0b2f69, text: 0xeef5ff, dim: 0xabc6ee, accent: 0x8fdcff,
                warn: 0xffc46b, line: Rgba(0xffffff, 0.32), hover: Rgba(0xffffff, 0.11), press: Rgba(0xffffff, 0.2),
            },
            (Cockpit, _) => Colors {
                strip: 0x0b0c0d, bar: 0x1a1c1e, pill: 0x08090a, text: 0xf3e9d5, dim: 0xa2977f, accent: 0xffb01f,
                warn: 0xff6b4a, line: Rgba(0xffb01f, 0.2), hover: Rgba(0xffb01f, 0.11), press: Rgba(0xffb01f, 0.2),
            },
            (Blackboard, _) => Colors {
                strip: 0x503521, bar: 0x21453a, pill: 0x18362d, text: 0xf5f4ea, dim: 0xc0cec3, accent: 0xffe48f,
                warn: 0xffb59a, line: Rgba(0xffffff, 0.2), hover: Rgba(0xffffff, 0.1), press: Rgba(0xffffff, 0.17),
            },
        };
        let c = if !private {
            c
        } else if self == Standard && !dark {
            Colors { bar: 0xefe9fa, pill: 0xe0d6f3, text: 0x241a3b, dim: 0x6a5d86, accent: 0x6b41c4, ..c }
        } else if self == Standard {
            Colors { bar: 0x2a2140, pill: 0x1d162f, text: 0xece8f6, dim: 0x9d92b8, accent: 0xc0a5f5, ..c }
        } else {
            // Purple means private in every theme.
            Colors {
                bar: mix(c.bar, PURPLE, 0.2),
                pill: mix(c.pill, PURPLE, 0.2),
                dim: mix(c.dim, c.text, 0.35),
                accent: if dark { 0xcdb4ff } else { 0x6a35c9 },
                ..c
            }
        };
        match CHANGE.with(Cell::get).filter(|_| self == now()) {
            Some((old, old_dark, t)) if old != self => {
                let o = old.colors(old.is_dark(old_dark), private);
                let mixed = |a: Rgba, b: Rgba| Rgba(mix(a.0, b.0, t), a.1 + (b.1 - a.1) * t);
                Colors {
                    strip: mix(o.strip, c.strip, t), bar: mix(o.bar, c.bar, t), pill: mix(o.pill, c.pill, t),
                    text: mix(o.text, c.text, t), dim: mix(o.dim, c.dim, t), accent: mix(o.accent, c.accent, t),
                    warn: mix(o.warn, c.warn, t), line: mixed(o.line, c.line), hover: mixed(o.hover, c.hover),
                    press: mixed(o.press, c.press),
                }
            }
            _ => c,
        }
    }

    /// What a page that didn't open says.
    pub fn lost(self) -> (&'static str, &'static str) {
        match self {
            Standard => ("This page didn't open", "It may be the site, or your Wi-Fi."),
            Basic => ("This page didn't open", ""),
            Antique => ("This page is lost to history", "The messenger returned with an empty satchel."),
            Brainfuck => ("Segmentation fault (page dumped)", "It works on my machine."),
            Chill => ("No page here, and that's okay", "Breathe in. Check the Wi-Fi. Breathe out."),
            Cool => ("Relax, pal. It's just an error page", "Cortisol spike avoided."),
            Blueprint => ("Part not found", "See revision B, which also does not exist."),
            Cockpit => ("Loss of signal", "Aviate, navigate, communicate. Then press reload."),
            Blackboard => ("No solution exists for this page", "The proof is left as an exercise for your router."),
        }
    }
    pub fn empty(self) -> &'static str {
        match self {
            Antique => "These pages are yet unwritten.",
            Brainfuck => "cat: nothing to show",
            Chill => "Nothing here yet. Enjoy the quiet.",
            Cool => "Nothing here. Kinda chic, actually.",
            Blueprint => "Sheet left blank on purpose.",
            Cockpit => "No traffic.",
            Blackboard => "The board has just been wiped.",
            _ => "Nothing here yet.",
        }
    }
}

pub fn mix(a: u32, b: u32, t: f64) -> u32 {
    let part = |shift: u32| {
        let (x, y) = (((a >> shift) & 255) as f64, ((b >> shift) & 255) as f64);
        ((x + (y - x) * t.clamp(0.0, 1.0)).round() as u32) << shift
    };
    part(16) | part(8) | part(0)
}

// ---------------------------------------------------------------- motion

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Move {
    /// The highlight sliding to another tab.
    Front,
    /// A new tab getting its width.
    Tab(u64),
    Hover,
    Stairs,
    Peek,
    Command,
    Ask,
    Toast,
    Theme,
    /// A page coming in from the side after a swipe.
    Page,
    /// The loading screen going away.
    Uncover,
}

impl Move {
    fn secs(self) -> f64 {
        match self {
            Move::Hover => 0.13,
            Move::Front => 0.26,
            Move::Tab(_) => 0.24,
            Move::Stairs => 0.42,
            Move::Peek | Move::Page | Move::Uncover => 0.3,
            Move::Command | Move::Ask | Move::Toast => 0.26,
            Move::Theme => 0.5,
        }
    }
}

/// Everything that is moving right now. Empty almost all of the time, and then
/// it costs nothing.
#[derive(Default)]
pub struct Motion {
    started: RefCell<HashMap<Move, f64>>,
}

impl Motion {
    pub fn start(&self, m: Move, now: f64) {
        if !still() {
            self.started.borrow_mut().insert(m, now);
        }
    }
    /// 0 when it has just started, 1 when it is over.
    pub fn at(&self, m: Move, time: f64) -> f64 {
        let list = self.started.borrow();
        match list.get(&m) {
            Some(t0) if !still() => now().ease((time - t0) / (m.secs() * now().pace())),
            _ => 1.0,
        }
    }
    /// Forgets what is finished. True while something still moves.
    pub fn busy(&self, time: f64) -> bool {
        let mut list = self.started.borrow_mut();
        if still() {
            list.clear();
        }
        list.retain(|m, t0| time - *t0 < m.secs() * now().pace());
        !list.is_empty()
    }
}

/// The n-th of several things that start one after another.
pub fn stagger(t: f64, n: usize, count: usize) -> f64 {
    let late = 0.55 * n as f64 / count.max(1) as f64;
    ((t - late) / 0.45).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------- the language

/// Runs a Brainfuck program and returns what it prints. Stops after a while,
/// because such programs may run forever. None if this isn't one.
pub fn run(program: &str) -> Option<String> {
    let p: Vec<u8> = program.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if p.len() < 4 || !p.contains(&b'.') || !p.contains(&b'+') || !p.iter().all(|b| b"+-<>[].,".contains(b)) {
        return None;
    }
    let mut jump = vec![0; p.len()];
    let mut open = vec![];
    for (i, b) in p.iter().enumerate() {
        if *b == b'[' {
            open.push(i);
        } else if *b == b']' {
            let j = open.pop()?;
            (jump[i], jump[j]) = (j, i);
        }
    }
    if !open.is_empty() {
        return None;
    }
    let (mut tape, mut at, mut i, mut out) = (vec![0u8; 30_000], 0usize, 0usize, vec![]);
    for _ in 0..2_000_000 {
        match p.get(i) {
            None => break,
            Some(b'+') => tape[at] = tape[at].wrapping_add(1),
            Some(b'-') => tape[at] = tape[at].wrapping_sub(1),
            Some(b'>') => at = (at + 1) % tape.len(),
            Some(b'<') => at = at.checked_sub(1).unwrap_or(tape.len() - 1),
            Some(b'.') if out.len() < 200 => out.push(tape[at]),
            Some(b',') => tape[at] = 0,
            Some(b'[') if tape[at] == 0 => i = jump[i],
            Some(b']') if tape[at] != 0 => i = jump[i],
            _ => {}
        }
        i += 1;
    }
    let text = String::from_utf8_lossy(&out).chars().filter(|c| !c.is_control()).collect::<String>();
    (!text.trim().is_empty()).then_some(text)
}

/// Prints PEAK.
pub const PEAK: &str = "++++++++[>++++++++++<-]>.-----------.----.++++++++++.";

/// What the Cool theme says. You can change these in a file.
pub const JOKES: &str = "\
RAM-maxxing in progress
This tab is larping as important
Low cortisol browsing only
POV: you opened a new tab and forgot why
Three tabs? Kinda chic
That page load time? That's AI
Forty-seven tabs open. About to lose my tempura
Relax, pal. It's just a browser
Gem alert: you closed a tab
She had no idea the cookie banner was gonna play in her face
The penguin has left your tab bar and is walking to the mountain
Fairs. You do deserve one more video
Tabs asleep, cortisol low
Touch grass. It loads instantly
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language() {
        assert_eq!(run(PEAK).as_deref(), Some("PEAK"));
        assert_eq!(run("++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.").as_deref(), Some("Hello World!"));
        for no in ["", "...", "1+2.", "[+.", "+]..", "hello.", "+[]."] {
            assert_eq!(run(no), None, "{no}");
        }
    }

    #[test]
    fn picking() {
        assert_eq!(pick(2, Some(3), 12), Antique);
        assert_eq!(pick(2, Some(3), 23), Brainfuck);
        assert_eq!(pick(2, None, 2), Antique);
        assert_eq!(pick(99, None, 2), Standard);
        for t in ALL {
            assert_eq!(Theme::from(t as u8), t);
        }
    }

    #[test]
    fn readable() {
        let light = |c: u32| {
            let p = |s: u32| {
                let v = ((c >> s) & 255) as f64 / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * p(16) + 0.7152 * p(8) + 0.0722 * p(0)
        };
        let contrast = |a: u32, b: u32| {
            let (x, y) = (light(a), light(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        for t in ALL {
            for (dark, private) in [(false, false), (true, false), (false, true), (true, true)] {
                let dark = t.is_dark(dark);
                let c = t.colors(dark, private);
                for (what, a, b, least) in [
                    ("text", c.text, c.bar, 7.0), ("address", c.text, c.pill, 7.0), ("dim", c.dim, c.bar, 4.5),
                    ("tab", c.dim, c.strip, 4.0), ("accent", c.accent, c.bar, 4.5), ("warning", c.warn, c.bar, 3.5),
                ] {
                    assert!(contrast(a, b) >= least, "{t:?} dark {dark} private {private}: {what} {:.1}", contrast(a, b));
                }
            }
        }
    }

    #[test]
    fn moving() {
        set(Standard);
        let m = Motion::default();
        m.start(Move::Front, 10.0);
        assert!(m.at(Move::Front, 10.0) == 0.0 && m.at(Move::Front, 10.1) > 0.3 && m.busy(10.1));
        assert!(m.at(Move::Front, 11.0) == 1.0 && !m.busy(11.0) && m.at(Move::Front, 10.0) == 1.0);
        for t in ALL {
            set(t);
            assert_eq!((t.ease(0.0).abs() < 1e-9, (t.ease(1.0) - 1.0).abs() < 1e-9), (true, true), "{t:?}");
        }
        set(Basic);
        m.start(Move::Front, 10.0);
        assert!(m.at(Move::Front, 10.0) == 1.0 && !m.busy(10.0));
        assert!(stagger(0.0, 0, 3) == 0.0 && stagger(1.0, 2, 3) == 1.0);
    }
}
