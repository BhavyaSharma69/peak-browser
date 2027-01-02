//! Guesses what you will open next, from what you opened before. It only counts:
//! at what time of day, after which site, and what you type. Nothing leaves this
//! computer, and private tabs, banks and sign-in pages are never counted.

use crate::core::{self, Page};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const DAY: u64 = 86_400;
/// Going somewhere within this time counts as going there after the last site.
const SOON: u64 = 20 * 60;
/// What you did this many days ago counts half.
const HALF_LIFE: f64 = 21.0;
const MOST_SITES: usize = 400;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Habit {
    /// Visits by the hour, on weekdays and then on weekends.
    hours: BTreeMap<u8, f64>,
    /// Visits in all, and how many of them you typed.
    all: f64,
    typed: f64,
    /// Different days it was opened on, up to 99.
    days: u32,
    last: u64,
    title: String,
    /// The pages opened there.
    pages: BTreeMap<String, f64>,
    /// Which sites came right after it.
    then: BTreeMap<String, f64>,
    /// Which page you go on to from a page there.
    inside: BTreeMap<String, BTreeMap<String, f64>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Habits {
    sites: BTreeMap<String, Habit>,
    /// Sites you asked it never to guess.
    hidden: BTreeSet<String>,
    /// Where you went last, and when.
    at: Option<(String, u64)>,
    page: String,
    /// Whether the last guesses were right, newest at the end.
    score: VecDeque<bool>,
    /// The day up to which old visits have been made to count less.
    faded: u64,
    /// Has read the history there was before it started counting.
    begun: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Guess {
    pub host: String,
    pub url: String,
    pub name: String,
    pub why: String,
    /// From 0 to 1.
    pub sure: f64,
}

/// Places that are nobody's business, or only lead somewhere else.
pub fn off_limits(host: &str) -> bool {
    const WORDS: [&str; 26] = [
        "bank", "banking", "netbanking", "onlinesbi", "sbi", "hdfc", "icici", "axis", "kotak", "upi", "pay", "paytm", "phonepe", "paypal", "razorpay", "stripe",
        "wallet", "login", "signin", "auth", "sso", "accounts", "account", "oauth", "idp", "localhost",
    ];
    let host = host.trim_end_matches('.');
    !host.contains('.')
        || host.parse::<std::net::IpAddr>().is_ok()
        || host.split(['.', '-']).any(|w| WORDS.contains(&w))
        || ["bank", "netbanking"].iter().any(|w| host.contains(w))
}

/// The search box is already on the new tab, so guessing these is no help.
fn search_engine(host: &str) -> bool {
    ["google.com", "google.co.in", "duckduckgo.com", "bing.com", "search.brave.com"].contains(&host)
}

fn slot(local: u64) -> u8 {
    // 1 January 1970 was a Thursday.
    let weekend = matches!((local / DAY + 4) % 7, 0 | 6);
    (local % DAY / 3600) as u8 + if weekend { 24 } else { 0 }
}

impl Habit {
    /// How much of its visits fall around this hour. Near hours count too, and
    /// the other kind of day a little.
    fn around(&self, local: u64) -> f64 {
        let now = slot(local);
        let (hour, part) = (i32::from(now % 24), now / 24);
        let minute = (local % 3600) as f64 / 3600.0 - 0.5;
        self.hours
            .iter()
            .map(|(s, n)| {
                let far = (f64::from((i32::from(s % 24) - hour + 36).rem_euclid(24) - 12) - minute).abs();
                n * (-far * far / 1.6).exp() * if s / 24 == part { 1.0 } else { 0.45 }
            })
            .sum()
    }
    /// The page to open: the one you nearly always open there, or the front page.
    fn page(&self, host: &str) -> String {
        let total: f64 = self.pages.values().sum();
        let best = self.pages.iter().max_by(|a, b| a.1.total_cmp(b.1));
        match best {
            Some((url, n)) if *n >= 2.0 && *n > total * 0.5 => self.onward(url).unwrap_or_else(|| url.clone()),
            _ => self.root(host),
        }
    }
}

impl Habit {
    /// The link you nearly always click on this page. Then the page is only in the way.
    fn onward(&self, url: &str) -> Option<String> {
        let all = self.inside.get(url)?;
        let (to, n) = all.iter().max_by(|a, b| a.1.total_cmp(b.1))?;
        (*n >= 3.0 && *n >= all.values().sum::<f64>() * 0.7).then(|| to.clone())
    }
    /// The front page, with "www." if that is how it was opened.
    fn root(&self, host: &str) -> String {
        self.pages.keys().find_map(|u| root(u)).unwrap_or_else(|| format!("https://{host}/"))
    }
}

fn root(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    Some(format!("{scheme}://{}/", rest.split(['/', '?', '#']).next()?))
}

/// A page worth going back to: no search, and nothing that signs in, pays or deletes.
fn plain(url: &str) -> bool {
    let path = url.splitn(4, '/').nth(3).unwrap_or("").to_lowercase();
    !url.contains(['?', '#']) && url.len() < 200 && !["login", "logout", "signin", "sign-in", "signout", "sign-out", "signup", "auth", "session", "token", "delete", "remove", "checkout", "pay", "cart", "verify", "reset"].iter().any(|w| path.contains(w))
}

fn clock(hour: u8) -> String {
    let h = hour % 24;
    format!("{} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "am" } else { "pm" })
}

impl Habits {
    /// Counts the history there was before, once. `offset` turns its times into local ones.
    pub fn begin(&mut self, history: &[Page], offset: i64) {
        if std::mem::replace(&mut self.begun, true) {
            return;
        }
        for p in history.iter().filter(|p| p.time > 0) {
            self.visit(&p.url, &p.title, (p.time as i64 + offset).max(0) as u64);
        }
        self.score.clear();
    }

    /// You opened a page. Moving around inside one site counts once. True if it was counted.
    pub fn visit(&mut self, url: &str, title: &str, local: u64) -> bool {
        let url = core::lasting(url);
        let Some(host) = core::site(&url).filter(|h| !off_limits(h) && !self.hidden.contains(h)) else {
            self.at = None; // what comes after it is not its business either
            return false;
        };
        if core::leads_away(&url) {
            return false;
        }
        self.fade(local / DAY);
        let before = self.at.clone().filter(|(_, t)| local.saturating_sub(*t) < SOON);
        let moved = before.as_ref().is_none_or(|(h, _)| *h != host);
        if moved && !search_engine(&host) {
            let guesses = self.guesses(local, 3);
            if !guesses.is_empty() {
                self.score.push_back(guesses.iter().any(|g| g.host == host));
                if self.score.len() > 100 {
                    self.score.pop_front();
                }
            }
            if let Some(from) = before.as_ref().and_then(|(h, _)| self.sites.get_mut(h)) {
                *from.then.entry(host.clone()).or_default() += 1.0;
                trim(&mut from.then, 24);
            }
        }
        let site = self.sites.entry(host.clone()).or_default();
        if moved {
            *site.hours.entry(slot(local)).or_default() += 1.0;
            site.all += 1.0;
            if site.last / DAY != local / DAY {
                site.days = (site.days + 1).min(99);
            }
        }
        site.last = local;
        if !moved && plain(&url) && plain(&self.page) && self.page != url && core::site(&self.page).as_ref() == Some(&host) {
            *site.inside.entry(self.page.clone()).or_default().entry(url.clone()).or_default() += 1.0;
            trim(site.inside.get_mut(&self.page).unwrap_or(&mut BTreeMap::new()), 6);
            if site.inside.len() > 6 {
                let least = site.inside.iter().min_by(|a, b| a.1.values().sum::<f64>().total_cmp(&b.1.values().sum())).map(|x| x.0.clone());
                least.map(|k| site.inside.remove(&k));
            }
        }
        if moved {
            let page = if plain(&url) { url.clone() } else { root(&url).unwrap_or(url.clone()) };
            *site.pages.entry(page).or_default() += 1.0;
            trim(&mut site.pages, 8);
        }
        if !title.trim().is_empty() {
            site.title = title.trim().chars().take(80).collect();
        }
        // A search engine is only a stop on the way, so what came before it still counts.
        if !search_engine(&host) || before.is_none() {
            self.at = Some((host, local));
            self.page = url;
        }
        if self.sites.len() > MOST_SITES {
            let least = self.sites.iter().min_by(|a, b| (a.1.all, a.1.last).partial_cmp(&(b.1.all, b.1.last)).unwrap_or(std::cmp::Ordering::Equal)).map(|s| s.0.clone());
            least.map(|h| self.sites.remove(&h));
        }
        moved
    }

    /// You came back to a tab that was open, which says where you are but is no visit.
    pub fn arrive(&mut self, url: &str, local: u64) {
        let host = core::site(url).filter(|h| !off_limits(h) && !self.hidden.contains(h) && !search_engine(h));
        if let Some(h) = host {
            self.at = Some((h, local));
            self.page = core::lasting(url);
        }
    }

    /// A typed "site.com", with "www." if the site is known to go by that.
    pub fn proper(&self, url: &str) -> String {
        let bare = core::site(url).filter(|h| url.trim_end_matches('/') == format!("https://{h}"));
        bare.and_then(|h| Some(self.sites.get(&h)?.root(&h))).unwrap_or_else(|| url.to_string())
    }

    /// You typed an address and opened it.
    pub fn typed(&mut self, url: &str) {
        if let Some(h) = core::site(url).filter(|h| !url.contains('?') && !off_limits(h) && !search_engine(h) && !self.hidden.contains(h)) {
            self.sites.entry(h).or_default().typed += 1.0;
        }
    }

    /// Old habits count less every day.
    fn fade(&mut self, today: u64) {
        let days = today.saturating_sub(self.faded);
        if self.faded == 0 || days == 0 {
            self.faded = self.faded.max(today);
            return;
        }
        self.faded = today;
        let k = (-std::f64::consts::LN_2 * days as f64 / HALF_LIFE).exp();
        for s in self.sites.values_mut() {
            s.all *= k;
            s.typed *= k;
            for m in [&mut s.pages, &mut s.then] {
                m.values_mut().for_each(|v| *v *= k);
                m.retain(|_, v| *v > 0.05);
            }
            for m in s.inside.values_mut() {
                m.values_mut().for_each(|v| *v *= k);
                m.retain(|_, v| *v > 0.05);
            }
            s.inside.retain(|_, m| !m.is_empty());
            s.hours.values_mut().for_each(|v| *v *= k);
            s.hours.retain(|_, v| *v > 0.05);
        }
        self.sites.retain(|_, s| s.all + s.typed > 0.05);
    }

    /// (share of what you open around this time, share of what you open after the last site, how much is known of that)
    fn weigh(&self, local: u64) -> Vec<(&String, &Habit, f64, f64)> {
        let now: Vec<(&String, &Habit, f64)> = self.sites.iter().filter(|(h, _)| !search_engine(h)).map(|(h, s)| (h, s, s.around(local))).collect();
        let busy: f64 = now.iter().map(|x| x.2).sum::<f64>() + 1.5; // little known, little sure
        let last = self.at.as_ref().filter(|(_, t)| local.saturating_sub(*t) < SOON).and_then(|(h, _)| self.sites.get(h));
        let next: f64 = last.map_or(0.0, |s| s.then.values().sum::<f64>()) + 1.5;
        now.into_iter().map(|(h, s, n)| (h, s, n / busy, last.and_then(|l| l.then.get(h)).copied().unwrap_or(0.0) / next)).collect()
    }

    /// The likeliest sites now, best first, without the one you are on.
    pub fn guesses(&self, local: u64, most: usize) -> Vec<Guess> {
        let here = self.at.as_ref().filter(|(_, t)| local.saturating_sub(*t) < SOON).map(|a| &a.0);
        let all: f64 = self.sites.values().map(|s| s.all).sum::<f64>() + 1.0;
        let mut list: Vec<Guess> = self
            .weigh(local)
            .into_iter()
            .filter(|(h, s, ..)| Some(*h) != here && !self.hidden.contains(*h) && s.all >= 1.5)
            .map(|(h, s, time, order)| {
                // Either reason is enough, and both together are better.
                let sure = 1.0 - (1.0 - 0.9 * time) * (1.0 - 0.9 * order) * (1.0 - 0.1 * s.all / all);
                let why = if order > time {
                    let from = here.map(|h| self.name(h)).unwrap_or_default();
                    format!("Often after {from}")
                } else {
                    let top = s.hours.iter().filter(|(k, _)| (i32::from(**k % 24) - (local % DAY / 3600) as i32 + 36).rem_euclid(24).abs_diff(12) <= 2).max_by(|a, b| a.1.total_cmp(b.1));
                    top.map_or("You open it a lot".into(), |(k, _)| format!("Usually around {}", clock(*k)))
                };
                Guess { host: h.clone(), url: s.page(h), name: self.name(h), why, sure }
            })
            .filter(|g| g.sure > 0.06)
            .collect();
        list.sort_by(|a, b| b.sure.total_cmp(&a.sure));
        list.truncate(most);
        list
    }

    fn name(&self, host: &str) -> String {
        let title = self.sites.get(host).map_or("", |s| &s.title);
        // The part of a title that is the name of the site, as in "Inbox - Gmail".
        let word = core::main_word(host);
        let known = title.split([' ', '|', '-', '–', ':', '·', '(', ')']).find(|w| w.eq_ignore_ascii_case(word));
        match (known, host) {
            (Some(w), _) => w.to_string(),
            (_, "mail.google.com") => "Gmail".into(),
            (_, h) if h.ends_with(".google.com") => {
                let mut first = h.split('.').next().unwrap_or("").chars();
                first.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default() + first.as_str()
            }
            _ => core::short_name(&Page::new(&format!("https://{host}/"), "")),
        }
    }

    /// Finishes an address that you are typing, or None to leave it to the history.
    pub fn complete(&self, typed: &str, local: u64) -> Option<String> {
        if typed.is_empty() || typed.len() > 60 || !typed.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') {
            return None;
        }
        let want = typed.to_lowercase();
        let mut found: Vec<(&String, f64, f64)> = self
            .weigh(local)
            .into_iter()
            .filter(|(h, s, ..)| h.starts_with(&want) && h.len() > want.len() && !self.hidden.contains(*h) && s.all + s.typed * 2.0 >= if want.len() == 1 { 4.0 } else { 2.0 })
            .map(|(h, s, time, order)| (h, s.typed * 1.5 + s.all * 0.3, 1.0 + 4.0 * time + 3.0 * order))
            .collect();
        found.sort_by(|a, b| (b.1 * b.2).total_cmp(&(a.1 * a.2)));
        let (host, ..) = *found.first()?;
        Some(format!("{typed}{}", &host[want.len()..]))
    }

    /// Opened often enough that the site knows you anyway.
    pub fn familiar(&self, host: &str) -> bool {
        !off_limits(host) && !self.hidden.contains(host) && self.sites.get(host).is_some_and(|s| s.days >= 2 && s.all >= 3.0)
    }

    /// The one site worth connecting to before you ask, if it is that clear.
    pub fn sure_of(&self, local: u64) -> Option<Guess> {
        self.guesses(local, 1).pop().filter(|g| g.sure >= 0.5 && self.familiar(&g.host))
    }

    /// Forgets a site, and never guesses it again.
    pub fn hide(&mut self, host: &str) {
        if self.sites.remove(host).is_none() {
            return;
        }
        self.hidden.insert(host.to_string());
        self.sites.values_mut().for_each(|s| {
            s.then.remove(host);
        });
        self.at = self.at.take().filter(|(h, _)| h != host);
        self.page.clear();
    }

    /// Right guesses, and all of them.
    pub fn score(&self) -> (usize, usize) {
        (self.score.iter().filter(|r| **r).count(), self.score.len())
    }

    /// Forgets everything, and doesn't read old history again.
    pub fn clear(&mut self) {
        *self = Habits { begun: true, ..Default::default() };
    }
}

fn trim(map: &mut BTreeMap<String, f64>, most: usize) {
    while map.len() > most {
        let Some(least) = map.iter().min_by(|a, b| a.1.total_cmp(b.1)).map(|x| x.0.clone()) else { return };
        map.remove(&least);
    }
}

/// How long idle tabs may stay awake, and how many, when this much memory is free.
/// Waiting until it has run out is too late: by then everything is slow.
pub fn patience(free_percent: u32, secs: u64, live: usize) -> (u64, usize) {
    let least = |want: u64| if secs == 0 { want } else { secs.min(want) };
    match free_percent {
        0..=14 => (least(20), 1),
        15..=27 => (least(60), live.min(3)),
        28..=39 => (least(150), live),
        _ => (secs, live),
    }
}

/// A server to connect to early: "https://host". None for anything unusual.
pub fn origin(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?.to_lowercase();
    let fine = host.contains('.') && host.len() < 120 && host.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'));
    (fine && !off_limits(host.split(':').next()?)).then(|| format!("https://{host}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    // Monday 4 January 2027, midnight.
    const MON: u64 = 20_822 * DAY;
    const H: u64 = 3600;

    fn week() -> Habits {
        let mut h = Habits::default();
        for d in 0..12 {
            let t = MON + d * DAY;
            h.visit("https://mail.google.com/mail/u/0/", "Inbox (3) - a@b.c - Gmail", t + 9 * H);
            h.visit("https://portal.college.ac.in/home", "Portal", t + 9 * H + 120);
            h.visit("https://www.ssms-pilani.in/", "SSMS", t + 12 * H + 40 * 60);
            h.visit("https://www.youtube.com/watch?v=abcdefghij1", "A song - YouTube", t + 21 * H);
            h.visit("https://www.youtube.com/watch?v=abcdefghij2", "Another - YouTube", t + 21 * H + 300);
        }
        h
    }
    fn best(h: &Habits, t: u64) -> String {
        h.guesses(t, 3).first().map(|g| g.host.clone()).unwrap_or_default()
    }

    #[test]
    fn learns_the_time_of_day() {
        assert_eq!((MON / DAY + 4) % 7, 1, "that day is a Monday");
        let h = week();
        let day = MON + 14 * DAY;
        assert_eq!(best(&h, day + 12 * H + 30 * 60), "ssms-pilani.in");
        assert_eq!(best(&h, day + 21 * H + 600), "youtube.com");
        let g = &h.guesses(day + 12 * H + 30 * 60, 3)[0];
        assert_eq!((g.url.as_str(), g.why.as_str()), ("https://www.ssms-pilani.in/", "Usually around 12 pm"));
        assert!(g.sure > 0.5, "{g:?}");
        // At 4 in the morning it has nothing to say with any confidence.
        assert!(h.sure_of(day + 4 * H).is_none());
    }

    #[test]
    fn learns_the_order() {
        let mut h = week();
        let t = MON + 14 * DAY + 16 * H; // an unusual time
        h.visit("https://mail.google.com/mail/u/0/", "Inbox - Gmail", t);
        let g = &h.guesses(t + 30, 3)[0];
        assert_eq!((g.host.as_str(), g.why.as_str()), ("portal.college.ac.in", "Often after Gmail"));
        assert_eq!(h.sure_of(t + 30).unwrap().host, "portal.college.ac.in");
        // A search on the way changes nothing.
        h.visit("https://www.google.com/search?q=x", "x", t + 40);
        assert_eq!(best(&h, t + 60), "portal.college.ac.in");
        // Long after, it is no longer "after".
        assert_ne!(h.guesses(t + 2 * H, 3).first().map(|g| g.why.starts_with("Often after")), Some(true));
    }

    #[test]
    fn finishes_what_you_type() {
        let mut h = week();
        for d in 0..12 {
            h.visit("https://yatra.com/", "Yatra", MON + d * DAY + 8 * H);
        }
        let day = MON + 14 * DAY;
        assert_eq!(h.complete("y", day + 21 * H).as_deref(), Some("youtube.com"));
        assert_eq!(h.complete("y", day + 8 * H).as_deref(), Some("yatra.com"));
        assert_eq!(h.complete("Yo", day + 8 * H).as_deref(), Some("Youtube.com"));
        for no in ["", "zzz", "youtube.com", "what is y", "é"] {
            assert_eq!(h.complete(no, day), None, "{no}");
        }
        // What you type yourself counts most.
        for _ in 0..9 {
            h.typed("https://yatra.com/");
        }
        assert_eq!(h.complete("y", day + 15 * H).as_deref(), Some("yatra.com"));
    }

    #[test]
    fn keeps_out_of_private_matters() {
        let mut h = Habits::default();
        for (i, u) in ["https://netbanking.hdfcbank.com/x", "https://accounts.google.com/signin", "https://www.onlinesbi.sbi/", "https://paytm.com/", "http://localhost:8000/", "http://192.168.1.1/", "peak://start", "https://sso.college.edu/"].iter().enumerate() {
            assert!(!h.visit(u, "x", MON + i as u64), "{u}");
            assert!(origin(u).is_none(), "{u}");
        }
        assert!(h.sites.is_empty());
        assert!(!off_limits("epaper.thehindu.com") && !off_limits("github.com") && !off_limits("taxis.example.com"));
        assert_eq!(origin("https://News.site.com/a?b").as_deref(), Some("https://news.site.com"));
        assert_eq!(origin("http://plain.com/"), None);
        assert_eq!(origin("https://a.com\"><b/"), None);
    }

    #[test]
    fn learns_the_link_you_always_click() {
        let mut h = Habits::default();
        for d in 0..5 {
            let t = MON + d * DAY + 8 * H;
            h.visit("https://erp.college.ac.in/", "ERP", t);
            h.visit("https://erp.college.ac.in/timetable", "Timetable", t + 20);
            h.visit("https://erp.college.ac.in/logout", "Bye", t + 90);
        }
        let g = h.guesses(MON + 7 * DAY + 8 * H, 1).remove(0);
        assert_eq!(g.url, "https://erp.college.ac.in/timetable");
        // And never one that signs you out or pays.
        let t = MON + 8 * DAY;
        for d in 0..5 {
            h.visit("https://shop.com/", "Shop", t + d * DAY + 15 * H);
            h.visit("https://shop.com/checkout", "Pay", t + d * DAY + 15 * H + 9);
        }
        assert_eq!(h.guesses(t + 6 * DAY + 15 * H, 1)[0].url, "https://shop.com/");
    }

    #[test]
    fn coming_back_is_not_a_visit() {
        let mut h = week();
        let n = h.sites["youtube.com"].all;
        let t = MON + 11 * DAY + 23 * H;
        h.arrive("https://www.youtube.com/", t);
        assert!(!h.visit("https://www.youtube.com/", "YouTube", t + 5));
        assert_eq!(h.sites["youtube.com"].all, n);
        assert_eq!(h.proper("https://ssms-pilani.in"), "https://www.ssms-pilani.in/");
        assert_eq!(h.proper("https://ssms-pilani.in/menu"), "https://ssms-pilani.in/menu");
        assert_eq!(h.proper("https://new.com"), "https://new.com");
    }

    #[test]
    fn forgets_and_fades() {
        let mut h = week();
        let noon = MON + 14 * DAY + 12 * H + 30 * 60;
        h.hide("ssms-pilani.in");
        assert!(h.guesses(noon, 9).iter().all(|g| g.host != "ssms-pilani.in"));
        assert!(!h.familiar("ssms-pilani.in") && h.familiar("youtube.com"));
        // Half a year without it, and a new habit wins.
        let later = MON + 200 * DAY;
        for d in 0..4 {
            h.visit("https://chess.com/play", "Chess.com", later + d * DAY + 21 * H);
        }
        assert_eq!(best(&h, later + 4 * DAY + 21 * H), "chess.com");
        assert!(!h.sites.contains_key("portal.college.ac.in"), "gone by itself");
        h.clear();
        h.begin(&[Page { url: "https://a.com/".into(), time: 5, ..Default::default() }], 0);
        assert!(h.sites.is_empty() && h.guesses(later, 3).is_empty());
    }

    #[test]
    fn scores_itself_and_survives_saving() {
        let mut h = week();
        let (right, all) = h.score();
        assert!(all > 30 && right * 100 / all >= 70, "{right} of {all}");
        let text = serde_json::to_string(&h).unwrap();
        let back: Habits = serde_json::from_str(&text).unwrap();
        assert_eq!(back.guesses(MON + 14 * DAY + 9 * H, 3).len(), h.guesses(MON + 14 * DAY + 9 * H, 3).len());
        assert!(text.len() < 6000, "{}", text.len());
        // However much you open, it stays small.
        for i in 0..3000u64 {
            h.visit(&format!("https://site{i}.com/p{i}"), "t", MON + 20 * DAY + i * 60);
        }
        assert!(h.sites.len() <= MOST_SITES && h.score().1 <= 100);
        assert!(h.sites.contains_key("youtube.com"), "habits outlive one-time visits");
        let start = std::time::Instant::now();
        for _ in 0..100 {
            h.guesses(MON + 40 * DAY, 3);
        }
        println!("one guess takes {:?}, {} kB", start.elapsed() / 100, serde_json::to_string(&h).unwrap().len() / 1024);
    }

    #[test]
    fn starts_from_the_history_once() {
        let list: Vec<Page> = (0..5).map(|d| Page { url: "https://www.ssms-pilani.in/".into(), title: "Menu".into(), time: MON + d * DAY + 7 * H, ..Default::default() }).collect();
        let mut h = Habits::default();
        h.begin(&list, 5 * 3600 + 1800);
        let n = h.sites["ssms-pilani.in"].all;
        assert_eq!(best(&h, MON + 7 * DAY + 12 * H + 20 * 60), "ssms-pilani.in");
        h.begin(&list, 0);
        assert_eq!(h.sites["ssms-pilani.in"].all, n);
        assert_eq!(h.score(), (0, 0));
    }

    #[test]
    fn short_of_memory_means_less_patience() {
        assert_eq!(patience(70, 300, 4), (300, 4));
        assert_eq!(patience(35, 300, 4), (150, 4));
        assert_eq!(patience(20, 300, 4), (60, 3));
        assert_eq!(patience(10, 300, 4), (20, 1));
        assert_eq!(patience(20, 0, 2), (60, 2)); // even when you chose "never"
        assert_eq!(patience(70, 0, 10), (0, 10));
    }
}
