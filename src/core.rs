//! Everything that does not touch macOS: address parsing, storage, the ad
//! block rules, the tab sleeping policy and the built-in pages.
//! Run `cargo test` to check it.

use crate::theme;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const START: &str = "peak://start";
pub const DOWNLOADS: &str = "peak://downloads";
pub const PAST: &str = "peak://time-travel";
pub const MOUNTAIN: &str = "peak://mountain";
pub const HISTORY: &str = "peak://history";
pub const BOOKMARKS: &str = "peak://bookmarks";
pub const CLIMB: &str = "peak://climb";
pub const SPEEDTEST: &str = "peak://speedtest";
const HISTORY_MAX: usize = 5000;

// ---------------------------------------------------------------- storage

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub google: bool,
    pub ads_blocked: bool,
    pub dark: bool,
    pub lite: bool,
    /// Seconds before a background tab is put to sleep. 0 means never.
    pub sleep_secs: u64,
    /// How many tabs may be awake at once.
    pub live_limit: usize,
    pub js_off: BTreeSet<String>,
    pub ads_off: BTreeSet<String>,
    /// Sites that stay light in dark mode.
    pub dark_off: BTreeSet<String>,
    /// What dark mode did on a site last time, so the next visit starts dark.
    pub dark_kind: BTreeMap<String, String>,
    /// Page parts you zapped, as CSS selectors per site.
    pub zapped: BTreeMap<String, Vec<String>>,
    pub clean_links: bool,
    pub refuse_cookies: bool,
    /// Open YouTube videos in the small player instead of the whole site.
    pub light_video: bool,
    /// Open links to other websites under the current tab.
    pub stack: bool,
    /// Only one tab makes sound, unless you press play on another.
    pub one_sound: bool,
    /// Videos opened behind wait unloaded, and play when the one before ends.
    pub queue: bool,
    /// List your other Google accounts under Gmail, Drive and so on.
    pub ladder: bool,
    /// Signed-in Google accounts, by their number in Google's addresses.
    pub accounts: Vec<(u32, String)>,
    /// 0: built-in block list only, 1: normal, 2: big.
    pub lists: u8,
    pub sponsors: bool,
    /// Swipes through lists, such as search results.
    pub swipes: bool,
    /// Remember the words of pages for searching.
    pub page_memory: bool,
    /// Guess what you open next, from your habits.
    pub guess: bool,
    /// Connect before you click: 0 never, 1 to sites you open often, 2 to any link.
    pub early: u8,
    /// Refuse chat bubbles, pop-ups and recorders too.
    pub heavy: bool,
    /// Tabs sleep sooner when memory runs short.
    pub eager: bool,
    /// Clock, weather and calendar beside a new tab.
    pub day: bool,
    pub clock24: bool,
    pub fahrenheit: bool,
    /// The town as you typed it, and as the weather service knows it.
    pub city: String,
    pub town: Option<crate::desk::Town>,
    /// A mountain that grows while you study.
    pub mountain: bool,
    /// Remember which tabs were open.
    pub past: bool,
    /// Birds on a new tab, other ones in each theme.
    pub birds: bool,
    /// The cat: 0 nowhere, 1 on a new tab, 2 everywhere.
    pub cat: u8,
    /// Keys instead of a mouse. Only in the Brainfuck theme.
    pub keys: bool,
    /// Battery saver starts at this charge. 0 is never.
    pub saver: u32,
    pub save_logins: bool,
    /// Where the backup file is, when it was last written, and when Peak last asked.
    pub backup_path: String,
    pub backup_time: u64,
    pub backup_asked: u64,
    /// What to call you. None until Peak has asked, empty if you'd rather not say.
    pub name: Option<String>,
    /// Has seen the tour.
    pub toured: bool,
    /// Number of the theme, and of another one for the night.
    pub theme: u8,
    pub theme_night: Option<u8>,
    /// Animations.
    pub motion: bool,
    /// Loading screens.
    pub splash: bool,
    /// Which version last changed the defaults.
    pub seen: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            google: true,
            ads_blocked: true,
            dark: false,
            lite: false,
            sleep_secs: 300,
            live_limit: 4,
            js_off: BTreeSet::new(),
            ads_off: BTreeSet::new(),
            dark_off: BTreeSet::new(),
            dark_kind: BTreeMap::new(),
            zapped: BTreeMap::new(),
            clean_links: true,
            refuse_cookies: true,
            light_video: true,
            stack: true,
            one_sound: true,
            queue: true,
            ladder: true,
            accounts: vec![],
            lists: 1,
            name: None,
            toured: false,
            theme: 0,
            theme_night: None,
            motion: true,
            splash: true,
            sponsors: true,
            swipes: true,
            page_memory: true,
            guess: true,
            early: 1,
            heavy: true,
            eager: true,
            day: true,
            clock24: false,
            fahrenheit: false,
            city: String::new(),
            town: None,
            mountain: true,
            past: true,
            birds: true,
            cat: 2,
            keys: false,
            saver: 20,
            save_logins: true,
            backup_path: String::new(),
            backup_time: 0,
            backup_asked: 0,
            seen: 0,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Page {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub time: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pinned: bool,
    /// Belongs under the closest earlier tab that is not nested.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nested: bool,
}

impl Page {
    pub fn new(url: &str, title: &str) -> Page {
        Page { url: url.into(), title: title.into(), time: now(), ..Default::default() }
    }
}

/// A named set of tabs.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Workspace {
    pub name: String,
    pub tabs: Vec<Page>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Session {
    pub tabs: Vec<Page>,
    pub active: usize,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(text) = std::fs::read_to_string(path) else { return T::default() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        // Keep the damaged file so nothing is lost silently.
        let _ = std::fs::rename(path, path.with_extension("damaged.json"));
        T::default()
    })
}

/// Writes to a temporary file first, so a crash cannot leave half a file.
pub fn save<T: Serialize>(path: &Path, value: &T) {
    let tmp = path.with_extension("tmp");
    if let Ok(text) = serde_json::to_string(value) {
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

/// Like `save`, but leaves the disk alone when nothing changed since last time.
pub fn save_if_new<T: Serialize>(path: &Path, value: &T, last: &mut u64) {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    json(value).hash(&mut h);
    let now = h.finish();
    if std::mem::replace(last, now) != now {
        save(path, value);
    }
}

/// A short name for a text, which changes when the text does.
pub fn mark(text: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(text.as_bytes())[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// A name as it can be shown: one line, and not too long.
pub fn clean_name(s: &str) -> String {
    let one: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    one.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(30).collect::<String>().trim_end().to_string()
}

/// Words for this computer. Everything is written for the Mac, so on Windows the
/// keys and a few names change.
pub fn words(s: &str) -> String {
    if cfg!(windows) { windows_words(s) } else { s.to_string() }
}

fn windows_words(s: &str) -> String {
    let mut out = s.to_string();
    for (a, b) in [
        ("⌘[", "Alt+Left"), ("⌘]", "Alt+Right"), ("⌘-click", "Ctrl-click"), ("⇧⌘", "Ctrl+Shift+"), ("⌥⌘", "Ctrl+Alt+"), ("⌘", "Ctrl+"),
        ("Encrypted on this Mac, with the key in your Keychain.", "Windows keeps them encrypted for your account."),
        ("if macOS is set to reduce motion", "if Windows has animations turned off"), ("on macOS WebKit", "on Windows, with WebView2"),
    ] {
        out = out.replace(a, b);
    }
    out
}

/// A page script without its comments and indentation. Every frame of every page
/// reads these scripts, so each line less counts many times.
pub fn slim(js: &str) -> String {
    js.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).fold(String::new(), |out, l| out + l + "\n")
}

pub fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}

pub fn add_history(list: &mut Vec<Page>, url: &str, title: &str) {
    if !is_web(url) {
        return;
    }
    let url = lasting(url);
    let url = url.as_str();
    if let Some(last) = list.last_mut() {
        if last.url == url {
            last.title = title.into();
            last.time = now();
            return;
        }
    }
    list.push(Page::new(url, title));
    if list.len() > HISTORY_MAX {
        list.drain(..list.len() - HISTORY_MAX);
    }
}

/// A file name that is safe to create in `dir` and does not exist yet.
pub fn free_path(dir: &Path, suggested: &str) -> PathBuf {
    let clean: String = suggested
        .chars()
        .map(|c| if c == '/' || c == ':' || c.is_control() { '_' } else { c })
        .collect();
    let clean = clean.trim_start_matches('.').trim();
    let clean = if clean.is_empty() { "download" } else { clean };
    let (stem, ext) = match clean.rfind('.') {
        Some(i) if i > 0 => clean.split_at(i),
        _ => (clean, ""),
    };
    let mut path = dir.join(clean);
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem} {n}{ext}"));
        n += 1;
    }
    path
}

// ---------------------------------------------------------------- addresses

pub fn is_web(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

/// Host in lower case, without "www.". None for built-in pages.
pub fn site(url: &str) -> Option<String> {
    if !is_web(url) {
        return None;
    }
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = if host.starts_with('[') {
        host.split(']').next()?.trim_start_matches('[')
    } else {
        host.split(':').next()?
    };
    let host = host.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    (!host.is_empty()).then(|| host.to_string())
}

pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// macOS 12 rejects addresses with characters like é or | in them.
fn tidy(url: &str) -> String {
    let mut out = String::new();
    for c in url.chars() {
        if c.is_ascii_graphic() && !"<>\"{}|\\^`".contains(c) {
            out.push(c);
        } else {
            let mut buf = [0; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}

/// First words that search one site, as in "yt lofi beats".
pub const SHORTCUTS: [(&str, &str, &str); 9] = [
    ("yt", "YouTube", "https://www.youtube.com/results?search_query="),
    ("wiki", "Wikipedia", "https://en.wikipedia.org/w/index.php?search="),
    ("gh", "GitHub", "https://github.com/search?q="),
    ("arxiv", "arXiv", "https://arxiv.org/search/?searchtype=all&query="),
    ("scholar", "Google Scholar", "https://scholar.google.com/scholar?q="),
    ("maps", "Google Maps", "https://www.google.com/maps/search/?api=1&query="),
    ("reddit", "Reddit", "https://www.reddit.com/search/?q="),
    ("amz", "Amazon India", "https://www.amazon.in/s?k="),
    ("ddg", "DuckDuckGo", "https://duckduckgo.com/?q="),
];

/// Turns whatever was typed into the address bar into a URL.
pub fn resolve(input: &str, google: bool) -> String {
    let s = input.trim();
    if s.is_empty() {
        return START.into();
    }
    if let Some((word, rest)) = s.split_once(char::is_whitespace) {
        if let Some(k) = SHORTCUTS.iter().find(|k| k.0.eq_ignore_ascii_case(word)) {
            return format!("{}{}", k.2, encode(rest.trim()));
        }
    }
    let lower = s.to_lowercase();
    let has_space = s.chars().any(char::is_whitespace);
    if !has_space && (is_web(&lower) || lower.starts_with("peak://")) {
        return tidy(s);
    }
    if !has_space {
        let host = s.split(['/', '?', '#']).next().unwrap_or("");
        let (name, port) = match host.rsplit_once(':') {
            Some((n, p)) => (n, Some(p)),
            None => (host, None),
        };
        let port_ok = port.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
        let is_ip = name.split('.').count() == 4 && name.split('.').all(|p| p.parse::<u8>().is_ok());
        let local = name.eq_ignore_ascii_case("localhost") || is_ip;
        let tld = name.rsplit('.').next().unwrap_or("");
        let domain = name.contains('.')
            && name.split('.').all(|p| !p.is_empty())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
            && tld.chars().count() >= 2
            && !tld.chars().all(|c| c.is_ascii_digit());
        if port_ok && local {
            return tidy(&format!("http://{s}"));
        }
        if port_ok && domain {
            return tidy(&format!("https://{s}"));
        }
    }
    let base = if google { "https://www.google.com/search?q=" } else { "https://duckduckgo.com/?q=" };
    format!("{base}{}", encode(s))
}

const TRACKING: [&str; 30] = [
    "fbclid", "gclid", "dclid", "gbraid", "wbraid", "msclkid", "igshid", "igsh", "mc_cid", "mc_eid", "yclid",
    "twclid", "ttclid", "_hsenc", "_hsmi", "mkt_tok", "oly_enc_id", "oly_anon_id", "vero_id", "vero_conv",
    "wickedid", "epik", "sc_cid", "_openstat", "rb_clickid", "guccounter", "guce_referrer", "guce_referrer_sig",
    "srsltid", "ref_src",
];

/// Removes tracking tags from a link. None when there is nothing to remove.
pub fn clean_link(url: &str) -> Option<String> {
    let host = site(url)?;
    let (rest, hash) = url.split_once('#').map_or((url, None), |(a, b)| (a, Some(b)));
    let (path, query) = rest.split_once('?')?;
    let shares = ["youtube.com", "youtu.be", "open.spotify.com", "music.youtube.com"].contains(&host.as_str());
    let keep: Vec<&str> = query
        .split('&')
        .filter(|part| {
            let key = part.split('=').next().unwrap_or("").to_lowercase();
            !(key.starts_with("utm_") || TRACKING.contains(&key.as_str()) || shares && key == "si")
        })
        .collect();
    if keep.len() == query.split('&').count() {
        return None;
    }
    let mut out = path.to_string();
    if !keep.is_empty() {
        out = format!("{out}?{}", keep.join("&"));
    }
    if let Some(h) = hash {
        out = format!("{out}#{h}");
    }
    Some(out)
}

const PLAYER: &str = "https://www.youtube-nocookie.com/embed/";

pub fn is_player(url: &str) -> bool {
    url.starts_with(PLAYER)
}

fn param<'a>(url: &'a str, key: &str) -> Option<&'a str> {
    let query = url.split('#').next()?.split_once('?')?.1;
    query.split('&').find_map(|p| p.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
}

/// "90", "90s" or "1h2m3s" in seconds.
fn seconds(t: &str) -> Option<u64> {
    let (mut total, mut n) = (0u64, String::new());
    for c in t.chars() {
        match c {
            '0'..='9' => n.push(c),
            'h' | 'm' | 's' => {
                let unit = if c == 'h' { 3600 } else if c == 'm' { 60 } else { 1 };
                total = total.checked_add(std::mem::take(&mut n).parse::<u64>().ok()?.checked_mul(unit)?)?;
            }
            _ => return None,
        }
    }
    if !n.is_empty() {
        total = total.checked_add(n.parse().ok()?)?;
    }
    (total > 0).then_some(total)
}

/// YouTube's own small player for a video address. None for other pages.
pub fn light_video(url: &str) -> Option<String> {
    let host = site(url)?;
    let path = url.split_once("://")?.1.split(['?', '#']).next()?.split_once('/')?.1;
    let id = match host.as_str() {
        "youtu.be" => path.split('/').next()?,
        "youtube.com" | "m.youtube.com" => match path.trim_end_matches('/').split_once('/') {
            None if path.trim_end_matches('/') == "watch" => param(url, "v")?,
            Some(("shorts" | "live", id)) => id,
            _ => return None,
        },
        _ => return None,
    };
    let word = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if id.len() != 11 || !word(id) {
        return None;
    }
    let mut out = format!("{PLAYER}{id}?autoplay=1&rel=0");
    if let Some(t) = param(url, "t").or(param(url, "start")).and_then(seconds) {
        out = format!("{out}&start={t}");
    }
    if let Some(list) = param(url, "list").filter(|l| word(l) && l.starts_with("PL")) {
        out = format!("{out}&list={list}");
    }
    Some(out)
}

pub fn is_video(url: &str) -> bool {
    is_player(url) || light_video(url).is_some()
}

/// What the × on the first tab of a YouTube stack closes: a video that has been
/// watched, the one that finished first. If there is none, the tab that was
/// opened first. Takes (id, when its video ended) for the whole stack, with the
/// stack's own tab first. That one goes last, unless it is a finished video.
pub fn first_to_close(stack: &[(u64, Option<u64>)]) -> Option<u64> {
    let watched = stack.iter().filter_map(|t| Some((t.1?, t.0))).min();
    // Ids count up, so the smallest was opened first.
    watched.map(|t| t.1).or(stack.iter().skip(1).map(|t| t.0).min()).or(stack.first().map(|t| t.0))
}

/// Where a swipe leads in a YouTube stack. Takes (id, is playing) for the whole
/// stack, with the stack's own tab, the home page, first.
pub fn swipe_to(stack: &[(u64, bool)], now: u64, forward: bool) -> Option<u64> {
    let at = stack.iter().position(|t| t.0 == now)?;
    match (forward, at) {
        (false, 0) => None,
        (false, _) => Some(stack[0].0),
        // From the home page, return to what is playing.
        (true, 0) => stack.iter().skip(1).find(|t| t.1).or(stack.get(1)).map(|t| t.0),
        // After the last one comes the first again, without the home page.
        (true, _) => stack.get(at + 1).or(stack.get(1)).map(|t| t.0).filter(|id| *id != now),
    }
}

/// Where a swipe leads among the tabs of your Google accounts. All of them are
/// equal, so the first tab is part of the round. Back goes to the first.
pub fn swipe_account(stack: &[(u64, bool)], now: u64, forward: bool) -> Option<u64> {
    let at = stack.iter().position(|t| t.0 == now)?;
    let to = if forward { stack[(at + 1) % stack.len()].0 } else { stack[0].0 };
    Some(to).filter(|id| *id != now)
}

/// An address that only leads on to another website, as search engines use for
/// their results. It looks like the same site, but isn't.
pub fn leads_away(url: &str) -> bool {
    let Some(host) = site(url) else { return false };
    let path = url.split(['?', '#']).next().and_then(|u| u.split_once("://")).and_then(|u| u.1.split_once('/')).map_or("", |p| p.1);
    match main_word(&host) {
        "google" => host.starts_with("google.") && ["goto", "url"].contains(&path),
        "brave" => path.starts_with("go/"),
        "bing" => path.starts_with("ck/"),
        "duckduckgo" => path == "l/" || path == "y.js",
        "youtube" => path == "redirect",
        _ => false,
    }
}

/// The list that a page was opened from, such as search results, and the place in it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Trail {
    pub urls: Vec<String>,
    pub at: usize,
    /// What the items are: results, posts, products.
    pub what: String,
}

impl Trail {
    /// Checks what a page sends. Pages could make this up, so only web addresses count.
    pub fn parse(json: &str) -> Option<Trail> {
        let t: Trail = serde_json::from_str(json).ok()?;
        let words = ["result", "post", "story", "product", "paper", "question", "item"];
        let ok = t.at < t.urls.len() && t.urls.len() <= 100 && t.urls.iter().all(|u| is_web(u) && u.len() < 4000) && words.contains(&&*t.what);
        ok.then_some(t)
    }
    /// True while the item itself is open, and not a page further on from it.
    fn is_here(&self, url: &str) -> bool {
        let short = |u: &str| lasting(u).split(['?', '#']).next().unwrap_or("").trim_end_matches('/').to_string();
        self.urls.get(self.at).is_some_and(|u| short(u) == short(url))
    }
    /// Goes on to the next item. Gives its address and a line that says where you are.
    pub fn step(&mut self) -> Option<(String, String)> {
        let url = self.urls.get(self.at + 1)?;
        let url = clean_link(url).unwrap_or(url.clone());
        self.at += 1;
        let mut what = self.what.clone();
        what[..1].make_ascii_uppercase();
        Some((url, format!("{what} {} of {}", self.at + 1, self.urls.len())))
    }
}

/// A click on an item of a list: when, in which tab, on which page.
pub struct Clicked {
    pub when: std::time::Instant,
    pub tab: u64,
    pub page: String,
    pub trail: Trail,
}

/// True if this swipe is only the last one coasting on into the page it led to.
pub fn coasting(last: &Option<std::time::Instant>) -> bool {
    last.is_some_and(|t| t.elapsed().as_millis() < 800)
}

/// The list that a new tab belongs to, if an item was clicked just now.
pub fn trail_for_new(clicked: &Option<Clicked>, url: &str) -> Option<Trail> {
    clicked.as_ref().filter(|c| is_web(url) && c.when.elapsed().as_secs() < 3).map(|c| c.trail.clone())
}

/// What a page needs to know when a swipe begins on it.
#[derive(Default)]
pub struct Around<'a> {
    pub trail: Option<&'a Trail>,
    pub url: &'a str,
    /// The page is a list itself.
    pub list: bool,
    pub back: bool,
    pub forward: bool,
    /// There is a tab that this one was opened from.
    pub parent: bool,
    /// The system already turns swipes into back and forward, as on a Mac.
    pub system: bool,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Ahead {
    pub next: Option<String>,
    pub up: Option<String>,
    /// The page may go to its own next page.
    pub own: bool,
    pub close: bool,
}

pub fn swipe_ahead(a: &Around) -> Ahead {
    if a.forward {
        // You came back from there, so forward means that.
        let up = (a.back && !a.system).then(|| "Back".to_string());
        return Ahead { next: (!a.system).then(|| "Forward".into()), up, ..Ahead::default() };
    }
    let trail = a.trail.filter(|t| t.is_here(a.url) || !a.list);
    let next = trail.filter(|t| t.at + 1 < t.urls.len()).map(|t| format!("Next {}", t.what));
    let up = if a.back {
        (!a.system).then(|| "Back".to_string())
    } else {
        a.parent.then(|| if trail.is_some() { "Back to the list".into() } else { "Back to the first tab".into() })
    };
    Ahead { own: trail.is_none(), close: a.parent && !a.back, next, up }
}

/// A list of mails, such as #inbox, and not one mail, such as #inbox/FMfcgz….
pub fn is_mail_list(url: &str) -> bool {
    google_app(url).is_some_and(|a| a.0.starts_with("https://mail.")) && !url.split_once('#').is_some_and(|(_, h)| h.contains('/'))
}

/// What a click on a YouTube tab in the tab bar shows: the tab that is playing,
/// or the home page if nothing is, or if that tab is on screen already.
pub fn click_to(stack: &[(u64, bool)], now: u64) -> Option<u64> {
    let playing = stack.iter().skip(1).find(|t| t.1).map(|t| t.0);
    playing.filter(|p| *p != now).or(stack.first().map(|t| t.0))
}

/// The next tab to play after `ended`: later in its stack first, then any.
/// Takes (id, stack, queued) in tab order.
pub fn next_in_queue(tabs: &[(u64, u64, bool)], ended: u64) -> Option<u64> {
    let at = tabs.iter().position(|t| t.0 == ended);
    let stack = at.map(|i| tabs[i].1);
    let queued = |t: &&(u64, u64, bool)| t.2 && t.0 != ended;
    let mine = |t: &&(u64, u64, bool)| queued(t) && Some(t.1) == stack;
    tabs.iter()
        .skip(at.map_or(0, |i| i + 1))
        .find(mine)
        .or_else(|| tabs.iter().find(mine))
        .or_else(|| tabs.iter().find(queued))
        .map(|t| t.0)
}

/// The title in YouTube's answer about a video.
pub fn video_title(json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let t: String = v["title"].as_str()?.chars().filter(|c| !c.is_control()).take(200).collect();
    (!t.is_empty()).then_some(t)
}

/// The normal YouTube page for an address of the small player.
pub fn full_video(player: &str) -> Option<String> {
    let id = player.strip_prefix(PLAYER)?.split(['?', '#', '/']).next()?;
    Some(format!("https://www.youtube.com/watch?v={id}"))
}

/// The full page of a video, from a page or player address, at `secs` into it.
pub fn video_at(url: &str, secs: u64) -> Option<String> {
    let player = light_video(&lasting(url))?;
    let mut out = full_video(&player)?;
    if let Some(list) = param(url, "list").filter(|l| l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')) {
        out = format!("{out}&list={list}");
    }
    if secs > 3 {
        out = format!("{out}&t={secs}s");
    }
    Some(out)
}

/// A short form for the address bar while it is not being edited.
pub fn pretty(url: &str) -> String {
    if url == START || url.starts_with("about:") {
        return String::new();
    }
    let u = lasting(url);
    let Some(rest) = u.strip_prefix("https://") else { return u };
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    rest.strip_suffix('/').filter(|r| !r.contains('/')).unwrap_or(rest).to_string()
}

/// The order of tabs: pinned first, and every stack right after its first tab.
/// Takes (id, parent, pinned) and returns the ids in order.
pub fn stack_order(tabs: &[(u64, Option<u64>, bool)]) -> Vec<u64> {
    let mut first: Vec<_> = tabs.iter().filter(|t| t.1.is_none()).collect();
    first.sort_by_key(|t| !t.2);
    first
        .iter()
        .flat_map(|f| std::iter::once(f.0).chain(tabs.iter().filter(|t| t.1 == Some(f.0)).map(|t| t.0)))
        .collect()
}

const GOOGLE_APPS: [(&str, &str); 9] = [
    ("mail.google.com", "/mail/"),
    ("drive.google.com", "/drive/"),
    ("calendar.google.com", "/calendar/"),
    ("docs.google.com", "/document/"),
    ("docs.google.com", "/spreadsheets/"),
    ("docs.google.com", "/presentation/"),
    ("keep.google.com", "/"),
    ("photos.google.com", "/"),
    ("contacts.google.com", "/"),
];

/// For a Google app: the start of its address, and the account number in use.
/// None for a single document, which belongs to one account.
pub fn google_app(url: &str) -> Option<(String, u32)> {
    let host = site(url)?;
    let path = url.split(['?', '#']).next()?.split_once("://")?.1.split_once('/').map_or("", |x| x.1);
    let path = format!("/{path}");
    let (_, base) = GOOGLE_APPS.iter().find(|(h, p)| *h == host && (path.starts_with(p) || path.clone() + "/" == *p))?;
    let rest = path.strip_prefix(base).unwrap_or("");
    let number = rest.strip_prefix("u/").and_then(|r| r.split('/').next()?.parse().ok());
    if host == "docs.google.com" && number.is_none() && !rest.is_empty() {
        return None;
    }
    Some((format!("https://{host}{base}"), number.unwrap_or(0)))
}

/// Checks the account list that the Gmail script sends.
pub fn parse_accounts(json: &str) -> Vec<(u32, String)> {
    let list: Vec<(u32, String)> = serde_json::from_str(json).unwrap_or_default();
    let fine = |e: &str| e.len() < 100 && e.contains('@') && !e.chars().any(|c| c.is_control() || c.is_whitespace());
    list.into_iter().filter(|(n, e)| *n < 10 && fine(e)).collect()
}

/// The address to save or share: for the small player, the normal video page.
pub fn lasting(url: &str) -> String {
    full_video(url).unwrap_or_else(|| url.to_string())
}

/// Bookmarks from Chrome, Brave, Edge and others that use the same file.
pub fn chromium_bookmarks(json: &str) -> Vec<Page> {
    fn walk(v: &serde_json::Value, out: &mut Vec<Page>) {
        if let (Some("url"), Some(url)) = (v["type"].as_str(), v["url"].as_str()) {
            if is_web(url) {
                out.push(Page::new(url, v["name"].as_str().unwrap_or("")));
            }
        }
        for c in v["children"].as_array().into_iter().flatten() {
            walk(c, out);
        }
    }
    let mut out = vec![];
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json) {
        for root in v["roots"].as_object().into_iter().flat_map(|o| o.values()) {
            walk(root, &mut out);
        }
    }
    out
}

/// The Safari version that matches a WebKit build such as "17613.3.9.1.16".
/// The first two digits are the macOS generation, the next three the engine.
pub fn safari_version(webkit: &str) -> &'static str {
    let mut parts = webkit.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let engine = parts.next().unwrap_or(0) % 1000;
    let minor = parts.next().unwrap_or(0);
    match (engine, minor) {
        (613, 0 | 1) => "15.4",
        (613, 2) => "15.5",
        (614, _) => "16.1",
        (615, _) => "16.4",
        (616, _) => "17.0",
        (617, _) => "17.4",
        (618, _) => "17.5",
        (619.., _) => "18.0",
        (1..613, _) => "15.0",
        _ => "15.6",
    }
}

fn short(url: &str) -> &str {
    let u = url.split_once("://").map_or(url, |x| x.1);
    u.strip_prefix("www.").unwrap_or(u)
}

/// Finishes an address from bookmarks and history, newest first.
/// Completes the site name first, then the full address.
pub fn complete(typed: &str, bookmarks: &[Page], history: &[Page]) -> Option<String> {
    if typed.len() < 2 || !typed.is_ascii() || typed.contains(' ') {
        return None;
    }
    let want = typed.to_lowercase();
    for p in bookmarks.iter().chain(history.iter().rev()) {
        let s = short(&p.url);
        if s.is_ascii() && s.len() > want.len() && s[..want.len()].eq_ignore_ascii_case(&want) {
            let host_end = s.find('/').unwrap_or(s.len());
            let end = if want.len() < host_end { host_end } else { s.len() };
            return Some(format!("{typed}{}", &s[want.len()..end]));
        }
    }
    None
}

// ---------------------------------------------------------------- blocking

const BLOCKLIST: &str = include_str!("../assets/blocklist.txt");
const HEAVY: &str = include_str!("../assets/heavy.txt");

/// The part of Facebook's code that only watches. The rest is needed to sign in.
fn facebook_watches(url: &str) -> bool {
    url.starts_with("https://www.facebook.com/tr") || url.starts_with("https://connect.facebook.net/") && url.contains("/fbevents.js")
}

fn good_domain(d: &str) -> bool {
    d.len() > 3
        && d.contains('.')
        && !d.starts_with(['.', '-'])
        && !d.ends_with(['.', '-'])
        && !d.contains("..")
        && d.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
}

/// Accepts plain domains and hosts-file lines; ignores anything else.
pub fn parse_domains(text: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim().to_lowercase();
        let mut words = line.split_whitespace();
        let first = words.next().unwrap_or("");
        let d = if first == "0.0.0.0" || first == "127.0.0.1" { words.next().unwrap_or("") } else { first };
        if good_domain(d) {
            out.insert(d.to_string());
        }
    }
    out.into_iter().collect()
}

/// Where the bigger lists come from. Only whole-domain rules are used,
/// because they are the ones WebKit checks fastest.
pub fn list_sources(size: u8) -> &'static [&'static str] {
    match size {
        0 => &[],
        1 => &["https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext"],
        _ => &[
            "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext",
            "https://easylist.to/easylist/easylist.txt",
            "https://easylist.to/easylist/easyprivacy.txt",
        ],
    }
}

/// Whole-domain rules from a downloaded list: "||ads.com^" or a hosts line.
/// Returns what to block and what the list says must stay allowed.
pub fn parse_list(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut block, mut allow) = (BTreeSet::new(), BTreeSet::new());
    for line in text.lines().map(str::trim) {
        if line.starts_with("127.0.0.1") || line.starts_with("0.0.0.0") {
            block.extend(parse_domains(line));
            continue;
        }
        let exception = line.starts_with("@@||");
        let Some(rule) = line.trim_start_matches("@@").strip_prefix("||") else { continue };
        let Some((domain, options)) = rule.split_once('^') else { continue };
        if !good_domain(domain) {
            continue;
        }
        if exception && (options.is_empty() || options.starts_with('$')) {
            allow.insert(domain.to_string());
        } else if !exception && (options.is_empty() || options == "$third-party") {
            block.insert(domain.to_string());
        }
    }
    (block, allow)
}

fn block_rule(d: &str) -> serde_json::Value {
    serde_json::json!({
        "trigger": {
            "url-filter": format!("^[a-z]+://([^/:]+\\.)?{}[/:]", d.replace('.', "\\.")),
            "load-type": ["third-party"]
        },
        "action": { "type": "block" }
    })
}

/// One WebKit rule list from several downloaded lists. Empty if they are not usable.
pub fn big_rules(texts: &[String]) -> String {
    let (mut block, mut allow) = (BTreeSet::new(), BTreeSet::new());
    for t in texts {
        let (b, a) = parse_list(t);
        block.extend(b);
        allow.extend(a);
    }
    // Skip what the built-in list has, and subdomains of something blocked.
    let builtin: BTreeSet<String> = parse_domains(BLOCKLIST).into_iter().collect();
    let covered = |d: &str| {
        builtin.contains(d)
            || d.match_indices('.').any(|(i, _)| {
                let parent = &d[i + 1..];
                builtin.contains(parent) || block.contains(parent)
            })
    };
    let rules: Vec<_> =
        block.iter().filter(|d| !allow.contains(*d) && !covered(d)).take(100_000).map(|d| block_rule(d)).collect();
    if rules.len() < 500 {
        return String::new();
    }
    serde_json::Value::Array(rules).to_string()
}

/// Domains to refuse, for engines without rule lists of their own.
pub struct Refuse(std::collections::HashSet<String>);

impl Refuse {
    pub fn new(texts: &[String], heavy: bool) -> Refuse {
        let (mut block, mut allow) = (BTreeSet::new(), BTreeSet::new());
        for t in texts {
            let (b, a) = parse_list(t);
            block.extend(b);
            allow.extend(a);
        }
        let more = if heavy { HEAVY } else { "" };
        Refuse(parse_domains(BLOCKLIST).into_iter().chain(parse_domains(more)).chain(block.into_iter().filter(|d| !allow.contains(d))).collect())
    }
    /// Only for requests to other sites than the page itself.
    pub fn refuses(&self, url: &str, page: &str) -> bool {
        let (Some(to), Some(from)) = (site(url), site(page)) else { return false };
        if same_site(&to, &from) {
            return false;
        }
        let mut d = to.as_str();
        loop {
            if self.0.contains(d) {
                return true;
            }
            match d.split_once('.') {
                Some((_, rest)) if rest.contains('.') => d = rest,
                _ => return facebook_watches(url),
            }
        }
    }
}

pub const AD_CSS: &str = "ins.adsbygoogle,.adsbygoogle,iframe[id^=google_ads_iframe],div[id^=google_ads_iframe],div[id^=div-gpt-ad],div[id^=taboola-],.trc_related_container,.OUTBRAIN,amp-ad{display:none!important}";

/// WebKit content blocker rules as JSON.
pub fn ad_rules(extra: &str, heavy: bool, allowed_sites: &BTreeSet<String>) -> String {
    use serde_json::json;
    let mut domains = parse_domains(BLOCKLIST);
    domains.extend(parse_domains(extra));
    if heavy {
        domains.extend(parse_domains(HEAVY));
    }
    domains.sort();
    domains.dedup();
    domains.truncate(40_000);
    let mut rules: Vec<_> = domains.iter().map(|d| block_rule(d)).collect();
    rules.push(json!({
        "trigger": { "url-filter": "^https://www\\.facebook\\.com/tr", "load-type": ["third-party"] },
        "action": { "type": "block" }
    }));
    rules.push(json!({
        "trigger": { "url-filter": "^https://connect\\.facebook\\.net/.*/fbevents\\.js", "load-type": ["third-party"] },
        "action": { "type": "block" }
    }));
    rules.push(json!({
        "trigger": { "url-filter": ".*" },
        "action": { "type": "css-display-none", "selector":
            "ins.adsbygoogle, .adsbygoogle, iframe[id^=\"google_ads_iframe\"], div[id^=\"google_ads_iframe\"], div[id^=\"div-gpt-ad\"], div[id^=\"taboola-\"], .trc_related_container, .OUTBRAIN, amp-ad" }
    }));
    let allowed: Vec<String> =
        allowed_sites.iter().filter(|d| good_domain(d)).map(|d| format!("*{d}")).collect();
    if !allowed.is_empty() {
        rules.push(json!({
            "trigger": { "url-filter": ".*", "if-domain": allowed },
            "action": { "type": "ignore-previous-rules" }
        }));
    }
    serde_json::Value::Array(rules).to_string()
}

pub const LITE_RULES: &str =
    r#"[{"trigger":{"url-filter":"^https?://","resource-type":["image","font"]},"action":{"type":"block"}}]"#;

// ---------------------------------------------------------------- sleeping

pub struct TabInfo {
    pub id: u64,
    pub idle: u64,
    pub awake: bool,
    pub active: bool,
    /// Playing sound, holding typed text, or kept awake by the user.
    pub protected: bool,
}

/// Which tabs should go to sleep now.
pub fn to_sleep(tabs: &[TabInfo], sleep_secs: u64, live_limit: usize) -> Vec<u64> {
    let mut can: Vec<&TabInfo> = tabs.iter().filter(|t| t.awake && !t.active && !t.protected).collect();
    can.sort_by_key(|t| std::cmp::Reverse(t.idle));
    let awake = tabs.iter().filter(|t| t.awake).count();
    let over = awake.saturating_sub(live_limit.max(1));
    can.iter()
        .enumerate()
        .filter(|(i, t)| *i < over || (sleep_secs > 0 && t.idle >= sleep_secs))
        .map(|(_, t)| t.id)
        .collect()
}

pub fn megabytes(bytes: u64) -> String {
    let mb = bytes / 1_048_576;
    if mb >= 1024 {
        format!("{:.1} GB", mb as f64 / 1024.0)
    } else {
        format!("{mb} MB")
    }
}

// ---------------------------------------------------------------- pages

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

const STYLE: &str = include_str!("../assets/pages.css");
pub const SETTINGS: &str = "peak://settings";
/// Asks for your name, where there is no better place to ask.
pub const WELCOME: &str = "peak://welcome";
/// Shows how tabs and YouTube work. Opens by itself once.
pub const TOUR: &str = "peak://tour";
pub const PASSWORDS: &str = "peak://passwords";
pub const NOTES: &str = "peak://notes";
pub const READING: &str = "peak://reading";

/// Built-in pages whose buttons may do things. Saved articles are not among them.
pub fn has_controls(url: &str) -> bool {
    [SETTINGS, PASSWORDS, NOTES, READING, WELCOME, DOWNLOADS, PAST, MOUNTAIN].contains(&url.trim_end_matches('/'))
}

/// Whether a click on this page may do this. The new tab may only forget a guess.
pub fn may_set(page: &str, name: &str) -> bool {
    has_controls(page) || page.trim_end_matches('/') == START && name.starts_with("forget-")
}

/// Undoes the encoding of a form value.
pub fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' => match s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                Some(v) => {
                    out.push(v);
                    i += 2;
                }
                None => out.push(b'%'),
            },
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// What the built-in pages need to know.
#[derive(Default)]
pub struct Facts<'a> {
    pub dark: bool,
    pub hour: u32,
    pub name: String,
    pub memory: u64,
    pub asleep: usize,
    pub tabs: usize,
    /// Charge, and whether it is running on battery.
    pub battery: Option<(u32, bool)>,
    /// Seconds since 1970, moved to the time zone of this Mac.
    pub local: u64,
    /// Lines for the Cool theme.
    pub jokes: String,
    pub bookmarks: &'a [Page],
    pub history: &'a [Page],
    pub notes: &'a [crate::study::Note],
    pub articles: Vec<crate::study::Article>,
    /// (id, host, user)
    pub logins: Vec<(u64, String, String)>,
    /// What was typed into the history search, and where the words were found.
    pub query: String,
    pub hits: Vec<(Page, String)>,
    /// What you may open next.
    pub next: Vec<crate::habits::Guess>,
    /// How many of the last guesses were right.
    pub score: (usize, usize),
    /// None in a private tab.
    pub desk: Option<&'a crate::desk::Desk>,
}

impl Facts<'_> {
    pub fn day(&self) -> u64 {
        self.local / 86_400
    }
    pub fn today(&self) -> (i64, u32, u32) {
        crate::study::date(self.local)
    }
    pub fn weekday(&self) -> &'static str {
        // 1 January 1970 was a Thursday.
        ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"][(self.day() % 7) as usize]
    }
}

/// A built-in page in the current theme.
pub fn shell(title: &str, class: &str, csp: &str, body: &str) -> String {
    let t = theme::now();
    let (class, style) = class.split_once('"').map_or((class, String::new()), |(c, s)| (c, format!("\"{s}")));
    let dark = t.is_dark(class.split(' ').any(|c| c == "dark"));
    let still = if theme::still() { " still" } else { "" };
    let also = if dark && !class.split(' ').any(|c| c == "dark") { " dark" } else { "" };
    format!(
        "<!doctype html><html lang=en><meta charset=utf-8>\
         <meta http-equiv=Content-Security-Policy content=\"default-src 'none'; style-src 'unsafe-inline'; img-src peak:; {csp}\">\
         <title>{}</title><style>{STYLE}{}{}</style><body class=\"{class}{also}{still} theme-{}{style}\">{body}</body></html>",
        escape(title),
        crate::start::vars(t, dark),
        crate::start::style(t),
        t.key()
    )
}

pub fn ago(t: u64) -> String {
    let s = now().saturating_sub(t);
    match s {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", s / 60),
        3600..=86399 => format!("{} h ago", s / 3600),
        _ => format!("{} d ago", s / 86400),
    }
}

/// The part of a host that names it: "youtube" in "m.youtube.com".
pub fn main_word(host: &str) -> &str {
    let parts: Vec<&str> = host.split('.').collect();
    let second_level = parts.len() > 2 && ["co", "com", "ac", "org", "gov", "edu", "net"].contains(&parts[parts.len() - 2]);
    parts.len().checked_sub(if second_level { 3 } else { 2 }).and_then(|i| parts.get(i)).copied().unwrap_or(host)
}

pub fn letter(host: &str) -> char {
    main_word(host).chars().next().unwrap_or('•').to_ascii_uppercase()
}

/// True when two hosts belong to one website, as mail.google.com and google.com do.
pub fn same_site(a: &str, b: &str) -> bool {
    let tail = |h: &str| {
        let word = main_word(h);
        h.rfind(word).map_or(h.to_string(), |i| h[i..].to_string())
    };
    a == b || tail(a) == tail(b)
}

/// A site's icon over its letter, so the letter shows until there is an icon.
pub fn ico(url: &str) -> String {
    let site = site(url).unwrap_or_default();
    let letter = letter(&site);
    format!(
        "<span class=ico style=\"background:#{:06x}\">{letter}<img alt=\"\" src=\"peak://icon/{}\"></span>",
        crate::look::site_color(&site),
        escape(&site)
    )
}

fn rows(pages: &[&Page], times: bool) -> String {
    let items: String = pages
        .iter()
        .filter(|p| is_web(&p.url))
        .map(|p| {
            let title = if p.title.trim().is_empty() { short(&p.url) } else { &p.title };
            format!(
                "<li><a href=\"{}\">{}<b>{}</b><span>{}</span>{}</a></li>",
                escape(&p.url),
                ico(&p.url),
                escape(title),
                escape(&site(&p.url).unwrap_or_default()),
                if times { format!("<time>{}</time>", ago(p.time)) } else { String::new() }
            )
        })
        .collect();
    format!("<ul class=list>{items}</ul>")
}

/// Bookmarks first, then the sites you open most.
pub fn top_sites(bookmarks: &[Page], history: &[Page]) -> Vec<Page> {
    let mut out: Vec<Page> = bookmarks.iter().filter(|p| is_web(&p.url)).take(8).cloned().collect();
    let mut seen: BTreeSet<String> = out.iter().filter_map(|p| site(&p.url)).collect();
    let mut count: BTreeMap<String, (usize, &Page)> = BTreeMap::new();
    for p in history {
        if let Some(h) = site(&p.url) {
            let e = count.entry(h).or_insert((0, p));
            e.0 += 1;
        }
    }
    let mut often: Vec<_> = count.into_iter().filter(|(h, (n, _))| *n > 1 && !seen.contains(h)).collect();
    often.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
    for (host, (_, p)) in often {
        if out.len() >= 8 {
            break;
        }
        if seen.insert(host.clone()) {
            let scheme = if p.url.starts_with("http://") { "http" } else { "https" };
            let real = p.url.split_once("://").and_then(|x| x.1.split(['/', '?', '#']).next()).unwrap_or(&host);
            out.push(Page::new(&format!("{scheme}://{real}/"), ""));
        }
    }
    out
}

/// "youtube.com" becomes "YouTube"-like: the main word, with a capital.
pub fn short_name(p: &Page) -> String {
    let title = p.title.split([' ', '|', '-', '–', ':', '·']).next().unwrap_or("").trim();
    let host = site(&p.url).unwrap_or_default();
    let word = main_word(&host);
    // The title knows the right capitals, as in "YouTube" or "GitHub".
    if title.eq_ignore_ascii_case(word) {
        return title.to_string();
    }
    let mut c = word.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

// ---- the landscape on the new tab page

pub struct Sky {
    pub css: &'static str,
    pub ink: &'static str,
    pub glass: &'static str,
    ridges: [&'static str; 4],
    /// Lit side, shaded side and snow of the main mountain.
    peak: [&'static str; 4],
    sun: &'static str,
}

pub fn hello(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=16 => "Good afternoon",
        17..=21 => "Good evening",
        _ => "Hello, night owl",
    }
}

pub fn sky(hour: u32, dark: bool) -> Sky {
    let light = "rgba(255,255,255,.16)";
    match hour {
        5..=7 => Sky {
            css: "linear-gradient(#33406e,#8b6a8f 38%,#eda283 66%,#f8cfa6)", ink: "#fff", glass: light,
            ridges: ["#b98796", "#85688a", "#51486c", "#292a45"], peak: ["#d99a93", "#86617f", "#ffe3d3", "#c9a0ae"],
            sun: "<circle cx=985 cy=640 r=46 fill=#ffe2b8 />",
        },
        8..=16 if dark => Sky {
            css: "linear-gradient(#14293e,#2a4d69 55%,#4b7692)", ink: "#eef4f9", glass: light,
            ridges: ["#3f6682", "#2c4c66", "#1c3448", "#0f1f2d"], peak: ["#5f87a3", "#345570", "#dfeaf2", "#93adc0"],
            sun: "",
        },
        8..=16 => Sky {
            css: "linear-gradient(#7fb6e0,#b9d8ec 55%,#e8f1f5)", ink: "#12273a", glass: "rgba(255,255,255,.4)",
            ridges: ["#a5c1d5", "#779db9", "#4a7594", "#274c69"], peak: ["#a9c5d8", "#6c93b0", "#ffffff", "#d3e2ec"],
            sun: "<circle cx=1345 cy=150 r=44 fill=#fff6d8 />",
        },
        17..=19 => Sky {
            css: "linear-gradient(#232350,#6c3d6c 42%,#d9705c 70%,#f3a768)", ink: "#fff", glass: light,
            ridges: ["#8f4b68", "#5f355d", "#3a2649", "#1c1730"], peak: ["#d87f6c", "#6b3a60", "#ffd9bf", "#b57686"],
            sun: "<circle cx=960 cy=650 r=56 fill=#ffcf8f />",
        },
        _ => Sky {
            css: "linear-gradient(#090f1b,#13243b 55%,#274463)", ink: "#eaf1f8", glass: light,
            ridges: ["#223c58", "#182d45", "#101f31", "#09121d"], peak: ["#3f607f", "#1f3750", "#c9d9e8", "#7f99b3"],
            sun: "<path fill=#e9eef4 d=\"M1345 118a34 34 0 1 0 31 48 28 28 0 0 1-31-48Z\"/>",
        },
    }
}

/// A jagged ridge line across the picture. Always the same for the same numbers.
fn ridge(seed: f64, base: f64, tall: f64, color: &str) -> String {
    let fold = |v: f64| 1.0 - (v.rem_euclid(2.0) - 1.0).abs(); // a zigzag from 0 to 1
    let mut d = String::from("M0 900");
    for i in 0..=80 {
        let x = i as f64 * 20.0;
        let t = x / 1600.0;
        let y = 0.55 * fold(t * 3.1 + seed) + 0.28 * fold(t * 8.3 + seed * 2.7) + 0.17 * fold(t * 21.7 + seed * 5.1);
        d += &format!("L{x:.0} {:.0}", base - tall * y);
    }
    format!("<path fill=\"{color}\" d=\"{d}L1600 900Z\"/>")
}

/// `size` is how big the mountain is, from 0 to 1.
pub fn landscape(s: &Sky, night: bool, size: f64) -> String {
    let mut o = String::from("<svg class=land viewBox=\"0 0 1600 900\" preserveAspectRatio=\"xMidYMax slice\" aria-hidden=true>");
    if night {
        let (mut a, mut b) = (17u32, 91u32);
        for i in 0..90 {
            a = (a * 73 + 41) % 1601;
            b = (b * 57 + 29) % 461;
            let r = if i % 9 == 0 { 1.7 } else { 0.9 };
            o += &format!("<circle cx={a} cy={b} r={r} fill=#fff opacity={} />", 0.35 + (i % 5) as f64 * 0.12);
        }
    }
    o += &format!("<g class=sunup>{}</g>", s.sun);
    o += &format!("<g class=\"rg rg0\">{}</g>", ridge(0.35, 740.0, 190.0, s.ridges[0]));
    let [lit, shade, snow, dusk] = s.peak;
    o += &format!(
        "<g transform=\"translate({:.0} {:.0}) scale({size:.3})\"><g class=rg><path fill=\"{lit}\" d=\"M760 860L905 655L960 612L1010 560L1072 486L1118 420L1150 388L1172 420L1215 500L1262 560L1330 640L1400 730L1500 860Z\"/>\
         <path fill=\"{shade}\" d=\"M1150 388L1172 420L1215 500L1262 560L1330 640L1400 730L1500 860L1180 860L1208 740L1166 640L1186 560L1142 486Z\"/>\
         <path fill=\"{snow}\" d=\"M1150 388L1118 420L1072 486L1046 517L1078 508L1094 540L1124 502L1142 530L1152 500L1142 486Z\"/>\
         <path fill=\"{dusk}\" d=\"M1150 388L1172 420L1215 500L1232 522L1206 516L1196 548L1172 508L1152 524L1142 486Z\"/></g></g>",
        110.0 + 1130.0 * (1.0 - size), 128.0 + 620.0 * (1.0 - size)
    );
    o += &format!("<g class=\"rg rg1\">{}</g>", ridge(1.15, 800.0, 170.0, s.ridges[1]));
    o += &format!("<g class=\"rg rg2\">{}</g>", ridge(0.62, 860.0, 150.0, s.ridges[2]));
    o += &format!("<g class=\"rg rg3\">{}</g>", ridge(1.71, 915.0, 120.0, s.ridges[3]));
    o + "</svg>"
}

/// Each control is a link to peak://set/…, which only built-in pages may follow.
fn settings_page(s: &Settings, f: &Facts) -> String {
    // What only the Mac version can do so far.
    const WIN: bool = cfg!(windows);
    let mac = |row: String| if WIN { String::new() } else { row };
    let switch = |name: &str, about: &str, key: &str, on: bool| {
        format!(
            "<div class=row><div><b>{name}</b><small>{about}</small></div>\
             <a class=\"sw{}\" href=\"peak://set/{key}\" role=switch aria-checked={on} aria-label=\"{name}\"></a></div>",
            if on { " on" } else { "" }
        )
    };
    let pick = |name: &str, about: &str, key: &str, now: u64, options: &[(&str, u64)]| {
        let links: String = options
            .iter()
            .map(|(t, v)| format!("<a class=\"{}\" href=\"peak://set/{key}-{v}\">{t}</a>", if *v == now { "on" } else { "" }))
            .collect();
        format!("<div class=row><div><b>{name}</b><small>{about}</small></div><div class=pick>{links}</div></div>")
    };
    let button = |name: &str, about: &str, label: &str, href: &str| {
        format!("<div class=row><div><b>{name}</b><small>{about}</small></div><a class=btn href=\"{href}\">{label}</a></div>")
    };
    let keys: String =
        SHORTCUTS.iter().map(|k| format!("<div><code>{}</code> <span>{}</span></div>", k.0, k.1)).collect();
    let body = [
        "<main><h1>Settings</h1><div class=card>".to_string(),
        button("Your name", &match s.name.as_deref() {
            Some(n) if !n.is_empty() => format!("{}. Only used to greet you on a new tab.", escape(n)),
            _ => "Used to greet you on a new tab. It isn't sent anywhere.".to_string(),
        }, "Change…", "peak://set/name"),
        button("The tour", "How tabs work, and how to move around YouTube. Takes a minute.", "Show", TOUR),
        "</div><h2>Theme</h2>".into(),
        crate::start::chooser(s, f.dark),
        "<h2>Websites</h2><div class=card>".into(),
        switch("Dark websites", "Uses a site's own dark theme when it has one, and recolours the rest.", "dark", s.dark),
        switch("Smart swipes", "Two fingers on the trackpad: on to the next result, post or product, and back to the list. Also to the next page of a list or article.", "swipes", s.swipes),
        switch("Loading screens", "Covers a new site with a small drawing until it is ready, so it doesn't flash.", "splash", s.splash),
        switch("Lite mode", "No images, web fonts or autoplay. Good for slow Wi-Fi.", "lite", s.lite),
        "</div>".into(),
        f.desk.map_or(String::new(), |d| d.settings(s)),
        "<h2>Guessing</h2><div class=card>".into(),
        switch("Guess what I open next", "Learns from the time of day, what you opened before and what you type. It only counts, and nothing leaves this Mac. Banks, sign-in pages and private tabs are left out.", "guess", s.guess),
        pick(if WIN { "Get ready before I click" } else { "Connect before I click" }, if WIN { "When you point at a link, or a guess is very sure, Peak looks up the website's address early. Nothing loads until you click." } else { "When you point at a link, or a guess is very sure, Peak says hello to the website early. Nothing loads until you click." }, "early", s.early.into(),
            &[("Off", 0), ("Sites I open often", 1), ("Any link", 2)]),
        button("How good are the guesses?", &match f.score {
            (_, n) if n < 10 => "Still learning. Give it about a week.".to_string(),
            (right, n) => format!("Of the last {n} sites you went to, {right} were among its 3 guesses."),
        }, "Forget all", "peak://set/unlearn"),
        "</div><h2>Memory</h2><div class=card>".into(),
        pick("Put tabs to sleep after", "A sleeping tab uses no memory and wakes when you click it.", "sleep", s.sleep_secs,
            &[("1 min", 60), ("5 min", 300), ("15 min", 900), ("Never", 0)]),
        pick("Tabs awake at once", "When you go over, the oldest one sleeps.", "live", s.live_limit as u64,
            &[("2", 2), ("4", 4), ("6", 6), ("10", 10)]),
        switch("Sleep sooner when memory is low", "The less memory is free, the sooner tabs sleep and the fewer stay awake.", "eager", s.eager),
        switch("Light YouTube player", "Opens only the video. Press ⇧⌘Y for the full page.", "video", s.light_video),
        switch("Skip sponsors in YouTube videos", "Times come from SponsorBlock, which viewers fill in.", "sponsors", s.sponsors),
        pick("Battery saver at", "Tabs sleep after 1 minute and only 2 stay awake.", "saver", s.saver.into(),
            &[("Off", 0), ("20%", 20), ("40%", 40), ("Always on battery", 100)]),
        if WIN { String::new() } else { "</div><h2>Backup</h2><div class=card>".into() },
        if WIN {
            String::new()
        } else if s.backup_path.is_empty() {
            button("Backup file", "One locked file with your bookmarks, history, notes, passwords and settings.", "Choose a place…", "peak://set/backup")
        } else {
            let when = if s.backup_time == 0 { "not yet".into() } else { ago(s.backup_time) };
            button("Backup file", &format!("{}<br>Last saved: {when}. Updates itself every day.", escape(&s.backup_path)), "Back up now", "peak://set/backupnow")
                + &button("Move or change password", "Starts a new backup file.", "Change…", "peak://set/backup")
        },
        mac(button("Bring everything back", "Choose a backup file and a day.", "Restore…", "peak://set/restore")),
        "</div><h2>Tabs</h2><div class=card>".into(),
        switch("Stack links under their tab", "Links to other websites open below the tab you are on. Point at a tab to see its stack.", "stack", s.stack),
        switch("One sound at a time", "A new video waits while another tab is playing. Press play on it to hear both.", "one", s.one_sound),
        switch("Play queue", "Videos you open in a new tab wait, using no memory, and start when the one before ends.", "queue", s.queue),
        mac(switch("Show my other Google accounts", "Under Gmail, Drive, Calendar and others. They sleep until you pick one.", "ladder", s.ladder)),
        "</div><h2>Blocking and privacy</h2><div class=card>".into(),
        switch("Block ads and trackers", "Peak refuses to load them, so pages open faster.", "ads", s.ads_blocked),
        pick("Block list", "A bigger list blocks more sites and takes longer to update.", "lists", s.lists.into(),
            &[("Small", 0), ("Normal", 1), ("Big", 2)]),
        switch("Block heavy extras", "Chat bubbles, newsletter pop-ups and scripts that record what you do. Turn blocking off for a site if you need its chat.", "heavy", s.heavy),
        switch("Say no to cookie pop-ups", "Presses the reject button on common ones.", "cookies", s.refuse_cookies),
        switch("Save passwords", "Encrypted on this Mac, with the key in your Keychain. Don't keep bank or email passwords here.", "logins", s.save_logins),
        mac(button("Your passwords", "See, copy, delete or import them.", "Open", PASSWORDS)),
        switch("Remember page text", "Lets you search inside pages you've read. Leaves out mail, banks and private tabs.", "memory", s.page_memory),
        switch("Remove tracking from links", "Drops tags such as utm_source and fbclid.", "links", s.clean_links),
        button("Browsing data", "History, cookies and saved site data.", "Clear…", "peak://set/clear"),
        "</div><h2>Search</h2><div class=card>".into(),
        pick("Search with", "Used by the address bar and the new tab page.", "search", if s.google { 1 } else { 2 },
            &[("Google", 1), ("DuckDuckGo", 2)]),
        format!("<div class=row><div><b>Search one site</b><small>Type one of these before your words, as in <code>yt lofi</code>.</small></div></div><div class=keys>{keys}</div>"),
        "</div><h2>More</h2><div class=card>".into(),
        button("Bookmarks", "Bring them over from Chrome, Brave, Edge, Vivaldi or Arc.", "Import", "peak://set/import"),
        button("Browser speed test", "Compare Peak with your other browsers.", "Open", SPEEDTEST),
        button("Climb", "A tiny game for when the Wi-Fi is down.", "Play", CLIMB),
        format!("</div><p class=empty>Peak {} on macOS WebKit</p></main>", env!("CARGO_PKG_VERSION")),
    ]
    .concat();
    shell("Settings", if f.dark { "dark" } else { "" }, "form-action peak:", &body)
}

pub fn page(url: &str, s: &Settings, f: &Facts) -> Option<String> {
    built_in(url, s, f).map(|p| words(&p))
}

fn built_in(url: &str, s: &Settings, f: &Facts) -> Option<String> {
    let name = url.strip_prefix("peak://")?.trim_end_matches('/');
    let class = if f.dark { "dark" } else { "" };
    Some(match name {
        "start" => crate::start::page(s, f),
        "settings" => settings_page(s, f),
        "downloads" | "time-travel" | "mountain" => crate::desk::page(name, s, f, class)?,
        "history" => {
            let q = f.query.trim();
            let low = q.to_lowercase();
            let found = |p: &&Page| q.is_empty() || p.title.to_lowercase().contains(&low) || p.url.to_lowercase().contains(&low);
            let list: Vec<&Page> = f.history.iter().rev().filter(found).take(500).collect();
            let mut body = String::new();
            if !f.hits.is_empty() {
                let items: String = f
                    .hits
                    .iter()
                    .map(|(p, bit)| format!("<li><a href=\"{}\">{}<div><b>{}</b><small>{}</small></div><time>{}</time></a></li>", escape(&p.url), ico(&p.url), escape(&p.title), escape(bit), ago(p.time)))
                    .collect();
                body += &format!("<h2>Inside pages</h2><ul class=\"list hits\">{items}</ul><h2>Titles and addresses</h2>");
            }
            body += &if list.is_empty() {
                let none = if q.is_empty() { "Pages you visit will show up here." } else { "No titles or addresses match." };
                format!("<p class=empty>{} {none}</p>", theme::now().empty())
            } else {
                rows(&list, true)
            };
            let form = format!("<form class=seek action=\"{HISTORY}\"><input name=q value=\"{}\" autocomplete=off placeholder=\"Search titles and the words inside pages\" aria-label=\"Search history\"></form>", escape(q));
            shell("History", class, "form-action peak:", &format!("<main><h1>History</h1>{form}{body}</main>"))
        }
        "passwords" => {
            let rows: String = f
                .logins
                .iter()
                .map(|(id, host, user)| {
                    let user = if user.is_empty() { "No name" } else { user };
                    format!("<div class=row>{}<div class=grow><b>{}</b><small>{}</small></div><a class=btn href=\"peak://set/pwcopy-{id}\">Copy password</a><a class=btn href=\"peak://set/pwdel-{id}\">Delete</a></div>", ico(&format!("https://{host}/")), escape(host), escape(user))
                })
                .collect();
            let rows = if rows.is_empty() { "<div class=row><div><b>No passwords yet</b><small>Peak offers to save one when you sign in somewhere.</small></div></div>".into() } else { rows };
            shell("Passwords", class, "", &format!("<main><h1>Passwords</h1><div class=card>{rows}</div><h2>Bring passwords over</h2><div class=card><div class=row><div><b>From another browser</b><small>Export a CSV file there, choose it here, then delete the file, because anyone can read it.</small></div><a class=btn href=\"peak://set/pwimport\">Import…</a></div></div><p class=empty>To fill one in, click the key in the address bar. Your Mac no longer gets security updates, so keep bank and email passwords somewhere else.</p></main>"))
        }
        "notes" => {
            let mut body = String::new();
            let mut seen: Vec<&str> = vec![];
            for n in f.notes.iter().rev() {
                if seen.contains(&n.url.as_str()) || !is_web(&n.url) {
                    continue;
                }
                seen.push(&n.url);
                body += &format!("<h2><a href=\"{}\">{}</a></h2><div class=card>", escape(&n.url), escape(if n.title.is_empty() { &n.url } else { &n.title }));
                for m in f.notes.iter().filter(|m| m.url == n.url) {
                    let own = if m.note.trim().is_empty() { String::new() } else { format!("<p>{}</p>", escape(&m.note)) };
                    body += &format!("<div class=row><div class=grow><q>{}</q>{own}</div><a class=btn href=\"peak://set/notedel-{}\">Delete</a></div>", escape(&m.quote), m.id);
                }
                body += "</div>";
            }
            let top = if body.is_empty() { "<p class=empty>Select some text on a page and press ⇧⌘H.</p>" } else { "<p><a class=btn href=\"peak://set/notesexport\">Export as a file…</a></p>" };
            shell("Notes", class, "", &format!("<main><h1>Notes</h1>{top}{body}</main>"))
        }
        "reading" => {
            let rows: String = f
                .articles
                .iter()
                .map(|a| format!("<div class=row>{}<div class=grow><b><a href=\"peak://reading/{}\">{}</a></b><small>{}, saved {}</small></div><a class=btn href=\"peak://set/readdel-{}\">Delete</a></div>", ico(&a.url), a.id, escape(&a.title), escape(&site(&a.url).unwrap_or_default()), ago(a.time), a.id))
                .collect();
            let rows = if rows.is_empty() { "<p class=empty>Press ⇧⌘S on an article. Its text is kept here and opens without internet.</p>".into() } else { format!("<div class=card>{rows}</div>") };
            shell("Reading List", class, "", &format!("<main><h1>Reading list</h1>{rows}</main>"))
        }
        _ if name.starts_with("reading/") => {
            let a = f.articles.iter().find(|a| name == format!("reading/{}", a.id))?;
            let from = format!("<p class=empty>Saved from <a href=\"{}\">{}</a>, {}</p>", escape(&a.url), escape(&site(&a.url).unwrap_or_default()), crate::study::show_date(a.time));
            // The text was rebuilt from plain parts when it was saved, and this
            // page may not run scripts or load anything.
            shell(&a.title, &format!("{class} article"), "", &format!("<main><h1>{}</h1>{from}{}</main>", escape(&a.title), a.html))
        }
        "bookmarks" => {
            let list: Vec<&Page> = f.bookmarks.iter().collect();
            let list = if list.is_empty() {
                format!("<p class=empty>{} Press ⌘D on any page to save it here.</p>", theme::now().empty())
            } else {
                format!("{}<p class=empty>To remove one, open it and press ⌘D again.</p>", rows(&list, false))
            };
            shell("Bookmarks", class, "", &format!("<main><h1>Bookmarks</h1>{list}</main>"))
        }
        "welcome" => {
            let now = escape(s.name.as_deref().filter(|n| !n.is_empty()).unwrap_or("Your name"));
            let title = if s.name.is_none() { "Welcome to Peak" } else { "Your name" };
            let form = format!("<form class=seek action=\"peak://set/name\"><input name=q maxlength=30 autocomplete=off autofocus placeholder=\"{now}\" aria-label=\"Your name\"><p><button class=btn>Save</button> &nbsp; <a href=\"peak://set/name?none\">No name, thanks</a></p></form>");
            shell(title, class, "form-action peak:", &format!("<main><h1>{title}</h1><p>What should Peak call you? It greets you with it on a new tab, and doesn't send it anywhere.</p>{form}</main>"))
        }
        "tour" => crate::tour::page(class, cfg!(windows)),
        "climb" => {
            let t = theme::now();
            include_str!("../assets/climb.html").replace("/*theme*/", &crate::start::vars(t, t.is_dark(f.dark)))
        }
        "speedtest" => include_str!("../assets/speedtest.html").into(),
        _ => return None,
    })
}

pub fn error_page(url: &str, message: &str, dark: bool) -> String {
    let http = match url.strip_prefix("https://") {
        Some(rest) => format!(
            "<p><a href=\"http://{}\">Try without encryption</a>. Don't type passwords there.</p>",
            escape(rest)
        ),
        None => String::new(),
    };
    shell(
        "Page didn't open",
        if dark { "dark" } else { "" },
        "",
        &format!(
            "<main><h1>{}</h1><p>{}</p><p>{}</p><p class=empty>{}</p><p><a href=\"{}\">Try again</a> &nbsp; <a href=\"{CLIMB}\">Play Climb while you wait</a></p>{http}</main>",
            theme::now().lost().0,
            theme::now().lost().1,
            escape(message),
            escape(url),
            escape(url)
        ),
    )
}

/// True for bytes that are a picture WebKit and macOS can show.
pub fn picture_type(b: &[u8]) -> Option<&'static str> {
    match b {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0, 0, 1, 0, ..] => Some("image/x-icon"),
        [0xff, 0xd8, 0xff, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        _ => None,
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_tab_shows_guesses() {
        let g = crate::habits::Guess { host: "a.com".into(), url: "https://a.com/\"><b>".into(), name: "A<b>".into(), why: "Often after B".into(), sure: 0.9 };
        let f = Facts { next: vec![g], ..Default::default() };
        let p = page(START, &Settings::default(), &f).unwrap();
        assert!(p.contains("Next up") && p.contains("peak://set/forget-a.com"));
        assert!(!p.contains("<b>A<b>") && !p.contains("\"><b>\""));
        assert!(!page(START, &Settings::default(), &Facts::default()).unwrap().contains("Next up"));
        assert!(may_set(START, "forget-a.com") && !may_set(START, "clear") && !may_set("https://x.com/", "forget-a.com") && may_set(SETTINGS, "clear"));
        assert!(page(SETTINGS, &Settings::default(), &Facts { score: (7, 20), ..Default::default() }).unwrap().contains("Of the last 20 sites you went to, 7 were"));
    }

    #[test]
    fn leads() {
        for u in ["https://www.google.com/goto?url=CAE", "https://www.google.co.in/url?q=x", "https://search.brave.com/go/v1#Ae", "https://www.bing.com/ck/a?x", "https://duckduckgo.com/l/?uddg=x"] {
            assert!(leads_away(u), "{u}");
        }
        for u in ["https://www.google.com/search?q=goto", "https://mail.google.com/url", "https://search.brave.com/search?q=go/", "https://a.com/goto", "https://www.youtube.com/watch?v=1", "peak://start"] {
            assert!(!leads_away(u), "{u}");
        }
    }

    #[test]
    fn swipes_through_lists() {
        let mut t = Trail::parse(r#"{"urls":["https://a.com/x?utm_source=g","https://b.com/","https://c.com/y"],"at":0,"what":"result"}"#).unwrap();
        for bad in [r#"{"urls":["peak://history","https://b.com/"],"at":0,"what":"result"}"#, r#"{"urls":["https://b.com/"],"at":1,"what":"result"}"#, r#"{"urls":["https://b.com/"],"at":0,"what":"bank login"}"#, "", "{}"] {
            assert_eq!(Trail::parse(bad), None, "{bad}");
        }
        let around = |t: &Trail, url: &str, list, back, forward| swipe_ahead(&Around { trail: Some(t), url, list, back, forward, parent: true, system: true });
        // In a new tab: on to the next, and back to the list.
        let a = around(&t, "https://a.com/x", false, false, false);
        assert_eq!((a.next.as_deref(), a.up.as_deref(), a.own, a.close), (Some("Next result"), Some("Back to the list"), false, true));
        // A page further on from the item still belongs to the list. Another list doesn't.
        assert!(around(&t, "https://a.com/z", false, true, false).next.is_some());
        assert!(around(&t, "https://a.com/z", true, true, false).own);
        // macOS does back and forward itself. Windows leaves it to Peak.
        assert_eq!(around(&t, "https://a.com/x", false, true, true), Ahead::default());
        let w = swipe_ahead(&Around { back: true, forward: true, ..Around::default() });
        assert_eq!((w.next.as_deref(), w.up.as_deref()), (Some("Forward"), Some("Back")));
        assert_eq!(t.step(), Some(("https://b.com/".into(), "Result 2 of 3".into())));
        assert_eq!(t.step().unwrap().1, "Result 3 of 3");
        assert_eq!(t.step(), None);
        assert_eq!(around(&t, "https://c.com/y", false, false, false).next, None);
        // A page without a list may go to its own next page.
        assert!(swipe_ahead(&Around { url: "https://docs.org/1", ..Around::default() }).own);
    }

    fn p(url: &str) -> Page {
        Page { time: 0, ..Page::new(url, "T") }
    }

    #[test]
    fn addresses() {
        let r = |s| resolve(s, true);
        assert_eq!(r("youtube.com"), "https://youtube.com");
        assert_eq!(r(" bits-pilani.ac.in/x?y=1 "), "https://bits-pilani.ac.in/x?y=1");
        assert_eq!(r("http://a.b/c"), "http://a.b/c");
        assert_eq!(r("a.com/é|x%20y"), "https://a.com/%C3%A9%7Cx%20y");
        assert_eq!(r("localhost:3000"), "http://localhost:3000");
        assert_eq!(r("172.17.0.1/login"), "http://172.17.0.1/login");
        assert_eq!(r("peak://history"), HISTORY);
        assert_eq!(r(""), START);
        assert_eq!(r("what is 3.14"), "https://www.google.com/search?q=what+is+3.14");
        assert_eq!(r("3.14"), "https://www.google.com/search?q=3.14");
        assert_eq!(r("physics"), "https://www.google.com/search?q=physics");
        assert_eq!(r("javascript:alert(1)"), "https://www.google.com/search?q=javascript%3Aalert%281%29");
        assert_eq!(r("नमस्ते a&b").contains('&'), false);
        assert_eq!(resolve("a b", false), "https://duckduckgo.com/?q=a+b");
    }

    #[test]
    fn shortcuts() {
        assert_eq!(resolve("yt griffiths em", true), "https://www.youtube.com/results?search_query=griffiths+em");
        assert_eq!(resolve("GH rust", true), "https://github.com/search?q=rust");
        assert_eq!(resolve("yt", true), "https://www.google.com/search?q=yt");
        assert!(resolve("ytx abc", true).contains("google"));
    }

    #[test]
    fn links() {
        let c = |u| clean_link(u);
        assert_eq!(c("https://a.com/x?id=4&utm_source=h&UTM_MEDIUM=s&fbclid=1&q=a%20b#top").unwrap(), "https://a.com/x?id=4&q=a%20b#top");
        assert_eq!(c("https://a.com/x?gclid=1").unwrap(), "https://a.com/x");
        assert_eq!(c("https://youtu.be/abc?si=xyz&t=45").unwrap(), "https://youtu.be/abc?t=45");
        assert_eq!(c("https://a.com/x?si=1"), None);
        assert_eq!(c("https://a.com/x#?utm_source=1"), None);
        assert_eq!(c("peak://start?utm_source=1"), None);
        // Cleaning twice changes nothing, so it can never loop on its own output.
        assert_eq!(c(&c("https://a.com/?utm_a=1&&b").unwrap()), None);
    }

    #[test]
    fn videos() {
        let v = |u: &str| light_video(u);
        let p = "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?autoplay=1&rel=0";
        for u in ["https://www.youtube.com/watch?v=dQw4w9WgXcQ", "https://youtu.be/dQw4w9WgXcQ?si=abc", "https://m.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/watch?app=desktop&v=dQw4w9WgXcQ&list=RDx&pp=1#a", "https://youtube.com/live/dQw4w9WgXcQ/"] {
            assert_eq!(v(u).as_deref(), Some(p), "{u}");
        }
        assert_eq!(v("https://youtu.be/dQw4w9WgXcQ?t=1m30s").unwrap(), format!("{p}&start=90"));
        assert_eq!(v("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=45&list=PLab_c").unwrap(), format!("{p}&start=45&list=PLab_c"));
        for u in ["https://www.youtube.com/", "https://www.youtube.com/results?search_query=v", "https://www.youtube.com/watch?v=short",
            "https://www.youtube.com/watch?v=dQw4w9WgX\"<", "https://evil.com/watch?v=dQw4w9WgXcQ", "https://www.youtube.com/@name/videos", p] {
            assert_eq!(v(u), None, "{u}");
        }
        assert!(is_player(p));
        let mut h = vec![];
        add_history(&mut h, p, "Song");
        assert_eq!(h[0].url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
        assert_eq!(full_video(p).unwrap(), "https://www.youtube.com/watch?v=dQw4w9WgXcQ");
        assert_eq!(seconds("99999999999999999999h"), None);
    }

    #[test]
    fn bookmarks_from_chrome() {
        let j = r#"{"roots":{"bookmark_bar":{"type":"folder","children":[{"type":"url","name":"A","url":"https://a.com/"},
            {"type":"folder","children":[{"type":"url","name":"B","url":"https://b.com/"},{"type":"url","name":"x","url":"javascript:1"}]}]},"other":{"type":"folder"}}}"#;
        let urls: Vec<_> = chromium_bookmarks(j).into_iter().map(|p| p.url).collect();
        assert_eq!(urls, ["https://a.com/", "https://b.com/"]);
        assert!(chromium_bookmarks("nope").is_empty());
    }

    #[test]
    fn lists() {
        let (b, a) = parse_list("! c\n||ads.com^\n||t.net^$third-party\n||p.net^$popup\n||q.net^$script,domain=x.com\n@@||ok.com^$script\n127.0.0.1 h.org\n##.ad\n||x.com/ads^\n");
        assert_eq!(b.into_iter().collect::<Vec<_>>(), ["ads.com", "h.org", "t.net"]);
        assert_eq!(a.into_iter().collect::<Vec<_>>(), ["ok.com"]);
        assert_eq!(big_rules(&["<html>captive portal</html>".into()]), "");
        let many: String = (0..600).map(|i| format!("||s{i}.com^\n||sub.s{i}.com^\n")).collect();
        let v: serde_json::Value = serde_json::from_str(&big_rules(&[many])).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 600);
    }

    #[test]
    fn engine_versions() {
        assert_eq!(safari_version("17613.3.9.1.16"), "15.6"); // macOS 12.7.6
        assert_eq!(safari_version("17613.2.7.1.8"), "15.5");
        assert_eq!(safari_version("18614.2.9.1.12"), "16.1");
        assert_eq!(safari_version(""), "15.6");
    }

    #[test]
    fn sites() {
        assert_eq!(site("https://www.YouTube.com/watch?v=1").unwrap(), "youtube.com");
        assert_eq!(site("https://user:pw@evil.com:8080/").unwrap(), "evil.com");
        assert_eq!(site("https://good.com?@evil.com").unwrap(), "good.com");
        assert_eq!(site("http://[::1]:80/").unwrap(), "::1");
        assert_eq!(site(START), None);
    }

    #[test]
    fn completion() {
        let b = [p("https://www.youtube.com/feed/library")];
        let h = [p("https://github.com/a"), p("https://github.com/a/b")];
        assert_eq!(complete("you", &b, &h).unwrap(), "youtube.com");
        assert_eq!(complete("github.com/a", &b, &h).unwrap(), "github.com/a/b");
        assert_eq!(complete("zzz", &b, &h), None);
        assert_eq!(complete("g", &b, &h), None);
    }

    #[test]
    fn rules() {
        let sites = BTreeSet::from(["example.com".to_string(), "bad\"host".to_string()]);
        let text = ad_rules("0.0.0.0 foo.example\n# c\nnot a domain!\nBAR.test # x", true, &sites);
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let v = v.as_array().unwrap();
        assert!(v.len() > 100, "{}", v.len());
        assert!(text.contains("foo\\\\.example") && text.contains("bar\\\\.test"));
        assert!(!text.contains("bad"));
        assert_eq!(v.last().unwrap()["trigger"]["if-domain"][0], "*example.com");
        // WebKit rejects the whole list if one filter uses | or { } or \d.
        for r in v {
            let f = r["trigger"]["url-filter"].as_str().unwrap();
            assert!(f.is_ascii() && !f.contains(['|', '{', '}']) && !f.contains("\\d"), "{f}");
        }
        serde_json::from_str::<serde_json::Value>(LITE_RULES).unwrap();
    }

    #[test]
    fn sleeping() {
        let t = |id, idle, awake, active, protected| TabInfo { id, idle, awake, active, protected };
        let tabs = [
            t(1, 0, true, true, false),
            t(2, 400, true, false, false),
            t(3, 900, true, false, true),
            t(4, 10, true, false, false),
            t(5, 9999, false, false, false),
        ];
        assert_eq!(to_sleep(&tabs, 300, 4), [2]);
        assert_eq!(to_sleep(&tabs, 0, 4), [] as [u64; 0]);
        assert_eq!(to_sleep(&tabs, 0, 3), [2]);
        assert_eq!(to_sleep(&tabs, 0, 1), [2, 4]); // never the active or protected tab
    }

    #[test]
    fn pages_escape() {
        let evil = Page::new("https://x.com/\"><script>", "<script>alert(1)</script>");
        let js = Page::new("javascript:alert(1)", "no");
        let list = [evil.clone(), js, evil];
        for hour in 0..24 {
            let f = Facts { hour, name: "<b>\"".into(), dark: hour % 2 == 0, bookmarks: &list, history: &list, query: "<script>\"".into(), hits: vec![(list[0].clone(), "<script>x".into())], logins: vec![(1, "<script>".into(), "\"<script>".into())],
                notes: &[crate::study::Note { url: "https://x.com/\"><script>".into(), quote: "<script>".into(), note: "<script>".into(), ..Default::default() }],
                articles: vec![crate::study::Article { title: "<script>".into(), url: "javascript:alert(1)\"<script>".into(), ..Default::default() }], ..Default::default() };
            for u in [START, HISTORY, BOOKMARKS, SETTINGS, PASSWORDS, NOTES, READING] {
                let h = page(u, &Settings::default(), &f).unwrap();
                let h = h.replacen("<script nonce=", "", usize::from(u == START)); // the birds
                assert!(!h.contains("<script") && !h.contains("javascript:") && !h.contains("<b>\""), "{u}");
            }
        }
        assert!(!error_page("https://a/\"<script>", "<script>", true).contains("<script"));
        assert!(page(SPEEDTEST, &Settings::default(), &Facts::default()).is_some());
        assert!(page("peak://nope", &Settings::default(), &Facts::default()).is_none());
    }

    #[test]
    fn stacks() {
        let t = [(1, None, false), (2, None, true), (3, Some(1), false), (4, None, false), (5, Some(4), false), (6, Some(1), false)];
        assert_eq!(stack_order(&t), [2, 1, 3, 6, 4, 5]);
        assert!(same_site("mail.google.com", "google.com") && same_site("a.co.in", "b.a.co.in") && same_site("x.com", "x.com"));
        assert!(!same_site("google.com", "youtube.com") && !same_site("a.co.in", "b.co.in"));
        assert_eq!(letter("en.wikipedia.org"), 'W');
        assert_eq!(letter("bits-pilani.ac.in"), 'B');
        assert_eq!(pretty("https://www.youtube.com/"), "youtube.com");
        assert_eq!(pretty("https://a.com/b/"), "a.com/b/");
        assert_eq!(pretty("http://a.com/"), "http://a.com/");
        assert_eq!(pretty(START), "");
    }

    #[test]
    fn swiping() {
        let s = [(1, false), (4, false), (6, true), (9, false)];
        assert_eq!([4, 6, 9].map(|n| swipe_to(&s, n, false)), [Some(1); 3]);
        assert_eq!([1, 4, 6, 9].map(|n| swipe_to(&s, n, true)), [Some(6), Some(6), Some(9), Some(4)]);
        assert_eq!(swipe_to(&[(1, false), (4, true)], 4, true), None); // the only one
        assert_eq!((swipe_to(&s, 1, false), swipe_to(&s, 77, true), swipe_to(&[(1, false)], 1, true)), (None, None, None));
        assert_eq!(swipe_to(&[(1, false), (4, false)], 1, true), Some(4));
        assert_eq!([1, 4, 9, 6, 50].map(|n| click_to(&s, n)), [Some(6), Some(6), Some(6), Some(1), Some(6)]);
        assert_eq!(click_to(&[(1, true), (4, false)], 4), Some(1));
    }

    #[test]
    fn slimming() {
        assert_eq!(slim("// why\n(() => {\n  // no\n\n  let u = 'https://a'; // kept\n})();"), "(() => {\nlet u = 'https://a'; // kept\n})();\n");
        let Ok(dir) = std::env::var("PEAK_PREVIEW") else { return };
        std::fs::create_dir_all(format!("{dir}/slim")).unwrap();
        let (mut a, mut b) = (0, 0);
        for f in std::fs::read_dir("assets").unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "js")) {
            let js = std::fs::read_to_string(f.path()).unwrap();
            let s = slim(&js);
            (a, b) = (a + js.len(), b + s.len());
            std::fs::write(format!("{dir}/slim/{}", f.file_name().to_string_lossy()), s).unwrap();
        }
        println!("scripts {a} to {b}");
    }

    #[test]
    fn refusing() {
        let r = Refuse::new(&["127.0.0.1 ads.example.net\n||tracker.org^\n||fine.org^\n@@||fine.org^".into()], true);
        assert!(r.refuses("https://widget.intercom.io/widget/x", "https://shop.com/") && !r.refuses("https://widget.intercom.io/x", "https://app.intercom.io/"));
        assert!(!Refuse::new(&[], false).refuses("https://widget.intercom.io/widget/x", "https://shop.com/"));
        assert!(r.refuses("https://connect.facebook.net/en_US/fbevents.js", "https://shop.com/") && !r.refuses("https://connect.facebook.net/en_US/sdk.js", "https://shop.com/"));
        assert!(r.refuses("https://ads.example.net/x.js", "https://news.com/") && r.refuses("https://a.b.tracker.org/p", "https://news.com/"));
        assert!(!r.refuses("https://fine.org/", "https://news.com/") && !r.refuses("https://www.tracker.org/", "https://tracker.org/about"));
        assert!(!r.refuses("https://example.net/", "https://news.com/") && !r.refuses("peak://icon/a", "https://news.com/"));
        assert!(r.refuses("https://securepubads.g.doubleclick.net/x", "https://news.com/"), "the built-in list");
    }

    #[test]
    fn windows_has_other_keys() {
        assert_eq!(windows_words("Back (⌘[), ⇧⌘Y, ⌥⌘W, ⌘, and ⌘-click"), "Back (Alt+Left), Ctrl+Shift+Y, Ctrl+Alt+W, Ctrl+, and Ctrl-click");
        let p = built_in(SETTINGS, &Settings::default(), &Facts::default()).unwrap();
        assert!(!windows_words(&p).contains('⌘') && !windows_words(&p).contains("Keychain"));
    }

    #[test]
    fn names() {
        assert_eq!(clean_name("  Mary \n Ann\t "), "Mary Ann");
        assert_eq!((clean_name(" \n"), clean_name(&"x".repeat(99)).len()), (String::new(), 30));
        // Settings from before this existed: Peak still has to ask.
        assert_eq!(serde_json::from_str::<Settings>("{}").unwrap().name, None);
    }

    #[test]
    fn saving() {
        let p = std::env::temp_dir().join(format!("peak-save-{}.json", std::process::id()));
        let mut last = 0;
        save_if_new(&p, &vec![1], &mut last);
        std::fs::remove_file(&p).unwrap();
        save_if_new(&p, &vec![1], &mut last);
        assert!(!p.exists());
        save_if_new(&p, &vec![2], &mut last);
        assert!(std::fs::remove_file(&p).is_ok());
    }

    #[test]
    fn switching_players() {
        let id = "dQw4w9WgXcQ";
        let player = light_video(&format!("https://www.youtube.com/watch?v={id}&list=PLabc")).unwrap();
        let full = video_at(&player, 95).unwrap();
        assert_eq!(full, format!("https://www.youtube.com/watch?v={id}&list=PLabc&t=95s"));
        let back = light_video(&video_at(&full, 120).unwrap()).unwrap();
        assert!(is_player(&back) && back.contains("start=120") && back.contains("list=PLabc") && back.matches("start=").count() == 1, "{back}");
        assert_eq!(video_at(&format!("https://www.youtube.com/shorts/{id}?list=<x>"), 1).unwrap(), format!("https://www.youtube.com/watch?v={id}"));
        assert_eq!(video_at("https://www.youtube.com/", 9), None);
    }

    #[test]
    fn swiping_accounts() {
        let s = [(1, false), (4, false), (6, false)];
        assert_eq!([1, 4, 6].map(|n| swipe_account(&s, n, true)), [Some(4), Some(6), Some(1)]);
        assert_eq!([1, 4, 6].map(|n| swipe_account(&s, n, false)), [None, Some(1), Some(1)]);
        assert_eq!((swipe_account(&s[..1], 1, true), swipe_account(&s, 9, true)), (None, None));
        let m = |h: &str| is_mail_list(&format!("https://mail.google.com/mail/u/1/{h}"));
        assert!(m("") && m("#inbox") && m("#starred") && !m("#inbox/FMfcgzQZ") && !m("#search/hi"));
        assert!(!is_mail_list("https://drive.google.com/drive/u/0/my-drive"));
    }

    #[test]
    fn closing_stacks() {
        assert_eq!(first_to_close(&[(1, None), (9, None), (4, None), (6, None)]), Some(4)); // opened first
        assert_eq!(first_to_close(&[(1, None), (4, None), (6, Some(50)), (9, Some(20))]), Some(9)); // finished first
        assert_eq!(first_to_close(&[(1, Some(5)), (4, None)]), Some(1));
        assert_eq!(first_to_close(&[(1, None)]), Some(1));
        assert_eq!(first_to_close(&[]), None);
    }

    #[test]
    fn queue() {
        // 1 is the YouTube page with 2, 3, 4 under it; 5 is a tab with 6 under it.
        let t = |q: &[u64]| [(1, 1), (2, 1), (3, 1), (4, 1), (5, 5), (6, 5)].map(|(i, s)| (i, s, q.contains(&i)));
        assert_eq!(next_in_queue(&t(&[3, 4, 6]), 2), Some(3));
        assert_eq!(next_in_queue(&t(&[2, 6]), 3), Some(2));
        assert_eq!(next_in_queue(&t(&[6]), 2), Some(6));
        assert_eq!(next_in_queue(&t(&[2]), 2), None);
        assert_eq!(next_in_queue(&t(&[4]), 99), Some(4));
        assert_eq!(video_title(r#"{"title":"Lofi"}"#).as_deref(), Some("Lofi"));
        assert_eq!(video_title("Not Found"), None);
    }

    #[test]
    fn google() {
        let g = |u| google_app(u);
        assert_eq!(g("https://mail.google.com/mail/u/1/#inbox"), Some(("https://mail.google.com/mail/".into(), 1)));
        assert_eq!(g("https://mail.google.com/mail"), Some(("https://mail.google.com/mail/".into(), 0)));
        assert_eq!(g("https://drive.google.com/drive/my-drive"), Some(("https://drive.google.com/drive/".into(), 0)));
        assert_eq!(g("https://docs.google.com/document/u/2/"), Some(("https://docs.google.com/document/".into(), 2)));
        assert_eq!(g("https://docs.google.com/document/d/abc/edit"), None);
        assert_eq!(g("https://keep.google.com/u/1/"), Some(("https://keep.google.com/".into(), 1)));
        assert_eq!(g("https://mail.google.com.evil.com/mail/u/1/"), None);
        assert_eq!(g("https://www.google.com/mail/"), None);
        assert_eq!(parse_accounts(r#"[[0,"a@b.com"],[1,"bad"],[99,"c@d.com"]]"#), [(0, "a@b.com".to_string())]);
        assert!(parse_accounts("{").is_empty());
    }

    #[test]
    fn controls() {
        assert!(has_controls(SETTINGS) && has_controls("peak://reading/") && !has_controls("peak://reading/5") && !has_controls("https://a.com/peak://settings"));
        assert_eq!(decode("a+b%20%C3%A9%zz%"), "a b é%zz%");
    }

    #[test]
    fn tiles() {
        let b = [Page::new("https://www.youtube.com/feed", "YouTube - Home")];
        let h: Vec<Page> = ["https://github.com/a", "https://github.com/b", "https://www.youtube.com/x", "https://www.youtube.com/y", "https://once.com/", "https://www.bits-pilani.ac.in/a", "https://www.bits-pilani.ac.in/b", "https://github.com/c"]
            .iter().map(|u| Page::new(u, "")).collect();
        let t = top_sites(&b, &h);
        let urls: Vec<_> = t.iter().map(|p| p.url.as_str()).collect();
        assert_eq!(urls, ["https://www.youtube.com/feed", "https://github.com/", "https://www.bits-pilani.ac.in/"]);
        let names: Vec<_> = t.iter().map(short_name).collect();
        assert_eq!(names, ["YouTube", "Github", "Bits-pilani"]);
        assert_eq!(picture_type(b"\x89PNG..."), Some("image/png"));
        assert_eq!(picture_type(b"<svg onload=x>"), None);
    }

    #[test]
    fn preview() {
        let Ok(dir) = std::env::var("PEAK_PREVIEW") else { return };
        let b = [("https://www.youtube.com/", "YouTube"), ("https://arxiv.org/", "arXiv"), ("https://github.com/", "GitHub"), ("https://www.bits-pilani.ac.in/", "BITS Pilani"),
            ("https://en.wikipedia.org/", "Wikipedia"), ("https://mail.google.com/", "Gmail"), ("https://www.reddit.com/", "Reddit")].map(|(u, t)| Page { time: now() - 4000, ..Page::new(u, t) });
        let s = Settings { city: "Pilani".into(), town: Some(crate::desk::Town { name: "Pilani, Rajasthan, India".into(), lat: 28.4, lon: 75.6 }), dark: true, backup_path: "/Volumes/USB/Peak Backup.peakbackup".into(), backup_time: now() - 7200, ..Default::default() };
        let notes = [crate::study::Note { id: 1, url: b[1].url.clone(), title: "Maxwell's equations".into(), quote: "The displacement current completes the symmetry".into(), note: "Ask about this in class".into(), ..Default::default() }];
        let article = crate::study::Article { id: 5, url: b[4].url.clone(), title: "Poynting vector".into(), time: now() - 9000, html: "<p>In physics, the Poynting vector represents the directional energy flux of an electromagnetic field.</p><h2>Definition</h2><p>More text here.</p>".into() };
        for (n, u, hour, dark) in [("mt", MOUNTAIN, 9, true), ("mtl", MOUNTAIN, 9, false), ("dn", DOWNLOADS, 9, false), ("tt", PAST, 9, true), ("pw", PASSWORDS, 9, true), ("no", NOTES, 9, false), ("rl", READING, 9, true), ("ra", "peak://reading/5", 9, true), ("hs", HISTORY, 9, false), ("s0", START, 23, true), ("s1", START, 6, true), ("s2", START, 11, false), ("s3", START, 11, true), ("s4", START, 18, true), ("set", SETTINGS, 9, true), ("setl", SETTINGS, 9, false), ("his", HISTORY, 9, true)] {
            let g = |h: &str, n: &str, w: &str| crate::habits::Guess { host: h.into(), url: format!("https://{h}/"), name: n.into(), why: w.into(), sure: 0.6 };
            let sample = crate::desk::sample(1_798_927_680);
            let f = Facts { desk: Some(&sample), next: vec![g("mail.google.com", "Gmail", "Usually around 9 am"), g("bits-pilani.ac.in", "Bits Pilani", "Often after Gmail"), g("youtube.com", "YouTube", "You open it a lot")], score: (61, 88), hour, dark, name: "Sam Lee".into(), memory: 224_000_000, jokes: String::new(), asleep: 3, tabs: 7, battery: Some((64, true)), local: 1_798_927_680, bookmarks: &b, history: &b, notes: &notes, articles: vec![article.clone()], logins: vec![(1, "github.com".into(), "sam".into()), (2, "arxiv.org".into(), "me@example.com".into())],
                query: if n == "hs" { "vector".into() } else { String::new() }, hits: if n == "hs" { vec![(b[4].clone(), "…the Poynting vector represents the directional energy flux…".into())] } else { vec![] } };
            std::fs::write(format!("{dir}/{n}.html"), page(u, &s, &f).unwrap()).unwrap();
            for t in theme::ALL.into_iter().filter(|_| ["s2", "s3", "set", "his"].contains(&n)) {
                theme::set(t);
                let s = Settings { theme: t as u8, ..s.clone() };
                std::fs::write(format!("{dir}/{n}-{}.html", t.key()), page(u, &s, &f).unwrap()).unwrap();
                std::fs::write(format!("{dir}/climb-{}.html", t.key()), page(CLIMB, &s, &f).unwrap()).unwrap();
                std::fs::write(format!("{dir}/err-{}.html", t.key()), error_page("https://example.com/", "The Internet connection appears to be offline.", dark)).unwrap();
            }
            theme::set(theme::Theme::Standard);
        }
    }

    #[test]
    fn files() {
        let d = std::env::temp_dir().join(format!("peak-test-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(free_path(&d, "../../.zshrc"), d.join("_.._.zshrc"));
        assert_eq!(free_path(&d, ""), d.join("download"));
        std::fs::write(d.join("a.pdf"), "").unwrap();
        assert_eq!(free_path(&d, "a.pdf"), d.join("a 2.pdf"));
        let f = d.join("s.json");
        let s = Settings { dark: true, ..Default::default() };
        save(&f, &s);
        assert_eq!(load::<Settings>(&f), s);
        std::fs::write(&f, "{broken").unwrap();
        assert_eq!(load::<Settings>(&f), Settings::default());
        assert!(d.join("s.damaged.json").exists());
        std::fs::write(&f, r#"{"lite":true}"#).unwrap();
        assert!(load::<Settings>(&f).lite && load::<Settings>(&f).ads_blocked);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn history_dedupes() {
        let mut h = vec![];
        add_history(&mut h, "https://a.com", "");
        add_history(&mut h, "https://a.com", "A");
        add_history(&mut h, START, "New Tab");
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].title, "A");
    }
}
