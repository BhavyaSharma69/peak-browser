//! The loading screen: a small drawing that moves while a page loads, so there
//! is no white flash. The drawings are Peak's own and use the theme's colours.
//! They hint at what a site is for, and don't copy anyone's logo.

use crate::core;
use crate::look::{bx, colors, Box2, Colors, Rgba, Scene, Shape, Spot};
use std::f64::consts::{PI, TAU};

/// Size of the drawing, with the progress bar at the bottom.
pub const W: f64 = 260.0;
pub const H: f64 = 170.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motif {
    Film,
    Countdown,
    Search,
    Mail,
    Squares,
    Book,
    Feed,
    Threads,
    Photos,
    Chat,
    Think,
    Parcels,
    Music,
    Plot,
    Network,
    Map,
    Code,
    Climb,
}
use Motif::*;

/// Site, name, drawing and highlight colour. 0 is the theme's own colour.
const SITES: [(&str, &str, Motif, u32); 62] = [
    ("youtube.com", "YouTube", Film, 0xf0413c),
    ("youtube-nocookie.com", "YouTube", Film, 0xf0413c),
    ("music.youtube.com", "YouTube Music", Music, 0xf0413c),
    ("maps.google.com", "Google Maps", Map, 0x35a05a),
    ("mail.google.com", "Gmail", Mail, 0xe0584a),
    ("drive.google.com", "Google Drive", Book, 0x3f83e8),
    ("docs.google.com", "Google Docs", Book, 0x3f83e8),
    ("scholar.google.com", "Google Scholar", Plot, 0x3f83e8),
    ("gemini.google.com", "Gemini", Think, 0x6a7cf0),
    ("google.com", "Google", Search, 0x3f83e8),
    ("google.co.in", "Google", Search, 0x3f83e8),
    ("bing.com", "Bing", Search, 0x2f93a8),
    ("duckduckgo.com", "DuckDuckGo", Search, 0xdc6840),
    ("github.com", "GitHub", Squares, 0x35a853),
    ("gitlab.com", "GitLab", Squares, 0xe0703a),
    ("wikipedia.org", "Wikipedia", Book, 0),
    ("reddit.com", "Reddit", Threads, 0xf0642a),
    ("quora.com", "Quora", Threads, 0xc2483f),
    ("x.com", "X", Feed, 0),
    ("twitter.com", "X", Feed, 0),
    ("facebook.com", "Facebook", Feed, 0x3f83e8),
    ("threads.net", "Threads", Feed, 0),
    ("threads.com", "Threads", Feed, 0),
    ("linkedin.com", "LinkedIn", Network, 0x3484c8),
    ("instagram.com", "Instagram", Photos, 0xdb4a82),
    ("pinterest.com", "Pinterest", Photos, 0xdb4452),
    ("whatsapp.com", "WhatsApp", Chat, 0x2fae67),
    ("telegram.org", "Telegram", Chat, 0x3a9bd8),
    ("discord.com", "Discord", Chat, 0x6f78ee),
    ("slack.com", "Slack", Chat, 0xa555a8),
    ("messenger.com", "Messenger", Chat, 0x4a86f0),
    ("chatgpt.com", "ChatGPT", Think, 0x2f9f83),
    ("claude.ai", "Claude", Think, 0xd27a55),
    ("perplexity.ai", "Perplexity", Think, 0x2f9aa3),
    ("amazon.in", "Amazon", Parcels, 0xe8952a),
    ("amazon.com", "Amazon", Parcels, 0xe8952a),
    ("flipkart.com", "Flipkart", Parcels, 0x3f83e8),
    ("myntra.com", "Myntra", Parcels, 0xe0507c),
    ("meesho.com", "Meesho", Parcels, 0xb04f9c),
    ("netflix.com", "Netflix", Countdown, 0xe0383c),
    ("hotstar.com", "JioHotstar", Countdown, 0x4a7df0),
    ("primevideo.com", "Prime Video", Countdown, 0x3a9bd8),
    ("twitch.tv", "Twitch", Film, 0x9b6cf0),
    ("vimeo.com", "Vimeo", Film, 0x36a3cc),
    ("spotify.com", "Spotify", Music, 0x2fae67),
    ("soundcloud.com", "SoundCloud", Music, 0xf0702a),
    ("jiosaavn.com", "JioSaavn", Music, 0x2fae9c),
    ("gaana.com", "Gaana", Music, 0xe0463c),
    ("arxiv.org", "arXiv", Plot, 0xc24a45),
    ("researchgate.net", "ResearchGate", Plot, 0x2fa59a),
    ("nature.com", "Nature", Plot, 0xc24a45),
    ("sciencedirect.com", "ScienceDirect", Plot, 0xe8782a),
    ("stackoverflow.com", "Stack Overflow", Code, 0xf0802a),
    ("stackexchange.com", "Stack Exchange", Code, 0x3a86c8),
    ("leetcode.com", "LeetCode", Code, 0xe8982a),
    ("kaggle.com", "Kaggle", Code, 0x36a6d8),
    ("medium.com", "Medium", Book, 0),
    ("notion.so", "Notion", Book, 0),
    ("openstreetmap.org", "OpenStreetMap", Map, 0x5aa552),
    ("microsoft.com", "Microsoft", Search, 0x3a86d8),
    ("outlook.com", "Outlook", Mail, 0x3a86d8),
    ("live.com", "Outlook", Mail, 0x3a86d8),
];

/// The name, drawing and colour for an address.
pub fn of(url: &str) -> (String, Motif, u32) {
    let host = core::site(url).unwrap_or_default();
    if host.starts_with("google.") && url.split('?').next().is_some_and(|u| u.contains("/maps")) {
        return ("Google Maps".into(), Map, 0x35a05a);
    }
    // The longest match, so that music.youtube.com is not just youtube.com.
    let known = SITES.iter().filter(|s| host == s.0 || host.strip_suffix(s.0).is_some_and(|h| h.ends_with('.'))).max_by_key(|s| s.0.len());
    if let Some(s) = known {
        return (s.1.to_string(), s.2, s.3);
    }
    let mut word = core::main_word(&host).chars();
    (word.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + word.as_str()), Climb, 0)
}

pub fn known(url: &str) -> bool {
    of(url).1 != Climb
}

/// The screen behind the drawing. `slow` offers a way out.
pub fn screen(name: &str, slow: bool, w: f64, h: f64, dark: bool, private: bool) -> (Box2, Scene) {
    let c = colors(dark, private);
    let solid = |v: u32| Rgba(v, 1.0);
    let all = bx(0.0, 0.0, w, h);
    let at = bx(((w - W) / 2.0).round(), ((h - H) / 2.0 - 30.0).max(0.0).round(), W, H);
    let mut s = vec![Shape::Fill { at: all, r: 0.0, color: solid(c.pill) }];
    s.push(Shape::Text { at: bx(20.0, at.y + H + 14.0, w - 40.0, 22.0), text: name.into(), size: 15.0, bold: true, center: true, color: solid(c.text) });
    if slow {
        s.push(Shape::Text { at: bx(20.0, at.y + H + 42.0, w - 40.0, 18.0), text: "Taking a while. Click to see the page as it is".into(), size: 12.5, bold: false, center: true, color: solid(c.dim) });
    }
    let none = bx(0.0, 0.0, 0.0, 0.0);
    (at, Scene { shapes: s, spots: vec![(all, Spot::Reveal)], address: none, find: none })
}

// ---------------------------------------------------------------- drawing

struct Pen {
    s: Vec<Shape>,
    c: Colors,
    hot: u32,
}

impl Pen {
    #[allow(clippy::too_many_arguments)]
    fn fill(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, color: u32, a: f64) {
        if a > 0.01 && w > 0.0 && h > 0.0 {
            self.s.push(Shape::Fill { at: bx(x, y, w, h), r, color: Rgba(color, a.min(1.0)) });
        }
    }
    fn dot(&mut self, x: f64, y: f64, r: f64, color: u32, a: f64) {
        self.fill(x - r, y - r, r * 2.0, r * 2.0, r, color, a);
    }
    #[allow(clippy::too_many_arguments)]
    fn outline(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, color: u32, a: f64) {
        if a > 0.01 {
            self.s.push(Shape::Line { at: bx(x, y, w, h), r, color: Rgba(color, a.min(1.0)) });
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn icon(&mut self, x: f64, y: f64, size: f64, path: &'static str, solid: bool, color: u32, a: f64) {
        if a > 0.01 && size > 1.0 {
            self.s.push(Shape::Icon { at: bx(x, y, size, size), path, solid, color: Rgba(color, a.min(1.0)) });
        }
    }
    /// A dotted line from one point to another, as far as `part`.
    fn dots(&mut self, from: (f64, f64), to: (f64, f64), part: f64, color: u32, a: f64) {
        let n = ((to.0 - from.0).hypot(to.1 - from.1) / 6.0).ceil() as usize;
        for i in 0..=n {
            let p = i as f64 / n as f64;
            if p <= part {
                self.dot(from.0 + (to.0 - from.0) * p, from.1 + (to.1 - from.1) * p, 1.3, color, a);
            }
        }
    }
}

/// 0 to 1, again and again.
fn round(t: f64, secs: f64) -> f64 {
    (t / secs).rem_euclid(1.0)
}
/// Up and down between 0 and 1.
fn wave(t: f64, secs: f64) -> f64 {
    0.5 - 0.5 * (t / secs * TAU).cos()
}
/// 0 before `from`, 1 after `to`, gently in between.
fn rise(p: f64, from: f64, to: f64) -> f64 {
    let x = ((p - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Goes a little past 1 and settles.
fn pop(p: f64, from: f64, to: f64) -> f64 {
    let x = ((p - from) / (to - from)).clamp(0.0, 1.0) - 1.0;
    if p <= from { 0.0 } else { 1.0 + 2.7 * x * x * x + 1.7 * x * x }
}
/// Always the same "random" number from 0 to 1 for the same n.
fn noise(n: usize) -> f64 {
    ((n as f64 * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}

const ENVELOPE: &str = "M 1.5 3.6 L 14.5 3.6 L 14.5 12.4 L 1.5 12.4 Z M 1.5 3.6 L 8 8.8 L 14.5 3.6";
const HEART: &str = "M 8 13.4 C 3.6 10.2 1.8 8 1.8 5.6 C 1.8 3.7 3.2 2.6 4.8 2.6 C 6.1 2.6 7.3 3.3 8 4.6 C 8.7 3.3 9.9 2.6 11.2 2.6 C 12.8 2.6 14.2 3.7 14.2 5.6 C 14.2 8 12.4 10.2 8 13.4 Z";
const PIN: &str = "M 8 15 C 5 11 3.2 8.6 3.2 6 C 3.2 3.2 5.3 1.2 8 1.2 C 10.7 1.2 12.8 3.2 12.8 6 C 12.8 8.6 11 11 8 15 Z";
const ARROW: &str = "M 8 2 L 14 9 L 10.5 9 L 10.5 14 L 5.5 14 L 5.5 9 L 2 9 Z";
const LENS: &str = "M 11 7 C 11 9.2 9.2 11 7 11 C 4.8 11 3 9.2 3 7 C 3 4.8 4.8 3 7 3 C 9.2 3 11 4.8 11 7 Z M 10 10 L 13.2 13.2";
const HILL: &str = "M 0 14 L 6.5 2.6 L 9.6 8 L 11 5.8 L 16 14 Z";
const SNOW: &str = "M 6.5 2.6 L 4.7 5.8 L 5.8 5.3 L 6.5 6.2 L 7.3 5.3 L 8.3 5.8 Z";
const FLAG: &str = "M 3 15 L 3 2 L 13 5 L 3 8.4";

/// The drawing `t` seconds after it began. `p` is how much has loaded.
pub fn draw(m: Motif, hot: u32, t: f64, p: f64, dark: bool, private: bool) -> Scene {
    let c = colors(dark, private);
    let hot = if hot == 0 { c.accent } else { hot };
    let (ink, dim, bar) = (c.text, c.dim, c.bar);
    let mut d = Pen { s: vec![], c, hot };
    match m {
        Film => {
            // Frames run past, above a timeline that plays.
            let move_by = round(t, 1.6) * 64.0;
            for i in 0..6 {
                let x = i as f64 * 64.0 - move_by - 32.0;
                let a = 1.0 - ((x + 29.0 - 130.0).abs() / 135.0).powi(2);
                d.fill(x, 22.0, 62.0, 66.0, 3.0, ink, 0.16 * a);
                d.fill(x + 3.0, 33.0, 56.0, 44.0, 2.0, bar, a);
                let n = i + (t / 1.6) as usize;
                let tall = 10.0 + noise(n) * 22.0;
                d.fill(x + 7.0, 73.0 - tall, 22.0, tall, 2.0, hot, (0.35 + noise(n + 7) * 0.4) * a);
                d.fill(x + 32.0, 73.0 - tall * 0.6, 23.0, tall * 0.6, 2.0, dim, 0.45 * a);
                for k in 0..5 {
                    for y in [25.0, 81.0] {
                        d.fill(x + 5.0 + k as f64 * 12.0, y, 6.0, 4.0, 1.0, bar, a);
                    }
                }
            }
            let at = 200.0 * round(t, 4.0);
            d.fill(30.0, 110.0, 200.0, 4.0, 2.0, ink, 0.18);
            d.fill(30.0, 110.0, at, 4.0, 2.0, hot, 1.0);
            d.dot(30.0 + at, 112.0, 6.0 + wave(t, 1.0) * 1.5, hot, 1.0);
        }
        Countdown => {
            // The leader at the start of an old film.
            let n = round(t, 1.0);
            for i in 0..48 {
                let (a, q) = (i as f64 / 48.0 * TAU - PI / 2.0, i as f64 / 48.0);
                let on = q < n;
                d.dot(130.0 + 52.0 * a.cos(), 66.0 + 52.0 * a.sin(), if on { 2.6 } else { 1.5 }, if on { hot } else { ink }, if on { 1.0 } else { 0.3 });
            }
            d.fill(60.0, 65.5, 140.0, 1.0, 0.0, ink, 0.2);
            d.fill(129.5, 4.0, 1.0, 124.0, 0.0, ink, 0.2);
            let show = 3 - (t as usize % 3);
            let size = 46.0 + 8.0 * (1.0 - rise(n, 0.0, 0.25));
            d.fill(104.0, 38.0, 52.0, 56.0, 8.0, d.c.pill, 1.0);
            d.s.push(Shape::Text { at: bx(90.0, 66.0 - size * 0.62, 80.0, size * 1.3), text: show.to_string(), size, bold: true, center: true, color: Rgba(ink, 1.0) });
        }
        Search => {
            // A lens reads through the lines, which light up below it.
            let go = wave(t, 3.6);
            let row = (t / 1.8) as usize % 4;
            let (x, y) = (34.0 + go * 180.0, 30.0 + row as f64 * 26.0);
            for i in 0..4 {
                let (w, top) = (130.0 + noise(i + 3) * 70.0, 24.0 + i as f64 * 26.0);
                d.fill(30.0, top, w, 9.0, 4.5, ink, 0.15);
                if i == row {
                    let from = (x - 30.0).max(30.0);
                    d.fill(from, top, (x + 24.0).min(30.0 + w) - from, 9.0, 4.5, hot, 0.9);
                }
            }
            d.icon(x - 26.0, y - 24.0, 62.0, LENS, false, ink, 1.0);
            d.icon(x - 25.5, y - 23.5, 62.0, LENS, false, ink, 1.0);
        }
        Mail => {
            // Letters drop into the envelope, one after another.
            let n = round(t, 1.7);
            let y = 4.0 + 44.0 * rise(n, 0.15, 0.75);
            d.fill(84.0, 50.0, 92.0, 62.0, 4.0, bar, 1.0);
            let a = rise(n, 0.0, 0.15) * (1.0 - rise(n, 0.78, 0.95));
            d.fill(96.0, y, 68.0, 44.0, 3.0, ink, 0.9 * a);
            for (i, w) in [40.0, 50.0, 32.0].into_iter().enumerate() {
                d.fill(104.0, y + 9.0 + i as f64 * 9.0, w, 4.0, 2.0, if i == 0 { hot } else { bar }, a);
            }
            let bump = 1.0 + 0.05 * (rise(n, 0.72, 0.8) - rise(n, 0.8, 0.95));
            let size = 118.0 * bump;
            d.fill(82.0, 74.0, 96.0, 38.0, 4.0, bar, 1.0);
            d.icon(130.0 - size / 2.0, 82.0 - size / 2.0, size, ENVELOPE, false, hot, 1.0);
        }
        Squares => {
            // A year of work, filling in from the left.
            for x in 0..17 {
                for y in 0..7 {
                    let n = noise(x * 7 + y + 1);
                    let at = (round(t, 3.2) * 1.5 - (x as f64 + y as f64 * 0.4) / 22.0) * 4.0;
                    let on = at.clamp(0.0, 1.0) * (1.0 - ((at - 3.2) / 0.8).clamp(0.0, 1.0));
                    let (px, py) = (20.0 + x as f64 * 13.0, 22.0 + y as f64 * 13.0);
                    d.fill(px, py, 10.0, 10.0, 2.5, ink, 0.11);
                    if n > 0.3 {
                        let g = 2.0 * (1.0 - on);
                        d.fill(px + g, py + g, 10.0 - g * 2.0, 10.0 - g * 2.0, 2.5, hot, on * (0.25 + 0.75 * n));
                    }
                }
            }
        }
        Book => {
            // Two pages that write themselves.
            let n = round(t, 3.4) * 1.15;
            for side in 0..2 {
                let x = 44.0 + side as f64 * 88.0;
                d.fill(x, 14.0, 84.0, 106.0, 4.0, bar, 1.0);
                d.outline(x, 14.0, 84.0, 106.0, 4.0, ink, 0.25);
                for i in 0..8 {
                    let k = side * 8 + i;
                    let w = (42.0 + noise(k + 2) * 26.0) * rise(n, k as f64 / 17.0, (k as f64 + 1.3) / 17.0);
                    let y = 25.0 + i as f64 * 11.5;
                    let gone = 1.0 - rise(n, 1.04, 1.14);
                    let head = k == 0;
                    d.fill(x + 8.0, y, w, if head { 7.0 } else { 4.0 }, 2.0, if head || noise(k + 40) > 0.66 { hot } else { ink }, if head { 1.0 } else { 0.5 } * gone);
                }
            }
        }
        Feed => {
            // Posts arrive at the top and push the others down.
            let n = t / 1.3;
            let push = rise(n.fract(), 0.0, 0.45);
            for i in 0..4 {
                let k = (n as usize + 50 - i) % 50;
                let y = -32.0 + (i as f64 + push) * 42.0;
                let a = if i == 0 { push } else { 1.0 - rise(y, 84.0, 118.0) };
                d.fill(44.0, y, 172.0, 36.0, 8.0, bar, a);
                d.outline(44.0, y, 172.0, 36.0, 8.0, ink, 0.18 * a);
                d.dot(63.0, y + 18.0, 9.0, if k % 3 == 0 { hot } else { dim }, 0.85 * a);
                d.fill(80.0, y + 10.0, 44.0 + noise(k) * 30.0, 5.0, 2.5, ink, 0.75 * a);
                d.fill(80.0, y + 21.0, 76.0 + noise(k + 9) * 48.0, 5.0, 2.5, ink, 0.28 * a);
            }
        }
        Threads => {
            // Replies branch out while the vote goes up.
            let n = round(t, 3.6);
            let jump = (t * PI * 1.4).sin().abs();
            d.icon(30.0, 46.0 - jump * 12.0, 34.0, ARROW, true, hot, 1.0);
            d.fill(32.0, 92.0, 30.0, 4.0, 2.0, hot, 0.25 + 0.35 * (1.0 - jump));
            let gone = 1.0 - rise(n, 0.9, 1.0);
            for (i, step) in [0.0, 1.0, 2.0, 1.0, 0.0].into_iter().enumerate() {
                let a = rise(n, i as f64 * 0.13, i as f64 * 0.13 + 0.12) * gone;
                let (x, y) = (88.0 + step * 18.0, 16.0 + i as f64 * 23.0 + (1.0 - a) * 6.0);
                if step > 0.0 {
                    d.fill(x - 10.0, y - 12.0, 1.5, 20.0, 0.0, hot, 0.5 * a);
                }
                d.dot(x + 5.0, y + 6.0, 5.0, if i == 2 { hot } else { dim }, a);
                d.fill(x + 16.0, y + 1.0, 40.0 + noise(i) * 20.0, 4.0, 2.0, ink, 0.8 * a);
                d.fill(x + 16.0, y + 8.0, 60.0 + noise(i + 5) * 26.0, 4.0, 2.0, ink, 0.3 * a);
            }
        }
        Photos => {
            // Pictures develop, and one of them gets a heart.
            let n = round(t, 3.0);
            let gone = 1.0 - rise(n, 0.92, 1.0);
            for i in 0..8 {
                let (x, y) = (40.0 + (i % 4) as f64 * 46.0, 20.0 + (i / 4) as f64 * 48.0);
                let k = pop(n, i as f64 * 0.045, i as f64 * 0.045 + 0.2).max(0.0) * gone;
                let size = 42.0 * k;
                let (cx, cy) = (x + 21.0, y + 21.0);
                d.fill(cx - size / 2.0, cy - size / 2.0, size, size, 6.0, if noise(i + 2) > 0.5 { dim } else { ink }, 0.28 * k.min(1.0));
                d.dot(cx + size * 0.2, cy - size * 0.2, size * 0.1, hot, 0.9 * k);
                d.fill(cx - size * 0.36, cy + size * 0.14, size * 0.72, size * 0.2, 3.0, hot, 0.45 * k);
            }
            let k = pop(n, 0.48, 0.66).max(0.0) * (1.0 - rise(n, 0.82, 0.92));
            d.icon(130.0 - 32.0 * k, 64.0 - 32.0 * k, 64.0 * k, HEART, true, hot, k);
        }
        Chat => {
            // Someone writes, and the messages move up.
            let n = t / 1.5;
            let (step, part) = (n as usize, n.fract());
            let push = rise(part, 0.62, 0.85);
            for i in 0..4 {
                let k = (step + 40 - i) % 40;
                let mine = (step + 40 - i) % 2 == 0;
                let y = 92.0 - (i as f64 - 1.0 + push) * 32.0;
                let typing = i == 0;
                let w = if typing { 46.0 } else { 70.0 + noise(k) * 60.0 };
                let a = if typing { rise(part, 0.05, 0.2) * (1.0 - push) } else { 1.0 - rise(y, 26.0, 4.0) };
                let y = if typing { 92.0 } else { y };
                let x = if mine { 220.0 - w } else { 40.0 };
                d.fill(x, y, w, 24.0, 12.0, if mine { hot } else { ink }, if mine { 1.0 } else { 0.2 } * a);
                if typing {
                    for j in 0..3 {
                        let up = ((t * 7.0 - j as f64 * 0.9).sin()).max(0.0) * 4.0;
                        d.dot(x + 13.0 + j as f64 * 10.0, y + 13.0 - up, 2.8, if mine { 0xffffff } else { ink }, a);
                    }
                } else {
                    d.fill(x + 12.0, y + 9.5, w - 30.0, 5.0, 2.5, if mine { 0xffffff } else { ink }, 0.6 * a);
                }
            }
        }
        Think => {
            // Points circle while an answer comes word by word.
            for i in 0..10 {
                let a = i as f64 / 10.0 * TAU + t * 1.5;
                let r = 15.0 + 5.0 * (t * 2.4 + i as f64 * 1.3).sin();
                d.dot(56.0 + r * a.cos(), 64.0 + r * a.sin(), 2.2 + 1.6 * wave(t + i as f64 * 0.17, 1.4), hot, 0.55 + 0.45 * wave(t + i as f64 * 0.2, 1.7));
            }
            let shown = round(t, 3.2) * 24.0;
            let (mut x, mut y) = (94.0, 30.0);
            let gone = 1.0 - rise(shown, 22.5, 24.0);
            for i in 0..18 {
                let w = 10.0 + noise(i + 11) * 26.0;
                if x + w > 226.0 {
                    x = 94.0;
                    y += 16.0;
                }
                let a = rise(shown, i as f64, i as f64 + 1.2);
                d.fill(x, y + (1.0 - a) * 4.0, w, 6.0, 3.0, if i % 7 == 3 { hot } else { ink }, 0.62 * a * gone);
                x += w + 6.0;
            }
        }
        Parcels => {
            // A belt carries parcels, and a new one drops on it.
            let n = round(t, 1.5);
            let belt = rise(n, 0.35, 0.95) * 62.0;
            d.fill(24.0, 106.0, 212.0, 5.0, 2.5, ink, 0.35);
            for i in 0..5 {
                let a = (t * 0.6 * TAU + i as f64).cos();
                d.dot(44.0 + i as f64 * 43.0, 117.0, 5.0, ink, 0.35);
                d.dot(44.0 + i as f64 * 43.0 + a * 2.5, 117.0 + (t * 0.6 * TAU + i as f64).sin() * 2.5, 1.5, bar, 1.0);
            }
            for i in 0..4 {
                let k = (t / 1.5) as usize + 40 - i;
                let size = 34.0 + noise(k) * 14.0;
                let x = 36.0 + i as f64 * 62.0 + belt;
                let fall = if i == 0 { 1.0 - rise(n, 0.0, 0.28) } else { 0.0 };
                let a = (1.0 - rise(x, 170.0, 208.0)) * if i == 0 { rise(n, 0.0, 0.12) } else { 1.0 };
                let squash = if i == 0 { (rise(n, 0.26, 0.3) - rise(n, 0.3, 0.38)) * 5.0 } else { 0.0 };
                let y = 105.0 - size - fall * 62.0 + squash;
                d.fill(x, y, size, size - squash, 3.0, if k % 2 == 0 { hot } else { theme_mix(hot, ink) }, 0.92 * a);
                d.fill(x + size / 2.0 - 3.5, y, 7.0, size - squash, 0.0, bar, 0.5 * a);
                d.fill(x + 5.0, y + size - 11.0, 9.0, 4.0, 1.0, bar, 0.75 * a);
            }
        }
        Music => {
            for i in 0..19 {
                let f = i as f64;
                let v = (wave(t + f * 0.21, 0.9 + noise(i) * 0.5) * 0.6 + wave(t * 1.7 + f * 0.37, 1.3) * 0.4) * (1.0 - ((f - 9.0) / 14.0).powi(2));
                let tall = 8.0 + v * 92.0;
                d.fill(30.0 + f * 10.7, 66.0 - tall / 2.0, 6.5, tall, 3.2, if i % 2 == 0 { hot } else { ink }, if i % 2 == 0 { 1.0 } else { 0.45 });
            }
        }
        Plot => {
            // A wave packet spreads as it travels.
            d.fill(36.0, 14.0, 1.5, 104.0, 0.0, ink, 0.55);
            d.fill(36.0, 116.5, 190.0, 1.5, 0.0, ink, 0.55);
            for i in 1..8 {
                d.fill(36.0 + i as f64 * 24.0, 113.0, 1.0, 4.0, 0.0, ink, 0.4);
                d.fill(36.0, 14.0 + i as f64 * 13.0, 4.0, 1.0, 0.0, ink, 0.4);
            }
            let n = round(t, 3.6);
            let (mid, wide) = (30.0 + n * 150.0, 15.0 + n * 20.0);
            let gone = rise(n, 0.0, 0.08) * (1.0 - rise(n, 0.9, 1.0));
            for i in 0..130 {
                let x = i as f64 * 1.42;
                let env = (-((x - mid) / wide).powi(2)).exp() * (15.0 / wide).sqrt();
                let y = env * ((x - mid) * 0.3 - t * 5.0).cos();
                d.dot(40.0 + x, 65.0 - y * 42.0, 1.5, hot, gone);
                if i % 2 == 0 {
                    d.dot(40.0 + x, 65.0 - env * 42.0, 0.9, ink, 0.45 * gone);
                }
            }
        }
        Network => {
            // People, and the links between them.
            const AT: [(f64, f64); 7] = [(130.0, 64.0), (66.0, 32.0), (194.0, 30.0), (52.0, 94.0), (206.0, 96.0), (108.0, 112.0), (150.0, 18.0)];
            let n = round(t, 3.6);
            let gone = 1.0 - rise(n, 0.92, 1.0);
            for (i, (a, b)) in [(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (1, 3), (2, 4), (6, 2)].into_iter().enumerate() {
                let s = 0.06 + i as f64 * 0.075;
                d.dots(AT[a], AT[b], rise(n, s, s + 0.16), hot, 0.75 * gone);
            }
            for (i, (x, y)) in AT.into_iter().enumerate() {
                let k = if i == 0 { 1.0 } else { pop(n, 0.1 + i as f64 * 0.075, 0.3 + i as f64 * 0.075) } * gone;
                let r = if i == 0 { 15.0 + wave(t, 1.2) * 2.0 } else { 10.0 } * k.max(0.0);
                d.dot(x, y, r + 2.5, d.c.pill, 1.0);
                d.dot(x, y, r, if i == 0 { hot } else { dim }, 1.0);
                d.dot(x, y - r * 0.25, r * 0.32, bar, 1.0);
                d.fill(x - r * 0.5, y + r * 0.18, r, r * 0.42, r * 0.3, bar, 1.0);
            }
        }
        Map => {
            // A route, and the pin that drops where it ends.
            for (x, y, w, h) in [(28.0, 34.0, 62.0, 30.0), (98.0, 20.0, 50.0, 44.0), (156.0, 34.0, 76.0, 22.0), (28.0, 72.0, 44.0, 42.0), (80.0, 72.0, 68.0, 42.0), (156.0, 64.0, 76.0, 50.0)] {
                d.fill(x, y, w, h, 5.0, ink, 0.10);
            }
            let n = round(t, 2.8);
            let gone = 1.0 - rise(n, 0.93, 1.0);
            let road = [(40.0, 118.0), (40.0, 68.0), (94.0, 68.0), (152.0, 68.0), (152.0, 60.0), (196.0, 60.0)];
            for i in 0..5 {
                let s = i as f64 * 0.09;
                d.dots(road[i], road[i + 1], rise(n, s, s + 0.1), hot, gone);
            }
            d.dot(40.0, 118.0, 5.0, hot, gone);
            let k = pop(n, 0.46, 0.64);
            let a = rise(n, 0.46, 0.52) * gone;
            d.fill(186.0, 58.0, 20.0, 5.0, 2.5, ink, 0.3 * a);
            d.icon(172.0, 12.0 - (1.0 - k) * 34.0, 48.0, PIN, true, hot, a);
            d.dot(196.0, 30.0 - (1.0 - k) * 34.0, 6.0, bar, a);
        }
        Code => {
            d.fill(34.0, 10.0, 192.0, 112.0, 8.0, bar, 1.0);
            d.outline(34.0, 10.0, 192.0, 112.0, 8.0, ink, 0.22);
            for i in 0..3 {
                d.dot(46.0 + i as f64 * 11.0, 21.0, 3.0, if i == 0 { hot } else { dim }, 0.8);
            }
            let typed = round(t, 3.6) * 8.2;
            for (i, (step, a, b)) in [(0, 34.0, 52.0), (1, 24.0, 70.0), (1, 46.0, 30.0), (2, 28.0, 58.0), (2, 40.0, 36.0), (1, 18.0, 0.0), (0, 10.0, 0.0)].into_iter().enumerate() {
                let (x, y) = (48.0 + step as f64 * 16.0, 34.0 + i as f64 * 12.0);
                let w = (a + 6.0 + b) * rise(typed, i as f64, i as f64 + 0.95);
                d.fill(x, y, w.min(a), 5.0, 2.5, hot, 0.95);
                d.fill(x + a + 6.0, y, w - a - 6.0, 5.0, 2.5, ink, 0.5);
                if typed >= i as f64 && typed < i as f64 + 1.0 && (t * 5.0) as usize % 2 == 0 {
                    d.fill(x + w + 3.0, y - 2.0, 2.0, 9.0, 0.0, ink, 1.0);
                }
            }
        }
        Climb => {
            // Up the mountain, as far as the page has loaded.
            for i in 0..14 {
                let y = (noise(i) * 110.0 + t * (14.0 + noise(i + 3) * 12.0)).rem_euclid(112.0);
                let x = 30.0 + noise(i + 20) * 200.0 + (t * 0.8 + i as f64).sin() * 6.0;
                d.dot(x, y + 4.0, 1.4, ink, 0.4 * (1.0 - y / 112.0));
            }
            d.icon(50.0, -2.0, 160.0, HILL, true, dim, 0.35);
            d.icon(50.0, -2.0, 160.0, SNOW, true, ink, 0.85);
            let (a, b) = ((53.0, 133.0), (113.0, 27.0));
            let up = p.clamp(0.04, 1.0);
            d.dots(a, b, 1.0, ink, 0.25);
            d.dots(a, b, up, hot, 1.0);
            let (x, y) = (a.0 + (b.0 - a.0) * up, a.1 + (b.1 - a.1) * up);
            d.dot(x - 4.0, y - 5.0 - (t * 9.0).sin().abs() * 3.0, 5.0, hot, 1.0);
            d.icon(111.0, 2.0, 22.0, FLAG, false, hot, 0.5 + 0.5 * wave(t, 1.0));
        }
    }
    // How much has loaded, below every drawing.
    d.fill(50.0, 158.0, 160.0, 4.0, 2.0, d.c.text, 0.14);
    d.fill(50.0, 158.0, 160.0 * p.clamp(0.03, 1.0), 4.0, 2.0, d.hot, 1.0);
    let none = bx(0.0, 0.0, 0.0, 0.0);
    Scene { shapes: d.s, spots: vec![(bx(0.0, 0.0, W, H), Spot::Reveal)], address: none, find: none }
}

fn theme_mix(a: u32, b: u32) -> u32 {
    crate::theme::mix(a, b, 0.35)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::tests::svg;

    const ALL: [Motif; 18] = [Film, Countdown, Search, Mail, Squares, Book, Feed, Threads, Photos, Chat, Think, Parcels, Music, Plot, Network, Map, Code, Climb];

    #[test]
    fn sites() {
        let n = |u: &str| of(u).0;
        assert_eq!(n("https://www.youtube.com/watch?v=x"), "YouTube");
        assert_eq!((of("https://music.youtube.com/").1, of("https://mail.google.com/mail/u/0/").1), (Music, Mail));
        assert_eq!((of("https://www.google.com/maps/place/x").1, of("https://www.google.com/search?q=/maps").1), (Map, Search));
        assert_eq!((n("https://en.wikipedia.org/wiki/X"), n("https://notx.com/"), n("https://www.bits-pilani.ac.in/")), ("Wikipedia".into(), "Notx".into(), "Bits-pilani".into()));
        assert!(known("https://web.whatsapp.com/") && !known("https://example.com/"));
    }

    #[test]
    fn drawings_hold() {
        // At any moment: nothing wild, and not too much to draw thirty times a second.
        for m in ALL {
            for i in 0..400 {
                let s = draw(m, 0, i as f64 * 0.037, (i % 100) as f64 / 99.0, i % 2 == 0, false);
                assert!(s.shapes.len() < 320, "{m:?} {}", s.shapes.len());
                for x in &s.shapes {
                    if let Shape::Fill { at, color, .. } = x {
                        assert!([at.x, at.y, at.w, at.h].iter().all(|v| v.is_finite() && v.abs() < 700.0) && at.w > 0.0 && (0.0..=1.0).contains(&color.1), "{m:?} {at:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn preview_splash() {
        let Ok(dir) = std::env::var("PEAK_PREVIEW") else { return };
        for m in ALL {
            let hot = SITES.iter().find(|s| s.2 == m).map_or(0, |s| s.3);
            for i in 0..48 {
                let t = i as f64 / 12.0;
                std::fs::write(format!("{dir}/sp-{m:?}-{i}.svg"), svg(&draw(m, hot, t, t / 4.0, true, false), W, H)).unwrap();
            }
        }
        let (at, s) = screen("YouTube", true, 1180.0, 600.0, true, false);
        std::fs::write(format!("{dir}/screen.svg"), svg(&s, 1180.0, 600.0)).unwrap();
        assert!(at.y > 0.0);
    }
}
