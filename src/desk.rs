//! What a new tab knows about your day, and the pages that go with it: clock,
//! weather and calendar, the mountain you climb by studying, earlier tabs, and
//! downloads. Mac and Windows share all of it, and only draw and fetch.

use crate::core::{self, escape, ico, shell, Page, Settings};
use crate::ics::{self, Event};
use crate::study;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const DAY: u64 = 86_400;
/// One colour for each account.
const COLORS: [u32; 8] = [0x3f86f5, 0xe8553f, 0x2dab66, 0xf0a31c, 0xa268e6, 0x12a3b4, 0xe0569c, 0x8f8a7a];
/// As high as Everest, in metres.
pub const TOP: f64 = 8849.0;

// ---------------------------------------------------------------- calendar and weather

/// A calendar you added. Its address is a secret, like a password that only reads.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Calendar {
    pub id: u64,
    pub name: String,
    pub url: String,
    pub color: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Weather {
    pub place: String,
    pub temp: f64,
    pub feels: f64,
    pub code: u32,
    pub day: bool,
    pub high: f64,
    pub low: f64,
    pub rain: Option<f64>,
}

/// What was fetched last, kept so that a new tab has something to show at once.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Kept {
    weather: Option<Weather>,
    weather_at: u64,
    events: Vec<Event>,
    /// Calendars that couldn't be read, and why.
    trouble: BTreeMap<u64, String>,
}

/// A town as the weather service knows it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Town {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

pub struct Update {
    weather: Option<Weather>,
    town: Option<Result<Town, String>>,
    /// Each calendar with its name and events, or what went wrong.
    calendars: Vec<(u64, Result<(String, Vec<Event>), String>)>,
}
static UPDATE: Mutex<Option<Update>> = Mutex::new(None);

/// Loads a page. The address goes in through a pipe, because other programs can
/// read the arguments of a command, and a calendar's address is a secret.
fn fetch(url: &str) -> Option<String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if !url.starts_with("https://") || url.contains(['"', '\\', '\n', '\r']) {
        return None;
    }
    let windows = std::env::var("SystemRoot").map(|r| format!("{r}\\System32\\curl.exe"));
    let mut c = Command::new(if cfg!(windows) { windows.unwrap_or("curl.exe".into()) } else { "/usr/bin/curl".into() });
    c.args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--max-time", "40", "--max-filesize", "30000000", "--config", "-"]);
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    let mut run = c.spawn().ok()?;
    writeln!(run.stdin.take()?, "url = \"{url}\"").ok()?;
    let out = run.wait_with_output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn find_town(text: &str) -> Option<Town> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let r = v["results"].get(0)?;
    let mut parts: Vec<&str> = vec![];
    for k in ["name", "admin1", "country"] {
        if let Some(p) = r[k].as_str().filter(|p| !p.is_empty() && !parts.contains(p)) {
            parts.push(p);
        }
    }
    Some(Town { name: parts.join(", "), lat: r["latitude"].as_f64()?, lon: r["longitude"].as_f64()? })
}

fn read_weather(text: &str, place: &str) -> Option<Weather> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let (now, day) = (&v["current"], &v["daily"]);
    let temp = now["temperature_2m"].as_f64()?;
    let first = |k: &str| day[k].get(0).and_then(|n| n.as_f64());
    Some(Weather {
        place: place.split(',').next().unwrap_or("").to_string(),
        temp,
        feels: now["apparent_temperature"].as_f64().unwrap_or(temp),
        code: now["weather_code"].as_u64().unwrap_or(0) as u32,
        day: now["is_day"].as_u64() != Some(0),
        high: first("temperature_2m_max").unwrap_or(temp),
        low: first("temperature_2m_min").unwrap_or(temp),
        rain: first("precipitation_probability_max"),
    })
}

/// The account that a Google calendar address belongs to.
fn owner(url: &str) -> String {
    url.split_once("/ical/").map_or(String::new(), |(_, r)| core::decode(r.split('/').next().unwrap_or("")))
}

/// What the WMO code of the weather means, and its picture.
fn sky(code: u32, day: bool) -> (&'static str, &'static str) {
    const SUN: &str = "<circle cx=12 cy=12 r=5 fill=#ffb627 /><path stroke=#ffb627 d=\"M12 1.5V4M12 20v2.5M1.5 12H4M20 12h2.5M4.6 4.6l1.8 1.8M17.6 17.6l1.8 1.8M4.6 19.4l1.8-1.8M17.6 6.4l1.8-1.8\"/>";
    const MOON: &str = "<path fill=#ffe08a d=\"M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z\"/>";
    const CLOUD: &str = "<path fill=#b9c6d3 d=\"M7 19a5 5 0 0 1-.5-10A6.5 6.5 0 0 1 19 10.5 4.3 4.3 0 0 1 18.5 19Z\"/>";
    const PART: &str = "<circle cx=9 cy=8 r=4.5 fill=#ffb627 /><path fill=#b9c6d3 d=\"M8 20a4.2 4.2 0 0 1-.4-8.4A5.5 5.5 0 0 1 18 13a3.6 3.6 0 0 1-.4 7Z\"/>";
    const RAIN: &str = "<path fill=#b9c6d3 d=\"M7 15a4.5 4.5 0 0 1-.5-9A6 6 0 0 1 18 7.500 3.800 3.800 0 0 1 17.500 15Z\"/><path stroke=#4da3ff d=\"M8 18l-1 3M12.500 18l-1 3M17 18l-1 3\"/>";
    const SNOW: &str = "<path fill=#b9c6d3 d=\"M7 15a4.5 4.5 0 0 1-.5-9A6 6 0 0 1 18 7.500 3.800 3.800 0 0 1 17.500 15Z\"/><g fill=#fff stroke=#8aa2b8 stroke-width=.6><circle cx=7.500 cy=19.500 r=1.500 /><circle cx=12 cy=21 r=1.500 /><circle cx=16.500 cy=19.500 r=1.500 /></g>";
    const STORM: &str = "<path fill=#93a3b3 d=\"M7 15a4.5 4.5 0 0 1-.5-9A6 6 0 0 1 18 7.500 3.800 3.800 0 0 1 17.500 15Z\"/><path fill=#ffb627 d=\"M12.500 13l-4 5.500h3L10.500 23l4.500-6h-3Z\"/>";
    const FOG: &str = "<path stroke=#b9c6d3 d=\"M4 7h16M6 11.500h14M4 16h13M8 20.500h11\"/>";
    match code {
        0 => ("Clear", if day { SUN } else { MOON }),
        1 => ("Mostly clear", if day { SUN } else { MOON }),
        2 => ("Partly cloudy", if day { PART } else { CLOUD }),
        3 => ("Cloudy", CLOUD),
        45 | 48 => ("Fog", FOG),
        51..=57 => ("Drizzle", RAIN),
        71..=77 | 85 | 86 => ("Snow", SNOW),
        95..=99 => ("Thunderstorm", STORM),
        80..=82 => ("Showers", RAIN),
        _ => ("Rain", RAIN),
    }
}

// ---------------------------------------------------------------- the mountain

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Neither,
    Study,
    Scroll,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Mountain {
    /// Metres climbed on earlier days.
    height: f64,
    peaks: u32,
    /// Seconds on each site, for the last days.
    days: BTreeMap<u64, BTreeMap<String, u32>>,
    /// The last day whose metres are in `height`.
    settled: u64,
    chosen: BTreeMap<String, Kind>,
}

/// What time on a page counts as. YouTube is a library and a rabbit hole, so it
/// is counted in three parts.
fn counts_as(url: &str, title: &str) -> Option<String> {
    let url = core::lasting(url);
    let host = core::site(&url)?;
    let path = url.split(['?', '#']).next().unwrap_or("");
    if path.to_lowercase().ends_with(".pdf") {
        return Some("PDFs".into());
    }
    if host == "youtube.com" || host.ends_with(".youtube.com") {
        if study::video_id(&url).is_none() || path.contains("/shorts") {
            return Some("YouTube, looking around".into());
        }
        let t = title.to_lowercase();
        let lesson = ["lecture", "tutorial", "nptel", "course", "lesson", "chapter", "physics", "maths", "mathematics", "calculus", "chemistry", "explained", "derivation", "theorem", "ocw", "jee", "gate ", "exam", "solution", "programming", "lec "];
        return Some(if lesson.iter().any(|w| t.contains(w)) { "YouTube lectures" } else { "YouTube videos" }.into());
    }
    Some(host)
}

fn usual(site: &str) -> Kind {
    const STUDY: [&str; 38] = [
        "PDFs", "YouTube lectures", "arxiv.org", "wikipedia.org", "scholar.google.com", "github.com", "stackoverflow.com", "stackexchange.com", "coursera.org", "edx.org",
        "khanacademy.org", "docs.google.com", "overleaf.com", "jstor.org", "researchgate.net", "sciencedirect.com", "springer.com", "nature.com", "aps.org", "iop.org",
        "wolframalpha.com", "geeksforgeeks.org", "leetcode.com", "hackerrank.com", "kaggle.com", "brilliant.org", "quizlet.com", "desmos.com", "geogebra.org", "classroom.google.com",
        "developer.mozilla.org", "doc.rust-lang.org", "docs.python.org", "libretexts.org", "physicsforums.com", "semanticscholar.org", "notion.so", "archive.org",
    ];
    const SCROLL: [&str; 20] = [
        "YouTube, looking around", "instagram.com", "facebook.com", "x.com", "twitter.com", "reddit.com", "tiktok.com", "netflix.com", "primevideo.com", "hotstar.com",
        "jiohotstar.com", "jiocinema.com", "twitch.tv", "pinterest.com", "snapchat.com", "9gag.com", "threads.net", "threads.com", "tumblr.com", "sonyliv.com",
    ];
    let is = |list: &[&str]| list.iter().any(|s| site == *s || site.strip_suffix(s).is_some_and(|r| r.ends_with('.')));
    let school = site.ends_with(".edu") || site.contains(".ac.") || site.contains(".edu.");
    if school || is(&STUDY) { Kind::Study } else if is(&SCROLL) { Kind::Scroll } else { Kind::Neither }
}

impl Mountain {
    fn kind(&self, site: &str) -> Kind {
        self.chosen.get(site).copied().unwrap_or_else(|| usual(site))
    }
    /// Seconds of study and of scrolling on a day.
    fn sums(&self, day: u64) -> (u32, u32) {
        let mut out = (0, 0);
        for (site, secs) in self.days.get(&day).into_iter().flatten() {
            match self.kind(site) {
                Kind::Study => out.0 += secs,
                Kind::Scroll => out.1 += secs,
                Kind::Neither => {}
            }
        }
        out
    }
    /// Two metres for each minute that study is ahead, and never down.
    fn gain(&self, day: u64) -> f64 {
        let (study, scroll) = self.sums(day);
        (f64::from(study.saturating_sub(scroll)) / 30.0).min(300.0)
    }
    fn count(&mut self, url: &str, title: &str, local: u64) {
        let today = local / DAY;
        self.settle(today);
        if let Some(site) = counts_as(url, title) {
            let sites = self.days.entry(today).or_default();
            if sites.len() < 300 || sites.contains_key(&site) {
                *sites.entry(site).or_default() += 1;
            }
        }
    }
    fn settle(&mut self, today: u64) {
        if self.settled >= today {
            return;
        }
        let done: Vec<u64> = self.days.keys().copied().filter(|d| *d < today && *d >= self.settled).collect();
        for d in done {
            self.height += self.gain(d);
        }
        while self.height >= TOP {
            self.height -= TOP;
            self.peaks += 1;
        }
        self.settled = today;
        self.days.retain(|d, _| d + 21 > today);
    }
    pub fn metres(&self, today: u64) -> f64 {
        // The day before may not be settled yet.
        let late: f64 = self.days.keys().filter(|d| **d >= self.settled && **d < today).map(|d| self.gain(*d)).sum();
        (self.height + late + self.gain(today)).min(TOP)
    }
    /// How big to draw it, from a hill to the whole mountain.
    pub fn size(&self, today: u64) -> f64 {
        0.4 + 0.6 * (self.metres(today) / TOP).sqrt()
    }
}

// ---------------------------------------------------------------- earlier tabs

/// The tabs at one time: places in the list of pages, and the one on screen.
#[derive(Clone, Debug, Default, PartialEq)]
struct Moment {
    time: u64,
    front: usize,
    tabs: Vec<usize>,
}

/// One day of tabs. In its file each page is written once, and each moment only
/// says which of them were open.
#[derive(Default)]
struct Past {
    day: u64,
    pages: Vec<(String, String)>,
    last: Moment,
    moments: Vec<Moment>,
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ").trim().chars().take(160).collect()
}

impl Past {
    fn read(text: &str, day: u64) -> Past {
        let mut p = Past { day, ..Default::default() };
        for l in text.lines() {
            let mut part = l.split('\t');
            match (part.next(), part.next(), part.next(), part.next()) {
                (Some("P"), Some(url), Some(title), _) => p.pages.push((url.into(), title.into())),
                (Some("T"), Some(time), Some(front), Some(tabs)) => {
                    let tabs: Vec<usize> = tabs.split(',').filter_map(|n| n.parse().ok()).filter(|n| *n < p.pages.len()).collect();
                    if let (Ok(time), false) = (time.parse(), tabs.is_empty()) {
                        p.moments.push(Moment { time, front: front.parse().unwrap_or(0), tabs });
                    }
                }
                _ => {}
            }
        }
        p.last = p.moments.last().cloned().unwrap_or_default();
        p
    }

    /// The lines to add for the tabs that are open now, if they changed.
    fn note(&mut self, tabs: &[Page], front: usize, local: u64) -> Option<String> {
        let mut out = String::new();
        let mut now = Moment { time: local, front: 0, tabs: vec![] };
        for (i, t) in tabs.iter().enumerate().filter(|(_, t)| core::is_web(&t.url)).take(200) {
            let (url, title) = (core::lasting(&t.url), clean(&t.title));
            if url.contains(['\t', '\n']) || url.len() > 2000 {
                continue;
            }
            // A page gets a new line when its title is known at last.
            let at = self.pages.iter().rposition(|p| p.0 == url).filter(|p| title.is_empty() || !self.pages[*p].1.is_empty());
            let at = at.unwrap_or_else(|| {
                out += &format!("P\t{url}\t{title}\n");
                self.pages.push((url, title));
                self.pages.len() - 1
            });
            if i == front {
                now.front = at;
            }
            now.tabs.push(at);
        }
        if now.tabs.is_empty() || now.tabs == self.last.tabs {
            return None;
        }
        let list = now.tabs.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        out += &format!("T\t{local}\t{}\t{list}\n", now.front);
        self.last = now.clone();
        self.moments.push(now);
        Some(out)
    }
}

fn day_name(day: u64, today: u64) -> String {
    let (_, m, d) = ics::date(day as i64);
    match today.saturating_sub(day) {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        _ => format!("{} {d} {}", &ics::WEEK[ics::weekday(day as i64) as usize][..3], &study::month(m)[..3]),
    }
}

// ---------------------------------------------------------------- downloads

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum Stage {
    #[default]
    Running,
    Paused,
    /// Stopped because Peak was closed. It goes on at the next start.
    Waiting,
    Done,
    Failed(String),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Down {
    pub id: u64,
    pub name: String,
    pub path: PathBuf,
    pub url: String,
    pub got: u64,
    /// 0 when the server didn't say.
    pub total: u64,
    pub stage: Stage,
    pub time: u64,
    #[serde(skip)]
    pub private: bool,
    #[serde(skip)]
    speed: f64,
}

impl Down {
    pub fn on(&self) -> bool {
        self.stage == Stage::Running
    }
}

fn size(bytes: u64) -> String {
    let b = bytes as f64;
    match bytes {
        0..=999 => format!("{bytes} bytes"),
        1000..=999_999 => format!("{:.0} kB", b / 1e3),
        1_000_000..=999_999_999 => format!("{:.1} MB", b / 1e6),
        _ => format!("{:.2} GB", b / 1e9),
    }
}

fn spell(secs: u64) -> String {
    match secs {
        0..=59 => format!("{secs} s"),
        60..=3599 => format!("{} min", (secs + 30) / 60),
        _ => format!("{} h {} min", secs / 3600, secs % 3600 / 60),
    }
}

/// Files that can only be looked at. Programs are shown in their folder instead,
/// where the system warns you before it runs one.
fn harmless(p: &Path) -> bool {
    let end = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    ["pdf", "png", "jpg", "jpeg", "gif", "webp", "heic", "txt", "md", "csv", "mp3", "m4a", "wav", "flac", "mp4", "mov", "mkv", "webm", "epub", "docx", "xlsx", "pptx"].contains(&end.as_str())
}

fn downs_html(list: &[Down]) -> String {
    if list.is_empty() {
        return "<p class=empty>Nothing yet. Files you download land in your Downloads folder and show up here.</p>".into();
    }
    let mut out = String::from("<div class=card>");
    for d in list.iter().rev() {
        let id = d.id;
        let of = if d.total > 0 { format!("{} of {}", size(d.got), size(d.total)) } else { size(d.got) };
        let button = |what: &str, label: &str| format!("<a class=btn href=\"peak://set/dl-{what}-{id}\">{label}</a>");
        let (mut note, buttons) = match &d.stage {
            Stage::Running => {
                let left = if d.total > d.got && d.speed > 1000.0 { format!(", {} left", spell(((d.total - d.got) as f64 / d.speed) as u64)) } else { String::new() };
                let speed = if d.speed > 1000.0 { format!(", {}/s", size(d.speed as u64)) } else { String::new() };
                (format!("{of}{speed}{left}"), button("pause", "Pause") + &button("stop", "Cancel"))
            }
            Stage::Paused => (format!("Paused at {of}"), button("resume", "Resume") + &button("stop", "Cancel")),
            Stage::Waiting => (format!("Waiting at {of}"), button("resume", "Resume") + &button("stop", "Cancel")),
            Stage::Done => {
                let open = if harmless(&d.path) { button("open", "Open") } else { String::new() };
                (format!("{}, {}", size(d.got.max(d.total)), core::ago(d.time)), open + &button("show", "Show in folder") + &button("forget", "Remove from list"))
            }
            Stage::Failed(why) => (format!("{} at {of}", if why.is_empty() { "Stopped" } else { why }), button("resume", "Try again") + &button("forget", "Remove from list")),
        };
        if let Some(h) = core::site(&d.url) {
            note += &format!(", from {h}");
        }
        let part = if d.total > 0 { (d.got as f64 / d.total as f64 * 100.0).min(100.0) } else { 0.0 };
        let bar = match d.stage {
            Stage::Done | Stage::Failed(_) => String::new(),
            _ => format!("<div class=\"load{}{}\"><i style=\"width:{part:.1}%\"></i></div>", if d.total == 0 { " unknown" } else { "" }, if d.on() { "" } else { " held" }),
        };
        out += &format!("<div class=\"row down\"><div class=grow><b>{}</b><small>{}</small>{bar}</div><div class=acts>{buttons}</div></div>", escape(&d.name), escape(&note));
    }
    out + "</div>"
}

// ---------------------------------------------------------------- all of it

#[derive(Default)]
pub struct Desk {
    dir: PathBuf,
    calendars: Vec<Calendar>,
    kept: Kept,
    pub mountain: Mountain,
    past: Past,
    past_checked: u64,
    pub downs: Vec<Down>,
    fetched: u64,
    fetching: bool,
    /// What to say about the form that was just sent.
    note: String,
    /// The last thing put on the page that is open, so it isn't sent twice.
    shown: u64,
    changed: bool,
    seconds: u32,
    /// A download ended and nobody has looked yet.
    pub news: bool,
}

/// What the app should do after a button was pressed.
#[derive(Debug, PartialEq)]
pub enum Then {
    /// Not one of these buttons.
    Other,
    Redraw,
    Open(Vec<Page>),
    Down(String, u64),
    /// A setting changed in a way that the app keeps.
    Say(&'static str),
}

pub struct Now<'a> {
    pub local: u64,
    pub utc: u64,
    /// The page in front, if someone is there to see it.
    pub page: Option<(&'a str, &'a str)>,
}

fn write_private(path: &Path, text: &str) {
    let tmp = path.with_extension("tmp");
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    if o.open(&tmp).and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes())).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

impl Desk {
    pub fn load(dir: &Path, local: u64) -> Desk {
        let mut downs: Vec<Down> = core::load(&dir.join("downloads.json"));
        for d in &mut downs {
            // Peak ended without saying goodbye.
            if d.on() {
                d.stage = Stage::Waiting;
            }
        }
        let day = local / DAY;
        let past = Past::read(&std::fs::read_to_string(Self::past_file(dir, day)).unwrap_or_default(), day);
        Desk { dir: dir.into(), calendars: core::load(&dir.join("calendars.json")), kept: core::load(&dir.join("day.json")), mountain: core::load(&dir.join("mountain.json")), past, downs, ..Default::default() }
    }

    fn past_file(dir: &Path, day: u64) -> PathBuf {
        let (y, m, d) = ics::date(day as i64);
        dir.join("past").join(format!("{y}-{m:02}-{d:02}.txt"))
    }

    fn save_calendars(&self) {
        write_private(&self.dir.join("calendars.json"), &core::json(&self.calendars));
    }

    pub fn save(&mut self) {
        if std::mem::take(&mut self.changed) {
            core::save(&self.dir.join("mountain.json"), &self.mountain);
        }
    }
    pub fn save_downs(&mut self) {
        let extra = self.downs.len().saturating_sub(100);
        self.downs.drain(..extra);
        core::save(&self.dir.join("downloads.json"), &self.downs.iter().filter(|d| !d.private).collect::<Vec<_>>());
    }

    /// Once a second.
    pub fn tick(&mut self, s: &Settings, now: &Now, local: fn(i64) -> i64) {
        if let Some((url, title)) = now.page {
            if s.mountain && core::is_web(url) {
                self.mountain.count(url, title, now.local);
                self.seconds += 1;
                self.changed |= self.seconds % 20 == 0;
            }
        }
        let looking = now.page.is_some_and(|p| p.0.trim_end_matches('/') == core::START);
        let old = now.utc.saturating_sub(self.fetched) > if looking { 600 } else { 3600 };
        // Only when a new tab is in front, or nobody would see it.
        if s.day && old && looking && !self.fetching && (!self.calendars.is_empty() || !s.city.is_empty()) {
            self.refresh(s, local);
        }
    }

    pub fn refresh(&mut self, s: &Settings, local: fn(i64) -> i64) {
        self.fetching = true;
        self.fetched = core::now();
        let (calendars, city, town) = (self.calendars.clone(), s.city.clone(), s.town.clone());
        std::thread::spawn(move || {
            let mut town = town;
            let mut found = None;
            if town.is_none() && !city.is_empty() {
                let answer = fetch(&format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json", core::encode(&city)));
                found = Some(match answer {
                    None => Err(String::new()),
                    Some(t) => find_town(&t).ok_or(format!("No place called {city} was found")),
                });
                town = found.as_ref().and_then(|t| t.as_ref().ok().cloned());
            }
            let weather = town.and_then(|t| {
                let url = format!("https://api.open-meteo.com/v1/forecast?latitude={:.2}&longitude={:.2}&current=temperature_2m,apparent_temperature,weather_code,is_day&daily=temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&forecast_days=1", t.lat, t.lon);
                read_weather(&fetch(&url)?, &t.name)
            });
            let now = core::now() as i64;
            let calendars = calendars
                .into_iter()
                .map(|c| {
                    let got = fetch(&c.url).ok_or("It can't be reached. Check your internet, or whether the address was reset.".to_string()).and_then(|t| {
                        ics::read(&t, &owner(&c.url), now, now + 120 * 86_400, &local).ok_or("That address isn't a calendar.".to_string())
                    });
                    (c.id, got.map(|(n, mut e)| { e.truncate(40); (n, e) }))
                })
                .collect();
            if let Ok(mut u) = UPDATE.lock() {
                *u = Some(Update { weather, town: found, calendars });
            }
        });
    }

    /// Takes in what was fetched. True when there was something.
    pub fn take(&mut self, s: &mut Settings) -> bool {
        let Some(u) = UPDATE.lock().ok().and_then(|mut u| u.take()) else { return false };
        self.fetching = false;
        self.apply(u, s);
        write_private(&self.dir.join("day.json"), &core::json(&self.kept));
        self.save_calendars();
        true
    }

    fn apply(&mut self, u: Update, s: &mut Settings) {
        match u.town {
            Some(Ok(t)) => s.town = Some(t),
            Some(Err(why)) if !why.is_empty() => {
                self.note = why;
                s.city.clear();
            }
            _ => {}
        }
        if let Some(w) = u.weather {
            (self.kept.weather, self.kept.weather_at) = (Some(w), core::now());
        }
        let ids: Vec<u64> = self.calendars.iter().map(|c| c.id).collect();
        self.kept.trouble.retain(|id, _| ids.contains(id));
        for (id, got) in u.calendars {
            let Some(c) = self.calendars.iter_mut().find(|c| c.id == id) else { continue };
            match got {
                Err(why) => {
                    // What is known stays. It's better than nothing.
                    self.kept.trouble.insert(id, why);
                }
                Ok((name, events)) => {
                    self.kept.trouble.remove(&id);
                    if c.name.is_empty() {
                        let own = owner(&c.url);
                        c.name = if own.contains('@') && !own.contains("calendar.google.com") { own } else if name.is_empty() { format!("Calendar {id}") } else { name };
                    }
                    // Take this calendar out of what there was, and put the new in.
                    for e in &mut self.kept.events {
                        e.from.retain(|f| *f != id);
                    }
                    for e in events {
                        // An invitation is in two calendars, but it happens once.
                        match self.kept.events.iter_mut().find(|k| !k.uid.is_empty() && k.uid == e.uid && k.start == e.start) {
                            Some(k) if k.from.is_empty() => *k = Event { from: vec![id], ..e },
                            Some(k) => k.from.push(id),
                            None => self.kept.events.push(Event { from: vec![id], ..e }),
                        }
                    }
                }
            }
        }
        self.kept.events.retain(|e| !e.from.is_empty());
        self.kept.events.sort_by(|a, b| (a.start, !a.whole_day, &a.title).cmp(&(b.start, !b.whole_day, &b.title)));
    }

    fn color(&self, id: u64) -> u32 {
        self.calendars.iter().find(|c| c.id == id).map_or(0x888888, |c| COLORS[c.color % COLORS.len()])
    }

    // ------------------------------------------------ the new tab

    /// Left of the search box: time, date, weather and the mountain.
    pub fn left(&self, s: &Settings, local: u64) -> String {
        let (_, m, d) = ics::date((local / DAY) as i64);
        let time = ics::clock(local as i64, s.clock24);
        // On the hour the minutes still show here.
        let (digits, half) = time.split_once(' ').unwrap_or((&time, ""));
        let digits = if digits.contains(':') { digits.to_string() } else { format!("{digits}:00") };
        let mut out = format!("<p class=clock>{digits}<small>{half}</small></p><p class=date><b>{}</b>{d} {}</p>", ics::WEEK[ics::weekday((local / DAY) as i64) as usize], study::month(m));
        let fresh = core::now().saturating_sub(self.kept.weather_at) < 3 * 3600;
        if let Some(w) = self.kept.weather.as_ref().filter(|_| fresh && !s.city.is_empty()) {
            let (word, art) = sky(w.code, w.day);
            let t = |c: f64| format!("{:.0}°", if s.fahrenheit { c * 1.8 + 32.0 } else { c }).replace("-0°", "0°");
            let feels = if (w.feels - w.temp).abs() >= 2.0 { format!(", feels {}", t(w.feels)) } else { String::new() };
            let rain = w.rain.filter(|r| *r >= 20.0).map_or(String::new(), |r| format!(", rain {r:.0}%"));
            out += &format!("<div class=sky><svg viewBox=\"0 0 24 24\" fill=none stroke-width=2 stroke-linecap=round aria-hidden=true>{art}</svg><p><b>{} {word}</b><small>{}, {} to {}{feels}{rain}</small></p></div>", t(w.temp), escape(&w.place), t(w.low), t(w.high));
        } else if s.city.is_empty() {
            out += &format!("<p class=add><a href=\"{}#day\">Add your town for the weather</a></p>", core::SETTINGS);
        }
        if s.mountain {
            let today = local / DAY;
            let gain = self.mountain.gain(today);
            let note = if gain >= 1.0 { format!("+{gain:.0} m today") } else { "Study to climb".into() };
            out += &format!("<a class=climb href=\"{}\"><b>{} m</b><small>{note}</small></a>", core::MOUNTAIN, thousands(self.mountain.metres(today)));
        }
        out
    }

    /// On the right: the next five things.
    pub fn right(&self, s: &Settings, local: u64) -> String {
        if self.calendars.is_empty() {
            return format!("<h2>Your calendar</h2><p class=add><a href=\"{}#day\">Add a calendar</a> to see the next five things here. More than one account is fine.</p>", core::SETTINGS);
        }
        let list: Vec<&Event> = self.kept.events.iter().filter(|e| e.until > local as i64).take(5).collect();
        let mut out = String::from("<h2>Coming up</h2>");
        if list.is_empty() {
            out += if self.kept.trouble.is_empty() && self.fetching { "<p class=add>Looking…</p>" } else { "<p class=add>Nothing planned. Suspicious.</p>" };
        }
        out += "<ol>";
        for e in list {
            let colors: Vec<String> = e.from.iter().map(|f| format!("#{:06x}", self.color(*f))).collect();
            let bar = if colors.len() == 1 { colors[0].clone() } else {
                let n = 100.0 / colors.len() as f64;
                format!("linear-gradient({})", colors.iter().enumerate().map(|(i, c)| format!("{c} {:.0}% {:.0}%", i as f64 * n, (i + 1) as f64 * n)).collect::<Vec<_>>().join(","))
            };
            let names: Vec<&str> = e.from.iter().filter_map(|f| self.calendars.iter().find(|c| c.id == *f)).map(|c| c.name.as_str()).collect();
            let place = if e.place.is_empty() || e.place.starts_with("http") { String::new() } else { format!("<small>{}</small>", escape(&e.place)) };
            let call = if e.call.is_empty() { String::new() } else { format!("<a href=\"{}\">Join call</a>", escape(&e.call)) };
            let soon = e.at <= local as i64 || e.at - local as i64 <= 3600 && !e.whole_day;
            out += &format!("<li{} style=\"--c:{bar}\" title=\"{}\"><b>{}</b><small>{}</small>{place}{call}</li>", if soon { " class=soon" } else { "" }, escape(&names.join(", ")), escape(&e.title), ics::spoken(e, local as i64, s.clock24));
        }
        out += "</ol>";
        if self.calendars.len() > 1 {
            out += "<p class=who>";
            for c in &self.calendars {
                out += &format!("<span><i style=\"background:#{:06x}\"></i>{}</span>", COLORS[c.color % COLORS.len()], escape(&c.name));
            }
            out += "</p>";
        }
        if !self.kept.trouble.is_empty() {
            out += &format!("<p class=add><a href=\"{}#day\">A calendar couldn't be updated</a></p>", core::SETTINGS);
        }
        out
    }

    /// The script that brings the open page up to date, when something on it changed.
    pub fn freshen(&mut self, tab: u64, url: &str, s: &Settings, local: u64) -> Option<String> {
        use std::hash::{Hash, Hasher};
        let parts: Vec<(&str, String)> = match url.split(['?', '#']).next().unwrap_or("").trim_end_matches('/') {
            core::START if s.day => vec![("dayl", self.left(s, local)), ("dayr", self.right(s, local))],
            core::DOWNLOADS => {
                self.news = false;
                vec![("downs", downs_html(&self.downs))]
            }
            _ => return None,
        };
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (tab, url, &parts).hash(&mut h);
        let now = h.finish();
        if std::mem::replace(&mut self.shown, now) == now {
            return None;
        }
        // Only these pages have these parts, so a website never gets to see this.
        Some(parts.iter().map(|(id, html)| format!("if(location.protocol==='peak:'){{const e=document.getElementById('{id}');if(e)e.innerHTML={}}}", core::json(html))).collect())
    }

    // ------------------------------------------------ earlier tabs

    /// Remembers which tabs are open, at most once every two minutes.
    pub fn remember(&mut self, s: &Settings, tabs: &[Page], front: usize, local: u64) {
        if !s.past || local < self.past_checked + 120 && local >= self.past_checked {
            return;
        }
        self.past_checked = local;
        let day = local / DAY;
        if self.past.day != day {
            self.past = Past { day, ..Default::default() };
        }
        let file = Self::past_file(&self.dir, day);
        if let Some(lines) = self.past.note(tabs, front, local) {
            let _ = std::fs::create_dir_all(self.dir.join("past"));
            let old = std::fs::read_to_string(&file).unwrap_or_default();
            write_private(&file, &(old + &lines));
            // A month is enough.
            for (d, path) in self.days_kept() {
                if d + 31 < day {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
    }

    fn days_kept(&self) -> Vec<(u64, PathBuf)> {
        let files = std::fs::read_dir(self.dir.join("past")).into_iter().flatten().flatten();
        let mut list: Vec<(u64, PathBuf)> = files
            .filter_map(|f| {
                let name = f.file_name().to_string_lossy().into_owned();
                Some((day_from(name.strip_suffix(".txt")?)?, f.path()))
            })
            .collect();
        list.sort();
        list
    }

    fn read_day(&self, day: u64) -> Past {
        Past::read(&std::fs::read_to_string(Self::past_file(&self.dir, day)).unwrap_or_default(), day)
    }

    fn tabs_at(&self, time: u64) -> Vec<Page> {
        let p = self.read_day(time / DAY);
        let m = p.moments.iter().rev().find(|m| m.time <= time);
        m.map_or(vec![], |m| m.tabs.iter().map(|i| Page::new(&p.pages[*i].0, &p.pages[*i].1)).collect())
    }

    /// Forgets where you have been.
    pub fn clear(&mut self) {
        let _ = std::fs::remove_dir_all(self.dir.join("past"));
        self.past = Past { day: self.past.day, ..Default::default() };
        self.downs.retain(|d| !matches!(d.stage, Stage::Done | Stage::Failed(_)));
        self.mountain.days.clear();
        self.changed = true;
        self.save();
        self.save_downs();
    }

    // ------------------------------------------------ pages

    pub fn page(&self, name: &str, query: &str, s: &Settings, class: &str, local: u64) -> Option<String> {
        Some(match name {
            "downloads" => shell("Downloads", class, "", &format!("<main><h1>Downloads</h1><div id=downs>{}</div></main>", downs_html(&self.downs))),
            "time-travel" => self.past_page(query, s, class, local),
            "mountain" => self.mountain_page(s, class, local),
            _ => return None,
        })
    }

    fn past_page(&self, query: &str, s: &Settings, class: &str, local: u64) -> String {
        let kept = self.days_kept();
        let today = local / DAY;
        let day = day_from(query).filter(|d| kept.iter().any(|k| k.0 == *d)).or(kept.last().map(|k| k.0)).unwrap_or(today);
        let head = "<h1>Time travel</h1><p class=empty>Drag to a time and see the tabs you had open then. Kept on this computer for a month, without private tabs.</p>";
        let p = self.read_day(day);
        if p.moments.is_empty() {
            let why = if s.past { "Nothing to go back to yet. Peak takes a note whenever your open tabs change, so come back in a while." } else { "This is turned off in Settings." };
            return shell("Time travel", class, "", &format!("<main>{head}<p class=empty>{why}</p></main>"));
        }
        let days: String = kept.iter().rev().take(31).map(|(d, _)| {
            let (y, m, dd) = ics::date(*d as i64);
            format!("<a class=\"{}\" href=\"{}?q={y}-{m:02}-{dd:02}\">{}</a>", if *d == day { "on" } else { "" }, core::PAST, day_name(*d, today))
        }).collect();
        // Every page once. The script only says which ones were open.
        let used: std::collections::BTreeSet<usize> = p.moments.iter().flat_map(|m| m.tabs.iter().copied()).collect();
        let last = &p.moments[p.moments.len() - 1];
        let rows: String = used.iter().map(|i| {
            let (url, title) = &p.pages[*i];
            let site = core::site(url).unwrap_or_default();
            format!("<li data-n={i}{}><a href=\"{}\">{}<b>{}</b><span>{}</span></a></li>", if last.tabs.contains(i) { "" } else { " hidden" }, escape(url), ico(url), escape(if title.is_empty() { url } else { title }), escape(&site))
        }).collect();
        let minute = |m: &Moment| (m.time % DAY) / 60;
        let data = core::json(&p.moments.iter().map(|m| (m.time, minute(m), m.front, &m.tabs)).collect::<Vec<_>>()).replace('<', "\\u003c");
        let (from, to) = (minute(&p.moments[0]), if day == today { (local % DAY) / 60 } else { 1439 }.max(minute(last)));
        let ticks: String = p.moments.iter().map(|m| format!("<i style=\"left:{:.2}%\"></i>", (minute(m) - from.min(minute(m))) as f64 / (to - from).max(1) as f64 * 100.0)).collect();
        let pass = core::mark(&format!("{}{:?}", core::now(), std::time::Instant::now()));
        let script = format!(
            "const M={data},H={},$=q=>document.querySelector(q),r=$('#at'),ul=$('.list');\
             const say=m=>{{const h=m/60|0,n=String(m%60).padStart(2,'0');return H?String(h).padStart(2,'0')+':'+n:(h%12||12)+':'+n+(h<12?' am':' pm')}};\
             const go=()=>{{const m=+r.value;let k=M[0];for(const x of M)if(x[1]<=m)k=x;\
             $('.when').textContent=say(m);$('.many').textContent=k[3].length+(k[3].length===1?' tab':' tabs');r.setAttribute('aria-valuetext',say(m));\
             const on=new Map(k[3].map((n,i)=>[n,i]));\
             for(const li of [...ul.children].sort((a,b)=>(on.get(+a.dataset.n)??1e9)-(on.get(+b.dataset.n)??1e9))){{const n=+li.dataset.n;li.hidden=!on.has(n);li.classList.toggle('front',n===k[2]);ul.append(li)}}\
             $('#all').href='peak://set/travel-'+k[0]}};r.addEventListener('input',go);go();",
            s.clock24
        );
        let body = format!(
            "<main class=past>{head}<div class=\"pick many-days\">{days}</div><div class=dial><p class=when>{}</p><p class=many>{} tabs</p></div>\
             <div class=track>{ticks}<input id=at type=range min={from} max={to} value={} aria-label=\"Time of day\"></div>\
             <p><a class=btn id=all href=\"peak://set/travel-{}\">Open these tabs</a> <span class=empty>Your tabs now stay open. The old ones arrive asleep.</span></p>\
             <ul class=list>{rows}</ul></main><script nonce={pass}>{script}</script>",
            ics::clock((to * 60) as i64, s.clock24), last.tabs.len(), to, last.time
        );
        shell("Time travel", class, &format!("script-src 'nonce-{pass}'"), &body)
    }

    fn mountain_page(&self, s: &Settings, class: &str, local: u64) -> String {
        let m = &self.mountain;
        let today = local / DAY;
        let (up, part) = (m.metres(today), m.metres(today) / TOP);
        // The path up, as points from the foot to the summit.
        const PATH: [(f64, f64); 9] = [(70.0, 330.0), (170.0, 282.0), (235.0, 300.0), (318.0, 222.0), (372.0, 236.0), (430.0, 150.0), (468.0, 158.0), (505.0, 92.0), (540.0, 44.0)];
        let at = part * (PATH.len() - 1) as f64;
        let i = (at as usize).min(PATH.len() - 2);
        let (a, b, t) = (PATH[i], PATH[i + 1], at - i as f64);
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let line = |list: &[(f64, f64)]| list.iter().enumerate().map(|(i, p)| format!("{}{:.0} {:.0}", if i == 0 { "M" } else { "L" }, p.0, p.1)).collect::<String>();
        let mut gone = PATH[..=i].to_vec();
        gone.push((x, y));
        let camps: String = [(2000.0, "Treeline"), (5364.0, "Base camp"), (7900.0, "Death zone")].iter().map(|(h, name)| {
            let y = 330.0 - h / TOP * 286.0;
            format!("<path class=level d=\"M640 {y:.0}H1000\"/><text x=1000 y={:.0} text-anchor=end>{name}, {} m</text>", y - 6.0, thousands(*h))
        }).collect();
        let art = format!(
            "<svg class=hike viewBox=\"0 0 1000 360\" role=img aria-label=\"You are at {up:.0} metres\"><path class=far d=\"M0 350L150 210 260 280 420 150 560 250 700 170 860 270 1000 200V350Z\"/>{camps}\
             <path class=rock d=\"M20 350L170 280 235 298 318 220 372 234 430 148 468 156 505 90 540 42 590 110 628 150 660 220 740 262 800 350Z\"/><path class=snow d=\"M540 42L505 90 486 124 512 112 528 138 548 108 566 130 580 104 590 110Z\"/>\
             <path class=way d=\"{}\"/><path class=done d=\"{}\"/><g transform=\"translate({x:.0} {y:.0})\"><circle r=9 class=me /><path class=pole d=\"M0-9V-34M0-34L20-27 0-20\"/></g></svg>",
            line(&PATH), line(&gone)
        );
        let (study, scroll) = m.sums(today);
        let most = (0..14).map(|d| m.sums(today.saturating_sub(d))).map(|(a, b)| a.max(b)).max().unwrap_or(0).max(1800);
        let bars: String = (0..14).rev().map(|ago| {
            let d = today - ago;
            let (a, b) = m.sums(d);
            let h = |v: u32| f64::from(v) / f64::from(most) * 100.0;
            format!("<div title=\"{}: {} studying, {} scrolling\"><span><i class=st style=\"height:{:.0}%\"></i><i class=sc style=\"height:{:.0}%\"></i></span><small>{}</small></div>", day_name(d, today), spell(a.into()), spell(b.into()), h(a), h(b), &ics::WEEK[ics::weekday(d as i64) as usize][..2])
        }).collect();
        let mut sites: BTreeMap<&str, u32> = BTreeMap::new();
        for d in today.saturating_sub(6)..=today {
            for (site, secs) in m.days.get(&d).into_iter().flatten() {
                *sites.entry(site).or_default() += secs;
            }
        }
        let mut sites: Vec<_> = sites.into_iter().filter(|s| s.1 >= 60).collect();
        sites.sort_by_key(|s| std::cmp::Reverse(s.1));
        let rows: String = sites.iter().take(25).map(|(site, secs)| {
            let now = m.kind(site);
            let links: String = [("Study", Kind::Study, 1), ("Neither", Kind::Neither, 0), ("Scrolling", Kind::Scroll, 2)].iter().map(|(n, k, v)| format!("<a class=\"{}\" href=\"peak://set/kind{v}-{}\">{n}</a>", if *k == now { "on" } else { "" }, core::encode(site))).collect();
            format!("<div class=row><div class=grow><b>{}</b><small>{} this week</small></div><div class=pick>{links}</div></div>", escape(site), spell((*secs).into()))
        }).collect();
        let rows = if rows.is_empty() { "<div class=row><div><b>Nothing counted yet</b><small>Sites show up here once you've spent a minute on them.</small></div></div>".into() } else { rows };
        let say = match (study, scroll) {
            (0, 0) => "Nobody has moved today. The mountain is patient.".to_string(),
            (a, b) if a > b => format!("{} studying, {} scrolling. {:.0} m up today.", spell(a.into()), spell(b.into()), m.gain(today)),
            (a, b) => format!("{} studying, {} scrolling. Study {} more and you start to climb.", spell(a.into()), spell(b.into()), spell(u64::from(b - a) + 60)),
        };
        let peaks = match m.peaks { 0 => String::new(), 1 => " You've been to the top once.".into(), n => format!(" You've been to the top {n} times.") };
        let off = if s.mountain { "" } else { "<p class=empty>Counting is turned off in Settings.</p>" };
        shell("Your mountain", class, "", &format!(
            "<main class=mount><h1>{} m</h1><p class=empty>{say}{peaks}</p>{off}{art}<h2>Two weeks</h2><div class=\"card bars\">{bars}</div><p class=empty><i class=\"key st\"></i>Studying <i class=\"key sc\"></i>Scrolling. Each minute that studying is ahead is worth 2 m, up to 300 m a day. Bad days cost nothing.</p>\
             <h2>What counts as what</h2><div class=card>{rows}</div><p class=empty>Time counts while a page is in front and you're there. It's kept on this computer and never sent anywhere.</p></main>",
            thousands(up)
        ))
    }

    /// Scripts for every page that are only there for fun, or for keys.
    pub fn fun(&self, s: &Settings, local: u64) -> Vec<String> {
        use crate::theme::{self, Theme};
        let mut list = vec![include_str!("../assets/blast.js").to_string()];
        if s.cat > 0 {
            let m = self.mountain.metres(local / DAY);
            let hat = if self.mountain.peaks > 0 || m >= 7900.0 { 3 } else if m >= 5364.0 { 2 } else { u8::from(m >= 2000.0) };
            let cfg = format!("{{where:{},coat:'{}',hat:{},still:{}}}", s.cat, theme::coat(), if s.mountain { hat } else { 0 }, theme::still() && theme::now() != Theme::Basic);
            list.push(include_str!("../assets/cat.js").replacen("PEAK_CAT", &cfg, 1));
        }
        if s.keys && theme::now() == Theme::Brainfuck {
            list.push(include_str!("../assets/keys.js").replacen("PEAK_KEYS", "true", 1));
        }
        list
    }

    /// The part of the settings page about a new tab.
    pub fn settings(&self, s: &Settings) -> String {
        let switch = |name: &str, about: &str, key: &str, on: bool| format!("<div class=row><div><b>{name}</b><small>{about}</small></div><a class=\"sw{}\" href=\"peak://set/{key}\" role=switch aria-checked={on} aria-label=\"{name}\"></a></div>", if on { " on" } else { "" });
        let pair = |name: &str, key: &str, now: bool, a: &str, b: &str| format!("<div class=row><div><b>{name}</b></div><div class=pick><a class=\"{}\" href=\"peak://set/{key}-0\">{a}</a><a class=\"{}\" href=\"peak://set/{key}-1\">{b}</a></div></div>", if now { "" } else { "on" }, if now { "on" } else { "" });
        let place = match (&s.town, s.city.is_empty()) {
            (Some(t), false) => escape(&t.name),
            (None, false) => format!("Looking for {}…", escape(&s.city)),
            _ => "The name of your town goes to open-meteo.com, which needs no account.".into(),
        };
        let note = if self.note.is_empty() { String::new() } else { format!("<p class=warn>{}</p>", escape(&self.note)) };
        let mut list = String::new();
        for c in &self.calendars {
            let name = if c.name.is_empty() { "Looking…" } else { &c.name };
            let state = self.kept.trouble.get(&c.id).map_or_else(|| {
                let n = self.kept.events.iter().filter(|e| e.from.contains(&c.id)).count();
                if c.name.is_empty() { String::new() } else if n >= 40 { "40 or more things ahead".into() } else { format!("{n} {} ahead", if n == 1 { "thing" } else { "things" }) }
            }, |t| escape(t));
            list += &format!("<div class=row><a class=dot style=\"background:#{:06x}\" href=\"peak://set/calcolor-{}\" title=\"Another colour\" aria-label=\"Another colour for {}\"></a><div class=grow><b>{}</b><small>{state}</small></div><a class=btn href=\"peak://set/caldel-{}\">Remove</a></div>", COLORS[c.color % COLORS.len()], c.id, escape(name), escape(name), c.id);
        }
        let cat: String = [("Off", 0), ("New tab", 1), ("Everywhere", 2)].iter().map(|(n, v)| format!("<a class=\"{}\" href=\"peak://set/cat-{v}\">{n}</a>", if s.cat == *v { "on" } else { "" })).collect();
        let fun = format!("{}<div class=row><div><b>The cat</b><small>Walks along the bottom of the page, and sleeps when you're away. Click to pet it, drag to pick it up. It gets warmer clothes as your mountain grows.</small></div><div class=pick>{cat}</div></div>", switch("Birds", "On a new tab, and they follow your mouse. Every theme has its own.", "birds", s.birds));
        format!(
            "<h2 id=day>New tab</h2>{note}<div class=card>{}{}{}\
             <div class=row><div class=grow><b>Weather for</b><small>{place}</small></div><form class=ask action=\"peak://set/city\"><input name=q value=\"{}\" placeholder=\"Town\" autocomplete=off aria-label=\"Your town\"><button class=btn>Save</button></form></div>{}{}{fun}</div>\
             <h2>Calendars</h2><div class=card>{list}<div class=row><div class=grow><b>Add a calendar</b><small>Paste its secret address. Do this once for each account, and each gets its own colour.</small><form class=\"ask wide\" action=\"peak://set/caladd\"><input name=q placeholder=\"https://calendar.google.com/calendar/ical/…/basic.ics\" autocomplete=off spellcheck=false aria-label=\"Secret address of a calendar\"><button class=btn>Add</button></form></div></div></div>\
             <details class=how><summary>Where do I find the secret address?</summary><ol><li>Open <a href=\"https://calendar.google.com/calendar/u/0/r/settings\">Google Calendar's settings</a> on a computer. For your second account, <a href=\"https://calendar.google.com/calendar/u/1/r/settings\">use this one</a>, and <a href=\"https://calendar.google.com/calendar/u/2/r/settings\">this one</a> for a third.</li><li>On the left, under “Settings for my calendars”, click your calendar.</li><li>Scroll down to “Secret address in iCal format” and copy it.</li><li>Paste it above.</li></ol><p>Peak can only read with it. Anyone who has the address can read that calendar too, so don't share it. “Reset” on the same page makes the old one useless. If you don't see the secret address, your college or company has turned it off.</p></details>",
            switch("Clock, weather and calendar", "On the sides of a new tab.", "day", s.day),
            pair("Clock", "clock24", s.clock24, "10:30 pm", "22:30"),
            pair("Temperature", "fahrenheit", s.fahrenheit, "°C", "°F"),
            escape(&s.city),
            switch("Your mountain", "It grows on days when you study more than you scroll. Counts the time on each site, on this computer only.", "mountain", s.mountain),
            switch("Time travel", "Notes which tabs are open, so you can go back to them. Kept for a month, without private tabs.", "past", s.past),
        )
    }

    /// A button or form on one of Peak's own pages.
    pub fn press(&mut self, name: &str, s: &mut Settings) -> Then {
        let (path, query) = name.split_once('?').unwrap_or((name, ""));
        let path = path.trim_end_matches('/');
        let (key, value) = path.split_once('-').unwrap_or((path, ""));
        let typed = query.split('&').find_map(|p| p.strip_prefix("q=")).map(core::decode).unwrap_or_default();
        let typed = typed.trim().to_string();
        let n: u64 = value.parse().unwrap_or(0);
        self.note.clear();
        match key {
            "day" => s.day = !s.day,
            "mountain" => s.mountain = !s.mountain,
            "past" => {
                s.past = !s.past;
                if !s.past {
                    let _ = std::fs::remove_dir_all(self.dir.join("past"));
                    self.past = Past::default();
                }
            }
            "birds" => s.birds = !s.birds,
            "cat" => s.cat = n.min(2) as u8,
            "keys" => s.keys = !s.keys,
            "clock24" => s.clock24 = n == 1,
            "fahrenheit" => s.fahrenheit = n == 1,
            "city" => {
                (s.city, s.town) = (typed.chars().take(60).collect(), None);
                self.kept.weather = None;
                self.fetched = 0;
            }
            "caladd" => {
                let url = typed.replacen("webcal://", "https://", 1);
                let whole = url.starts_with("https://") && url.len() < 1000 && !url.contains(['"', '\\', ' ', '<', '>']);
                if !whole {
                    self.note = "That isn't the address of a calendar. It starts with https:// and ends with .ics.".into();
                } else if url.contains("calendar.google.com/calendar/") && !url.contains("/ical/") {
                    self.note = "That opens Google Calendar itself. The one to copy is further down, called “Secret address in iCal format”.".into();
                } else if self.calendars.iter().any(|c| c.url == url) {
                    self.note = "You already added that one.".into();
                } else if self.calendars.len() >= 12 {
                    self.note = "Twelve calendars is the most.".into();
                } else {
                    let id = self.calendars.iter().map(|c| c.id).max().unwrap_or(0) + 1;
                    let color = (0..COLORS.len()).find(|c| self.calendars.iter().all(|k| k.color != *c)).unwrap_or(self.calendars.len());
                    self.calendars.push(Calendar { id, url, color, ..Default::default() });
                    self.save_calendars();
                    self.fetched = 0;
                }
            }
            "caldel" => {
                self.calendars.retain(|c| c.id != n);
                self.kept.trouble.remove(&n);
                for e in &mut self.kept.events {
                    e.from.retain(|f| *f != n);
                }
                self.kept.events.retain(|e| !e.from.is_empty());
                self.save_calendars();
                write_private(&self.dir.join("day.json"), &core::json(&self.kept));
            }
            "calcolor" => {
                if let Some(c) = self.calendars.iter_mut().find(|c| c.id == n) {
                    c.color = (c.color + 1) % COLORS.len();
                }
                self.save_calendars();
            }
            "kind0" | "kind1" | "kind2" => {
                let kind = [Kind::Neither, Kind::Study, Kind::Scroll][(key.as_bytes()[4] - b'0') as usize];
                // Days that are over keep their metres.
                self.mountain.chosen.insert(core::decode(value), kind);
                self.changed = true;
                self.save();
            }
            "travel" => {
                let tabs = self.tabs_at(n);
                return if tabs.is_empty() { Then::Say("Those tabs are gone") } else { Then::Open(tabs) };
            }
            "dl" => {
                let (what, id) = value.split_once('-').unwrap_or((value, ""));
                let id = id.parse().unwrap_or(0);
                if what == "forget" {
                    self.downs.retain(|d| d.id != id || d.on());
                    self.save_downs();
                    return Then::Redraw;
                }
                return Then::Down(what.into(), id);
            }
            _ => return Then::Other,
        }
        self.shown = 0;
        Then::Redraw
    }

    /// Whether something has to be fetched after that, such as a new calendar.
    pub fn wants(&self, s: &Settings) -> bool {
        !self.fetching && (self.calendars.iter().any(|c| c.name.is_empty() && !self.kept.trouble.contains_key(&c.id)) || !s.city.is_empty() && self.kept.weather.is_none() && self.fetched == 0)
    }

    // ------------------------------------------------ downloads

    pub fn add_down(&mut self, path: &Path, url: &str, total: u64, private: bool) -> u64 {
        let id = self.downs.iter().map(|d| d.id).max().unwrap_or(0).max(core::now()) + 1;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.downs.push(Down { id, name, path: path.into(), url: if core::is_web(url) { url.into() } else { String::new() }, total, private, time: core::now(), ..Default::default() });
        self.save_downs();
        id
    }
    pub fn down(&mut self, id: u64) -> Option<&mut Down> {
        self.downs.iter_mut().find(|d| d.id == id)
    }
    /// How far a download has come. Call it about once a second.
    pub fn progress(&mut self, id: u64, got: u64, total: u64) {
        if let Some(d) = self.down(id) {
            let step = got.saturating_sub(d.got) as f64;
            d.speed = if d.speed == 0.0 { step } else { d.speed * 0.7 + step * 0.3 };
            (d.got, d.total) = (got, if total > 0 { total } else { d.total });
        }
    }
    pub fn stage(&mut self, id: u64, stage: Stage) {
        if let Some(d) = self.down(id) {
            if stage == Stage::Done {
                d.got = std::fs::metadata(&d.path).map_or(d.got, |m| m.len());
                d.total = d.got;
            }
            d.speed = 0.0;
            d.time = core::now();
            let ended = matches!(stage, Stage::Done | Stage::Failed(_));
            d.stage = stage;
            self.news |= ended;
            self.save_downs();
        }
    }
    /// For the toolbar: how far all running downloads are, or 1 when one has just ended.
    pub fn arrow(&self) -> Option<f64> {
        let on: Vec<&Down> = self.downs.iter().filter(|d| d.on()).collect();
        if on.is_empty() {
            return self.news.then_some(1.0);
        }
        let (got, total) = on.iter().filter(|d| d.total > 0).fold((0, 0), |s, d| (s.0 + d.got, s.1 + d.total));
        Some(if total == 0 { 0.0 } else { (got as f64 / total as f64).min(0.99) })
    }
}

fn thousands(v: f64) -> String {
    let n = v.max(0.0) as u64;
    if n < 1000 { n.to_string() } else { format!("{},{:03}", n / 1000, n % 1000) }
}

/// "2027-01-02" as a day counted from 1970.
fn day_from(s: &str) -> Option<u64> {
    let mut p = s.split('-').map(|n| n.parse::<u32>().ok());
    let (y, m, d) = (p.next()??, p.next()??, p.next()??);
    ((1970..3000).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d)).then(|| ics::days(y.into(), m, d) as u64)
}

pub fn page(name: &str, s: &Settings, f: &core::Facts, class: &str) -> Option<String> {
    f.desk?.page(name, &f.query, s, class, f.local)
}

/// A made-up day, for pictures and tests. It is Saturday 2 January 2027.
#[cfg(test)]
pub fn sample(local: u64) -> Desk {
    let mut d = Desk { kept: Kept { weather: Some(Weather { place: "Base camp".into(), temp: 11.4, feels: 8.9, code: 45, day: false, high: 19.0, low: 5.0, rain: Some(0.0) }), weather_at: core::now(), ..Default::default() }, ..Default::default() };
    for (i, n) in ["sam@college.edu", "sam@gmail.com", "Club"].iter().enumerate() {
        d.calendars.push(Calendar { id: i as u64 + 1, name: n.to_string(), url: format!("https://a.com/{i}.ics"), color: i });
    }
    let t = local as i64;
    let e = |in_: i64, long: i64, title: &str, place: &str, from: Vec<u64>| Event { start: t + in_, end: t + in_ + long, at: t + in_, until: t + in_ + long, title: title.into(), place: place.into(), from, ..Default::default() };
    let hours = 3600;
    d.kept.events = vec![e(-600, hours, "Group call about the lab report", "", vec![1, 2]), e(40 * 60, hours, "Chess club", "Student activity centre", vec![3]), e(12 * hours, hours, "Quantum mechanics lecture", "Room 6101", vec![1])];
    d.kept.events[0].call = "https://meet.google.com/abc".into();
    d.kept.events.push(Event { at: (t / 86_400 + 3) * 86_400, until: (t / 86_400 + 4) * 86_400, whole_day: true, title: "Mum's birthday".into(), from: vec![2], ..Default::default() });
    d.kept.events.push(e(200 * hours, hours, "Dentist", "", vec![2]));
    let today = local / DAY;
    for (ago, a, b) in [(0, 7300, 2400), (1, 3000, 5000), (2, 9000, 1200), (3, 5400, 2000), (5, 800, 7000), (6, 6000, 3000)] {
        d.mountain.days.insert(today - ago, BTreeMap::from([("arxiv.org".into(), a), ("YouTube, looking around".into(), b), ("news.example".into(), 600)]));
    }
    (d.mountain.height, d.mountain.settled) = (3120.0, today);
    d.dir = std::env::temp_dir().join(format!("peak-sample-{}", std::process::id()));
    let p = |h: &str, n: &str| Page::new(&format!("https://{h}/"), n);
    let all = [p("arxiv.org", "Quantum error correction below the surface code threshold"), p("mail.google.com", "Inbox"), p("www.youtube.com", "Lecture 12: Radiation"), p("github.com", "peak-browser"), p("en.wikipedia.org", "Poynting vector")];
    for (i, ago) in [(5, 50_000), (3, 30_000), (4, 21_000), (2, 9000), (5, 3000)] {
        d.past_checked = 0;
        d.remember(&Settings::default(), &all[..i], 1, local - ago);
    }
    d.downs = vec![
        Down { id: 1, name: "Griffiths chapter 9 notes.pdf".into(), path: "a.pdf".into(), url: "https://www.college.edu/".into(), got: 4_200_000, total: 4_200_000, stage: Stage::Done, time: core::now() - 400, ..Default::default() },
        Down { id: 2, name: "dataset.zip".into(), url: "https://zenodo.org/".into(), got: 310_000_000, total: 890_000_000, stage: Stage::Paused, ..Default::default() },
        Down { id: 3, name: "ubuntu-26.04-desktop-amd64.iso".into(), url: "https://releases.ubuntu.com/".into(), got: 2_400_000_000, total: 6_100_000_000, speed: 11_400_000.0, ..Default::default() },
    ];
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_798_927_680; // Saturday 2 January 2027, 22:08
    fn same(t: i64) -> i64 {
        t
    }
    fn temp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("peak-desk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn a_new_tab_shows_the_day() {
        let (d, s) = (sample(NOW), Settings { city: "Pilani".into(), ..Default::default() });
        let l = d.left(&s, NOW);
        for part in ["10:08<small>pm", "<b>Saturday</b>2 January", "Base camp", "11° Fog", "feels 9°", "3,283 m", "+163 m today"] {
            assert!(l.contains(part), "{part} in {l}");
        }
        assert!(!l.contains("rain"));
        let r = d.right(&s, NOW);
        assert_eq!(r.matches("<li").count(), 5);
        assert!(r.contains("linear-gradient(#3f86f5 0% 50%,#e8553f 50% 100%)") && r.contains("Now, until 10:58 pm") && r.contains("In 40 min") && r.contains("Join call"));
        let f = d.left(&Settings { fahrenheit: true, clock24: true, mountain: false, ..s }, NOW);
        assert!(f.contains("22:08") && f.contains("53°") && !f.contains("class=climb"));
        assert!(Desk::default().right(&Settings::default(), NOW).contains("Add a calendar"));
    }

    #[test]
    fn two_accounts_with_one_invitation() {
        let mut d = Desk::default();
        let mut s = Settings::default();
        d.dir = temp("cal");
        assert_eq!(d.press("caladd?q=https%3A%2F%2Fcalendar.google.com%2Fcalendar%2Fical%2Fme%2540x.edu%2Fprivate-1%2Fbasic.ics", &mut s), Then::Redraw);
        d.press("caladd?q=webcal://b.com/b.ics", &mut s);
        assert_eq!(d.calendars.len(), 2);
        for bad in ["http://a.com/a.ics", "javascript:1", "https://a.com/\"%0Aoutput=x", "https://calendar.google.com/calendar/u/0/r", "https://b.com/b.ics", ""] {
            d.press(&format!("caladd?q={bad}"), &mut s);
            assert!(!d.note.is_empty() && d.calendars.len() == 2, "{bad}");
        }
        assert!(d.wants(&s));
        let e = |uid: &str, start: i64| Event { uid: uid.into(), start, end: start + 60, at: start, until: start + 60, title: uid.into(), ..Default::default() };
        let t = NOW as i64;
        let up = |calendars| Update { weather: None, town: None, calendars };
        d.apply(up(vec![(1, Ok(("x".into(), vec![e("a", t + 50), e("b", t + 10)]))), (2, Ok(("Home".into(), vec![e("a", t + 50)])))]), &mut s);
        assert_eq!(d.calendars.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["me@x.edu", "Home"]);
        assert_eq!(d.kept.events.iter().map(|e| (e.uid.as_str(), e.from.clone())).collect::<Vec<_>>(), [("b", vec![1]), ("a", vec![1, 2])]);
        // Offline the last answer stays, and what was deleted goes.
        d.apply(up(vec![(1, Err("no".into())), (2, Ok(("Home".into(), vec![])))]), &mut s);
        assert_eq!(d.kept.events.iter().map(|e| e.from.clone()).collect::<Vec<_>>(), [vec![1], vec![1]]);
        assert!(d.settings(&s).contains(">no<") && d.right(&s, NOW).contains("couldn't be updated"));
        assert!(!d.settings(&s).contains("private-1"), "the secret stays out of pages");
        d.press("caldel-1", &mut s);
        assert!(d.kept.events.is_empty() && d.calendars.len() == 1);
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(d.dir.join("calendars.json")).unwrap().permissions()) & 0o777, 0o600);
        let _ = same(0);
    }

    #[test]
    fn weather_is_read() {
        let t = find_town(r#"{"results":[{"name":"Pilani","latitude":28.36,"longitude":75.6,"country":"India","admin1":"Rajasthan"}]}"#).unwrap();
        assert_eq!(t.name, "Pilani, Rajasthan, India");
        assert!(find_town(r#"{"generationtime_ms":0.5}"#).is_none());
        let w = read_weather(r#"{"current":{"temperature_2m":-0.3,"apparent_temperature":-4,"weather_code":71,"is_day":0},"daily":{"temperature_2m_max":[3.2],"temperature_2m_min":[-5],"precipitation_probability_max":[null]}}"#, &t.name).unwrap();
        assert_eq!((w.place.as_str(), w.code, w.day, w.high, w.rain), ("Pilani", 71, false, 3.2, None));
        assert!(read_weather("<html>", "x").is_none());
    }

    #[test]
    fn the_mountain_grows_with_study() {
        let mut m = Mountain::default();
        for (u, t, k) in [
            ("https://arxiv.org/abs/1", "", Kind::Study), ("https://en.wikipedia.org/wiki/X", "", Kind::Study), ("https://erp.bits-pilani.ac.in/", "", Kind::Study),
            ("https://a.com/notes.PDF?x", "", Kind::Study), ("https://www.youtube.com/", "", Kind::Scroll), ("https://www.youtube.com/watch?v=abcdefghij1", "Lecture 3: Griffiths", Kind::Study),
            ("https://www.youtube.com/watch?v=abcdefghij1", "Cat falls", Kind::Neither), ("https://old.reddit.com/r/x", "", Kind::Scroll), ("https://www.instagram.com/", "", Kind::Scroll), ("https://netflix.com/", "", Kind::Scroll), ("https://fox.com/", "", Kind::Neither),
        ] {
            assert_eq!(m.kind(&counts_as(u, t).unwrap()), k, "{u}");
        }
        let today = NOW / DAY;
        for i in 0..3600 {
            m.count("https://arxiv.org/", "", NOW + i % 60);
            if i % 2 == 0 {
                m.count("https://www.reddit.com/", "", NOW);
            }
        }
        assert_eq!((m.sums(today), m.metres(today)), ((3600, 1800), 60.0));
        // A bad day costs nothing, and days are added up once.
        for _ in 0..7200 {
            m.count("https://www.reddit.com/", "", NOW + DAY);
        }
        assert_eq!((m.metres(today + 1), m.metres(today + 9)), (60.0, 60.0));
        m.count("https://arxiv.org/", "", NOW + 3 * DAY);
        m.settle(today + 3);
        assert_eq!(m.height, 60.0);
        m.chosen.insert("arxiv.org".into(), Kind::Neither);
        assert_eq!(m.metres(today + 3), 60.0, "old days keep their metres");
        m.height = TOP + 5.0;
        m.settle(today + 4);
        assert_eq!((m.peaks, m.height), (1, 5.0));
        assert!(m.size(today + 4) > 0.4 && m.size(today + 4) < 0.5);
    }

    #[test]
    fn earlier_tabs_come_back() {
        let dir = temp("past");
        let mut d = Desk::load(&dir, NOW);
        let s = Settings::default();
        let p = |u: &str, t: &str| Page::new(u, t);
        d.remember(&s, &[p("https://a.com/", "A"), p("https://b.com/", ""), p("peak://start", "x")], 1, NOW);
        d.remember(&s, &[p("https://c.com/", "C")], 0, NOW + 60); // too soon
        d.remember(&s, &[p("https://a.com/", "A"), p("https://b.com/", "B\tb")], 1, NOW + 200);
        d.remember(&s, &[p("https://a.com/", "A"), p("https://b.com/", "B b")], 0, NOW + 400); // the same tabs
        d.remember(&s, &[p("https://c.com/", "C</script>")], 0, NOW + 600);
        assert_eq!(d.tabs_at(NOW + 500), [p("https://a.com/", "A"), p("https://b.com/", "B b")]);
        assert_eq!(d.tabs_at(NOW - 10), []);
        // After a restart it goes on in the same file.
        let mut d = Desk::load(&dir, NOW + 700);
        d.remember(&s, &[p("https://c.com/", "C</script>")], 0, NOW + 900);
        d.remember(&s, &[p("https://a.com/", "A")], 0, NOW + 1100);
        let file = std::fs::read_to_string(Desk::past_file(&dir, NOW / DAY)).unwrap();
        assert_eq!((file.matches("\nT\t").count(), file.matches("a.com").count()), (4, 1), "{file}");
        let html = d.page("time-travel", "", &s, "", NOW + 1200).unwrap();
        assert_eq!(html.matches("</script>").count(), 1);
        assert!(html.contains("10:28 pm") && html.contains("value=1348") && html.contains("script-src 'nonce-"));
        assert!(matches!(d.press(&format!("travel-{}", NOW + 200), &mut s.clone()), Then::Open(l) if l.len() == 2));
        assert_eq!(d.press("travel-5", &mut s.clone()), Then::Say("Those tabs are gone"));
        d.remember(&s, &[p("https://z.com/", "Z")], 0, NOW + 40 * DAY);
        assert_eq!(d.days_kept().len(), 1, "a month is enough");
        d.press("past", &mut s.clone());
        assert!(d.days_kept().is_empty());
    }

    #[test]
    fn downloads_are_listed() {
        let dir = temp("down");
        let mut d = Desk::load(&dir, NOW);
        let a = d.add_down(&dir.join("a&b.pdf"), "https://www.site.com/a?x", 4_000_000, false);
        let b = d.add_down(&dir.join("secret.zip"), "https://p.com/", 0, true);
        for i in 1..=3 {
            d.progress(a, i * 1_000_000, 4_000_000);
        }
        assert_eq!(d.arrow(), Some(0.75));
        let h = downs_html(&d.downs);
        assert!(h.contains("3.0 MB of 4.0 MB, 1.0 MB/s, 1 s left, from site.com") && h.contains("a&amp;b.pdf") && h.contains(&format!("dl-pause-{a}")));
        std::fs::write(dir.join("a&b.pdf"), b"12345").unwrap();
        d.stage(a, Stage::Done);
        d.stage(b, Stage::Failed(String::new()));
        let h = downs_html(&d.downs);
        assert!(h.contains("5 bytes") && h.contains("dl-open-") && h.contains("Try again") && d.arrow() == Some(1.0));
        assert!(!harmless(Path::new("x.exe")) && !harmless(Path::new("x.app")) && !harmless(Path::new("x")) && !harmless(Path::new("x.html")));
        // Private ones leave no trace, and one that was running waits for the next start.
        d.add_down(&dir.join("big.iso"), "https://q.com/", 9, false);
        let again = Desk::load(&dir, NOW);
        assert_eq!(again.downs.iter().map(|d| (d.name.as_str(), d.stage.clone())).collect::<Vec<_>>(), [("a&b.pdf", Stage::Done), ("big.iso", Stage::Waiting)]);
        assert_eq!(d.press(&format!("dl-pause-{a}"), &mut Settings::default()), Then::Down("pause".into(), a));
        assert!(d.freshen(1, core::DOWNLOADS, &Settings::default(), NOW).is_some());
        assert!(d.freshen(1, core::DOWNLOADS, &Settings::default(), NOW).is_none(), "nothing changed");
        assert!(d.freshen(1, "https://a.com/", &Settings::default(), NOW).is_none() && !d.news);
    }
}
