//! The new tab page, in every theme. The pictures are SVG and the movement is
//! CSS, so these pages run no scripts. Whatever repeats is a layer of its own,
//! which the graphics chip moves by itself, and it comes to rest after two or
//! three minutes, so that a forgotten tab doesn't use your battery.

use crate::core::{self, escape, Facts, Settings};
use crate::look::Rgba;
use crate::study;
use crate::theme::{self, mix, Theme};

/// The page colours that belong to a theme.
pub fn vars(t: Theme, dark: bool) -> String {
    let c = t.colors(dark, false);
    let bg = if dark { c.pill } else { mix(c.bar, c.strip, 0.28) };
    let Rgba(line, strong) = c.line;
    let line = mix(c.bar, line, (strong * 1.1).min(0.9));
    let font = match t {
        Theme::Standard | Theme::Basic => "-apple-system,system-ui,Inter,sans-serif",
        Theme::Antique => "Baskerville,\"Libre Baskerville\",\"Palatino Linotype\",Georgia,serif",
        Theme::Brainfuck | Theme::Blueprint => "Menlo,Monaco,Consolas,\"DejaVu Sans Mono\",monospace",
        Theme::Chill => "\"Avenir Next\",Avenir,\"Segoe UI Variable\",\"Segoe UI\",Nunito,sans-serif",
        Theme::Cool => "Futura,Bahnschrift,\"Century Gothic\",Jost,sans-serif",
        Theme::Cockpit => "\"Avenir Next Condensed\",\"Bahnschrift Condensed\",\"Roboto Condensed\",\"Arial Narrow\",sans-serif",
        Theme::Blackboard => "\"Chalkboard SE\",\"Chalkboard\",\"Segoe Print\",\"Comic Neue\",cursive",
    };
    format!(
        "body[class]{{--bg:#{bg:06x};--card:#{:06x};--fg:#{:06x};--dim:#{:06x};--line:#{line:06x};--accent:#{:06x};--on:#{:06x};--soft:#{:06x};--strip:#{:06x};--pill:#{:06x};--r:{};--font:{font}}}",
        c.bar, c.text, c.dim, c.accent, if dark { mix(c.bar, 0, 0.5) } else { 0xffffff }, mix(c.bar, c.text, 0.1), c.strip, c.pill, t.round(1.0),
    )
}

/// The part of themes.css for one theme, and what all of them share.
pub fn style(t: Theme) -> String {
    let all = include_str!("../assets/themes.css");
    let part = |name: &str| all.split("/*@").find_map(|p| p.strip_prefix(name)?.strip_prefix("*/")).unwrap_or("");
    format!("{}{}", part("all"), part(&t.key()))
}

fn roman(mut n: i64) -> String {
    let mut out = String::new();
    for (v, s) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while n >= v {
            out += s;
            n -= v;
        }
    }
    out
}

fn ordinal(d: u32) -> String {
    let end = match (d % 10, d % 100) {
        (1, n) if n != 11 => "st",
        (2, n) if n != 12 => "nd",
        (3, n) if n != 13 => "rd",
        _ => "th",
    };
    format!("{d}{end}")
}

/// Name and formula, for the blackboard.
const EQUATIONS: [(&str, &str); 21] = [
    ("Schrödinger equation", "<i>iħ</i> ∂<i>ψ</i>/∂<i>t</i> = <i>Ĥψ</i>"),
    ("Gauss's law", "∇·<b>E</b> = <i>ρ</i>/<i>ε</i><sub>0</sub>"),
    ("Faraday's law", "∇×<b>E</b> = −∂<b>B</b>/∂<i>t</i>"),
    ("Ampère–Maxwell law", "∇×<b>B</b> = <i>μ</i><sub>0</sub><b>J</b> + <i>μ</i><sub>0</sub><i>ε</i><sub>0</sub> ∂<b>E</b>/∂<i>t</i>"),
    ("Poynting vector", "<b>S</b> = (1/<i>μ</i><sub>0</sub>) <b>E</b>×<b>B</b>"),
    ("Einstein field equations", "<i>G<sub>μν</sub></i> + Λ<i>g<sub>μν</sub></i> = (8π<i>G</i>/<i>c</i><sup>4</sup>) <i>T<sub>μν</sub></i>"),
    ("Dirac equation", "(<i>iγ<sup>μ</sup></i>∂<i><sub>μ</sub></i> − <i>m</i>)<i>ψ</i> = 0"),
    ("Euler–Lagrange equation", "d/d<i>t</i> (∂<i>L</i>/∂<i>q̇</i>) = ∂<i>L</i>/∂<i>q</i>"),
    ("Boltzmann entropy", "<i>S</i> = <i>k</i><sub>B</sub> ln <i>W</i>"),
    ("Uncertainty principle", "Δ<i>x</i> Δ<i>p</i> ≥ <i>ħ</i>/2"),
    ("de Broglie wavelength", "<i>λ</i> = <i>h</i>/<i>p</i>"),
    ("Heisenberg equation", "d<i>A</i>/d<i>t</i> = (<i>i</i>/<i>ħ</i>)[<i>H</i>, <i>A</i>] + ∂<i>A</i>/∂<i>t</i>"),
    ("Fermi–Dirac distribution", "<i>f</i>(<i>E</i>) = 1 / (e<sup>(<i>E</i>−<i>μ</i>)/<i>k</i>T</sup> + 1)"),
    ("Bloch's theorem", "<i>ψ</i>(<b>r</b>) = e<sup><i>i</i><b>k</b>·<b>r</b></sup> <i>u</i>(<b>r</b>)"),
    ("Hamilton's equations", "<i>q̇</i> = ∂<i>H</i>/∂<i>p</i>,  <i>ṗ</i> = −∂<i>H</i>/∂<i>q</i>"),
    ("Canonical commutator", "[<i>x̂</i>, <i>p̂</i>] = <i>iħ</i>"),
    ("Lorentz force", "<b>F</b> = <i>q</i>(<b>E</b> + <b>v</b>×<b>B</b>)"),
    ("Mass and energy", "<i>E</i><sup>2</sup> = (<i>pc</i>)<sup>2</sup> + (<i>mc</i><sup>2</sup>)<sup>2</sup>"),
    ("Stefan–Boltzmann law", "<i>j</i> = <i>σT</i><sup>4</sup>"),
    ("Continuity equation", "∂<i>ρ</i>/∂<i>t</i> + ∇·<b>J</b> = 0"),
    ("Partition function", "<i>Z</i> = Σ<i><sub>n</sub></i> e<sup>−<i>βE<sub>n</sub></i></sup>"),
];

struct Page {
    /// Behind everything.
    art: String,
    hello: String,
    /// Between the greeting and the search box.
    above: String,
    /// Under the sites.
    below: String,
    hint: String,
    style: String,
    dark: bool,
}

pub fn page(s: &Settings, f: &Facts) -> String {
    let t = theme::now();
    let (action, who) = if s.google { ("https://www.google.com/search", "Google") } else { ("https://duckduckgo.com/", "DuckDuckGo") };
    let first = escape(f.name.trim());
    let dark = t.is_dark(f.dark);
    let p = match t {
        Theme::Standard => standard(s, f, &first, dark),
        Theme::Basic => Page { art: String::new(), hello: greet(core::hello(f.hour), &first), above: String::new(), below: String::new(), hint: format!("Search {who}"), style: String::new(), dark },
        Theme::Antique => antique(f, &first, dark),
        Theme::Brainfuck => terminal(f, &first),
        Theme::Chill => chill(&first, dark),
        Theme::Cool => cool(f, &first, dark),
        Theme::Blueprint => blueprint(f, &first),
        Theme::Cockpit => cockpit(s, f, &first),
        Theme::Blackboard => blackboard(f, &first),
    };
    let tiles: String = core::top_sites(f.bookmarks, f.history)
        .iter()
        .map(|p| format!("<a href=\"{}\" title=\"{}\">{}<em>{}</em></a>", escape(&p.url), escape(&p.title), core::ico(&p.url), escape(&core::short_name(p))))
        .collect();
    let tiles = if tiles.is_empty() {
        "<p class=hint>Press ⌘D on a site you like and it will appear here.</p>".to_string()
    } else {
        format!("<nav class=tiles>{tiles}</nav>")
    };
    let next: String = f
        .next
        .iter()
        .map(|g| {
            let (url, name, why, host) = (escape(&g.url), escape(&g.name), escape(&g.why), escape(&g.host));
            format!("<div><a href=\"{url}\" title=\"{url}\">{}<span><b>{name}</b><small>{why}</small></span></a><a class=no href=\"peak://set/forget-{host}\" title=\"Don't guess {name}\" aria-label=\"Don't guess {name}\">×</a></div>", core::ico(&g.url))
        })
        .collect();
    let next = if next.is_empty() { next } else { format!("<nav class=next aria-label=\"Next up\"><h2>Next up</h2>{next}</nav>") };
    let sleeping = match f.asleep {
        0 => String::new(),
        1 => ", 1 tab asleep".into(),
        n => format!(", {n} tabs asleep"),
    };
    let sides = f.desk.filter(|_| s.day).map_or(String::new(), |d| {
        format!("<aside class=\"side l\" id=dayl>{}</aside><aside class=\"side r\" id=dayr aria-label=Calendar>{}</aside>", d.left(s, f.local), d.right(s, f.local))
    });
    // The only script on a new tab. The page says which one may run.
    let (bird, pass) = (theme::birds(), core::mark(&format!("{}{:?}", core::now(), std::time::Instant::now())));
    let fly = s.birds && (!theme::still() || bird == "pigeon");
    let (canvas, script) = if fly { ("<canvas id=birds aria-hidden=true></canvas>", format!("<script nonce={pass}>{}</script>", core::slim(include_str!("../assets/birds.js")))) } else { ("", String::new()) };
    let hint = if p.hint.is_empty() { format!("Search {who}") } else { p.hint };
    let body = format!(
        "{}{canvas}<main><h1>{}</h1>{}<form action=\"{action}\">\
         <svg viewBox=\"0 0 16 16\"><path d=\"M11 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0M10 10l3.2 3.2\"/></svg>\
         <input name=q autocomplete=off aria-label=\"Search {who}\" placeholder=\"{hint}\"></form>{next}{tiles}{}</main>{sides}\
         <div class=foot><span>Using {}{sleeping}</span><a href=\"{}\">History</a><a href=\"{}\">Bookmarks</a><a href=\"{}\">Settings</a></div>",
        p.art, p.hello, p.above, p.below, core::megabytes(f.memory), core::HISTORY, core::BOOKMARKS, core::SETTINGS
    ) + &script;
    let class = format!("start{}{}\" data-birds=\"{bird}\" style=\"{}", if sides.is_empty() { "" } else { " day" }, if p.dark { " dark" } else { "" }, p.style);
    core::shell("New Tab", &class, &format!("form-action https:; script-src {}", if fly { format!("'nonce-{pass}'") } else { "'none'".into() }), &body)
}

fn greet(hello: &str, first: &str) -> String {
    if first.is_empty() { hello.to_string() } else { format!("{hello}, {first}") }
}

// ---------------------------------------------------------------- one by one

fn standard(s: &Settings, f: &Facts, first: &str, dark: bool) -> Page {
    let sky = core::sky(f.hour, dark);
    let night = !(5..=19).contains(&f.hour);
    let mut art = core::landscape(&sky, night, if s.mountain { f.desk.map_or(1.0, |d| d.mountain.size(f.day())) } else { 1.0 });
    if night {
        // A few stars that twinkle, and one that falls.
        for (i, (x, y)) in [(12, 14), (27, 31), (41, 9), (58, 24), (69, 11), (76, 37), (90, 20)].into_iter().enumerate() {
            art += &format!("<i class=twinkle style=\"left:{x}%;top:{y}%;animation-delay:{:.1}s\"></i>", i as f64 * 0.7);
        }
        art += "<i class=falling></i>";
    } else {
        for (y, size, secs, late) in [(9, 260, 75, 0), (20, 180, 60, 18), (4, 150, 90, 40)] {
            art += &format!(
                "<svg class=cloud style=\"top:{y}%;width:{size}px;animation-duration:{secs}s;animation-delay:-{late}s\" viewBox=\"0 0 130 46\"><path fill=#fff d=\"M22 42a17 17 0 1 1 5-33 24 24 0 0 1 43-3 18 18 0 0 1 29 9 14 14 0 1 1 9 27Z\"/></svg>"
            );
        }
    }
    Page {
        art,
        hello: greet(core::hello(f.hour), first),
        above: String::new(),
        below: String::new(),
        hint: String::new(),
        style: format!("--sky:{};--ink:{};--glass:{}", sky.css, sky.ink, sky.glass),
        dark,
    }
}

fn antique(f: &Facts, first: &str, dark: bool) -> Page {
    let (y, m, d) = f.today();
    // An orrery: brass rings with the planets going round, inner ones faster.
    let mut art = String::from("<div class=frame></div><div class=orrery><svg viewBox=\"0 0 800 800\" fill=none stroke=currentColor>");
    for (i, r) in [70, 118, 170, 232, 300, 372].into_iter().enumerate() {
        art += &format!("<circle class=draw style=\"animation-delay:{:.2}s\" pathLength=1 cx=400 cy=400 r={r} stroke-width=1.2 />", i as f64 * 0.16);
    }
    for i in 0..72 {
        let long = if i % 6 == 0 { 16 } else { 8 };
        art += &format!("<path transform=\"rotate({} 400 400)\" d=\"M400 12v{long}\" stroke-width=1 />", i * 5);
    }
    art += "<circle cx=400 cy=400 r=30 stroke-width=1.4 /><circle cx=400 cy=400 r=22 fill=currentColor stroke=none opacity=.55 />";
    for i in 0..16 {
        let (a, b) = if i % 2 == 0 { (34, 52) } else { (34, 44) };
        art += &format!("<path transform=\"rotate({} 400 400)\" d=\"M400 {}V{}\" stroke-width=1.4 />", i as f64 * 22.5, 400 - a, 400 - b);
    }
    art += "</svg>";
    for (r, size, secs, turns) in [(70.0, 9, 10, 8), (118.0, 13, 16, 5), (170.0, 14, 24, 4), (232.0, 11, 36, 3), (300.0, 26, 60, 2), (372.0, 21, 90, 1)] {
        let ring = if size == 21 { " class=ring" } else { "" };
        art += &format!("<div class=orbit style=\"--d:{:.3}%;--s:{size}px;animation-duration:{secs}s;animation-iteration-count:{turns}\"><i{ring}></i></div>", r / 4.0);
    }
    art += "</div>";
    Page {
        art,
        hello: greet(core::hello(f.hour), first),
        above: format!("<p class=sub>{}, the {} of {}, {}</p><div class=rule></div>", f.weekday(), ordinal(d), study::month(m), roman(y)),
        below: String::new(),
        hint: "What do you seek?".into(),
        style: String::new(),
        dark,
    }
}

fn terminal(f: &Facts, first: &str) -> Page {
    let who = if first.is_empty() { "you".to_string() } else { first.to_lowercase().replace(' ', "-") };
    let (mut a, mut art) = (7u32, String::from("<div class=rain aria-hidden=true>"));
    for i in 0..22 {
        let mut text = String::new();
        for _ in 0..26 {
            a = (a * 73 + 41) % 4099;
            text += ["+", "-", "&gt;", "&lt;", "[", "]", ".", ","][(a % 61 % 8) as usize];
            text += "<br>";
        }
        art += &format!("<pre style=\"left:{:.1}%;animation-duration:{}s;animation-delay:-{}s;opacity:{:.2}\">{text}</pre>", i as f64 * 4.6 + 0.6, 7 + a % 8, a % 7, 0.22 + (a % 5) as f64 * 0.07);
    }
    art += "</div><div class=scan></div>";
    let lines = [
        format!("Peak {} on tty1", env!("CARGO_PKG_VERSION")),
        format!("mem: {} used, {} tabs asleep", core::megabytes(f.memory), f.asleep),
        "ads: refused. trackers: refused. cookies: what cookies".to_string(),
        format!("$ bf &lt;&lt;&lt; '{}'", escape(theme::PEAK)),
        "PEAK".to_string(),
    ];
    let above: String = lines.iter().enumerate().map(|(i, l)| format!("<p class=\"boot{}\" style=\"animation-delay:{:.2}s\">{l}</p>", if i == 4 { " out" } else { "" }, 0.15 + i as f64 * 0.28)).collect();
    Page {
        art,
        hello: format!("<span class=type>{}</span><i class=cursor></i>", format_args!("{}, {who}", core::hello(f.hour).to_lowercase())),
        above: format!("{above}<p class=prompt>{who}@peak:~$</p>"),
        below: "<p class=hint># a Brainfuck program typed in the address bar runs as you type it</p>".into(),
        hint: "search the web".into(),
        style: String::new(),
        dark: true,
    }
}

fn chill(first: &str, dark: bool) -> Page {
    let mut art = String::from("<div class=sun></div>");
    for (i, (y, size, secs)) in [(13, 300, 110), (25, 210, 85), (7, 170, 130)].into_iter().enumerate() {
        art += &format!("<div class=mist style=\"top:{y}%;width:{size}px;animation-duration:{secs}s;animation-delay:-{}s\"></div>", 20 + i * 33);
    }
    // Each wave is one pattern twice as wide as the window, sliding sideways.
    for (i, (h, up)) in [(30, 26.0), (22, 20.0), (14, 15.0)].into_iter().enumerate() {
        let mut d = format!("M0 60 Q150 {} 300 60", 60.0 - up);
        for k in 2..=8 {
            d += &format!("T{} 60", k * 300);
        }
        art += &format!("<svg class=\"wave w{i}\" style=\"height:{h}vh\" viewBox=\"0 0 2400 200\" preserveAspectRatio=none><path d=\"{d}V200H0Z\"/></svg>");
    }
    art += "<svg class=boat viewBox=\"0 0 60 50\"><path d=\"M8 36h44l-7 10H16Z\"/><path d=\"M29 32V4L10 32Zm3 0V10l16 22Z\" opacity=.85 /></svg>";
    Page {
        art,
        hello: greet("No rush", first),
        above: "<p class=sub>Breathe with the sun for a minute</p>".into(),
        below: String::new(),
        hint: "Look something up, or don't".into(),
        style: String::new(),
        dark,
    }
}

fn cool(f: &Facts, first: &str, dark: bool) -> Page {
    let jokes: Vec<String> = f.jokes.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).take(40).map(escape).collect();
    let jokes = if jokes.is_empty() { theme::JOKES.lines().map(escape).collect() } else { jokes };
    let at = (core::now() / 7) as usize % jokes.len();
    let run: String = (0..jokes.len()).map(|i| format!("<span>{}</span><b>✦</b>", jokes[(at + i + 1) % jokes.len()])).collect();
    // The belt holds everything twice, so the end joins the start.
    let secs = 7 * jokes.len().max(3);
    let mut art = format!("<div class=dots></div><div class=belt><div style=\"animation-duration:{secs}s\">{run}{run}</div></div>");
    for (i, c) in ["#ff2e63", "#1e9bff", "#1fc96b", "#8b3dff"].into_iter().enumerate() {
        art += &format!("<i class=\"blob b{i}\" style=\"background:{c}\"></i>");
    }
    // A penguin leaving for the mountain.
    art += "<svg class=hill viewBox=\"0 0 300 130\"><path d=\"M4 128L96 22l36 46 26-34 138 94Z\"/><path class=snow d=\"M96 22L70 52l14-4 10 12 12-10 12 2Z\"/></svg>\
            <div class=walk><svg viewBox=\"0 0 44 56\"><path fill=#111 stroke=#fff stroke-width=1.5 d=\"M22 3c11 0 15 10 15 24s-5 25-15 25S7 41 7 27 11 3 22 3Z\"/><path fill=#fff d=\"M24 17c8 0 10 8 10 15s-4 16-10 16-9-8-9-16 2-15 9-15Z\"/><circle cx=28 cy=12 r=2 fill=#fff /><path fill=#ff9500 d=\"M34 13l8 3-8 3ZM13 51h10v4H11Zm14 0h10l2 4H26Z\"/></svg></div>";
    Page {
        art,
        hello: format!("<span>{}</span>", greet("Yo", first)),
        above: format!("<p class=sticker>{}</p>", jokes[at]),
        below: String::new(),
        hint: "Search it up".into(),
        style: String::new(),
        dark,
    }
}

fn blueprint(f: &Facts, first: &str) -> Page {
    let (y, m, d) = f.today();
    let line = |d: &str, late: f64, class: &str| format!("<path class=\"draw {class}\" pathLength=1 style=\"animation-delay:{late}s\" d=\"{d}\"/>");
    let mut art = String::from("<div class=grid></div><svg class=plan viewBox=\"0 0 1200 420\" fill=none stroke=currentColor>");
    art += &line("M60 380L330 180L395 228L560 60L690 214L748 168L1010 380", 0.2, "main");
    art += &line("M560 60L528 130L556 150L536 210L580 262L560 380M395 228L420 300L404 380M748 168L770 250L752 380", 1.0, "thin");
    art += &line("M40 380H1160", 0.1, "thin");
    // Height on the right, width below.
    art += &line("M560 60H1100M1080 60V380M1074 72l6-12 6 12M1074 368l6 12 6-12", 1.5, "dim");
    art += &line("M60 390v22M1010 390v22M60 404H1010M72 398l-12 6 12 6M998 398l12 6-12 6", 1.7, "dim");
    art += "<g class=words fill=currentColor stroke=none><text x=1092 y=226>4810</text><text x=520 y=398>BASE 9500</text><text x=576 y=52>PEAK</text><text x=196 y=262 transform=\"rotate(-36.5 196 262)\">36.5°</text></g>";
    art += "<circle class=\"draw dim\" pathLength=1 style=\"animation-delay:1.9s\" cx=560 cy=60 r=14 /></svg>";
    // A small drone, seen from the front, checking the work.
    art += "<div class=drone><svg viewBox=\"0 0 120 50\" fill=none stroke=currentColor stroke-width=1.3><path d=\"M46 22h28l5 9H41ZM46 25L20 18M74 25l26-7M20 18v-5M100 18v-5M47 31l-5 12h-7M73 31l5 12h7\"/><circle cx=60 cy=36 r=4 /></svg><i style=\"left:2%\"></i><i style=\"left:68%\"></i></div>";
    let who = if first.is_empty() { "YOU".to_string() } else { first.to_uppercase() };
    art += &format!("<table class=block><tr><td colspan=2><small>TITLE</small>NEW TAB, GENERAL ARRANGEMENT<tr><td><small>DRAWN BY</small>{who}<td><small>DATE</small>{y}-{m:02}-{d:02}<tr><td><small>SCALE</small>1 : 1<td><small>SHEET</small>1 OF {}</table>", f.tabs.max(1));
    Page {
        art,
        hello: greet(core::hello(f.hour), first),
        above: "<p class=sub>All dimensions in metres unless noted. Measure twice, load once.</p>".into(),
        below: String::new(),
        hint: "Find a part".into(),
        style: String::new(),
        dark: true,
    }
}

fn gauge(name: &str, value: &str, part: f64, late: f64, red: (f64, f64)) -> String {
    let part = part.clamp(0.0, 1.0);
    let at = |p: f64, r: f64| {
        let a = (p * 240.0 - 210.0).to_radians();
        (100.0 + r * a.cos(), 100.0 + r * a.sin())
    };
    let mut ticks = String::new();
    for i in 0..=24 {
        let p = i as f64 / 24.0;
        let (a, b) = (at(p, 84.0), at(p, if i % 4 == 0 { 70.0 } else { 77.0 }));
        ticks += &format!("M{:.1} {:.1}L{:.1} {:.1}", a.0, a.1, b.0, b.1);
    }
    let (a, b) = (at(red.0, 88.0), at(red.1, 88.0));
    let big = i32::from((red.1 - red.0) * 240.0 > 180.0);
    format!(
        "<div class=gauge role=img aria-label=\"{name} {value}\"><svg viewBox=\"0 0 200 200\"><circle cx=100 cy=100 r=97 class=rim /><path class=red d=\"M{:.1} {:.1}A88 88 0 {big} 1 {:.1} {:.1}\"/><path class=ticks d=\"{ticks}\"/>\
         <text x=100 y=142 class=value>{value}</text><text x=100 y=164 class=name>{name}</text></svg>\
         <i class=needle style=\"--a:{:.1}deg;animation-delay:{late}s\"></i><i class=hub></i></div>",
        a.0, a.1, b.0, b.1, part * 240.0 - 120.0
    )
}

fn cockpit(s: &Settings, f: &Facts, first: &str) -> Page {
    let mb = f.memory as f64 / 1e6;
    let awake = f.tabs.saturating_sub(f.asleep);
    let mut above = String::from("<div class=panel>");
    above += &gauge("MEMORY", &core::megabytes(f.memory), mb / 1500.0, 0.1, (0.67, 1.0));
    above += "<div class=horizon role=img aria-label=\"Artificial horizon\"><div class=ball><svg viewBox=\"0 0 200 200\"><path fill=#2f7fc1 d=\"M-60-60H260V100H-60Z\"/><path fill=#7a4a22 d=\"M-60 100H260V260H-60Z\"/><path stroke=#fff stroke-width=2 fill=none d=\"M-60 100H260M80 80h40M88 60h24M80 120h40M88 140h24M76 40h48\"/></svg></div><svg class=wings viewBox=\"0 0 200 200\"><path fill=none stroke=#ffb01f stroke-width=5 d=\"M38 100h38l8 10M162 100h-38l-8 10\"/><circle cx=100 cy=100 r=4 fill=#ffb01f /></svg></div>";
    above += &match f.battery {
        Some((p, on)) => gauge(if on { "BATTERY" } else { "CHARGING" }, &format!("{p}%"), p as f64 / 100.0, 0.25, (0.0, 0.2)),
        None => gauge("TABS AWAKE", &awake.to_string(), awake as f64 / 12.0, 0.25, (0.8, 1.0)),
    };
    above += "</div><div class=lamps>";
    for (name, on) in [("ADS BLOCKED", s.ads_blocked), ("DARK SITES", s.dark), ("QUEUE", s.queue), ("LITE", s.lite), ("BACKUP", !s.backup_path.is_empty())] {
        above += &format!("<span class=\"{}\">{name}</span>", if on { "on" } else { "" });
    }
    above += "</div>";
    Page {
        art: String::new(),
        hello: format!("{}. {awake} up, {} asleep", if first.is_empty() { "Ready for departure".into() } else { format!("Ready for departure, {first}") }, f.asleep),
        above,
        below: String::new(),
        hint: "Enter destination".into(),
        style: String::new(),
        dark: true,
    }
}

fn blackboard(f: &Facts, first: &str) -> Page {
    let (name, formula) = EQUATIONS[f.day() as usize % EQUATIONS.len()];
    let art = "<div class=smear></div><svg class=pend viewBox=\"0 0 260 260\" fill=none stroke=currentColor><path d=\"M60 12h140M72 12l-8-9M92 12l-8-9M112 12l-8-9M132 12l-8-9M152 12l-8-9M172 12l-8-9M192 12l-8-9\"/><path stroke-dasharray=\"5 7\" d=\"M130 12V214M66 196Q130 236 194 196\" opacity=.6 /><text x=140 y=92>θ</text></svg>\
               <div class=bob><svg viewBox=\"0 0 60 220\"><path fill=none stroke=currentColor stroke-width=2 d=\"M30 0V186\"/><circle cx=30 cy=200 r=14 fill=currentColor /></svg></div><p class=period>T = 2π√(ℓ/g)</p>\
               <div class=tray><i></i><i></i><i></i></div>";
    Page {
        art: art.into(),
        hello: greet(core::hello(f.hour), first),
        above: format!("<div class=eq><p>{formula}</p><small>{name}</small></div>"),
        below: String::new(),
        hint: "What needs solving?".into(),
        style: String::new(),
        dark: true,
    }
}

// ---------------------------------------------------------------- choosing one

pub fn chooser(s: &Settings, dark: bool) -> String {
    let card = |t: Theme| {
        let c = t.colors(t.is_dark(dark), false);
        let r = t.round(1.0);
        let on = s.theme == t as u8;
        let font = t.fonts().map_or("inherit".to_string(), |f| format!("'{}'", f.0));
        let deco = match t {
            Theme::Blueprint => "background-image:linear-gradient(rgba(255,255,255,.1) 1px,transparent 1px),linear-gradient(90deg,rgba(255,255,255,.1) 1px,transparent 1px);background-size:12px 12px;",
            Theme::Chill => "background-image:linear-gradient(rgba(255,143,122,.05),rgba(255,143,122,.5));",
            Theme::Cool => "background-image:radial-gradient(rgba(128,128,128,.35) 1.5px,transparent 2px);background-size:10px 10px;",
            _ => "",
        };
        format!(
            "<a class=\"th{}\" href=\"peak://set/theme-{}\" aria-current={on}><span class=pv style=\"background:#{:06x}\">\
             <span style=\"background:#{:06x};border-radius:{:.0}px {:.0}px 0 0\"></span><span style=\"background-color:#{:06x};color:#{:06x};font-family:{font};{deco}\"><u style=\"background:#{:06x};border-radius:{:.0}px\"></u>Aa<s style=\"background:#{:06x};border-radius:{:.0}px\"></s></span></span>\
             <b>{}</b><small>{}</small></a>",
            if on { " on" } else { "" }, t as u8, c.strip, c.bar, 5.0 * r, 5.0 * r, c.bar, c.text, c.pill, 6.0 * r, c.accent, 6.0 * r, t.name(), t.about()
        )
    };
    let cards: String = theme::ALL.into_iter().map(card).collect();
    let mut night = format!("<a class=\"{}\" href=\"peak://set/night-99\">Same</a>", if s.theme_night.is_none() { "on" } else { "" });
    for t in theme::ALL {
        night += &format!("<a class=\"{}\" href=\"peak://set/night-{}\">{}</a>", if s.theme_night == Some(t as u8) { "on" } else { "" }, t as u8, t.name());
    }
    format!(
        "<div class=themes>{cards}</div><div class=card><div class=\"row tall\"><div><b>At night</b><small>A different theme from 7 pm to 6 am.</small></div><div class=\"pick many\">{night}</div></div>\
         <div class=row><div><b>Animations</b><small>Also off while the battery saver is on, or if macOS is set to reduce motion. Basic never moves.</small></div><a class=\"sw{}\" href=\"peak://set/motion\" role=switch aria-checked={} aria-label=Animations></a></div>\
         <div class=row><div><b>Jokes in the Cool theme</b><small>One per line. Swap them when they get old.</small></div><a class=btn href=\"peak://set/jokes\">Edit…</a></div></div>",
        if s.motion { " on" } else { "" }, s.motion
    ) + &if s.theme == Theme::Brainfuck as u8 || s.theme_night == Some(Theme::Brainfuck as u8) {
        format!("<div class=card style=\"margin-top:10px\"><div class=row><div><b>Keyboard mode</b><small>Only while the Brainfuck theme is on. Press f and every link gets letters: type them to click it. j and k scroll, ? shows the rest. YouTube, Gmail and a few others keep their own keys.</small></div><a class=\"sw{}\" href=\"peak://set/keys\" role=switch aria-checked={} aria-label=\"Keyboard mode\"></a></div></div>", if s.keys { " on" } else { "" }, s.keys)
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!((roman(2027).as_str(), roman(1994).as_str()), ("MMXXVII", "MCMXCIV"));
        assert_eq!([1, 2, 3, 11, 12, 13, 21, 30].map(ordinal), ["1st", "2nd", "3rd", "11th", "12th", "13th", "21st", "30th"]);
        let f = Facts { local: 1_798_761_600 + 3600, ..Default::default() }; // 1 January 2027
        assert_eq!((f.today(), f.weekday()), ((2027, 1, 1), "Friday"));
    }

    /// Writes the pieces of the website in docs: `PEAK_SITE=docs cargo test site`.
    #[test]
    fn site() {
        let Ok(dir) = std::env::var("PEAK_SITE") else { return };
        let pages = [("https://www.youtube.com/", "YouTube"), ("https://arxiv.org/", "arXiv"), ("https://github.com/", "GitHub"), ("https://en.wikipedia.org/", "Wikipedia"), ("https://mail.google.com/", "Gmail"), ("https://www.reddit.com/", "Reddit")]
            .map(|(u, t)| core::Page::new(u, t));
        let mut css = String::new();
        for t in theme::ALL {
            theme::set(t);
            // The website is always dark, and it's always late there.
            let dark = true;
            let day = crate::desk::sample(1_798_927_680);
            let f = Facts { desk: Some(&day), dark, hour: 22, memory: 196_000_000, asleep: 3, tabs: 7, battery: Some((64, true)), local: 1_798_927_680, bookmarks: &pages, ..Default::default() };
            let mut html = page(&Settings { backup_path: "x".into(), birds: false, city: "x".into(), ..Default::default() }, &f);
            // The real icons come from the browser. Here the letters stay.
            while let Some(i) = html.find("<img ") {
                let end = i + html[i..].find('>').unwrap() + 1;
                html.replace_range(i..end, "");
            }
            std::fs::write(format!("{dir}/demo/{}.html", t.key()), html).unwrap();
            let font = vars(t, dark).split("--font:").nth(1).unwrap().trim_end_matches('}').replace('"', "'");
            let bar = crate::look::tests::site_bar(dark);
            std::fs::write(format!("{dir}/demo/{}.svg", t.key()), bar.replacen("font-family=\"Inter,sans-serif\"", &format!("viewBox=\"0 0 1180 84\" font-family=\"{font}\""), 1)).unwrap();
            css += &vars(t, dark).replace("body[class]", &format!("[data-theme={}]", t.key()));
            css.push('\n');
        }
        std::fs::write(format!("{dir}/themes.css"), css).unwrap();
        theme::set(Theme::Standard);
    }

    #[test]
    fn every_theme() {
        for t in theme::ALL {
            theme::set(t);
            assert!(t == Theme::Basic || style(t).len() > style(Theme::Basic).len(), "{t:?} has no style");
            for dark in [true, false] {
                let f = Facts { dark, name: "<script>x".into(), jokes: "<script>hi\n# no\n".into(), hour: 23, ..Default::default() };
                let h = page(&Settings::default(), &f);
                assert!(!h.contains("<script>") && h.matches("<script").count() == usize::from(t != Theme::Basic || h.contains("pigeon")), "{t:?}");
                let none = page(&Settings { birds: false, ..Default::default() }, &f);
                assert!(!none.contains("<script") && none.contains("script-src 'none'"));
                assert!(h.contains("name=q") && h.contains("class=foot"));
                assert!(!h.to_lowercase().contains("<audio"));
            }
        }
        theme::set(Theme::Standard);
    }
}
